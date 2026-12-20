# Implementation Plan: Thacti Phase 1 — Windows Desktop Core (Tauri 2 + Rust)

- **อ้างอิง Spec:** [docs/SPEC-phase1-windows.md](../docs/SPEC-phase1-windows.md) (v1.1 — Approved)
- **รายการงานละเอียด (Task List Target):** [tasks/todo.md](todo.md)
- **วันที่วางแผน:** 20 ธันวาคม 2026

## Overview

สร้างแอป Windows Desktop ชื่อ **Thacti** ด้วย **Tauri 2 + Rust + React/TypeScript** โดยยึดแนวทาง **Vertical Slicing** ให้ทุกช่วงส่งมอบฟังก์ชันที่คอมไพล์ ทดสอบ และใช้งานจริงได้ทันที เริ่มจากการติดตั้ง Toolchain ที่ขาดอยู่บนเครื่อง (Rust + MSVC Build Tools + pnpm) ต่อด้วย Foundation (`config-secrets` + Tauri 2 Skeleton), แกนหลัก **Right Ctrl Push-to-Talk → Groq Whisper (`whisper-large-v3-turbo`) → DeepSeek (`deepseek-chat`) → Safe Cursor Injection**, ตามด้วย **Dictation HUD + Post-Dictation Floating Action Pill (`TH ↔ EN`, 4 Thai Registers, Diff/Undo)**, และปิดท้ายด้วย **Quick AI (`Alt+Space`), `Alt+T`, Recovery/History FTS5, และ Production NSIS Build Verification**

## Environment Readiness (ผลการตรวจสอบเครื่องปัจจุบัน)

| เครื่องมือ | สถานะปัจจุบัน | สิ่งที่ต้องทำใน Task 0 |
|---|---|---|
| **Node.js** | พร้อมแล้ว (`v24.22.1`, `npm 11.19.1`, `corepack` มีอยู่) | รัน `corepack enable pnpm` เพื่อเปิดใช้งาน `pnpm` |
| **Git** | พร้อมแล้ว (`2.56.0.windows.4`) | ใช้จัดการ commit แบบ atomic |
| **Winget** | พร้อมแล้ว | ใช้ติดตั้ง Rust และ MSVC Build Tools อัตโนมัติ |
| **Rust (`rustc` / `cargo`)** | **ยังไม่พบในเครื่อง** | ติดตั้งด้วย `winget install -e --id Rustlang.Rustup` |
| **VS C++ Build Tools (MSVC + WinSDK)** | **ยังไม่พบในเครื่อง** | ติดตั้งด้วย `winget install -e --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"` |

## Architecture Decisions

1. **Decoupled STT + LLM Pipeline:** ตั้ง **Groq Whisper (`whisper-large-v3-turbo`)** เป็น Default STT และ **DeepSeek (`deepseek-chat`)** เป็น Default LLM ผ่าน Rust Trait (`SttProvider` & `LlmProvider`) เพื่อให้สลับไป OpenAI-compatible / Gemini / Anthropic / Ollama ได้โดยไม่แก้ Orchestrator
2. **Right Ctrl Push-to-Talk First (`VK_RCONTROL`):** ใช้ `WH_KEYBOARD_LL` ใน Thread เฉพาะของ `win-input-bridge` ที่ตรวจจับเฉพาะ `VK_RCONTROL` กดค้าง = เริ่มอัดเสียง, ปล่อย = หยุดและส่งต่อเข้าท่อ STT→LLM→Inject (กด `Esc` ขณะอัด = ยกเลิกทันที) เพื่อหลีกเลี่ยงการชนกับ `Left Ctrl+C/V` 100%
3. **Pure Rust 16 kHz Mono WAV (Zero Media Feature Pack Dependency):** ส่งไฟล์ WAV 16 kHz Mono (16-bit PCM, ~32 KB/วินาที — พูด 10 วินาที = ~320 KB) ไป Groq Multipart Endpoint โดยตรง ไม่ต้องพึ่ง Windows Media Foundation (`AACMFTEncoder`) จึงทำงานได้บน Windows 10/11 ทุกรุ่นรวม N Editions และลด Latency ของการ Encode เป็น `~0 ms`
4. **Defense-in-Depth Privacy Guard Before Read/Inject:** ทุกการทำงานของ Hook/UIA/Injection ต้องผ่าน `PrivacyGuard::check_foreground()` (`privacy_blocklist` + UIA `CurrentIsPassword`) ก่อนเสมอ และ Clipboard-Restore ต้องติด Windows Privacy Format (`ExcludeClipboardContentFromMonitorProcessing`) ทุกครั้ง
5. **Thai-Safe Word Diff in Frontend:** ใช้ `Intl.Segmenter('th', { granularity: 'word' })` ร่วมกับ `diff` ใน `hud-ui` เพื่อให้การแสดงความต่างบน Action Pill ไม่ตัดคำไทยกลางพยางค์

