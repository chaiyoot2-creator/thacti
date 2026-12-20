# Spec & PRD — Phase 2: Android Companion App & Floating Bubble (Native Kotlin + Jetpack Compose)

- **รหัสเอกสาร:** `SPEC-phase2-android` (v1.1 — Approved)
- **วันที่จัดทำ:** 20 ธันวาคม 2026
- **อ้างอิงพื้นฐาน:** [ACTI_ANALYSIS_AND_PERSONAL_APP_BLUEPRINT.md](../ACTI_ANALYSIS_AND_PERSONAL_APP_BLUEPRINT.md) และ [SPEC-phase1-windows.md](SPEC-phase1-windows.md)
- **สถานะ:** `APPROVED` — อนุมัติแล้วเมื่อ 20 ธ.ค. 2026 พร้อมดำเนินการใน [tasks/plan-phase2-android.md](../tasks/plan-phase2-android.md)
- **ชื่อโปรเจกต์:** **Thacti Android** (`app.thacti.android`)

---

## 0. สมมติฐานหลักที่สืบทอดจาก Phase 1 และที่ต้องยืนยัน (Explicit Assumptions)

> โปรดตรวจสอบข้อสมมติฐานต่อไปนี้ หากข้อใดอยากปรับแจ้งได้เลยก่อนเริ่มขั้น `PLAN`:

1. **กลยุทธ์หลักบน Android = Floating Bubble + Quick Settings Tile (ไม่แทนที่คีย์บอร์ดไทยเดิม):**
   - จากการแกะ APK ของ Acti (`v3.1.0.6`, 178 MB) พบว่าคีย์บอร์ด Acti ไม่มีพจนานุกรมไทย/เดาคำ/Swipe Pack จึงสู้ Gboard ไม่ได้ และแบก `libxyzer_rime.so` บวมถึง 82 MB
   - **Thacti Android** จึงออกแบบเป็น **Floating Bubble (`AccessibilityService` overlay)** เพื่อให้คุณยังคงพิมพ์ภาษาไทยบน **Gboard / ManMan / แป้นพิมพ์เดิมที่ถนัด** ได้ 100% แล้วเรียกใช้ **Voice Dictation (Tinglish), แปล `TH ↔ EN`, และ 4 ระดับภาษาไทย** จากปุ่มลอยในทุกแอป (LINE, Messenger, Gmail, Slack, Chrome, Notion)
2. **ความสอดคล้องของ BYOK AI และ Prompt Engine กับ Windows Phase 1 (100% Parity):**
   - ใช้คู่เริ่มต้นเดียวกัน: **Groq Whisper (`whisper-large-v3-turbo`)** สำหรับ STT + **DeepSeek (`deepseek-chat`)** สำหรับ LLM (พร้อมโครงสร้าง Pluggable Adapter รองรับ OpenAI-compatible Endpoint)
   - ใช้ชุดกฎ **Tinglish Preservation**, **Self-Correction**, **4 Thai Register Presets** (`แชท` / `สุภาพ` / `ทางการ` / `Bullet`), โปรไฟล์คำลงท้าย **`ครับ` / `ค่ะ-คะ-นะคะ` / ไม่เติม**, **Auto `TH ↔ EN` (`>= 30%` ไทย)**, และ **Personal Glossary** สูตรเดียวกับ Windows Phase 1
3. **เป้าหมาย Android SDK และขนาด APK:**
   - **`minSdk = 29` (Android 10+)**, **`targetSdk = 35` (Android 15)**, **`compileSdk = 36`** (ตรงกับ `platforms/android-36` และ `build-tools/36.1.0` ที่มีอยู่ในเครื่องแล้ว — ไม่ต้องโหลด Android SDK เพิ่ม!) รองรับ Android 13+ `AccessibilityService.InputMethod.getCurrentInputConnection()` สำหรับ Tier-1 Injection และ Android 14+ Foreground Service `microphone`
   - ขนาด Release APK เป้าหมาย **`<= 12 MB`** (เล็กกว่า Acti XAPK `178 MB` กว่า **14 เท่า**)
