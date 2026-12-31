import {
  GripVertical,
  Loader2,
  Maximize2,
  RefreshCw,
  Settings,
  Sparkles,
} from "lucide-react";
import type { AiReviewMode, ConnectionInfo, ShortcutAction } from "../types";

interface Props {
  connection: ConnectionInfo;
  aiEnabled: boolean;
  aiBusyMode: AiReviewMode | null;
  statusMessage?: { status: "loading" | "success" | "error"; text: string } | null;
  onRun: (action: ShortcutAction, label: string) => void;
  onOpenAiSettings: () => void;
  onExpandFull: () => void;
  onStartDrag: () => void;
}

interface RibbonActionItem {
  id: string;
  label: string;
  title: string;
  action: ShortcutAction;
  accent?: boolean;
}

const HEADING_ACTIONS: RibbonActionItem[] = [
  {
    id: "setup",
    label: "Setup",
    title: "Setup Dokumen (A4, Margin, Font, Styles)",
    action: { action: "page_setup" },
  },
  {
    id: "h1",
    label: "BAB",
    title: "Heading 1 (BAB / Chapter) — Ctrl+1",
    action: { action: "heading1" },
  },
  {
    id: "h2",
    label: "1.1",
    title: "Heading 2 (Sub-Bab) — Ctrl+2",
    action: { action: "heading2" },
  },
  {
    id: "h3",
    label: "1.1.1",
    title: "Heading 3 (Sub-Sub-Bab) — Ctrl+3",
    action: { action: "heading3" },
  },
  {
    id: "non_bab",
    label: "Non-BAB",
    title: "Title Non-BAB (Kata Pengantar, Daftar Isi) — Ctrl+Shift+1",
    action: { action: "heading_no_bab" },
  },
  {
    id: "normal",
    label: "Normal",
    title: "Kembalikan ke Teks Normal — Ctrl+0",
    action: { action: "text_normal_clear" },
  },
];

const BODY_CAPTION_ACTIONS: RibbonActionItem[] = [
  {
    id: "p1",
    label: "Body 1",
    title: "Paragraf Utama — Alt+1",
    action: { action: "paragraph1" },
  },
  {
    id: "fig",
    label: "Gbr",
    title: "Caption Gambar 2 Digit — Alt+Shift+G",
    action: { action: "caption_figure" },
  },
  {
    id: "tbl",
    label: "Tbl",
    title: "Caption Tabel 2 Digit — Alt+Shift+C",
    action: { action: "caption_table" },
  },
  {
    id: "lamp",
    label: "Lamp",
    title: "Caption Lampiran — Alt+Shift+V",
    action: { action: "appendix" },
  },
  {
    id: "toc",
    label: "Daftar Isi",
    title: "Buat Daftar Isi — Alt+Shift+O",
    action: { action: "insert_toc" },
  },
  {
    id: "upd",
    label: "Update",
    title: "Update Semua Daftar & Penomoran — Alt+Shift+U",
    action: { action: "update_all_lists" },
  },
];

