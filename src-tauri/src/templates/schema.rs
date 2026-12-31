use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

pub const PRESET_ROMAWI_SKRIPSI: &str = include_str!("presets/romawi_skripsi.json");
pub const PRESET_LATIN_MAKALAH: &str = include_str!("presets/latin_makalah.json");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum NumberingScheme {
    None,
    RomanUpper,
    RomanLower,
    Decimal,
    AlphaUpper,
    AlphaLower,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FrontMatterKind {
    KataPengantar,
    Abstrak,
    DaftarIsi,
    DaftarGambar,
    DaftarTabel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageSetupConfig {
    pub paper: String,
    pub margin_top_cm: f64,
    pub margin_bottom_cm: f64,
    pub margin_left_cm: f64,
    pub margin_right_cm: f64,
    pub default_font: String,
    pub default_size_pt: f64,
    pub front_matter_page_number: String,
    pub body_page_number: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeadingRule {
    pub level: u8,
    pub label: String,
    pub prefix_template: String,
    pub numbering: NumberingScheme,
    pub font: String,
    pub size_pt: f64,
    pub bold: bool,
    pub italic: bool,
    pub uppercase: bool,
    pub align: String,
    pub left_indent_cm: f64,
    pub space_before_pt: f64,
    pub space_after_pt: f64,
    pub line_spacing: f64,
    pub page_break_before: bool,
    pub newline_after_prefix: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParagraphRule {
    pub level: u8,
    pub label: String,
    pub font: String,
    pub size_pt: f64,
    pub align: String,
    pub left_indent_cm: f64,
    pub right_indent_cm: f64,
    pub first_line_indent_cm: f64,
    pub line_spacing: f64,
    pub space_before_pt: f64,
    pub space_after_pt: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BibliographyConfig {
    pub heading_title: String,
    pub style_label: String,
    pub font: String,
    pub size_pt: f64,
    pub hanging_indent_cm: f64,
    pub line_spacing: f64,
    pub space_after_pt: f64,
    pub page_break_before: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppendixConfig {
    pub prefix: String,
    pub numbering: NumberingScheme,
    pub font: String,
    pub size_pt: f64,
    pub bold: bool,
    pub uppercase: bool,
    pub align: String,
    pub page_break_before: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptionConfig {
    pub figure_label: String,
    pub table_label: String,
    pub include_chapter_number: bool,
    pub separator: String,
    pub font: String,
    pub size_pt: f64,
    pub italic: bool,
    pub align: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateConfig {
    pub id: String,
    pub name: String,
    pub description: String,
    pub builtin: bool,
    pub page_setup: PageSetupConfig,
    pub heading_no_bab: HeadingRule,
    pub headings: Vec<HeadingRule>,
    pub paragraphs: Vec<ParagraphRule>,
    pub bibliography: BibliographyConfig,
    pub appendix: AppendixConfig,
    pub captions: CaptionConfig,
}

impl TemplateConfig {
    pub fn heading_for_level(&self, level: u8) -> Option<&HeadingRule> {
        self.headings.iter().find(|h| h.level == level)
    }

    pub fn paragraph_for_level(&self, level: u8) -> Option<&ParagraphRule> {
        self.paragraphs.iter().find(|p| p.level == level)
    }
}

pub struct TemplateStore {
    templates: Vec<TemplateConfig>,
    active_id: String,
    custom_dir: Option<PathBuf>,
}

impl Default for TemplateStore {
    fn default() -> Self {
        Self::load()
    }
}

impl TemplateStore {
    pub fn load() -> Self {
        let mut templates = vec![
            serde_json::from_str::<TemplateConfig>(PRESET_ROMAWI_SKRIPSI)
                .expect("built-in romawi_skripsi.json must be valid"),
            serde_json::from_str::<TemplateConfig>(PRESET_LATIN_MAKALAH)
                .expect("built-in latin_makalah.json must be valid"),
        ];

        let custom_dir = ProjectDirs::from("com", "wordcraftkeys", "wordcraft-keys")
            .map(|d| d.config_dir().join("templates"));

        if let Some(ref dir) = custom_dir {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) == Some("json") {
                        if let Ok(content) = fs::read_to_string(&path) {
                            if let Ok(mut tpl) = serde_json::from_str::<TemplateConfig>(&content) {
                                tpl.builtin = false;
                                templates.retain(|t| t.id != tpl.id);
                                templates.push(tpl);
                            }
                        }
                    }
                }
            }
        }

        Self {
            active_id: "romawi_skripsi".to_string(),
            templates,
            custom_dir,
        }
    }

    pub fn list(&self) -> &[TemplateConfig] {
        &self.templates
    }

    pub fn active_id(&self) -> &str {
        &self.active_id
    }

    pub fn active(&self) -> &TemplateConfig {
        self.templates
            .iter()
            .find(|t| t.id == self.active_id)
            .unwrap_or(&self.templates[0])
    }

    pub fn set_active(&mut self, id: &str) -> Result<&TemplateConfig, String> {
        if self.templates.iter().any(|t| t.id == id) {
            self.active_id = id.to_string();
            Ok(self.active())
        } else {
            Err(format!("Template '{id}' tidak ditemukan"))
        }
    }

    pub fn import_json(&mut self, raw_json: &str) -> Result<TemplateConfig, String> {
        let mut tpl: TemplateConfig =
            serde_json::from_str(raw_json).map_err(|e| format!("JSON template tidak valid: {e}"))?;
        tpl.builtin = false;

        if let Some(ref dir) = self.custom_dir {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            let path = dir.join(format!("{}.json", tpl.id));
            let pretty = serde_json::to_string_pretty(&tpl).map_err(|e| e.to_string())?;
            fs::write(path, pretty).map_err(|e| e.to_string())?;
        }

        self.templates.retain(|t| t.id != tpl.id);
        self.templates.push(tpl.clone());
        Ok(tpl)
    }
}