4. **Zero Trackers & Strict Transport Security:**
   - **0 Ad/Analytics SDK** (ไม่มี Facebook, TikTok, Firebase, Tencent Beacon)
   - ตั้ง **`cleartextTrafficPermitted="false"`** ใน `network_security_config.xml` และ **`android:allowBackup="false"`** ใน `AndroidManifest.xml`
   - เข้ารหัส API Key ด้วย **Android Keystore (`AES-256-GCM`)** และไม่เก็บไฟล์เสียงลงดิสก์ถาวร

---

## 1. เป้าหมายและขอบเขตผลิตภัณฑ์ (Objective & PRD)

### 1.1 ปัญหาและเป้าหมาย
Acti Android (`v3.1.0.6`) มีช่องโหว่สำคัญสำหรับผู้ใช้ไทย: ขนาดบวม 178 MB, ฝัง Facebook/TikTok/Firebase/Tencent Beacon, เปิด Cleartext HTTP ทั่วแอป, และ **Acti Bubble (`lb1.java`) บล็อกแอปธนาคารไทย = `0` แอป และคีย์เวิร์ดอ่อนไหวภาษาไทย = `0` คำ**

**Phase 2** มีเป้าหมายสร้าง **Thacti Android** ด้วย **Native Kotlin + Jetpack Compose** ที่เล็ก (`<= 12 MB`), เร็ว, ปลอดภัยระดับธนาคารไทย, ใช้งานร่วมกับ Gboard ได้ลื่นไหลทุกแอป, และเตรียมโครงสร้างฐานข้อมูลพร้อมต่อยอด **Serverless LAN/Tailscale Phone Mic & Sync** ใน Phase 3

### 1.2 เรื่องราวผู้ใช้หลัก (Core User Stories)

| รหัส | ผู้ใช้ต้องการ (User Story) | พฤติกรรมที่คาดหวัง |
|---|---|---|
| **AND-01** | แตะปุ่มลอยข้างช่องพิมพ์เพื่อพูดไทยปนอังกฤษแล้วข้อความโผล่ในแชททันที | เมื่อโฟกัสช่องข้อความใน LINE/Chrome/Gmail ปุ่มลอย **Thacti Bubble (52 dp)** จะปรากฏชิดขอบจอ (ลากย้ายตำแหน่งได้): **แตะ 1 ครั้ง** = เริ่มอัดเสียง (แสดงคลื่นเสียงบนปุ่มลอย) → แตะซ้ำเพื่อหยุด → Groq Whisper + DeepSeek Tinglish → แทรกข้อความผ่าน **3-Tier Safe Injection** (Tier 1: API 33+ `commitText`, Tier 2: `ACTION_SET_TEXT`, Tier 3: Clipboard + Toast) โดย**ไม่กดส่งข้อความเอง** |
| **AND-02** | สลับระดับภาษาไทยหรือแปล `TH ↔ EN` อย่างรวดเร็วจากปุ่มลอย | **แตะ 2 ครั้ง** ที่ปุ่มลอย = แปล `TH ↔ EN` ข้อความในช่องพิมพ์ปัจจุบันทันที; **กดค้าง** ที่ปุ่มลอย = เปิด **Action Sheet กะทัดรัด** เพื่อสลับ 4 ระดับภาษาไทย (`แชท` / `สุภาพ ครับ-ค่ะ` / `ทางการ` / `Bullet`), ดูข้อความดิบ/ขัดเกลา, Undo, หรือคัดลอกจาก **15-Minute Recovery** |
| **AND-03** | มั่นใจว่าปุ่มลอยจะหายไปอัตโนมัติในแอปธนาคารไทยและช่องรหัสผ่านทุกชนิด | `ThaiPrivacyGuard` ซ่อนปุ่มลอยและงดอ่านข้อมูลหน้าต่าง **100%** ทันทีเมื่อ: (1) อยู่ในแอปธนาคาร/วอลเล็ตไทย **15+ แอป** (K PLUS, SCB EASY, Krungthai NEXT, KMA, Bualuang, ttb touch, MyMo, BAAC, TrueMoney, ShopeePay, Paotang, Kept, Make by KBank, Dime, CIMB, UOB TMRW) หรือ Password Manager/Authenticator, (2) ช่องเป็น `isPassword` / `isAccessibilityDataSensitive` / `NUMBER` / `PHONE`, หรือ (3) hint/label มีคำอ่อนไหวภาษาไทย/อังกฤษ (`รหัสผ่าน`, `เลขบัตร`, `OTP`, `PIN`, `CVV`, `password`, `card number`) |
| **AND-04** | เปิด-ปิดปุ่มลอยได้ทันทีจาก Quick Settings Tile โดยไม่ต้องเข้าแอป | ลากแถบ Notification ลงมาแล้วแตะ **Thacti Bubble Quick Tile** เพื่อพักหรือเปิดปุ่มลอยชั่วคราวได้ใน 1 แตะ |
| **AND-05** | ตั้งค่า BYOK Keys, โปรไฟล์คำลงท้ายไทย, Glossary, ประวัติ และ Blocklist ได้ครบในแอปเดียว | หน้าจอ Jetpack Compose Material 3 พร้อม Onboarding พาเปิดสิทธิ์ทีละขั้น (Microphone + Accessibility Service), ทดสอบคีย์ Groq/DeepSeek, จัดการคำเฉพาะ, ค้นหาประวัติเสียงย้อนหลัง, และเพิ่ม/ลบแอปใน Blocklist |

