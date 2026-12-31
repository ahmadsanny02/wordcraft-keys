use serde::{Deserialize, Serialize};

use crate::wordcraft::WordCraftCommand;

use super::counter::DocumentCounter;
use super::schema::{FrontMatterKind, HeadingRule, ParagraphRule, TemplateConfig};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ShortcutAction {
    // Setup Dokumen
    PageSetup,
    ExportPdf,
    PrintWithCheck,

    // Heading Styles (1..9, Normal Clear, Title Non-Bab, Subtitle, Daftar Isi)
    HeadingNoBab,
    Subtitle,
    Heading1,
    Heading2,
    Heading3,
    Heading4,
    Heading5,
    Heading6,
    Heading7,
    Heading8,
    Heading9,
    TextNormalClear,
    InsertToc,

    // Body Styles (0..9)
    ParagraphFlat,
    Paragraph1,
    Paragraph2,
    Paragraph3,
    Paragraph4,
    Paragraph5,
    Paragraph6,
    Paragraph7,
    Paragraph8,
    Paragraph9,

    // List Numbering
    ListNumbering1,
    ListNumbering2,
    ListNumbering3,
    CycleNumberingFormat,

    // Spelling & Italic
    SpellingCheck,
    ItalicForeign,

    // Caption Gambar
    CaptionFigure,
    CaptionFigure1Digit,
    InsertListOfFigures,

    // Caption Tabel
    CaptionTable,
    CaptionTable1Digit,
    InsertListOfTables,

    // Caption Lampiran
    Appendix,
    AppendixLetter,
    InsertListOfAppendices,

    // Caption Lainnya (Custom)
    OpenCustomCaptionModal,
    CustomCaption { label: String, two_digit: bool },
    InsertCustomList { label: String },

    // Nomor Halaman & Section
    PageNumberCombined,
    PageNumberRoman,
    SectionBodyArabic,
    PageNumberArabicTopRight,
    SectionNew,
    ToggleSectionMarks,
    ResetPageNumbersAndBreaks,

    // Update Daftar
    UpdateAllLists,

    // Daftar Pustaka
    Bibliography,

    // Bagian Awal Quick Picker
    FrontMatter { kind: FrontMatterKind },

    // Bantuan & Lainnya
    ShowShortcutList,
    CycleBabTemplate,
    CopyFormat,
    PasteFormat,
}

/// Pure function that advances counters as needed and builds the exact sequence
/// of verified WordCraft `0.22.0` commands for the given action and template.
pub fn build_commands(
    action: &ShortcutAction,
    tpl: &TemplateConfig,
    counter: &mut DocumentCounter,
) -> Vec<WordCraftCommand> {
    build_commands_with_selection(action, tpl, counter, None, false, None, None)
}

