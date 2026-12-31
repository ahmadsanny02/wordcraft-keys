pub mod hotkeys;
pub mod state;
pub mod templates;
pub mod tray;
pub mod wordcraft;

use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::hotkeys::{
    default_bindings, register_all_shortcuts, unregister_all_shortcuts, HotkeyRuntimeStatus,
    ShortcutBinding,
};
use crate::state::AppState;
use crate::templates::{
    build_commands, build_commands_with_selection, DocumentCounter, ShortcutAction, TemplateConfig,
};
use crate::wordcraft::{
    client::{AiTextEdit, ConnectionInfo, SelectedParagraphSlice, SelectedTextRange},
    LaunchConfig, WordCraftCommand,
};

#[derive(Debug, Clone, Serialize)]
pub struct AppStatus {
    pub connection: ConnectionInfo,
    pub launch_config: LaunchConfig,
    pub active_template_id: String,
    pub counter: DocumentCounter,
    pub hotkeys: HotkeyRuntimeStatus,
}

#[tauri::command]
async fn get_status(state: State<'_, AppState>) -> Result<AppStatus, String> {
    let connection = state.client.status().await;
    let launch_config = state.launch_config.lock().await.clone();
    let active_template_id = state.templates.lock().await.active_id().to_string();
    let counter = state.counter.lock().await.clone();
    let mut hotkeys = state.hotkey_status.lock().await.clone();
    hotkeys.enabled = state.shortcuts_enabled.load(Ordering::SeqCst);

    Ok(AppStatus {
        connection,
        launch_config,
        active_template_id,
        counter,
        hotkeys,
    })
}

