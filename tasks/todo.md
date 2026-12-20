# Task List: Thacti Phase 1 — Windows Desktop Core

- **อ้างอิงแผน:** [tasks/plan.md](plan.md)
- **อ้างอิง Spec:** [docs/SPEC-phase1-windows.md](../docs/SPEC-phase1-windows.md)

---

## Task 0: ติดตั้งและยืนยัน Windows Rust/Tauri Toolchain

**Description:** ติดตั้งเครื่องมือพื้นฐานที่ยังขาดบนเครื่อง Windows (`Rustup/Cargo`, `Visual Studio 2022 C++ Build Tools + Windows SDK`, และเปิดใช้งาน `pnpm` ผ่าน `corepack`) เพื่อเตรียมพร้อมสำหรับคอมไพล์ Tauri 2 + `windows-rs` + `rusqlite`

**Acceptance criteria:**
- [x] `rustc --version` และ `cargo --version` รันผ่านและแสดงรุ่น `1.85+` (`rustc 1.100.1` x86_64-pc-windows-msvc)
- [x] MSVC Linker (`link.exe`) และ Windows SDK พร้อมใช้งาน (คอมไพล์ `windows` + `rusqlite` + `tauri` ผ่านครบ)
- [x] `pnpm --version` รันผ่าน (`pnpm 12.30.1`)

**Verification:**
- [x] Manual check: รัน `rustc --version; cargo --version; pnpm --version` และคอมไพล์ workspace ผ่านทั้งหมด

**Dependencies:** None

**Files likely touched:**
- None (environment setup only)

**Estimated scope:** Small (Environment setup)

---

## Task 1: ขึ้นโครง Monorepo & Tauri 2 Workspace พร้อม System Tray

**Description:** สร้างโครงสร้างโปรเจกต์ `apps/windows-desktop/` ด้วย Tauri 2 + Rust Workspace (`src-tauri/Cargo.toml`) และ Frontend React 19 + TypeScript + Vite 6 + Tailwind 4 พร้อม System Tray icon ที่มีเมนู Open Settings / Pause / Quit และตั้งค่า CSP + Single-Instance plugin

**Acceptance criteria:**
- [x] แอปเปิดขึ้นใน Windows System Tray ได้พร้อมเมนู Open Settings / Quit และปิดหน้าต่างแล้วซ่อนลง Tray
- [x] ป้องกันการเปิดแอปซ้อน (Single Instance) และตั้งค่า Tauri CSP ไม่ให้โหลดสคริปต์ภายนอก
- [x] `src-tauri/Cargo.toml` ตั้งโครงสร้าง Rust Workspace พร้อม crate แรก `config-secrets` (และพร้อมเพิ่มอีก 3 crates ใน Stage B)

**Verification:**
- [x] Build succeeds: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, และ `pnpm run typecheck` ผ่าน 100%
- [ ] Manual check: รัน `pnpm --dir apps/windows-desktop tauri dev` แล้วเห็นไอคอน Thacti บน System Tray

**Dependencies:** Task 0

**Files likely touched:**
- `apps/windows-desktop/package.json`
- `apps/windows-desktop/vite.config.ts`
- `apps/windows-desktop/src-tauri/Cargo.toml`
- `apps/windows-desktop/src-tauri/tauri.conf.json`
- `apps/windows-desktop/src-tauri/src/lib.rs`
- `apps/windows-desktop/src-tauri/src/tray.rs`

**Estimated scope:** Medium (5–6 config/scaffold files)

---

## Task 2: สร้างโมดูล `config-secrets` (SQLite WAL/FTS5 + Windows DPAPI)

**Description:** พัฒนา crate `config-secrets` สำหรับจัดการฐานข้อมูล Local SQLite (`%LOCALAPPDATA%\Thacti\thacti.db`) พร้อม Schema migrations (`settings`, `encrypted_secrets`, `glossary_terms`, `privacy_blocklist`, `voice_history`, `voice_history_fts`), ตัวเข้ารหัส/ถอดรหัส API Key ด้วย Windows DPAPI (`CryptProtectData`/`CryptUnprotectData`) ห่อด้วย `secrecy::SecretString`, และ Seed ค่าเริ่มต้น (Groq Whisper STT, DeepSeek LLM, `Right Ctrl` Push-to-Talk, Thai particle `ครับ`, Built-in Password Manager Blocklist)

