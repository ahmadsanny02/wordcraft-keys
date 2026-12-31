import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  AlertCircle,
  BookOpen,
  CheckCircle2,
  Hash,
  Keyboard,
  Loader2,
  Settings,
  X,
} from "lucide-react";
import { api } from "./api";
import {
  analyzeTextWithAi,
  isAiConfigured,
  loadAiSettings,
  saveAiSettings,
} from "./ai/client";
import { ConnectionBar } from "./components/ConnectionBar";
import { TemplateSelector } from "./components/TemplateSelector";
import { CounterHud } from "./components/CounterHud";
import { FrontMatterQuickBar, ShortcutGrid } from "./components/ShortcutGrid";
import { CustomCaptionModal } from "./components/CustomCaptionModal";
import { AiSettingsModal } from "./components/AiSettingsModal";
import { AiReviewModal } from "./components/AiReviewModal";
import { MiniRibbonBar } from "./components/MiniRibbonBar";
import type {
  AiReviewMode,
  AiSettings,
  AiSuggestion,
  AppStatus,
  DocumentCounter,
  SelectedTextRange,
  ShortcutAction,
  ShortcutBinding,
  TemplateConfig,
} from "./types";

type ThemeMode = "dark" | "light";
type CompactTab = "shortcuts" | "template" | "tools";
type BannerStatus = "loading" | "success" | "error";

interface AiStatusBanner {
  status: BannerStatus;
  title: string;
  detail?: string;
}

const THEME_STORAGE_KEY = "wordcraft-keys-theme";

function getInitialTheme(): ThemeMode {
  try {
    const saved = window.localStorage.getItem(THEME_STORAGE_KEY);
    if (saved === "light" || saved === "dark") return saved;
  } catch {
    // ignore storage errors
  }
  return "dark";
}