/// Like [`build_commands`], but aware of any currently selected (blocked) raw text,
/// whether the caret is at paragraph offset 0, the paragraph's current style name,
/// and the exact caret anchor `{ off, path, story }`.
pub fn build_commands_with_selection(
    action: &ShortcutAction,
    tpl: &TemplateConfig,
    counter: &mut DocumentCounter,
    selected_text: Option<&str>,
    at_para_start: bool,
    current_style: Option<&str>,
    anchor: Option<&serde_json::Value>,
) -> Vec<WordCraftCommand> {
    let sel = selected_text.map(str::trim).filter(|s| !s.is_empty());
    match action {
        ShortcutAction::HeadingNoBab => apply_heading_rule(&tpl.heading_no_bab, None, sel),
        ShortcutAction::Subtitle => build_subtitle(tpl, sel),
        ShortcutAction::TextNormalClear => vec![
            WordCraftCommand::style_normal(),
            WordCraftCommand::clear_formatting(),
        ],
        ShortcutAction::Heading1 => {
            let chap = counter.next_chapter();
            if let Some(rule) = tpl.heading_for_level(1) {
                let chap_fmt = DocumentCounter::format_number(chap, &rule.numbering);
                let prefix = rule
                    .prefix_template
                    .replace("{chap_fmt}", &chap_fmt)
                    .replace("{chap}", &chap.to_string());
                apply_heading_rule(rule, Some(prefix), sel)
            } else {
                vec![]
            }
        }
        ShortcutAction::Heading2 => {
            let (chap, sub1) = counter.next_sub1();
            if let Some(rule) = tpl.heading_for_level(2) {
                let sub1_fmt = DocumentCounter::format_number(sub1, &rule.numbering);
                let prefix = rule
                    .prefix_template
                    .replace("{chap}", &chap.to_string())
                    .replace("{sub1_fmt}", &sub1_fmt)
                    .replace("{sub1}", &sub1.to_string());
                apply_heading_rule(rule, Some(prefix), sel)
            } else {
                vec![]
            }
        }
        ShortcutAction::Heading3 => {
            let (chap, sub1, sub2) = counter.next_sub2();
            if let Some(rule) = tpl.heading_for_level(3) {
                let sub2_fmt = DocumentCounter::format_number(sub2, &rule.numbering);
                let prefix = rule
                    .prefix_template
                    .replace("{chap}", &chap.to_string())
                    .replace("{sub1}", &sub1.to_string())
                    .replace("{sub2_fmt}", &sub2_fmt)
                    .replace("{sub2}", &sub2.to_string());
                apply_heading_rule(rule, Some(prefix), sel)
            } else {
                vec![]
            }
        }
        ShortcutAction::Heading4 => {
            let (chap, sub1, sub2, sub3) = counter.next_sub3();
            if let Some(rule) = tpl.heading_for_level(4) {
                let sub3_fmt = DocumentCounter::format_number(sub3, &rule.numbering);
                let prefix = rule
                    .prefix_template
                    .replace("{chap}", &chap.to_string())
                    .replace("{sub1}", &sub1.to_string())
                    .replace("{sub2}", &sub2.to_string())
                    .replace("{sub3_fmt}", &sub3_fmt)
                    .replace("{sub3}", &sub3.to_string());
                apply_heading_rule(rule, Some(prefix), sel)
            } else {
                vec![]
            }
        }
        ShortcutAction::Heading5 => build_deep_heading(5, tpl, counter, sel),
        ShortcutAction::Heading6 => build_deep_heading(6, tpl, counter, sel),
        ShortcutAction::Heading7 => build_deep_heading(7, tpl, counter, sel),
        ShortcutAction::Heading8 => build_deep_heading(8, tpl, counter, sel),
        ShortcutAction::Heading9 => build_deep_heading(9, tpl, counter, sel),

        ShortcutAction::ParagraphFlat => apply_body_level(0, tpl),
        ShortcutAction::Paragraph1 => apply_body_level(1, tpl),
        ShortcutAction::Paragraph2 => apply_body_level(2, tpl),
        ShortcutAction::Paragraph3 => apply_body_level(3, tpl),
        ShortcutAction::Paragraph4 => apply_body_level(4, tpl),
        ShortcutAction::Paragraph5 => apply_body_level(5, tpl),
        ShortcutAction::Paragraph6 => apply_body_level(6, tpl),
        ShortcutAction::Paragraph7 => apply_body_level(7, tpl),
        ShortcutAction::Paragraph8 => apply_body_level(8, tpl),
        ShortcutAction::Paragraph9 => apply_body_level(9, tpl),

        ShortcutAction::ListNumbering1 => vec![
            WordCraftCommand::numbering("numbered"),
            WordCraftCommand::list_level(0),
        ],
        ShortcutAction::ListNumbering2 => vec![
            WordCraftCommand::numbering("lowerLetterDot"),
            WordCraftCommand::list_level(1),
        ],
        ShortcutAction::ListNumbering3 => vec![
            WordCraftCommand::numbering("lowerRoman"),
            WordCraftCommand::list_level(2),
        ],
        ShortcutAction::CycleNumberingFormat => {
            let fmt = counter.cycle_list_format();
            vec![WordCraftCommand::numbering(fmt)]
        }

        ShortcutAction::SpellingCheck => vec![WordCraftCommand::spelling_check()],
        ShortcutAction::ItalicForeign => vec![WordCraftCommand::italic(true)],

        ShortcutAction::Bibliography => build_bibliography(tpl, sel),
        ShortcutAction::Appendix => build_appendix(tpl, counter, false, sel, anchor),
        ShortcutAction::AppendixLetter => build_appendix(tpl, counter, true, sel, anchor),
        ShortcutAction::InsertListOfAppendices => {
            build_list_of_captions(tpl, "DAFTAR LAMPIRAN", "Lampiran", sel)
        }

        ShortcutAction::CaptionFigure => build_caption(tpl, counter, true, true, sel, anchor),
        ShortcutAction::CaptionFigure1Digit => build_caption(tpl, counter, true, false, sel, anchor),
        ShortcutAction::InsertListOfFigures => {
            build_list_of_captions(tpl, "DAFTAR GAMBAR", &tpl.captions.figure_label, sel)
        }

        ShortcutAction::CaptionTable => build_caption(tpl, counter, false, true, sel, anchor),
        ShortcutAction::CaptionTable1Digit => build_caption(tpl, counter, false, false, sel, anchor),
        ShortcutAction::InsertListOfTables => {
            build_list_of_captions(tpl, "DAFTAR TABEL", &tpl.captions.table_label, sel)
        }

        ShortcutAction::CustomCaption { label, two_digit } => {
            build_custom_caption(tpl, counter, label, *two_digit, sel, anchor)
        }
        ShortcutAction::InsertCustomList { label } => {
            let title = format!("DAFTAR {}", label.to_uppercase());
            build_list_of_captions(tpl, &title, label, sel)
        }

        ShortcutAction::InsertToc => build_insert_toc(tpl, sel),
        ShortcutAction::FrontMatter { kind } => build_front_matter(tpl, kind),

        ShortcutAction::PageSetup => build_page_setup(tpl),
        ShortcutAction::ExportPdf => {
            let out_path = default_pdf_export_path();
            vec![WordCraftCommand::export_pdf(out_path)]
        }
        ShortcutAction::PrintWithCheck => vec![
            WordCraftCommand::strict_report(),
            WordCraftCommand::print_document(),
        ],

        ShortcutAction::PageNumberCombined => vec![
            WordCraftCommand::different_first_page(),
            WordCraftCommand::page_number_format(&tpl.page_setup.body_page_number, Some(1)),
            WordCraftCommand::insert_page_number("bottom", "center"),
            WordCraftCommand::empty("insert.closeHeader"),
        ],
        ShortcutAction::PageNumberRoman => vec![
            WordCraftCommand::page_number_format("lowerRoman", Some(1)),
            WordCraftCommand::insert_page_number("bottom", "center"),
            WordCraftCommand::empty("insert.closeHeader"),
        ],
        ShortcutAction::SectionBodyArabic => vec![
            WordCraftCommand::page_number_format(&tpl.page_setup.body_page_number, Some(1)),
            WordCraftCommand::insert_page_number("bottom", "center"),
            WordCraftCommand::empty("insert.closeHeader"),
        ],
        ShortcutAction::PageNumberArabicTopRight => vec![
            WordCraftCommand::page_number_format(&tpl.page_setup.body_page_number, None),
            WordCraftCommand::insert_page_number("top", "right"),
            WordCraftCommand::empty("insert.closeHeader"),
        ],
        ShortcutAction::SectionNew => {
            if at_para_start && sel.is_none() {
                // Replace the preceding Page Break with a true Section Break (Next Page)
                // and immediately restore the heading's style & alignment so it stays
                // centered and visible in the Navigation Pane!
                let mut cmds = vec![
                    WordCraftCommand::empty("text.backspace"),
                    WordCraftCommand::section_break_next_page(),
                ];
                if let Some(style) = current_style {
                    cmds.push(WordCraftCommand::new(
                        "para.style",
                        serde_json::json!({ "style": style }),
                    ));
                    if style.eq_ignore_ascii_case("Heading 1")
                        || style.eq_ignore_ascii_case("Title")
                        || style.eq_ignore_ascii_case("Subtitle")
                    {
                        cmds.push(WordCraftCommand::align(&tpl.heading_no_bab.align));
                    }
                }
                cmds
            } else {
                vec![WordCraftCommand::section_break_next_page()]
            }
        }
        ShortcutAction::ToggleSectionMarks => vec![WordCraftCommand::toggle_marks()],
        ShortcutAction::ResetPageNumbersAndBreaks => vec![
            WordCraftCommand::collapse_selection(false),
            WordCraftCommand::replace_all("^b", ""),
            WordCraftCommand::replace_all("^m", ""),
            WordCraftCommand::empty("select.all"),
            WordCraftCommand::new("para.pageBreakBefore", serde_json::json!({ "value": false })),
            WordCraftCommand::collapse_selection(false),
            WordCraftCommand::remove_header(),
            WordCraftCommand::remove_footer(),
            WordCraftCommand::reset_page_number_format(),
        ],

        ShortcutAction::UpdateAllLists => vec![
            WordCraftCommand::update_toc(),
            WordCraftCommand::update_figures(),
        ],

        ShortcutAction::CopyFormat => vec![WordCraftCommand::copy_format()],
        ShortcutAction::PasteFormat => vec![WordCraftCommand::paste_format()],

        // UI-only actions handled by Tauri window/state layer
        ShortcutAction::ShowShortcutList
        | ShortcutAction::CycleBabTemplate
        | ShortcutAction::OpenCustomCaptionModal => vec![],
    }
}

fn already_has_heading_prefix(selected: &str, rule: &HeadingRule) -> bool {
    let trimmed = selected.trim();
    let upper = trimmed.to_uppercase();
    if rule.level == 1 {
        if upper.starts_with("BAB ") || upper == "BAB" {
            return true;
        }
        // e.g. "A. PENDAHULUAN"
        let bytes = trimmed.as_bytes();
        if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && (bytes[1] == b'.' || bytes[1] == b')') {
            return true;
        }
        return false;
    }
    // Level 2..4: e.g. "1.1 ", "1. ", "a. ", "1) "
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 2 && (bytes[0].is_ascii_digit() || bytes[0].is_ascii_alphabetic()) {
        if bytes[1] == b'.' || bytes[1] == b')' {
            return true;
        }
    }
    false
}

