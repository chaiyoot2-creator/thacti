# Spec & PRD — Phase 1: Windows Desktop Core (Tauri 2 + Rust Thai/EN Voice & BYOK Engine)

- **รหัสเอกสาร:** `SPEC-phase1-windows` (v1.1 — Approved)
- **วันที่จัดทำ:** 19–20 ธันวาคม 2026
- **อ้างอิงพื้นฐาน:** [ACTI_ANALYSIS_AND_PERSONAL_APP_BLUEPRINT.md](../ACTI_ANALYSIS_AND_PERSONAL_APP_BLUEPRINT.md)
- **สถานะ:** `APPROVED` — อนุมัติแล้วเมื่อ 20 ธ.ค. 2026 พร้อมเข้าสู่ขั้น `PLAN` (`tasks/plan.md` & `tasks/todo.md`)
- **ชื่อโปรเจกต์:** **Thacti** *(Personal Thai-First Agentic Voice & Text Assistant)*

---

## 0. สมมติฐานหลักที่ต้องยืนยันก่อนลงมือ (Explicit Assumptions)

> โปรดตรวจสอบข้อสมมติฐานต่อไปนี้ หากข้อใดไม่ตรงความต้องการแจ้งปรับแก้ได้ทันทีก่อนเริ่มวางแผนโค้ด:

1. **แยกช่องทาง LLM กับ STT ออกจากกันอย่างอิสระ (สำคัญมากสำหรับ DeepSeek):**
   - **DeepSeek API (`https://api.deepseek.com/v1/chat/completions`)** เป็น **Text LLM เท่านั้น (ยังไม่มี Audio Speech-to-Text Endpoint ทางการ)** ดังนั้น Phase 1 จะตั้ง **`deepseek-chat` เป็น LLM หลัก (Primary Default)** สำหรับขัดเกลาคำพูด, Tinglish, ปรับระดับภาษาไทย, แปล `TH ↔ EN`, และ Quick AI
   - ส่วน **STT (ถอดเสียงพูดเป็นข้อความดิบ)** จะออกแบบเป็น **Pluggable STT Adapter** ที่เลือกสลับได้ 3 ทาง:
     1. **Groq Whisper (`whisper-large-v3-turbo`)** — *แนะนำเป็นค่าเริ่มต้นคู่กับ DeepSeek* (OpenAI-compatible `/audio/transcriptions`, ความเร็ว `< 500 ms`, ราคา ~\$0.04/ชม. และมี Free Tier)
     2. **OpenAI-Compatible STT / Gemini Audio** (เช่น OpenAI `gpt-4o-mini-transcribe` หรือ `gemini-2.5-flash` audio input)
     3. **Local `whisper.cpp` Sidecar (Optional Mode)** — สำหรับกรณีต้องการใช้ **DeepSeek API Key เพียงคีย์เดียว** โดยถอดเสียงในเครื่องแล้วส่งข้อความดิบให้ DeepSeek ขัดเกลา
2. **เป้าหมายระบบปฏิบัติการ Phase 1:** **Windows 10 (1903+) และ Windows 11 (x64)** ที่มี WebView2 Runtime (ติดตั้งมาใน Windows 11 และอัปเดตมาตรฐานของ Windows 10) โดย**ไม่พึ่งพา Windows Media Feature Pack** (ใช้งานได้บน Windows N Editions ด้วย)
3. **โครงสร้างคลังโค้ดเตรียมรองรับ Phase 2–4:** สร้างในรูปแบบ Monorepo ตั้งแต่ต้น (`apps/windows-desktop/` แยกจาก `apps/android/` และ `packages/sync-protocol/` ในอนาคต) เพื่อให้แชร์ Schema/Protocol ได้โดยไม่ต้องรื้อโครงสร้าง
4. **ไม่เก็บไฟล์เสียงถาวรและ Zero Telemetry:** บันทึกเสียงใน RAM เท่านั้น ส่งตรงแบบ HTTPS ไปยังผู้ให้บริการ BYOK ที่ผู้ใช้เลือก แล้วล้างบัฟเฟอร์เสียงทันทีหลังถอดความเสร็จ เก็บเฉพาะประวัติข้อความและ Recovery Buffer 15 นาทีใน SQLite ภายในเครื่อง

---

## 1. เป้าหมายและขอบเขตผลิตภัณฑ์ (Objective & PRD)

### 1.1 ปัญหาและเป้าหมาย (Problem & Vision)
จากการวิเคราะห์ Acti ต้นฉบับ (`v1.0.1.33` บน Windows) พบข้อจำกัดสำคัญสำหรับผู้ใช้ชาวไทย: ขนาดติดตั้งบวมถึง 444 MB (Electron + Rust), บังคับจ่าย \$94.99/ปี แบบจำกัด 1,000 เครดิต/เดือนโดยไม่ให้ใช้ BYOK, ไม่มีโหมดปรับระดับภาษาไทยและคำทับศัพท์ไทย-อังกฤษ (Tinglish), ไม่มี Per-App Privacy Blocklist, ส่ง Telemetry กลับเซิร์ฟเวอร์โดยปิดไม่ได้, และพึ่งพา `AACMFTEncoder` ของ Windows Media Foundation

**Phase 1** มีเป้าหมายเพื่อสร้าง **Windows Desktop Core น้ำหนักเบา (`< 25 MB`)** ด้วย **Tauri 2 + Rust** ที่มอบประสบการณ์สั่งงานด้วยเสียงและการปรับแต่งข้อความ **ภาษาไทย + อังกฤษ** ที่เร็ว แม่นยำ เป็นส่วนตัว 100% และทำงานได้ในทุกช่องพิมพ์ของ Windows (Chrome, LINE Desktop, Slack, VS Code, MS Word, Windows Terminal)

### 1.2 เรื่องราวผู้ใช้หลัก (Core User Stories)