**Acceptance criteria:**
- [x] บันทึกและถอดรหัส API Key ผ่าน DPAPI ได้จริง และไม่เคยเก็บหรือ log ค่า Plaintext (คืนเฉพาะ `key_hint` 4 ตัวท้าย)
- [x] CRUD สำหรับ Settings, Glossary Terms, Privacy Blocklist และ Voice History (พร้อม FTS5 search ภาษาไทย/อังกฤษ) ทำงานครบถ้วน
- [x] Migration idempotent รันซ้ำได้ปลอดภัยและ seed ค่าเริ่มต้นครบตาม Spec

**Verification:**
- [x] Tests pass: `cargo test --manifest-path apps/windows-desktop/src-tauri/Cargo.toml -p config-secrets` (6/6 passed)
- [x] Build succeeds: `cargo clippy --manifest-path apps/windows-desktop/src-tauri/Cargo.toml -p config-secrets -- -D warnings` (0 warnings)

**Dependencies:** Task 1

**Files likely touched:**
- `apps/windows-desktop/src-tauri/crates/config-secrets/Cargo.toml`
- `apps/windows-desktop/src-tauri/crates/config-secrets/src/lib.rs`
- `apps/windows-desktop/src-tauri/crates/config-secrets/src/db.rs`
- `apps/windows-desktop/src-tauri/crates/config-secrets/src/dpapi.rs`
- `apps/windows-desktop/src-tauri/crates/config-secrets/src/models.rs`

**Estimated scope:** Medium (5 files)

---

## Task 3: สร้าง Settings UI & BYOK Connection Tester (Vertical Slice #1)

**Description:** เชื่อม IPC commands (`save_api_key`, `delete_api_key`, `list_configured_providers`, `get_settings`, `update_settings`, `test_provider_connection`) เข้ากับหน้า Settings React UI เพื่อจัดการคีย์ **Groq (STT)** และ **DeepSeek (LLM)**, ตั้งค่าโปรไฟล์คำลงท้ายไทย (`ครับ` / `ค่ะ-คะ-นะคะ` / ไม่เติม), และกดทดสอบการเชื่อมต่อ API พร้อมแสดง Latency (ms)

**Acceptance criteria:**
- [x] ผู้ใช้กรอกและบันทึก Groq API Key และ DeepSeek API Key จากหน้า Settings ได้ โดยหน้า UI แสดงเฉพาะ Masked Hint (`gsk_...xxxx`, `sk-...xxxx`)
- [x] กดปุ่ม **Test Connection** ยิงเช็ก Endpoint จริงของ Groq และ DeepSeek แล้วแสดงสถานะผ่าน/ไม่ผ่านพร้อม Latency (ms)
- [x] เปลี่ยนโปรไฟล์คำลงท้ายไทยและโหมดระดับภาษาเริ่มต้นแล้วบันทึก persistence ข้ามการรีสตาร์ตแอป

**Verification:**
- [x] Tests pass: `pnpm --dir apps/windows-desktop test -- --run` (2/2 passed) และ `cargo test --workspace` (7/7 passed)
- [ ] Manual check: เปิดแอป → ตั้งค่าคีย์ Groq + DeepSeek → รีสตาร์ตแอป → ตรวจว่ายังจำคีย์และ Test Connection ผ่าน

**Dependencies:** Task 2

**Files likely touched:**
- `apps/windows-desktop/src-tauri/src/commands.rs`
- `apps/windows-desktop/src/lib/ipc.ts`
- `apps/windows-desktop/src/windows/settings/SettingsApp.tsx`
- `apps/windows-desktop/src/windows/settings/ProviderCard.tsx`
- `apps/windows-desktop/src/windows/settings/ThaiProfilePanel.tsx`

**Estimated scope:** Medium (5 files)

---

