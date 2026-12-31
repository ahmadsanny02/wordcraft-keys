use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::state::AppState;
use crate::templates::{build_commands_with_selection, ShortcutAction};

static LAST_FIRE_MS: AtomicU64 = AtomicU64::new(0);

fn should_debounce(window_ms: u64) -> bool {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let prev = LAST_FIRE_MS.load(Ordering::SeqCst);
    if now.saturating_sub(prev) < window_ms {
        return true;
    }
    LAST_FIRE_MS.store(now, Ordering::SeqCst);
    false
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutBinding {
    pub id: String,
    pub keys: String,
    pub label: String,
    pub category: String,
    pub description: String,
    pub action: ShortcutAction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyRuntimeStatus {
    pub enabled: bool,
    pub is_wayland: bool,
    pub registered_count: usize,
    pub failed_keys: Vec<String>,
}

fn binding(
    id: &str,
    keys: &str,
    label: &str,
    category: &str,
    description: &str,
    action: ShortcutAction,
) -> ShortcutBinding {
    ShortcutBinding {
        id: id.into(),
        keys: keys.into(),
        label: label.into(),
        category: category.into(),
        description: description.into(),
        action,
    }
}

/// Complete 53-shortcut catalog across 13 categories.
/// All keybindings are carefully chosen to avoid conflicts with Linux/GNOME,
/// Windows, macOS, browsers, and WordCraft's built-in shortcuts.
pub fn default_bindings() -> Vec<ShortcutBinding> {
    vec![
        // 1. Setup Dokumen (3)
        binding(
            "page_setup",
            "Alt+Shift+S",
            "Pengaturan Dokumen",
            "Setup Dokumen",
            "Atur A4, margin template (4-4-3-3 cm), font Times New Roman, styles & nomor halaman",
            ShortcutAction::PageSetup,
        ),
        binding(
            "export_pdf",
            "Ctrl+Alt+Shift+E",
            "Export ke PDF",
            "Setup Dokumen",
            "Export dokumen aktif ke PDF di folder Documents",
            ShortcutAction::ExportPdf,
        ),
        binding(
            "print_check",
            "Ctrl+Alt+Shift+P",
            "Print dengan Pengecekan",
            "Setup Dokumen",
            "Jalankan pengecekan strict (font/gambar) lalu buka dialog Print",
            ShortcutAction::PrintWithCheck,
        ),
        // 2. Heading Styles (13)
        binding("heading_1", "Ctrl+1", "Heading 1 (BAB / Chapter)", "Heading Styles", "BAB I / A. (otomatis atau format teks terblok di tempat)", ShortcutAction::Heading1),
        binding("heading_2", "Ctrl+2", "Heading 2 (Sub-Bab)", "Heading Styles", "Sub-Bab 1.1 / 1. (otomatis atau in-place)", ShortcutAction::Heading2),
        binding("heading_3", "Ctrl+3", "Heading 3 (Sub-Sub-Bab)", "Heading Styles", "Sub-Sub-Bab 1.1.1 / a.", ShortcutAction::Heading3),
        binding("heading_4", "Ctrl+4", "Heading 4", "Heading Styles", "Heading level 4 (1.1.1.1)", ShortcutAction::Heading4),
        binding("heading_5", "Ctrl+5", "Heading 5", "Heading Styles", "Heading level 5 (1.1.1.1.1)", ShortcutAction::Heading5),
        binding("heading_6", "Ctrl+6", "Heading 6", "Heading Styles", "Heading level 6", ShortcutAction::Heading6),
        binding("heading_7", "Ctrl+7", "Heading 7", "Heading Styles", "Heading level 7", ShortcutAction::Heading7),
        binding("heading_8", "Ctrl+8", "Heading 8", "Heading Styles", "Heading level 8", ShortcutAction::Heading8),
        binding("heading_9", "Ctrl+9", "Heading 9", "Heading Styles", "Heading level 9", ShortcutAction::Heading9),
        binding("text_normal_clear", "Ctrl+0", "Teks Normal (Tanpa Format)", "Heading Styles", "Kembalikan ke gaya Normal & bersihkan formatting karakter", ShortcutAction::TextNormalClear),
        binding("heading_no_bab", "Ctrl+Shift+1", "Title (Teks Non-Bab)", "Heading Styles", "Kata Pengantar, Lembar Pengesahan, Daftar Isi, dll.", ShortcutAction::HeadingNoBab),
        binding("subtitle", "Ctrl+Shift+2", "Subtitle (Teks Sub-Judul)", "Heading Styles", "Sub-judul seperti Abstrak / Abstract (Center, Bold Italic)", ShortcutAction::Subtitle),
        binding("insert_toc", "Alt+Shift+O", "Buat Daftar Isi", "Heading Styles", "Sisipkan Daftar Isi Times New Roman tanpa menimpa heading DAFTAR ISI", ShortcutAction::InsertToc),
        // 3. Body Styles (10)
        binding("body_1", "Alt+1", "Body 1 (Paragraf Utama)", "Body Styles", "Justify, spasi 1.5, first-line indent 1.25 cm", ShortcutAction::Paragraph1),
        binding("body_2", "Alt+2", "Body 2", "Body Styles", "Sejajar Sub-Bab (1.1) + first-line indent", ShortcutAction::Paragraph2),
        binding("body_3", "Alt+3", "Body 3", "Body Styles", "Sejajar Sub-Sub-Bab (1.1.1) + first-line indent", ShortcutAction::Paragraph3),
        binding("body_4", "Alt+4", "Body 4", "Body Styles", "Sejajar Heading 4 + first-line indent", ShortcutAction::Paragraph4),
        binding("body_5", "Alt+5", "Body 5", "Body Styles", "Paragraf level 5", ShortcutAction::Paragraph5),
        binding("body_6", "Alt+6", "Body 6", "Body Styles", "Paragraf level 6", ShortcutAction::Paragraph6),
        binding("body_7", "Alt+7", "Body 7", "Body Styles", "Paragraf level 7", ShortcutAction::Paragraph7),
        binding("body_8", "Alt+8", "Body 8", "Body Styles", "Paragraf level 8", ShortcutAction::Paragraph8),
        binding("body_9", "Alt+9", "Body 9", "Body Styles", "Paragraf level 9", ShortcutAction::Paragraph9),
        binding("body_0", "Alt+0", "Body 0 (Tanpa First-Line Indent)", "Body Styles", "Paragraf rata kiri-kanan tanpa menjorok baris pertama", ShortcutAction::ParagraphFlat),
        // 4. List Numbering (4)
        binding("list_num_1", "Ctrl+Alt+Shift+1", "List Numbering 1", "List Numbering", "Daftar bernomor level 1 (1., 2., 3.)", ShortcutAction::ListNumbering1),
        binding("list_num_2", "Ctrl+Alt+Shift+2", "List Numbering 2", "List Numbering", "Daftar bernomor level 2 (a., b., c.)", ShortcutAction::ListNumbering2),
        binding("list_num_3", "Ctrl+Alt+Shift+3", "List Numbering 3", "List Numbering", "Daftar bernomor level 3 (i., ii., iii.)", ShortcutAction::ListNumbering3),
        binding("cycle_num_fmt", "Alt+Shift+Q", "Ganti Format Nomor", "List Numbering", "Ganti siklus format: 1. → 1) → A. → a) → a. → i.", ShortcutAction::CycleNumberingFormat),
        // 5. Spelling Checker & Italic (2)
        binding("spelling_check", "Ctrl+Alt+Shift+K", "Koreksi Ejaan", "Spelling & Italic", "Jalankan pemeriksaan ejaan (WordCraft Spelling Check)", ShortcutAction::SpellingCheck),
        binding("italic_foreign", "Ctrl+Alt+Shift+I", "Italic Kata Inggris / Asing", "Spelling & Italic", "Cetak miring (Italic) teks/istilah asing yang sedang diblok", ShortcutAction::ItalicForeign),
        // 6. Caption Gambar (3)
        binding("caption_fig_2", "Alt+Shift+G", "Caption Gambar 2 Digit (Gambar 1.1)", "Caption Gambar", "Sisipkan 'Gambar <bab>.<n> ' rata tengah italic", ShortcutAction::CaptionFigure),
        binding("caption_fig_1", "Ctrl+Alt+Shift+G", "Caption Gambar 1 Digit (Gambar 1)", "Caption Gambar", "Sisipkan 'Gambar <n> ' rata tengah italic", ShortcutAction::CaptionFigure1Digit),
        binding("list_figures", "Ctrl+Alt+Shift+F", "Buat Daftar Gambar", "Caption Gambar", "Sisipkan Heading DAFTAR GAMBAR + daftar gambar otomatis", ShortcutAction::InsertListOfFigures),
        // 7. Caption Tabel (3)
        binding("caption_tbl_2", "Alt+Shift+C", "Caption Tabel 2 Digit (Tabel 1.1)", "Caption Tabel", "Sisipkan 'Tabel <bab>.<n> ' dengan Keep-with-Next", ShortcutAction::CaptionTable),
        binding("caption_tbl_1", "Ctrl+Alt+Shift+C", "Caption Tabel 1 Digit (Tabel 1)", "Caption Tabel", "Sisipkan 'Tabel <n> ' dengan Keep-with-Next", ShortcutAction::CaptionTable1Digit),
        binding("list_tables", "Ctrl+Alt+Shift+T", "Buat Daftar Tabel", "Caption Tabel", "Sisipkan Heading DAFTAR TABEL + daftar tabel otomatis", ShortcutAction::InsertListOfTables),
        // 8. Caption Lampiran (3)
        binding("caption_app_num", "Alt+Shift+V", "Caption Lampiran Angka (Lampiran 1, 2, 3)", "Caption Lampiran", "Heading LAMPIRAN 1, 2, 3 auto-increment", ShortcutAction::Appendix),
        binding("caption_app_alpha", "Ctrl+Alt+Shift+V", "Caption Lampiran Huruf (Lampiran A, B, C)", "Caption Lampiran", "Heading LAMPIRAN A, B, C auto-increment", ShortcutAction::AppendixLetter),
        binding("list_appendices", "Ctrl+Alt+Shift+L", "Buat Daftar Lampiran", "Caption Lampiran", "Sisipkan Heading DAFTAR LAMPIRAN + daftar lampiran otomatis", ShortcutAction::InsertListOfAppendices),
        // 9. Caption Lainnya (1)
        binding("caption_custom_form", "Alt+Shift+J", "Form Caption Lengkap (Peta, Bagan, Rumus)", "Caption Lainnya", "Buka form cepat untuk buat Caption & Daftar kustom", ShortcutAction::OpenCustomCaptionModal),
        // 10. Nomor Halaman (6)
        binding("page_num_combined", "Ctrl+Alt+Shift+O", "Halaman Kombinasi", "Nomor Halaman", "Aktifkan Different First Page + nomor bawah-tengah", ShortcutAction::PageNumberCombined),
        binding("page_num_roman", "Alt+Shift+Y", "Nomor Halaman Romawi (i, ii, iii)", "Nomor Halaman", "Format nomor halaman Romawi kecil di bawah tengah", ShortcutAction::PageNumberRoman),
        binding("page_num_arabic_bottom", "Alt+Shift+H", "Nomor Halaman Latin Bawah (1, 2, 3)", "Nomor Halaman", "Format nomor halaman Arab mulai 1 di bawah tengah", ShortcutAction::SectionBodyArabic),
        binding("page_num_arabic_top_right", "Ctrl+Alt+Shift+H", "Nomor Halaman Latin Kanan Atas", "Nomor Halaman", "Nomor halaman Arab di pojok kanan atas", ShortcutAction::PageNumberArabicTopRight),
        binding("section_new", "Ctrl+Alt+Shift+N", "Section Baru (Tanpa Halaman Kosong)", "Nomor Halaman", "Pisah section di posisi kursor (Continuous) tanpa menambah halaman kosong", ShortcutAction::SectionNew),
        binding("toggle_section_marks", "Ctrl+Alt+Shift+M", "Lihat Batas Section", "Nomor Halaman", "Tampilkan/sembunyikan tanda paragraf & batas section (¶)", ShortcutAction::ToggleSectionMarks),
        binding("reset_pages_breaks", "Ctrl+Alt+Shift+X", "Reset Semua Nomor Halaman & Break", "Nomor Halaman", "Hapus semua nomor halaman (header/footer), page break, dan section break", ShortcutAction::ResetPageNumbersAndBreaks),
        // 11. Update Daftar (1)
        binding("update_all_lists", "Alt+Shift+U", "Update Semua Daftar & Tabel", "Update Daftar", "Perbarui Daftar Isi, Daftar Gambar, Daftar Tabel sekaligus", ShortcutAction::UpdateAllLists),
        // 12. Daftar Pustaka (1)
        binding("bibliography", "Alt+Shift+B", "Daftar Pustaka (Urutkan A-Z & Menjorok)", "Daftar Pustaka", "Blok referensi: urutkan A-Z + Hanging Indent 1.25 cm; kosong: buat DAFTAR PUSTAKA", ShortcutAction::Bibliography),
        // 13. Bantuan & Lainnya (4)
        binding("show_shortcuts", "Alt+Shift+Z", "List Shortcut", "Bantuan & Lainnya", "Tampilkan & fokuskan jendela daftar shortcut WordCraft Keys", ShortcutAction::ShowShortcutList),
        binding("cycle_bab_template", "Alt+Shift+W", "Ubah Format BAB (Romawi / Latin)", "Bantuan & Lainnya", "Beralih cepat antara template Akademik Romawi ↔ Akademik Latin", ShortcutAction::CycleBabTemplate),
        binding("copy_format", "Ctrl+Alt+Shift+Y", "Copy Format", "Bantuan & Lainnya", "Salin format teks/paragraf yang dipilih", ShortcutAction::CopyFormat),
        binding("paste_format", "Ctrl+Alt+Shift+U", "Paste Format", "Bantuan & Lainnya", "Tempel format yang disalin ke teks terpilih", ShortcutAction::PasteFormat),
    ]
}

pub fn is_wayland_session() -> bool {
    std::env::var("XDG_SESSION_TYPE")
        .map(|v| v.eq_ignore_ascii_case("wayland"))
        .unwrap_or(false)
}

pub fn register_all_shortcuts(app: &AppHandle) -> HotkeyRuntimeStatus {
    let is_wayland = is_wayland_session();
    let bindings = default_bindings();
    let mut registered_count = 0usize;
    let mut failed_keys = Vec::new();

    let manager = app.global_shortcut();
    let _ = manager.unregister_all();

    for binding in bindings {
        let parsed: Result<Shortcut, _> = binding.keys.parse();
        let Ok(shortcut) = parsed else {
            failed_keys.push(binding.keys.clone());
            continue;
        };

        let action = binding.action.clone();
        let label = binding.label.clone();

        let res = manager.on_shortcut(shortcut, move |app_handle, _sc, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            if should_debounce(220) {
                return;
            }
            let handle = app_handle.clone();
            let action_clone = action.clone();
            let label_clone = label.clone();
            tauri::async_runtime::spawn(async move {
                let state = handle.state::<AppState>();
                if !state.shortcuts_enabled.load(Ordering::SeqCst) {
                    return;
                }

                // Handle UI-native actions directly without hitting WordCraft TCP
                match action_clone {
                    ShortcutAction::ShowShortcutList => {
                        if let Some(win) = handle.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                        return;
                    }
                    ShortcutAction::OpenCustomCaptionModal => {
                        if let Some(win) = handle.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                        let _ = handle.emit("open-custom-caption-modal", true);
                        return;
                    }
                    ShortcutAction::CycleBabTemplate => {
                        let new_tpl = {
                            let mut guard = state.templates.lock().await;
                            let ids: Vec<String> =
                                guard.list().iter().map(|t| t.id.clone()).collect();
                            let cur = guard.active_id().to_string();
                            let next_idx = ids
                                .iter()
                                .position(|id| id == &cur)
                                .map(|i| (i + 1) % ids.len())
                                .unwrap_or(0);
                            guard.set_active(&ids[next_idx]).ok().cloned()
                        };
                        if let Some(tpl) = new_tpl {
                            let _ = handle.emit("template-changed", tpl.id.clone());
                            let _ = handle.emit(
                                "shortcut-feedback",
                                serde_json::json!({ "ok": true, "label": format!("Template: {}", tpl.name) }),
                            );
                        }
                        return;
                    }
                    ShortcutAction::SpellingCheck if state.ai_enabled.load(Ordering::SeqCst) => {
                        let _ = handle.emit("ai-review-request", "spelling");
                        return;
                    }
                    ShortcutAction::ItalicForeign if state.ai_enabled.load(Ordering::SeqCst) => {
                        let _ = handle.emit("ai-review-request", "italic");
                        return;
                    }
                    _ => {}
                }

                if crate::templates::needs_custom_body_styles(&action_clone) {
                    let active_tpl = state.templates.lock().await.active().clone();
                    let force = action_clone == ShortcutAction::PageSetup;
                    state.client.ensure_custom_styles(&active_tpl, force).await;
                }

                let sel_ctx = state.client.get_selection_context().await;
                if action_clone == ShortcutAction::TextNormalClear {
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
                        &action_clone,
                        tpl_guard.active(),
                        &mut speculative,
                        sel_ctx.text.as_deref(),
                        sel_ctx.at_para_start,
                        sel_ctx.style_name.as_deref(),
                        sel_ctx.anchor.as_ref(),
                    );
                    (cmds, speculative)
                };

                // `insert.closeHeader` resets WordCraft's caret to page 1 (path [0]);
                // restore the user's exact body caret position immediately afterward.
                if commands.iter().any(|c| c.command == "insert.closeHeader") {
                    if let Some(pos) = sel_ctx.anchor.as_ref() {
                        if pos.get("story").and_then(|s| s.as_str()) == Some("body") {
                            commands.push(crate::wordcraft::WordCraftCommand::new(
                                "caret.set",
                                serde_json::json!({ "pos": pos }),
                            ));
                        }
                    }
                }

                match state.client.execute_batch(&commands).await {
                    Ok(_) => {
                        if crate::templates::should_auto_renumber(&action_clone) {
                            let active_tpl = state.templates.lock().await.active().clone();
                            state.client.renumber_headings_preserve_caret(&active_tpl).await;
                            if action_clone == ShortcutAction::UpdateAllLists {
                                let _ = state
                                    .client
                                    .execute_batch(&[
                                        crate::wordcraft::WordCraftCommand::update_toc(),
                                        crate::wordcraft::WordCraftCommand::update_figures(),
                                    ])
                                    .await;
                            }
                        }
                        *state.counter.lock().await = next_counter.clone();
                        let _ = handle.emit("counter-updated", next_counter);
                        let _ = handle.emit(
                            "shortcut-feedback",
                            serde_json::json!({ "ok": true, "label": label_clone }),
                        );
                    }
                    Err(e) => {
                        let conn_status = state.client.status().await;
                        let _ = handle.emit("connection-changed", conn_status);
                        let _ = handle.emit(
                            "shortcut-feedback",
                            serde_json::json!({ "ok": false, "label": label_clone, "error": e.to_string() }),
                        );
                    }
                }
            });
        });

        match res {
            Ok(()) => registered_count += 1,
            Err(_) => failed_keys.push(binding.keys.clone()),
        }
    }

    HotkeyRuntimeStatus {
        enabled: true,
        is_wayland,
        registered_count,
        failed_keys,
    }
}

pub fn unregister_all_shortcuts(app: &AppHandle) {
    let _ = app.global_shortcut().unregister_all();
}
