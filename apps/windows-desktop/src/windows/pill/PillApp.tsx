import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  Check,
  Copy,
  GitCompare,
  Languages,
  Loader2,
  RotateCcw,
  Sparkles,
  X,
} from "lucide-react";
import { diffThaiWords } from "../../lib/diff";
import {
  copyToClipboard,
  hideWindow,
  isTauriRuntime,
  pillInsertText,
  pillTransformText,
  pillUndoLast,
  type PillPayload,
} from "../../lib/ipc";

const REGISTER_BUTTONS = [
  { id: "casual", label: "แชท" },
  { id: "polite", label: "สุภาพ" },
  { id: "formal", label: "ทางการ" },
  { id: "concise", label: "Bullet" },
] as const;

const PILL_LANG_OPTIONS = [
  { value: "pair:th_en", label: "TH ↔ EN" },
  { value: "pair:th_zh_cn", label: "TH ↔ จีนตัวย่อ" },
  { value: "pair:th_zh_tw", label: "TH ↔ จีนตัวเต็ม" },
  { value: "pair:th_ja", label: "TH ↔ ญี่ปุ่น" },
  { value: "pair:th_ko", label: "TH ↔ เกาหลี" },
  { value: "to:ภาษาไทย (Thai)", label: "→ ไทย" },
  { value: "to:จีนตัวย่อ (Simplified Chinese)", label: "→ จีนตัวย่อ" },
  { value: "to:ภาษาอังกฤษ (English)", label: "→ อังกฤษ" },
  { value: "to:ภาษาญี่ปุ่น (Japanese)", label: "→ ญี่ปุ่น" },
  { value: "to:ภาษาเกาหลี (Korean)", label: "→ เกาหลี" },
  { value: "to:ภาษาฝรั่งเศส (French)", label: "→ ฝรั่งเศส" },
  { value: "to:ภาษาเยอรมัน (German)", label: "→ เยอรมัน" },
  { value: "to:ภาษาเวียดนาม (Vietnamese)", label: "→ เวียดนาม" },
];