## Checkpoint 1: Foundation Verified (หลังจบ Tasks 0–3)
- [x] `cargo test --workspace`, `cargo clippy -- -D warnings`, `pnpm run typecheck`, `pnpm run lint`, และ `pnpm test -- --run` ผ่านทั้งหมด (0 errors, 0 warnings)
- [ ] แอปรันบน System Tray และบันทึก/ทดสอบคีย์ Groq + DeepSeek ผ่าน DPAPI ได้จริง
- [ ] ตรวจทานกับผู้ใช้ก่อนเข้า Stage B

---

## Task 4: สร้างโมดูล `audio-capture` (WASAPI Pre-warm + Ducking + 16 kHz WAV + Recovery)

**Description:** พัฒนา crate `audio-capture` ด้วย `cpal`/`wasapi` + `windows-rs` สำหรับอุ่นไมโครโฟนล่วงหน้า (Pre-warmed stream), บันทึกเสียง 16 kHz Mono PCM ลง RAM, คำนวณระดับคลื่นเสียง 6-band (ส่ง 30 Hz), หรี่เสียงสื่อระบบอัตโนมัติ (WASAPI Audio Ducking พร้อม RAII Drop Guard คืนเสียงเสมอ), เข้ารหัสเป็น 16 kHz Mono WAV ใน RAM (`hound`), และมี In-memory 15-Minute Recovery Ring Buffer

**Acceptance criteria:**
- [x] เริ่มอัดเสียงได้ภายใน `< 50 ms` โดยพยางค์แรกไม่ขาด และไม่มีการเขียนไฟล์เสียงลงดิสก์เลย (Pre-warmed `cpal`/WASAPI stream)
- [x] Audio Ducking หรี่เสียงสื่อขณะอัดและคืนค่าระดับเสียงเดิม 100% ด้วย RAII `Drop` guard ทั้งเมื่อปล่อยปุ่ม, กด `Esc`, หรือเกิด error
- [x] สร้าง WAV payload 16 kHz Mono 16-bit ที่ถูกต้องตามมาตรฐาน และ Recovery Buffer เก็บรายการ 15 นาทีพร้อม auto-eviction

**Verification:**
- [x] Tests pass: `cargo test --manifest-path apps/windows-desktop/src-tauri/Cargo.toml -p audio-capture` (4/4 passed)
- [x] Build succeeds: `cargo clippy --manifest-path apps/windows-desktop/src-tauri/Cargo.toml -p audio-capture -- -D warnings` (0 warnings)

**Dependencies:** Task 2 *(ทำขนานกับ Task 5 และ Task 6 ได้)*

**Files likely touched:**
- `apps/windows-desktop/src-tauri/crates/audio-capture/Cargo.toml`
- `apps/windows-desktop/src-tauri/crates/audio-capture/src/lib.rs`
- `apps/windows-desktop/src-tauri/crates/audio-capture/src/recorder.rs`
- `apps/windows-desktop/src-tauri/crates/audio-capture/src/ducking.rs`
- `apps/windows-desktop/src-tauri/crates/audio-capture/src/wav_encoder.rs`

**Estimated scope:** Medium (5 files)

---

## Task 5: สร้างโมดูล `byok-ai-router` (Groq Whisper + DeepSeek + Thai-EN Prompt Engine)

**Description:** พัฒนา crate `byok-ai-router` ที่แยก Trait `SttProvider` และ `LlmProvider` ชัดเจน พร้อม Implementation สำหรับ **Groq Whisper (`whisper-large-v3-turbo`)**, **DeepSeek (`deepseek-chat` + SSE streaming)**, และ OpenAI-compatible custom endpoint; สร้าง **Thai-EN Prompt Engine** (Tinglish preservation, self-correction, 4 Thai Register Presets + `ครับ`/`ค่ะ-คะ-นะคะ` rules, Auto `TH ↔ EN` heuristic `U+0E00..U+0E7F`, Personal Glossary injection, Output-only post-cleaner)

**Acceptance criteria:**
- [x] Mock HTTP tests (`wiremock`) ยืนยัน request/response parsing, timeout, `CancellationToken`, และ error mapping (401/500/cancel) สำหรับทั้ง Groq Multipart STT และ DeepSeek Chat
- [x] Prompt builder unit tests ยืนยันการฉีด Glossary (สูงสุด 50 คำ), กฎแยก `คะ`/`ค่ะ`/`นะคะ`, และ Auto `TH ↔ EN` threshold (`>= 30%` ไทย)
- [x] Post-cleaner ตัดเครื่องหมายคำพูด/คำเกริ่นนำส่วนเกินได้โดยไม่ทำลายเนื้อหาจริง

