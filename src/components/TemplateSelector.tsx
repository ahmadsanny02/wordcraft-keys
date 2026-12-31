import { useState } from "react";
import { BookOpen, Check, Upload } from "lucide-react";
import { KeycapCombo } from "./KeycapCombo";
import type { HeadingRule, TemplateConfig } from "../types";

interface Props {
  templates: TemplateConfig[];
  activeId: string;
  onSelect: (id: string) => void;
  onImport: (rawJson: string) => void;
}

function formatSampleNumber(scheme: string): string {
  switch (scheme) {
    case "roman_upper":
      return "I";
    case "roman_lower":
      return "i";
    case "alpha_upper":
      return "A";
    case "alpha_lower":
      return "a";
    case "decimal":
      return "1";
    default:
      return "";
  }
}

function renderHeadingPreview(rule: HeadingRule): {
  prefix: string;
  title: string;
} {
  const sampleTitles: Record<number, string> = {
    1: "PENDAHULUAN",
    2: "Latar Belakang",
    3: "Identifikasi Masalah",
    4: "Batasan Masalah",
  };
  const fmt = formatSampleNumber(rule.numbering);
  const prefix = rule.prefix_template
    .replace("{chap_fmt}", fmt)
    .replace("{chap}", "1")
    .replace("{sub1_fmt}", fmt)
    .replace("{sub1}", "1")
    .replace("{sub2_fmt}", fmt)
    .replace("{sub2}", "1")
    .replace("{sub3_fmt}", fmt)
    .replace("{sub3}", "1")
    .replace("\t", "   ");

  return {
    prefix,
    title: sampleTitles[rule.level] ?? `Sub-Bab Level ${rule.level}`,
  };
}

