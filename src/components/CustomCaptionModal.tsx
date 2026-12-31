import { useState } from "react";
import { X } from "lucide-react";
import type { ShortcutAction } from "../types";

interface Props {
  open: boolean;
  onClose: () => void;
  onRun: (action: ShortcutAction, label: string) => void;
}

const PRESET_LABELS = [
  "Peta",
  "Bagan",
  "Rumus",
  "Grafik",
  "Skema",
  "Persamaan",
];

export function CustomCaptionModal({ open, onClose, onRun }: Props) {
  const [label, setLabel] = useState("Bagan");
  const [twoDigit, setTwoDigit] = useState(true);

  if (!open) return null;

  const trimmed = label.trim() || "Bagan";
  const previewNum = twoDigit ? "1.1" : "1";

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-4 backdrop-blur-[2px]"
      style={{ backgroundColor: "var(--overlay-backdrop)" }}
      onClick={onClose}
    >
      <div
        className="w-full max-w-sm rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-surface)] p-4 shadow-xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="mb-3.5 flex items-center justify-between">
          <div>
            <h3 className="text-sm font-semibold tracking-[-0.01em] text-[var(--text-primary)]">
              Caption Kustom
            </h3>
            <p className="text-[11px] text-[var(--text-muted)]">
              Sisipkan caption atau daftar otomatis dengan label khusus
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Tutup dialog"
            className="rounded-lg p-1.5 text-[var(--text-muted)] transition-colors duration-150 hover:bg-[var(--bg-pill)] hover:text-[var(--text-primary)]"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="space-y-3.5">
          <div>
            <label className="mb-1.5 block text-[11px] font-medium text-[var(--text-secondary)]">
              Label Caption
            </label>
            <input
              type="text"
              value={label}
              onChange={(e) => setLabel(e.target.value)}
              placeholder="Contoh: Bagan, Peta, Rumus..."
              className="h-9 w-full rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-input)] px-3 text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)]"
            />
            <div className="mt-2 flex flex-wrap gap-1.5">
              {PRESET_LABELS.map((p) => {
                const isSelected = label === p;
                return (
                  <button
                    key={p}
                    type="button"
                    onClick={() => setLabel(p)}
                    className="rounded-full border px-2.5 py-0.5 text-[11px] font-medium transition-colors duration-150"
                    style={
                      isSelected
                        ? {
                            backgroundColor: "var(--accent-soft)",
                            borderColor: "var(--accent-border)",
                            color: "var(--accent-text)",
                          }
                        : {
                            backgroundColor: "var(--bg-pill)",
                            borderColor: "var(--border-subtle)",
                            color: "var(--text-secondary)",
                          }
                    }
                  >
                    {p}
                  </button>
                );
              })}
            </div>
          </div>

          <label className="flex cursor-pointer items-center gap-2 text-xs text-[var(--text-secondary)]">
            <input
              type="checkbox"
              checked={twoDigit}
              onChange={(e) => setTwoDigit(e.target.checked)}
              className="h-3.5 w-3.5 rounded accent-[var(--accent)]"
            />
            <span>Format 2 digit per BAB (mengikuti nomor BAB aktif)</span>
          </label>

          {/* Live Paper Preview */}
          <div className="space-y-1">
            <span className="text-[10.5px] font-medium text-[var(--text-muted)]">
              Pratinjau di Dokumen
            </span>
            <div
              className="rounded-xl border px-3 py-2.5 text-center font-serif text-xs"
              style={{
                backgroundColor: "var(--paper-bg)",
                borderColor: "var(--paper-border)",
                color: "var(--paper-text)",
              }}
            >
              <strong className="font-bold">
                {trimmed} {previewNum}
              </strong>{" "}
              <span style={{ color: "var(--paper-muted)" }}>
                Judul keterangan...
              </span>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-2 pt-1">
            <button
              type="button"
              onClick={() => {
                onRun(
                  {
                    action: "custom_caption",
                    label: trimmed,
                    two_digit: twoDigit,
                  },
                  `Caption ${trimmed}`
                );
                onClose();
              }}
              className="rounded-xl bg-[var(--accent)] px-3 py-2 text-xs font-semibold text-white transition-colors duration-150 hover:bg-[var(--accent-hover)]"
            >
              Sisipkan Caption
            </button>
            <button
              type="button"
              onClick={() => {
                onRun(
                  { action: "insert_custom_list", label: trimmed },
                  `Daftar ${trimmed}`
                );
                onClose();
              }}
              className="rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-pill)] px-3 py-2 text-xs font-semibold text-[var(--text-primary)] transition-colors duration-150 hover:bg-[var(--bg-pill-hover)]"
            >
              Buat Daftar {trimmed}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
