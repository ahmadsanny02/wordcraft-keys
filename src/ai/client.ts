import { api } from "../api";
import type {
  AiProviderId,
  AiReviewMode,
  AiSettings,
  AiSuggestion,
} from "../types";

export interface AiProviderPreset {
  id: AiProviderId;
  name: string;
  baseUrl: string;
  defaultModel: string;
  suggestedModels: string[];
  requiresKey: boolean;
  keyPlaceholder: string;
  keyHelpUrl?: string;
}

export const AI_PROVIDER_PRESETS: AiProviderPreset[] = [
  {
    id: "openrouter",
    name: "OpenRouter",
    baseUrl: "https://openrouter.ai/api/v1/chat/completions",
    defaultModel: "openrouter/free",
    suggestedModels: [
      "openrouter/free",
      "google/gemini-2.5-flash",
      "openai/gpt-4o-mini",
      "deepseek/deepseek-chat-v3-0324",
      "anthropic/claude-3.5-haiku",
    ],
    requiresKey: true,
    keyPlaceholder: "sk-or-v1-...",
    keyHelpUrl: "https://openrouter.ai/keys",
  },
  {
    id: "gemini",
    name: "Google AI Studio",
    baseUrl:
      "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions",
    defaultModel: "gemini-2.5-flash",
    suggestedModels: [
      "gemini-2.5-flash",
      "gemini-2.5-flash-lite",
      "gemini-2.0-flash",
      "gemini-2.5-pro",
    ],
    requiresKey: true,
    keyPlaceholder: "AIza...",
    keyHelpUrl: "https://aistudio.google.com/apikey",
  },
  {
    id: "openai",
    name: "OpenAI",
    baseUrl: "https://api.openai.com/v1/chat/completions",
    defaultModel: "gpt-4o-mini",
    suggestedModels: ["gpt-4o-mini", "gpt-4.1-mini", "gpt-4o"],
    requiresKey: true,
    keyPlaceholder: "sk-...",
    keyHelpUrl: "https://platform.openai.com/api-keys",
  },
  {
    id: "groq",
    name: "Groq",
    baseUrl: "https://api.groq.com/openai/v1/chat/completions",
    defaultModel: "llama-3.3-70b-versatile",
    suggestedModels: [
      "llama-3.3-70b-versatile",
      "llama-3.1-8b-instant",
      "qwen-qwq-32b",
    ],
    requiresKey: true,
    keyPlaceholder: "gsk_...",
    keyHelpUrl: "https://console.groq.com/keys",
  },
  {
    id: "ollama",
    name: "Ollama (Lokal)",
    baseUrl: "http://localhost:11434/v1/chat/completions",
    defaultModel: "llama3.2",
    suggestedModels: ["llama3.2", "qwen2.5:7b", "gemma2:9b"],
    requiresKey: false,
    keyPlaceholder: "Tidak wajib untuk Ollama lokal",
  },
  {
    id: "custom",
    name: "Custom OpenAI-Compatible",
    baseUrl: "https://api.example.com/v1/chat/completions",
    defaultModel: "",
    suggestedModels: [],
    requiresKey: false,
    keyPlaceholder: "API Key (opsional)",
  },
];

const STORAGE_KEY = "wordcraft-keys-ai-settings";

export const DEFAULT_AI_SETTINGS: AiSettings = {
  enabled: false,
  autoApply: false,
  provider: "openrouter",
  baseUrl: "https://openrouter.ai/api/v1/chat/completions",
  apiKey: "",
  model: "google/gemini-2.0-flash-001",
};

export function loadAiSettings(): AiSettings {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return DEFAULT_AI_SETTINGS;
    const parsed = JSON.parse(raw) as Partial<AiSettings>;
    return { ...DEFAULT_AI_SETTINGS, ...parsed };
  } catch {
    return DEFAULT_AI_SETTINGS;
  }
}

export function saveAiSettings(settings: AiSettings): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  } catch {
    // ignore storage errors
  }
}

export function isAiConfigured(settings: AiSettings): boolean {
  const preset = AI_PROVIDER_PRESETS.find((p) => p.id === settings.provider);
  const needsKey = preset ? preset.requiresKey : false;
  if (!settings.baseUrl.trim() || !settings.model.trim()) return false;
  if (needsKey && !settings.apiKey.trim()) return false;
  return true;
}

function extractMessageText(data: Record<string, unknown>): string {
  const choices = data.choices as Array<Record<string, unknown>> | undefined;
  const message = choices?.[0]?.message as Record<string, unknown> | undefined;
  const content = message?.content;

  if (typeof content === "string") {
    return content;
  }
  if (Array.isArray(content)) {
    return content
      .map((part) => {
        if (typeof part === "string") return part;
        if (part && typeof part === "object" && "text" in part) {
          const t = (part as { text?: unknown }).text;
          return typeof t === "string" ? t : "";
        }
        return "";
      })
      .join("\n");
  }
  return "";
}