### 1.3 ขอบเขตการทำงาน (Phase 2 In-Scope vs Out-of-Scope)

| อยู่ในขอบเขต Phase 2 (In-Scope) | นอกขอบเขต Phase 2 (ยกไป Phase 3–4) |
|---|---|
| - แอป Native Kotlin + Jetpack Compose (`apps/android/`)<br>- **Thacti Floating Bubble** (`AccessibilityService` + `TYPE_ACCESSIBILITY_OVERLAY`) พร้อม Tap / Double-Tap / Long-Press Action Sheet<br>- **3-Tier Safe Injection** (API 33+ `InputMethod.commitText` → `ACTION_SET_TEXT` → Clipboard fallback)<br>- **Thai Banking & Sensitive Field Privacy Guard** (15+ ธนาคาร/วอลเล็ตไทย + Password Managers + คีย์เวิร์ดไทย/อังกฤษ + Password/Number/Phone input types)<br>- `AudioRecord` 16 kHz Mono PCM → In-memory WAV + Foreground Service (`microphone`)<br>- BYOK Router (**Groq Whisper + DeepSeek** + Thai-EN Tinglish / 4 Registers / `TH ↔ EN` / Glossary)<br>- Android Keystore (`AES-256-GCM`) + Room SQLite (Settings, History, Recovery 15m, Glossary, Blocklist)<br>- **Quick Settings Tile** + แอป Companion Settings UI ครบ 4 แท็บ | - QR Pairing, mDNS/Tailscale E2EE Sync & **Phone Mic → Windows PC** *(Phase 3)*<br>- Cross-Device Clipboard & Prompt Sync *(Phase 3)*<br>- Optional Lightweight Android Voice IME *(Phase 4 — หากต้องการเพิ่มภายหลัง)*<br>- Local Offline Whisper/Sherpa-ONNX บนมือถือ *(Phase 4)* |

---

## 2. Capability Map (Phase 0 Decomposition)

Phase 2 แบ่งออกเป็น **5 โมดูลอิสระ (Gradle subprojects หรือ clean package boundaries แบบ Acyclic DAG)**:

