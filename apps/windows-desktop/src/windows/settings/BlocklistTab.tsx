import { useEffect, useState } from "react";
import { Plus, Shield, Trash2 } from "lucide-react";
import {
  addBlocklistEntry,
  deleteBlocklistEntry,
  isTauriRuntime,
  listBlocklist,
  toggleBlocklistEntry,
  type BlocklistMatchType,
  type PrivacyBlocklistEntry,
} from "../../lib/ipc";

export function BlocklistTab() {
  const [entries, setEntries] = useState<PrivacyBlocklistEntry[]>([]);
  const [matchType, setMatchType] = useState<BlocklistMatchType>("process_name");
  const [pattern, setPattern] = useState("");

  const reload = async () => {
    if (!isTauriRuntime()) return;
    setEntries(await listBlocklist());
  };

  useEffect(() => {
    void reload();
  }, []);

  const handleAdd = async () => {
    const trimmed = pattern.trim();
    if (!trimmed) return;
    await addBlocklistEntry(matchType, trimmed);
    setPattern("");
    await reload();
  };

  return (
    <div className="space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
      <div className="flex items-start justify-between gap-2">
        <div>
          <h3 className="text-base font-semibold text-slate-100">
            Privacy Blocklist (ระงับการทำงานอัตโนมัติ)
          </h3>
          <p className="mt-1 text-xs text-slate-400">
            นอกเหนือจากการบล็อกช่องรหัสผ่าน (UIA Password) อัตโนมัติ 100% แล้ว Thacti จะไม่บันทึกเสียงหรืออ่าน/วางข้อความในแอปหรือหน้าต่างต่อไปนี้
          </p>
        </div>
        <Shield className="h-5 w-5 shrink-0 text-emerald-400" />
      </div>

      <div className="flex flex-col gap-2 sm:flex-row">
        <select
          value={matchType}
          onChange={(e) => setMatchType(e.target.value as BlocklistMatchType)}
          className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-200"
        >
          <option value="process_name">ชื่อโปรเซส (.exe)</option>
          <option value="window_title_contains">ชื่อหน้าต่างมีคำว่า</option>
        </select>
        <input
          type="text"
          value={pattern}
          onChange={(e) => setPattern(e.target.value)}
          placeholder={matchType === "process_name" ? "เช่น keepassxc.exe" : "เช่น SCB EASY"}
          className="flex-1 rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100 focus:border-indigo-500 focus:outline-none"
        />
        <button
          type="button"
          onClick={() => void handleAdd()}
          disabled={!pattern.trim()}
          className="inline-flex items-center justify-center gap-1 rounded-xl bg-indigo-600 px-4 py-2 text-xs font-medium text-white hover:bg-indigo-500 disabled:opacity-40"
        >
          <Plus className="h-3.5 w-3.5" />
          เพิ่มกฎ
        </button>
      </div>

      <div className="space-y-1.5">
        {entries.map((entry) => (
          <div
            key={entry.id}
            className="flex items-center justify-between rounded-xl border border-slate-800 bg-slate-950/60 px-3.5 py-2 text-xs"
          >
            <div className="flex items-center gap-2.5">
              <input
                type="checkbox"
                checked={entry.enabled}
                onChange={async (e) => {
                  await toggleBlocklistEntry(entry.id, e.target.checked);
                  await reload();
                }}
                className="h-4 w-4 accent-emerald-500"
              />
              <span className="font-mono text-slate-100">{entry.pattern}</span>
              <span className="rounded-full bg-slate-800 px-2 py-0.5 text-[10px] text-slate-400">
                {entry.matchType === "process_name" ? "Process" : "Title"}
              </span>
              {entry.isBuiltin ? (
                <span className="rounded-full bg-emerald-500/15 px-2 py-0.5 text-[10px] text-emerald-300">
                  Built-in
                </span>
              ) : null}
            </div>

            {!entry.isBuiltin ? (
              <button
                type="button"
                onClick={async () => {
                  await deleteBlocklistEntry(entry.id);
                  await reload();
                }}
                className="rounded-lg p-1 text-rose-400 hover:bg-rose-500/10"
              >
                <Trash2 className="h-3.5 w-3.5" />
              </button>
            ) : null}
          </div>
        ))}
      </div>
    </div>
  );
}
