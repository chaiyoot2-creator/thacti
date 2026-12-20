import { useEffect, useState } from "react";
import { Clock, Copy, RefreshCw, Search } from "lucide-react";
import {
  copyToClipboard,
  isTauriRuntime,
  listRecoveryEntries,
  searchVoiceHistory,
  type RecoveryEntry,
  type VoiceHistoryEntry,
} from "../../lib/ipc";

export function HistoryTab() {
  const [query, setQuery] = useState("");
  const [history, setHistory] = useState<VoiceHistoryEntry[]>([]);
  const [recovery, setRecovery] = useState<RecoveryEntry[]>([]);
  const [copiedId, setCopiedId] = useState<string | null>(null);

  const loadData = async (q: string) => {
    if (!isTauriRuntime()) return;
    const [hist, rec] = await Promise.all([
      searchVoiceHistory(q, 50),
      listRecoveryEntries(),
    ]);
    setHistory(hist);
    setRecovery(rec);
  };

  useEffect(() => {
    void loadData("");
  }, []);

  const handleCopy = async (id: string, text: string) => {
    await copyToClipboard(text);
    setCopiedId(id);
    window.setTimeout(() => setCopiedId(null), 1500);
  };

  return (
    <div className="space-y-5">
      {recovery.length > 0 ? (
        <div className="rounded-2xl border border-amber-500/30 bg-amber-500/5 p-4">
          <div className="flex items-center gap-2 text-xs font-semibold text-amber-300">
            <Clock className="h-4 w-4" />
            15-Minute Recovery Buffer ({recovery.length} รายการล่าสุด)
          </div>
          <div className="mt-2.5 space-y-2">
            {recovery.slice(0, 5).map((item) => (
              <div
                key={item.id}
                className="flex items-start justify-between gap-3 rounded-xl bg-slate-950/70 p-2.5 text-xs"
              >
                <div className="min-w-0">
                  <p className="text-slate-100">{item.finalText}</p>
                  <p className="mt-0.5 text-[11px] text-slate-500">
                    {item.sourceApp || "Unknown"} · {item.ageSecs} วินาทีที่แล้ว
                  </p>
                </div>
                <button
                  type="button"
                  onClick={() => void handleCopy(item.id, item.finalText)}
                  className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-slate-700 px-2.5 py-1 text-[11px] text-slate-300 hover:bg-slate-800"
                >
                  <Copy className="h-3 w-3" />
                  {copiedId === item.id ? "คัดลอกแล้ว" : "คัดลอก"}
                </button>
              </div>
            ))}
          </div>
        </div>
      ) : null}

      <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h3 className="text-base font-semibold text-slate-100">
            ประวัติการสั่งงานด้วยเสียง (Local SQLite FTS5)
          </h3>
          <button
            type="button"
            onClick={() => void loadData(query)}
            className="inline-flex items-center gap-1 rounded-lg border border-slate-700 px-2.5 py-1.5 text-xs text-slate-300 hover:bg-slate-800"
          >
            <RefreshCw className="h-3.5 w-3.5" />
            รีเฟรช
          </button>
        </div>

        <form
          onSubmit={(e) => {
            e.preventDefault();
            void loadData(query);
          }}
          className="mt-3 flex gap-2"
        >
          <div className="relative flex-1">
            <Search className="pointer-events-none absolute left-3 top-2.5 h-4 w-4 text-slate-500" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="ค้นหาคำไทยหรืออังกฤษในประวัติ..."
              className="w-full rounded-xl border border-slate-700 bg-slate-950 py-2 pl-9 pr-3 text-xs text-slate-100 placeholder:text-slate-500 focus:border-indigo-500 focus:outline-none"
            />
          </div>
          <button
            type="submit"
            className="rounded-xl bg-indigo-600 px-4 py-2 text-xs font-medium text-white hover:bg-indigo-500"
          >
            ค้นหา
          </button>
        </form>

        <div className="mt-4 space-y-2">
          {history.length === 0 ? (
            <p className="py-6 text-center text-xs text-slate-500">
              ยังไม่มีประวัติการบันทึกเสียง — ลองกดค้าง Right Ctrl เพื่อพูดดูครับ
            </p>
          ) : (
            history.map((entry) => (
              <div
                key={entry.id}
                className="flex items-start justify-between gap-3 rounded-xl border border-slate-800/80 bg-slate-950/60 p-3 text-xs"
              >
                <div className="min-w-0 space-y-1">
                  <p className="text-slate-100">{entry.finalText}</p>
                  {entry.rawTranscript !== entry.finalText ? (
                    <p className="text-[11px] text-slate-500">ดิบ: {entry.rawTranscript}</p>
                  ) : null}
                  <div className="flex flex-wrap gap-2 text-[10px] text-slate-500">
                    <span>{entry.sourceApp || "Desktop"}</span>
                    <span>· {entry.sttProvider} + {entry.llmProvider || "none"}</span>
                    {entry.latencyMs !== null ? <span>· {entry.latencyMs} ms</span> : null}
                  </div>
                </div>
                <button
                  type="button"
                  onClick={() => void handleCopy(entry.id, entry.finalText)}
                  className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-slate-700 px-2.5 py-1 text-[11px] text-slate-300 hover:bg-slate-800"
                >
                  <Copy className="h-3 w-3" />
                  {copiedId === entry.id ? "คัดลอกแล้ว" : "คัดลอก"}
                </button>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
