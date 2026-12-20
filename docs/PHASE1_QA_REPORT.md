# Phase 1 QA & Verification Report — Thacti Windows Desktop Core (`v0.1.0`)

- **วันที่ตรวจสอบ:** 20 ธันวาคม 2026
- **อ้างอิง Spec:** [docs/SPEC-phase1-windows.md](SPEC-phase1-windows.md) (v1.1 — Approved)
- **ตัวติดตั้ง Production ที่สร้างสำเร็จ:** [Thacti_0.1.0_x64-setup.exe](../apps/windows-desktop/src-tauri/target/release/bundle/nsis/Thacti_0.1.0_x64-setup.exe)

---

## 1. ผลการตรวจสอบอัตโนมัติ (Automated Verification — All Green)

| รายการตรวจ | คำสั่งที่ใช้ | ผลลัพธ์ |
|---|---|---|
| **Rust Unit & Integration Tests** | `cargo test --workspace` | **ผ่าน 28/28** (`audio-capture`: 4, `byok-ai-router`: 7 + 15-case `golden_thai_en`: 1, `config-secrets`: 6, `win-input-bridge`: 9, `thacti-desktop`: 1; 1 live API test ignored by default) |
| **Rust Static Analysis** | `cargo clippy --workspace --all-targets -- -D warnings` | **0 warnings / 0 errors** |
| **TypeScript Type Check** | `pnpm run typecheck` (`tsc --noEmit`) | **0 errors** |
| **ESLint Strict Check** | `pnpm run lint` (`eslint src --max-warnings=0`) | **0 warnings / 0 errors** |
| **Frontend Unit Tests** | `pnpm test -- --run` (Vitest) | **ผ่าน 4/4** (`ipc.test.ts`: 2, `diff.test.ts` Thai word diff: 2) |
| **Production NSIS Build** | `pnpm tauri build --bundles nsis` (LTO + stripped) | **สำเร็จ (Exit Code 0)** |

---

## 2. ขนาดไฟล์เปรียบเทียบกับ Acti ต้นฉบับ (Footprint Comparison)

| รายการ | Acti Windows (`v1.0.1.33`) | **Thacti Phase 1 (`v0.1.0`)** | ผลลัพธ์เทียบเกณฑ์ Spec (`<= 25 MB`) |
|---|---|---|---|
| **ตัวติดตั้ง `.exe` (NSIS)** | `125.35 MB` (`444.14 MB` unpacked) | **`2.60 MiB` (`2,725,573 bytes`)** | **ผ่านขาด (เล็กกว่า Acti ~48 เท่า)** |
| **Third-party Ad/Telemetry SDK** | First-party `events.sqlite` (ปิดไม่ได้) | **0 SDK / 0 Telemetry Endpoint** | **ผ่าน 100%** |
| **Windows Media Feature Pack** | จำเป็น (`AACMFTEncoder`) | **ไม่ต้องใช้** (Pure Rust 16 kHz WAV) | **ผ่าน 100%** |

---

## 3. การตรวจสอบความปลอดภัยและความเป็นส่วนตัว (Zero-Telemetry & Secret Hygiene Audit)

- **Outbound Endpoints ในโค้ดทั้งหมด:** เฉพาะ BYOK endpoints ที่ผู้ใช้ตั้งค่าเอง (`api.groq.com`, `api.deepseek.com`, `api.openai.com`, หรือ `custom_llm_base_url`) — ไม่พบโดเมน telemetry/analytics ใด ๆ
- **API Key Protection:** เก็บเป็น Windows DPAPI `CRYPTPROTECT_UI_FORBIDDEN` BLOB ใน SQLite (`encrypted_secrets`), ห่อใน `secrecy::SecretString`, และ IPC คืนเฉพาะ masked hint (`gsk_...xxxx` / `sk-...xxxx`)
- **Zero Persistent Audio:** เสียงพูดเก็บใน RAM buffer เท่านั้นและล้างทิ้งทันทีหลังถอดเสียง
- **No Auto-Enter Rule:** `win-input-bridge/src/injector.rs` ตัด `\r\n` ท้ายข้อความและไม่มีการสังเคราะห์ `VK_RETURN`
- **Clipboard Hygiene:** ติด `ExcludeClipboardContentFromMonitorProcessing` ทุกครั้งที่แทรกแบบ Atomic Clipboard-Restore เพื่อไม่ให้รบกวน `Win+V` และคืนค่าคลิปบอร์ดเดิมอัตโนมัติ

---

## 4. Hands-On Manual QA Matrix (สำหรับทดสอบจริงด้วยคีย์ Groq + DeepSeek ของคุณ)

1. **ติดตั้งหรือรันแอป:** เปิด [Thacti_0.1.0_x64-setup.exe](../apps/windows-desktop/src-tauri/target/release/bundle/nsis/Thacti_0.1.0_x64-setup.exe) (ติดตั้งแบบ User-scope ไม่ขอสิทธิ์ Admin) หรือรัน `pnpm tauri dev`
2. **กรอก BYOK Keys:** ใส่ **Groq API Key** และ **DeepSeek API Key** ในแท็บ *BYOK & ภาษาไทย* → กด **ทดสอบการเชื่อมต่อ** ทั้งสองช่อง
3. **ทดสอบ 7 แอปเป้าหมาย:**
   - [ ] **Notepad / VS Code:** กดค้าง `Right Ctrl` พูดไทยปนอังกฤษ (*"เอ่อ ช่วย deploy production วันอังคาร เอ้ยไม่ใช่วันพุธบ่ายสอง"*) → ปล่อยปุ่ม → ตรวจว่า HUD ขึ้นโดยไม่แย่ง Focus, ข้อความวางถูกต้องไม่กด Enter, และ Action Pill แสดง Diff / สลับ 4 ระดับภาษา / `TH ↔ EN` ได้
   - [ ] **Chrome (Gmail / Google Docs):** คลุมข้อความภาษาไทยแล้วกด **`Alt+T`** → แปลเป็นอังกฤษธรรมชาติทันที; กด **`Alt+Space`** → สั่ง Quick AI แล้วกด Replace/Append
   - [ ] **LINE Desktop / MS Word:** ทดสอบแทรกข้อความภาษาไทยยาว ๆ และตรวจว่าคลิปบอร์ดเดิม (`Ctrl+V`) ถูกคืนค่าครบ
   - [ ] **Windows Terminal / PowerShell:** ทดสอบแทรกข้อความ (ใช้ `Ctrl+Shift+V` อัตโนมัติ)
   - [ ] **ช่อง `<input type="password">` & 1Password/KeePass/หน้าธนาคารไทย (เช่น `K PLUS`):** กดค้าง `Right Ctrl` → HUD สีอำพันต้องแจ้งระงับการทำงานทันทีและไม่ส่งคำร้องขอเครือข่าย
4. **Live Golden Regression (ทางเลือก):**
   ```powershell
   $env:DEEPSEEK_API_KEY = "sk-..."
   $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
   cargo test --manifest-path 'f:\Projects\Acti clone\apps\windows-desktop\src-tauri\Cargo.toml' -p byok-ai-router --test golden_thai_en -- --ignored
   ```