| รหัส | ผู้ใช้ต้องการ (User Story) | พฤติกรรมที่คาดหวัง |
|---|---|---|
| **US-01** | กดปุ่มเดียวเพื่อพูดไทยปนอังกฤษ ("Tinglish") แล้วข้อความโผล่ที่เคอร์เซอร์ทันที | กดค้าง **`Right Ctrl`** (`VK_RCONTROL`) เพื่อบันทึกเสียง แล้วปล่อยปุ่มเพื่อถอดเสียงผ่าน **Groq Whisper (`whisper-large-v3-turbo`)**, ขัดเกลาผ่าน **DeepSeek (`deepseek-chat`)** คงคำศัพท์อังกฤษเป็นละติน (เช่น *"ช่วย deploy production เย็นนี้ครับ"*) และแทรกลงช่องพิมพ์ทันทีโดย**ไม่กด Enter เอง** (กด `Esc` ขณะอัดเพื่อยกเลิก; มีตัวเลือกเปิดโหมด Tap-to-Toggle เพิ่มได้ใน Settings) |
| **US-02** | สลับระดับภาษาไทยหรือแปล `TH ↔ EN` ทันทีหลังพูดหรือจากข้อความที่คลุมไว้ | แสดง **Post-Dictation Floating Action Pill** (หรือกด **`Alt+T`** บนข้อความที่คลุม): แปลอัตโนมัติสองทาง (`ไทย → อังกฤษ` / `อังกฤษ → ไทย`), สลับ 4 ระดับภาษาไทย (**แชทกันเอง / สุภาพทำงาน / ทางการ-อีเมล / กระชับ Bullet**) พร้อมเลือกคำลงท้าย **`ครับ`** หรือ **`ค่ะ/คะ/นะคะ`** ตามโปรไฟล์ผู้ใช้, และกดดู **Diff / Undo** ได้ใน 1 คลิก |
| **US-03** | เรียก Quick AI จากทุกหน้าต่างพร้อมบริบทข้อความที่คลุมอยู่ | กด **`Alt+Space`** เปิดแถบสั่งงานลอย ดึงข้อความที่เลือกอยู่ผ่าน UIA (หรือ Fallback Ctrl+C แบบคืนคลิปบอร์ดเดิม) พิมพ์หรือพูดคำสั่งให้ DeepSeek จัดการ แล้วเลือกว่าจะ **Replace / Append / Copy** |
| **US-04** | กู้คืนข้อความได้แม้ลืมคลิกโฟกัสช่องพิมพ์ก่อนพูด | ระบบเก็บ **15-Minute Missed-Field Recovery Buffer** และประวัติเสียง Local (สูงสุด 200 รายการ ค้นหาด้วย FTS5) หากไม่มีช่องพิมพ์โฟกัส จะแจ้งเตือนบน Action Pill ให้กดวางหรือคัดลอกได้ทันที |
| **US-05** | มั่นใจว่าจะไม่มีข้อมูลหลุดในช่องรหัสผ่านหรือแอปความลับ | ระบบตรวจจับ UIA `CurrentIsPassword` + รายชื่อ **Per-App / Window-Title Blocklist** (เช่น 1Password, KeePass, Bitwarden, แท็บธนาคาร) เพื่อระงับการอ่านบริบท/การแทรกข้อความโดยอัตโนมัติ และ API Key ถูกเข้ารหัสด้วย **Windows DPAPI** |

### 1.3 ขอบเขตการทำงาน (Phase 1 In-Scope vs Out-of-Scope)

| อยู่ในขอบเขต Phase 1 (In-Scope) | นอกขอบเขต Phase 1 (ยกไป Phase 2–4) |
|---|---|
| - แอป Windows Tauri 2 + Rust (System Tray + Multi-window HUD)<br>- Push-to-Talk Dictation Key (**`Right Ctrl` กดค้างบันทึก → ปล่อยวางข้อความ**, ปรับปุ่ม/โหมด Tap-to-Toggle ได้) + `Alt+Space` + `Alt+T`<br>- WASAPI Pre-warmed Capture + Audio Ducking + Pure Rust WAV/Opus<br>- Decoupled BYOK Router (**Groq Whisper `whisper-large-v3-turbo` Default STT + DeepSeek `deepseek-chat` Default LLM** + OpenAI-compatible/Gemini/Anthropic adapters)<br>- Thai-EN Tinglish Prompt Engine + 4 Thai Register Presets (`ครับ`/`ค่ะ`) + Auto `TH ↔ EN` + Personal Glossary (คำเฉพาะส่วนตัว)<br>- Post-Dictation Floating Action Pill (Insert, Polish, TH↔EN, 4 Registers, Diff/Undo) + 15-min Recovery Buffer<br>- Safe Injection (UIA / `SendInput` UTF-16 / Clipboard-Restore Paste) + Password & Per-App Blocklist<br>- Local SQLite (`rusqlite` + FTS5) + Windows DPAPI Secret Store | - แอป Android & Floating Bubble *(Phase 2)*<br>- Cross-Device QR Pairing, mDNS/Tailscale E2EE Sync, Phone Mic *(Phase 3)*<br>- Full Clipboard History Tray (`Alt+V`) & Dual-Script Text Expansion Snippets (`;keyword`) *(Phase 3)*<br>- Screen Region Capture, Markup, WinRT OCR / Vision-LLM Fallback *(Phase 4)*<br>- Local MCP Client, CLI/Webhook Runners & Ollama Offline LLM *(Phase 4 — ยกเว้น OpenAI-compatible custom base URL ซึ่งใช้ได้ทันทีใน Phase 1!)* |

---

## 2. Capability Map (Phase 0 Decomposition)