#[tauri::command]
async fn launch_wordcraft(
    config: Option<LaunchConfig>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ConnectionInfo, String> {
    let cfg = if let Some(c) = config {
        *state.launch_config.lock().await = c.clone();
        c
    } else {
        state.launch_config.lock().await.clone()
    };

    state
        .launcher
        .launch_and_connect(&cfg, &state.client)
        .await
        .map_err(|e| e.to_string())?;

    // Fresh blank WordCraft window -> reset document counters cleanly to start from BAB I.
    let reset_state = {
        let mut guard = state.counter.lock().await;
        guard.reset();
        guard.clone()
    };
    let _ = app.emit("counter-updated", reset_state);

    Ok(state.client.status().await)
}

#[tauri::command]
async fn connect_wordcraft(
    port: u16,
    token: Option<String>,
    state: State<'_, AppState>,
) -> Result<ConnectionInfo, String> {
    let resolved_token = token
        .filter(|t| !t.trim().is_empty())
        .or_else(|| crate::wordcraft::launcher::read_saved_token(port));
    state
        .client
        .connect(port, resolved_token)
        .await
        .map_err(|e| e.to_string())?;
    Ok(state.client.status().await)
}

#[tauri::command]
async fn disconnect_wordcraft(state: State<'_, AppState>) -> Result<ConnectionInfo, String> {
    state.client.disconnect().await;
    Ok(state.client.status().await)
}

#[tauri::command]
async fn list_templates(state: State<'_, AppState>) -> Result<Vec<TemplateConfig>, String> {
    Ok(state.templates.lock().await.list().to_vec())
}

#[tauri::command]
async fn set_active_template(
    id: String,
    state: State<'_, AppState>,
) -> Result<TemplateConfig, String> {
    let mut guard = state.templates.lock().await;
    guard.set_active(&id).cloned()
}

#[tauri::command]
async fn import_template_json(
    raw_json: String,
    state: State<'_, AppState>,
) -> Result<TemplateConfig, String> {
    state.templates.lock().await.import_json(&raw_json)
}

#[tauri::command]
async fn get_counter(state: State<'_, AppState>) -> Result<DocumentCounter, String> {
    Ok(state.counter.lock().await.clone())
}

#[tauri::command]
async fn set_counter(
    counter: DocumentCounter,
    state: State<'_, AppState>,
) -> Result<DocumentCounter, String> {
    let mut guard = state.counter.lock().await;
    *guard = counter;
    Ok(guard.clone())
}

#[tauri::command]
async fn reset_counter(state: State<'_, AppState>) -> Result<DocumentCounter, String> {
    let mut guard = state.counter.lock().await;
    guard.reset();
    Ok(guard.clone())
}

#[tauri::command]
fn get_shortcuts() -> Vec<ShortcutBinding> {
    default_bindings()
}

#[tauri::command]
async fn execute_shortcut_action(
    action: ShortcutAction,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DocumentCounter, String> {
    match action {
        ShortcutAction::ShowShortcutList => {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
            return Ok(state.counter.lock().await.clone());
        }
        ShortcutAction::OpenCustomCaptionModal => {
            let _ = app.emit("open-custom-caption-modal", true);
            return Ok(state.counter.lock().await.clone());
        }
        ShortcutAction::CycleBabTemplate => {
            let new_tpl = {
                let mut guard = state.templates.lock().await;
                let ids: Vec<String> = guard.list().iter().map(|t| t.id.clone()).collect();
                let cur = guard.active_id().to_string();
                let next_idx = ids
                    .iter()
                    .position(|id| id == &cur)
                    .map(|i| (i + 1) % ids.len())
                    .unwrap_or(0);
                guard.set_active(&ids[next_idx]).ok().cloned()
            };
            if let Some(tpl) = new_tpl {
                let _ = app.emit("template-changed", tpl.id);
            }
            return Ok(state.counter.lock().await.clone());
        }
        _ => {}
    }

    if crate::templates::needs_custom_body_styles(&action) {
        let active_tpl = state.templates.lock().await.active().clone();
        let force = action == ShortcutAction::PageSetup;
        state.client.ensure_custom_styles(&active_tpl, force).await;
    }

    let sel_ctx = state.client.get_selection_context().await;
    if action == ShortcutAction::TextNormalClear {
        state
            .client
            .strip_heading_prefix_at_caret(sel_ctx.anchor.as_ref())
            .await;
    }
    let synced_counter = state
        .client
        .sync_counter_at_caret(sel_ctx.anchor.as_ref())
        .await;
    let (mut commands, next_counter) = {
        let tpl_guard = state.templates.lock().await;
        let mut speculative = match synced_counter {
            Some(c) => c,
            None => state.counter.lock().await.clone(),
        };
        let cmds = build_commands_with_selection(
            &action,
            tpl_guard.active(),
            &mut speculative,
            sel_ctx.text.as_deref(),
            sel_ctx.at_para_start,
            sel_ctx.style_name.as_deref(),
            sel_ctx.anchor.as_ref(),
        );
        (cmds, speculative)
    };

    if commands.iter().any(|c| c.command == "insert.closeHeader") {
        if let Some(pos) = sel_ctx.anchor.as_ref() {
            if pos.get("story").and_then(|s| s.as_str()) == Some("body") {
                commands.push(WordCraftCommand::new(
                    "caret.set",
                    serde_json::json!({ "pos": pos }),
                ));
            }
        }
    }

    if let Err(e) = state.client.execute_batch(&commands).await {
        let conn_status = state.client.status().await;
        let _ = app.emit("connection-changed", conn_status);
        return Err(e.to_string());
    }

    if crate::templates::should_auto_renumber(&action) {
        let active_tpl = state.templates.lock().await.active().clone();
        state.client.renumber_headings_preserve_caret(&active_tpl).await;
        if action == ShortcutAction::UpdateAllLists {
            let _ = state
                .client
                .execute_batch(&[
                    WordCraftCommand::update_toc(),
                    WordCraftCommand::update_figures(),
                ])
                .await;
        }
    }

    *state.counter.lock().await = next_counter.clone();
    let _ = app.emit("counter-updated", next_counter.clone());
    Ok(next_counter)
}

#[tauri::command]
async fn preview_action_commands(
    action: ShortcutAction,
    state: State<'_, AppState>,
) -> Result<Vec<WordCraftCommand>, String> {
    let tpl_guard = state.templates.lock().await;
    let mut preview_counter = state.counter.lock().await.clone();
    Ok(build_commands(&action, tpl_guard.active(), &mut preview_counter))
}

#[tauri::command]
async fn set_shortcuts_enabled(
    enabled: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<HotkeyRuntimeStatus, String> {
    state.shortcuts_enabled.store(enabled, Ordering::SeqCst);
    let status = if enabled {
        register_all_shortcuts(&app)
    } else {
        unregister_all_shortcuts(&app);
        HotkeyRuntimeStatus {
            enabled: false,
            is_wayland: crate::hotkeys::is_wayland_session(),
            registered_count: 0,
            failed_keys: vec![],
        }
    };
    *state.hotkey_status.lock().await = status.clone();
    Ok(status)
}

#[tauri::command]
fn set_always_on_top(enabled: bool, app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        win.set_always_on_top(enabled).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn set_ai_enabled(enabled: bool, state: State<'_, AppState>) -> Result<bool, String> {
    state.ai_enabled.store(enabled, Ordering::SeqCst);
    Ok(enabled)
}

#[tauri::command]
async fn get_selected_text_range(
    state: State<'_, AppState>,
) -> Result<SelectedTextRange, String> {
    state.client.get_selected_text_range().await
}

#[tauri::command]
async fn apply_ai_edits(
    story: String,
    slices: Vec<SelectedParagraphSlice>,
    edits: Vec<AiTextEdit>,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    state.client.apply_ai_edits(&story, &slices, &edits).await
}

#[tauri::command]
fn show_main_window(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.set_focus();
    }
    Ok(())
}

#[tauri::command]
fn set_window_mode(
    mode: String,
    restore_always_on_top: Option<bool>,
    app: AppHandle,
) -> Result<(), String> {
    let Some(win) = app.get_webview_window("main") else {
        return Ok(());
    };
    match mode.as_str() {
        "ribbon" => {
            let _ = win.set_decorations(false);
            let _ = win.set_always_on_top(true);
            let _ = win.set_min_size(Some(tauri::Size::Logical(tauri::LogicalSize::new(
                420.0, 44.0,
            ))));
            let _ = win.set_size(tauri::Size::Logical(tauri::LogicalSize::new(920.0, 48.0)));
        }
        "ribbon_modal" => {
            let _ = win.set_decorations(false);
            let _ = win.set_always_on_top(true);
            let _ = win.set_min_size(Some(tauri::Size::Logical(tauri::LogicalSize::new(
                420.0, 420.0,
            ))));
            let _ = win.set_size(tauri::Size::Logical(tauri::LogicalSize::new(560.0, 540.0)));
            let _ = win.show();
            let _ = win.set_focus();
        }
        _ => {
            let _ = win.set_decorations(true);
            let _ = win.set_always_on_top(restore_always_on_top.unwrap_or(false));
            let _ = win.set_min_size(Some(tauri::Size::Logical(tauri::LogicalSize::new(
                420.0, 560.0,
            ))));
            let _ = win.set_size(tauri::Size::Logical(tauri::LogicalSize::new(960.0, 720.0)));
        }
    }
    Ok(())
}

#[tauri::command]
fn start_window_drag(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        win.start_dragging().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// CORS-free HTTP POST proxy using system `curl` so OpenRouter, OpenAI, Groq, Gemini,
/// Ollama, and custom endpoints always work reliably inside WebKitGTK/Tauri.
#[tauri::command]
async fn ai_http_post(
    url: String,
    api_key: Option<String>,
    body: String,
    is_openrouter: bool,
) -> Result<String, String> {
    let mut cmd = tokio::process::Command::new("curl");
    cmd.arg("-sS")
        .arg("--max-time")
        .arg("45")
        .arg("-X")
        .arg("POST")
        .arg("-H")
        .arg("Content-Type: application/json")
        .arg("-w")
        .arg("\n__HTTP_STATUS__:%{http_code}");

    if let Some(key) = api_key.as_deref().map(str::trim).filter(|k| !k.is_empty()) {
        cmd.arg("-H").arg(format!("Authorization: Bearer {key}"));
    }
    if is_openrouter {
        cmd.arg("-H")
            .arg("HTTP-Referer: https://wordcraft-keys.local")
            .arg("-H")
            .arg("X-Title: WordCraft Keys");
    }

    cmd.arg("-d").arg(&body).arg(&url);

    let output = cmd
        .output()
        .await
        .map_err(|e| format!("Gagal menjalankan curl untuk request AI: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            "Gagal terhubung ke server AI (periksa koneksi internet / URL endpoint).".to_string()
        } else {
            format!("Gagal terhubung ke server AI: {stderr}")
        });
    }

    let full = String::from_utf8_lossy(&output.stdout).to_string();
    let (resp_body, status_code) = match full.rsplit_once("\n__HTTP_STATUS__:") {
        Some((b, code_str)) => (b.to_string(), code_str.trim().parse::<u16>().unwrap_or(0)),
        None => (full, 200),
    };

    if !(200..300).contains(&status_code) {
        let detail = serde_json::from_str::<serde_json::Value>(&resp_body)
            .ok()
            .and_then(|v| {
                v.get("error")
                    .and_then(|e| e.get("message").or(Some(e)))
                    .or_else(|| v.get("message"))
                    .map(|m| m.as_str().map(ToString::to_string).unwrap_or_else(|| m.to_string()))
            })
            .unwrap_or_else(|| resp_body.chars().take(200).collect());
        return Err(format!("API Error (HTTP {status_code}): {detail}"));
    }

    Ok(resp_body)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "wordcraft_keys=info".into()),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState::new())
        .setup(|app| {
            let handle = app.handle().clone();
            if let (Some(win), Some(icon)) = (
                app.get_webview_window("main"),
                app.default_window_icon().cloned(),
            ) {
                let _ = win.set_icon(icon);
            }
            let _ = tray::setup_tray(&handle);

            let status = register_all_shortcuts(&handle);
            let state = handle.state::<AppState>();
            tauri::async_runtime::block_on(async {
                *state.hotkey_status.lock().await = status;
            });

            // Ensure WordCraft config enables local Control Server on startup,
            // and run a lightweight background watcher that auto-connects whenever
            // WordCraft is opened (from dock, .docx file, or our Launch button).
            let watcher_handle = handle.clone();
            tauri::async_runtime::spawn(async move {
                let st = watcher_handle.state::<AppState>();
                let default_port = st.launch_config.lock().await.port;
                let active_port = crate::wordcraft::launcher::ensure_wordcraft_agent_config(
                    default_port,
                )
                .unwrap_or(default_port);
                st.launch_config.lock().await.port = active_port;

                loop {
                    let is_connected = st.client.status().await.connected;
                    if !is_connected {
                        let port = st.launch_config.lock().await.port;
                        let candidates =
                            crate::wordcraft::launcher::discover_wordcraft_connections(port);
                        for (cand_port, tok) in candidates {
                            if st.client.connect(cand_port, Some(tok)).await.is_ok() {
                                let conn = st.client.status().await;
                                let _ = watcher_handle.emit("connection-changed", conn);
                                break;
                            }
                        }
                    } else if !st.client.check_alive_passive().await {
                        let conn = st.client.status().await;
                        let _ = watcher_handle.emit("connection-changed", conn);
                    }
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_status,
            launch_wordcraft,
            connect_wordcraft,
            disconnect_wordcraft,
            list_templates,
            set_active_template,
            import_template_json,
            get_counter,
            set_counter,
            reset_counter,
            get_shortcuts,
            execute_shortcut_action,
            preview_action_commands,
            set_shortcuts_enabled,
            set_always_on_top,
            set_ai_enabled,
            get_selected_text_range,
            apply_ai_edits,
            show_main_window,
            set_window_mode,
            start_window_drag,
            ai_http_post,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WordCraft Keys");
}