| Module ID | หน้าที่ความรับผิดชอบ (Responsibility) | พึ่งพาโมดูล (Depends on) |
|---|---|---|
| `core-storage` | Room SQLite (`settings`, `glossary_terms`, `privacy_blocklist`, `voice_history`), Android Keystore (`AES-256-GCM`) สำหรับ BYOK Keys, In-memory 15-min Recovery Buffer, และ Seed รายชื่อแอปธนาคารไทย 15+ แอป + Password Managers | `—` |
| `audio-engine` | `AudioRecord` 16 kHz Mono (`VOICE_RECOGNITION`), คำนวณระดับเสียง 6-band แบบเรียลไทม์, Pure Kotlin In-memory 16-bit WAV Encoder (zero disk writes), และ `VoiceCaptureForegroundService` (`foregroundServiceType="microphone"`) | `core-storage` |
| `byok-router` | `OkHttp` + `kotlinx.serialization` Adapter สำหรับ **Groq Whisper (`whisper-large-v3-turbo`)** และ **DeepSeek (`deepseek-chat`)**, Thai-EN Prompt Engine (สูตรเดียวกับ Windows Phase 1: Tinglish, Self-Correction, 4 Registers, `ครับ`/`คะ-ค่ะ-นะคะ`, Auto `TH ↔ EN`, Glossary cap 50), และ Connection Tester | `core-storage` |
| `bubble-accessibility` | `ThactiBubbleService` (`AccessibilityService` + `TYPE_ACCESSIBILITY_OVERLAY`), **ThaiPrivacyGuard** (15+ Thai banks, Thai/EN sensitive keywords, password/number/phone check), 3-Tier Safe Text Injector, Draggable Bubble UI + Compact Action Sheet, และ `ThactiQuickTileService` | `core-storage`, `audio-engine`, `byok-router` |
| `companion-ui` | Jetpack Compose Material 3 App: Permission/Onboarding Banner, 4 แท็บหลัก (**BYOK & ภาษาไทย** / **ประวัติ & Recovery** / **คำเฉพาะ Glossary** / **Thai Banking Blocklist**) | `core-storage`, `byok-router`, `bubble-accessibility` |

**ลำดับการพัฒนา (Build Order):**
```text
core-storage ──► [ audio-engine || byok-router ] ──► bubble-accessibility ──► companion-ui
```

---

## 3. Tech Stack & Target Footprint

| เลเยอร์ | เทคโนโลยี & เวอร์ชันเป้าหมาย | เหตุผล |
|---|---|---|
| **Language & Build** | **Kotlin `2.1.x`**, **Gradle `8.11+` (Kotlin DSL)**, **AGP `8.8.x`**, **KSP** | ใช้ Native Android เต็มรูปแบบ ไม่มี Bridge overhead ของ Flutter/RN; เล็กและคุม `AccessibilityService` ได้แม่นยำ |
| **UI Framework** | **Jetpack Compose BOM `2025.02+` + Material 3** | เขียนหน้า Settings/Onboarding สวยงามรวดเร็ว และใช้ Android View น้ำหนักเบาสำหรับ `TYPE_ACCESSIBILITY_OVERLAY` Bubble เพื่อลด RAM ของ Accessibility Service |
| **Local DB & Crypto** | **Room `2.6.x`** + **Android Keystore (`KeyGenParameterSpec` AES-256-GCM/NoPadding)** | เก็บ API Key ด้วย Hardware-backed Keystore ของเครื่อง (ไม่ใช้ `EncryptedSharedPreferences` ที่ถูก deprecate แล้ว) |
| **Networking & JSON** | **OkHttp `4.12.x`** + **`kotlinx-serialization-json 1.8.x`** + Kotlin Coroutines | เบา รวดเร็ว ปลอดภัย รองรับ Multipart upload ไป Groq และ JSON API ไป DeepSeek โดยใช้ขนาดโค้ดน้อยมาก |
| **Audio** | Android `AudioRecord` (16 kHz Mono PCM16) + Pure Kotlin WAV Header/Buffer | ไม่มี Native `.so` บวม (ลดจาก 82 MB ของ Acti เหลือ **0 MB native bloat**!) |
| **Target APK Size** | **Release APK (R8/Minify + Resource Shrinking) `<= 12 MB`** | เล็กกว่า Acti XAPK (`178 MB`) กว่า 14 เท่า และกิน Idle RAM `< 35 MB` |

---

## 4. Commands (Executable Build & Test Commands)

> รันในโฟลเดอร์ `apps/android/` (ใช้ Gradle Wrapper `./gradlew.bat` เพื่อให้เครื่องไม่ต้องติดตั้ง Gradle แยก)

```powershell
# รัน Unit Tests ทั้งหมด (JVM — รวดเร็วไม่ต้องเปิด Emulator)
.\gradlew.bat testDebugUnitTest

# รัน Android Lint ตรวจสิทธิ์ ความปลอดภัย และโค้ด
.\gradlew.bat lintDebug

# Build Debug APK สำหรับติดตั้งทดสอบผ่าน ADB
.\gradlew.bat assembleDebug

# Build Release APK (R8 Minified + Resource Shrink) เพื่อวัดขนาดจริง
.\gradlew.bat assembleRelease

# ติดตั้งลงมือถือ Android ที่เสียบสาย USB (ADB)
adb install -r app\build\outputs\apk\debug\app-debug.apk
```

