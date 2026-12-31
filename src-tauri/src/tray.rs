use std::sync::atomic::Ordering;

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};

use crate::hotkeys::{register_all_shortcuts, unregister_all_shortcuts};
use crate::state::AppState;

pub fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let show_i = MenuItem::with_id(app, "show", "Buka WordCraft Keys", true, None::<&str>)?;
    let toggle_i = MenuItem::with_id(app, "toggle_shortcuts", "Pause / Resume Shortcuts", true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&show_i, &toggle_i, &quit_i])?;

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .tooltip("WordCraft Keys")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
            "toggle_shortcuts" => {
                let state = app.state::<AppState>();
                let prev = state.shortcuts_enabled.load(Ordering::SeqCst);
                let next = !prev;
                state.shortcuts_enabled.store(next, Ordering::SeqCst);
                if next {
                    let _ = register_all_shortcuts(app);
                } else {
                    unregister_all_shortcuts(app);
                }
                let _ = app.emit("shortcuts-toggled", next);
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.set_focus();
                }
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}
