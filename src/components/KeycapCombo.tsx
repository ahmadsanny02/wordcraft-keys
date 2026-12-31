interface Props {
  keys: string;
  compact?: boolean;
}

function formatKeyToken(token: string): string {
  const cleaned = token.trim();
  const map: Record<string, string> = {
    Control: "Ctrl",
    Ctrl: "Ctrl",
    Alt: "Alt",
    Shift: "Shift",
    Super: "Super",
    Space: "Space",
    Enter: "Enter",
  };
  return map[cleaned] ?? cleaned;
}

export function KeycapCombo({ keys, compact = false }: Props) {
  const parts = keys
    .split("+")
    .map((p) => p.trim())
    .filter(Boolean);

  if (parts.length === 0) return null;

  return (
    <span
      className="inline-flex shrink-0 items-center gap-0.5"
      aria-label={keys}
    >
      {parts.map((part, idx) => (
        <kbd
          key={`${part}-${idx}`}
          className={`keycap ${compact ? "!h-[1.2rem] !min-w-[1.2rem] !px-1 !text-[10px]" : ""}`}
        >
          {formatKeyToken(part)}
        </kbd>
      ))}
    </span>
  );
}
