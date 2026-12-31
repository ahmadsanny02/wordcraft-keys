import { useState } from "react";
import {
  Info,
  Keyboard,
  Loader2,
  Moon,
  PanelTop,
  Pause,
  Pin,
  PinOff,
  Play,
  Plug,
  Sparkles,
  Sun,
  Unplug,
  X,
} from "lucide-react";
import type { ConnectionInfo, HotkeyRuntimeStatus } from "../types";

interface Props {
  connection: ConnectionInfo;
  hotkeys: HotkeyRuntimeStatus;
  alwaysOnTop: boolean;
  launching: boolean;
  theme: "dark" | "light";
  aiEnabled: boolean;
  aiConfigured: boolean;
  aiBusy: boolean;
  onLaunch: () => void;
  onConnect: (port: number, token?: string) => void;
  onDisconnect: () => void;
  onToggleShortcuts: () => void;
  onTogglePin: () => void;
  onToggleTheme: () => void;
  onOpenAiSettings: () => void;
  onEnterMiniRibbon: () => void;
}

export function ConnectionBar({
  connection,
  hotkeys,
  alwaysOnTop,
  launching,
  theme,
  aiEnabled,
  aiConfigured,
  aiBusy,
  onLaunch,
  onConnect,
  onDisconnect,
  onToggleShortcuts,
  onTogglePin,
  onToggleTheme,
  onOpenAiSettings,
  onEnterMiniRibbon,
}: Props) {
  const [showManual, setShowManual] = useState(false);
  const [showWaylandTip, setShowWaylandTip] = useState(false);
  const [port, setPort] = useState(String(connection.port || 19321));
  const [token, setToken] = useState("");

  return (
    <header className="sticky top-0 z-30 border-b border-[var(--border-subtle)] bg-[var(--bg-chrome)]">
      <div className="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2.5">
        {/* Brand & Live Status */}
        <div className="flex min-w-0 items-center gap-2.5">
          <div className="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent-text)]">
            <Keyboard className="h-4 w-4" />
          </div>
          <div className="flex min-w-0 items-center gap-2">
            <h1 className="truncate text-[13px] font-semibold tracking-[-0.02em] text-[var(--text-primary)]">
              WordCraft Keys
            </h1>

            <span
              className="inline-flex items-center gap-1.5 rounded-full border px-2 py-0.5 text-[11px] font-medium tabular-nums"
              style={{
                backgroundColor: connection.connected
                  ? "var(--success-soft)"
                  : "var(--warning-soft)",
                borderColor: connection.connected
                  ? "var(--success-border)"
                  : "var(--warning-border)",
                color: connection.connected
                  ? "var(--success-text)"
                  : "var(--warning-text)",
              }}
            >
              <span
                className="h-1.5 w-1.5 rounded-full"
                style={{
                  backgroundColor: connection.connected
                    ? "var(--success-dot)"
                    : "var(--warning-dot)",
                }}
              />
              <span>
                {connection.connected ? `:${connection.port}` : "Offline"}
              </span>
            </span>

            {hotkeys.is_wayland && (
              <button
                type="button"
                onClick={() => setShowWaylandTip((v) => !v)}
                title="Info sesi Wayland"
                className="inline-flex items-center gap-1 rounded-full border border-[var(--border-subtle)] bg-[var(--bg-pill)] px-2 py-0.5 text-[10.5px] font-medium text-[var(--text-muted)] transition-colors duration-150 hover:text-[var(--text-primary)]"
              >
                <Info className="h-3 w-3" />
                <span className="hidden sm:inline">Wayland</span>
              </button>
            )}
          </div>
        </div>

        {/* Action Controls */}
        <div className="flex items-center gap-1.5">
          {!connection.connected ? (
            <>
              <button
                type="button"
                disabled={launching}
                onClick={onLaunch}
                className="inline-flex h-7 items-center gap-1.5 rounded-lg bg-[var(--accent)] px-2.5 text-xs font-medium text-white transition-colors duration-150 hover:bg-[var(--accent-hover)] disabled:opacity-50"
              >
                <Play className="h-3 w-3 fill-current" />
                <span>{launching ? "Membuka..." : "Buka WordCraft"}</span>
              </button>
              <button
                type="button"
                onClick={() => setShowManual((v) => !v)}
                title="Koneksi manual ke port/token"
                className={`inline-flex h-7 items-center gap-1 rounded-lg border px-2 text-xs font-medium transition-colors duration-150 ${
                  showManual
                    ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent-text)]"
                    : "border-[var(--border-subtle)] bg-[var(--bg-pill)] text-[var(--text-secondary)] hover:bg-[var(--bg-pill-hover)] hover:text-[var(--text-primary)]"
                }`}
              >
                <Plug className="h-3.5 w-3.5" />
                <span className="hidden sm:inline">Connect</span>
              </button>
            </>
          ) : (
            <button
              type="button"
              onClick={onDisconnect}
              title="Putuskan koneksi dari WordCraft"
              className="inline-flex h-7 items-center gap-1 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-pill)] px-2 text-xs font-medium text-[var(--text-secondary)] transition-colors duration-150 hover:bg-[var(--bg-pill-hover)] hover:text-[var(--text-primary)]"
            >
              <Unplug className="h-3.5 w-3.5" />
              <span className="hidden sm:inline">Putuskan</span>
            </button>
          )}

          <div className="mx-0.5 h-4 w-px bg-[var(--border-subtle)]" />

          <button
            type="button"
            onClick={onOpenAiSettings}
            title="Pengaturan AI Spelling & Italic (OpenRouter / OpenAI / Groq / Ollama)"
            className="inline-flex h-7 items-center gap-1 rounded-lg border px-2 text-xs font-medium transition-colors duration-150"
            style={
              aiEnabled && aiConfigured
                ? {
                    backgroundColor: "var(--accent-soft)",
                    borderColor: "var(--accent-border)",
                    color: "var(--accent-text)",
                  }
                : aiEnabled && !aiConfigured
                  ? {
                      backgroundColor: "var(--warning-soft)",
                      borderColor: "var(--warning-border)",
                      color: "var(--warning-text)",
                    }
                  : {
                      backgroundColor: "var(--bg-pill)",
                      borderColor: "var(--border-subtle)",
                      color: "var(--text-secondary)",
                    }
            }
          >
            {aiBusy ? (
              <Loader2 className="h-3 w-3 animate-spin" />
            ) : (
              <Sparkles className="h-3 w-3" />
            )}
            <span>{aiBusy ? "AI..." : "AI"}</span>
          </button>

          <button
            type="button"
            onClick={onToggleShortcuts}
            title={
              hotkeys.enabled
                ? "Jeda Global Shortcuts"
                : "Aktifkan Global Shortcuts"
            }
            className="inline-flex h-7 items-center gap-1 rounded-lg border px-2 text-xs font-medium transition-colors duration-150"
            style={
              hotkeys.enabled
                ? {
                    backgroundColor: "var(--success-soft)",
                    borderColor: "var(--success-border)",
                    color: "var(--success-text)",
                  }
                : {
                    backgroundColor: "var(--bg-pill)",
                    borderColor: "var(--border-subtle)",
                    color: "var(--text-muted)",
                  }
            }
          >
            {hotkeys.enabled ? (
              <Pause className="h-3 w-3" />
            ) : (
              <Play className="h-3 w-3" />
            )}
            <span className="hidden sm:inline">
              {hotkeys.enabled ? "Aktif" : "Jeda"}
            </span>
          </button>

          <button
            type="button"
            onClick={onEnterMiniRibbon}
            title="Mode Floating Mini-Ribbon Bar (menempel di atas WordCraft)"
            className="inline-flex h-7 items-center gap-1 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-pill)] px-2 text-xs font-medium text-[var(--text-secondary)] transition-colors duration-150 hover:bg-[var(--bg-pill-hover)] hover:text-[var(--text-primary)]"
          >
            <PanelTop className="h-3.5 w-3.5" />
            <span className="hidden md:inline">Mini-Ribbon</span>
          </button>

          <button
            type="button"
            onClick={onTogglePin}
            title={
              alwaysOnTop
                ? "Lepas Pin (Always on Top aktif)"
                : "Pin di atas jendela lain (Floating HUD)"
            }
            className="inline-flex h-7 w-7 items-center justify-center rounded-lg border transition-colors duration-150"
            style={
              alwaysOnTop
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
            {alwaysOnTop ? (
              <Pin className="h-3.5 w-3.5" />
            ) : (
              <PinOff className="h-3.5 w-3.5" />
            )}
          </button>

          <button
            type="button"
            onClick={onToggleTheme}
            title={
              theme === "dark" ? "Ganti ke Light Mode" : "Ganti ke Dark Mode"
            }
            className="inline-flex h-7 w-7 items-center justify-center rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-pill)] text-[var(--text-secondary)] transition-colors duration-150 hover:bg-[var(--bg-pill-hover)] hover:text-[var(--text-primary)]"
          >
            {theme === "dark" ? (
              <Sun className="h-3.5 w-3.5" />
            ) : (
              <Moon className="h-3.5 w-3.5" />
            )}
          </button>
        </div>
      </div>

      {/* Collapsible Manual Connect Bar */}
      {showManual && !connection.connected && (
        <div className="border-t border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3.5 py-2.5">
          <div className="flex flex-wrap items-center gap-2">
            <input
              type="number"
              value={port}
              onChange={(e) => setPort(e.target.value)}
              placeholder="Port (19321)"
              className="w-24 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-input)] px-2.5 py-1.5 text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)] tabular-nums"
            />
            <input
              type="text"
              value={token}
              onChange={(e) => setToken(e.target.value)}
              placeholder="Control Token (opsional 64 hex)"
              className="min-w-[160px] flex-1 rounded-lg border border-[var(--border-subtle)] bg-[var(--bg-input)] px-2.5 py-1.5 text-xs text-[var(--text-primary)] placeholder:text-[var(--text-muted)]"
            />
            <button
              type="button"
              onClick={() => {
                onConnect(Number(port) || 19321, token);
                setShowManual(false);
              }}
              className="rounded-lg bg-[var(--accent)] px-3 py-1.5 text-xs font-medium text-white transition-colors duration-150 hover:bg-[var(--accent-hover)]"
            >
              Sambungkan
            </button>
            <button
              type="button"
              onClick={() => setShowManual(false)}
              aria-label="Tutup form koneksi manual"
              className="rounded-lg p-1.5 text-[var(--text-muted)] hover:bg-[var(--bg-pill)] hover:text-[var(--text-primary)]"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>
      )}

      {/* Optional On-Demand Wayland Info */}
      {showWaylandTip && hotkeys.is_wayland && (
        <div
          className="flex items-center justify-between gap-2 border-t px-3.5 py-2 text-[11px] leading-relaxed"
          style={{
            backgroundColor: "var(--warning-soft)",
            borderColor: "var(--warning-border)",
            color: "var(--warning-text)",
          }}
        >
          <span>
            Sesi <strong>Wayland</strong> terdeteksi. Jika global shortcut
            dibatasi desktop, aktifkan tombol <strong>Pin</strong> di kanan atas
            lalu klik shortcut langsung dari panel ini.
          </span>
          <button
            type="button"
            onClick={() => setShowWaylandTip(false)}
            aria-label="Tutup info Wayland"
            className="shrink-0 rounded p-0.5 opacity-80 hover:opacity-100"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      )}
    </header>
  );
}