---

## 5. Project Structure

```text
f:\Projects\Acti clone\
├── docs/
│   ├── SPEC-phase1-windows.md          # Phase 1 (Approved & Built — 2.60 MiB)
│   ├── PHASE1_QA_REPORT.md
│   └── SPEC-phase2-android.md          # เอกสาร Spec/PRD ฉบับนี้
└── apps/
    ├── windows-desktop/                # Phase 1 (เสร็จแล้ว)
    └── android/                        # Phase 2: Native Kotlin + Compose
        ├── build.gradle.kts
        ├── settings.gradle.kts
        ├── gradle.properties
        ├── gradlew.bat
        ├── gradle/wrapper/
        └── app/
            ├── build.gradle.kts
            ├── proguard-rules.pro
            └── src/
                ├── main/
                │   ├── AndroidManifest.xml
                │   ├── res/
                │   │   ├── xml/
                │   │   │   ├── accessibility_service_config.xml
                │   │   │   └── network_security_config.xml   # cleartextTrafficPermitted="false"
                │   │   └── values/strings.xml
                │   └── java/app/thacti/android/
                │       ├── ThactiApp.kt
                │       ├── storage/        # core-storage: Room DB, DAOs, KeystoreVault, ThaiBanksSeed
                │       ├── audio/          # audio-engine: WavEncoder, AudioRecorderEngine, VoiceFgService
                │       ├── ai/             # byok-router: ThaiPromptEngine, GroqSttClient, DeepSeekLlmClient
                │       ├── bubble/         # bubble-accessibility: ThaiPrivacyGuard, SafeTextInjector, ThactiBubbleService, QuickTile
                │       └── ui/             # companion-ui: MainActivity, Settings/History/Glossary/Blocklist Compose screens
                └── test/java/app/thacti/android/
                    ├── storage/KeyMaskingAndSeedTest.kt
                    ├── audio/WavEncoderTest.kt
                    ├── ai/ThaiPromptEngineAndRouterTest.kt   # MockWebServer + 15 Thai-EN Golden cases
                    └── bubble/ThaiPrivacyGuardTest.kt        # ทดสอบธนาคารไทย 15+ แอป + คีย์เวิร์ดไทย + Password/OTP
```

---

## 6. Core Contracts: Thai Privacy Guard & 3-Tier Safe Injection

### 6.1 Built-in Thai Banking, e-Wallet & Security Blocklist (`ThaiPrivacyGuard`)

ตรวจเช็กทุกครั้งที่ `onAccessibilityEvent` เปลี่ยนหน้าต่าง/โฟกัส และอีกครั้งก่อนเริ่มอัดหรือวางข้อความ:

1. **Hard-Blocked Input Types (ปิดปุ่มลอยทันทีทุกแอป):**
   - `node.isPassword == true`
   - Android 14+ (`API 34+`): `node.isAccessibilityDataSensitive == true`
   - `inputType` กลุ่มรหัสผ่าน (`TYPE_TEXT_VARIATION_PASSWORD`, `WEB_PASSWORD`, `VISIBLE_PASSWORD`, `NUMBER_PASSWORD`)
   - `inputType` กลุ่มตัวเลขล้วน / เบอร์โทร (`TYPE_CLASS_NUMBER`, `TYPE_CLASS_PHONE`) — กันเผลอกดในช่องกรอก PIN / OTP / เลขบัญชี