fn apply_heading_rule(
    rule: &HeadingRule,
    prefix: Option<String>,
    selected_text: Option<&str>,
) -> Vec<WordCraftCommand> {
    let mut cmds = Vec::new();

    // Apply the Heading style first. Do NOT set a direct `para.pageBreakBefore: true`
    // override on Heading 1 (that property belongs to the Heading 1 style with `next: "Normal"`
    // so pressing Enter after a BAB title drops cleanly to Normal on the SAME page!).
    cmds.push(WordCraftCommand::style_heading(rule.level));
    if rule.level == 1 && prefix.is_none() {
        cmds.push(WordCraftCommand::new(
            "para.pageBreakBefore",
            serde_json::json!({ "value": false }),
        ));
    }
    cmds.push(WordCraftCommand::align(&rule.align));
    cmds.push(WordCraftCommand::indents_cm(rule.left_indent_cm, 0.0, 0.0));
    cmds.push(WordCraftCommand::line_spacing(rule.line_spacing));
    cmds.push(WordCraftCommand::spacing_pt(
        rule.space_before_pt,
        rule.space_after_pt,
    ));
    cmds.push(WordCraftCommand::keep_next(true));
    cmds.push(WordCraftCommand::font_name(&rule.font));
    cmds.push(WordCraftCommand::font_size(rule.size_pt));
    cmds.push(WordCraftCommand::font_color("#000000"));
    cmds.push(WordCraftCommand::bold(rule.bold));
    cmds.push(WordCraftCommand::italic(rule.italic));
    if rule.uppercase {
        cmds.push(WordCraftCommand::all_caps());
    }

    if let Some(p) = prefix {
        if !p.is_empty() {
            if let Some(sel) = selected_text {
                // Convert selected raw text in-place:
                // - If it already has a prefix (e.g. "BAB I" or "1.1 Latar Belakang"),
                //   keep the text untouched (just styled as Heading).
                // - Otherwise, collapse to start of selection and prepend the prefix
                //   so the user's title text is preserved!
                if !already_has_heading_prefix(sel, rule) {
                    cmds.push(WordCraftCommand::collapse_selection(false));
                    cmds.push(WordCraftCommand::insert_text(p));
                    if rule.newline_after_prefix {
                        // Use soft line break (Shift+Enter) so "BAB I" and its title
                        // remain ONE clean entry in Navigation Pane & Table of Contents!
                        cmds.push(WordCraftCommand::empty("text.lineBreak"));
                    }
                }
            } else {
                cmds.push(WordCraftCommand::insert_text(p));
                if rule.newline_after_prefix {
                    cmds.push(WordCraftCommand::empty("text.lineBreak"));
                }
            }
        }
    }
    cmds
}

fn apply_paragraph_rule(rule: &ParagraphRule) -> Vec<WordCraftCommand> {
    let style_name = format!("Body {}", rule.level);
    vec![
        WordCraftCommand::apply_style(style_name),
        WordCraftCommand::new("para.pageBreakBefore", serde_json::json!({ "value": false })),
        WordCraftCommand::align(&rule.align),
        WordCraftCommand::indents_cm(
            rule.left_indent_cm,
            rule.right_indent_cm,
            rule.first_line_indent_cm,
        ),
        WordCraftCommand::line_spacing(rule.line_spacing),
        WordCraftCommand::spacing_pt(rule.space_before_pt, rule.space_after_pt),
        WordCraftCommand::font_name(&rule.font),
        WordCraftCommand::font_size(rule.size_pt),
        WordCraftCommand::font_color("#000000"),
        WordCraftCommand::bold(false),
        WordCraftCommand::italic(false),
    ]
}

/// Build `styles.create` + `styles.modify` + `styles.addToGallery` commands for
/// `Body 0`..`Body 9` and `Daftar Pustaka`, skipping `styles.create` for any style
/// already present in `existing_names`.
pub fn build_custom_body_styles(
    tpl: &TemplateConfig,
    existing_names: &std::collections::HashSet<String>,
) -> Vec<WordCraftCommand> {
    let cm = crate::wordcraft::commands::cm_to_pt;
    let mut cmds = Vec::new();

    for lvl in 0..=9u8 {
        let name = format!("Body {lvl}");
        if !existing_names.contains(&name) {
            cmds.push(WordCraftCommand::create_style(&name, "Normal"));
        }
        let rule = tpl.paragraph_for_level(lvl).cloned().unwrap_or_else(|| {
            let left_cm = if lvl == 0 {
                0.0
            } else {
                0.25 + 0.5 * (lvl.saturating_sub(1) as f64)
            };
            ParagraphRule {
                level: lvl,
                label: name.clone(),
                font: tpl.page_setup.default_font.clone(),
                size_pt: tpl.page_setup.default_size_pt,
                align: "justify".into(),
                left_indent_cm: left_cm,
                right_indent_cm: 0.0,
                first_line_indent_cm: if lvl == 0 { 0.0 } else { 1.25 },
                line_spacing: 1.5,
                space_before_pt: 0.0,
                space_after_pt: 6.0,
            }
        });
        cmds.push(WordCraftCommand::modify_style_full(
            &name,
            serde_json::json!({ "font": rule.font, "size": rule.size_pt, "bold": false, "italic": false, "color": "#000000" }),
            serde_json::json!({
                "align": rule.align,
                "indentLeft": cm(rule.left_indent_cm),
                "indentRight": cm(rule.right_indent_cm),
                "indentFirst": cm(rule.first_line_indent_cm),
                "spaceBefore": rule.space_before_pt,
                "spaceAfter": rule.space_after_pt,
                "lineSpacing": { "rule": "multiple", "value": rule.line_spacing },
                "pageBreakBefore": false
            }),
        ));
        if (1..=4).contains(&lvl) {
            cmds.push(WordCraftCommand::add_style_to_gallery(&name));
        }
    }

    let bib = &tpl.bibliography;
    let bib_name = "Daftar Pustaka";
    if !existing_names.contains(bib_name) {
        cmds.push(WordCraftCommand::create_style(bib_name, "Normal"));
    }
    cmds.push(WordCraftCommand::modify_style_full(
        bib_name,
        serde_json::json!({ "font": bib.font, "size": bib.size_pt, "bold": false, "italic": false, "color": "#000000" }),
        serde_json::json!({
            "align": "justify",
            "indentLeft": cm(bib.hanging_indent_cm),
            "indentRight": 0.0,
            "indentFirst": -cm(bib.hanging_indent_cm),
            "spaceBefore": 0.0,
            "spaceAfter": bib.space_after_pt,
            "lineSpacing": { "rule": "multiple", "value": bib.line_spacing },
            "pageBreakBefore": false
        }),
    ));
    cmds.push(WordCraftCommand::add_style_to_gallery(bib_name));

    cmds
}

pub fn needs_custom_body_styles(action: &ShortcutAction) -> bool {
    matches!(
        action,
        ShortcutAction::PageSetup
            | ShortcutAction::ParagraphFlat
            | ShortcutAction::Paragraph1
            | ShortcutAction::Paragraph2
            | ShortcutAction::Paragraph3
            | ShortcutAction::Paragraph4
            | ShortcutAction::Paragraph5
            | ShortcutAction::Paragraph6
            | ShortcutAction::Paragraph7
            | ShortcutAction::Paragraph8
            | ShortcutAction::Paragraph9
            | ShortcutAction::Bibliography
    )
}

fn default_pdf_export_path() -> String {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let base = directories::UserDirs::new()
        .and_then(|u| u.document_dir().map(|p| p.to_path_buf()))
        .unwrap_or_else(std::env::temp_dir);
    base.join(format!("WordCraft-Export-{ts}.pdf"))
        .to_string_lossy()
        .to_string()
}

