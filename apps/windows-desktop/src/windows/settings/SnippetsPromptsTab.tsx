import { useEffect, useState } from "react";
import { Copy, Plus, Sparkles, Trash2 } from "lucide-react";
import {
  deleteCustomPrompt,
  deleteSnippet,
  expandAndCopySnippet,
  isTauriRuntime,
  listCustomPrompts,
  listSnippets,
  upsertCustomPrompt,
  upsertSnippet,
  type CustomPromptEntry,
  type SnippetEntry,
} from "../../lib/ipc";

export function SnippetsPromptsTab() {
  const [snippets, setSnippets] = useState<SnippetEntry[]>([]);
  const [prompts, setPrompts] = useState<CustomPromptEntry[]>([]);

  const [trigger, setTrigger] = useState("");
  const [snippetTitle, setSnippetTitle] = useState("");
  const [snippetBody, setSnippetBody] = useState("");

  const [promptTitle, setPromptTitle] = useState("");
  const [promptInstruction, setPromptInstruction] = useState("");
  const [notice, setNotice] = useState<string | null>(null);

  const reload = async () => {
    if (!isTauriRuntime()) return;
    const [s, p] = await Promise.all([listSnippets(), listCustomPrompts()]);
    setSnippets(s);
    setPrompts(p);
  };

  useEffect(() => {
    void reload();
  }, []);

  return (
    <div className="space-y-5">
      {notice ? (
        <div className="rounded-xl bg-emerald-500/10 px-4 py-2 text-xs text-emerald-300">
          {notice}
        </div>
      ) : null}

      <div className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
        <div>
          <h3 className="text-base font-semibold text-slate-100">
            Dual-Script Snippets (รองรับคีย์ลัดทั้งไทยและอังกฤษ เช่น `;ที่อยู่`, `;บัญชี`, `;email`)
          </h3>
          <p className="mt-1 text-xs text-slate-400">
            แก้ข้อจำกัด ASCII-only ของ Acti · รองรับตัวแปร <code>{"{{date}}"}</code> และ <code>{"{{time}}"}</code>
          </p>
        </div>

        <div className="grid grid-cols-1 gap-2 sm:grid-cols-3">
          <input
            type="text"
            value={trigger}
            onChange={(e) => setTrigger(e.target.value)}
            placeholder="Trigger เช่น ;ที่อยู่ หรือ ;addr"
            className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
          />
          <input
            type="text"
            value={snippetTitle}
            onChange={(e) => setSnippetTitle(e.target.value)}
            placeholder="ชื่อสั้น ๆ เช่น ที่อยู่จัดส่ง"
            className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100 sm:col-span-2"
          />
        </div>
        <div className="flex gap-2">
          <input
            type="text"
            value={snippetBody}
            onChange={(e) => setSnippetBody(e.target.value)}
            placeholder="ข้อความเต็ม (ใช้ {{date}} หรือ {{time}} ได้)..."
            className="flex-1 rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
          />
          <button
            type="button"
            disabled={!trigger.trim() || !snippetBody.trim()}
            onClick={async () => {
              await upsertSnippet(
                trigger.trim(),
                snippetTitle.trim() || trigger.trim(),
                snippetBody.trim()
              );
              setTrigger("");
              setSnippetTitle("");
              setSnippetBody("");
              setNotice("บันทึก Snippet แล้ว");
              await reload();
            }}
            className="inline-flex items-center gap-1 rounded-xl bg-indigo-600 px-3.5 py-2 text-xs font-medium text-white hover:bg-indigo-500 disabled:opacity-40"
          >
            <Plus className="h-3.5 w-3.5" />
            บันทึก
          </button>
        </div>

        <div className="space-y-1.5">
          {snippets.map((item) => (
            <div
              key={item.id}
              className="flex items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/60 px-3.5 py-2 text-xs"
            >
              <div className="min-w-0">
                <span className="rounded bg-indigo-500/20 px-1.5 py-0.5 font-mono text-indigo-300">
                  {item.trigger}
                </span>{" "}
                <span className="font-semibold text-slate-100">{item.title}</span>
                <p className="mt-0.5 truncate text-[11px] text-slate-400">{item.body}</p>
              </div>
              <div className="flex shrink-0 items-center gap-1">
                <button
                  type="button"
                  onClick={async () => {
                    await expandAndCopySnippet(item.body);
                    setNotice(`ขยายและคัดลอก ${item.trigger} ลงคลิปบอร์ดแล้ว`);
                  }}
                  className="inline-flex items-center gap-1 rounded-lg border border-slate-700 px-2 py-1 text-[11px] text-slate-300 hover:bg-slate-800"
                >
                  <Copy className="h-3 w-3" />
                  คัดลอก
                </button>
                <button
                  type="button"
                  onClick={async () => {
                    await deleteSnippet(item.id);
                    await reload();
                  }}
                  className="rounded-lg p-1 text-rose-400 hover:bg-rose-500/10"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            </div>
          ))}
        </div>
      </div>

      <div className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
        <div className="flex items-center gap-2">
          <Sparkles className="h-4 w-4 text-sky-400" />
          <h3 className="text-base font-semibold text-slate-100">
            Desktop-First Prompt / Act Studio (ซิงก์อัตโนมัติไป Android)
          </h3>
        </div>
        <p className="text-xs text-slate-400">
          สร้างและแก้ไข Prompt ส่วนตัวบนคอมพิวเตอร์ได้โดยตรง (แก้จุดอ่อนที่ Acti Desktop เป็น Run-Only)
        </p>

        <div className="grid grid-cols-1 gap-2 sm:grid-cols-3">
          <input
            type="text"
            value={promptTitle}
            onChange={(e) => setPromptTitle(e.target.value)}
            placeholder="ชื่อ Prompt เช่น ตอบลูกค้าสุภาพ"
            className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
          />
          <div className="flex gap-2 sm:col-span-2">
            <input
              type="text"
              value={promptInstruction}
              onChange={(e) => setPromptInstruction(e.target.value)}
              placeholder="คำสั่งให้ DeepSeek เช่น สรุปข้อความนี้เป็น Action Items ภาษาไทยสุภาพ..."
              className="flex-1 rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
            />
            <button
              type="button"
              disabled={!promptTitle.trim() || !promptInstruction.trim()}
              onClick={async () => {
                await upsertCustomPrompt(null, promptTitle.trim(), promptInstruction.trim());
                setPromptTitle("");
                setPromptInstruction("");
                setNotice("บันทึก Custom Prompt และซิงก์ไปมือถือที่ออนไลน์แล้ว");
                await reload();
              }}
              className="inline-flex items-center gap-1 rounded-xl bg-sky-600 px-3.5 py-2 text-xs font-medium text-white hover:bg-sky-500 disabled:opacity-40"
            >
              <Plus className="h-3.5 w-3.5" />
              เพิ่ม
            </button>
          </div>
        </div>

        <div className="space-y-1.5">
          {prompts.map((item) => (
            <div
              key={item.id}
              className="flex items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/60 px-3.5 py-2 text-xs"
            >
              <div className="min-w-0">
                <div className="font-semibold text-slate-100">{item.title}</div>
                <div className="truncate text-[11px] text-slate-400">{item.instruction}</div>
              </div>
              <button
                type="button"
                onClick={async () => {
                  await deleteCustomPrompt(item.id);
                  await reload();
                }}
                className="rounded-lg p-1 text-rose-400 hover:bg-rose-500/10"
              >
                <Trash2 className="h-3.5 w-3.5" />
              </button>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