Phase 1 แบ่งออกเป็น **5 โมดูลอิสระ** ที่ทดสอบแยกกันได้ชัดเจนและไม่มีวงจรพึ่งพากัน (Acyclic DAG):

| Module ID | หน้าที่ความรับผิดชอบ (Responsibility) | พึ่งพาโมดูล (Depends on) |
|---|---|---|
| `config-secrets` | จัดเก็บฐานข้อมูล Local SQLite (`rusqlite` + FTS5), เข้ารหัส/ถอดรหัส BYOK API Key ด้วย Windows DPAPI, จัดการ Settings, โปรไฟล์คำลงท้ายไทย, Personal Glossary, ประวัติเสียง, และ Per-App Privacy Blocklist | `—` |
| `audio-capture` | จับเสียงไมโครโฟนผ่าน WASAPI (Pre-warmed stream), หรี่เสียงสื่อระบบ (Audio Ducking), คำนวณระดับเสียง 6-band สำหรับแอนิเมชัน HUD, เข้ารหัสเสียง Pure Rust (16 kHz Mono WAV/FLAC/Opus), และจัดการ 15-min Recovery Buffer | `config-secrets` |
| `byok-ai-router` | จัดการท่อ STT (Groq / OpenAI-compatible `/audio/transcriptions`, Gemini Audio, Optional `whisper.cpp` sidecar) และท่อ LLM (**DeepSeek Primary** `deepseek-chat` + OpenAI-compatible / Gemini / Anthropic), พร้อม Thai-EN Tinglish & 4-Register Prompt Engine, Auto `TH ↔ EN`, Streaming/Cancellation และ Retry | `config-secrets` |
| `win-input-bridge` | ดักคีย์ลัดระดับระบบ (`WH_KEYBOARD_LL` Hybrid Tap/Hold + `Esc`), อ่านบริบทหน้าต่างและข้อความที่คลุมผ่าน Windows UIA (+ Ctrl+C Clipboard-Restore fallback), แทรกข้อความอย่างปลอดภัย (UIA / `SendInput` UTF-16 / Clipboard-Restore Paste, ห้ามกด Enter), และบังคับใช้ Password + Per-App Privacy Guard | `config-secrets` |
| `hud-ui` | หน้าต่าง Tauri 2 React/Vite/Tailwind ทั้ง 4 ตัว: System Tray Menu, Docked Dictation Island HUD, Post-Dictation Floating Action Pill (รวม Diff/Undo & Thai Register Switcher), Quick AI Overlay (`Alt+Space`), และ Settings / BYOK Connection Tester | `config-secrets`, `audio-capture`, `byok-ai-router`, `win-input-bridge` |

**ลำดับการพัฒนา (Build Order):**
```text
config-secrets ──► [ audio-capture || byok-ai-router || win-input-bridge ] ──► hud-ui
```

---

## 3. Tech Stack & Target Footprint

| เลเยอร์ | เทคโนโลยี & เวอร์ชันเป้าหมาย | บทบาทและเหตุผล |
|---|---|---|
| **App Framework** | **Tauri `2.x`** (`tauri`, `tauri-plugin-autostart`, `tauri-plugin-single-instance`, `tauri-plugin-global-shortcut` เฉพาะคีย์ผสม) | ใช้ WebView2 ของระบบ ลดขนาดติดตั้งเหลือ **`~15–25 MB`** (เล็กกว่า Acti ~18 เท่า) และกิน Idle RAM `< 60 MB` |
| **Rust Core** | **Rust `1.85+` (Edition 2024)**, `tokio 1.x`, `serde 1.x`, `thiserror 2.x`, `tracing 0.1` | คุม Low-level Windows API, Audio, Crypto และ Async HTTP ได้ตรงและปลอดภัยจาก Memory bug |
| **Windows Native APIs** | **`windows 0.58+`** (`Win32_UI_WindowsAndMessaging`, `Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_Accessibility`, `Win32_Security_Cryptography`, `Win32_Media_Audio`, `Win32_System_DataExchange`) | ทำ `WH_KEYBOARD_LL`, UIA (`IUIAutomation`), `SendInput` UTF-16, WASAPI Audio Ducking, DPAPI (`CryptProtectData`), และ Clipboard Privacy Markers |
| **Audio Encoding** | **`cpal 0.15` / `wasapi 0.16`** + **`hound 3.5`** (16 kHz Mono PCM WAV) + **`audiopus` / `flacenc` (Pure Rust)** | ไม่พึ่ง Windows Media Feature Pack (`AACMFTEncoder`); WAV/FLAC 16 kHz Mono สำหรับพูด 10 วินาทีมีขนาดเพียง ~150–320 KB ส่งเข้า Groq/OpenAI ได้ทันทีโดยไม่ต้องแปลงซ้ำ |
| **HTTP & Streaming** | **`reqwest 0.12`** (`rustls-tls`, `multipart`, `stream`, `json`) + `eventsource-stream 0.2` | เรียก DeepSeek SSE Stream และ Groq/OpenAI Multipart Upload แบบ HTTPS ล้วนด้วย `rustls` |
| **Local Storage** | **`rusqlite 0.32`** (`bundled`, `fts5`) | เก็บประวัติเสียง, Glossary, Custom Prompts และ Settings แบบ Local-first ค้นหาเร็วระดับมิลลิวินาที |
| **Frontend UI** | **React `19` + TypeScript `5.8` + Vite `6` + Tailwind CSS `4`** + `lucide-react` + `diff` (สำหรับ Diff Preview) | สร้าง HUD โปร่งใสไร้กรอบ, Action Pill และหน้า Settings ที่ตอบสนองไวและดูแลง่าย |

---

## 4. Commands (Executable Development & Verification Commands)

> คำสั่งทั้งหมดรันบน Windows PowerShell ในโฟลเดอร์ `apps/windows-desktop/`