## Dependency Graph

```text
Task 0: Toolchain Setup (Rust + MSVC + pnpm)
  │
  ▼
Task 1: Tauri 2 + Rust Workspace Scaffold & System Tray
  │
  ▼
Task 2: config-secrets (SQLite WAL + FTS5 + DPAPI Secrets + Settings/Glossary/Blocklist)
  │
  ├──► Task 3: Settings & BYOK Key Management UI (Vertical Slice #1: Save/Test Keys)
  │
  ├──► Task 4: audio-capture (WASAPI Pre-warm + 6-band Meter + Audio Ducking + 16kHz WAV + 15m Recovery)
  │
  ├──► Task 5: byok-ai-router (Groq Whisper STT + DeepSeek LLM + Tinglish/4-Register/TH↔EN Prompts)
  │
  └──► Task 6: win-input-bridge (WH_KEYBOARD_LL Right Ctrl + Privacy Guard + UIA/Clipboard-Restore Injection)
        │
        ▼
      Task 7: End-to-End Voice Orchestrator (Right Ctrl Hold → Groq → DeepSeek → Safe Cursor Insert) [Vertical Slice #2]
        │
        ├──► Task 8: Docked Dictation Island HUD (Waveform, Status, Esc Cancel, Live Mode)
        │
        ├──► Task 9: Post-Dictation Floating Action Pill (4 Thai Registers, TH↔EN, Diff/Undo, Recovery)
        │
        └──► Task 10: Quick AI Overlay (Alt+Space), Instant Translate (Alt+T) & History FTS5
              │
              ▼
            Task 11: Hardening, Thai-EN Golden Regression & Production NSIS Build Verification
```

## Task List (Summary Index — รายละเอียดครบอยู่ใน `tasks/todo.md`)

### Stage A: Foundation & Toolchain (Vertical Slice #1: App Boots + DPAPI BYOK Settings)
- [x] **Task 0:** ติดตั้งและยืนยัน Toolchain (Rustup `rustc 1.100.1`, VS 2022 C++ Build Tools, `pnpm 12.30.1`)
- [x] **Task 1:** ขึ้นโครง Monorepo & Tauri 2 Workspace (`apps/windows-desktop/`) พร้อม System Tray
- [x] **Task 2:** สร้างโมดูล `config-secrets` (SQLite WAL/FTS5, Windows DPAPI, Settings, Glossary, Blocklist)
- [x] **Task 3:** สร้างหน้า Settings UI + BYOK Key Manager & Connection Tester (Groq + DeepSeek)

### Checkpoint 1: Foundation Verified
- [x] `cargo test`, `cargo clippy -- -D warnings`, `pnpm run typecheck`, `pnpm run lint`, `pnpm test -- --run` ผ่านหมด (0 warnings/errors)
- [ ] เปิด Thacti System Tray → หน้า Settings → บันทึก Groq & DeepSeek API Key (เข้ารหัส DPAPI) → กด Test Connection ผ่านจริง *(รอผู้ใช้ลองเปิดทดสอบจริงหากต้องการ)*

### Stage B: Core Engines & Voice-to-Cursor Loop (Vertical Slice #2: Working Push-to-Talk)
- [x] **Task 4:** สร้างโมดูล `audio-capture` (WASAPI pre-warm, 6-band level meter, Audio Ducking, 16 kHz WAV, 15-min Recovery)
- [x] **Task 5:** สร้างโมดูล `byok-ai-router` (Groq Whisper STT + DeepSeek LLM + Tinglish/4-Register/TH↔EN Prompt Engine)
- [x] **Task 6:** สร้างโมดูล `win-input-bridge` (`WH_KEYBOARD_LL` Right Ctrl, Privacy Guard, UIA Selection & Safe 3-Tier Injection)
- [x] **Task 7:** เชื่อม Core Orchestrator ครบวงจร (`Right Ctrl` กดค้างอัด → ปล่อย → Groq → DeepSeek → แทรกเคอร์เซอร์)

### Checkpoint 2: Core Push-to-Talk Verified (High-Risk Milestone)
- [x] ผ่าน 27/27 Rust unit/wiremock tests, `cargo clippy -- -D warnings`, `tsc`, `eslint`, `vitest` (0 warnings/errors)
- [ ] ทดสอบพูดจริงผ่าน `Right Ctrl` ใน Notepad/VS Code/Chrome/LINE และตรวจช่อง `<input type="password">` *(รอผู้ใช้ลองทดสอบจริงหากต้องการ)*