export default function App() {
  const [status, setStatus] = useState<AppStatus | null>(null);
  const [templates, setTemplates] = useState<TemplateConfig[]>([]);
  const [shortcuts, setShortcuts] = useState<ShortcutBinding[]>([]);
  const [alwaysOnTop, setAlwaysOnTop] = useState(false);
  const [miniRibbon, setMiniRibbon] = useState(false);
  const wasMiniRibbonRef = useRef(false);
  const [launching, setLaunching] = useState(false);
  const [captionModalOpen, setCaptionModalOpen] = useState(false);
  const [aiSettings, setAiSettings] = useState<AiSettings>(loadAiSettings);
  const [aiSettingsOpen, setAiSettingsOpen] = useState(false);
  const [aiReviewOpen, setAiReviewOpen] = useState(false);
  const [aiReviewMode, setAiReviewMode] = useState<AiReviewMode>("spelling");
  const [aiRange, setAiRange] = useState<SelectedTextRange | null>(null);
  const [aiLoading, setAiLoading] = useState(false);
  const [aiApplying, setAiApplying] = useState(false);
  const [aiError, setAiError] = useState<string | null>(null);
  const [aiSuggestions, setAiSuggestions] = useState<AiSuggestion[]>([]);
  const [aiBusyMode, setAiBusyMode] = useState<AiReviewMode | null>(null);
  const [aiBanner, setAiBanner] = useState<AiStatusBanner | null>(null);
  const aiSettingsRef = useRef<AiSettings>(aiSettings);
  const bannerTimerRef = useRef<number | null>(null);

  const [theme, setTheme] = useState<ThemeMode>(getInitialTheme);
  const [compactTab, setCompactTab] = useState<CompactTab>("shortcuts");
  const [toast, setToast] = useState<{
    status: BannerStatus;
    msg: string;
  } | null>(null);
  const toastTimerRef = useRef<number | null>(null);

  const showAiBanner = (banner: AiStatusBanner | null, autoDismissMs?: number) => {
    if (bannerTimerRef.current !== null) {
      window.clearTimeout(bannerTimerRef.current);
      bannerTimerRef.current = null;
    }
    setAiBanner(banner);
    if (banner && autoDismissMs) {
      bannerTimerRef.current = window.setTimeout(() => {
        setAiBanner(null);
        bannerTimerRef.current = null;
      }, autoDismissMs);
    }
  };

  useEffect(() => {
    aiSettingsRef.current = aiSettings;
    saveAiSettings(aiSettings);
    api.setAiEnabled(aiSettings.enabled).catch(() => {});
  }, [aiSettings]);

  const anyModalOpen = aiReviewOpen || aiSettingsOpen || captionModalOpen;

  useEffect(() => {
    if (miniRibbon) {
      wasMiniRibbonRef.current = true;
      api
        .setWindowMode(anyModalOpen ? "ribbon_modal" : "ribbon")
        .catch(() => {});
    } else if (wasMiniRibbonRef.current) {
      wasMiniRibbonRef.current = false;
      api.setWindowMode("full", alwaysOnTop).catch(() => {});
    }
  }, [miniRibbon, anyModalOpen, alwaysOnTop]);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    try {
      window.localStorage.setItem(THEME_STORAGE_KEY, theme);
    } catch {
      // ignore storage errors
    }
  }, [theme]);

  const showToast = (
    statusOrOk: boolean | BannerStatus,
    msg: string,
    durationMs?: number
  ) => {
    if (toastTimerRef.current !== null) {
      window.clearTimeout(toastTimerRef.current);
      toastTimerRef.current = null;
    }
    const status: BannerStatus =
      typeof statusOrOk === "boolean"
        ? statusOrOk
          ? "success"
          : "error"
        : statusOrOk;
    setToast({ status, msg });
    if (status !== "loading") {
      const ms = durationMs ?? (status === "error" ? 5500 : 3200);
      toastTimerRef.current = window.setTimeout(() => {
        setToast(null);
        toastTimerRef.current = null;
      }, ms);
    }
  };

  const refresh = async () => {
    try {
      const [st, tpls, scs] = await Promise.all([
        api.getStatus(),
        api.listTemplates(),
        api.getShortcuts(),
      ]);
      setStatus(st);
      setTemplates(tpls);
      setShortcuts(scs);
    } catch (err) {
      showToast(false, String(err));
    }
  };

  useEffect(() => {
    refresh();

    const unlistenCounter = listen<DocumentCounter>("counter-updated", (ev) => {
      setStatus((prev) => (prev ? { ...prev, counter: ev.payload } : prev));
    });

    const unlistenFeedback = listen<{
      ok: boolean;
      label: string;
      error?: string;
    }>("shortcut-feedback", (ev) => {
      if (ev.payload.ok) {
        showToast(true, `Diterapkan: ${ev.payload.label}`);
      } else {
        showToast(false, ev.payload.error || `Gagal: ${ev.payload.label}`);
      }
    });

    const unlistenConn = listen<AppStatus["connection"]>(
      "connection-changed",
      (ev) => {
        setStatus((prev) => (prev ? { ...prev, connection: ev.payload } : prev));
      }
    );

    const unlistenTpl = listen<string>("template-changed", (ev) => {
      setStatus((prev) =>
        prev ? { ...prev, active_template_id: ev.payload } : prev
      );
    });

    const unlistenCaptionModal = listen<boolean>(
      "open-custom-caption-modal",
      () => {
        setCaptionModalOpen(true);
      }
    );

    const unlistenAiReview = listen<string>("ai-review-request", (ev) => {
      const mode: AiReviewMode =
        ev.payload === "italic"
          ? "italic"
          : ev.payload === "both"
            ? "both"
            : "spelling";
      void runAiReview(mode);
    });

    return () => {
      unlistenCounter.then((fn) => fn());
      unlistenFeedback.then((fn) => fn());
      unlistenConn.then((fn) => fn());
      unlistenTpl.then((fn) => fn());
      unlistenCaptionModal.then((fn) => fn());
      unlistenAiReview.then((fn) => fn());
    };
  }, []);

  const runAiReview = async (
    mode: AiReviewMode,
    reuseRange?: SelectedTextRange
  ) => {
    const currentSettings = aiSettingsRef.current;
    const modeLabel =
      mode === "italic"
        ? "AI Italic"
        : mode === "both"
          ? "AI Spelling & Italic"
          : "AI Spelling";

    if (!isAiConfigured(currentSettings)) {
      await api.showMainWindow().catch(() => {});
      setAiSettingsOpen(true);
      showAiBanner({
        status: "error",
        title: `${modeLabel} belum dikonfigurasi`,
        detail: "Isi API Key & Model di Pengaturan AI terlebih dahulu.",
      });
      showToast("error", "Lengkapi API Key & Model di Pengaturan AI.");
      return;
    }

    let range = reuseRange ?? null;
    if (!range) {
      setAiBusyMode(mode);
      showAiBanner({
        status: "loading",
        title: `${modeLabel}: membaca teks yang diblok...`,
        detail: "Mengambil seleksi aktif dari WordCraft",
      });
      try {
        range = await api.getSelectedTextRange();
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        setAiBusyMode(null);
        showAiBanner({
          status: "error",
          title: `${modeLabel} gagal membaca teks`,
          detail: msg,
        });
        showToast("error", msg);
        return;
      }
    }

    if (currentSettings.autoApply && !reuseRange) {
      setAiBusyMode(mode);
      showAiBanner({
        status: "loading",
        title: `${modeLabel} sedang menganalisis...`,
        detail: `Model: ${currentSettings.model}`,
      });
      showToast("loading", `${modeLabel}: menganalisis teks...`);
      try {
        const items = await analyzeTextWithAi(
          currentSettings,
          mode,
          range.text
        );
        if (items.length === 0) {
          showAiBanner(
            {
              status: "success",
              title: `${modeLabel} selesai`,
              detail: "Tidak ada kesalahan ejaan / istilah asing yang perlu diubah.",
            },
            6000
          );
          showToast("success", `${modeLabel}: tidak ada perubahan diperlukan.`);
          return;
        }
        const applied = await api.applyAiEdits(
          range.story,
          range.slices,
          items.map((item) => ({
            kind: item.kind,
            original: item.original,
            replacement: item.replacement ?? null,
          }))
        );
        const sample = items
          .slice(0, 3)
          .map((i) =>
            i.kind === "replace" ? `${i.original} → ${i.replacement}` : i.original
          )
          .join(", ");
        showAiBanner(
          {
            status: "success",
            title: `${modeLabel} berhasil (${applied} perubahan diterapkan)`,
            detail: sample + (items.length > 3 ? ", ..." : ""),
          },
          7000
        );
        showToast("success", `${modeLabel}: ${applied} perubahan diterapkan.`);
      } catch (err) {
        const msg = err instanceof Error ? err.message : String(err);
        showAiBanner({
          status: "error",
          title: `${modeLabel} gagal`,
          detail: msg,
        });
        showToast("error", msg);
      } finally {
        setAiBusyMode(null);
      }
      return;
    }

    await api.showMainWindow().catch(() => {});
    setAiBusyMode(mode);
    setAiReviewMode(mode);
    setAiRange(range);
    setAiSuggestions([]);
    setAiError(null);
    setAiLoading(true);
    setAiReviewOpen(true);
    showAiBanner({
      status: "loading",
      title: `${modeLabel} sedang menganalisis...`,
      detail: `Model: ${currentSettings.model}`,
    });

    try {
      const items = await analyzeTextWithAi(currentSettings, mode, range.text);
      setAiSuggestions(items);
      showAiBanner(
        {
          status: "success",
          title:
            items.length > 0
              ? `${modeLabel}: ditemukan ${items.length} saran`
              : `${modeLabel}: teks sudah rapi`,
          detail:
            items.length > 0
              ? "Tinjau dan klik Terapkan di jendela AI Review."
              : "Tidak ada perubahan yang diperlukan.",
        },
        6000
      );
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setAiError(msg);
      showAiBanner({
        status: "error",
        title: `${modeLabel} gagal`,
        detail: msg,
      });
    } finally {
      setAiLoading(false);
      setAiBusyMode(null);
    }
  };

  const handleApplyAiSuggestions = async () => {
    if (!aiRange) return;
    const chosen = aiSuggestions.filter((s) => s.selected);
    if (chosen.length === 0) return;

    setAiApplying(true);
    showAiBanner({
      status: "loading",
      title: "Menerapkan perubahan AI ke WordCraft...",
      detail: `${chosen.length} item terpilih`,
    });
    try {
      const applied = await api.applyAiEdits(
        aiRange.story,
        aiRange.slices,
        chosen.map((item) => ({
          kind: item.kind,
          original: item.original,
          replacement: item.replacement ?? null,
        }))
      );
      setAiReviewOpen(false);
      showAiBanner(
        {
          status: "success",
          title: `Berhasil menerapkan ${applied} perubahan ke WordCraft`,
        },
        6000
      );
      showToast("success", `AI menerapkan ${applied} perubahan ke WordCraft.`);
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      setAiError(msg);
      showAiBanner({
        status: "error",
        title: "Gagal menerapkan perubahan ke WordCraft",
        detail: msg,
      });
      showToast("error", msg);
    } finally {
      setAiApplying(false);
    }
  };

  const handleRunAction = async (action: ShortcutAction, label: string) => {
    if (
      aiSettingsRef.current.enabled &&
      (action.action === "spelling_check" || action.action === "italic_foreign")
    ) {
      await runAiReview(
        action.action === "italic_foreign" ? "italic" : "spelling"
      );
      return;
    }

    try {
      const updated = await api.executeAction(action);
      setStatus((s) => (s ? { ...s, counter: updated } : s));
      showToast(true, `Diterapkan: ${label}`);
    } catch (err) {
      showToast(false, String(err));
    }
  };

  if (!status) {
    return (
      <div className="flex h-screen items-center justify-center bg-[var(--bg-canvas)] text-xs text-[var(--text-muted)]">
        Memuat WordCraft Keys...
      </div>
    );
  }

  const templatePanel = (
    <TemplateSelector
      templates={templates}
      activeId={status.active_template_id}
      onSelect={async (id) => {
        try {
          const tpl = await api.setActiveTemplate(id);
          setStatus((s) => (s ? { ...s, active_template_id: tpl.id } : s));
          showToast(true, `Template: ${tpl.name}`);
        } catch (err) {
          showToast(false, String(err));
        }
      }}
      onImport={async (rawJson) => {
        try {
          const tpl = await api.importTemplateJson(rawJson);
          const tpls = await api.listTemplates();
          setTemplates(tpls);
          showToast(true, `Template '${tpl.name}' diimpor`);
        } catch (err) {
          showToast(false, String(err));
        }
      }}
    />
  );

  const counterPanel = (
    <CounterHud
      counter={status.counter}
      onUpdate={async (next) => {
        const updated = await api.setCounter(next);
        setStatus((s) => (s ? { ...s, counter: updated } : s));
      }}
      onReset={async () => {
        const updated = await api.resetCounter();
        setStatus((s) => (s ? { ...s, counter: updated } : s));
        showToast(true, "Counter direset ke awal");
      }}
    />
  );

  const frontMatterPanel = (
    <FrontMatterQuickBar
      disabled={!status.connection.connected}
      onRun={handleRunAction}
    />
  );

  const shortcutPanel = (
    <ShortcutGrid
      shortcuts={shortcuts}
      disabled={!status.connection.connected}
      aiEnabled={aiSettings.enabled}
      aiBusyMode={aiBusyMode}
      onRun={handleRunAction}
    />
  );

  const compactTabs: {
    id: CompactTab;
    label: string;
    icon: typeof Keyboard;
  }[] = [
    { id: "shortcuts", label: "Shortcuts", icon: Keyboard },
    { id: "template", label: "Template", icon: BookOpen },
    { id: "tools", label: "Counter & Aksi", icon: Hash },
  ];

  const modalsElement = (
    <>
      <CustomCaptionModal
        open={captionModalOpen}
        onClose={() => setCaptionModalOpen(false)}
        onRun={handleRunAction}
      />

      <AiSettingsModal
        open={aiSettingsOpen}
        settings={aiSettings}
        onClose={() => setAiSettingsOpen(false)}
        onSave={(next) => {
          setAiSettings(next);
          showToast(
            true,
            next.enabled
              ? `AI aktif (${next.model})`
              : "Pengaturan AI disimpan (nonaktif)"
          );
        }}
      />

      <AiReviewModal
        open={aiReviewOpen}
        mode={aiReviewMode}
        modelName={aiSettings.model}
        selectedText={aiRange?.text ?? ""}
        loading={aiLoading}
        applying={aiApplying}
        error={aiError}
        suggestions={aiSuggestions}
        onClose={() => setAiReviewOpen(false)}
        onChangeMode={(nextMode) => {
          if (aiRange) {
            void runAiReview(nextMode, aiRange);
          }
        }}
        onRetry={() => {
          if (aiRange) {
            void runAiReview(aiReviewMode, aiRange);
          } else {
            void runAiReview(aiReviewMode);
          }
        }}
        onOpenSettings={() => {
          setAiReviewOpen(false);
          setAiSettingsOpen(true);
        }}
        onToggleItem={(id) => {
          setAiSuggestions((prev) =>
            prev.map((item) =>
              item.id === id ? { ...item, selected: !item.selected } : item
            )
          );
        }}
        onToggleAll={(checked) => {
          setAiSuggestions((prev) =>
            prev.map((item) => ({ ...item, selected: checked }))
          );
        }}
        onApply={() => {
          void handleApplyAiSuggestions();
        }}
      />
    </>
  );

  if (miniRibbon) {
    return (
      <div className="h-screen w-screen overflow-hidden bg-[var(--bg-canvas)] text-[var(--text-primary)]">
        {!anyModalOpen && (
          <MiniRibbonBar
            connection={status.connection}
            aiEnabled={aiSettings.enabled}
            aiBusyMode={aiBusyMode}
            statusMessage={
              aiBanner
                ? { status: aiBanner.status, text: aiBanner.title }
                : toast
                  ? { status: toast.status, text: toast.msg }
                  : null
            }
            onRun={handleRunAction}
            onOpenAiSettings={() => setAiSettingsOpen(true)}
            onExpandFull={() => setMiniRibbon(false)}
            onStartDrag={() => {
              void api.startWindowDrag();
            }}
          />
        )}
        {modalsElement}
      </div>
    );
  }

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-[var(--bg-canvas)] text-[var(--text-primary)]">
      {/* Sticky Top Command Bar */}
      <ConnectionBar
        connection={status.connection}
        hotkeys={status.hotkeys}
        alwaysOnTop={alwaysOnTop}
        launching={launching}
        theme={theme}
        aiEnabled={aiSettings.enabled}
        aiConfigured={isAiConfigured(aiSettings)}
        aiBusy={aiBusyMode !== null || aiApplying}
        onOpenAiSettings={() => setAiSettingsOpen(true)}
        onEnterMiniRibbon={() => setMiniRibbon(true)}
        onToggleTheme={() =>
          setTheme((prev) => (prev === "dark" ? "light" : "dark"))
        }
        onLaunch={async () => {
          setLaunching(true);
          try {
            const conn = await api.launchWordCraft();
            setStatus((s) => (s ? { ...s, connection: conn } : s));
            showToast(true, "WordCraft dibuka & terhubung!");
          } catch (err) {
            showToast(false, String(err));
          } finally {
            setLaunching(false);
          }
        }}
        onConnect={async (port, token) => {
          try {
            const conn = await api.connectWordCraft(port, token);
            setStatus((s) => (s ? { ...s, connection: conn } : s));
            showToast(true, `Terhubung ke port ${port}`);
          } catch (err) {
            showToast(false, String(err));
          }
        }}
        onDisconnect={async () => {
          const conn = await api.disconnectWordCraft();
          setStatus((s) => (s ? { ...s, connection: conn } : s));
          showToast(true, "Koneksi diputus");
        }}
        onToggleShortcuts={async () => {
          const next = !status.hotkeys.enabled;
          const hk = await api.setShortcutsEnabled(next);
          setStatus((s) => (s ? { ...s, hotkeys: hk } : s));
          showToast(
            true,
            next ? "Global shortcuts aktif" : "Global shortcuts dijeda"
          );
        }}
        onTogglePin={async () => {
          const next = !alwaysOnTop;
          await api.setAlwaysOnTop(next);
          setAlwaysOnTop(next);
        }}
      />

      {/* Persistent AI Status Indicator Banner (Loading / Success / Error) */}
      {aiBanner && (
        <div
          role="status"
          aria-live="polite"
          className="flex items-center justify-between gap-3 border-b px-3.5 py-2 text-xs"
          style={
            aiBanner.status === "loading"
              ? {
                  backgroundColor: "var(--accent-soft)",
                  borderColor: "var(--accent-border)",
                  color: "var(--accent-text)",
                }
              : aiBanner.status === "success"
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
          <div className="flex min-w-0 items-center gap-2">
            {aiBanner.status === "loading" ? (
              <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin" />
            ) : aiBanner.status === "success" ? (
              <CheckCircle2 className="h-3.5 w-3.5 shrink-0" />
            ) : (
              <AlertCircle className="h-3.5 w-3.5 shrink-0" />
            )}
            <div className="min-w-0">
              <span className="font-semibold">{aiBanner.title}</span>
              {aiBanner.detail && (
                <span className="ml-1.5 opacity-85">— {aiBanner.detail}</span>
              )}
            </div>
          </div>

          <div className="flex shrink-0 items-center gap-1.5">
            {aiBanner.status === "error" && (
              <button
                type="button"
                onClick={() => setAiSettingsOpen(true)}
                className="inline-flex items-center gap-1 rounded-md border border-current/25 px-2 py-0.5 text-[11px] font-medium hover:bg-white/10"
              >
                <Settings className="h-3 w-3" />
                <span>Pengaturan AI</span>
              </button>
            )}
            {aiBanner.status !== "loading" && (
              <button
                type="button"
                onClick={() => showAiBanner(null)}
                aria-label="Tutup status AI"
                className="rounded p-0.5 opacity-80 hover:opacity-100"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            )}
          </div>
        </div>
      )}

      {/* Narrow / Floating HUD Mode (< 840px): Segmented Tabs */}
      <div className="flex min-h-0 flex-1 flex-col min-[840px]:hidden">
        <nav
          aria-label="Navigasi Panel"
          className="border-b border-[var(--border-subtle)] bg-[var(--bg-chrome)] px-3 py-2"
        >
          <div className="grid grid-cols-3 gap-1 rounded-xl bg-[var(--bg-canvas)] p-1">
            {compactTabs.map((tab) => {
              const Icon = tab.icon;
              const isActive = compactTab === tab.id;
              return (
                <button
                  key={tab.id}
                  type="button"
                  onClick={() => setCompactTab(tab.id)}
                  className="inline-flex items-center justify-center gap-1.5 rounded-lg px-2 py-1.5 text-xs font-medium transition-colors duration-150"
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
                  <Icon className="h-3.5 w-3.5" />
                  <span>{tab.label}</span>
                </button>
              );
            })}
          </div>
        </nav>

        <main className="flex-1 overflow-y-auto px-3.5 py-3">
          {compactTab === "shortcuts" && shortcutPanel}
          {compactTab === "template" && templatePanel}
          {compactTab === "tools" && (
            <div className="space-y-5">
              {counterPanel}
              <div className="border-t border-[var(--border-subtle)]" />
              {frontMatterPanel}
            </div>
          )}
        </main>
      </div>

      {/* Wide / Desktop Studio Mode (>= 840px): 2-Column Independent Scroll */}
      <div className="hidden min-h-0 flex-1 min-[840px]:grid min-[840px]:grid-cols-[316px_1fr]">
        <aside className="space-y-5 overflow-y-auto border-r border-[var(--border-subtle)] bg-[var(--bg-chrome)] p-4">
          {templatePanel}
          <div className="border-t border-[var(--border-subtle)]" />
          {counterPanel}
          <div className="border-t border-[var(--border-subtle)]" />
          {frontMatterPanel}
        </aside>

        <main className="overflow-y-auto px-5 py-4">{shortcutPanel}</main>
      </div>

      {modalsElement}

      {toast && (
        <div
          role="status"
          aria-live="polite"
          className="fixed right-4 bottom-4 z-50 flex max-w-sm items-center gap-2 rounded-xl border px-3.5 py-2 text-xs font-medium shadow-lg"
          style={
            toast.status === "loading"
              ? {
                  backgroundColor: "var(--bg-surface)",
                  borderColor: "var(--accent-border)",
                  color: "var(--accent-text)",
                }
              : toast.status === "success"
                ? {
                    backgroundColor: "var(--bg-surface)",
                    borderColor: "var(--success-border)",
                    color: "var(--success-text)",
                  }
                : {
                    backgroundColor: "var(--bg-surface)",
                    borderColor: "var(--danger-border)",
                    color: "var(--danger-text)",
                  }
          }
        >
          {toast.status === "loading" ? (
            <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin" />
          ) : toast.status === "success" ? (
            <CheckCircle2 className="h-3.5 w-3.5 shrink-0" />
          ) : (
            <AlertCircle className="h-3.5 w-3.5 shrink-0" />
          )}
          <span className="break-words">{toast.msg}</span>
        </div>
      )}
    </div>
  );
}