fn build_subtitle(tpl: &TemplateConfig, selected_text: Option<&str>) -> Vec<WordCraftCommand> {
    let rule = HeadingRule {
        level: 2,
        label: "Subtitle".into(),
        prefix_template: String::new(),
        numbering: super::schema::NumberingScheme::None,
        font: tpl.heading_no_bab.font.clone(),
        size_pt: tpl.page_setup.default_size_pt,
        bold: true,
        italic: true,
        uppercase: false,
        align: "center".into(),
        left_indent_cm: 0.0,
        space_before_pt: 0.0,
        space_after_pt: 12.0,
        line_spacing: 1.5,
        page_break_before: false,
        newline_after_prefix: false,
    };
    apply_heading_rule(&rule, None, selected_text)
}

fn build_deep_heading(
    level: u8,
    tpl: &TemplateConfig,
    counter: &mut DocumentCounter,
    selected_text: Option<&str>,
) -> Vec<WordCraftCommand> {
    let parts = counter.next_deep_heading(level);
    let prefix = format!(
        "{}\t",
        parts
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(".")
    );
    let rule = HeadingRule {
        level,
        label: format!("Heading {level}"),
        prefix_template: prefix.clone(),
        numbering: super::schema::NumberingScheme::Decimal,
        font: tpl.page_setup.default_font.clone(),
        size_pt: tpl.page_setup.default_size_pt,
        bold: true,
        italic: false,
        uppercase: false,
        align: "left".into(),
        left_indent_cm: 0.0,
        space_before_pt: 6.0,
        space_after_pt: 4.0,
        line_spacing: 1.5,
        page_break_before: false,
        newline_after_prefix: false,
    };
    apply_heading_rule(&rule, Some(prefix), selected_text)
}

fn apply_body_level(level: u8, tpl: &TemplateConfig) -> Vec<WordCraftCommand> {
    if let Some(rule) = tpl.paragraph_for_level(level) {
        return apply_paragraph_rule(rule);
    }
    // Dynamic Body 5..9: increment left indent by 0.5 cm per level
    let left_cm = if level == 0 {
        0.0
    } else {
        0.25 + 0.5 * (level.saturating_sub(1) as f64)
    };
    let rule = ParagraphRule {
        level,
        label: format!("Body {level}"),
        font: tpl.page_setup.default_font.clone(),
        size_pt: tpl.page_setup.default_size_pt,
        align: "justify".into(),
        left_indent_cm: left_cm,
        right_indent_cm: 0.0,
        first_line_indent_cm: if level == 0 { 0.0 } else { 1.25 },
        line_spacing: 1.5,
        space_before_pt: 0.0,
        space_after_pt: 6.0,
    };
    apply_paragraph_rule(&rule)
}

fn build_bibliography(tpl: &TemplateConfig, selected_text: Option<&str>) -> Vec<WordCraftCommand> {
    let bib = &tpl.bibliography;
    let mut cmds = Vec::new();

    if selected_text.is_some() {
        // When references are selected: sort A-Z + apply APA hanging indent & single spacing in-place!
        cmds.push(WordCraftCommand::sort_paragraphs(false));
    } else {
        if bib.page_break_before {
            cmds.push(WordCraftCommand::page_break());
        }
        cmds.push(WordCraftCommand::style_heading(1));
        cmds.push(WordCraftCommand::align("center"));
        cmds.push(WordCraftCommand::font_name(&tpl.heading_no_bab.font));
        cmds.push(WordCraftCommand::font_size(tpl.heading_no_bab.size_pt));
        cmds.push(WordCraftCommand::font_color("#000000"));
        cmds.push(WordCraftCommand::bold(true));
        cmds.push(WordCraftCommand::spacing_pt(0.0, 12.0));
        cmds.push(WordCraftCommand::insert_text(&bib.heading_title));
        cmds.push(WordCraftCommand::new_paragraph());
    }

    // Formatting entri Daftar Pustaka: Hanging Indent (left = +1.25cm, firstLine = -1.25cm)
    cmds.push(WordCraftCommand::apply_style("Daftar Pustaka"));
    cmds.push(WordCraftCommand::align("justify"));
    cmds.push(WordCraftCommand::indents_cm(
        bib.hanging_indent_cm,
        0.0,
        -bib.hanging_indent_cm,
    ));
    cmds.push(WordCraftCommand::line_spacing(bib.line_spacing));
    cmds.push(WordCraftCommand::spacing_pt(0.0, bib.space_after_pt));
    cmds.push(WordCraftCommand::font_name(&bib.font));
    cmds.push(WordCraftCommand::font_size(bib.size_pt));
    cmds.push(WordCraftCommand::font_color("#000000"));
    cmds.push(WordCraftCommand::bold(false));
    cmds.push(WordCraftCommand::italic(false));
    cmds
}

fn build_appendix(
    tpl: &TemplateConfig,
    counter: &mut DocumentCounter,
    force_letter: bool,
    selected_text: Option<&str>,
    _anchor: Option<&serde_json::Value>,
) -> Vec<WordCraftCommand> {
    let app = &tpl.appendix;
    let num = counter.next_appendix();
    let format = if force_letter { "ALPHABETIC" } else { "ARABIC" };

    let mut cmds = Vec::new();
    if selected_text.is_some() {
        cmds.push(WordCraftCommand::empty("text.delete"));
    }
    // Pass empty `text` so WordCraft omits the ":" colon!
    cmds.push(WordCraftCommand::insert_caption_full(
        &app.prefix,
        "",
        "above",
        format,
        None,
        None,
    ));
    if num == 1 {
        cmds.push(WordCraftCommand::empty("caret.home"));
        for _ in 0..(app.prefix.chars().count() + 1) {
            cmds.push(WordCraftCommand::empty("caret.right"));
        }
        cmds.push(WordCraftCommand::new(
            "fields.setCode",
            serde_json::json!({ "code": format!("SEQ {} \\* {} \\r 1", app.prefix, format) }),
        ));
    }
    cmds.extend([
        WordCraftCommand::empty("select.paragraph"),
        WordCraftCommand::style_heading(2),
        WordCraftCommand::new("para.pageBreakBefore", serde_json::json!({ "value": false })),
        WordCraftCommand::align(&app.align),
        WordCraftCommand::indents_cm(0.0, 0.0, 0.0),
        WordCraftCommand::line_spacing(1.5),
        WordCraftCommand::spacing_pt(12.0, 6.0),
        WordCraftCommand::keep_next(true),
        WordCraftCommand::font_name(&app.font),
        WordCraftCommand::font_size(app.size_pt),
        WordCraftCommand::font_color("#000000"),
        WordCraftCommand::bold(app.bold),
        WordCraftCommand::italic(false),
        WordCraftCommand::collapse_selection(true),
        WordCraftCommand::insert_text(".\t"),
    ]);
    if let Some(sel) = selected_text {
        cmds.push(WordCraftCommand::insert_text(sel.trim()));
    }
    cmds
}

