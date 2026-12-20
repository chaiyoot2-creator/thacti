import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { CornerDownLeft, Copy, Loader2, Sparkles, X } from "lucide-react";
import {
  hideWindow,
  isTauriRuntime,
  quickAiApply,
  quickAiRun,
  type QuickAiOpenPayload,
} from "../../lib/ipc";

const QUICK_CHIPS = [
  "สรุปเป็น Bullet สั้น ๆ",
  "แปล TH ↔ EN อย่างเป็นธรรมชาติ",
  "ปรับให้สุภาพและเป็นมืออาชีพ",
  "แก้ไวยากรณ์อังกฤษให้ลื่นไหล",
];

export function QuickAiApp() {
  const [contextText, setContextText] = useState("");
  const [targetApp, setTargetApp] = useState("");
  const [instruction, setInstruction] = useState("");
  const [resultText, setResultText] = useState("");
  const [latencyMs, setLatencyMs] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    let unlisten: (() => void) | undefined;
    listen<QuickAiOpenPayload>("thacti://quick-ai-open", (event) => {
      setContextText(event.payload.contextText);
      setTargetApp(event.payload.targetApp);
      setInstruction("");
      setResultText("");
      setLatencyMs(null);
      setError(null);
      window.setTimeout(() => inputRef.current?.focus(), 40);
    }).then((fn) => {
      unlisten = fn;
    });

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        void hideWindow("quick-ai");
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => {
      unlisten?.();
      window.removeEventListener("keydown", onKeyDown);
    };
  }, []);

  const runPrompt = async (promptText: string) => {
    const trimmed = promptText.trim();
    if (!trimmed || busy) return;
    setBusy(true);
    setError(null);
    try {
      const res = await quickAiRun(trimmed, contextText);
      setResultText(res.text);
      setLatencyMs(res.latencyMs);
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex h-screen w-screen items-center justify-center p-2">
      <div className="flex h-full w-full flex-col rounded-2xl border border-slate-700/80 bg-slate-950/95 p-4 text-slate-100 shadow-2xl backdrop-blur-xl">
        <div className="flex items-center justify-between border-b border-slate-800 pb-2.5">
          <div className="flex items-center gap-2">
            <Sparkles className="h-4 w-4 text-indigo-400" />
            <span className="text-sm font-semibold">Thacti Quick AI</span>
            <span className="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] text-slate-400">
              DeepSeek · Alt+Space
            </span>
          </div>
          <button
            type="button"
            onClick={() => void hideWindow("quick-ai")}
            className="rounded-lg p-1 text-slate-400 hover:bg-slate-800 hover:text-white"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        {contextText ? (
          <div className="mt-2.5 max-h-14 overflow-y-auto rounded-xl border border-slate-800 bg-slate-900/80 px-3 py-1.5 text-[11px] text-slate-400">
            <span className="font-semibold text-sky-400">บริบทที่เลือก ({targetApp || "Active"}): </span>
            {contextText}
          </div>
        ) : null}

        <form
          onSubmit={(e) => {
            e.preventDefault();
            void runPrompt(instruction);
          }}
          className="mt-3 flex gap-2"
        >
          <input
            ref={inputRef}
            type="text"
            value={instruction}
            onChange={(e) => setInstruction(e.target.value)}
            placeholder="พิมพ์คำสั่งให้ DeepSeek (เช่น สรุปอีเมลนี้ หรือ แปลเป็นอังกฤษทางการ)..."
            className="flex-1 rounded-xl border border-slate-700 bg-slate-900 px-3.5 py-2 text-xs text-slate-100 placeholder:text-slate-500 focus:border-indigo-500 focus:outline-none"
          />
          <button
            type="submit"
            disabled={busy || !instruction.trim()}
            className="inline-flex items-center gap-1 rounded-xl bg-indigo-600 px-3.5 py-2 text-xs font-medium text-white hover:bg-indigo-500 disabled:opacity-40"
          >
            {busy ? <Loader2 className="h-3.5 w-3.5 animate-spin" /> : <CornerDownLeft className="h-3.5 w-3.5" />}
            รัน
          </button>
        </form>

        <div className="mt-2 flex flex-wrap gap-1.5">
          {QUICK_CHIPS.map((chip) => (
            <button
              key={chip}
              type="button"
              disabled={busy}
              onClick={() => {
                setInstruction(chip);
                void runPrompt(chip);
              }}
              className="rounded-full border border-slate-800 bg-slate-900 px-2.5 py-1 text-[11px] text-slate-300 hover:border-indigo-500/60 hover:text-white"
            >
              {chip}
            </button>
          ))}
        </div>

        <div className="mt-3 flex-1 overflow-y-auto rounded-xl border border-slate-800 bg-slate-900/60 p-3 text-xs leading-relaxed">
          {error ? (
            <p className="text-rose-400">{error}</p>
          ) : resultText ? (
            <p className="whitespace-pre-wrap text-slate-100">{resultText}</p>
          ) : (
            <p className="text-slate-500">ผลลัพธ์จาก DeepSeek จะแสดงที่นี่...</p>
          )}
        </div>

        {resultText ? (
          <div className="mt-3 flex items-center justify-between">
            <span className="text-[11px] text-slate-500">
              {latencyMs !== null ? `ใช้เวลา ${latencyMs} ms` : ""}
            </span>
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                onClick={() => void quickAiApply(resultText, "replace", targetApp)}
                className="rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-indigo-500"
              >
                วางแทนที่ (Replace)
              </button>
              <button
                type="button"
                onClick={() => void quickAiApply(resultText, "append", targetApp)}
                className="rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs text-slate-200 hover:bg-slate-700"
              >
                วางต่อท้าย (Append)
              </button>
              <button
                type="button"
                onClick={() => void quickAiApply(resultText, "copy", targetApp)}
                className="inline-flex items-center gap-1 rounded-lg border border-slate-700 px-2.5 py-1.5 text-xs text-slate-300 hover:bg-slate-800"
              >
                <Copy className="h-3.5 w-3.5" />
                คัดลอก
              </button>
            </div>
          </div>
        ) : null}
      </div>
    </div>
  );
}