### Stage C: Interactive HUD, Action Pill & Quick AI (Vertical Slice #3: Full Phase 1 UX)
- [x] **Task 8:** สร้าง **Docked Dictation Island HUD** (`hud.html`: 6-band Waveform, Timer, สถานะ Processing/Blocked, No-Focus-Steal)
- [x] **Task 9:** สร้าง **Post-Dictation Floating Action Pill** (`pill.html`: 4 Thai Registers `ครับ`/`ค่ะ-คะ-นะคะ`, `TH ↔ EN`, Thai Word Diff, Undo, 15-min Recovery)
- [x] **Task 10:** สร้าง **Quick AI Overlay (`Alt+Space`)**, **Instant Translate (`Alt+T`)** และหน้า **Voice History FTS5 + Glossary + Blocklist Manager**

### Checkpoint 3: Feature Complete
- [x] ครบทุก User Story (`US-01` ถึง `US-05`) ใน [docs/SPEC-phase1-windows.md](../docs/SPEC-phase1-windows.md) และผ่านทุก Automated Checks (28 Rust tests + 4 Vitest + 0 Clippy/ESLint/TS warnings)

### Stage D: Hardening, Regression & Release Packaging
- [x] **Task 11:** ทำ Thai-EN Golden Regression Suite (`golden_thai_en.rs`), เขียน QA Report (`docs/PHASE1_QA_REPORT.md`), Audit Zero-Telemetry และ Build NSIS Production Installer (**`2.60 MiB`** — เล็กกว่าเป้า `<= 25 MB` เกือบ 10 เท่า!)

### Checkpoint 4: Phase 1 Done
- [x] ผ่าน Automated Success Criteria และ Production NSIS Build (`2.60 MiB`) ครบถ้วน *(รอผู้ใช้ทดสอบ Hands-On 7 แอปด้วยคีย์ Groq + DeepSeek จริงใน [docs/PHASE1_QA_REPORT.md](../docs/PHASE1_QA_REPORT.md))*

## Parallelization Opportunities

- **ทำขนานได้ทันทีหลังจบ Task 2:** Task 4 (`audio-capture`), Task 5 (`byok-ai-router`), และ Task 6 (`win-input-bridge`) มีสัญญา Trait แยกขาดจากกันและไม่แตะไฟล์เดียวกัน สามารถแตกพัฒนาพร้อมกันได้
- **ต้องทำตามลำดับ (Sequential):** Task 0 → Task 1 → Task 2 → Task 7 (Orchestrator) → Task 11 (QA/Build)

## Risks and Mitigations

| ความเสี่ยง (Risk) | ผลกระทบ | แนวทางป้องกัน (Mitigation) |
|---|---|---|
| **ติดตั้ง MSVC C++ Build Tools ใช้เวลา/ต้อง Restart Shell** | สูง (บล็อกการคอมไพล์ Rust) | แยกเป็น Task 0 ชัดเจน พร้อมคำสั่ง `winget` และตรวจ `cargo --version` + `cl.exe` ก่อนเริ่ม Task 1 |
| **`WH_KEYBOARD_LL` ค้างหรือหลุดเมื่อแอปที่โฟกัสเป็น Elevated (Admin)** | กลาง | Windows UIPI บล็อก Hook บนหน้าต่าง Admin เป็นปกติ — แจ้งเตือนบน HUD ชัดเจนว่าหน้าต่างปลายทางเป็น Admin และเก็บข้อความลง Recovery Buffer ให้กดวางเองได้ (ไม่ขอ UAC) |
| **บางแอป (เช่น LINE Desktop / Electron / Windows Terminal) ไม่รองรับ UIA Direct Insert** | สูง | ใช้ 3-Tier Injection โดยตั้ง Atomic Clipboard-Restore Paste + `ExcludeClipboardContentFromMonitorProcessing` เป็นทางหลักสำหรับข้อความไทย/ยาว และสลับเป็น `Ctrl+Shift+V` อัตโนมัติสำหรับ Terminal |
| **DeepSeek ตอบช้าหรือมีคำเกริ่นนำหลุดออกมา** | กลาง | ตั้ง `temperature: 0.15`, เขียน System Prompt แบบ Strict Output-Only + Post-filter ตรวจ Strip Wrapper และมี Unit Test + Golden Regression 15 ประโยคคอยคุม |
| **Audio Ducking ค้างหากแอป Crash ระหว่างอัดเสียง** | กลาง | ใช้ RAII `Drop` guard คืนค่าระดับเสียงเดิมในทุก exit path (รวมถึง `Esc` cancel และ error) |

## Open Questions

- ไม่มี Open Questions ค้างจาก Spec — เหลือเพียงการยืนยันว่าคุณต้องการให้เริ่ม **Task 0 (ติดตั้ง Rustup + MSVC Build Tools + เปิด pnpm ผ่าน corepack)** บนเครื่องนี้ทันทีหลังอนุมัติแผนหรือไม่