2. **Built-in Thai Banking & e-Wallet Packages (18 แอปไทย + Password Managers):**
   - `com.kasikorn.retail.mbanking.wap` (**K PLUS**), `com.kasikornbank.kplus.sme` (**K PLUS SME**), `com.kasikornbank.make` (**MAKE by KBank**), `com.kasikornbank.kline` (**LINE BK**)
   - `com.scb.phone` (**SCB EASY**), `com.ktb.biz.next` / `ktbcs.netbank` (**Krungthai NEXT**), `com.krungthai.paotang` (**เป๋าตัง / Paotang**)
   - `com.krungsri.kma` (**KMA**), `com.krungsri.kept` (**Kept**), `com.bbl.mobilebanking` (**Bangkok Bank Mobile Banking**)
   - `com.ttbbank.oneapp` (**ttb touch**), `com.gsb.mymo` (**MyMo by GSB**), `com.baac.baacmobile` (**BAAC Mobile**)
   - `th.co.truemoney.wallet` (**TrueMoney**), `com.shopeepay.th` (**ShopeePay TH**), `com.uob.mightymy` / `com.uob.mightyth` (**UOB TMRW TH**), `com.cimbthai.digital` (**CIMB Thai**)
   - Password Managers & 2FA: `com.onepassword.android`, `com.x8bit.bitwarden`, `com.kunzisoft.keepass.free`, `com.google.android.apps.authenticator2`, `com.azure.authenticator`, `com.authy.authy`
3. **Sensitive Field Hints (ไทย + อังกฤษ):**
   - ภาษาไทย: `รหัสผ่าน`, `รหัสผ่านครั้งเดียว`, `เลขบัตร`, `บัตรเครดิต`, `บัตรเดบิต`, `รหัสหลังบัตร`, `เลขบัญชี`, `รหัสพิน`, `เลขประจำตัวประชาชน`
   - ภาษาอังกฤษ: `password`, `passcode`, `pin`, `otp`, `cvv`, `cvc`, `card number`, `credit card`, `verification code`, `security code`

### 6.2 3-Tier Safe Text Injection (`SafeTextInjector`)
1. **Tier 1 (Android 13+ / API 33+ — แม่นยำและรองรับเคอร์เซอร์ที่สุด):** ใช้ `AccessibilityService.inputMethod?.currentInputConnection?.commitText(cleanText, 1)` (ไม่ทับข้อความเดิมในช่องพิมพ์ และรักษาตำแหน่งเคอร์เซอร์)
2. **Tier 2 (Android 10–12 หรือกรณี Tier 1 ไม่พร้อม):** อ่านข้อความเดิม + `textSelectionStart/End` จาก `AccessibilityNodeInfo` แล้วประกอบข้อความใหม่แทรกตรงตำแหน่งเคอร์เซอร์ด้วย `ACTION_SET_TEXT`
3. **Tier 3 (Fallback กรณีแอปปลายทางบล็อก Accessibility Write):** คัดลอกลง `ClipboardManager` (ติด `ClipDescription.EXTRA_IS_SENSITIVE = false` ปกติ) แล้วแสดง Toast/Pill แจ้ง *"คัดลอกแล้ว — แตะวางได้เลย"* พร้อมเก็บใน **15-min Recovery Buffer**
- **กฎเหล็ก:** ตัด `\r\n` ท้ายข้อความและ**ห้ามส่งปุ่ม Enter/Send อัตโนมัติเด็ดขาด**

### 6.3 Bubble Interaction State Machine

```mermaid
stateDiagram-v2
    [*] --> Hidden

    Hidden --> BubbleIdle : "Focus ช่องพิมพ์ที่ผ่าน ThaiPrivacyGuard"
    BubbleIdle --> Hidden : "สลับเข้าแอปธนาคารไทย / ช่อง Password / ปิด Quick Tile"

    BubbleIdle --> Recording : "แตะปุ่มลอย 1 ครั้ง (Tap)"
    BubbleIdle --> Processing : "แตะปุ่มลอย 2 ครั้ง (Double-Tap -> แปล TH<->EN)"
    BubbleIdle --> ActionSheet : "กดค้างปุ่มลอย (Long-Press -> 4 ระดับภาษา / Recovery)"

    Recording --> Hidden : "สลับเข้าแอปต้องห้ามขณะอัด (ยกเลิกทันที)"
    Recording --> Transcribing : "แตะปุ่มลอยเพื่อหยุดอัด"

    Transcribing --> Processing : "ได้ Raw Transcript จาก Groq Whisper"
    Processing --> Injecting : "ได้ผลลัพธ์จาก DeepSeek"
    Injecting --> ActionSheet : "แทรกผ่าน 3-Tier สำเร็จ (แสดงแถบย่อสำหรับปรับโทน/Undo)"

    ActionSheet --> Processing : "เลือก 4 ระดับภาษา / TH<->EN"
    ActionSheet --> BubbleIdle : "ปิดแถบ / แตะนอกกรอบ"
```