fn build_caption(
    tpl: &TemplateConfig,
    counter: &mut DocumentCounter,
    is_figure: bool,
    two_digit: bool,
    selected_text: Option<&str>,
    _anchor: Option<&serde_json::Value>,
) -> Vec<WordCraftCommand> {
    let cap = &tpl.captions;
    let (chap, seq) = if is_figure {
        counter.next_figure()
    } else {
        counter.next_table()
    };
    let label = if is_figure {
        &cap.figure_label
    } else {
        &cap.table_label
    };
    let position = if is_figure { "below" } else { "above" };

    let mut cmds = Vec::new();
    if selected_text.is_some() {
        cmds.push(WordCraftCommand::empty("text.delete"));
    }
    // Pass empty `text` so WordCraft does NOT insert a ":" colon.
    cmds.push(WordCraftCommand::insert_caption_full(
        label,
        "",
        position,
        "ARABIC",
        None,
        None,
    ));
    if two_digit {
        cmds.push(WordCraftCommand::empty("caret.home"));
        for _ in 0..(label.chars().count() + 1) {
            cmds.push(WordCraftCommand::empty("caret.right"));
        }
        if seq == 1 {
            cmds.push(WordCraftCommand::new(
                "fields.setCode",
                serde_json::json!({ "code": format!("SEQ {label} \\* ARABIC \\r 1") }),
            ));
        }
        cmds.push(WordCraftCommand::insert_text(format!(
            "{chap}{}",
            cap.separator
        )));
    }
    cmds.extend([
        WordCraftCommand::empty("select.paragraph"),
        WordCraftCommand::apply_style("Caption"),
        WordCraftCommand::font_color("#000000"),
        WordCraftCommand::italic(cap.italic),
        WordCraftCommand::bold(true),
        WordCraftCommand::collapse_selection(true),
        WordCraftCommand::bold(false),
        WordCraftCommand::insert_text(" "),
    ]);
    if let Some(sel) = selected_text {
        cmds.push(WordCraftCommand::insert_text(sel.trim()));
    }
    if !is_figure {
        cmds.push(WordCraftCommand::keep_next(true));
    }
    cmds
}

fn build_custom_caption(
    tpl: &TemplateConfig,
    counter: &mut DocumentCounter,
    label: &str,
    two_digit: bool,
    selected_text: Option<&str>,
    _anchor: Option<&serde_json::Value>,
) -> Vec<WordCraftCommand> {
    let cap = &tpl.captions;
    let (chap, seq) = counter.next_figure();

    let mut cmds = Vec::new();
    if selected_text.is_some() {
        cmds.push(WordCraftCommand::empty("text.delete"));
    }
    cmds.push(WordCraftCommand::insert_caption_full(
        label,
        "",
        "below",
        "ARABIC",
        None,
        None,
    ));
    if two_digit {
        cmds.push(WordCraftCommand::empty("caret.home"));
        for _ in 0..(label.chars().count() + 1) {
            cmds.push(WordCraftCommand::empty("caret.right"));
        }
        if seq == 1 {
            cmds.push(WordCraftCommand::new(
                "fields.setCode",
                serde_json::json!({ "code": format!("SEQ {label} \\* ARABIC \\r 1") }),
            ));
        }
        cmds.push(WordCraftCommand::insert_text(format!(
            "{chap}{}",
            cap.separator
        )));
    }
    cmds.extend([
        WordCraftCommand::empty("select.paragraph"),
        WordCraftCommand::apply_style("Caption"),
        WordCraftCommand::font_color("#000000"),
        WordCraftCommand::italic(cap.italic),
        WordCraftCommand::bold(true),
        WordCraftCommand::collapse_selection(true),
        WordCraftCommand::bold(false),
        WordCraftCommand::insert_text(" "),
    ]);
    if let Some(sel) = selected_text {
        cmds.push(WordCraftCommand::insert_text(sel.trim()));
    }
    cmds
}

fn build_list_of_captions(
    tpl: &TemplateConfig,
    _heading_title: &str,
    caption_label: &str,
    selected_text: Option<&str>,
) -> Vec<WordCraftCommand> {
    let mut cmds = build_toc_style_commands(tpl);
    if selected_text.is_some() {
        // Keep the user's selected heading (e.g. "DAFTAR GAMBAR" / "DAFTAR TABEL" / "DAFTAR LAMPIRAN")
        // intact as Heading 1 on the same page, then insert the generated list directly below it.
        cmds.extend(apply_heading_rule(&tpl.heading_no_bab, None, selected_text));
        cmds.push(WordCraftCommand::collapse_selection(true));
        cmds.push(WordCraftCommand::new_paragraph());
        cmds.push(WordCraftCommand::style_normal());
        cmds.push(WordCraftCommand::new(
            "para.pageBreakBefore",
            serde_json::json!({ "value": false }),
        ));
    }
    cmds.push(WordCraftCommand::insert_table_of_figures(caption_label));
    cmds
}

fn build_toc_style_commands(tpl: &TemplateConfig) -> Vec<WordCraftCommand> {
    let ps = &tpl.page_setup;
    let cm = crate::wordcraft::commands::cm_to_pt;
    vec![
        WordCraftCommand::modify_style_full(
            "TOC Heading",
            serde_json::json!({ "font": ps.default_font, "size": 6.0, "bold": false, "color": "#000000" }),
            serde_json::json!({ "align": "left", "indentLeft": 0.0, "indentFirst": 0.0, "spaceBefore": 0.0, "spaceAfter": 0.0, "lineSpacing": { "rule": "multiple", "value": 1.0 }, "pageBreakBefore": false, "keepNext": false }),
        ),
        WordCraftCommand::modify_style_full(
            "TOC 1",
            serde_json::json!({ "font": ps.default_font, "size": ps.default_size_pt, "bold": false, "color": "#000000" }),
            serde_json::json!({ "align": "left", "indentLeft": 0.0, "indentFirst": 0.0, "spaceBefore": 2.0, "spaceAfter": 2.0, "lineSpacing": { "rule": "multiple", "value": 1.15 } }),
        ),
        WordCraftCommand::modify_style_full(
            "TOC 2",
            serde_json::json!({ "font": ps.default_font, "size": ps.default_size_pt, "bold": false, "color": "#000000" }),
            serde_json::json!({ "align": "left", "indentLeft": cm(0.5), "indentFirst": 0.0, "spaceBefore": 0.0, "spaceAfter": 2.0, "lineSpacing": { "rule": "multiple", "value": 1.15 } }),
        ),
        WordCraftCommand::modify_style_full(
            "TOC 3",
            serde_json::json!({ "font": ps.default_font, "size": ps.default_size_pt, "bold": false, "color": "#000000" }),
            serde_json::json!({ "align": "left", "indentLeft": cm(1.0), "indentFirst": 0.0, "spaceBefore": 0.0, "spaceAfter": 2.0, "lineSpacing": { "rule": "multiple", "value": 1.15 } }),
        ),
        WordCraftCommand::modify_style_full(
            "TOC 4",
            serde_json::json!({ "font": ps.default_font, "size": ps.default_size_pt, "bold": false, "color": "#000000" }),
            serde_json::json!({ "align": "left", "indentLeft": cm(1.5), "indentFirst": 0.0, "spaceBefore": 0.0, "spaceAfter": 2.0, "lineSpacing": { "rule": "multiple", "value": 1.15 } }),
        ),
    ]
}