```powershell
# ติดตั้ง Dependencies ฝั่ง Frontend
pnpm install --frozen-lockfile

# รันโหมดพัฒนา (Hot Reload ทั้ง Vite + Tauri Rust)
pnpm tauri dev

# ตรวจสอบ TypeScript + Lint ฝั่ง Frontend
pnpm run typecheck          # tsc --noEmit
pnpm run lint               # eslint src/ --max-warnings=0

# ตรวจสอบรูปแบบและ Static Analysis ฝั่ง Rust
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --workspace --all-targets -- -D warnings

# รัน Unit & Integration Tests ทั้งหมด
cargo test --manifest-path src-tauri/Cargo.toml --workspace
pnpm test -- --run          # Vitest

# Build ตัวติดตั้ง Production (NSIS .exe / MSI)
pnpm tauri build --bundles nsis
```

---

## 5. Project Structure

```text
f:\Projects\Acti clone\
├── docs/
│   └── SPEC-phase1-windows.md          # เอกสาร Spec/PRD ฉบับนี้
├── tasks/                              # (สร้างใน Phase PLAN หลังจากอนุมัติ Spec)
│   ├── plan.md
│   └── todo.md
└── apps/
    └── windows-desktop/                # Phase 1: Windows Tauri 2 App
        ├── package.json
        ├── vite.config.ts
        ├── tsconfig.json
        ├── index.html                  # Entry: Settings / Dashboard
        ├── hud.html                    # Entry: Dictation Island HUD (Always-on-top, frameless)
        ├── pill.html                   # Entry: Post-Dictation Floating Action Pill
        ├── quick-ai.html               # Entry: Alt+Space Quick AI Overlay
        ├── src/                        # React + TypeScript Frontend (hud-ui)
        │   ├── windows/
        │   │   ├── settings/           # BYOK keys, Thai register profile, Glossary, Blocklist, History
        │   │   ├── hud/                # Waveform 6-band, Recording timer, Live mode/lang toggle
        │   │   ├── pill/               # Insert / Polish / TH↔EN / 4 Registers / Diff & Undo
        │   │   └── quick-ai/           # Context chip + Prompt input + Streaming preview
        │   ├── lib/
        │   │   ├── ipc.ts              # Typed Tauri invoke() & listen() wrappers
        │   │   └── diff.ts             # Word/grapheme diff helper (Thai-safe Intl.Segmenter)
        │   └── stores/                 # Zustand / lightweight reactive UI state
        └── src-tauri/                  # Rust Workspace (Core Modules)
            ├── Cargo.toml              # Workspace root
            ├── tauri.conf.json         # Multi-window config, CSP, Tray, Bundle
            ├── src/                    # Tauri app glue, IPC commands, AppState coordinator
            │   ├── main.rs
            │   ├── lib.rs
            │   ├── commands.rs         # #[tauri::command] handlers
            │   ├── state.rs            # Orchestrator state machine (Idle/Recording/Processing/Pill)
            │   └── tray.rs             # System tray menu & pause toggle
            └── crates/
                ├── config-secrets/     # Module 1: SQLite DDL, DPAPI wrapper, Settings, Glossary
                ├── audio-capture/      # Module 2: WASAPI pre-warm, Ducking, WAV/Opus, Recovery ring
                ├── byok-ai-router/     # Module 3: STT + LLM traits, DeepSeek/Groq/OpenAI/Gemini/Whisper
                └── win-input-bridge/   # Module 4: WH_KEYBOARD_LL, UIA, SendInput, Clipboard-Restore, Guard
```

---

## 6. Module Contracts, Data Schema & UX State Machine

### 6.1 สถานะการทำงานของระบบหลัก (Core Orchestrator State Machine)

```mermaid
stateDiagram-v2
    [*] --> Idle

    Idle --> Recording : "กดค้าง Right Ctrl (Hold-to-Record)"
    Idle --> QuickAI : "Alt+Space (แนบ Selection ผ่าน UIA)"
    Idle --> Processing : "Alt+T (แปล TH<->EN ข้อความที่คลุมทันที)"

    Recording --> Idle : "กด Esc (ยกเลิก & คืนเสียงสื่อ)"
    Recording --> Transcribing : "ปล่อยปุ่ม Right Ctrl (Release-to-Insert)"

    Transcribing --> Processing : "ได้ Raw Transcript จาก STT"
    Transcribing --> ErrorToast : "STT ล้มเหลว / Timeout"

    Processing --> Injecting : "Auto-Insert เปิดอยู่ & มีช่องพิมพ์ที่ปลอดภัย"
    Processing --> ActionPill : "Auto-Insert ปิด หรือ ไม่มีช่องพิมพ์โฟกัส (Saved to Recovery)"
    Processing --> ErrorToast : "LLM ล้มเหลว (ยังเก็บ Raw Transcript ใน Recovery)"

    Injecting --> ActionPill : "แทรกสำเร็จ (แสดง Pill ย่อ 6 วิ สำหรับ Undo/ปรับระดับภาษา/แปล)"
    ActionPill --> Processing : "ผู้ใช้คลิก Polish / TH<->EN / เปลี่ยนระดับภาษาไทย"
    ActionPill --> Idle : "คลิก Insert / Undo / หมดเวลา / กด Esc"

    QuickAI --> Injecting : "ผู้ใช้เลือก Replace หรือ Append"
    QuickAI --> Idle : "กด Esc หรือ Copy"
    ErrorToast --> Idle : "ปิดอัตโนมัติ (มีปุ่ม Retry / Copy Raw)"
```

### 6.2 โครงสร้างฐานข้อมูล Local SQLite (`config-secrets`)

ไฟล์ฐานข้อมูลเก็บที่ `%LOCALAPPDATA%\Thacti\thacti.db` (เปิด `PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;`):

