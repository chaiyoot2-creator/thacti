import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  BookText,
  Copy,
  FileCode2,
  History,
  Keyboard,
  Mic,
  Shield,
  ShieldCheck,
  SlidersHorizontal,
  Smartphone,
  Wrench,
} from "lucide-react";
import {
  DEFAULT_SETTINGS,
  copyToClipboard,
  deleteApiKey,
  getSettings,
  isTauriRuntime,
  listConfiguredProviders,
  saveApiKey,
  testProviderConnection,
  updateSettings,
  type AppSettings,
  type ConfiguredProvider,
  type PillPayload,
  type StateChangedPayload,
} from "../../lib/ipc";
import { BlocklistTab } from "./BlocklistTab";
import { GlossaryTab } from "./GlossaryTab";
import { HistoryTab } from "./HistoryTab";
import { PhoneLinkTab } from "./PhoneLinkTab";
import { ProviderCard } from "./ProviderCard";
import { SnippetsPromptsTab } from "./SnippetsPromptsTab";
import { ThaiProfilePanel } from "./ThaiProfilePanel";
import { ToolsOcrTab } from "./ToolsOcrTab";

type ActiveTab = "general" | "phone" | "snippets" | "tools" | "history" | "glossary" | "blocklist";

export function SettingsApp() {
  const [activeTab, setActiveTab] = useState<ActiveTab>("general");
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [providers, setProviders] = useState<ConfiguredProvider[]>([]);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [liveState, setLiveState] = useState<StateChangedPayload>({
    state: "idle",
    message: "พร้อมใช้งาน — กดค้าง Right Ctrl เพื่อพูด",
  });
  const [lastResult, setLastResult] = useState<PillPayload | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    Promise.all([getSettings(), listConfiguredProviders()])
      .then(([loadedSettings, loadedProviders]) => {
        setSettings(loadedSettings);
        setProviders(loadedProviders);
      })
      .catch((err) => setStatusMessage(`โหลดการตั้งค่าไม่สำเร็จ: ${String(err)}`));

    let unlistenState: (() => void) | undefined;
    let unlistenPill: (() => void) | undefined;

    listen<StateChangedPayload>("thacti://state-changed", (event) => {
      setLiveState(event.payload);
    }).then((fn) => {
      unlistenState = fn;
    });

    listen<PillPayload>("thacti://pill-payload", (event) => {
      setLastResult(event.payload);
    }).then((fn) => {
      unlistenPill = fn;
    });

    return () => {
      unlistenState?.();
      unlistenPill?.();
    };
  }, []);

  const refreshProviders = async () => {
    if (!isTauriRuntime()) return;
    setProviders(await listConfiguredProviders());
  };

  const handleSaveKey = async (providerId: string, rawKey: string) => {
    await saveApiKey(providerId, rawKey);
    await refreshProviders();
    setStatusMessage(`บันทึก API Key (${providerId}) เข้ารหัส DPAPI เรียบร้อยแล้ว`);
  };

  const handleDeleteKey = async (providerId: string) => {
    await deleteApiKey(providerId);
    await refreshProviders();
    setStatusMessage(`ลบ API Key (${providerId}) แล้ว`);
  };

  const handleSettingsChange = async (next: AppSettings) => {
    setSettings(next);
    if (!isTauriRuntime()) return;
    try {
      await updateSettings(next);
      setStatusMessage("บันทึกการตั้งค่าแล้ว");
    } catch (err) {
      setStatusMessage(`บันทึกไม่สำเร็จ: ${String(err)}`);
    }
  };

  const findProvider = (id: string) => providers.find((p) => p.providerId === id);

  const TABS: { id: ActiveTab; label: string; icon: typeof SlidersHorizontal }[] = [
    { id: "general", label: "BYOK & ไทย", icon: SlidersHorizontal },
    { id: "phone", label: "มือถือ", icon: Smartphone },
    { id: "snippets", label: "Snippets", icon: FileCode2 },
    { id: "tools", label: "OCR & Offline", icon: Wrench },
    { id: "history", label: "ประวัติ", icon: History },
    { id: "glossary", label: "คำเฉพาะ", icon: BookText },
    { id: "blocklist", label: "Blocklist", icon: Shield },
  ];

  return (
    <div className="min-h-screen bg-slate-950 px-6 py-5 text-slate-100">
      <div className="mx-auto max-w-3xl space-y-5">
        <header className="flex flex-wrap items-center justify-between gap-4 border-b border-slate-800 pb-4">
          <div className="flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-2xl bg-gradient-to-br from-indigo-600 to-sky-500 shadow-lg shadow-indigo-500/20">
              <Mic className="h-5 w-5 text-white" />
            </div>
            <div>
              <h1 className="text-xl font-bold tracking-tight">Thacti</h1>
              <p className="text-xs text-slate-400">
                Thai-First Hybrid BYOK Voice & Text Assistant · Phase 1
              </p>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2 rounded-xl border border-slate-800 bg-slate-900/80 px-3 py-2 text-[11px] text-slate-300">
            <Keyboard className="h-4 w-4 text-sky-400" />
            <span>
              <kbd className="rounded bg-slate-800 px-1.5 py-0.5 font-mono text-white">Right Ctrl</kbd> พูด ·{" "}
              <kbd className="rounded bg-slate-800 px-1.5 py-0.5 font-mono text-white">Alt+T</kbd> แปล ·{" "}
              <kbd className="rounded bg-slate-800 px-1.5 py-0.5 font-mono text-white">Alt+Space</kbd> Quick AI
            </span>
          </div>
        </header>

        <nav className="flex flex-wrap gap-1.5 rounded-2xl border border-slate-800 bg-slate-900/60 p-1.5">
          {TABS.map((tab) => {
            const Icon = tab.icon;
            const active = activeTab === tab.id;
            return (
              <button
                key={tab.id}
                type="button"
                onClick={() => setActiveTab(tab.id)}
                className={`inline-flex flex-1 items-center justify-center gap-1.5 rounded-xl px-3 py-2 text-xs font-medium transition ${
                  active
                    ? "bg-indigo-600 text-white shadow"
                    : "text-slate-400 hover:bg-slate-800/80 hover:text-slate-200"
                }`}
              >
                <Icon className="h-3.5 w-3.5" />
                {tab.label}
              </button>
            );
          })}
        </nav>

        {statusMessage ? (
          <div className="rounded-xl border border-indigo-500/30 bg-indigo-500/10 px-4 py-2 text-xs text-indigo-200">
            {statusMessage}
          </div>
        ) : null}

        {activeTab === "general" ? (
          <div className="space-y-5">
            <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-4">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2 text-xs">
                  <span
                    className={`h-2.5 w-2.5 rounded-full ${
                      liveState.state === "recording"
                        ? "animate-pulse bg-rose-500"
                        : liveState.state === "transcribing" || liveState.state === "processing"
                          ? "animate-pulse bg-amber-400"
                          : liveState.state === "blocked" || liveState.state === "error"
                            ? "bg-rose-400"
                            : "bg-emerald-400"
                    }`}
                  />
                  <span className="font-medium text-slate-200">
                    {liveState.message ?? "พร้อมใช้งาน"}
                  </span>
                </div>
                {lastResult ? (
                  <span className="text-[11px] text-slate-400">
                    ล่าสุด: {lastResult.latencyMs} ms · {lastResult.injected ? "วางแล้ว" : "Recovery"}
                  </span>
                ) : null}
              </div>

              {lastResult ? (
                <div className="mt-3 flex items-start justify-between gap-3 rounded-xl bg-slate-950/70 p-3 text-xs">
                  <div className="space-y-1">
                    <p className="text-slate-100">{lastResult.finalText}</p>
                    {lastResult.rawText !== lastResult.finalText ? (
                      <p className="text-[11px] text-slate-500">ดิบ: {lastResult.rawText}</p>
                    ) : null}
                  </div>
                  <button
                    type="button"
                    onClick={() => void copyToClipboard(lastResult.finalText)}
                    className="inline-flex shrink-0 items-center gap-1 rounded-lg border border-slate-700 px-2.5 py-1 text-[11px] text-slate-300 hover:bg-slate-800"
                  >
                    <Copy className="h-3 w-3" />
                    คัดลอก
                  </button>
                </div>
              ) : null}
            </div>

            <section className="space-y-3">
              <div className="flex items-center justify-between">
                <h2 className="text-sm font-semibold uppercase tracking-wider text-slate-400">
                  BYOK API Keys (Groq STT + DeepSeek LLM)
                </h2>
                <span className="inline-flex items-center gap-1 text-xs text-emerald-400">
                  <ShieldCheck className="h-4 w-4" />
                  Zero Telemetry · DPAPI Encrypted
                </span>
              </div>

              <div className="grid grid-cols-1 gap-4">
                <ProviderCard
                  providerId="groq"
                  title="Groq Whisper"
                  roleBadge="STT หลัก (ถอดเสียง)"
                  modelLabel={settings.sttModel}
                  placeholder="gsk_..."
                  configured={findProvider("groq")}
                  onSaveKey={handleSaveKey}
                  onDeleteKey={handleDeleteKey}
                  onTestConnection={testProviderConnection}
                />

                <ProviderCard
                  providerId="deepseek"
                  title="DeepSeek"
                  roleBadge="LLM หลัก (ขัดเกลาไทย-อังกฤษ & แปล)"
                  modelLabel={settings.llmModel}
                  placeholder="sk-..."
                  configured={findProvider("deepseek")}
                  onSaveKey={handleSaveKey}
                  onDeleteKey={handleDeleteKey}
                  onTestConnection={testProviderConnection}
                />
              </div>
            </section>

            <ThaiProfilePanel settings={settings} onChange={handleSettingsChange} />
          </div>
        ) : null}

        {activeTab === "phone" ? <PhoneLinkTab /> : null}
        {activeTab === "snippets" ? <SnippetsPromptsTab /> : null}
        {activeTab === "tools" ? (
          <ToolsOcrTab
            settings={settings}
            onSettingsChange={(next) => void handleSettingsChange(next)}
          />
        ) : null}
        {activeTab === "history" ? <HistoryTab /> : null}
        {activeTab === "glossary" ? <GlossaryTab /> : null}
        {activeTab === "blocklist" ? <BlocklistTab /> : null}
      </div>
    </div>
  );
}