fn build_insert_toc(tpl: &TemplateConfig, selected_text: Option<&str>) -> Vec<WordCraftCommand> {
    let mut cmds = build_toc_style_commands(tpl);

    if selected_text.is_some() {
        // Keep the user's selected heading (e.g. "DAFTAR ISI") intact as Heading 1
        // so it stays in the Navigation Pane, then move below it and insert a titleless TOC
        // on the SAME page (explicitly disabling pageBreakBefore on the new paragraph).
        cmds.extend(apply_heading_rule(&tpl.heading_no_bab, None, selected_text));
        cmds.push(WordCraftCommand::collapse_selection(true));
        cmds.push(WordCraftCommand::new_paragraph());
        cmds.push(WordCraftCommand::style_normal());
        cmds.push(WordCraftCommand::new(
            "para.pageBreakBefore",
            serde_json::json!({ "value": false }),
        ));
    }

    cmds.push(WordCraftCommand::insert_toc("", 4));
    cmds
}

fn build_front_matter(tpl: &TemplateConfig, kind: &FrontMatterKind) -> Vec<WordCraftCommand> {
    let (title, list_cmd) = match kind {
        FrontMatterKind::KataPengantar => ("KATA PENGANTAR", None),
        FrontMatterKind::Abstrak => ("ABSTRAK", None),
        FrontMatterKind::DaftarIsi => {
            let mut cmds = build_toc_style_commands(tpl);
            cmds.push(WordCraftCommand::page_break());
            cmds.extend(apply_heading_rule(
                &tpl.heading_no_bab,
                Some("DAFTAR ISI".to_string()),
                None,
            ));
            cmds.push(WordCraftCommand::new_paragraph());
            cmds.push(WordCraftCommand::insert_toc("", 4));
            return cmds;
        }
        FrontMatterKind::DaftarGambar => (
            "DAFTAR GAMBAR",
            Some(WordCraftCommand::insert_table_of_figures(
                &tpl.captions.figure_label,
            )),
        ),
        FrontMatterKind::DaftarTabel => (
            "DAFTAR TABEL",
            Some(WordCraftCommand::insert_table_of_figures(
                &tpl.captions.table_label,
            )),
        ),
    };

    let mut cmds = apply_heading_rule(&tpl.heading_no_bab, Some(title.to_string()), None);
    cmds.push(WordCraftCommand::new_paragraph());
    if let Some(extra) = list_cmd {
        cmds.push(extra);
    } else if let Some(p1) = tpl.paragraph_for_level(1) {
        cmds.extend(apply_paragraph_rule(p1));
    }
    cmds
}

fn build_page_setup(tpl: &TemplateConfig) -> Vec<WordCraftCommand> {
    let ps = &tpl.page_setup;
    let h1 = &tpl.heading_no_bab;
    let cap = &tpl.captions;
    let p1 = tpl.paragraph_for_level(1);
    let p1_first_pt = crate::wordcraft::commands::cm_to_pt(
        p1.map(|p| p.first_line_indent_cm).unwrap_or(1.25),
    );
    let p1_spacing = p1.map(|p| p.line_spacing).unwrap_or(1.5);
    let p1_after = p1.map(|p| p.space_after_pt).unwrap_or(6.0);
    let h1_align = tpl
        .heading_for_level(1)
        .map(|h| h.align.as_str())
        .unwrap_or("center");

    let mut cmds = vec![
        WordCraftCommand::page_size(&ps.paper),
        WordCraftCommand::margins_cm(
            ps.margin_top_cm,
            ps.margin_bottom_cm,
            ps.margin_left_cm,
            ps.margin_right_cm,
        ),
        // Full style definitions (chr + para) so clicking Styles in the WordCraft Ribbon
        // directly applies the exact active template formatting even without shortcuts!
        WordCraftCommand::modify_style_full(
            "Normal",
            serde_json::json!({ "font": ps.default_font, "size": ps.default_size_pt, "bold": false, "italic": false, "color": "#000000" }),
            serde_json::json!({ "align": "justify", "indentLeft": 0.0, "indentRight": 0.0, "indentFirst": p1_first_pt, "spaceBefore": 0.0, "spaceAfter": p1_after, "lineSpacing": { "rule": "multiple", "value": p1_spacing }, "pageBreakBefore": false }),
        ),
        WordCraftCommand::modify_style_full(
            "No Spacing",
            serde_json::json!({ "font": ps.default_font, "size": ps.default_size_pt, "bold": false, "italic": false, "color": "#000000" }),
            serde_json::json!({ "align": "justify", "indentLeft": 0.0, "indentRight": 0.0, "indentFirst": 0.0, "spaceBefore": 0.0, "spaceAfter": 0.0, "lineSpacing": { "rule": "multiple", "value": 1.0 } }),
        ),
        WordCraftCommand::modify_style_char("List Paragraph", &ps.default_font, ps.default_size_pt, Some(false), "#000000"),
        WordCraftCommand::modify_style_char("Header", &ps.default_font, ps.default_size_pt, Some(false), "#000000"),
        WordCraftCommand::modify_style_char("Footer", &ps.default_font, ps.default_size_pt, Some(false), "#000000"),
        WordCraftCommand::modify_style_char("Footnote Text", &ps.default_font, 10.0, Some(false), "#000000"),
        WordCraftCommand::modify_style_full(
            "Caption",
            serde_json::json!({ "font": cap.font, "size": cap.size_pt, "bold": false, "italic": cap.italic, "color": "#000000" }),
            serde_json::json!({ "align": cap.align, "indentLeft": 0.0, "indentFirst": 0.0, "spaceBefore": 6.0, "spaceAfter": 6.0, "lineSpacing": { "rule": "multiple", "value": 1.0 } }),
        ),
        WordCraftCommand::modify_style_full_with_next(
            "Title",
            "Normal",
            serde_json::json!({ "font": h1.font, "size": h1.size_pt, "bold": h1.bold, "italic": false, "color": "#000000" }),
            serde_json::json!({ "align": h1.align, "indentLeft": 0.0, "indentFirst": 0.0, "spaceBefore": h1.space_before_pt, "spaceAfter": h1.space_after_pt, "lineSpacing": { "rule": "multiple", "value": h1.line_spacing }, "keepNext": true, "pageBreakBefore": false }),
        ),
        WordCraftCommand::modify_style_full_with_next(
            "Subtitle",
            "Normal",
            serde_json::json!({ "font": ps.default_font, "size": ps.default_size_pt, "bold": true, "italic": true, "color": "#000000" }),
            serde_json::json!({ "align": "center", "indentLeft": 0.0, "indentFirst": 0.0, "spaceBefore": 0.0, "spaceAfter": 12.0, "lineSpacing": { "rule": "multiple", "value": 1.5 }, "keepNext": true }),
        ),
        WordCraftCommand::modify_style_full_with_next(
            "Heading 1",
            "Normal",
            serde_json::json!({ "font": h1.font, "size": h1.size_pt, "bold": true, "italic": false, "color": "#000000" }),
            serde_json::json!({ "align": h1_align, "indentLeft": 0.0, "indentFirst": 0.0, "spaceBefore": 0.0, "spaceAfter": 12.0, "lineSpacing": { "rule": "multiple", "value": h1.line_spacing }, "keepNext": true, "pageBreakBefore": true }),
        ),
    ];

    for lvl in 2..=9u8 {
        let h_rule = tpl.heading_for_level(lvl);
        let font = h_rule.map(|h| h.font.as_str()).unwrap_or(&ps.default_font);
        let size = h_rule.map(|h| h.size_pt).unwrap_or(ps.default_size_pt);
        let before = h_rule.map(|h| h.space_before_pt).unwrap_or(6.0);
        let after = h_rule.map(|h| h.space_after_pt).unwrap_or(4.0);
        let ls = h_rule.map(|h| h.line_spacing).unwrap_or(1.5);
        cmds.push(WordCraftCommand::modify_style_full_with_next(
            format!("Heading {lvl}"),
            "Normal",
            serde_json::json!({ "font": font, "size": size, "bold": true, "italic": false, "color": "#000000" }),
            serde_json::json!({ "align": "left", "indentLeft": 0.0, "indentFirst": 0.0, "spaceBefore": before, "spaceAfter": after, "lineSpacing": { "rule": "multiple", "value": ls }, "keepNext": true, "pageBreakBefore": false }),
        ));
    }

    cmds.extend(build_toc_style_commands(tpl));
    cmds.extend([
        WordCraftCommand::style_normal(),
        WordCraftCommand::font_name(&ps.default_font),
        WordCraftCommand::font_size(ps.default_size_pt),
        WordCraftCommand::font_color("#000000"),
        WordCraftCommand::page_number_format(&ps.front_matter_page_number, Some(1)),
        WordCraftCommand::insert_page_number("bottom", "center"),
        // Return focus from Footer (story 1) back to document body so Headings work immediately.
        WordCraftCommand::empty("insert.closeHeader"),
    ]);
    cmds
}