```sql
-- 1. การตั้งค่าแอป (Key-Value JSON) — ไม่เก็บ API Key ในตารางนี้
CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

-- 2. ความลับที่เข้ารหัสด้วย Windows DPAPI (CryptProtectData -> BLOB)
CREATE TABLE encrypted_secrets (
    provider_id TEXT PRIMARY KEY,      -- e.g. 'deepseek', 'groq', 'openai', 'gemini', 'anthropic', 'custom_llm'
    dpapi_blob BLOB NOT NULL,          -- เข้ารหัสผูกกับบัญชี Windows ของผู้ใช้เท่านั้น
    key_hint TEXT NOT NULL,            -- แสดงเฉพาะ 4 ตัวท้าย เช่น "sk-...a9f2"
    updated_at INTEGER NOT NULL
);

-- 3. พจนานุกรมคำเฉพาะส่วนตัว (ฉีดเข้า STT prompt และ LLM system prompt)
CREATE TABLE glossary_terms (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    term TEXT NOT NULL UNIQUE,         -- เช่น "Tauri", "K PLUS", "Antigravity", "คุณสมชาย"
    spoken_hint TEXT,                  -- คำที่เสียงมักถอดเพี้ยน เช่น "ทอรี, เคพลัส"
    category TEXT NOT NULL DEFAULT 'general', -- 'tech', 'brand', 'person', 'thai_slang'
    enabled INTEGER NOT NULL DEFAULT 1,
    created_at INTEGER NOT NULL
);

-- 4. รายชื่อแอปและหน้าต่างต้องห้าม (Per-App Privacy Blocklist)
CREATE TABLE privacy_blocklist (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    match_type TEXT NOT NULL CHECK(match_type IN ('process_name', 'window_title_contains')),
    pattern TEXT NOT NULL UNIQUE,      -- เช่น "1password.exe", "keepassxc.exe", "bitwarden.exe", "K-Cyber"
    enabled INTEGER NOT NULL DEFAULT 1,
    is_builtin INTEGER NOT NULL DEFAULT 0
);

-- 5. ประวัติเสียงและ 15-Minute Recovery Buffer (เก็บเฉพาะข้อความ ไม่เก็บไฟล์เสียง)
CREATE TABLE voice_history (
    id TEXT PRIMARY KEY,               -- UUID v7
    created_at INTEGER NOT NULL,
    source_app TEXT,                   -- ชื่อโปรเซส เช่น "LINE.exe", "Code.exe"
    stt_provider TEXT NOT NULL,
    llm_provider TEXT,
    mode TEXT NOT NULL,                -- 'dictation', 'translate', 'register_change', 'quick_ai'
    register_preset TEXT,              -- 'casual', 'polite', 'formal', 'concise'
    raw_transcript TEXT NOT NULL,
    final_text TEXT NOT NULL,
    injected INTEGER NOT NULL DEFAULT 0, -- 0 = อยู่ใน Recovery (ยังไม่ได้แทรก)
    latency_ms INTEGER
);

CREATE VIRTUAL TABLE voice_history_fts USING fts5(
    raw_transcript, final_text, source_app,
    content='voice_history', content_rowid='rowid'
);
```

### 6.3 สัญญาการเชื่อมต่อระหว่างโมดูล (Rust Traits & Tauri IPC)

**1. `byok-ai-router` Core Traits (Decoupled STT & LLM):**
- `SttProvider::transcribe(audio: EncodedAudio, opts: SttOptions, cancel: CancellationToken) -> Result<SttResult, RouterError>`
  - รองรับ `GroqWhisperProvider` (`https://api.groq.com/openai/v1/audio/transcriptions`, default `whisper-large-v3-turbo`), `OpenAiCompatibleSttProvider`, `GeminiAudioSttProvider`, และ `LocalWhisperSidecarProvider` (เรียก `whisper-cli.exe` แบบ optional)
- `LlmProvider::transform(req: LlmTransformRequest, cancel: CancellationToken) -> Result<LlmResult, RouterError>` และ `transform_stream(...)`
  - **Default Primary:** `DeepSeekProvider` (`https://api.deepseek.com/v1/chat/completions`, default model `deepseek-chat`, `temperature: 0.2`, `max_tokens: 2048`)
  - รองรับ `OpenAiCompatibleLlmProvider` (ใส่ `base_url` + `model` เองได้สำหรับ OpenRouter / OpenAI / Ollama `http://localhost:11434/v1`), `GeminiLlmProvider`, `AnthropicLlmProvider`

**2. `win-input-bridge` Safe Injection & Guard Contract:**
- **ลำดับการป้องกัน (Privacy Guard Pipeline) ก่อนอ่านหรือแทรกข้อความทุกครั้ง:**
  1. ตรวจ `GetForegroundWindow()` → ดึง `process_name` + `window_title` เทียบกับ `privacy_blocklist` (หากตรง → คืน `BlockedReason::AppBlocklisted` และหยุดทันที)
  2. ตรวจ UIA Focused Element: หาก `UIA_IsPasswordPropertyId == true` → คืน `BlockedReason::PasswordField` และหยุดทันที (ห้ามทั้งอ่านและแทรกข้อความ)
