import { useMemo, useState } from "react";
import {
  ChevronDown,
  ChevronsDownUp,
  ChevronsUpDown,
  Loader2,
  Search,
  Sparkles,
  X,
} from "lucide-react";
import { KeycapCombo } from "./KeycapCombo";
import type {
  FrontMatterKind,
  ShortcutAction,
  ShortcutBinding,
} from "../types";

interface FrontMatterProps {
  disabled: boolean;
  onRun: (action: ShortcutAction, label: string) => void;
}

const FRONT_MATTER_ITEMS: { kind: FrontMatterKind; label: string }[] = [
  { kind: "kata_pengantar", label: "Kata Pengantar" },
  { kind: "abstrak", label: "Abstrak" },
  { kind: "daftar_isi", label: "Daftar Isi" },
  { kind: "daftar_gambar", label: "Daftar Gambar" },
  { kind: "daftar_tabel", label: "Daftar Tabel" },
];

export function FrontMatterQuickBar({ disabled, onRun }: FrontMatterProps) {
  return (
    <section className="space-y-2.5">
      <div className="flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-[0.06em] text-[var(--text-muted)]">
        <Sparkles className="h-3.5 w-3.5 text-[var(--accent-text)]" />
        <span>Sisip Cepat Bagian Awal</span>
      </div>
      <div className="flex flex-wrap gap-1.5">
        {FRONT_MATTER_ITEMS.map((item) => (
          <button
            key={item.kind}
            type="button"
            disabled={disabled}
            onClick={() =>
              onRun({ action: "front_matter", kind: item.kind }, item.label)
            }
            className="rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-2.5 py-1.5 text-xs font-medium text-[var(--text-primary)] transition-colors duration-150 hover:border-[var(--accent-border)] hover:bg-[var(--accent-soft)] hover:text-[var(--accent-text)] disabled:cursor-not-allowed disabled:opacity-40"
          >
            {item.label}
          </button>
        ))}
      </div>
    </section>
  );
}

interface ShortcutGridProps {
  shortcuts: ShortcutBinding[];
  disabled: boolean;
  aiEnabled?: boolean;
  aiBusyMode?: "spelling" | "italic" | "both" | null;
  onRun: (action: ShortcutAction, label: string) => void;
}

const ALL_CATEGORY = "__ALL__";