pub fn should_auto_renumber(action: &ShortcutAction) -> bool {
    matches!(
        action,
        ShortcutAction::Heading1
            | ShortcutAction::Heading2
            | ShortcutAction::Heading3
            | ShortcutAction::Heading4
            | ShortcutAction::TextNormalClear
            | ShortcutAction::UpdateAllLists
    )
}

/// Build commands to strip any heading number prefix (e.g. "1.1\t", "1.2.1\t", "BAB I", "1.\t")
/// from the paragraph at `caret_para_idx`, accounting for leading `_Toc` bookmark objects.
pub fn build_strip_heading_prefix_commands(
    blocks: &[serde_json::Value],
    caret_para_idx: usize,
) -> Vec<WordCraftCommand> {
    let Some(block) = blocks.iter().find(|b| {
        b.get("index").and_then(serde_json::Value::as_u64) == Some(caret_para_idx as u64)
    }) else {
        return vec![];
    };
    let text = block
        .get("text")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    let prefix_len = existing_heading_prefix_len(text, 2)
        .or_else(|| existing_heading_prefix_len(text, 1));
    let Some(old_len) = prefix_len else {
        return vec![];
    };
    let old_prefix = &text[..old_len];
    let leading_objects = block
        .get("objects")
        .and_then(serde_json::Value::as_array)
        .map(|objs| {
            objs.iter()
                .filter(|o| {
                    o.get("textAt").and_then(serde_json::Value::as_u64) == Some(0)
                        && o.get("textLen").and_then(serde_json::Value::as_u64) == Some(0)
                })
                .count()
        })
        .unwrap_or(0);
    let start_off = leading_objects * 3;
    let end_off = start_off + old_prefix.len();
    vec![
        WordCraftCommand::new(
            "select.range",
            serde_json::json!({
                "anchor": { "off": start_off, "path": [caret_para_idx], "story": "body" },
                "focus": { "off": end_off, "path": [caret_para_idx], "story": "body" }
            }),
        ),
        WordCraftCommand::empty("text.delete"),
    ]
}

/// Extract byte/char length of an existing heading number prefix (e.g. "1.2.1\t", "1.2 ", "1.2.1", "BAB II").
/// Returns `None` if the heading has no recognizable numbering prefix (e.g. "KATA PENGANTAR").
fn existing_heading_prefix_len(text: &str, level: u8) -> Option<usize> {
    if level == 1 {
        let upper = text.to_uppercase();
        if let Some(rest) = upper.strip_prefix("BAB ") {
            let token_len = rest.split_whitespace().next()?.len();
            let total = 4 + token_len;
            return Some(total);
        }
        let bytes = text.as_bytes();
        if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b'.' {
            let mut len = 2;
            if bytes.get(len) == Some(&b' ') || bytes.get(len) == Some(&b'\t') {
                len += 1;
            }
            return Some(len);
        }
        return None;
    }

    // Levels 2..4: match e.g. "1.2", "1.2.1", "1.2.1.1", "1.", "a.", "1)"
    let mut end = 0usize;
    let mut saw_sep = false;
    for (i, ch) in text.char_indices() {
        if ch.is_ascii_alphanumeric() {
            end = i + ch.len_utf8();
        } else if ch == '.' || ch == ')' {
            saw_sep = true;
            end = i + ch.len_utf8();
        } else if ch == ' ' || ch == '\t' {
            if saw_sep && end > 0 {
                end = i + ch.len_utf8();
            }
            break;
        } else {
            break;
        }
    }
    if saw_sep && end > 0 {
        Some(end)
    } else {
        None
    }
}