- **ลำดับการแทรกข้อความ (Safe 3-Tier Injection):**
  1. **Tier 1 (UIA Direct):** หาก Element รองรับ `ValuePattern` หรือ Edit control มาตรฐานที่ไม่ใช่ Terminal/Browser ซับซ้อน
  2. **Tier 2 (`SendInput` UTF-16 `KEYEVENTF_UNICODE`):** สำหรับข้อความสั้น (`<= 60` chars) ที่ไม่มีขึ้นบรรทัดใหม่ในแอปทั่วไป
  3. **Tier 3 (Atomic Clipboard-Restore Paste — Default สำหรับข้อความยาว / Thai Unicode / Terminal / Electron):**
     - Snapshot คลิปบอร์ดเดิม (Text/HTML/Image) → วางข้อความพร้อมติด Format `ExcludeClipboardContentFromMonitorProcessing` เพื่อไม่ให้กวน Windows Clipboard History (`Win+V`) → ส่ง `Ctrl+V` (หรือ `Ctrl+Shift+V` เมื่อตรวจพบ `WindowsTerminal.exe` / `wt.exe` / `cmd.exe`) → รอ `120 ms` → คืนค่าคลิปบอร์ดเดิมอย่างเงียบเชียบ
  - **กฎเหล็ก:** ห้ามสังเคราะห์ปุ่ม `Enter` (`VK_RETURN`) ต่อท้ายข้อความโดยอัตโนมัติเด็ดขาด

**3. Tauri IPC Commands (`commands.rs`):**
- `save_api_key(provider_id, raw_key)` / `delete_api_key(provider_id)` / `list_configured_providers()` *(ห้ามคืนค่า Raw Key กลับไปยัง Frontend เด็ดขาด — คืนได้เฉพาะ `key_hint` เช่น `sk-...4a9f`)*
- `test_provider_connection(provider_id, slot: "stt" | "llm")` — ทดสอบ API Key พร้อมคืน Latency (ms) และข้อความผิดพลาดที่อ่านเข้าใจง่าย
- `update_settings(patch)` / `get_settings()`
- `crud_glossary(...)` / `crud_blocklist(...)` / `search_voice_history(query, limit)`
- `pill_apply_action(history_id, action: Insert | Undo | Polish | TranslateAuto | SetRegister(preset) | Copy)`
- `quick_ai_run(prompt, context_text, mode: Replace | Append | Copy)`

**4. Tauri Events (Backend → Frontend):**
- `thacti://state-changed` (`Idle | Recording | Transcribing | Processing | PillReady | Blocked | Error`)
- `thacti://audio-levels` (`[f32; 6]` ส่งที่ 30 Hz เฉพาะขณะ `Recording` สำหรับกราฟคลื่นบน HUD)
- `thacti://pill-payload` (`{ history_id, raw_text, final_text, detected_lang, active_register, target_app, can_inject }`)
- `thacti://quick-ai-chunk` (SSE token stream สำหรับหน้าต่าง `Alt+Space`)

### 6.4 ข้อกำหนด Thai-English Prompt Engine (DeepSeek Optimized)

ทุกคำร้องขอไปยัง `deepseek-chat` ใช้ **Fidelity-Constrained Prompt Architecture** (ส่งผลลัพธ์เป็นข้อความพร้อมวางเท่านั้น ห้ามมีคำเกริ่นนำเช่น *"นี่คือข้อความที่ปรับปรุงแล้ว:"*):

1. **โหมด `tinglish_dictation` (ค่าเริ่มต้นสำหรับการพูด):**
   - คงความหมาย ตัวเลข วันที่ และชื่อเฉพาะ 100% (ห้ามแต่งเนื้อหาเพิ่ม)
   - **Self-Correction Handling:** หากผู้พูดแก้คำกลางประโยค (เช่น *"นัดวันอังคาร เอ้ยไม่ใช่วันพุธบ่ายสอง"*) ให้คงเฉพาะเจตนาสุดท้าย (*"นัดวันพุธบ่ายสอง"*)
   - **Tinglish Preservation:** คงคำศัพท์เทคนิค/ธุรกิจ/แบรนด์ภาษาอังกฤษเป็นตัวอักษรละตินตามบริบท (เช่น *"ช่วยเช็ก PR กับ deploy staging ให้หน่อย"*) ไม่แปลเป็นไทยแข็ง ๆ และไม่ทับศัพท์ไทย
   - **Thai Spacing & Cleanup:** ตัดคำฟุ่มเฟือย (*เอ่อ, อ่า, แบบว่า, คือแบบ*), จัดวรรคตอนไทยให้ถูกธรรมชาติ (ไม่ใส่เว้นวรรคพร่ำเพรื่อแบบอังกฤษ, ไม่ใส่จุด `.` ท้ายประโยคภาษาไทยล้วน)
   - **Glossary Injection:** แนบคำจากตาราง `glossary_terms` ที่เปิดใช้งาน (สูงสุด 50 คำ) ลงในบล็อก `<glossary>` เพื่อแก้คำที่ STT ถอดเพี้ยน
2. **โหมด `thai_register` (4 Presets + โปรไฟล์คำลงท้าย `ครับ` / `ค่ะ-คะ-นะคะ` / `ไม่เติมคำลงท้าย`):**
   - `casual` (แชทกันเอง LINE/เพื่อน): กระชับ เป็นธรรมชาติ ไม่ใช้คำราชาศัพท์หรือคำทางการเกินจริง
   - `polite` (สุภาพทำงาน): สุภาพ นุ่มนวล ใช้คำลงท้ายตามโปรไฟล์ผู้ใช้ (`ครับ` หรือแยกใช้ `คะ` ประโยคคำถาม / `ค่ะ` ประโยคบอกเล่า / `นะคะ` อย่างถูกต้องตามหลักภาษาไทย!)
   - `formal` (ทางการ/อีเมลธุรกิจ): โครงสร้างประโยคชัดเจน สละสลวย เหมาะกับลูกค้า/ผู้บริหาร/เอกสารราชการหรือธุรกิจ
   - `concise` (กระชับ Bullet): ย่อยความยาวเป็นประเด็นสั้น ๆ อ่านจบใน 5 วินาที
