import { useEffect, useState } from "react";
import { Plus, Trash2 } from "lucide-react";
import {
  deleteGlossaryTerm,
  isTauriRuntime,
  listGlossaryTerms,
  upsertGlossaryTerm,
  type GlossaryTerm,
} from "../../lib/ipc";

export function GlossaryTab() {
  const [terms, setTerms] = useState<GlossaryTerm[]>([]);
  const [termInput, setTermInput] = useState("");
  const [hintInput, setHintInput] = useState("");
  const [category, setCategory] = useState("tech");

  const reload = async () => {
    if (!isTauriRuntime()) return;
    setTerms(await listGlossaryTerms());
  };

  useEffect(() => {
    void reload();
  }, []);

  const handleAdd = async () => {
    const trimmed = termInput.trim();
    if (!trimmed) return;
    await upsertGlossaryTerm(trimmed, hintInput.trim() || null, category);
    setTermInput("");
    setHintInput("");
    await reload();
  };

  return (
    <div className="space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
      <div>
        <h3 className="text-base font-semibold text-slate-100">
          พจนานุกรมคำเฉพาะส่วนตัว (Personal Glossary)
        </h3>
        <p className="mt-1 text-xs text-slate-400">
          คำศัพท์ในรายการนี้จะถูกส่งเป็นบริบทให้ทั้ง Groq Whisper และ DeepSeek (สูงสุด 50 คำ) เพื่อให้สะกดชื่อเฉพาะและศัพท์เทคนิคแม่นยำขึ้น
        </p>
      </div>

      <div className="grid grid-cols-1 gap-2 sm:grid-cols-4">
        <input
          type="text"
          value={termInput}
          onChange={(e) => setTermInput(e.target.value)}
          placeholder="คำที่ถูกต้อง เช่น Tauri, K PLUS"
          className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100 focus:border-indigo-500 focus:outline-none sm:col-span-2"
        />
        <input
          type="text"
          value={hintInput}
          onChange={(e) => setHintInput(e.target.value)}
          placeholder="เสียงที่มักเพี้ยน (ไม่บังคับ)"
          className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100 focus:border-indigo-500 focus:outline-none"
        />
        <div className="flex gap-2">
          <select
            value={category}
            onChange={(e) => setCategory(e.target.value)}
            className="flex-1 rounded-xl border border-slate-700 bg-slate-950 px-2 py-2 text-xs text-slate-200"
          >
            <option value="tech">Tech</option>
            <option value="brand">Brand</option>
            <option value="person">Person</option>
            <option value="thai_slang">Thai</option>
          </select>
          <button
            type="button"
            onClick={() => void handleAdd()}
            disabled={!termInput.trim()}
            className="inline-flex items-center gap-1 rounded-xl bg-indigo-600 px-3 py-2 text-xs font-medium text-white hover:bg-indigo-500 disabled:opacity-40"
          >
            <Plus className="h-3.5 w-3.5" />
            เพิ่ม
          </button>
        </div>
      </div>

      <div className="space-y-2">
        {terms.length === 0 ? (
          <p className="py-6 text-center text-xs text-slate-500">
            ยังไม่มีคำเฉพาะ — ลองเพิ่มชื่อโปรเจกต์, ชื่อเพื่อนร่วมงาน หรือคำอังกฤษที่ใช้บ่อยครับ
          </p>
        ) : (
          terms.map((item) => (
            <div
              key={item.id}
              className="flex items-center justify-between rounded-xl border border-slate-800 bg-slate-950/60 px-3.5 py-2.5 text-xs"
            >
              <div className="flex items-center gap-2.5">
                <span className="font-semibold text-slate-100">{item.term}</span>
                {item.spokenHint ? (
                  <span className="text-[11px] text-slate-500">({item.spokenHint})</span>
                ) : null}
                <span className="rounded-full bg-slate-800 px-2 py-0.5 text-[10px] text-slate-400">
                  {item.category}
                </span>
              </div>
              <button
                type="button"
                onClick={async () => {
                  await deleteGlossaryTerm(item.id);
                  await reload();
                }}
                className="rounded-lg p-1.5 text-rose-400 hover:bg-rose-500/10"
              >
                <Trash2 className="h-3.5 w-3.5" />
              </button>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
