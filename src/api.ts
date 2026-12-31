import { invoke } from "@tauri-apps/api/core";
import type {
  AiTextEdit,
  AppStatus,
  ConnectionInfo,
  DocumentCounter,
  HotkeyRuntimeStatus,
  LaunchConfig,
  SelectedParagraphSlice,
  SelectedTextRange,
  ShortcutAction,
  ShortcutBinding,
  TemplateConfig,
} from "./types";

export const api = {
  getStatus: () => invoke<AppStatus>("get_status"),
  launchWordCraft: (config?: LaunchConfig) =>
    invoke<ConnectionInfo>("launch_wordcraft", { config: config ?? null }),
  connectWordCraft: (port: number, token?: string) =>
    invoke<ConnectionInfo>("connect_wordcraft", {
      port,
      token: token && token.trim().length > 0 ? token.trim() : null,
    }),
  disconnectWordCraft: () => invoke<ConnectionInfo>("disconnect_wordcraft"),
  listTemplates: () => invoke<TemplateConfig[]>("list_templates"),
  setActiveTemplate: (id: string) =>
    invoke<TemplateConfig>("set_active_template", { id }),
  importTemplateJson: (rawJson: string) =>
    invoke<TemplateConfig>("import_template_json", { rawJson }),
  getCounter: () => invoke<DocumentCounter>("get_counter"),
  setCounter: (counter: DocumentCounter) =>
    invoke<DocumentCounter>("set_counter", { counter }),
  resetCounter: () => invoke<DocumentCounter>("reset_counter"),
  getShortcuts: () => invoke<ShortcutBinding[]>("get_shortcuts"),
  executeAction: (action: ShortcutAction) =>
    invoke<DocumentCounter>("execute_shortcut_action", { action }),
  setShortcutsEnabled: (enabled: boolean) =>
    invoke<HotkeyRuntimeStatus>("set_shortcuts_enabled", { enabled }),
  setAlwaysOnTop: (enabled: boolean) =>
    invoke<void>("set_always_on_top", { enabled }),
  setAiEnabled: (enabled: boolean) =>
    invoke<boolean>("set_ai_enabled", { enabled }),
  getSelectedTextRange: () =>
    invoke<SelectedTextRange>("get_selected_text_range"),
  applyAiEdits: (
    story: string,
    slices: SelectedParagraphSlice[],
    edits: AiTextEdit[]
  ) => invoke<number>("apply_ai_edits", { story, slices, edits }),
  showMainWindow: () => invoke<void>("show_main_window"),
  setWindowMode: (
    mode: "full" | "ribbon" | "ribbon_modal",
    restoreAlwaysOnTop?: boolean
  ) =>
    invoke<void>("set_window_mode", {
      mode,
      restoreAlwaysOnTop: restoreAlwaysOnTop ?? null,
    }),
  startWindowDrag: () => invoke<void>("start_window_drag"),
  aiHttpPost: (
    url: string,
    apiKey: string | null,
    body: string,
    isOpenrouter: boolean
  ) =>
    invoke<string>("ai_http_post", {
      url,
      apiKey,
      body,
      isOpenrouter,
    }),
};