3. **โหมด `auto_translate_th_en`:**
   - ตรวจจับภาษาหลักของอินพุต (ใช้ฮิวริสติกสัดส่วนอักขระช่วง Unicode ภาษาไทย `U+0E00..U+0E7F` ก่อนเรียก LLM เพื่อความแม่นยำ):
     - ถ้าภาษาไทย `>= 30%` → แปลเป็น **ภาษาอังกฤษธรรมชาติ (Natural Professional English)**
     - ถ้าภาษาไทย `< 30%` → แปลเป็น **ภาษาไทยธรรมชาติ** ตามระดับภาษาที่ตั้งไว้ (คงศัพท์เทคนิคอังกฤษที่ไม่ควรแปล)

---

## 7. Code Style & Engineering Conventions

- **Rust:** ใช้ `thiserror` สำหรับ Domain Errors ที่ชัดเจน, ห้ามใช้ `.unwrap()` / `.expect()` ในโค้ด Production (อนุญาตเฉพาะใน `#[cfg(test)]`), ห้าม log ค่า API Key หรือข้อความส่วนตัวของผู้ใช้ (ใช้ `tracing::debug!` เฉพาะ metadata เช่น `latency_ms`, `char_count`), และจัดการ Windows COM/HANDLE ด้วย RAII Drop Guards เสมอ
- **TypeScript:** `strict: true`, ห้ามใช้ `any`, ใช้ `Intl.Segmenter('th', { granularity: 'word' })` สำหรับ Diff ภาษาไทยเพื่อไม่ให้ตัดคำกลางพยางค์

**ตัวอย่างสไตล์โค้ด Rust มาตรฐานสำหรับโมดูล `byok-ai-router`:**

```rust
use async_trait::async_trait;
use secrecy::{ExposeSecret, SecretString};
use thiserror::Error;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Error)]
pub enum RouterError {
    #[error("API key not configured for provider '{0}'")]
    MissingApiKey(String),
    #[error("Provider '{provider}' returned HTTP {status}: {message}")]
    HttpStatus { provider: String, status: u16, message: String },
    #[error("Request timed out after {0}ms")]
    Timeout(u64),
    #[error("Operation cancelled by user")]
    Cancelled,
}

#[derive(Debug, Clone)]
pub struct TransformRequest {
    pub input_text: String,
    pub mode: TransformMode,
    pub particle_profile: ThaiParticleProfile, // Krab | Ka | None
    pub glossary_terms: Vec<String>,
}

#[async_trait]
pub trait LlmProvider: Send + Sync {
    fn id(&self) -> &'static str;

    async fn transform(
        &self,
        api_key: &SecretString,
        req: &TransformRequest,
        cancel: CancellationToken,
    ) -> Result<String, RouterError>;
}

// ใช้ `secrecy::SecretString` เสมอเพื่อให้ Zeroize ออกจาก RAM เมื่อ Drop
// และไม่มีทางหลุดออกไปใน `Debug` logs โดยไม่ตั้งใจ
pub fn build_auth_header(api_key: &SecretString) -> String {
    format!("Bearer {}", api_key.expose_secret())
}
```

---

## 8. Testing Strategy

| ระดับการทดสอบ | เครื่องมือ & ตำแหน่งไฟล์ | ขอบเขตที่ต้องทดสอบ |
|---|---|---|
| **Rust Unit Tests** | `cargo test` ในแต่ละ crate (`crates/*/src/**`) | - `config-secrets`: DPAPI roundtrip encrypt/decrypt, SQLite migration & FTS5 Thai search<br>- `audio-capture`: 16 kHz resampling, WAV header validity, 15-min ring buffer eviction<br>- `byok-ai-router`: Prompt builder (Tinglish, `คะ/ค่ะ` rules, glossary cap), `TH ↔ EN` heuristic (`U+0E00..U+0E7F`), HTTP mock (`wiremock`) สำหรับ DeepSeek & Groq (200/401/429/500/cancel)<br>- `win-input-bridge`: Hybrid Tap (`<350ms`) vs Hold (`>=350ms`) state machine, blocklist wildcard/process matching |
| **Frontend Unit Tests** | `Vitest` (`src/**/*.test.ts`) | Thai word-level Diff (`Intl.Segmenter('th')`), Action Pill keyboard navigation, IPC state transitions |
| **Thai-EN Golden Prompt Regression** | `tests/golden_thai_en.rs` (รันแบบ manual opt-in `--ignored` ด้วย DeepSeek key จริง) | ชุดทดสอบ 15 ประโยคจริง: Tinglish dev talk, แก้คำพูดกลางประโยค, ตัวเลข/เงินบาท, การผัน `คะ/ค่ะ/นะคะ`, แปล `TH → EN` และ `EN → TH`, ตรวจว่าไม่มีคำเกริ่นนำหลุดออกมา |
| **Windows Manual QA Matrix** | Checklist ก่อนปิด Phase 1 | ทดสอบการแทรกข้อความและ Privacy Guard ใน 7 แอปจริง: **Chrome (Google Docs/Gmail), LINE Desktop, VS Code, MS Word, Windows Terminal, Notepad, และ 1Password/KeePass/หน้า Login ธนาคาร** |

---

## 9. Boundaries (Three-Tier Engineering Rules)

### Always Do (ทำเสมอ)
- รัน `cargo clippy -- -D warnings`, `cargo test`, และ `pnpm run typecheck` ให้ผ่านทั้งหมดก่อนถือว่างานย่อยเสร็จสมบูรณ์
- เข้ารหัส API Key ทุกตัวด้วย Windows DPAPI (`CryptProtectData`) และใช้ `secrecy::SecretString` ในหน่วยความจำ
- ตรวจ `privacy_blocklist` และ UIA `CurrentIsPassword` ก่อนการอ่านข้อความที่เลือกและการแทรกข้อความทุกครั้ง
- คืนค่า Clipboard เดิมของผู้ใช้หลังการแทรกแบบ Clipboard-Restore และติด Format ป้องกันไม่ให้ติดใน Windows Clipboard History (`Win+V`)

