import { useState } from "react";
import { CheckCircle2, KeyRound, Loader2, Trash2, XCircle } from "lucide-react";
import type { ConfiguredProvider, ConnectionTestResult } from "../../lib/ipc";

interface ProviderCardProps {
  providerId: string;
  title: string;
  roleBadge: string;
  modelLabel: string;
  placeholder: string;
  configured?: ConfiguredProvider;
  onSaveKey: (providerId: string, rawKey: string) => Promise<void>;
  onDeleteKey: (providerId: string) => Promise<void>;
  onTestConnection: (providerId: string) => Promise<ConnectionTestResult>;
}

export function ProviderCard({
  providerId,
  title,
  roleBadge,
  modelLabel,
  placeholder,
  configured,
  onSaveKey,
  onDeleteKey,
  onTestConnection,
}: ProviderCardProps) {
  const [inputKey, setInputKey] = useState("");
  const [saving, setSaving] = useState(false);
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<ConnectionTestResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  const handleSave = async () => {
    const trimmed = inputKey.trim();
    if (!trimmed) return;
    setSaving(true);
    setError(null);
    setTestResult(null);
    try {
      await onSaveKey(providerId, trimmed);
      setInputKey("");
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleDelete = async () => {
    setSaving(true);
    setError(null);
    setTestResult(null);
    try {
      await onDeleteKey(providerId);
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  };

  const handleTest = async () => {
    setTesting(true);
    setError(null);
    try {
      const result = await onTestConnection(providerId);
      setTestResult(result);
    } catch (err) {
      setError(String(err));
    } finally {
      setTesting(false);
    }
  };

  return (
    <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 shadow-sm">
      <div className="flex items-start justify-between gap-3">
        <div>
          <div className="flex items-center gap-2">
            <h3 className="text-base font-semibold text-slate-100">{title}</h3>
            <span className="rounded-full bg-indigo-500/15 px-2.5 py-0.5 text-xs font-medium text-indigo-300">
              {roleBadge}
            </span>
          </div>
          <p className="mt-1 text-xs text-slate-400">โมเดลเริ่มต้น: {modelLabel}</p>
        </div>

        {configured ? (
          <span className="inline-flex items-center gap-1.5 rounded-full bg-emerald-500/15 px-2.5 py-1 text-xs font-medium text-emerald-300">
            <KeyRound className="h-3.5 w-3.5" />
            {configured.keyHint}
          </span>
        ) : (
          <span className="rounded-full bg-amber-500/15 px-2.5 py-1 text-xs font-medium text-amber-300">
            ยังไม่ได้ตั้งค่าคีย์
          </span>
        )}
      </div>

      <div className="mt-4 flex flex-col gap-2 sm:flex-row">
        <input
          type="password"
          value={inputKey}
          onChange={(e) => setInputKey(e.target.value)}
          placeholder={configured ? "กรอกคีย์ใหม่เพื่อเปลี่ยนทับ..." : placeholder}
          className="flex-1 rounded-xl border border-slate-700 bg-slate-950 px-3.5 py-2 text-sm text-slate-100 placeholder:text-slate-500 focus:border-indigo-500 focus:outline-none"
        />
        <button
          type="button"
          disabled={saving || inputKey.trim().length === 0}
          onClick={handleSave}
          className="rounded-xl bg-indigo-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-indigo-500 disabled:cursor-not-allowed disabled:opacity-40"
        >
          {saving ? "กำลังบันทึก..." : "บันทึก (DPAPI)"}
        </button>
      </div>

      <div className="mt-3 flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <button
            type="button"
            disabled={!configured || testing}
            onClick={handleTest}
            className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800/80 px-3 py-1.5 text-xs font-medium text-slate-200 transition hover:bg-slate-700 disabled:cursor-not-allowed disabled:opacity-40"
          >
            {testing ? <Loader2 className="h-3.5 w-3.5 animate-spin" /> : null}
            ทดสอบการเชื่อมต่อ
          </button>

          {configured ? (
            <button
              type="button"
              disabled={saving}
              onClick={handleDelete}
              className="inline-flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-rose-400 transition hover:bg-rose-500/10"
            >
              <Trash2 className="h-3.5 w-3.5" />
              ลบคีย์
            </button>
          ) : null}
        </div>

        <span className="text-[11px] text-slate-500">
          เข้ารหัสด้วย Windows DPAPI ในเครื่องเท่านั้น
        </span>
      </div>

      {testResult ? (
        <div
          className={`mt-3 flex items-center gap-2 rounded-xl px-3 py-2 text-xs ${
            testResult.ok
              ? "bg-emerald-500/10 text-emerald-300"
              : "bg-rose-500/10 text-rose-300"
          }`}
        >
          {testResult.ok ? (
            <CheckCircle2 className="h-4 w-4 shrink-0" />
          ) : (
            <XCircle className="h-4 w-4 shrink-0" />
          )}
          <span>{testResult.message}</span>
        </div>
      ) : null}

      {error ? (
        <div className="mt-3 rounded-xl bg-rose-500/10 px-3 py-2 text-xs text-rose-300">
          {error}
        </div>
      ) : null}
    </div>
  );
}