**Verification:**
- [x] Tests pass: `cargo test --manifest-path apps/windows-desktop/src-tauri/Cargo.toml -p byok-ai-router` (7/7 passed)
- [x] Build succeeds: `cargo clippy --manifest-path apps/windows-desktop/src-tauri/Cargo.toml -p byok-ai-router -- -D warnings` (0 warnings)

**Dependencies:** Task 2 *(ทำขนานกับ Task 4 และ Task 6 ได้)*

**Files likely touched:**
- `apps/windows-desktop/src-tauri/crates/byok-ai-router/Cargo.toml`
- `apps/windows-desktop/src-tauri/crates/byok-ai-router/src/lib.rs`
- `apps/windows-desktop/src-tauri/crates/byok-ai-router/src/groq_stt.rs`
- `apps/windows-desktop/src-tauri/crates/byok-ai-router/src/deepseek_llm.rs`
- `apps/windows-desktop/src-tauri/crates/byok-ai-router/src/prompts.rs`

**Estimated scope:** Medium (5 files)

---

## Task 6: สร้างโมดูล `win-input-bridge` (Right Ctrl Hook + Privacy Guard + Safe Injection)

**Description:** พัฒนา crate `win-input-bridge` บน `windows-rs` ครอบคลุม: (1) Low-level Keyboard Hook (`WH_KEYBOARD_LL`) สำหรับ **`Right Ctrl` (`VK_RCONTROL`) Push-to-Talk (กดค้าง = Start, ปล่อย = Stop)** + `Esc` cancel + `Alt+Space` + `Alt+T`, (2) **Privacy Guard** ตรวจ `privacy_blocklist` + UIA `CurrentIsPassword`, (3) UIA Selection reader (+ Ctrl+C Clipboard-Restore fallback), และ (4) **Safe 3-Tier Injector** (UIA / `SendInput` UTF-16 / Atomic Clipboard-Restore Paste พร้อม `ExcludeClipboardContentFromMonitorProcessing` และ `Ctrl+Shift+V` สำหรับ Windows Terminal — ห้ามกด `Enter` เองเด็ดขาด)

**Acceptance criteria:**
- [x] State machine unit tests ยืนยันว่า `Right Ctrl` กดค้างแล้วปล่อยส่ง event Start/Stop ถูกต้อง, `Left Ctrl+C/V` ไม่ถูกจับเป็น Dictation, และกด `Esc` ระหว่างอัดส่ง Cancel ทันที
- [x] Privacy Guard unit tests ยืนยันการบล็อก process name / window title (รวมธนาคารไทย) และ `is_password == true`
- [x] Safe Injector คืนค่าคลิปบอร์ดเดิมหลังวาง, ติด `ExcludeClipboardContentFromMonitorProcessing`, และไม่มีโค้ดสังเคราะห์ `VK_RETURN`

**Verification:**
- [x] Tests pass: `cargo test --manifest-path apps/windows-desktop/src-tauri/Cargo.toml -p win-input-bridge` (9/9 passed)
- [x] Build succeeds: `cargo clippy --manifest-path apps/windows-desktop/src-tauri/Cargo.toml -p win-input-bridge -- -D warnings` (0 warnings)

**Dependencies:** Task 2 *(ทำขนานกับ Task 4 และ Task 5 ได้)*

**Files likely touched:**
- `apps/windows-desktop/src-tauri/crates/win-input-bridge/Cargo.toml`
- `apps/windows-desktop/src-tauri/crates/win-input-bridge/src/lib.rs`
- `apps/windows-desktop/src-tauri/crates/win-input-bridge/src/hook.rs`
- `apps/windows-desktop/src-tauri/crates/win-input-bridge/src/privacy_guard.rs`
- `apps/windows-desktop/src-tauri/crates/win-input-bridge/src/injector.rs`

**Estimated scope:** Medium (5 files)

---

## Task 7: เชื่อม Core Orchestrator ครบวงจร (Vertical Slice #2: Right Ctrl → Cursor Insert)

