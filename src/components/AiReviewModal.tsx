import {
  AlertCircle,
  ArrowRight,
  Check,
  Loader2,
  RefreshCw,
  Settings,
  Sparkles,
  X,
} from "lucide-react";
import type { AiReviewMode, AiSuggestion } from "../types";

interface Props {
  open: boolean;
  mode: AiReviewMode;
  modelName: string;
  selectedText: string;
  loading: boolean;
  applying: boolean;
  error: string | null;
  suggestions: AiSuggestion[];
  onClose: () => void;
  onChangeMode: (nextMode: AiReviewMode) => void;
  onRetry: () => void;
  onOpenSettings: () => void;
  onToggleItem: (id: string) => void;
  onToggleAll: (checked: boolean) => void;
  onApply: () => void;
}

const MODE_OPTIONS: { id: AiReviewMode; label: string }[] = [
  { id: "spelling", label: "Spelling (Ejaan)" },
  { id: "italic", label: "Italic (Asing)" },
  { id: "both", label: "Keduanya" },
];

export function AiReviewModal({
  open,
  mode,
  modelName,
  selectedText,
  loading,
  applying,
  error,
  suggestions,
  onClose,
  onChangeMode,
  onRetry,
  onOpenSettings,
  onToggleItem,
  onToggleAll,
  onApply,
}: Props) {
  if (!open) return null;

  const selectedCount = suggestions.filter((s) => s.selected).length;
  const allChecked =
    suggestions.length > 0 && selectedCount === suggestions.length;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-4 backdrop-blur-[2px]"
      style={{ backgroundColor: "var(--overlay-backdrop)" }}
      onClick={onClose}
    >
      <div
        className="flex max-h-[88vh] w-full max-w-lg flex-col rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-surface)] shadow-xl"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
        <div className="flex items-center justify-between border-b border-[var(--border-subtle)] px-4 py-3.5">
          <div className="flex items-center gap-2">
            <div className="flex h-7 w-7 items-center justify-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent-text)]">
              <Sparkles className="h-4 w-4" />
            </div>
            <div>
              <h3 className="text-sm font-semibold tracking-[-0.01em] text-[var(--text-primary)]">
                AI Review — Spelling &amp; Italic
              </h3>
              <p className="font-mono text-[10.5px] text-[var(--text-muted)]">
                {modelName || "Model belum diatur"}
              </p>
            </div>
          </div>

          <div className="flex items-center gap-1">
            <button
              type="button"
              onClick={onOpenSettings}
              title="Pengaturan AI"
              className="rounded-lg p-1.5 text-[var(--text-muted)] transition-colors duration-150 hover:bg-[var(--bg-pill)] hover:text-[var(--text-primary)]"
            >
              <Settings className="h-4 w-4" />
            </button>
            <button
              type="button"
              onClick={onClose}
              aria-label="Tutup review AI"
              className="rounded-lg p-1.5 text-[var(--text-muted)] transition-colors duration-150 hover:bg-[var(--bg-pill)] hover:text-[var(--text-primary)]"
            >
              <X className="h-4 w-4" />
            </button>
          </div>
        </div>

        {/* Mode Switcher */}
        <div className="border-b border-[var(--border-subtle)] bg-[var(--bg-chrome)] px-4 py-2.5">
          <div className="grid grid-cols-3 gap-1 rounded-xl bg-[var(--bg-canvas)] p-1">
            {MODE_OPTIONS.map((opt) => {
              const isActive = mode === opt.id;
              return (
                <button
                  key={opt.id}
                  type="button"
                  disabled={loading || applying}
                  onClick={() => onChangeMode(opt.id)}
                  className="rounded-lg px-2 py-1.5 text-xs font-medium transition-colors duration-150 disabled:opacity-50"
                  style={
                    isActive
                      ? {
                          backgroundColor: "var(--bg-surface)",
                          color: "var(--text-primary)",
                          boxShadow: "0 1px 2px rgba(0,0,0,0.12)",
                        }
                      : {
                          color: "var(--text-muted)",
                        }
                  }
                >
                  {opt.label}
                </button>
              );
            })}
          </div>
        </div>

        {/* Content */}
        <div className="flex-1 space-y-3 overflow-y-auto p-4">
          {/* Selected Text Excerpt */}
          {selectedText && (
            <div className="rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2">
              <div className="mb-1 text-[10px] font-semibold uppercase tracking-[0.06em] text-[var(--text-muted)]">
                Teks yang Diblok
              </div>
              <p className="line-clamp-3 font-serif text-xs leading-relaxed text-[var(--text-secondary)]">
                {selectedText}
              </p>
            </div>
          )}

          {/* Loading State */}
          {loading && (
            <div className="flex flex-col items-center justify-center py-10 text-center">
              <Loader2 className="h-6 w-6 animate-spin text-[var(--accent-text)]" />
              <p className="mt-2.5 text-xs font-medium text-[var(--text-primary)]">
                Menganalisis teks dengan AI...
              </p>
              <p className="mt-0.5 text-[11px] text-[var(--text-muted)]">
                Mengidentifikasi{" "}
                {mode === "spelling"
                  ? "kesalahan ejaan & kata tidak baku"
                  : mode === "italic"
                    ? "istilah asing / ilmiah untuk italic"
                    : "ejaan dan istilah asing"}
              </p>
            </div>
          )}

          {/* Error State */}
          {!loading && error && (
            <div
              className="space-y-3 rounded-xl border p-3.5 text-xs"
              style={{
                backgroundColor: "var(--danger-soft)",
                borderColor: "var(--danger-border)",
                color: "var(--danger-text)",
              }}
            >
              <div className="flex items-start gap-2">
                <AlertCircle className="mt-0.5 h-4 w-4 shrink-0" />
                <span className="leading-relaxed">{error}</span>
              </div>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={onRetry}
                  className="inline-flex items-center gap-1 rounded-lg border border-current/25 px-2.5 py-1 text-[11px] font-medium hover:bg-white/10"
                >
                  <RefreshCw className="h-3 w-3" />
                  <span>Coba Lagi</span>
                </button>
                <button
                  type="button"
                  onClick={onOpenSettings}
                  className="inline-flex items-center gap-1 rounded-lg border border-current/25 px-2.5 py-1 text-[11px] font-medium hover:bg-white/10"
                >
                  <Settings className="h-3 w-3" />
                  <span>Pengaturan AI</span>
                </button>
              </div>
            </div>
          )}

          {/* Empty Results */}
          {!loading && !error && suggestions.length === 0 && (
            <div className="flex flex-col items-center justify-center rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-4 py-8 text-center">
              <div
                className="flex h-8 w-8 items-center justify-center rounded-full"
                style={{
                  backgroundColor: "var(--success-soft)",
                  color: "var(--success-text)",
                }}
              >
                <Check className="h-4 w-4" />
              </div>
              <p className="mt-2 text-xs font-semibold text-[var(--text-primary)]">
                Tidak ada perubahan yang diperlukan
              </p>
              <p className="mt-0.5 text-[11px] text-[var(--text-muted)]">
                {mode === "spelling"
                  ? "Ejaan teks yang diblok sudah sesuai."
                  : mode === "italic"
                    ? "Tidak ditemukan istilah asing yang perlu dimiringkan."
                    : "Ejaan dan format italic teks sudah rapi."}
              </p>
            </div>
          )}

          {/* Suggestions List */}
          {!loading && !error && suggestions.length > 0 && (
            <div className="space-y-2">
              <div className="flex items-center justify-between px-0.5">
                <span className="text-[11px] font-medium text-[var(--text-secondary)] tabular-nums">
                  Ditemukan {suggestions.length} saran ({selectedCount} dipilih)
                </span>
                <button
                  type="button"
                  onClick={() => onToggleAll(!allChecked)}
                  className="text-[11px] font-medium text-[var(--accent-text)] hover:underline"
                >
                  {allChecked ? "Batal Pilih Semua" : "Pilih Semua"}
                </button>
              </div>

              <div className="space-y-1.5">
                {suggestions.map((item) => (
                  <label
                    key={item.id}
                    className="flex cursor-pointer items-start gap-2.5 rounded-xl border px-3 py-2.5 transition-colors duration-150"
                    style={
                      item.selected
                        ? {
                            backgroundColor: "var(--bg-surface-hover)",
                            borderColor: "var(--accent-border)",
                          }
                        : {
                            backgroundColor: "var(--bg-canvas)",
                            borderColor: "var(--border-subtle)",
                            opacity: 0.65,
                          }
                    }
                  >
                    <input
                      type="checkbox"
                      checked={item.selected}
                      onChange={() => onToggleItem(item.id)}
                      className="mt-0.5 h-3.5 w-3.5 shrink-0 rounded accent-[var(--accent)]"
                    />
                    <div className="min-w-0 flex-1">
                      <div className="flex flex-wrap items-center gap-1.5">
                        <span
                          className="rounded px-1.5 py-0.5 text-[10px] font-semibold uppercase"
                          style={
                            item.kind === "italic"
                              ? {
                                  backgroundColor: "var(--accent-soft)",
                                  color: "var(--accent-text)",
                                }
                              : {
                                  backgroundColor: "var(--warning-soft)",
                                  color: "var(--warning-text)",
                                }
                          }
                        >
                          {item.kind === "italic" ? "Italic" : "Ejaan"}
                        </span>

                        {item.kind === "replace" ? (
                          <span className="inline-flex flex-wrap items-center gap-1 text-xs">
                            <span className="text-[var(--text-muted)] line-through">
                              {item.original}
                            </span>
                            <ArrowRight className="h-3 w-3 text-[var(--text-muted)]" />
                            <strong className="font-semibold text-[var(--text-primary)]">
                              {item.replacement}
                            </strong>
                          </span>
                        ) : (
                          <span className="font-serif text-xs italic text-[var(--text-primary)]">
                            {item.original}
                          </span>
                        )}
                      </div>
                      <p className="mt-0.5 text-[11px] text-[var(--text-muted)]">
                        {item.reason}
                      </p>
                    </div>
                  </label>
                ))}
              </div>
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="flex items-center justify-between gap-2 border-t border-[var(--border-subtle)] px-4 py-3">
          <button
            type="button"
            disabled={loading || applying}
            onClick={onRetry}
            className="inline-flex items-center gap-1.5 rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-pill)] px-3 py-2 text-xs font-medium text-[var(--text-secondary)] transition-colors duration-150 hover:bg-[var(--bg-pill-hover)] hover:text-[var(--text-primary)] disabled:opacity-40"
          >
            <RefreshCw className="h-3.5 w-3.5" />
            <span>Analisis Ulang</span>
          </button>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onClose}
              className="rounded-xl px-3 py-2 text-xs font-medium text-[var(--text-secondary)] hover:bg-[var(--bg-pill)]"
            >
              Tutup
            </button>
            <button
              type="button"
              disabled={loading || applying || selectedCount === 0}
              onClick={onApply}
              className="inline-flex items-center gap-1.5 rounded-xl bg-[var(--accent)] px-3.5 py-2 text-xs font-semibold text-white transition-colors duration-150 hover:bg-[var(--accent-hover)] disabled:cursor-not-allowed disabled:opacity-45"
            >
              {applying && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
              <span>
                {applying
                  ? "Menerapkan..."
                  : `Terapkan (${selectedCount})`}
              </span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