---

## 7. Code Style & Engineering Conventions

- **Kotlin:** ใช้ `sealed interface` สำหรับ Domain Errors และ State, Coroutines + `Dispatchers.IO` สำหรับเครือข่าย/DB/Audio, ห้ามใช้ `!!` ในโค้ด Production, ห้าม `Log.d` ค่า API Key หรือข้อความส่วนตัวของผู้ใช้
- **Security:** `AndroidManifest.xml` ต้องมี `android:allowBackup="false"`, `android:networkSecurityConfig="@xml/network_security_config"` (`cleartextTrafficPermitted="false"`), และไม่ขอสิทธิ์ `AD_ID`, `ACCESS_FINE_LOCATION`, `READ_CONTACTS`, หรือ `SYSTEM_ALERT_WINDOW`

**ตัวอย่างสไตล์โค้ด Kotlin (`ThaiPrivacyGuard.kt`):**

```kotlin
sealed interface GuardDecision {
    data object Allowed : GuardDecision
    data class Blocked(val reason: String) : GuardDecision
}

data class NodePrivacySnapshot(
    val packageName: String,
    val isPassword: Boolean,
    val isSensitiveData: Boolean,
    val inputType: Int,
    val hintOrLabel: String,
)

class ThaiPrivacyGuard(
    private val blockedPackages: Set<String>,
    private val sensitiveKeywords: List<String>,
) {
    fun evaluate(node: NodePrivacySnapshot): GuardDecision {
        if (node.isPassword || node.isSensitiveData) {
            return GuardDecision.Blocked("ช่องข้อมูลรหัสผ่าน/อ่อนไหว")
        }
        val pkg = node.packageName.trim().lowercase()
        if (pkg in blockedPackages) {
            return GuardDecision.Blocked("แอปในรายการป้องกัน ($pkg)")
        }
        val labelLower = node.hintOrLabel.lowercase()
        val hit = sensitiveKeywords.firstOrNull { labelLower.contains(it) }
        if (hit != null) {
            return GuardDecision.Blocked("พบคำอ่อนไหว ($hit)")
        }
        return GuardDecision.Allowed
    }
}
```

---

## 8. Testing Strategy

| ระดับการทดสอบ | เครื่องมือ | ขอบเขตที่ต้องทดสอบ |
|---|---|---|
| **JVM Unit Tests** | JUnit 5/4 + `MockWebServer` (`gradlew testDebugUnitTest`) | - `ThaiPrivacyGuardTest`: ทดสอบครบ 18 แอปธนาคาร/วอลเล็ตไทย, 6 Password Managers, คีย์เวิร์ดไทย (`รหัสผ่าน`, `OTP`, `เลขบัตร`), `isPassword`, `TYPE_CLASS_NUMBER`/`PHONE`<br>- `WavEncoderTest`: ตรวจสอบ WAV RIFF header 16 kHz Mono 16-bit + 6-band level meter<br>- `ThaiPromptEngineAndRouterTest`: ทดสอบ 15 เคส Golden Thai-EN (Parity กับ Windows Phase 1) + `MockWebServer` Groq Multipart STT (200/401/cancel) & DeepSeek LLM (200/500/wrapper strip)<br>- `KeyMaskingAndSeedTest`: ทดสอบการมาสก์คีย์ (`gsk_...xxxx` / `sk-...xxxx`) และ Seed ธนาคารไทย |
| **Android Lint** | `gradlew lintDebug` | ตรวจสอบ Permissions, Accessibility config, Hardcoded secrets, Android 14/15 Foreground Service rules |
| **Build & Size Check** | `gradlew assembleRelease` | ยืนยัน R8 Minification ผ่านและไฟล์ APK ขนาด **`<= 12 MB`** |
| **Real-Device Manual QA (ADB)** | ทดสอบบนมือถือ Android จริง | ทดสอบปุ่มลอยใน **LINE, Chrome, Gmail, Keep** + ยืนยันว่าปุ่มลอย**หายตัวอัตโนมัติ**ใน **K PLUS / SCB EASY / TrueMoney** และช่องรหัสผ่าน |

