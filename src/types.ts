export interface ConnectionInfo {
  connected: boolean;
  port: number;
  last_error: string | null;
}

export interface LaunchConfig {
  binary_path: string;
  port: number;
  open_sample: boolean;
}

export interface DocumentCounter {
  chapter: number;
  sub1: number;
  sub2: number;
  sub3: number;
  figure: number;
  table: number;
  appendix: number;
}

export interface HotkeyRuntimeStatus {
  enabled: boolean;
  is_wayland: boolean;
  registered_count: number;
  failed_keys: string[];
}

export interface AppStatus {
  connection: ConnectionInfo;
  launch_config: LaunchConfig;
  active_template_id: string;
  counter: DocumentCounter;
  hotkeys: HotkeyRuntimeStatus;
}

export interface PageSetupConfig {
  paper: string;
  margin_top_cm: number;
  margin_bottom_cm: number;
  margin_left_cm: number;
  margin_right_cm: number;
  default_font: string;
  default_size_pt: number;
  front_matter_page_number: string;
  body_page_number: string;
}

export interface HeadingRule {
  level: number;
  label: string;
  prefix_template: string;
  numbering: string;
  font: string;
  size_pt: number;
  bold: boolean;
  italic: boolean;
  uppercase: boolean;
  align: string;
  newline_after_prefix: boolean;
}

export interface BibliographyConfig {
  heading_title: string;
  style_label: string;
  hanging_indent_cm: number;
  line_spacing: number;
}

export interface AppendixConfig {
  prefix: string;
  numbering: string;
}

export interface CaptionConfig {
  figure_label: string;
  table_label: string;
  include_chapter_number: boolean;
  separator: string;
}

export interface TemplateConfig {
  id: string;
  name: string;
  description: string;
  builtin: boolean;
  page_setup: PageSetupConfig;
  heading_no_bab: HeadingRule;
  headings: HeadingRule[];
  bibliography: BibliographyConfig;
  appendix: AppendixConfig;
  captions: CaptionConfig;
}

export type FrontMatterKind =
  | "kata_pengantar"
  | "abstrak"
  | "daftar_isi"
  | "daftar_gambar"
  | "daftar_tabel";

export type ShortcutAction =
  | { action: "page_setup" }
  | { action: "export_pdf" }
  | { action: "print_with_check" }
  | { action: "heading_no_bab" }
  | { action: "subtitle" }
  | { action: "heading1" }
  | { action: "heading2" }
  | { action: "heading3" }
  | { action: "heading4" }
  | { action: "heading5" }
  | { action: "heading6" }
  | { action: "heading7" }
  | { action: "heading8" }
  | { action: "heading9" }
  | { action: "text_normal_clear" }
  | { action: "insert_toc" }
  | { action: "paragraph_flat" }
  | { action: "paragraph1" }
  | { action: "paragraph2" }
  | { action: "paragraph3" }
  | { action: "paragraph4" }
  | { action: "paragraph5" }
  | { action: "paragraph6" }
  | { action: "paragraph7" }
  | { action: "paragraph8" }
  | { action: "paragraph9" }
  | { action: "list_numbering1" }
  | { action: "list_numbering2" }
  | { action: "list_numbering3" }
  | { action: "cycle_numbering_format" }
  | { action: "spelling_check" }
  | { action: "italic_foreign" }
  | { action: "caption_figure" }
  | { action: "caption_figure1_digit" }
  | { action: "insert_list_of_figures" }
  | { action: "caption_table" }
  | { action: "caption_table1_digit" }
  | { action: "insert_list_of_tables" }
  | { action: "appendix" }
  | { action: "appendix_letter" }
  | { action: "insert_list_of_appendices" }
  | { action: "open_custom_caption_modal" }
  | { action: "custom_caption"; label: string; two_digit: boolean }
  | { action: "insert_custom_list"; label: string }
  | { action: "page_number_combined" }
  | { action: "page_number_roman" }
  | { action: "section_body_arabic" }
  | { action: "page_number_arabic_top_right" }
  | { action: "section_new" }
  | { action: "toggle_section_marks" }
  | { action: "reset_page_numbers_and_breaks" }
  | { action: "update_all_lists" }
  | { action: "bibliography" }
  | { action: "front_matter"; kind: FrontMatterKind }
  | { action: "show_shortcut_list" }
  | { action: "cycle_bab_template" }
  | { action: "copy_format" }
  | { action: "paste_format" };

export interface ShortcutBinding {
  id: string;
  keys: string;
  label: string;
  category: string;
  description: string;
  action: ShortcutAction;
}

export interface SelectedParagraphSlice {
  para_idx: number;
  start_off: number;
  end_off: number;
  text: string;
}

export interface SelectedTextRange {
  text: string;
  story: string;
  slices: SelectedParagraphSlice[];
}

export interface AiTextEdit {
  kind: "replace" | "italic";
  original: string;
  replacement?: string | null;
}

export type AiProviderId =
  | "openrouter"
  | "openai"
  | "groq"
  | "gemini"
  | "ollama"
  | "custom";

export type AiReviewMode = "spelling" | "italic" | "both";

export interface AiSettings {
  enabled: boolean;
  autoApply: boolean;
  provider: AiProviderId;
  baseUrl: string;
  apiKey: string;
  model: string;
}

export interface AiSuggestion {
  id: string;
  kind: "replace" | "italic";
  original: string;
  replacement?: string;
  reason: string;
  selected: boolean;
}