/// Scan all blocks in the document and generate in-place `select.range` + `text.insert`
/// commands ONLY for heading paragraphs whose numbering prefix is out of order.
pub fn build_renumber_commands(
    blocks: &[serde_json::Value],
    tpl: &TemplateConfig,
) -> Vec<WordCraftCommand> {
    let mut counter = DocumentCounter::default();
    let mut cmds = Vec::new();

    for block in blocks {
        let Some(idx) = block.get("index").and_then(serde_json::Value::as_u64) else {
            continue;
        };
        let style = block
            .get("style")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        let text = block
            .get("text")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");

        let (level, expected_prefix) = match style {
            "Heading1" | "Heading 1" => {
                if existing_heading_prefix_len(text, 1).is_none() {
                    // Non-BAB heading like KATA PENGANTAR / DAFTAR ISI -> skip!
                    continue;
                }
                let chap = counter.next_chapter();
                let Some(rule) = tpl.heading_for_level(1) else {
                    continue;
                };
                let chap_fmt = DocumentCounter::format_number(chap, &rule.numbering);
                let pref = rule
                    .prefix_template
                    .replace("{chap_fmt}", &chap_fmt)
                    .replace("{chap}", &chap.to_string());
                (1u8, pref)
            }
            "Heading2" | "Heading 2" => {
                if text.trim().to_uppercase().starts_with("LAMPIRAN ") {
                    continue;
                }
                let (chap, sub1) = counter.next_sub1();
                let Some(rule) = tpl.heading_for_level(2) else {
                    continue;
                };
                let sub1_fmt = DocumentCounter::format_number(sub1, &rule.numbering);
                let pref = rule
                    .prefix_template
                    .replace("{chap}", &chap.to_string())
                    .replace("{sub1_fmt}", &sub1_fmt)
                    .replace("{sub1}", &sub1.to_string());
                (2u8, pref)
            }
            "Heading3" | "Heading 3" => {
                let (chap, sub1, sub2) = counter.next_sub2();
                let Some(rule) = tpl.heading_for_level(3) else {
                    continue;
                };
                let sub2_fmt = DocumentCounter::format_number(sub2, &rule.numbering);
                let pref = rule
                    .prefix_template
                    .replace("{chap}", &chap.to_string())
                    .replace("{sub1}", &sub1.to_string())
                    .replace("{sub2_fmt}", &sub2_fmt)
                    .replace("{sub2}", &sub2.to_string());
                (3u8, pref)
            }
            "Heading4" | "Heading 4" => {
                let (chap, sub1, sub2, sub3) = counter.next_sub3();
                let Some(rule) = tpl.heading_for_level(4) else {
                    continue;
                };
                let sub3_fmt = DocumentCounter::format_number(sub3, &rule.numbering);
                let pref = rule
                    .prefix_template
                    .replace("{chap}", &chap.to_string())
                    .replace("{sub1}", &sub1.to_string())
                    .replace("{sub2}", &sub2.to_string())
                    .replace("{sub3_fmt}", &sub3_fmt)
                    .replace("{sub3}", &sub3.to_string());
                (4u8, pref)
            }
            _ => continue,
        };

        let Some(old_len) = existing_heading_prefix_len(text, level) else {
            continue;
        };
        let old_prefix = &text[..old_len];
        // If paragraph has only the bare number (no title yet, e.g. "1.2.1"),
        // match without trailing tab/space if old had none.
        let replacement = if old_len == text.len() && !old_prefix.ends_with([' ', '\t']) {
            expected_prefix.trim_end().to_string()
        } else {
            expected_prefix
        };

        if old_prefix != replacement {
            // Each inline object sentinel (e.g. `_Toc` bookmarkStart) at `textAt == 0`
            // occupies 3 UTF-8 bytes (`\u{FFFC}`) before the first visible text byte.
            let leading_objects = block
                .get("objects")
                .and_then(serde_json::Value::as_array)
                .map(|objs| {
                    objs.iter()
                        .filter(|o| {
                            o.get("textAt").and_then(serde_json::Value::as_u64) == Some(0)
                                && o.get("textLen").and_then(serde_json::Value::as_u64) == Some(0)
                        })
                        .count()
                })
                .unwrap_or(0);
            let start_off = leading_objects * 3;
            let end_off = start_off + old_prefix.len();

            cmds.push(WordCraftCommand::new(
                "select.range",
                serde_json::json!({
                    "anchor": { "off": start_off, "path": [idx], "story": "body" },
                    "focus": { "off": end_off, "path": [idx], "story": "body" }
                }),
            ));
            cmds.push(WordCraftCommand::insert_text(replacement));
        }
    }

    cmds
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::templates::TemplateStore;

    #[test]
    fn romawi_heading_and_bibliography_commands_are_generated() {
        let store = TemplateStore::load();
        let tpl = store.active();
        let mut counter = DocumentCounter::default();

        let h1 = build_commands(&ShortcutAction::Heading1, tpl, &mut counter);
        assert!(h1.iter().any(|c| c.command == "para.heading1"));
        assert!(h1
            .iter()
            .any(|c| c.command == "text.insert" && c.params["text"] == "BAB I"));

        let h2 = build_commands(&ShortcutAction::Heading2, tpl, &mut counter);
        assert!(h2
            .iter()
            .any(|c| c.command == "text.insert" && c.params["text"] == "1.1\t"));

        let bib = build_commands(&ShortcutAction::Bibliography, tpl, &mut counter);
        assert!(bib
            .iter()
            .any(|c| c.command == "text.insert" && c.params["text"] == "DAFTAR PUSTAKA"));
        assert!(bib
            .iter()
            .any(|c| c.command == "para.indents" && c.params["firstLine"].as_f64().unwrap() < 0.0));
    }

    #[test]
    fn latin_template_generates_alpha_and_decimal_headings() {
        let mut store = TemplateStore::load();
        store.set_active("latin_makalah").unwrap();
        let tpl = store.active();
        let mut counter = DocumentCounter::default();

        let h1 = build_commands(&ShortcutAction::Heading1, tpl, &mut counter);
        assert!(h1
            .iter()
            .any(|c| c.command == "text.insert" && c.params["text"] == "A. "));

        let h2 = build_commands(&ShortcutAction::Heading2, tpl, &mut counter);
        assert!(h2
            .iter()
            .any(|c| c.command == "text.insert" && c.params["text"] == "1.\t"));

        let h3 = build_commands(&ShortcutAction::Heading3, tpl, &mut counter);
        assert!(h3
            .iter()
            .any(|c| c.command == "text.insert" && c.params["text"] == "a.\t"));
    }

    #[test]
    fn selected_raw_text_converts_in_place_without_page_break() {
        let store = TemplateStore::load();
        let tpl = store.active();
        let mut counter = DocumentCounter::default();

        // Case 1: Blocked "BAB I" -> no pageBreak, no duplicate text.insert
        let h1 = build_commands_with_selection(
            &ShortcutAction::Heading1,
            tpl,
            &mut counter,
            Some("BAB I"),
            false,
            None,
            None,
        );
        assert!(!h1.iter().any(|c| c.command == "text.pageBreak"));
        assert!(!h1.iter().any(|c| c.command == "text.insert"));
        assert!(h1.iter().any(|c| c.command == "para.heading1"));

        // Case 2: Blocked "Latar Belakang" -> no pageBreak, collapses to start and prepends "1.1 "
        let h2 = build_commands_with_selection(
            &ShortcutAction::Heading2,
            tpl,
            &mut counter,
            Some("Latar Belakang"),
            false,
            None,
            None,
        );
        assert!(!h2.iter().any(|c| c.command == "text.pageBreak"));
        assert!(h2.iter().any(|c| c.command == "select.collapse"));
        assert!(h2
            .iter()
            .any(|c| c.command == "text.insert" && c.params["text"] == "1.1\t"));
    }

    #[test]
    fn renumber_updates_sub_headings_when_new_heading2_inserted_above_heading3() {
        let store = TemplateStore::load();
        let tpl = store.active();
        let blocks = vec![
            serde_json::json!({"index": 0, "style": "Heading1", "text": "BAB I"}),
            serde_json::json!({"index": 1, "style": "Heading2", "text": "1.1\tLatar Belakang"}),
            serde_json::json!({"index": 2, "style": "Heading2", "text": "1.2\tRumusan"}),
            serde_json::json!({"index": 3, "style": "Heading2", "text": "1.3\tTujuan Baru"}),
            serde_json::json!({"index": 4, "style": "Heading3", "text": "1.2.1"}),
        ];
        let cmds = build_renumber_commands(&blocks, tpl);
        assert!(cmds
            .iter()
            .any(|c| c.command == "text.insert" && c.params["text"] == "1.3.1"));

        // Verify UTF-8 byte offset accounts for `_Toc` bookmarkStart (3 bytes) at textAt == 0
        let blocks_with_toc = vec![serde_json::json!({
            "index": 0,
            "style": "Heading2",
            "text": "1.1\tLatar Belakang",
            "objects": [
                {"name": "_Toc000000001", "off": 0, "textAt": 0, "textLen": 0, "type": "bookmarkStart"},
                {"name": "_Toc000000001", "off": 21, "textAt": 18, "textLen": 0, "type": "bookmarkEnd"}
            ]
        })];
        let mut store2 = TemplateStore::load();
        store2.set_active("latin_makalah").unwrap();
        let cmds2 = build_renumber_commands(&blocks_with_toc, store2.active());
        assert_eq!(cmds2[0].params["anchor"]["off"], 3);
        assert_eq!(cmds2[0].params["focus"]["off"], 7);
        assert_eq!(cmds2[1].params["text"], "1.\t");
    }
}
