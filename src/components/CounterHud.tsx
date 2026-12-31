import { Hash, Minus, Plus, RotateCcw } from "lucide-react";
import type { DocumentCounter } from "../types";

interface Props {
  counter: DocumentCounter;
  onUpdate: (next: DocumentCounter) => void;
  onReset: () => void;
}

function toRoman(n: number): string {
  if (n <= 0) return "–";
  const map: [number, string][] = [
    [10, "X"],
    [9, "IX"],
    [5, "V"],
    [4, "IV"],
    [1, "I"],
  ];
  let rem = n;
  let out = "";
  for (const [v, s] of map) {
    while (rem >= v) {
      out += s;
      rem -= v;
    }
  }
  return out;
}

export function CounterHud({ counter, onUpdate, onReset }: Props) {
  const step = (field: keyof DocumentCounter, delta: number) => {
    const nextVal = Math.max(0, counter[field] + delta);
    onUpdate({ ...counter, [field]: nextVal });
  };

  const items: {
    label: string;
    display: string;
    field: keyof DocumentCounter;
  }[] = [
    { label: "BAB", display: toRoman(counter.chapter), field: "chapter" },
    {
      label: "Sub",
      display: counter.sub1 > 0 ? `${counter.chapter}.${counter.sub1}` : "–",
      field: "sub1",
    },
    {
      label: "Gbr",
      display:
        counter.figure > 0
          ? `${Math.max(1, counter.chapter)}.${counter.figure}`
          : "–",
      field: "figure",
    },
    {
      label: "Tbl",
      display:
        counter.table > 0
          ? `${Math.max(1, counter.chapter)}.${counter.table}`
          : "–",
      field: "table",
    },
    {
      label: "Lamp",
      display: counter.appendix > 0 ? String(counter.appendix) : "–",
      field: "appendix",
    },
  ];

  return (
    <section className="space-y-2.5">
      <div className="flex items-center justify-between">
        <div className="flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-[0.06em] text-[var(--text-muted)]">
          <Hash className="h-3.5 w-3.5 text-[var(--accent-text)]" />
          <span>Smart Counter</span>
        </div>
        <button
          type="button"
          onClick={onReset}
          className="inline-flex items-center gap-1 rounded-md px-2 py-1 text-[11px] font-medium text-[var(--text-secondary)] transition-colors duration-150 hover:bg-[var(--bg-pill)] hover:text-[var(--text-primary)]"
        >
          <RotateCcw className="h-3 w-3" />
          <span>Reset</span>
        </button>
      </div>

      <div className="grid grid-cols-5 gap-1.5">
        {items.map((item) => (
          <div
            key={item.field}
            className="flex flex-col items-center rounded-xl border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-1 py-2"
          >
            <span className="text-[10px] font-medium text-[var(--text-muted)]">
              {item.label}
            </span>
            <span className="my-1 font-mono text-xs font-bold text-[var(--accent-text)] tabular-nums">
              {item.display}
            </span>
            <div className="flex items-center gap-1">
              <button
                type="button"
                aria-label={`Kurangi ${item.label}`}
                onClick={() => step(item.field, -1)}
                className="flex h-5 w-5 items-center justify-center rounded-md bg-[var(--bg-pill)] text-[var(--text-secondary)] transition-colors duration-150 hover:bg-[var(--bg-pill-hover)] hover:text-[var(--text-primary)]"
              >
                <Minus className="h-2.5 w-2.5" />
              </button>
              <button
                type="button"
                aria-label={`Tambah ${item.label}`}
                onClick={() => step(item.field, 1)}
                className="flex h-5 w-5 items-center justify-center rounded-md bg-[var(--bg-pill)] text-[var(--text-secondary)] transition-colors duration-150 hover:bg-[var(--bg-pill-hover)] hover:text-[var(--text-primary)]"
              >
                <Plus className="h-2.5 w-2.5" />
              </button>
            </div>
          </div>
        ))}
      </div>
    </section>
  );
}
