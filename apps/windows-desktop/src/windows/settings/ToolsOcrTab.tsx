import { useEffect, useState } from "react";
import { Copy, Cpu, Loader2, Play, Plus, ScanLine, Trash2, Webhook } from "lucide-react";
import {
  captureScreenOcrAndQr,
  copyToClipboard,
  deleteLocalAction,
  isTauriRuntime,
  listLocalActions,
  runLocalWebhookAction,
  upsertLocalAction,
  type AppSettings,
  type LocalActionEntry,
  type ScreenAnalysisResult,
} from "../../lib/ipc";

interface ToolsOcrTabProps {
  settings: AppSettings;
  onSettingsChange: (next: AppSettings) => void;
}

export function ToolsOcrTab({ settings, onSettingsChange }: ToolsOcrTabProps) {
  const [ocrBusy, setOcrBusy] = useState(false);
  const [ocrResult, setOcrResult] = useState<ScreenAnalysisResult | null>(null);
  const [actions, setActions] = useState<LocalActionEntry[]>([]);
  const [name, setName] = useState("");
  const [url, setUrl] = useState("");
  const [bodyTemplate, setBodyTemplate] = useState('{"text": "{{text}}"}');
  const [confirmAction, setConfirmAction] = useState<LocalActionEntry | null>(null);
  const [testPayload, setTestPayload] = useState("ทดสอบจาก Thacti");
  const [notice, setNotice] = useState<string | null>(null);

  const reloadActions = async () => {
    if (!isTauriRuntime()) return;
    setActions(await listLocalActions());
  };

  useEffect(() => {
    void reloadActions();
  }, []);

  const handleCaptureOcr = async () => {
    setOcrBusy(true);
    setNotice(null);
    try {
      const res = await captureScreenOcrAndQr();
      setOcrResult(res);
      setNotice(`วิเคราะห์หน้าจอ ${res.width}×${res.height} สำเร็จ`);
    } catch (err) {
      setNotice(`OCR ผิดพลาด: ${String(err)}`);
    } finally {
      setOcrBusy(false);
    }
  };

  return (
    <div className="space-y-5">
      {notice ? (
        <div className="rounded-xl bg-sky-500/10 px-4 py-2 text-xs text-sky-300">{notice}</div>
      ) : null}

      <div className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <ScanLine className="h-4 w-4 text-sky-400" />
            <h3 className="text-base font-semibold text-slate-100">
              Local Screen OCR (WinRT Isolated) + Local QR Decoder
            </h3>
          </div>
          <button
            type="button"
            disabled={ocrBusy}
            onClick={() => void handleCaptureOcr()}
            className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-3.5 py-2 text-xs font-medium text-white hover:bg-indigo-500 disabled:opacity-40"
          >
            {ocrBusy ? <Loader2 className="h-3.5 w-3.5 animate-spin" /> : <ScanLine className="h-3.5 w-3.5" />}
            อ่านข้อความและ QR จากหน้าจอ
          </button>
        </div>

        {ocrResult ? (
          <div className="space-y-2 rounded-xl border border-slate-800 bg-slate-950/70 p-3 text-xs">
            {ocrResult.qrCodes.length > 0 ? (
              <div className="space-y-1">
                <span className="font-semibold text-emerald-400">พบ QR Code ในเครื่อง:</span>
                {ocrResult.qrCodes.map((qr, i) => (
                  <div key={i} className="flex items-center justify-between gap-2 rounded bg-slate-900 px-2.5 py-1.5">
                    <code className="truncate text-emerald-200">{qr}</code>
                    <button
                      type="button"
                      onClick={() => void copyToClipboard(qr)}
                      className="inline-flex items-center gap-1 rounded border border-slate-700 px-2 py-0.5 text-[11px] text-slate-300"
                    >
                      <Copy className="h-3 w-3" />
                      คัดลอก
                    </button>
                  </div>
                ))}
              </div>
            ) : null}

            <div className="flex items-center justify-between">
              <span className="font-semibold text-slate-300">ข้อความจาก WinRT OCR:</span>
              <button
                type="button"
                onClick={() => void copyToClipboard(ocrResult.ocrText)}
                className="inline-flex items-center gap-1 rounded border border-slate-700 px-2 py-0.5 text-[11px] text-slate-300"
              >
                <Copy className="h-3 w-3" />
                คัดลอกทั้งหมด
              </button>
            </div>
            <p className="max-h-32 overflow-y-auto whitespace-pre-wrap text-slate-200">
              {ocrResult.ocrText || "(ไม่พบข้อความ — หากต้องการอ่านไทยในเครื่องให้ติดตั้ง Windows Thai Language Pack)"}
            </p>
          </div>
        ) : null}
      </div>

      <div className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Cpu className="h-4 w-4 text-emerald-400" />
            <h3 className="text-base font-semibold text-slate-100">
              Private / Offline Mode (Ollama + Local whisper.cpp)
            </h3>
          </div>
          <label className="flex cursor-pointer items-center gap-2 text-xs text-slate-200">
            <span>เปิดโหมดออฟไลน์ 100%</span>
            <input
              type="checkbox"
              checked={settings.offlineMode}
              onChange={(e) => onSettingsChange({ ...settings, offlineMode: e.target.checked })}
              className="h-4 w-4 accent-emerald-500"
            />
          </label>
        </div>

        <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
          <input
            type="text"
            value={settings.ollamaBaseUrl}
            onChange={(e) => onSettingsChange({ ...settings, ollamaBaseUrl: e.target.value })}
            placeholder="Ollama Base URL (http://localhost:11434/v1)"
            className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
          />
          <input
            type="text"
            value={settings.ollamaModel}
            onChange={(e) => onSettingsChange({ ...settings, ollamaModel: e.target.value })}
            placeholder="Ollama Model (เช่น qwen2.5:7b)"
            className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
          />
          <input
            type="text"
            value={settings.localWhisperBin ?? ""}
            onChange={(e) =>
              onSettingsChange({
                ...settings,
                localWhisperBin: e.target.value.trim() || null,
              })
            }
            placeholder="Path ของ whisper-cli.exe (สำหรับ Offline STT)"
            className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
          />
          <input
            type="text"
            value={settings.localWhisperModel ?? ""}
            onChange={(e) =>
              onSettingsChange({
                ...settings,
                localWhisperModel: e.target.value.trim() || null,
              })
            }
            placeholder="Path ของไฟล์โมเดล ggml-large-v3-turbo.bin"
            className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
          />
        </div>
      </div>

      <div className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
        <div className="flex items-center gap-2">
          <Webhook className="h-4 w-4 text-indigo-400" />
          <h3 className="text-base font-semibold text-slate-100">
            Local Webhook & MCP HTTP Actions (Human-in-the-Loop)
          </h3>
        </div>

        <div className="grid grid-cols-1 gap-2 sm:grid-cols-3">
          <input
            type="text"
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="ชื่อ Action เช่น ส่งเข้า n8n / LINE"
            className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
          />
          <input
            type="text"
            value={url}
            onChange={(e) => setUrl(e.target.value)}
            placeholder="https://... หรือ http://localhost:5678/webhook/..."
            className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100 sm:col-span-2"
          />
        </div>
        <div className="flex gap-2">
          <input
            type="text"
            value={bodyTemplate}
            onChange={(e) => setBodyTemplate(e.target.value)}
            placeholder='JSON body template เช่น {"text": "{{text}}"}'
            className="flex-1 rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 font-mono text-xs text-slate-100"
          />
          <button
            type="button"
            disabled={!name.trim() || !url.trim()}
            onClick={async () => {
              await upsertLocalAction(null, name.trim(), url.trim(), "POST", bodyTemplate);
              setName("");
              setUrl("");
              setNotice("บันทึก Local Action แล้ว");
              await reloadActions();
            }}
            className="inline-flex items-center gap-1 rounded-xl bg-indigo-600 px-3.5 py-2 text-xs font-medium text-white hover:bg-indigo-500 disabled:opacity-40"
          >
            <Plus className="h-3.5 w-3.5" />
            เพิ่ม
          </button>
        </div>

        <div className="space-y-1.5">
          {actions.map((act) => (
            <div
              key={act.id}
              className="flex items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/60 px-3.5 py-2 text-xs"
            >
              <div className="min-w-0">
                <div className="font-semibold text-slate-100">{act.name}</div>
                <div className="truncate font-mono text-[10px] text-slate-500">{act.webhookUrl}</div>
              </div>
              <div className="flex items-center gap-1.5">
                <button
                  type="button"
                  onClick={() => setConfirmAction(act)}
                  className="inline-flex items-center gap-1 rounded-lg bg-emerald-600/80 px-2.5 py-1 text-[11px] font-medium text-white hover:bg-emerald-500"
                >
                  <Play className="h-3 w-3" />
                  รัน
                </button>
                <button
                  type="button"
                  onClick={async () => {
                    await deleteLocalAction(act.id);
                    await reloadActions();
                  }}
                  className="rounded-lg p-1 text-rose-400 hover:bg-rose-500/10"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            </div>
          ))}
        </div>

        {confirmAction ? (
          <div className="space-y-2 rounded-xl border border-amber-500/40 bg-amber-500/10 p-3 text-xs">
            <div className="font-semibold text-amber-200">
              ยืนยันก่อนยิง Webhook (Human-in-the-Loop): {confirmAction.name}
            </div>
            <input
              type="text"
              value={testPayload}
              onChange={(e) => setTestPayload(e.target.value)}
              className="w-full rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-xs text-slate-100"
            />
            <div className="flex gap-2">
              <button
                type="button"
                onClick={async () => {
                  try {
                    const out = await runLocalWebhookAction(
                      confirmAction.webhookUrl,
                      confirmAction.method,
                      confirmAction.bodyTemplate,
                      testPayload
                    );
                    setNotice(out);
                  } catch (err) {
                    setNotice(String(err));
                  } finally {
                    setConfirmAction(null);
                  }
                }}
                className="rounded-lg bg-amber-600 px-3 py-1 font-medium text-white hover:bg-amber-500"
              >
                ยืนยันส่ง
              </button>
              <button
                type="button"
                onClick={() => setConfirmAction(null)}
                className="rounded-lg border border-slate-700 px-3 py-1 text-slate-300"
              >
                ยกเลิก
              </button>
            </div>
          </div>
        ) : null}
      </div>
    </div>
  );
}
