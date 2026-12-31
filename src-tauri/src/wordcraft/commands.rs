use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Conversion factor from centimeters to typographic points (1 inch = 2.54 cm = 72 pt).
pub const CM_TO_PT: f64 = 72.0 / 2.54;

pub fn cm_to_pt(cm: f64) -> f64 {
    (cm * CM_TO_PT * 100.0).round() / 100.0
}

/// A single WordCraft engine command ready for either the live Control Channel
/// or `wordcraft-cli run --script`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WordCraftCommand {
    pub command: String,
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub params: Value,
}

impl WordCraftCommand {
    pub fn new(command: impl Into<String>, params: Value) -> Self {
        Self {
            command: command.into(),
            params,
        }
    }

    pub fn empty(command: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            params: json!({}),
        }
    }

    // --- Text & Breaks ---

    pub fn insert_text(text: impl Into<String>) -> Self {
        Self::new("text.insert", json!({ "text": text.into() }))
    }

    pub fn new_paragraph() -> Self {
        Self::empty("text.newParagraph")
    }

    pub fn page_break() -> Self {
        Self::empty("text.pageBreak")
    }

    pub fn section_break_next_page() -> Self {
        Self::new("layout.break", json!({ "kind": "nextPage" }))
    }

    pub fn section_break_continuous() -> Self {
        Self::new("layout.break", json!({ "kind": "continuous" }))
    }

    // --- Character Formatting ---

    pub fn font_name(name: impl Into<String>) -> Self {
        Self::new("format.font", json!({ "name": name.into() }))
    }

    pub fn font_size(size_pt: f64) -> Self {
        Self::new("format.size", json!({ "size": size_pt }))
    }

    pub fn bold(value: bool) -> Self {
        Self::new("format.bold", json!({ "value": value }))
    }

    pub fn italic(value: bool) -> Self {
        Self::new("format.italic", json!({ "value": value }))
    }

    pub fn all_caps() -> Self {
        Self::empty("format.allCaps")
    }

    pub fn font_color(hex: impl Into<String>) -> Self {
        Self::new("format.color", json!({ "color": hex.into() }))
    }

    pub fn modify_style_full(
        style: impl Into<String>,
        chr: Value,
        para: Value,
    ) -> Self {
        Self::new(
            "styles.modify",
            json!({
                "style": style.into(),
                "chr": chr,
                "para": para,
            }),
        )
    }

    pub fn modify_style_full_with_next(
        style: impl Into<String>,
        next_style: impl Into<String>,
        chr: Value,
        para: Value,
    ) -> Self {
        Self::new(
            "styles.modify",
            json!({
                "style": style.into(),
                "next": next_style.into(),
                "chr": chr,
                "para": para,
            }),
        )
    }

    pub fn modify_style_char(
        style: impl Into<String>,
        font: impl Into<String>,
        size_pt: f64,
        bold: Option<bool>,
        color: impl Into<String>,
    ) -> Self {
        let mut chr = json!({
            "font": font.into(),
            "size": size_pt,
            "color": color.into(),
        });
        if let Some(b) = bold {
            chr["bold"] = json!(b);
        }
        Self::new(
            "styles.modify",
            json!({
                "style": style.into(),
                "chr": chr,
            }),
        )
    }

    // --- Paragraph Styles & Formatting ---

    pub fn style_normal() -> Self {
        Self::empty("para.normal")
    }

    pub fn apply_style(name: impl Into<String>) -> Self {
        Self::new("para.style", json!({ "style": name.into() }))
    }

    pub fn create_style(name: impl Into<String>, based_on: impl Into<String>) -> Self {
        Self::new(
            "styles.create",
            json!({
                "name": name.into(),
                "basedOn": based_on.into(),
            }),
        )
    }

    pub fn add_style_to_gallery(style: impl Into<String>) -> Self {
        Self::new("styles.addToGallery", json!({ "style": style.into() }))
    }

    pub fn style_heading(level: u8) -> Self {
        match level {
            1 => Self::empty("para.heading1"),
            2 => Self::empty("para.heading2"),
            3 => Self::empty("para.heading3"),
            n => Self::new("para.style", json!({ "style": format!("Heading {n}") })),
        }
    }

    pub fn align(alignment: &str) -> Self {
        let value = match alignment {
            "center" => "center",
            "right" => "right",
            "justify" => "justify",
            _ => "left",
        };
        Self::new("para.align", json!({ "value": value }))
    }

    pub fn indents_cm(left_cm: f64, right_cm: f64, first_line_cm: f64) -> Self {
        Self::new(
            "para.indents",
            json!({
                "left": cm_to_pt(left_cm),
                "right": cm_to_pt(right_cm),
                "firstLine": cm_to_pt(first_line_cm),
            }),
        )
    }

    pub fn line_spacing(multiple: f64) -> Self {
        if (multiple - 1.0).abs() < 0.01 {
            Self::empty("para.single")
        } else if (multiple - 1.5).abs() < 0.01 {
            Self::empty("para.oneAndHalf")
        } else {
            Self::new("para.lineSpacing", json!({ "value": multiple }))
        }
    }

    pub fn spacing_pt(before_pt: f64, after_pt: f64) -> Self {
        Self::new(
            "para.spacing",
            json!({
                "before": before_pt,
                "after": after_pt,
            }),
        )
    }

    pub fn keep_next(value: bool) -> Self {
        Self::new("para.keepNext", json!({ "value": value }))
    }

    // --- Page Setup & Numbering ---

    pub fn page_size(name: impl Into<String>) -> Self {
        Self::new("layout.size", json!({ "name": name.into() }))
    }

    pub fn margins_cm(top: f64, bottom: f64, left: f64, right: f64) -> Self {
        Self::new(
            "layout.margins",
            json!({
                "top": cm_to_pt(top),
                "bottom": cm_to_pt(bottom),
                "left": cm_to_pt(left),
                "right": cm_to_pt(right),
            }),
        )
    }

    pub fn page_number_format(format: &str, start: Option<u32>) -> Self {
        let mut obj = json!({ "format": format });
        if let Some(s) = start {
            obj["start"] = json!(s);
        }
        Self::new("layout.pageNumberFormat", obj)
    }

    pub fn insert_page_number(position: &str, align: &str) -> Self {
        Self::new(
            "insert.pageNumber",
            json!({
                "position": position,
                "align": align,
            }),
        )
    }

    // --- References (TOC, Captions, Table of Figures, Bibliography) ---

    pub fn insert_toc(title: impl Into<String>, levels: u8) -> Self {
        Self::new(
            "references.toc",
            json!({
                "title": title.into(),
                "levels": levels,
                "pageNumbers": true,
                "rightAlign": true,
                "tabLeader": "dot",
                "headingStyles": true,
            }),
        )
    }

    pub fn insert_table_of_figures(label: impl Into<String>) -> Self {
        Self::new(
            "references.tableOfFigures",
            json!({
                "label": label.into(),
                "includeLabel": true,
                "pageNumbers": true,
                "rightAlign": true,
                "tabLeader": "dot",
            }),
        )
    }

    pub fn insert_field(instr: impl Into<String>, result: impl Into<String>) -> Self {
        Self::new(
            "insert.field",
            json!({
                "instr": instr.into(),
                "result": result.into(),
            }),
        )
    }

    pub fn insert_caption(
        label: impl Into<String>,
        text: impl Into<String>,
        position: &str,
    ) -> Self {
        Self::insert_caption_full(label, text, position, "ARABIC", None, None)
    }

    pub fn insert_caption_full(
        label: impl Into<String>,
        text: impl Into<String>,
        position: &str,
        format: &str,
        chapter: Option<u8>,
        separator: Option<&str>,
    ) -> Self {
        let mut obj = json!({
            "label": label.into(),
            "text": text.into(),
            "position": position,
            "format": format,
        });
        if let Some(ch) = chapter {
            obj["chapter"] = json!(ch);
        }
        if let Some(sep) = separator {
            obj["separator"] = json!(sep);
        }
        Self::new("references.caption", obj)
    }

    pub fn styles_list() -> Self {
        Self::empty("styles.list")
    }

    pub fn document_selection() -> Self {
        Self::empty("document.selection")
    }

    pub fn collapse_selection(end: bool) -> Self {
        Self::new("select.collapse", json!({ "end": end }))
    }

    // --- Additional Academic / Productivity Commands ---

    pub fn clear_formatting() -> Self {
        Self::empty("format.clear")
    }

    pub fn numbering(kind: &str) -> Self {
        Self::new("para.numbering", json!({ "kind": kind }))
    }

    pub fn list_level(level: u8) -> Self {
        Self::new("para.listLevel", json!({ "level": level.min(8) }))
    }

    pub fn sort_paragraphs(descending: bool) -> Self {
        Self::new("para.sort", json!({ "descending": descending }))
    }

    pub fn spelling_check() -> Self {
        Self::new("review.spelling", json!({ "wrap": true }))
    }

    pub fn export_pdf(path: impl Into<String>) -> Self {
        Self::new("file.exportPdf", json!({ "path": path.into() }))
    }

    pub fn strict_report() -> Self {
        Self::empty("file.strictReport")
    }

    pub fn print_document() -> Self {
        Self::empty("file.print")
    }

    pub fn different_first_page() -> Self {
        Self::empty("layout.differentFirstPage")
    }

    pub fn toggle_marks() -> Self {
        Self::empty("view.marks")
    }

    pub fn update_toc() -> Self {
        Self::empty("references.updateToc")
    }

    pub fn update_figures() -> Self {
        Self::empty("references.updateFigures")
    }

    pub fn copy_format() -> Self {
        Self::empty("edit.copyFormat")
    }

    pub fn paste_format() -> Self {
        Self::empty("edit.pasteFormat")
    }

    pub fn replace_all(text: impl Into<String>, with: impl Into<String>) -> Self {
        Self::new(
            "edit.replaceAll",
            json!({
                "text": text.into(),
                "with": with.into(),
            }),
        )
    }

    pub fn remove_header() -> Self {
        Self::empty("insert.removeHeader")
    }

    pub fn remove_footer() -> Self {
        Self::empty("insert.removeFooter")
    }

    pub fn reset_page_number_format() -> Self {
        Self::new(
            "layout.pageNumberFormat",
            json!({
                "format": "decimal",
                "start": Value::Null,
            }),
        )
    }
}
