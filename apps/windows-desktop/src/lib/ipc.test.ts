import { describe, expect, it } from "vitest";
import { DEFAULT_SETTINGS, isTauriRuntime } from "./ipc";

describe("Thacti Phase 1 IPC defaults", () => {
  it("matches approved Groq Whisper + DeepSeek + RightControl Push-to-Talk defaults", () => {
    expect(DEFAULT_SETTINGS.sttProvider).toBe("groq");
    expect(DEFAULT_SETTINGS.sttModel).toBe("whisper-large-v3-turbo");
    expect(DEFAULT_SETTINGS.llmProvider).toBe("deepseek");
    expect(DEFAULT_SETTINGS.llmModel).toBe("deepseek-chat");
    expect(DEFAULT_SETTINGS.dictationHotkey).toBe("RightControl");
    expect(DEFAULT_SETTINGS.dictationMode).toBe("push_to_talk");
    expect(DEFAULT_SETTINGS.thaiParticle).toBe("krab");
    expect(DEFAULT_SETTINGS.defaultRegister).toBe("polite");
  });

  it("detects non-Tauri test environment safely", () => {
    expect(isTauriRuntime()).toBe(false);
  });
});