---

## 9. Boundaries (Three-Tier Engineering Rules)

### Always Do
- รัน `gradlew.bat testDebugUnitTest` และ `gradlew.bat lintDebug` ให้ผ่านก่อนปิดทุก Checkpoint
- เก็บ API Key ด้วย **Android Keystore (`AES-256-GCM`)** เท่านั้น และไม่ log ข้อความหรือคีย์ผู้ใช้
- ตรวจ `ThaiPrivacyGuard` ทุกครั้งก่อนแสดงปุ่มลอย, ก่อนเริ่มอัดเสียง, และก่อนแทรกข้อความ
- รักษาความสอดคล้องของ Prompt Engine ไทย-อังกฤษ (Tinglish + 4 Registers + `ครับ`/`คะ-ค่ะ-นะคะ` + Auto `TH ↔ EN`) ให้ตรงกับ Windows Phase 1

### Ask First
- ก่อนเพิ่ม Permission ใหม่ใน `AndroidManifest.xml` (Phase 2 ขอเฉพาะ `INTERNET`, `RECORD_AUDIO`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MICROPHONE`, `POST_NOTIFICATIONS` และ `BIND_ACCESSIBILITY_SERVICE` เท่านั้น)
- ก่อนเพิ่ม Native `.so` library หรือ dependency ขนาดใหญ่ที่ทำให้ APK เกิน `12 MB`

### Never Do
- **ห้าม**ใส่ Facebook SDK, TikTok SDK, Firebase Analytics, Crashlytics, Tencent Beacon หรือ Telemetry ใด ๆ
- **ห้าม**ตั้ง `cleartextTrafficPermitted="true"` หรือ `android:allowBackup="true"`
- **ห้าม**เก็บไฟล์เสียงลง Storage ถาวร และห้ามส่งปุ่ม Enter/Send อัตโนมัติหลังแทรกข้อความ

---

## 10. Success Criteria (เกณฑ์ผ่าน Phase 2)

1. **APK Footprint:** Release APK (`app-release-unsigned.apk` หรือ signed) ขนาด **`<= 12 MB`** (เทียบกับ Acti `178 MB`) และมี **0 native bloat `.so`**
2. **Thai Banking & Privacy Shield:** Unit test ผ่าน 100% สำหรับทั้ง **18 แอปธนาคาร/วอลเล็ตไทย + Password Managers + คีย์เวิร์ดไทย/อังกฤษ + Password/Number/Phone input types** และ `cleartextTrafficPermitted="false"`
3. **Thai-English Parity:** ชุดทดสอบ 15-case Thai-EN Golden Contract & `MockWebServer` (Groq Whisper + DeepSeek) ผ่าน 100% ตรงกับ Windows Phase 1
4. **End-to-End Bubble Flow:** ปุ่มลอยทำงานร่วมกับ Gboard ได้จริง (Tap = อัดเสียง + วางข้อความ, Double-Tap = แปล `TH ↔ EN`, Long-Press = 4 ระดับภาษา / Recovery) พร้อม Quick Settings Tile เปิด-ปิดทันที
5. **Clean Build:** `gradlew.bat testDebugUnitTest`, `gradlew.bat lintDebug`, และ `gradlew.bat assembleDebug` / `assembleRelease` ผ่าน 0 errors

---

## 11. Approved Decisions (ผลการยืนยันและอนุมัติ Spec)

1. อนุญาตติดตั้ง **Temurin JDK 21** คู่ขนานผ่าน `winget` สำหรับ Gradle/AGP 8.x (ไม่กระทบ JDK 25 เดิม)
2. อนุมัติ Spec Phase 2 ครบ 5 โมดูล (`core-storage`, `audio-engine`, `byok-router`, `bubble-accessibility`, `companion-ui`) — ดำเนินการตาม [tasks/plan-phase2-android.md](../tasks/plan-phase2-android.md) และ [tasks/todo-phase2-android.md](../tasks/todo-phase2-android.md)
