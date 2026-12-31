import { useEffect, useState } from "react";
import {
  AlertCircle,
  CheckCircle2,
  Eye,
  EyeOff,
  Loader2,
  Sparkles,
  X,
} from "lucide-react";
import { AI_PROVIDER_PRESETS, testAiConnection } from "../ai/client";
import type { AiProviderId, AiSettings } from "../types";

interface Props {
  open: boolean;
  settings: AiSettings;
  onClose: () => void;
  onSave: (next: AiSettings) => void;
}

export function AiSettingsModal({ open, settings, onClose, onSave }: Props) {
  const [draft, setDraft] = useState<AiSettings>(settings);
  const [showKey, setShowKey] = useState(false);
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<{
    ok: boolean;
    msg: string;
  } | null>(null);

  useEffect(() => {
    if (open) {
      setDraft(settings);
      setTestResult(null);
      setShowKey(false);
    }
  }, [open, settings]);

  if (!open) return null;

  const activePreset =
    AI_PROVIDER_PRESETS.find((p) => p.id === draft.provider) ??
    AI_PROVIDER_PRESETS[0];

  const handleSelectProvider = (id: AiProviderId) => {
    const preset = AI_PROVIDER_PRESETS.find((p) => p.id === id);
    if (!preset) return;
    setDraft((prev) => ({
      ...prev,
      provider: id,
      baseUrl: preset.baseUrl,
      model: preset.defaultModel || prev.model,
    }));
    setTestResult(null);
  };

  const handleTest = async () => {
    setTesting(true);
    setTestResult(null);
    try {
      const reply = await testAiConnection(draft);
      setTestResult({
        ok: true,
        msg: `Koneksi berhasil (${draft.model}): "${reply}"`,
      });
    } catch (err) {
      setTestResult({
        ok: false,
        msg: err instanceof Error ? err.message : String(err),
      });
    } finally {
      setTesting(false);
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-4 backdrop-blur-[2px]"
      style={{ backgroundColor: "var(--overlay-backdrop)" }}
      onClick={onClose}
    >
      <div
        className="flex max-h-[90vh] w-full max-w-md flex-col rounded-2xl border border-[var(--border-strong)] bg-[var(--bg-surface)] shadow-xl"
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
                Pengaturan AI Spelling &amp; Italic
              </h3>
              <p className="text-[11px] text-[var(--text-muted)]">
                Integrasi OpenRouter, Google AI Studio, OpenAI, Groq, atau Ollama
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Tutup pengaturan AI"
            className="rounded-lg p-1.5 text-[var(--text-muted)] transition-colors duration-150 hover:bg-[var(--bg-pill)] hover:text-[var(--text-primary)]"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        {/* Body */}
        <div className="space-y-4 overflow-y-auto p-4">
          {/* Master toggles */}
          <div className="space-y-2 rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-canvas)] p-3">
            <label className="flex cursor-pointer items-start justify-between gap-3">
              <div>
                <div className="text-xs font-semibold text-[var(--text-primary)]">
                  Aktifkan AI untuk Spelling &amp; Italic
                </div>
                <div className="text-[11px] text-[var(--text-muted)]">
                  Shortcut Spelling &amp; Italic akan menganalisis teks yang
                  diblok via AI terlebih dahulu.
                </div>
              </div>
              <input
                type="checkbox"
                checked={draft.enabled}
                onChange={(e) =>
                  setDraft((prev) => ({ ...prev, enabled: e.target.checked }))
                }
                className="mt-0.5 h-4 w-4 shrink-0 rounded accent-[var(--accent)]"
              />
            </label>

            <div className="border-t border-[var(--border-subtle)] pt-2">
              <label className="flex cursor-pointer items-start justify-between gap-3">
                <div>
                  <div className="text-xs font-medium text-[var(--text-primary)]">
                    Terapkan otomatis tanpa pratinjau
                  </div>
                  <div className="text-[11px] text-[var(--text-muted)]">
                    Jika nonaktif, daftar temuan AI ditampilkan dulu agar Anda
                    bisa mencentang/menolak perubahan.
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={draft.autoApply}
                  onChange={(e) =>
                    setDraft((prev) => ({
                      ...prev,
                      autoApply: e.target.checked,
                    }))
                  }
                  className="mt-0.5 h-4 w-4 shrink-0 rounded accent-[var(--accent)]"
                />
              </label>
            </div>
          </div>

          {/* Provider Presets */}
          <div>
            <label className="mb-1.5 block text-[11px] font-medium text-[var(--text-secondary)]">
              Provider API
            </label>
            <div className="flex flex-wrap gap-1.5">
              {AI_PROVIDER_PRESETS.map((preset) => {
                const isSelected = draft.provider === preset.id;
                return (
                  <button
                    key={preset.id}
                    type="button"
                    onClick={() => handleSelectProvider(preset.id)}
                    className="rounded-full border px-2.5 py-1 text-[11px] font-medium transition-colors duration-150"
                    style={
                      isSelected
                        ? {
                            backgroundColor: "var(--accent)",
                            borderColor: "var(--accent)",
                            color: "#ffffff",
                          }
                        : {
                            backgroundColor: "var(--bg-pill)",
                            borderColor: "var(--border-subtle)",
                            color: "var(--text-secondary)",
                          }
                    }
                  >
                    {preset.name}
                  </button>
                );
              })}
            </div>
          </div>

          {/* API Key */}
          <div>
            <label className="mb-1.5 block text-[11px] font-medium text-[var(--text-secondary)]">
              API Key{" "}
              {!activePreset.requiresKey && (
                <span className="font-normal text-[var(--text-muted)]">
                  (opsional)
                </span>
              )}
            </label>
            <div className="relative flex items-center">
              <input
                type={showKey ? "text" : "password"}
                value={draft.apiKey}
                onChange={(e) =>
                  setDraft((prev) => ({ ...prev, apiKey: e.target.value }))
                }
                placeholder={activePreset.keyPlaceholder}
                className="h-9 w-full rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-input)] pl-3 pr-9 font-mono text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)]"
              />
              <button
                type="button"
                onClick={() => setShowKey((v) => !v)}
                aria-label={showKey ? "Sembunyikan API Key" : "Lihat API Key"}
                className="absolute right-2 rounded-md p-1 text-[var(--text-muted)] hover:text-[var(--text-primary)]"
              >
                {showKey ? (
                  <EyeOff className="h-3.5 w-3.5" />
                ) : (
                  <Eye className="h-3.5 w-3.5" />
                )}
              </button>
            </div>
            <p className="mt-1 text-[10.5px] text-[var(--text-muted)]">
              Disimpan lokal di perangkat Anda.
              {activePreset.keyHelpUrl && (
                <>
                  {" "}
                  Dapatkan API Key di{" "}
                  <span className="font-mono text-[var(--accent-text)]">
                    {activePreset.keyHelpUrl.replace(/^https?:\/\//, "")}
                  </span>
                </>
              )}
            </p>
          </div>

          {/* Model ID */}
          <div>
            <label className="mb-1.5 block text-[11px] font-medium text-[var(--text-secondary)]">
              Model ID
            </label>
            <input
              type="text"
              value={draft.model}
              onChange={(e) =>
                setDraft((prev) => ({ ...prev, model: e.target.value }))
              }
              placeholder="Contoh: google/gemini-2.0-flash-001"
              className="h-9 w-full rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-input)] px-3 font-mono text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)]"
            />
            {activePreset.suggestedModels.length > 0 && (
              <div className="mt-1.5 flex flex-wrap gap-1">
                {activePreset.suggestedModels.map((m) => (
                  <button
                    key={m}
                    type="button"
                    onClick={() => setDraft((prev) => ({ ...prev, model: m }))}
                    className="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-pill)] px-2 py-0.5 font-mono text-[10px] text-[var(--text-secondary)] transition-colors duration-150 hover:border-[var(--accent-border)] hover:text-[var(--accent-text)]"
                  >
                    {m}
                  </button>
                ))}
              </div>
            )}
          </div>

          {/* Endpoint URL */}
          <div>
            <label className="mb-1.5 block text-[11px] font-medium text-[var(--text-secondary)]">
              Endpoint URL (OpenAI-Compatible)
            </label>
            <input
              type="url"
              value={draft.baseUrl}
              onChange={(e) =>
                setDraft((prev) => ({ ...prev, baseUrl: e.target.value }))
              }
              placeholder="https://openrouter.ai/api/v1/chat/completions"
              className="h-9 w-full rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-input)] px-3 font-mono text-[11px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)]"
            />
          </div>

          {/* Connection Test Feedback */}
          {testResult && (
            <div
              className="flex items-start gap-2 rounded-xl border px-3 py-2 text-[11px] leading-relaxed"
              style={
                testResult.ok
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
              {testResult.ok ? (
                <CheckCircle2 className="mt-0.5 h-3.5 w-3.5 shrink-0" />
              ) : (
                <AlertCircle className="mt-0.5 h-3.5 w-3.5 shrink-0" />
              )}
              <span>{testResult.msg}</span>
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="flex items-center justify-between gap-2 border-t border-[var(--border-subtle)] px-4 py-3">
          <button
            type="button"
            disabled={testing}
            onClick={handleTest}
            className="inline-flex items-center gap-1.5 rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-pill)] px-3 py-2 text-xs font-medium text-[var(--text-primary)] transition-colors duration-150 hover:bg-[var(--bg-pill-hover)] disabled:opacity-50"
          >
            {testing && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
            <span>{testing ? "Menguji..." : "Uji Koneksi"}</span>
          </button>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onClose}
              className="rounded-xl px-3 py-2 text-xs font-medium text-[var(--text-secondary)] hover:bg-[var(--bg-pill)]"
            >
              Batal
            </button>
            <button
              type="button"
              onClick={() => {
                onSave(draft);
                onClose();
              }}
              className="rounded-xl bg-[var(--accent)] px-3.5 py-2 text-xs font-semibold text-white transition-colors duration-150 hover:bg-[var(--accent-hover)]"
            >
              Simpan
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