### Ask First (ถามผู้ใช้ก่อนเสมอ)
- ก่อนเปลี่ยนโครงสร้างตาราง SQLite (`migrations`) หลังจากมีไฟล์ฐานข้อมูลใช้งานจริงแล้ว
- ก่อนเพิ่ม Crate/Dependency ภายนอกขนาดใหญ่หรือโมเดล Local ML ที่ทำให้ขนาดตัวติดตั้งเกิน `25 MB`
- ก่อนเปลี่ยน Default Global Hotkeys (`Right Ctrl`, `Alt+Space`, `Alt+T`) หรือเพิ่มสิทธิ์ระดับ Administrator (แอปต้องรันแบบ User-scope ไม่ขอ UAC)

### Never Do (ห้ามทำเด็ดขาด)
- **ห้าม**ส่ง Telemetry, Analytics, Crash report หรือข้อมูลข้อความ/เสียงไปยังเซิร์ฟเวอร์ใด ๆ นอกเหนือจาก BYOK API Endpoint ที่ผู้ใช้กำหนดเอง
- **ห้าม**เก็บ API Key เป็น Plaintext ในไฟล์ JSON, `.env` ที่ถูก commit, SQLite คอลัมน์ธรรมดา, หรือส่ง Raw Key กลับไปยัง WebView Frontend
- **ห้าม**บันทึกไฟล์เสียงของผู้ใช้ลงดิสก์อย่างถาวร และห้ามส่งปุ่ม `Enter` อัตโนมัติหลังแทรกข้อความ
- **ห้าม**ลบหรือข้าม Failing Tests เพื่อให้บิลด์ผ่าน

---

## 10. Success Criteria (เกณฑ์ผ่าน Phase 1 ที่วัดผลได้จริง)

1. **End-to-End Latency:** การพูดภาษาไทย/Tinglish ความยาว 5–10 วินาทีผ่าน Groq Whisper + DeepSeek (`deepseek-chat`) ใช้เวลาตั้งแต่ปล่อยปุ่มจนข้อความแทรกลงเคอร์เซอร์ **`<= 2.5 วินาที`** (p90 บนอินเทอร์เน็ตปกติ)
2. **Thai-English Accuracy & Fidelity:** ผ่านชุดทดสอบ Golden Regression 15 ประโยค `>= 93%` (คงคำศัพท์เทคนิคอังกฤษเป็นละติน, จัดการแก้คำกลางประโยคถูกต้อง, ใช้ `ครับ`/`คะ/ค่ะ` ถูกหลัก, และไม่มีคำเกริ่นนำของ AI หลุดเข้าช่องพิมพ์)
3. **App Compatibility & Safe Injection:** แทรกข้อความภาษาไทยและอังกฤษสำเร็จแบบไม่เพี้ยนและไม่กด Enter เอง ใน **Chrome, LINE Desktop, VS Code, MS Word, และ Windows Terminal** พร้อมคืนค่า Clipboard เดิม 100%
4. **Zero-Leak Privacy:** ทดสอบในช่อง `<input type="password">`, หน้าล็อกอิน และแอปใน Blocklist (เช่น KeePass/Bitwarden) — ระบบต้อง**ระงับการทำงาน 100%** (ไม่ส่งคำร้องขอเครือข่ายและไม่แทรกข้อความ) และตรวจด้วย Wireshark/Fiddler ไม่พบทราฟฟิกใดนอกเหนือจาก BYOK Endpoint ที่ผู้ใช้ตั้งไว้
5. **Lean Footprint:** ตัวติดตั้ง NSIS (`.exe`) ขนาด **`<= 25 MB`** (ไม่รวมไฟล์โมเดล Local Whisper หากผู้ใช้เลือกดาวน์โหลดเพิ่มทีหลัง) และ Idle RAM ใน System Tray **`<= 65 MB`**
6. **Recovery & Resilience:** หากพูดโดยไม่ได้คลิกช่องพิมพ์ ข้อความต้องถูกเก็บใน **15-min Recovery Buffer** และแสดงปุ่มกดคัดลอก/แทรกได้ทันที; หาก DeepSeek ล่มหรือหมดเวลา ผู้ใช้ต้องยังสามารถกดคัดลอก **Raw Transcript** จาก STT ได้โดยข้อความไม่หาย

---

## 11. Approved Decisions (ผลการยืนยันและอนุมัติ Spec)

เจ้าของโปรเจกต์ได้ยืนยันและอนุมัติ Spec เมื่อวันที่ 20 ธันวาคม 2026 ด้วยข้อสรุปดังนี้:

1. **ค่าเริ่มต้น BYOK คู่หลักของ Phase 1:** **Groq Whisper (`whisper-large-v3-turbo`)** สำหรับ STT คู่กับ **DeepSeek (`deepseek-chat`)** สำหรับ LLM (พร้อมโครงสร้าง Pluggable Adapter สำหรับ OpenAI-compatible/Gemini/Anthropic และทางเลือก Local `whisper.cpp` ในภายหลัง)
2. **ชื่อแอปและคีย์ลัดหลัก:**
   - ชื่อแอป: **`Thacti`**
   - คีย์ลัดอัดเสียงหลัก: **`Right Ctrl` (`VK_RCONTROL`)** แบบ **Push-to-Talk (กดค้าง = บันทึกเสียง, ปล่อย = ถอดเสียง/ขัดเกลาแล้ววางข้อความลงเคอร์เซอร์ทันที)** — ไม่ชนกับ `Left Ctrl+C/V` (มี `Esc` ยกเลิกขณะอัด และ `Alt+Space` Quick AI, `Alt+T` แปล `TH ↔ EN`)
3. **สถานะ:** **อนุมัติ (Approved)** — พร้อมดำเนินการขั้น `PLAN` ใน [tasks/plan.md](../tasks/plan.md) และ [tasks/todo.md](../tasks/todo.md)
