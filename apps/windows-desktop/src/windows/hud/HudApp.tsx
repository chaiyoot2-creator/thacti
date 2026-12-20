import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { Loader2, Mic, ShieldAlert } from "lucide-react";
import { isTauriRuntime, type StateChangedPayload } from "../../lib/ipc";
import { Waveform } from "./Waveform";

export function HudApp() {
  const [status, setStatus] = useState<StateChangedPayload>({
    state: "recording",
    message: "กำลังบันทึก...",
  });
  const [levels, setLevels] = useState<number[]>([0.2, 0.2, 0.2, 0.2, 0.2, 0.2]);
  const [elapsedSec, setElapsedSec] = useState(0);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    let unlistenState: (() => void) | undefined;
    let unlistenLevels: (() => void) | undefined;

    listen<StateChangedPayload>("thacti://state-changed", (event) => {
      setStatus(event.payload);
      if (event.payload.state === "recording") {
        setElapsedSec(0);
      }
    }).then((fn) => {
      unlistenState = fn;
    });

    listen<number[]>("thacti://audio-levels", (event) => {
      if (Array.isArray(event.payload) && event.payload.length === 6) {
        setLevels(event.payload);
      }
    }).then((fn) => {
      unlistenLevels = fn;
    });

    return () => {
      unlistenState?.();
      unlistenLevels?.();
    };
  }, []);

  useEffect(() => {
    if (status.state !== "recording") return;
    const timer = window.setInterval(() => setElapsedSec((s) => s + 1), 1000);
    return () => window.clearInterval(timer);
  }, [status.state]);

  const mins = Math.floor(elapsedSec / 60);
  const secs = String(elapsedSec % 60).padStart(2, "0");

  const isRecording = status.state === "recording";
  const isBlocked = status.state === "blocked";
  const isError = status.state === "error";
  const isBusy = status.state === "transcribing" || status.state === "processing";

  return (
    <div className="flex h-screen w-screen items-center justify-center p-2">
      <div
        className={`flex w-full items-center justify-between gap-3 rounded-full border px-4 py-2.5 shadow-2xl backdrop-blur-xl ${
          isBlocked
            ? "border-amber-500/60 bg-amber-950/90 text-amber-100"
            : isError
              ? "border-rose-500/60 bg-rose-950/90 text-rose-100"
              : "border-slate-700/80 bg-slate-950/90 text-slate-100"
        }`}
      >
        <div className="flex items-center gap-2.5">
          {isBlocked ? (
            <ShieldAlert className="h-4 w-4 shrink-0 text-amber-400" />
          ) : isBusy ? (
            <Loader2 className="h-4 w-4 shrink-0 animate-spin text-sky-400" />
          ) : (
            <Mic
              className={`h-4 w-4 shrink-0 ${
                isRecording ? "animate-pulse text-rose-400" : "text-slate-400"
              }`}
            />
          )}

          <div className="min-w-0">
            <div className="truncate text-xs font-semibold">
              {isRecording
                ? `กำลังบันทึก ${mins}:${secs}`
                : status.message ?? "Thacti"}
            </div>
            {isRecording ? (
              <div className="text-[10px] text-slate-400">
                ปล่อย Right Ctrl เพื่อวาง · Esc ยกเลิก
              </div>
            ) : null}
          </div>
        </div>

        {isRecording ? <Waveform levels={levels} active={true} /> : null}
      </div>
    </div>
  );
}