export function TemplateSelector({
  templates,
  activeId,
  onSelect,
  onImport,
}: Props) {
  const [showImport, setShowImport] = useState(false);
  const [rawJson, setRawJson] = useState("");

  const active = templates.find((t) => t.id === activeId);

  return (
    <section className="space-y-3">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-[0.06em] text-[var(--text-muted)]">
          <BookOpen className="h-3.5 w-3.5 text-[var(--accent-text)]" />
          <span>Template Dokumen</span>
        </div>
        <button
          type="button"
          onClick={() => setShowImport((v) => !v)}
          className="inline-flex items-center gap-1 rounded-md px-2 py-1 text-[11px] font-medium text-[var(--accent-text)] transition-colors duration-150 hover:bg-[var(--accent-soft)]"
        >
          <Upload className="h-3 w-3" />
          <span>Import JSON</span>
        </button>
      </div>

      {/* Template Switcher List */}
      <div className="grid grid-cols-1 gap-1.5">
        {templates.map((tpl) => {
          const isSelected = tpl.id === activeId;
          return (
            <button
              key={tpl.id}
              type="button"
              onClick={() => onSelect(tpl.id)}
              className="flex w-full items-start justify-between gap-2 rounded-xl border px-3 py-2.5 text-left transition-colors duration-150"
              style={
                isSelected
                  ? {
                      backgroundColor: "var(--accent-soft)",
                      borderColor: "var(--accent-border)",
                    }
                  : {
                      backgroundColor: "var(--bg-surface)",
                      borderColor: "var(--border-subtle)",
                    }
              }
            >
              <div className="min-w-0">
                <div className="text-xs font-semibold text-[var(--text-primary)]">
                  {tpl.name}
                </div>
                <div className="mt-0.5 text-[11px] text-[var(--text-secondary)]">
                  {tpl.page_setup.paper} · {tpl.page_setup.default_font}{" "}
                  {tpl.page_setup.default_size_pt}pt ·{" "}
                  <span className="tabular-nums">
                    {tpl.page_setup.margin_top_cm}-
                    {tpl.page_setup.margin_left_cm}-
                    {tpl.page_setup.margin_bottom_cm}-
                    {tpl.page_setup.margin_right_cm} cm
                  </span>
                </div>
              </div>
              {isSelected && (
                <span className="mt-0.5 flex h-4 w-4 shrink-0 items-center justify-center rounded-full bg-[var(--accent)] text-white">
                  <Check className="h-2.5 w-2.5 stroke-[3]" />
                </span>
              )}
            </button>
          );
        })}
      </div>

      {showImport && (
        <div className="space-y-2 rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-2.5">
          <textarea
            rows={4}
            value={rawJson}
            onChange={(e) => setRawJson(e.target.value)}
            placeholder="Tempel JSON template kustom di sini..."
            className="w-full rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-input)] p-2 font-mono text-[11px] text-[var(--text-primary)] placeholder:text-[var(--text-muted)]"
          />
          <div className="flex justify-end gap-1.5">
            <button
              type="button"
              onClick={() => setShowImport(false)}
              className="rounded-lg px-2.5 py-1 text-xs font-medium text-[var(--text-secondary)] hover:bg-[var(--bg-pill)]"
            >
              Batal
            </button>
            <button
              type="button"
              onClick={() => {
                onImport(rawJson);
                setRawJson("");
                setShowImport(false);
              }}
              className="rounded-lg bg-[var(--accent)] px-3 py-1 text-xs font-medium text-white hover:bg-[var(--accent-hover)]"
            >
              Simpan
            </button>
          </div>
        </div>
      )}

      {/* Miniature Document Sheet Preview */}
      {active && (
        <div className="space-y-2">
          <div className="flex items-center justify-between text-[11px] text-[var(--text-muted)]">
            <span className="font-medium text-[var(--text-secondary)]">
              Pratinjau Halaman
            </span>
            <span>
              {active.page_setup.default_font}{" "}
              {active.page_setup.default_size_pt}pt
            </span>
          </div>

          <div
            className="rounded-xl border px-3.5 py-3 shadow-xs"
            style={{
              backgroundColor: "var(--paper-bg)",
              borderColor: "var(--paper-border)",
              color: "var(--paper-text)",
            }}
          >
            <div className="space-y-2 font-serif">
              {active.headings.map((h) => {
                const { prefix, title } = renderHeadingPreview(h);
                const isCenter = h.align === "center";
                return (
                  <div
                    key={h.level}
                    className="flex items-center justify-between gap-2 border-b border-slate-100 pb-1.5 last:border-b-0 last:pb-0"
                  >
                    <div
                      className={`min-w-0 flex-1 leading-snug ${
                        isCenter ? "text-center" : "text-left"
                      } ${h.bold ? "font-bold" : "font-normal"} ${
                        h.italic ? "italic" : ""
                      }`}
                      style={{
                        fontSize: h.level === 1 ? "12.5px" : "11.5px",
                      }}
                    >
                      {h.newline_after_prefix ? (
                        <>
                          <div>{prefix.trim()}</div>
                          <div>{title}</div>
                        </>
                      ) : (
                        <span className="whitespace-pre-wrap">
                          {prefix}
                          {title}
                        </span>
                      )}
                    </div>
                    <KeycapCombo keys={`Ctrl+${h.level}`} compact />
                  </div>
                );
              })}
            </div>

            <div className="mt-2.5 flex flex-wrap gap-x-3 gap-y-1 border-t border-slate-200 pt-2 font-sans text-[10.5px] text-slate-600">
              <span>
                Caption:{" "}
                <strong className="font-semibold text-slate-900">
                  {active.captions.figure_label}{" "}
                  {active.captions.include_chapter_number
                    ? `1${active.captions.separator}1`
                    : "1"}
                </strong>
              </span>
              <span>
                Lampiran:{" "}
                <strong className="font-semibold text-slate-900">
                  {active.appendix.prefix}{" "}
                  {formatSampleNumber(active.appendix.numbering)}
                </strong>
              </span>
              <span>
                Pustaka:{" "}
                <strong className="font-semibold text-slate-900">
                  {active.bibliography.hanging_indent_cm} cm
                </strong>
              </span>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}
