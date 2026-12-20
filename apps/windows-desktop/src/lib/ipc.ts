import { invoke } from "@tauri-apps/api/core";

export type ThaiParticleProfile = "krab" | "ka" | "none";
export type ThaiRegisterPreset = "casual" | "polite" | "formal" | "concise";
export type DictationMode = "push_to_talk" | "hybrid_tap_or_hold";
export type BlocklistMatchType = "process_name" | "window_title_contains";

export interface AppSettings {
  sttProvider: string;
  sttModel: string;
  llmProvider: string;
  llmModel: string;
  customLlmBaseUrl: string | null;
  dictationHotkey: string;
  dictationMode: DictationMode;
  thaiParticle: ThaiParticleProfile;
  defaultRegister: ThaiRegisterPreset;
  autoInsert: boolean;
  audioDucking: boolean;
  keepEnglishTerms: boolean;
  offlineMode: boolean;
  ollamaBaseUrl: string;
  ollamaModel: string;
  localWhisperBin: string | null;
  localWhisperModel: string | null;
  translationPair: string;
  customTargetLanguage: string;
}

export interface ConfiguredProvider {
  providerId: string;
  keyHint: string;
  updatedAt: number;
}

export interface ConnectionTestResult {
  ok: boolean;
  providerId: string;
  latencyMs: number;
  message: string;
}

export interface StateChangedPayload {
  state: string;
  message: string | null;
}

export interface PillPayload {
  historyId: string;
  rawText: string;
  finalText: string;
  targetApp: string;
  injected: boolean;
  latencyMs: number;
}

export interface QuickAiOpenPayload {
  contextText: string;
  targetApp: string;
}

export interface TransformActionResult {
  text: string;
  latencyMs: number;
}

export interface RecoveryEntry {
  id: string;
  rawTranscript: string;
  finalText: string;
  sourceApp: string | null;
  ageSecs: number;
}

export interface VoiceHistoryEntry {
  id: string;
  createdAt: number;
  sourceApp: string | null;
  sttProvider: string;
  llmProvider: string | null;
  mode: string;
  registerPreset: string | null;
  rawTranscript: string;
  finalText: string;
  injected: boolean;
  latencyMs: number | null;
}

export interface GlossaryTerm {
  id: number;
  term: string;
  spokenHint: string | null;
  category: string;
  enabled: boolean;
  createdAt: number;
}

export interface PrivacyBlocklistEntry {
  id: number;
  matchType: BlocklistMatchType;
  pattern: string;
  enabled: boolean;
  isBuiltin: boolean;
}

export const DEFAULT_SETTINGS: AppSettings = {
  sttProvider: "groq",
  sttModel: "whisper-large-v3-turbo",
  llmProvider: "deepseek",
  llmModel: "deepseek-chat",
  customLlmBaseUrl: null,
  dictationHotkey: "RightControl",
  dictationMode: "push_to_talk",
  thaiParticle: "krab",
  defaultRegister: "polite",
  autoInsert: true,
  audioDucking: true,
  keepEnglishTerms: true,
  offlineMode: false,
  ollamaBaseUrl: "http://localhost:11434/v1",
  ollamaModel: "qwen2.5:7b",
  localWhisperBin: null,
  localWhisperModel: null,
  translationPair: "th_en",
  customTargetLanguage: "จีนตัวย่อ (Simplified Chinese)",
};

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const getSettings = () => invoke<AppSettings>("get_settings");
export const updateSettings = (settings: AppSettings) =>
  invoke<AppSettings>("update_settings", { settings });
export const saveApiKey = (providerId: string, rawKey: string) =>
  invoke<ConfiguredProvider>("save_api_key", { providerId, rawKey });
export const deleteApiKey = (providerId: string) =>
  invoke<boolean>("delete_api_key", { providerId });
export const listConfiguredProviders = () =>
  invoke<ConfiguredProvider[]>("list_configured_providers");
export const testProviderConnection = (providerId: string) =>
  invoke<ConnectionTestResult>("test_provider_connection", { providerId });

export const listRecoveryEntries = () => invoke<RecoveryEntry[]>("list_recovery_entries");
export const searchVoiceHistory = (query: string, limit = 50) =>
  invoke<VoiceHistoryEntry[]>("search_voice_history", { query, limit });

export const listGlossaryTerms = () => invoke<GlossaryTerm[]>("list_glossary_terms");
export const upsertGlossaryTerm = (
  term: string,
  spokenHint: string | null,
  category: string
) => invoke<GlossaryTerm>("upsert_glossary_term", { term, spokenHint, category });
export const deleteGlossaryTerm = (id: number) =>
  invoke<boolean>("delete_glossary_term", { id });