export function MiniRibbonBar({
  connection,
  aiEnabled,
  aiBusyMode,
  statusMessage,
  onRun,
  onOpenAiSettings,
  onExpandFull,
  onStartDrag,
}: Props) {
  const disabled = !connection.connected;

  return (
    <div className="flex h-screen w-screen select-none items-center gap-1.5 border border-[var(--border-strong)] bg-[var(--bg-chrome)] px-2 text-[var(--text-primary)]">
      {/* Drag Handle + Connection Dot */}
      <button
        type="button"
        onMouseDown={(e) => {
          if (e.button === 0) onStartDrag();
        }}
        title="Tarik untuk memindahkan Mini-Ribbon Bar"
        className="flex h-7 shrink-0 cursor-grab items-center gap-1 rounded-md px-1 text-[var(--text-muted)] hover:bg-[var(--bg-pill)] hover:text-[var(--text-primary)] active:cursor-grabbing"
      >
        <GripVertical className="h-3.5 w-3.5" />
        <span
          className="h-2 w-2 rounded-full"
          style={{
            backgroundColor: connection.connected
              ? "var(--success-dot)"
              : "var(--warning-dot)",
          }}
        />
      </button>

      <div className="h-4 w-px shrink-0 bg-[var(--border-subtle)]" />

      {/* Scrollable Quick Action Strip */}
      <div className="no-scrollbar flex min-w-0 flex-1 items-center gap-1 overflow-x-auto">
        {HEADING_ACTIONS.map((item) => (
          <button
            key={item.id}
            type="button"
            disabled={disabled}
            title={item.title}
            onClick={() => onRun(item.action, item.label)}
            className="h-7 shrink-0 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-2 text-[11px] font-semibold text-[var(--text-primary)] transition-colors duration-150 hover:border-[var(--accent-border)] hover:bg-[var(--accent-soft)] hover:text-[var(--accent-text)] disabled:cursor-not-allowed disabled:opacity-40"
          >
            {item.label}
          </button>
        ))}

        <div className="mx-0.5 h-4 w-px shrink-0 bg-[var(--border-subtle)]" />

        {BODY_CAPTION_ACTIONS.map((item) => (
          <button
            key={item.id}
            type="button"
            disabled={disabled}
            title={item.title}
            onClick={() => onRun(item.action, item.label)}
            className="inline-flex h-7 shrink-0 items-center gap-1 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-2 text-[11px] font-medium text-[var(--text-secondary)] transition-colors duration-150 hover:border-[var(--accent-border)] hover:bg-[var(--accent-soft)] hover:text-[var(--accent-text)] disabled:cursor-not-allowed disabled:opacity-40"
          >
            {item.id === "upd" && <RefreshCw className="h-3 w-3" />}
            <span>{item.label}</span>
          </button>
        ))}

        <div className="mx-0.5 h-4 w-px shrink-0 bg-[var(--border-subtle)]" />

        {/* AI Spelling & Italic Quick Actions */}
        <button
          type="button"
          disabled={disabled || aiBusyMode !== null}
          title={
            aiEnabled
              ? "AI Spelling (Ejaan) — Ctrl+Alt+Shift+K"
              : "Koreksi Ejaan — Ctrl+Alt+Shift+K"
          }
          onClick={() =>
            onRun({ action: "spelling_check" }, "Koreksi Ejaan")
          }
          className="inline-flex h-7 shrink-0 items-center gap-1 rounded-lg border px-2 text-[11px] font-semibold transition-colors duration-150 disabled:cursor-not-allowed disabled:opacity-45"
          style={{
            backgroundColor: "var(--accent-soft)",
            borderColor: "var(--accent-border)",
            color: "var(--accent-text)",
          }}
        >
          {aiBusyMode === "spelling" || aiBusyMode === "both" ? (
            <Loader2 className="h-3 w-3 animate-spin" />
          ) : (
            <Sparkles className="h-3 w-3" />
          )}
          <span>{aiEnabled ? "AI Ejaan" : "Ejaan"}</span>
        </button>

        <button
          type="button"
          disabled={disabled || aiBusyMode !== null}
          title={
            aiEnabled
              ? "AI Italic (Istilah Asing) — Ctrl+Alt+Shift+I"
              : "Italic Kata Asing — Ctrl+Alt+Shift+I"
          }
          onClick={() =>
            onRun({ action: "italic_foreign" }, "Italic Kata Asing")
          }
          className="inline-flex h-7 shrink-0 items-center gap-1 rounded-lg border px-2 text-[11px] font-semibold transition-colors duration-150 disabled:cursor-not-allowed disabled:opacity-45"
          style={{
            backgroundColor: "var(--accent-soft)",
            borderColor: "var(--accent-border)",
            color: "var(--accent-text)",
          }}
        >
          {aiBusyMode === "italic" || aiBusyMode === "both" ? (
            <Loader2 className="h-3 w-3 animate-spin" />
          ) : (
            <Sparkles className="h-3 w-3" />
          )}
          <span>{aiEnabled ? "AI Italic" : "Italic"}</span>
        </button>
      </div>

      {/* Compact Live Status Pill (when active) */}
      {statusMessage && (
        <span
          title={statusMessage.text}
          className="hidden max-w-[140px] shrink-0 truncate rounded-md border px-2 py-0.5 text-[10.5px] font-medium lg:inline-block"
          style={
            statusMessage.status === "loading"
              ? {
                  backgroundColor: "var(--accent-soft)",
                  borderColor: "var(--accent-border)",
                  color: "var(--accent-text)",
                }
              : statusMessage.status === "success"
                ? {
                    backgroundColor: "var(--success-soft)",
                    borderColor: "var(--success-border)",
                    color: "var(--success-text)",
                  }
                : {
                    backgroundColor: "var(--danger-soft)",
                    borderColor: "var(--danger-border)",
                    color: "var(--danger-text)",
                  }
          }
        >
          {statusMessage.text}
        </span>
      )}

      <div className="h-4 w-px shrink-0 bg-[var(--border-subtle)]" />

      {/* Right Controls: AI Settings + Expand to Full Studio */}
      <button
        type="button"
        onClick={onOpenAiSettings}
        title="Pengaturan AI"
        className="inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-pill)] text-[var(--text-secondary)] transition-colors duration-150 hover:bg-[var(--bg-pill-hover)] hover:text-[var(--text-primary)]"
      >
        <Settings className="h-3.5 w-3.5" />
      </button>

      <button
        type="button"
        onClick={onExpandFull}
        title="Buka Dashboard Penuh"
        className="inline-flex h-7 shrink-0 items-center gap-1 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-pill)] px-2 text-[11px] font-medium text-[var(--text-primary)] transition-colors duration-150 hover:bg-[var(--bg-pill-hover)]"
      >
        <Maximize2 className="h-3 w-3" />
        <span className="hidden sm:inline">Penuh</span>
      </button>
    </div>
  );
}
