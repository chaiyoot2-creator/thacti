import { useEffect, useState } from "react";
import { Copy, QrCode, RefreshCw, Send, Smartphone, Trash2, Wifi } from "lucide-react";
import {
  bridgeCreatePairingQr,
  bridgeSendClipboard,
  bridgeSyncPrompts,
  copyToClipboard,
  deletePairedDevice,
  isTauriRuntime,
  listConnectedDeviceIds,
  listPairedDevices,
  setDeviceClipboardSync,
  type PairedDeviceEntry,
  type PairingQrBundle,
} from "../../lib/ipc";

export function PhoneLinkTab() {
  const [qr, setQr] = useState<PairingQrBundle | null>(null);
  const [devices, setDevices] = useState<PairedDeviceEntry[]>([]);
  const [connectedIds, setConnectedIds] = useState<string[]>([]);
  const [clipDraft, setClipDraft] = useState("");
  const [feedback, setFeedback] = useState<string | null>(null);

  const reload = async () => {
    if (!isTauriRuntime()) return;
    const [devs, online] = await Promise.all([
      listPairedDevices(),
      listConnectedDeviceIds(),
    ]);
    setDevices(devs);
    setConnectedIds(online);
  };

  useEffect(() => {
    void reload();
  }, []);

  const handleGenerateQr = async () => {
    try {
      const bundle = await bridgeCreatePairingQr();
      setQr(bundle);
      setFeedback("สร้าง QR จับคู่ E2EE แล้ว (หมดอายุใน 2 นาที)");
    } catch (err) {
      setFeedback(String(err));
    }
  };

  return (
    <div className="space-y-5">
      <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h3 className="text-base font-semibold text-slate-100">
              เชื่อมต่อมือถือ Android แบบ Serverless E2EE (LAN / Tailscale)
            </h3>
            <p className="mt-1 text-xs text-slate-400">
              ไม่มีเซิร์ฟเวอร์กลาง — เข้ารหัส Pinned TLS + ECDH P-256 + AES-256-GCM ตรงระหว่าง PC กับมือถือ
            </p>
          </div>
          <button
            type="button"
            onClick={() => void handleGenerateQr()}
            className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-3.5 py-2 text-xs font-medium text-white hover:bg-indigo-500"
          >
            <QrCode className="h-4 w-4" />
            สร้าง QR / รหัสจับคู่
          </button>
        </div>

        {feedback ? (
          <div className="mt-3 rounded-xl bg-sky-500/10 px-3 py-2 text-xs text-sky-300">
            {feedback}
          </div>
        ) : null}

        {qr ? (
          <div className="mt-4 flex flex-col items-center gap-4 rounded-2xl border border-slate-800 bg-slate-950/70 p-4 sm:flex-row">
            <div
              className="shrink-0 overflow-hidden rounded-xl bg-white p-2"
              dangerouslySetInnerHTML={{ __html: qr.qrSvg }}
            />
            <div className="min-w-0 flex-1 space-y-2 text-xs">
              <div className="flex items-center gap-2 text-emerald-400">
                <Wifi className="h-4 w-4" />
                <span>
                  LAN: <code>wss://{qr.lanIp}:{qr.port}</code>
                  {qr.tailscaleIp ? ` · Tailscale: ${qr.tailscaleIp}` : ""}
                </span>
              </div>
              <p className="text-slate-400">
                เปิดแอป Thacti Android → แท็บ <b>เชื่อมต่อ PC</b> แล้ววางรหัสจับคู่นี้ (หรือสแกน QR) เพื่อเชื่อม Phone Mic → PC Cursor:
              </p>
              <button
                type="button"
                onClick={async () => {
                  await copyToClipboard(qr.pairingUri);
                  setFeedback("คัดลอกรหัสจับคู่ (thacti://pair) แล้ว");
                }}
                className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs text-slate-200 hover:bg-slate-700"
              >
                <Copy className="h-3.5 w-3.5" />
                คัดลอกรหัสจับคู่ (Pairing URI)
              </button>
            </div>
          </div>
        ) : null}
      </div>

      <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
        <div className="flex items-center justify-between">
          <h3 className="text-sm font-semibold text-slate-100">
            อุปกรณ์ที่จับคู่แล้ว ({devices.length})
          </h3>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={async () => {
                const count = await bridgeSyncPrompts();
                setFeedback(`ซิงก์ Custom Prompts ไปยังมือถือแล้ว (${count} เครื่อง)`);
              }}
              className="rounded-lg border border-slate-700 px-2.5 py-1.5 text-xs text-slate-300 hover:bg-slate-800"
            >
              ซิงก์ Prompts ไปมือถือ
            </button>
            <button
              type="button"
              onClick={() => void reload()}
              className="inline-flex items-center gap-1 rounded-lg border border-slate-700 px-2.5 py-1.5 text-xs text-slate-300 hover:bg-slate-800"
            >
              <RefreshCw className="h-3.5 w-3.5" />
              รีเฟรช
            </button>
          </div>
        </div>

        <div className="mt-3 space-y-2">
          {devices.length === 0 ? (
            <p className="py-4 text-center text-xs text-slate-500">
              ยังไม่มีมือถือที่จับคู่ — กด "สร้าง QR / รหัสจับคู่" ด้านบนได้เลยครับ
            </p>
          ) : (
            devices.map((dev) => {
              const online = connectedIds.includes(dev.deviceId);
              return (
                <div
                  key={dev.deviceId}
                  className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/60 px-3.5 py-2.5 text-xs"
                >
                  <div className="flex items-center gap-2.5">
                    <Smartphone className="h-4 w-4 text-sky-400" />
                    <div>
                      <div className="font-semibold text-slate-100">
                        {dev.deviceName}{" "}
                        <span className={online ? "text-emerald-400" : "text-slate-500"}>
                          ({online ? "ออนไลน์" : "ออฟไลน์"})
                        </span>
                      </div>
                      <div className="font-mono text-[10px] text-slate-500">{dev.deviceId}</div>
                    </div>
                  </div>
                  <div className="flex items-center gap-3">
                    <label className="flex cursor-pointer items-center gap-1.5 text-[11px] text-slate-300">
                      <input
                        type="checkbox"
                        checked={dev.clipboardSyncEnabled}
                        onChange={async (e) => {
                          await setDeviceClipboardSync(dev.deviceId, e.target.checked);
                          await reload();
                        }}
                        className="h-3.5 w-3.5 accent-indigo-500"
                      />
                      Clipboard Sync (Opt-in)
                    </label>
                    <button
                      type="button"
                      onClick={async () => {
                        await deletePairedDevice(dev.deviceId);
                        await reload();
                      }}
                      className="rounded-lg p-1.5 text-rose-400 hover:bg-rose-500/10"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>
              );
            })
          )}
        </div>

        <div className="mt-4 flex gap-2 border-t border-slate-800 pt-4">
          <input
            type="text"
            value={clipDraft}
            onChange={(e) => setClipDraft(e.target.value)}
            placeholder="ส่งข้อความ Clipboard ไปยังมือถือที่เชื่อมต่ออยู่..."
            className="flex-1 rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100 focus:border-indigo-500 focus:outline-none"
          />
          <button
            type="button"
            disabled={!clipDraft.trim()}
            onClick={async () => {
              const sent = await bridgeSendClipboard(clipDraft.trim());
              setClipDraft("");
              setFeedback(`ส่งข้อความ E2EE ไปยังมือถือแล้ว (${sent} เครื่อง)`);
            }}
            className="inline-flex items-center gap-1 rounded-xl bg-sky-600 px-3.5 py-2 text-xs font-medium text-white hover:bg-sky-500 disabled:opacity-40"
          >
            <Send className="h-3.5 w-3.5" />
            ส่งไปมือถือ
          </button>
        </div>
      </div>
    </div>
  );
}