export const listBlocklist = () => invoke<PrivacyBlocklistEntry[]>("list_blocklist");
export const addBlocklistEntry = (matchType: BlocklistMatchType, pattern: string) =>
  invoke<PrivacyBlocklistEntry>("add_blocklist_entry", { matchType, pattern });
export const toggleBlocklistEntry = (id: number, enabled: boolean) =>
  invoke<boolean>("toggle_blocklist_entry", { id, enabled });
export const deleteBlocklistEntry = (id: number) =>
  invoke<boolean>("delete_blocklist_entry", { id });

export const copyToClipboard = (text: string) => invoke<void>("copy_to_clipboard", { text });
export const hideWindow = (label: string) => invoke<void>("hide_window", { label });

export const pillTransformText = (
  inputText: string,
  action: string,
  targetLang?: string
) => invoke<TransformActionResult>("pill_transform_text", { inputText, action, targetLang });
export const pillInsertText = (
  text: string,
  targetApp: string,
  undoPrevious: boolean
) => invoke<void>("pill_insert_text", { text, targetApp, undoPrevious });
export const pillUndoLast = () => invoke<void>("pill_undo_last");

export const quickAiRun = (instruction: string, contextText: string) =>
  invoke<TransformActionResult>("quick_ai_run", { instruction, contextText });
export const quickAiApply = (
  text: string,
  mode: "replace" | "append" | "copy",
  targetApp: string
) => invoke<void>("quick_ai_apply", { text, mode, targetApp });

export interface SnippetEntry {
  id: number;
  trigger: string;
  title: string;
  body: string;
  updatedAt: number;
}

export interface CustomPromptEntry {
  id: string;
  title: string;
  instruction: string;
  updatedAt: number;
}

export interface PairedDeviceEntry {
  deviceId: string;
  deviceName: string;
  pubKeySpkiB64: string;
  pairedAt: number;
  clipboardSyncEnabled: boolean;
}

export interface PairingQrBundle {
  pairingUri: string;
  qrSvg: string;
  lanIp: string;
  tailscaleIp: string | null;
  port: number;
  expiresAt: number;
}

export const listSnippets = () => invoke<SnippetEntry[]>("list_snippets");
export const upsertSnippet = (trigger: string, title: string, body: string) =>
  invoke<SnippetEntry>("upsert_snippet", { trigger, title, body });
export const deleteSnippet = (id: number) => invoke<boolean>("delete_snippet", { id });
export const expandAndCopySnippet = (body: string) =>
  invoke<string>("expand_and_copy_snippet", { body });

export const listCustomPrompts = () => invoke<CustomPromptEntry[]>("list_custom_prompts");
export const upsertCustomPrompt = (
  id: string | null,
  title: string,
  instruction: string
) => invoke<CustomPromptEntry>("upsert_custom_prompt", { id, title, instruction });
export const deleteCustomPrompt = (id: string) =>
  invoke<boolean>("delete_custom_prompt", { id });

export const bridgeCreatePairingQr = () =>
  invoke<PairingQrBundle>("bridge_create_pairing_qr");
export const listPairedDevices = () => invoke<PairedDeviceEntry[]>("list_paired_devices");
export const listConnectedDeviceIds = () => invoke<string[]>("list_connected_device_ids");
export const setDeviceClipboardSync = (deviceId: string, enabled: boolean) =>
  invoke<boolean>("set_device_clipboard_sync", { deviceId, enabled });
export const deletePairedDevice = (deviceId: string) =>
  invoke<boolean>("delete_paired_device", { deviceId });
export const bridgeSendClipboard = (text: string) =>
  invoke<number>("bridge_send_clipboard", { text });
export const bridgeSyncPrompts = () => invoke<number>("bridge_sync_prompts");

export interface ScreenAnalysisResult {
  ocrText: string;
  qrCodes: string[];
  width: number;
  height: number;
}

export interface LocalActionEntry {
  id: string;
  name: string;
  webhookUrl: string;
  method: string;
  bodyTemplate: string;
  updatedAt: number;
}

export const captureScreenOcrAndQr = () =>
  invoke<ScreenAnalysisResult>("capture_screen_ocr_and_qr");
export const listLocalActions = () => invoke<LocalActionEntry[]>("list_local_actions");
export const upsertLocalAction = (
  id: string | null,
  name: string,
  webhookUrl: string,
  method: string,
  bodyTemplate: string
) =>
  invoke<LocalActionEntry>("upsert_local_action", {
    id,
    name,
    webhookUrl,
    method,
    bodyTemplate,
  });
export const deleteLocalAction = (id: string) =>
  invoke<boolean>("delete_local_action", { id });
export const runLocalWebhookAction = (
  webhookUrl: string,
  method: string,
  bodyTemplate: string,
  inputText: string
) =>
  invoke<string>("run_local_webhook_action", {
    webhookUrl,
    method,
    bodyTemplate,
    inputText,
  });