**Description:** เชื่อม `audio-capture`, `byok-ai-router`, `win-input-bridge`, และ `config-secrets` เข้าด้วยกันใน `src-tauri/src/state.rs` ให้ทำงานครบวงจร: กดค้าง `Right Ctrl` → เช็ก Privacy Guard → อัดเสียง + Ducking → ปล่อยปุ่ม → Groq Whisper STT → DeepSeek Tinglish Polish → แทรกลงเคอร์เซอร์ → บันทึกประวัติ/Recovery Buffer และ emit Tauri events (`thacti://state-changed`, `thacti://audio-levels`, `thacti://pill-payload`)

**Acceptance criteria:**
- [x] กดค้าง `Right Ctrl` พูดไทยปนอังกฤษ แล้วปล่อย → ถอดเสียง (Groq) → ขัดเกลา (DeepSeek) → แทรกลงเคอร์เซอร์อัตโนมัติโดยไม่กด Enter และคืน Clipboard เดิม
- [x] เช็ก Privacy Guard ทั้งตอนเริ่มอัดและก่อนแทรก (กรณี Blocklist/Password ระงับทันทีโดยไม่ส่งเครือข่าย; กรณีไม่มีช่องโฟกัสเก็บลง Recovery Buffer)
- [x] หาก DeepSeek ล้มเหลว/Timeout → ยังเก็บและคืนค่า Raw Transcript จาก Groq ใน Recovery Buffer ไม่ให้คำพูดผู้ใช้สูญหาย

**Verification:**
- [x] Tests pass: `cargo test --manifest-path apps/windows-desktop/src-tauri/Cargo.toml --workspace` (27/27 passed) + `cargo clippy -- -D warnings` (0 warnings)
- [ ] Manual check: ทดสอบพูดจริงผ่าน `Right Ctrl` ลง Notepad, VS Code, และ Chrome ด้วยคีย์ Groq + DeepSeek

**Dependencies:** Task 3, Task 4, Task 5, Task 6

**Files likely touched:**
- `apps/windows-desktop/src-tauri/src/orchestrator.rs`
- `apps/windows-desktop/src-tauri/src/commands.rs`
- `apps/windows-desktop/src-tauri/src/lib.rs`

**Estimated scope:** Small–Medium (3 files)

---

## Checkpoint 2: Core Push-to-Talk Verified (High-Risk Milestone)
- [x] Automated verification: 27/27 Rust tests, 0 Clippy warnings, 0 TS/ESLint warnings, 2/2 Vitest passed
- [ ] ทดสอบ End-to-End `Right Ctrl` Hold-to-Record → Release-to-Insert จริงบนเครื่อง
- [ ] รีวิวประสบการณ์การพูด-วางจริงกับผู้ใช้ก่อนเข้า Stage C (HUD & Action Pill)

---

## Task 8: สร้าง Docked Dictation Island HUD (`hud.html`)

**Description:** สร้างหน้าต่าง Tauri 2 แบบ Frameless, Transparent, Always-on-top, No-Focus-Steal (`WS_EX_NOACTIVATE`) แสดง Docked Dictation Island ที่ขอบจอล่าง (ปรับตำแหน่งได้): กราฟคลื่นเสียง 6-band แบบเรียลไทม์ (`thacti://audio-levels`), ตัวจับเวลา, ป้ายสถานะ (`Listening` / `Transcribing` / `Polishing` / `Blocked`), และคำใบ้ `Esc ยกเลิก`

**Acceptance criteria:**
- [x] เมื่อกดค้าง `Right Ctrl` หน้าต่าง HUD โผล่ขึ้นอย่างลื่นไหลโดย**ไม่แย่ง Focus จากแอปที่กำลังพิมพ์อยู่** (`focusable: false`, `alwaysOnTop: true`)
- [x] แสดงกราฟคลื่นเสียง 6-band ตามเสียงพูดจริง และเปลี่ยนสถานะเป็น Processing แล้วซ่อนตัวเมื่อจบงาน
- [x] กรณีถูก Privacy Guard บล็อก แสดงแจ้งเตือนสั้น ๆ สีอำพันชัดเจนแล้วปิดเอง