function extractRawEditsArray(raw: string): Array<Record<string, unknown>> {
  // Strip <think>...</think> reasoning tags emitted by DeepSeek R1 / Qwen QwQ / etc.
  const withoutThink = raw.replace(/<think>[\s\S]*?<\/think>/gi, "").trim();

  const fenced = withoutThink.match(/```(?:json)?\s*([\s\S]*?)```/i);
  const candidate = fenced ? fenced[1].trim() : withoutThink;

  const firstObj = candidate.indexOf("{");
  const lastObj = candidate.lastIndexOf("}");
  const firstArr = candidate.indexOf("[");
  const lastArr = candidate.lastIndexOf("]");

  let parsed: unknown = null;
  if (firstObj !== -1 && lastObj > firstObj && (firstArr === -1 || firstObj < firstArr)) {
    parsed = JSON.parse(candidate.slice(firstObj, lastObj + 1));
  } else if (firstArr !== -1 && lastArr > firstArr) {
    parsed = JSON.parse(candidate.slice(firstArr, lastArr + 1));
  } else {
    throw new Error(
      `Respons AI tidak berformat JSON. Cuplikan: "${candidate.slice(0, 120)}"`
    );
  }

  if (Array.isArray(parsed)) {
    return parsed as Array<Record<string, unknown>>;
  }
  if (parsed && typeof parsed === "object") {
    const obj = parsed as Record<string, unknown>;
    const list =
      obj.edits ?? obj.corrections ?? obj.terms ?? obj.items ?? obj.results;
    if (Array.isArray(list)) {
      return list as Array<Record<string, unknown>>;
    }
  }
  return [];
}

/**
 * Find exact substring in `text`, falling back to case-insensitive lookup so
 * minor capitalization differences from the LLM never drop valid suggestions.
 */
function findVerbatimSubstring(text: string, candidate: string): string | null {
  if (!candidate) return null;
  if (text.includes(candidate)) return candidate;
  const idx = text.toLowerCase().indexOf(candidate.toLowerCase());
  if (idx !== -1) {
    return text.slice(idx, idx + candidate.length);
  }
  return null;
}

async function callChatCompletion(
  settings: AiSettings,
  systemPrompt: string,
  userPrompt: string
): Promise<string> {
  const url = settings.baseUrl.trim();
  const model = settings.model.trim();
  const apiKey = settings.apiKey.trim();

  if (!url) {
    throw new Error("Endpoint URL AI belum diisi.");
  }
  if (!model) {
    throw new Error("Nama model AI belum diisi.");
  }
  const preset = AI_PROVIDER_PRESETS.find((p) => p.id === settings.provider);
  if (preset?.requiresKey && !apiKey) {
    throw new Error(`API Key ${preset.name} belum diisi di Pengaturan AI.`);
  }

  const payload = JSON.stringify({
    model,
    temperature: 0.1,
    messages: [
      { role: "system", content: systemPrompt },
      { role: "user", content: userPrompt },
    ],
  });

  // Use Rust curl proxy first so OpenRouter, OpenAI, Groq, Gemini, Ollama, and custom
  // endpoints never suffer WebKitGTK CORS or forbidden-header errors.
  let rawJson: string;
  try {
    rawJson = await api.aiHttpPost(
      url,
      apiKey || null,
      payload,
      settings.provider === "openrouter"
    );
  } catch (proxyErr) {
    const errText =
      proxyErr instanceof Error ? proxyErr.message : String(proxyErr);
    // Only fall back to browser fetch if curl itself is unavailable; propagate API/HTTP errors directly.
    if (!errText.includes("Gagal menjalankan curl")) {
      throw new Error(errText);
    }

    const controller = new AbortController();
    const timer = window.setTimeout(() => controller.abort(), 40000);
    try {
      const headers: Record<string, string> = {
        "Content-Type": "application/json",
      };
      if (apiKey) headers["Authorization"] = `Bearer ${apiKey}`;
      const res = await fetch(url, {
        method: "POST",
        headers,
        signal: controller.signal,
        body: payload,
      });
      if (!res.ok) {
        const bodyText = await res.text().catch(() => "");
        throw new Error(
          `API Error (HTTP ${res.status}): ${bodyText.slice(0, 180) || res.statusText}`
        );
      }
      rawJson = await res.text();
    } catch (fetchErr) {
      if (fetchErr instanceof DOMException && fetchErr.name === "AbortError") {
        throw new Error("Permintaan AI timeout (>40 detik). Coba lagi.");
      }
      throw fetchErr;
    } finally {
      window.clearTimeout(timer);
    }
  }

  let data: Record<string, unknown>;
  try {
    data = JSON.parse(rawJson) as Record<string, unknown>;
  } catch {
    throw new Error(
      `Respons server AI bukan JSON valid: "${rawJson.slice(0, 120)}"`
    );
  }

  const content = extractMessageText(data).trim();
  if (!content) {
    throw new Error("AI mengembalikan respons kosong.");
  }
  return content;
}

export async function testAiConnection(settings: AiSettings): Promise<string> {
  const reply = await callChatCompletion(
    settings,
    "Jawab singkat dengan kata 'OK' saja.",
    "Tes koneksi."
  );
  return reply.trim().slice(0, 40);
}

