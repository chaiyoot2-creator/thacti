# Phase 2 QA & Verification Report — Thacti Android (`app.thacti.android` v0.1.0)

- **วันที่ตรวจสอบ:** 20 ธันวาคม 2026
- **อ้างอิง Spec:** [docs/SPEC-phase2-android.md](SPEC-phase2-android.md) (v1.1 — Approved)
- **ไฟล์ APK ที่สร้างสำเร็จ:**
  - **Release APK (R8 Minified + Resource Shrunk):** [app-release-unsigned.apk](../apps/android/app/build/outputs/apk/release/app-release-unsigned.apk) — **`2.26 MB` (`2,365,488 bytes`)**
  - **Debug APK (พร้อมติดตั้งทดสอบผ่าน ADB ทันที):** [app-debug.apk](../apps/android/app/build/outputs/apk/debug/app-debug.apk)

---

## 1. ผลการตรวจสอบอัตโนมัติ (Automated Verification — All Green)

| รายการตรวจ | คำสั่งที่ใช้ (JDK 21 + Android SDK 36) | ผลลัพธ์ |
|---|---|---|
| **JVM Unit Tests + MockWebServer** | `.\gradlew.bat testDebugUnitTest` | **ผ่าน 100%** (`ThaiPrivacyGuardTest`, `WavEncoderTest`, `ThaiPromptEngineAndRouterTest`, `KeyMaskingAndSeedTest`) |
| **Android Lint & Release Vital Lint** | `.\gradlew.bat lintDebug` + `lintVitalRelease` | **ผ่าน (0 errors)** |
| **Debug & Release R8 Build** | `.\gradlew.bat assembleDebug assembleRelease` | **BUILD SUCCESSFUL (105 tasks)** |

---

## 2. เปรียบเทียบขนาดและมาตรฐานความปลอดภัยกับ Acti Android (`v3.1.0.6`)

| มิติ | Acti Android (`v3.1.0.6`) | **Thacti Android (`v0.1.0`)** |
|---|---|---|
| **ขนาดแพ็กเกจ Release** | `177.96 MB` XAPK (รวม `libxyzer_rime.so` 82 MB) | **`2.26 MB` APK (เล็กกว่า ~78 เท่า!)** |
| **Ad / Tracking SDKs** | Facebook SDK, TikTok SDK, Firebase, Tencent Beacon | **0 SDK / 0 Telemetry** |
| **Cleartext HTTP (`network_security_config`)** | `cleartextTrafficPermitted="true"` | **`cleartextTrafficPermitted="false"`** |
| **Android Backup (`AndroidManifest`)** | เปิดอยู่ | **`android:allowBackup="false"`** |
| **การป้องกันแอปธนาคารไทยใน Bubble** | **0 แอปธนาคารไทย / 0 คีย์เวิร์ดไทย** | **18 แอปธนาคาร/วอลเล็ตไทย + 6 Password Manager + 19 คีย์เวิร์ดไทย/อังกฤษ** |
| **การจัดเก็บ BYOK API Keys** | ไม่มี BYOK | **Android Keystore `AES-256-GCM`** |

---

## 3. การติดตั้งทดสอบบนมือถือ Android จริง (ADB)

1. เปิด **USB Debugging** บนมือถือ Android แล้วเสียบสาย USB
2. รันคำสั่งติดตั้ง Debug APK:
   ```powershell
   adb install -r 'f:\Projects\Acti clone\apps\android\app\build\outputs\apk\debug\app-debug.apk'
   ```
3. เปิดแอป **Thacti** บนมือถือ:
   - กด **อนุญาตไมโครโฟน** และกด **เปิด Thacti Bubble** ใน Accessibility Settings
   - ใส่ **Groq API Key** และ **DeepSeek API Key** ในแท็บ *BYOK & ภาษาไทย* → กด **ทดสอบการเชื่อมต่อ**
4. ทดสอบใช้งานจริง:
   - [ ] เปิด LINE / Chrome / Gmail → แตะช่องพิมพ์ → ปุ่มลอย **🎙** ปรากฏด้านขวา (ลากย้ายได้)
   - [ ] **แตะ 1 ครั้ง** เพื่อพูดไทยปนอังกฤษ → แตะซ้ำเพื่อหยุด → ข้อความแทรกผ่าน 3-Tier Injection โดยไม่กดส่ง
   - [ ] **แตะ 2 ครั้ง** เพื่อแปล `TH ↔ EN`, **กดค้าง** เพื่อเลือก 4 ระดับภาษา (`แชท` / `สุภาพ` / `ทางการ` / `Bullet`)
   - [ ] ลากแถบ Notification ลงมาเพิ่ม **Quick Settings Tile (Thacti Bubble)** เพื่อสลับเปิด-ปิดใน 1 แตะ
   - [ ] เปิด **K PLUS / SCB EASY / TrueMoney** หรือช่องกรอกรหัสผ่าน → ยืนยันว่าปุ่มลอย**ซ่อนตัวอัตโนมัติ 100%**