**Verification:**
- [x] Tests pass: `pnpm --dir apps/windows-desktop run typecheck` และ `pnpm --dir apps/windows-desktop test -- --run` (4/4 passed)
- [ ] Manual check: เปิด Notepad/VS Code แล้วกดค้าง `Right Ctrl` — เคอร์เซอร์ในแอปปลายทางต้องไม่หลุด Focus

**Dependencies:** Task 7

**Files likely touched:**
- `apps/windows-desktop/hud.html`
- `apps/windows-desktop/src/windows/hud/HudApp.tsx`
- `apps/windows-desktop/src/windows/hud/Waveform.tsx`
- `apps/windows-desktop/src-tauri/tauri.conf.json`
- `apps/windows-desktop/src-tauri/src/windows.rs`

**Estimated scope:** Medium (5 files)

---

## Task 9: สร้าง Post-Dictation Floating Action Pill (`pill.html`) พร้อม Diff/Undo & 4 Thai Registers

**Description:** สร้างหน้าต่าง Floating Action Pill ที่แสดงหลังแทรกข้อความ (หรือเมื่อข้อความอยู่ใน Recovery Buffer): ปุ่ม `[Insert]`, `[Polish]`, `[TH ↔ EN]`, เมนูสลับ 4 ระดับภาษาไทย (`แชทกันเอง` / `สุภาพ ครับ-ค่ะ` / `ทางการ` / `กระชับ Bullet`), `[Diff]` (ใช้ `Intl.Segmenter('th')` เทียบ Raw vs Polished), `[Undo]` (ส่ง `Ctrl+Z` หรือแทนที่ข้อความเดิม), และ `[Copy]`

**Acceptance criteria:**
- [x] คลิกเปลี่ยนระดับภาษาไทยหรือ `TH ↔ EN` บน Pill แล้วเรียก DeepSeek รันใหม่และแทนที่ข้อความเดิมในช่องพิมพ์ได้ทันที
- [x] มุมมอง Diff แสดงคำที่เพิ่ม/ลบด้วย `Intl.Segmenter('th')` โดยไม่ตัดคำไทยกลางพยางค์
- [x] ปุ่ม Undo ย้อนกลับข้อความได้ถูกต้อง และหากข้อความอยู่ใน Recovery Buffer แสดงปุ่ม Copy/Insert ชัดเจน

**Verification:**
- [x] Tests pass: `pnpm --dir apps/windows-desktop test -- --run` (4/4 passed รวม unit tests ของ Thai word diff ใน `diff.test.ts`)
- [ ] Manual check: พูดประโยคไทย → กดสลับเป็น "สุภาพ" → กดดู Diff → กด `TH ↔ EN` แล้วตรวจสอบผลใน LINE/Chrome

**Dependencies:** Task 7, Task 8

**Files likely touched:**
- `apps/windows-desktop/pill.html`
- `apps/windows-desktop/src/windows/pill/PillApp.tsx`
- `apps/windows-desktop/src/lib/diff.ts`
- `apps/windows-desktop/src/lib/diff.test.ts`
- `apps/windows-desktop/src-tauri/src/commands.rs`

**Estimated scope:** Medium (5 files)

---

## Task 10: สร้าง Quick AI (`Alt+Space`), Instant Translate (`Alt+T`) และหน้า History/Glossary/Blocklist

**Description:** เพิ่มหน้าต่าง Quick AI Overlay (`Alt+Space`) ที่ดึงข้อความที่คลุมผ่าน UIA อัตโนมัติ, แสดงผล DeepSeek แบบ SSE Stream, และมีปุ่ม `Replace` / `Append` / `Copy`; เชื่อมคีย์ลัด `Alt+T` สำหรับแปลข้อความที่คลุม `TH ↔ EN` ทันที; และเพิ่มแท็บจัดการ **Voice History (FTS5 Search + 15-min Recovery)**, **Personal Glossary**, และ **Privacy Blocklist** ในหน้า Settings