export async function analyzeTextWithAi(
  settings: AiSettings,
  mode: AiReviewMode,
  text: string
): Promise<AiSuggestion[]> {
  let systemPrompt = "";

  if (mode === "spelling") {
    systemPrompt = `Kamu adalah editor bahasa Indonesia akademik (EYD V / PUEBI & KBBI).
Tugasmu: identifikasi HANYA kata/frasa yang salah ketik (typo) atau tidak baku di teks yang diberikan.
Aturan ketat:
1. Nilai "original" HARUS sama persis (verbatim) dengan potongan teks di input.
2. JANGAN mengubah istilah asing/bahasa Inggris yang memang sengaja dipakai (seperti "machine learning", "framework", "real-time").
3. JANGAN mengubah gaya kalimat atau memparafrase jika ejaan sudah benar.
4. Balas HANYA dengan JSON murni tanpa penjelasan tambahan:
{"edits":[{"kind":"replace","original":"kata_salah","replacement":"kata_benar","reason":"alasan singkat"}]}
Jika tidak ada kesalahan, balas: {"edits":[]}`;
  } else if (mode === "italic") {
    systemPrompt = `Kamu adalah editor bahasa Indonesia akademik sesuai pedoman EYD V / PUEBI.
Tugasmu: identifikasi kata/frasa bahasa asing (Inggris, Latin, nama ilmiah spesies, atau bahasa daerah) dalam teks bahasa Indonesia yang WAJIB ditulis miring (italic).
Aturan ketat:
1. Nilai "original" HARUS sama persis (verbatim) dengan potongan teks di input.
2. Gabungkan frasa asing yang berurutan menjadi satu entri (mis. "machine learning", "deep learning", "user interface", "et al.", "in vitro").
3. JANGAN memasukkan kata serapan baku bahasa Indonesia (seperti: sistem, analisis, aplikasi, metode, data, teknologi, informasi, komputer, digital, internet, program, manajemen, desain, evaluasi, proses, struktur, efektif, kualitas).
4. Balas HANYA dengan JSON murni tanpa penjelasan tambahan:
{"edits":[{"kind":"italic","original":"istilah asing","reason":"Istilah asing (Inggris/Latin)"}]}
Jika tidak ada yang perlu dimiringkan, balas: {"edits":[]}`;
  } else {
    systemPrompt = `Kamu adalah editor bahasa Indonesia akademik sesuai EYD V / PUEBI & KBBI.
Tugasmu: identifikasi sekaligus:
(a) Kesalahan ketik / kata tidak baku ("kind": "replace")
(b) Kata/frasa bahasa asing/Latin yang wajib ditulis miring ("kind": "italic")
Aturan ketat:
1. Nilai "original" HARUS sama persis (verbatim) dengan potongan teks di input.
2. Jangan masukkan kata serapan baku KBBI ke dalam "italic".
3. Jangan tumpang tindih antara entri "replace" dan "italic" pada kata yang sama.
4. Balas HANYA dengan JSON murni tanpa penjelasan tambahan:
{"edits":[{"kind":"replace","original":"...","replacement":"...","reason":"..."},{"kind":"italic","original":"...","reason":"..."}]}
Jika tidak ada temuan, balas: {"edits":[]}`;
  }

  const raw = await callChatCompletion(
    settings,
    systemPrompt,
    `Analisis teks berikut:\n\n"""\n${text}\n"""`
  );

  const rawEdits = extractRawEditsArray(raw);

  const seen = new Set<string>();
  const suggestions: AiSuggestion[] = [];

  for (let i = 0; i < rawEdits.length; i++) {
    const item = rawEdits[i];
    if (!item || typeof item !== "object") continue;

    const kind =
      item.kind === "replace" || item.kind === "italic"
        ? item.kind
        : mode === "italic"
          ? "italic"
          : "replace";

    const rawOriginal =
      typeof item.original === "string"
        ? item.original.trim()
        : typeof item.term === "string"
          ? item.term.trim()
          : typeof item.word === "string"
            ? item.word.trim()
            : "";

    const rawReplacement =
      typeof item.replacement === "string"
        ? item.replacement.trim()
        : typeof item.suggestion === "string"
          ? item.suggestion.trim()
          : typeof item.corrected === "string"
            ? item.corrected.trim()
            : undefined;

    const reason =
      typeof item.reason === "string" && item.reason.trim()
        ? item.reason.trim()
        : kind === "italic"
          ? "Istilah asing / ilmiah"
          : "Perbaikan ejaan KBBI/PUEBI";

    const matchedOriginal = findVerbatimSubstring(text, rawOriginal);
    if (!matchedOriginal) continue;

    if (
      kind === "replace" &&
      (!rawReplacement || rawReplacement === matchedOriginal)
    ) {
      continue;
    }

    const dedupKey = `${kind}:${matchedOriginal}:${rawReplacement ?? ""}`;
    if (seen.has(dedupKey)) continue;
    seen.add(dedupKey);

    suggestions.push({
      id: `${i}-${dedupKey}`,
      kind,
      original: matchedOriginal,
      replacement: kind === "replace" ? rawReplacement : undefined,
      reason,
      selected: true,
    });
  }

  return suggestions;
}