export function ShortcutGrid({
  shortcuts,
  disabled,
  aiEnabled = false,
  aiBusyMode = null,
  onRun,
}: ShortcutGridProps) {
  const [query, setQuery] = useState("");
  const [activeCategory, setActiveCategory] = useState<string>(ALL_CATEGORY);
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});

  const allCategories = useMemo(
    () => Array.from(new Set(shortcuts.map((s) => s.category))),
    [shortcuts]
  );

  const q = query.trim().toLowerCase();

  const filtered = useMemo(() => {
    return shortcuts.filter((s) => {
      const matchesCat =
        activeCategory === ALL_CATEGORY || s.category === activeCategory;
      if (!matchesCat) return false;
      if (!q) return true;
      return (
        s.label.toLowerCase().includes(q) ||
        s.description.toLowerCase().includes(q) ||
        s.keys.toLowerCase().includes(q) ||
        s.category.toLowerCase().includes(q)
      );
    });
  }, [shortcuts, activeCategory, q]);

  const visibleCategories = useMemo(
    () => Array.from(new Set(filtered.map((s) => s.category))),
    [filtered]
  );

  const allVisibleCollapsed =
    visibleCategories.length > 0 &&
    visibleCategories.every((cat) => !!collapsed[cat]);

  const toggleCategory = (cat: string) => {
    setCollapsed((prev) => ({ ...prev, [cat]: !prev[cat] }));
  };

  const toggleAllVisible = () => {
    const nextState = !allVisibleCollapsed;
    setCollapsed((prev) => {
      const next = { ...prev };
      for (const cat of visibleCategories) {
        next[cat] = nextState;
      }
      return next;
    });
  };

  return (
    <div className="space-y-4">
      {/* Sticky Search + Category Filter Pills */}
      <div className="sticky top-0 z-10 -mx-1 space-y-2.5 bg-[var(--bg-canvas)] px-1 pb-2 pt-0.5">
        <div className="relative flex items-center">
          <Search className="pointer-events-none absolute left-3 h-3.5 w-3.5 text-[var(--text-muted)]" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={`Cari ${shortcuts.length} shortcut (contoh: caption, pdf, romawi, heading)...`}
            className="h-9 w-full rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-surface)] pl-9 pr-20 text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] transition-colors duration-150 focus:border-[var(--accent-border)]"
          />
          <div className="absolute right-2 flex items-center gap-1.5">
            {query && (
              <button
                type="button"
                onClick={() => setQuery("")}
                aria-label="Hapus pencarian"
                className="rounded-md p-1 text-[var(--text-muted)] hover:bg-[var(--bg-pill)] hover:text-[var(--text-primary)]"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            )}
            <span className="rounded-md bg-[var(--bg-pill)] px-1.5 py-0.5 font-mono text-[10.5px] font-medium text-[var(--text-muted)] tabular-nums">
              {filtered.length}/{shortcuts.length}
            </span>
          </div>
        </div>

        {/* Category Filter Pills + Collapse/Expand All */}
        <div className="flex items-center gap-2">
          <div className="no-scrollbar flex min-w-0 flex-1 items-center gap-1.5 overflow-x-auto pb-0.5">
            <button
              type="button"
              onClick={() => setActiveCategory(ALL_CATEGORY)}
              className="shrink-0 rounded-full border px-2.5 py-1 text-[11px] font-medium transition-colors duration-150"
              style={
                activeCategory === ALL_CATEGORY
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
              Semua
            </button>
            {allCategories.map((cat) => {
              const isActive = activeCategory === cat;
              return (
                <button
                  key={cat}
                  type="button"
                  onClick={() =>
                    setActiveCategory((prev) =>
                      prev === cat ? ALL_CATEGORY : cat
                    )
                  }
                  className="shrink-0 rounded-full border px-2.5 py-1 text-[11px] font-medium transition-colors duration-150"
                  style={
                    isActive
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
                  {cat}
                </button>
              );
            })}
          </div>

          {visibleCategories.length > 0 && !q && (
            <button
              type="button"
              onClick={toggleAllVisible}
              title={
                allVisibleCollapsed
                  ? "Buka semua kategori"
                  : "Tutup semua kategori"
              }
              className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-pill)] px-2 py-1 text-[11px] font-medium text-[var(--text-secondary)] transition-colors duration-150 hover:bg-[var(--bg-pill-hover)] hover:text-[var(--text-primary)]"
            >
              {allVisibleCollapsed ? (
                <>
                  <ChevronsUpDown className="h-3 w-3" />
                  <span className="hidden sm:inline">Buka Semua</span>
                </>
              ) : (
                <>
                  <ChevronsDownUp className="h-3 w-3" />
                  <span className="hidden sm:inline">Tutup Semua</span>
                </>
              )}
            </button>
          )}
        </div>
      </div>

      {/* Empty Search State */}
      {visibleCategories.length === 0 ? (
        <div className="flex flex-col items-center justify-center rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-4 py-10 text-center">
          <p className="text-xs font-medium text-[var(--text-primary)]">
            Tidak ada shortcut yang cocok dengan &ldquo;{query}&rdquo;
          </p>
          <p className="mt-1 text-[11px] text-[var(--text-muted)]">
            Coba kata kunci lain atau tampilkan semua kategori.
          </p>
          <button
            type="button"
            onClick={() => {
              setQuery("");
              setActiveCategory(ALL_CATEGORY);
            }}
            className="mt-3 rounded-lg bg-[var(--bg-pill)] px-3 py-1.5 text-xs font-medium text-[var(--text-primary)] hover:bg-[var(--bg-pill-hover)]"
          >
            Reset Filter
          </button>
        </div>
      ) : (
        /* Grouped Interactive Shortcut List */
        <div className="space-y-3.5 pb-4">
          {visibleCategories.map((cat) => {
            const items = filtered.filter((s) => s.category === cat);
            const isCollapsed = !q && !!collapsed[cat];

            return (
              <section key={cat} className="space-y-2">
                <button
                  type="button"
                  onClick={() => toggleCategory(cat)}
                  aria-expanded={!isCollapsed}
                  className="group flex w-full items-center justify-between rounded-lg px-2 py-1.5 text-left transition-colors duration-150 hover:bg-[var(--bg-pill)]"
                >
                  <div className="flex items-center gap-1.5">
                    <ChevronDown
                      className={`h-3.5 w-3.5 text-[var(--text-muted)] transition-transform duration-150 group-hover:text-[var(--text-primary)] ${
                        isCollapsed ? "-rotate-90" : "rotate-0"
                      }`}
                    />
                    <h2 className="text-[11px] font-semibold uppercase tracking-[0.06em] text-[var(--text-secondary)] group-hover:text-[var(--text-primary)]">
                      {cat}
                    </h2>
                  </div>
                  <span className="rounded-md bg-[var(--bg-pill)] px-1.5 py-0.5 font-mono text-[10.5px] font-medium text-[var(--text-muted)] tabular-nums">
                    {items.length}
                  </span>
                </button>

                {!isCollapsed && (
                  <div className="grid grid-cols-1 gap-1.5 xl:grid-cols-2">
                    {items.map((sc) => {
                      const isUiOnly =
                        sc.action.action === "show_shortcut_list" ||
                        sc.action.action === "cycle_bab_template" ||
                        sc.action.action === "open_custom_caption_modal";
                      const isAiAction =
                        sc.action.action === "spelling_check" ||
                        sc.action.action === "italic_foreign";
                      const isThisBusy =
                        (sc.action.action === "spelling_check" &&
                          (aiBusyMode === "spelling" || aiBusyMode === "both")) ||
                        (sc.action.action === "italic_foreign" &&
                          (aiBusyMode === "italic" || aiBusyMode === "both"));
                      const isDisabled = (disabled && !isUiOnly) || isThisBusy;

                      return (
                        <button
                          key={sc.id}
                          type="button"
                          disabled={isDisabled}
                          onClick={() => onRun(sc.action, sc.label)}
                          className="group flex w-full items-center justify-between gap-3 rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-2.5 text-left transition-colors duration-150 hover:border-[var(--accent-border)] hover:bg-[var(--bg-surface-hover)] active:scale-[0.995] disabled:cursor-not-allowed disabled:opacity-55 disabled:hover:border-[var(--border-subtle)] disabled:hover:bg-[var(--bg-surface)]"
                        >
                          <div className="min-w-0 flex-1">
                            <div className="flex items-center gap-1.5">
                              <span className="truncate text-[12.5px] font-semibold text-[var(--text-primary)] group-hover:text-[var(--accent-text)]">
                                {sc.label}
                              </span>
                              {aiEnabled && isAiAction && (
                                <span
                                  className="inline-flex shrink-0 items-center gap-1 rounded px-1.5 py-0.5 text-[9.5px] font-semibold uppercase"
                                  style={{
                                    backgroundColor: "var(--accent-soft)",
                                    color: "var(--accent-text)",
                                  }}
                                >
                                  {isThisBusy ? (
                                    <>
                                      <Loader2 className="h-2.5 w-2.5 animate-spin" />
                                      <span>AI...</span>
                                    </>
                                  ) : (
                                    <span>AI</span>
                                  )}
                                </span>
                              )}
                            </div>
                            <div className="mt-0.5 truncate text-[11px] text-[var(--text-secondary)]">
                              {isThisBusy
                                ? "Sedang menganalisis teks yang diblok dengan AI..."
                                : sc.description}
                            </div>
                          </div>
                          <KeycapCombo keys={sc.keys} />
                        </button>
                      );
                    })}
                  </div>
                )}
              </section>
            );
          })}
        </div>
      )}
    </div>
  );
}