export function PillApp() {
  const [payload, setPayload] = useState<PillPayload | null>(null);
  const [currentText, setCurrentText] = useState("");
  const [selectedLang, setSelectedLang] = useState("pair:th_zh_cn");
  const [showDiff, setShowDiff] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    let unlisten: (() => void) | undefined;
    listen<PillPayload>("thacti://pill-payload", (event) => {
      setPayload(event.payload);
      setCurrentText(event.payload.finalText);
      setShowDiff(false);
      setError(null);
    }).then((fn) => {
      unlisten = fn;
    });

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        void hideWindow("pill");
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => {
      unlisten?.();
      window.removeEventListener("keydown", onKeyDown);
    };
  }, []);

  const handleTransform = async (action: string, targetLang?: string) => {
    if (!payload || busy) return;
    setBusy(true);
    setError(null);
    try {
      const source = action.startsWith("translate") ? currentText : payload.rawText;
      const res = await pillTransformText(source, action, targetLang);
      setCurrentText(res.text);
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };

  const handleSelectedTranslate = async (langChoice: string) => {
    if (langChoice.startsWith("pair:")) {
      await handleTransform("translate_pair", langChoice.slice(5));
    } else if (langChoice.startsWith("to:")) {
      await handleTransform("translate_to", langChoice.slice(3));
    }
  };

  const handleInsert = async () => {
    if (!payload) return;
    await pillInsertText(currentText, payload.targetApp, payload.injected);
  };

  const handleCopy = async () => {
    await copyToClipboard(currentText);
    await hideWindow("pill");
  };

  const diffTokens = payload ? diffThaiWords(payload.rawText, currentText) : [];

  return (
    <div className="flex h-screen w-screen items-end justify-center p-2">
      <div className="w-full rounded-2xl border border-slate-700/80 bg-slate-950/95 p-3 text-slate-100 shadow-2xl backdrop-blur-xl">
        <div className="flex items-start justify-between gap-2">
          <div className="max-h-24 flex-1 overflow-y-auto rounded-xl bg-slate-900/90 px-3 py-2 text-xs leading-relaxed">
            {showDiff && payload ? (
              <div className="space-x-0.5">
                {diffTokens.map((tok, i) => (
                  <span
                    key={i}
                    className={
                      tok.op === "add"
                        ? "rounded bg-emerald-500/20 px-0.5 text-emerald-300"
                        : tok.op === "remove"
                          ? "rounded bg-rose-500/20 px-0.5 text-rose-300 line-through"
                          : "text-slate-200"
                    }
                  >
                    {tok.value}
                  </span>
                ))}
              </div>
            ) : (
              <p className="whitespace-pre-wrap text-slate-100">
                {currentText || "รอผลลัพธ์..."}
              </p>
            )}
          </div>

          <button
            type="button"
            onClick={() => void hideWindow("pill")}
            className="rounded-lg p-1 text-slate-400 hover:bg-slate-800 hover:text-slate-200"
            title="ปิด (Esc)"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        {error ? <p className="mt-1.5 text-[11px] text-rose-400">{error}</p> : null}

        <div className="mt-2.5 flex flex-wrap items-center justify-between gap-1.5">
          <div className="flex flex-wrap items-center gap-1">
            <button
              type="button"
              disabled={busy || !currentText}
              onClick={handleInsert}
              className="inline-flex items-center gap-1 rounded-lg bg-indigo-600 px-2.5 py-1.5 text-[11px] font-medium text-white hover:bg-indigo-500 disabled:opacity-40"
            >
              <Check className="h-3.5 w-3.5" />
              {payload?.injected ? "แทนที่" : "วาง"}
            </button>

            <button
              type="button"
              disabled={busy}
              onClick={() => void handleTransform("polish")}
              className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-800 px-2 py-1.5 text-[11px] text-slate-200 hover:bg-slate-700 disabled:opacity-40"
            >
              {busy ? <Loader2 className="h-3 w-3 animate-spin" /> : <Sparkles className="h-3 w-3 text-sky-400" />}
              ขัดเกลา
            </button>

            <div className="inline-flex items-center overflow-hidden rounded-lg border border-slate-700 bg-slate-800">
              <select
                value={selectedLang}
                disabled={busy}
                onChange={(e) => {
                  setSelectedLang(e.target.value);
                  void handleSelectedTranslate(e.target.value);
                }}
                className="bg-slate-800 py-1.5 pl-2 pr-1 text-[11px] text-emerald-300 focus:outline-none"
                title="เลือกคู่ภาษาหรือภาษาปลายทาง"
              >
                {PILL_LANG_OPTIONS.map((opt) => (
                  <option key={opt.value} value={opt.value}>
                    {opt.label}
                  </option>
                ))}
              </select>
              <button
                type="button"
                disabled={busy}
                onClick={() => void handleSelectedTranslate(selectedLang)}
                className="inline-flex items-center gap-1 border-l border-slate-700 px-2 py-1.5 text-[11px] text-slate-200 hover:bg-slate-700 disabled:opacity-40"
                title="แปลตามภาษาที่เลือก"
              >
                <Languages className="h-3 w-3 text-emerald-400" />
                แปล
              </button>
            </div>

            <div className="mx-0.5 h-4 w-px bg-slate-800" />

            {REGISTER_BUTTONS.map((btn) => (
              <button
                key={btn.id}
                type="button"
                disabled={busy}
                onClick={() => void handleTransform(btn.id)}
                className="rounded-lg border border-slate-800 bg-slate-900 px-2 py-1.5 text-[11px] text-slate-300 hover:border-indigo-500/60 hover:text-white disabled:opacity-40"
              >
                {btn.label}
              </button>
            ))}
          </div>

          <div className="flex items-center gap-1">
            <button
              type="button"
              onClick={() => setShowDiff((v) => !v)}
              className={`inline-flex items-center gap-1 rounded-lg px-2 py-1.5 text-[11px] ${
                showDiff
                  ? "bg-indigo-500/20 text-indigo-300"
                  : "text-slate-400 hover:bg-slate-800 hover:text-slate-200"
              }`}
              title="เทียบข้อความดิบกับที่ขัดเกลา"
            >
              <GitCompare className="h-3.5 w-3.5" />
              Diff
            </button>

            {payload?.injected ? (
              <button
                type="button"
                onClick={() => void pillUndoLast()}
                className="inline-flex items-center gap-1 rounded-lg px-2 py-1.5 text-[11px] text-slate-400 hover:bg-slate-800 hover:text-slate-200"
                title="ย้อนกลับ (Ctrl+Z)"
              >
                <RotateCcw className="h-3.5 w-3.5" />
                Undo
              </button>
            ) : null}

            <button
              type="button"
              onClick={handleCopy}
              className="inline-flex items-center gap-1 rounded-lg px-2 py-1.5 text-[11px] text-slate-400 hover:bg-slate-800 hover:text-slate-200"
              title="คัดลอก"
            >
              <Copy className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