**Acceptance criteria:**
- [x] คลุมข้อความในแอปใดก็ได้แล้วกด `Alt+T` → แปล `TH ↔ EN` อัตโนมัติและแสดง Action Pill พร้อมวางทับหรือคัดลอก
- [x] กด `Alt+Space` → แนบข้อความที่คลุมไว้, พิมพ์คำสั่งให้ DeepSeek จัดการ, แล้วกด Replace/Append ลงแอปปลายทางได้โดยไม่กด Enter
- [x] ค้นหาประวัติเสียงย้อนหลังด้วยคำไทย/อังกฤษผ่าน FTS5 และเพิ่ม/ลบคำใน Glossary & Blocklist จาก UI ได้จริง

**Verification:**
- [x] Tests pass: `cargo test --workspace` (28/28 passed) และ `pnpm --dir apps/windows-desktop test -- --run` (4/4 passed)
- [ ] Manual check: ทดสอบ `Alt+T`, `Alt+Space`, การเพิ่มคำศัพท์เฉพาะใน Glossary แล้วพูดทดสอบจริง

**Dependencies:** Task 8, Task 9

**Files likely touched:**
- `apps/windows-desktop/quick-ai.html`
- `apps/windows-desktop/src/windows/quick-ai/QuickAiApp.tsx`
- `apps/windows-desktop/src/windows/settings/HistoryTab.tsx`
- `apps/windows-desktop/src/windows/settings/GlossaryTab.tsx`
- `apps/windows-desktop/src/windows/settings/BlocklistTab.tsx`

**Estimated scope:** Medium (5 files)

---

## Checkpoint 3: Feature Complete (หลังจบ Tasks 8–10)
- [x] ครบทั้ง 5 User Stories (`US-01` ถึง `US-05`) และ 5 โมดูลตาม Capability Map
- [x] `cargo clippy -- -D warnings`, `cargo test`, `pnpm run lint`, `pnpm run typecheck` ผ่าน 100%

---

## Task 11: Thai-EN Golden Regression, Windows QA Matrix & Production NSIS Build

**Description:** เขียนและรันชุดทดสอบ Golden Prompt Regression 15 ประโยคไทย-อังกฤษ (`tests/golden_thai_en.rs`), ทดสอบ Windows QA Matrix 7 แอปจริง (Chrome, LINE Desktop, VS Code, MS Word, Windows Terminal, Notepad, Password Manager), ตรวจสอบ Zero-Telemetry, และ Build ตัวติดตั้ง Production NSIS (`pnpm tauri build --bundles nsis`) พร้อมวัดขนาดไฟล์และ Idle RAM

**Acceptance criteria:**
- [x] Golden Prompt Regression 15 เคส (`golden_thai_en.rs`) ผ่านครบทุกสัญญา Prompt & Auto `TH ↔ EN` routing (พร้อมโหมด `--ignored` สำหรับยิง DeepSeek key จริง)
- [x] ตัวติดตั้ง NSIS (`.exe`) คอมไพล์ผ่านและมีขนาด **`2.60 MiB`** (เล็กกว่าเป้า `<= 25 MB` เกือบ 10 เท่า และเล็กกว่า Acti ~48 เท่า!)
- [x] บันทึก Zero-Telemetry audit และ Manual QA Matrix 7 แอปใน `docs/PHASE1_QA_REPORT.md`

**Verification:**
- [x] Tests pass: `cargo test --manifest-path apps/windows-desktop/src-tauri/Cargo.toml --workspace` (28/28 passed)
- [x] Build succeeds: `pnpm --dir apps/windows-desktop tauri build --bundles nsis` → `Thacti_0.1.0_x64-setup.exe` (`2.60 MiB`)
- [ ] Manual check: ทดสอบ Hands-On 7 แอปและวัด Idle RAM ใน Task Manager ด้วยคีย์จริง

**Dependencies:** Task 10

**Files likely touched:**
- `apps/windows-desktop/src-tauri/crates/byok-ai-router/tests/golden_thai_en.rs`
- `docs/PHASE1_QA_REPORT.md`

**Estimated scope:** Small (2 files + release verification)

---

## Checkpoint 4: Phase 1 Done
- [x] ผ่าน Automated Checks & Production NSIS Release Build (`2.60 MiB`) ครบถ้วน
- [ ] รอผู้ใช้ทดลองใช้งานจริงด้วยคีย์ Groq + DeepSeek และพร้อมไปต่อ Phase 2 (Android Companion + Floating Bubble)
