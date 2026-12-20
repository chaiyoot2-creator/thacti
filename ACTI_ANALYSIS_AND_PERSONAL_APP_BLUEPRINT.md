# รายงานวิเคราะห์เชิงลึก Acti (OpenActi) ข้ามแพลตฟอร์ม และพิมพ์เขียวการพัฒนาแอปส่วนตัวแบบ Hybrid BYOK (Windows + Android)

- **วันที่จัดทำรายงาน:** 19 ธันวาคม 2026
- **ขอบเขตการตรวจสอบ (Cross-Platform Verification Scope):**
  1. **เว็บไซต์ทางการและ Store Listings (`openacti.com`):** สำรวจครบ 38 หน้าจาก `sitemap.xml`, Live Desktop Release API (macOS `1.0.1.126` & Windows `1.0.1.33`), Google Play Store (`ltd.xyzer.app.bongocat`), และ Apple App Store (`id6745523677`)
  2. **ไบนารี Windows Desktop (`Acti-Setup-1.0.1.33-x64.exe`):** วิเคราะห์แบบ Static Read-Only (SHA-256: `4aea6b5aa2a9e74596c84fddf016f3fbaa0b3c7d2f655fbbcea376e63e2f442b`, 125.35 MB → 444.14 MB unpacked) รวมถึง Craft Anything Deep Mode Triage (`ev_*`), การแกะ `app.asar` และตรวจสอบไบนารี `acti-service.exe`, `acti-ocr.exe`, `glasslens.node`, `main-window-frame.node`
  3. **แพ็กเกจ Android XAPK (`Acti_+Agentic+Keyboard_3.1.0.6_APKPure.xapk`):** วิเคราะห์แบบ Static Read-Only (`versionCode=82`, 177.96 MB) ครอบคลุม Split APKs ทั้ง 3 ไฟล์, `AndroidManifest.xml`, ELF64/JNI ของไฟล์ `.so` ทั้ง 13 ตัว, โครงสร้าง `assets/`, และการ Decompile `classes.dex` + `classes2.dex` (12,148 คลาส) ด้วย JADX 1.5.7
- **ระเบียบวิธีการระบุระดับหลักฐาน (Epistemic Discipline):**
  - **`[Observed]`** — พบโดยตรงจากไบนารี, ไฟล์ XML/Manifest, ELF/PE header, โค้ดที่ Decompile ได้, ทรัพยากรใน `app.asar`, หรือ HTML/JSON ทางการจาก `openacti.com` / Store API
  - **`[Observed — 3rd Party]`** — ข้อมูลจากแหล่งภายนอก (เช่น ราคาแพ็กเกจ AppSumo Lifetime) ที่ไม่ได้แสดงเป็นตารางราคาทางการบน `openacti.com`
  - **`[Derived]`** — คำนวณหรือสรุปเชิงตรรกะโดยตรงจากหลักฐานที่ตรวจพบ (เช่น ผลรวมขนาดไฟล์, สัดส่วนคีย์ภาษาไทย, หรือผลกระทบทางเทคนิคจากการไม่มีโมเดลภาษา)
  - **`[Inferred]`** — ข้อสันนิษฐานเชิงสถาปัตยกรรมหรือพฤติกรรมขณะทำงานที่ประเมินจากหลักฐาน Static (ไม่มีการรันไฟล์โปรแกรมเป้าหมายใด ๆ ทั้งสิ้น)

---

## 1. บทสรุปผู้บริหาร (Executive Summary)

**Acti** (หรือ **OpenActi**, บริษัทแม่ **TypeX Limited** และ **Xyzer Technology Limited** ในฮ่องกง ก่อตั้งโดย Young Wang อดีตทีม Baidu International / Facemoji Keyboard ได้รับเงินทุน Seed \$5.3M นำโดย BITKRAFT Ventures และเข้าร่วมโครงการ Google AI Startups) วางตำแหน่งตัวเองเป็น **"Agentic Keyboard"** รุ่นที่ 4 ที่รวมคีย์บอร์ด, การสั่งงานด้วยเสียง (Smart Voice), ผู้ช่วย AI (Aki), คลิปบอร์ด/สนิปเป็ต (Clips), และเวิร์กโฟลว์สำเร็จรูปกว่า 5,000+ รายการ (**Acts**) ไว้ในทุกช่องพิมพ์ข้อความทั้ง iOS, Android, macOS และ Windows `[Observed]`

อย่างไรก็ตาม เมื่อทำการ **Cross-Verify ระหว่างคำโฆษณาบนเว็บไซต์กับไฟล์ไบนารีจริงของ Windows (`1.0.1.33`) และ Android (`3.1.0.6`)** พบช่องว่างสำคัญหลายประการที่ส่งผลโดยตรงต่อผู้ใช้ชาวไทยและผู้ที่ให้ความสำคัญกับความเป็นส่วนตัว:

### ความจริงจากการแกะไฟล์ vs คำโฆษณาบนเว็บ (Binary Reality vs Marketing Claims)

| ประเด็น | คำโฆษณาบนเว็บ / Store `[Observed]` | ความจริงจากการแกะไบนารี Windows & Android `[Observed]` / `[Derived]` | ผลกระทบต่อผู้ใช้ |
|---|---|---|---|
| **สถาปัตยกรรม Local-First & Offline** | พาดหัวข่าวประชาสัมพันธ์อ้างความเป็น *"local-first"* และโฟกัสความเป็นส่วนตัวสูง | **100% Cloud-Dependent สำหรับ STT, Smart Voice, Translate, Aki และ Acts** — ไม่พบ Whisper, Sherpa-ONNX, llama.cpp, Silero VAD หรือ Local TTS ในทั้งสองแพลตฟอร์มเลย; ซ้ำบน Windows ยังมี **60-minute offline grace window** หากออฟไลน์เกิน 60 นาทีสิทธิ์สมาชิกจะหมดอายุชั่วคราวจนกว่าจะต่อเน็ตใหม่ `[Observed]` | ใช้งานเสียง/AI แบบออฟไลน์ไม่ได้เลย และต้องพึ่งเซิร์ฟเวอร์ `api.openacti.com` ตลอดเวลา |
| **ความเป็นส่วนตัว, โฆษณา และ Telemetry** | ระบุว่าไม่มี Remote Keylogger, ไม่เก็บเสียงพูด, และไม่ขายข้อมูล/ไม่ยิงโฆษณาในส่วน Google API | **Android (`v3.1.0.6`)** ฝัง **Facebook Core SDK** (`AdvertiserIDCollectionEnabled=true`), **TikTok Business SDK (`1.7.1`)**, **Firebase Analytics/Crashlytics/Sessions**, **Tencent Beacon** (`https://otheve.beacon.qq.com/analytics/v2_upload` ซ่อนใน `libpag`), ขอสิทธิ์โฆษณา 6 ตัว (`AD_ID`, `ADSERVICES_*`), และตั้ง **`cleartextTrafficPermitted="true"`** ทั่วทั้งแอป; ส่วน **Windows (`v1.0.1.33`)** ไม่มี Ad SDK ภายนอก แต่เก็บ First-Party Telemetry ใน `events.sqlite` ส่งไป `/api/v4/client/state` โดย**ไม่มีปุ่มปิด (No Opt-Out)** `[Observed]` | ความเป็นส่วนตัวบน Android ต่ำกว่าคำโฆษณาอย่างมาก โดยเฉพาะการเปิด Cleartext HTTP และฝัง Ad/Beacon SDK |
| **การป้องกันแอปธนาคารบน Acti Bubble** | หน้า Play Store และ Privacy Policy ระบุว่า Acti Bubble ซ่อนตัวอัตโนมัติในแอปธนาคารและช่องข้อมูลอ่อนไหว | คลาส `lb1.java` ใน Android บล็อกแพ็กเกจธนาคารแบบ Hardcode 49 แอป (สหรัฐฯ/ยุโรป/จีน/อินเดีย/เกาหลี/บราซิล) และคีย์เวิร์ดบัตรเครดิต 19 คำ (อังกฤษ/จีน) — **มีแอปธนาคารไทย = 0 แอป** (ไม่มี K PLUS, SCB EASY, Krungthai NEXT, KMA, Bualuang, ttb touch, TrueMoney) และ **คีย์เวิร์ดอ่อนไหวภาษาไทย = 0 คำ** `[Observed]` | ผู้ใช้ไทยเสี่ยงที่ Acti Bubble (`AccessibilityService` พร้อม `canRetrieveWindowContent="true"`) จะยังทำงานในแอปธนาคาร/วอลเล็ตไทย |
| **การรองรับภาษาไทย (`th`)** | หน้า `/languages/` ระบุว่าภาษาไทยรองรับทั้ง **Typing** และ **Voice**; Desktop รองรับ 20 ภาษา | **Android** มีเลย์เอาต์เกษมณี (`kbd_thai.xml`) และแปล UI ไทยดี (2,206/2,380 strings) แต่**ไม่มีพจนานุกรมไทย, ไม่มีโมเดลเดาคำไทย, และไม่มี Glide/Swipe Pack ภาษาไทย**ใน APK (`ACTPACK1` Hardcode ไว้แค่ `es`/`fr`, บันเดิลแค่ `en_US` + จีน RIME; ไทยโหลดได้แค่ไฟล์ legacy `language/th.dic` จาก CDN); **Windows** มี UI ไทยแต่หลุดข้อความของ macOS (`Mac`, `Finder`, `Fn key`), `;keyword` ของ Snippets **ห้ามใช้ภาษาไทย (ASCII-only)**, ไม่มี Tone Preset ไทย (มีแต่บุคลิกจีน), และ OCR ไทยพึ่ง Windows OCR Pack `[Observed]` / `[Derived]` | ประสบการณ์พิมพ์และทำงานสองภาษา **ไทย-อังกฤษ** ยังไม่สมบูรณ์ และไม่ได้ออกแบบมารองรับคำทับศัพท์/ระดับภาษาไทย |
| **ขนาดไฟล์และประสิทธิภาพ (Bloat)** | macOS `.dmg` เล็กเพียง 23.8 MB ขณะที่ Windows `.exe` ขนาด 125.35 MB (เว็บไม่ได้แจ้งขนาดหลังติดตั้ง) | **Windows** ใช้ **Electron 44.10.0 + Rust Daemon** กินพื้นที่หลังแตกไฟล์ถึง **444.14 MB** (รวม 50.6 MB Chromium locales, 25.7 MB `dxcompiler.dll`, 20.5 MB licenses, 11.1 MB แอนิเมชันสัตว์เลี้ยง Aki) และ **ไม่ได้ลงนาม Authenticode**; **Android** XAPK ใหญ่ถึง **177.96 MB** เพราะปล่อย **`libxyzer_rime.so` (81.93 MB) แบบ Unstripped Debug Build** ที่มี DWARF debug info เปล่า ๆ มากถึง **~75 MB** `[Observed]` | สิ้นเปลืองพื้นที่ดิสก์/RAM เกินความจำเป็น และไฟล์ติดตั้ง Windows ติดแจ้งเตือน SmartScreen |
| **การสร้างและจัดการ Acts บนเดสก์ท็อป** | เว็บระบุสั้น ๆ ว่า *"Add Acts on your phone; your computer runs them"* | **Windows Desktop เป็น Read/Run-Only อย่างสมบูรณ์** — ไม่สามารถสร้างหรือแก้ไข Acts ได้, ไม่มี Local MCP/Webhook/Script, และตั้งแต่รุ่น `1.0.0.14` ยัง**ตัดฟีเจอร์ Custom AI Quick Actions บนเดสก์ท็อปทิ้ง** (เหลือแต่โค้ดค้างใน `quick_actions.rs`) `[Observed]` | ผู้ใช้ที่ทำงานหลักบน Windows ต้องสลับไปมือถือเพื่อแก้ Prompt/Act ตลอดเวลา |
| **โปรโตคอลเชื่อมต่อข้ามเครื่อง (Phone Link)** | โฆษณา Phone Mic และ Clipboard Sync ข้ามเครื่องระหว่างมือถือกับคอมพิวเตอร์ | **Cross-Check พบความไม่สอดคล้องระหว่างรุ่น (Async Rollout):** Windows `v1.0.1.33` รองรับ Broadcast v2 แบบ **Cloud-Brokered Direct LAN Peer (`acti-lan-peer-v1`, `/v2/lan/prove`)** + Phone Mic RPCs (`/v2/voice/prepare`) แต่ไม่มีสตริง `acti-sealed-v1`; ขณะที่ Android `v3.1.0.6` มี E2EE **`acti-sealed-v1`** (ECDH P-256 + HKDF + AES-256-GCM) และตรวจ JWS `"aud": "acti-lan-peer-v1"` ใน `pze.java` แต่**ยังไม่มี `/v2/lan/prove` และยังส่งข้อมูล/Phone Mic ผ่าน Cloud Relay** ทั้งหมด `[Observed]` / `[Derived]` | แม้มีโครงสร้างความปลอดภัยดี (mTLS/E2EE) แต่ยังผูกติด Cloud Control Plane และยังไม่ใช่ Serverless LAN-first |
| **ราคาและโควตาเครดิต (No BYOK)** | เว็บไม่แสดงตัวเลขเครดิตของ Acti Pro ชัดเจน บอกเพียง "Higher AI credit allowance" (\$9.99/เดือน หรือ \$94.99/ปี) | ไบนารี Windows เผยตัวเลขชัด: **Acti Free** = 10 เครดิต/วัน (หรือ daily free runs), **Acti Pro** = **1,000 AI Credits/เดือน** (ไม่ทบยอด), **Acti Genesis** = ไม่จำกัด; **ไม่มีระบบ BYOK** และใช้ Cloud Proxy ปิดชื่อโมเดล `[Observed]` | จ่ายแพงกว่าการใช้ API Key ส่วนตัว (BYOK) ถึง 2–15 เท่า และเลือกโมเดลที่เก่งภาษาไทยเองไม่ได้ |

**ข้อสรุปเชิงกลยุทธ์สำหรับแอปส่วนตัว:** Acti มีแนวคิด UX ที่ยอดเยี่ยมหลายจุดที่ควรนำมาต่อยอด (เช่น Hybrid Single Dictation Key, 15-min Recovery Buffer, Android Floating Bubble, UIA + Clipboard-Restore Injection, และ Fidelity-Constrained Smart Voice) แต่การสร้าง **แอปส่วนตัวแบบ Hybrid (BYOK Cloud AI + Local-First Storage & LAN/Tailscale E2EE Sync)** บน **Windows (Tauri 2 + Rust)** คู่กับ **Android (Native Kotlin/Compose + Floating Bubble)** จะแก้ปัญหาทุกข้อของ Acti ได้ขาด: ขนาดไฟล์เล็กลง 10–15 เท่า, ไร้ Ad SDK/Telemetry, รองรับ **ไทย-อังกฤษ (Tinglish) + ระดับภาษาไทย + แปลสองทางอัตโนมัติ** เป็นพลเมืองชั้นหนึ่ง, และลดค่าใช้จ่ายจาก \$94.99/ปี เหลือเพียงประมาณ **\$6–\$42/ปี** ตามการใช้งานจริง `[Derived]`

---

## 2. ตารางและรายละเอียดฟังก์ชันการใช้งานครบทุกแพลตฟอร์ม (Complete Feature Inventory & Matrix)

### 2.1 หมวดการพิมพ์, คีย์บอร์ด IME และตัวกระตุ้นคำสั่ง (Input, IME & Triggers)

| ฟีเจอร์ย่อย | Windows Desktop (`v1.0.1.33`) | Android (`v3.1.0.6`) | เว็บไซต์ทางการ / macOS & iOS | สถานะหลักฐาน |
|---|---|---|---|---|
| **ระบบพิมพ์หลัก / Engine** | ใช้คีย์บอร์ดกายภาพของระบบ + ส่งข้อความเข้าแอปปลายทางผ่าน **UIA** และ **SendInput (UTF-16)** หรือ **Clipboard Paste** (`output\router.rs`, `unicode_keys.rs`) | คีย์บอร์ด IME เต็มรูปแบบในโปรเซส `:ime` (`K3IMEService`) ใช้ `libxyzer_k3.so` (Latin/Glide/GMM) + `libxyzer_rime.so` (จีน RIME/OpenCC) + 128 เลย์เอาต์ (`kbd_*.xml`) | iOS v3.1.5 ปรับเครื่องยนต์พิมพ์ใหม่รองรับ 95 ภาษา (94 พิมพ์ / 61 เสียง); macOS v1.0.1 ใช้ cursor injection เช่นเดียวกับ Windows | `[Observed]` |
| **การรองรับพิมพ์ภาษาไทย (`th`)** | UI ไทย 20 ภาษา (`th-CozAaAX3.js` + `th-DDIVxtra.js`); React input กัน IME composition (`isComposing \|\| keyCode === 229`) | มีเลย์เอาต์เกษมณี 4 แถว (`kbd_thai.xml`, `LAYOUT_THAI = 69`) + UI ไทย (2,206/2,380 strings) **แต่ไม่มีพจนานุกรมไทย/เดาคำ/Glide ใน APK** (`ACTPACK1` มีแค่ `es`/`fr`, ไทยตกไปโหลด `language/th.dic` แบบ legacy) | `/languages/` ระบุสั้น ๆ ว่า Thai = Typing Supported (ไม่แยกความต่างระหว่างเลย์เอาต์กับ Neural Prediction) | `[Observed]` / `[Derived]` |
| **Global Shortcuts & Chords** | `Left Ctrl` (Dictation), `Alt+Space` (Acti AI), `Alt+C` (Screenshot), `Alt+V` (Clipboard), `Alt+S` (Snippets), `Alt+A` (Act); รองรับ **Two-Key Chords** (กดปุ่มแรกค้าง+ปุ่มสอง เช่น `O+P`) ยกเว้น Dictation | ไม่มี Global Hotkey แบบ PC แต่มี **Trigger / Skill Keys** (ผูก Act เข้ากับปุ่มตัวอักษรแล้วกดค้างเพื่อรัน) และปุ่มสลับโหมด `Type` / `Act` บนแถบด้านบน | เว็บ `/desktop/` ยังแสดงคีย์ลัด macOS (`Fn`, `⌥ Space`, `⌥ A`, `⌥ ⇧ A`, `⌥ Enter`, `⌃ ⌥ Space`) เป็นหลัก | `[Observed]` |
| **Radial Wheel / Gesture Trigger** | **Mouse Shake** เปิด **Desktop Feature Wheel** (สูงสุด 6 ช่อง: Acti AI, Translate, Dictation, Screenshot, Clipboard, Snippets, Acts) เลือกได้ระหว่าง *Shake to trigger* หรือ *Shake, then click* | **Acti Wheel** (แทนที่ Acti Bar เดิม): กดค้าง **Spacebar** แล้วลากนิ้วเลือกได้ **5 ช่อง** (`space_ai`, `voice`, `clipboard`, `ask_aki`, หรือ My Acts) | เอกสารทั้งเว็บและไบนารีตรงกัน (บนมือถือ Swipe Spacebar เลือกได้แค่อย่างเดียวระหว่างเลื่อนเคอร์เซอร์หรือสลับภาษา) | `[Observed]` |
| **การอ่านข้อความที่เลือก (Context Capture)** | อ่านผ่าน **Windows UIA** (`TextPattern`, `TextPattern2`, `ValuePattern`, รองรับ Chromium/WinUI) ก่อน หากไม่ได้จึงจำลอง `Ctrl+C` พร้อม Snapshot/Restore คลิปบอร์ด (`selection_copy.rs`) | ใน IME อ่านผ่าน `InputConnection.getSurroundingText()`; ใน Acti Bubble อ่านผ่าน `AccessibilityService` (`o08.java`) | ระบุว่าส่ง Active App + ข้อความรอบเคอร์เซอร์ไปช่วยความแม่นยำของ AI | `[Observed]` |

### 2.2 หมวดเสียงพูด, Smart Voice และการแปลภาษา (Voice, Smart Voice & Translation)

| ฟีเจอร์ย่อย | Windows Desktop (`v1.0.1.33`) | Android (`v3.1.0.6`) | เว็บไซต์ทางการ / macOS & iOS | สถานะหลักฐาน |
|---|---|---|---|---|
| **ท่อส่งเสียงและ ASR (Audio Pipeline)** | **WASAPI** (Pre-warmed + MMCSS real-time + Audio Ducking) → **Media Foundation AAC (`AACMFTEncoder`)** → WebSocket `wss://api.openacti.com/api/v5/voice-input/stream-v2` | **`AudioRecord`** (16 kHz Mono PCM, `VOICE_RECOGNITION`) + 6-band FFT ทำกราฟคลื่น → **`MediaCodec` AAC (`audio/mp4a-latm`)** → WebSocket `/api/v5/voice-input/stream-v2` | ระบุว่าเป็น Cloud ASR + 1 Logical LLM Call + Deterministic Code Normalization | `[Observed]` |
| **โหมด Hybrid Dictation Key** | ปุ่มเดียว (`Left Ctrl`) ทำได้ 2 แบบตั้งแต่ `v1.0.1.33`: **Tap `<1s`** = อัดต่อเนื่องจนกดซ้ำ, **Hold `>1s`** = พูดค้างแล้วปล่อย, `Esc` = ยกเลิก | โหมด **Speak-First**: กดไมค์พูดก่อน แล้วค่อยเลือก **Transcribe** หรือ **Translate** หลังพูดจบ | macOS ใช้ `Fn` พฤติกรรมเดียวกับ Windows v1.0.1 | `[Observed]` |
| **ระดับการขัดเกลา (Polish Tiers)** | รองรับ **4 ระดับ (`tier1`..`tier4`)** + Dictation with Emoji + Keep Terminal Punctuation | รองรับ `polishTier` (Raw / Clean / Smart) + **Custom Dictation Prompt** (`voice_settings_v2_custom_prompt`) + Dictation with Emoji (`dictation_with_emoji`) | เว็บระบุ **Raw / Clean / Smart / Custom** (Custom เน้นหน้า Desktop แต่ใน Android ก็มี Custom Prompt แล้ว) | `[Observed]` |
| **การแปลเสียงพูดและข้อความ (Translation)** | สลับภาษาปลายทาง**สดระหว่างกดปุ่มอัดเสียงค้าง**ได้บน Dictation Island (ค่าตั้งต้น 17 ภาษา รวม `th` และดึงเพิ่มจาก `/api/v5/voice-input/target-languages`); มี Quick Translate สูงสุด 5 ภาษา + หน้าต่าง **"Translate as you type"** | รองรับแปลเสียงผ่าน `target_language` (ดึงรายการจาก `/spoken-languages` & `/target-languages` โฆษณาว่า 100+ ภาษา) + Favorite Languages / Auto-detect | เว็บระบุ 61 ภาษาสำหรับ Voice Input; Act สำเร็จรูปชื่อ *Understand Any Language* บังคับแปลเข้าอังกฤษ (`into English`) | `[Observed]` |
| **Offline STT / Local VAD / TTS** | **ไม่มีเลย** (`0` hits สำหรับ Whisper, ONNX, Sherpa, llama, SAPI, `SpeechSynthesizer`) | **ไม่มีเลย** (Silence/Endpointing, STT และ Polish อยู่ฝั่ง Cloud ทั้งหมด) | เว็บยืนยันว่า Voice/AI ต้องต่ออินเทอร์เน็ต | `[Observed]` |
| **ประวัติเสียงและสถิติ (History & Insights)** | เก็บประวัติข้อความ Local สูงสุด **100 รายการ** (ไม่เก็บไฟล์เสียง) + **15-min missed-field recovery buffer** + ซิงก์เสริมผ่าน `/api/v4/voice-history/items*` และสถิติ WPM `/api/v4/voice-input/insights` | ซิงก์ประวัติเสียง (`/api/v5/voice-history/items`, `/recover`, `/retry`) และสถิติ WPM/เวลาที่ประหยัดได้ (`/api/v4/voice-input/insights`) | เว็บระบุว่าประวัติเสียงเก็บแบบ Local text-only (แต่ไบนารีเผยว่ามี API ซิงก์ประวัติเสียงขึ้น Cloud แบบ Opt-in) | `[Observed]` |

### 2.3 หมวด Acti Bubble และหน้าต่างซ้อนทับ (Acti Bubble & Desktop Overlays)

| ฟีเจอร์ย่อย | Windows Desktop (`v1.0.1.33`) | Android (`v3.1.0.6`) | เว็บไซต์ทางการ / macOS & iOS | สถานะหลักฐาน |
|---|---|---|---|---|
| **Floating Trigger / Overlay** | **Docked Dictation Island (`hud.html`)** เกาะขอบจอ 4 ด้าน + **Glassmorphic Wheel (`glasslens.node`)** ใช้ DXGI Desktop Duplication + HLSL Shader + DirectComposition ทำเอฟเฟกต์กระจกเบลอแม้ปิด Transparency ของ Windows | **Acti Bubble (`BallAccessibilityService`)** ปุ่มลอย 56 dp (`TYPE_ACCESSIBILITY_OVERLAY`) ใช้งานร่วมกับ Gboard/SwiftKey ได้: แตะ 1 ครั้ง = Dictation, แตะ 2 ครั้ง = Ask Aki, กดค้าง = Radial Wheel; มีโหมด *"Always show"* | Play Store ระบุเป็นฟีเจอร์ Beta (ปิดเป็นค่าเริ่มต้น); iOS ไม่มีเพราะข้อจำกัด Sandbox | `[Observed]` / `[Inferred]` |
| **การแทรกข้อความแบบปลอดภัย (Safe Injection)** | ใช้ `SendInput` (UTF-16) ตรวจผลผ่าน UIA หรือสลับไป Clipboard Paste (รองรับ Terminal); **ไม่กด Enter เองเด็ดขาด** และเช็ก `CurrentIsPassword` | **3-Tier Injection (`o08.java`):** (1) API 33+ ใช้ `AccessibilityService.getInputMethod().getCurrentInputConnection().commitText()` พร้อมตรวจ `getSurroundingText()` ก่อน-หลัง; (2) Fallback `ACTION_SET_TEXT`; (3) Fallback คัดลอกลง Clipboard + แจ้งเตือน | เว็บระบุว่ารองรับ Terminal, WeChat และไม่พิมพ์ลงช่องรหัสผ่าน | `[Observed]` |
| **Aki Mascot / Desktop Pet** | **Aki Desktop Pet (`pet.html`)** แสดงเป็นค่าเริ่มต้น (โหมด Full/Compact, ขยาย 80%–120%, แถบเครื่องมือติดตัว) มี **15 สถานะ Lottie** (`01_idle`..`15_attention`) ตอบสนองต่อเมาส์/สถานะอัปเดต/โควตา กินพื้นที่ **11.07 MB** (~50% ของ `app.asar`) | แอนิเมชัน Aki 10 สถานะ Lottie (`assets/aki/`) + 85 เฟรม WebP (`turn_00..84.webp`) + Tencent `libpag` สำหรับหน้า Onboarding/UI | เว็บกล่าวถึง Aki ในฐานะ AI companion แต่ไม่เน้นว่าบน Windows มี Desktop Pet กินพื้นที่กว่า 11 MB | `[Observed]` |
| **การป้องกันช่องข้อมูลอ่อนไหว (Sensitive Field Guard)** | เช็ก UIA `CurrentIsPassword` + เคารพ Windows Clipboard Privacy Formats (`ExcludeClipboardContentFromMonitorProcessing` ฯลฯ) **แต่ไม่มี Per-App Blocklist** | `lb1.java` บล็อก `isAccessibilityDataSensitive()`, `isPassword()`, ช่อง `NUMBER`/`PHONE` ทั้งหมด, คีย์เวิร์ดบัตร 19 คำ (EN/ZH), และ 49 แอปธนาคารต่างประเทศ (**0 ธนาคารไทย, 0 คำไทย**) | เว็บโฆษณาว่า *"automatically hides in banking apps"* โดยไม่ระบุว่าไม่ครอบคลุมธนาคารไทย | `[Observed]` |

### 2.4 หมวด AI, Acts, เวิร์กโฟลว์ และการเชื่อมต่อแอป (AI Acts, Workflows & Connectors)

| ฟีเจอร์ย่อย | Windows Desktop (`v1.0.1.33`) | Android (`v3.1.0.6`) | เว็บไซต์ทางการ / macOS & iOS | สถานะหลักฐาน |
|---|---|---|---|---|
| **Acti AI / Ask Aki** | หน้าต่างลอย `Alt+Space` แนบข้อความที่คลุมอัตโนมัติ, พิมพ์ `@` อ้างอิง Clipboard/Snippet, แนบรูปได้สูงสุด **4 รูป**, พรีวิวลิงก์ (มี SSRF private-IP block), กดค้างพูดคำสั่ง, แปลง **LaTeX เป็น Unicode Math** (`math_text\parser.rs`) | ปุ่ม Aki แยกบนแถบเครื่องมือ + โหมด **Enhanced Command** (ค้นเว็บ/ข้อมูลล่าสุด ช้ากว่าแต่ลึกกว่า) + แชตสร้าง/รันงานผ่าน `/api/v5/chat/sessions/*` | เว็บระบุ Ask AI ด้วยเสียง (`Fn+⌘`) หรือพิมพ์ (`⌥ Space`) พร้อม Multi-result picker | `[Observed]` |
| **การสร้างและแก้ไข Acts (Authoring)** | **ทำไม่ได้ (Read/Run-Only!)** — ข้อความในโค้ดระบุชัด *"The desktop app can only run Acts"*; แม้แต่ Legacy Custom AI Quick Actions ก็ถูกถอดออกจาก UI ในรุ่น `1.0.0.14` | **ทำได้ครบวงจร** ผ่าน **Acti Agent** (`HomeV2Activity`, `ChatV2Activity`, `ActV2EditActivity`), แก้ไข/Remix, เผยแพร่ขึ้น Community, และดูกราฟ DAG ผ่าน WebView (`Cytoscape.js + Dagre` ใน `SkillGraphActivity`) | เว็บระบุว่า *"Add Acts on your phone; your computer runs them"* | `[Observed]` |
| **การรัน Acts และ Human-in-the-Loop** | รันผ่าน SSE Stream (`/api/v5/acts/{id}/runs/stream`, `/continue/stream`, `/cancel`) รองรับหน้าต่างยืนยันก่อนรันเครื่องมือภายนอก (`pending_confirmation`), ผลลัพธ์แบบ Replace / Append / Preview | รันผ่าน `as.java` รองรับ `capability.call`, `model.tool_use`, Multi-block output, และ `pending_confirmation` พร้อมเวลาหมดอายุ RFC-3339 (`/auth-settle`, `/auth-dismiss`) | เว็บยืนยันว่าไม่ส่งข้อความแทนผู้ใช้โดยอัตโนมัติ และขออนุมัติก่อนสั่งงานแอปที่เชื่อมไว้ | `[Observed]` |
| **300+ Connectors & Local Tools** | **0 Local Connectors / 0 MCP** — ตัวเชื่อมต่อทั้งหมดรันบน Cloud SkillHub ของ Acti เท่านั้น | **Cloud OAuth ผ่าน Nango** (`/api/v5/skillHub/tools/auth/nango/init`, callback `openacti://openacti.com/tool-auth/callback`) + **4 Local `DeviceNode` Handlers** บนเครื่อง (`device.calendar.create`, `device.clipboard.write`, `device.maps.route_ab`, `device.maps.search_nearby`) | เว็บระบุ 300+ integrations (Gmail, Slack, Notion, Google Calendar/Meet, Calendly + Built-in Search/Finance/Maps/Weather) ผ่าน 3rd-party OAuth infrastructure | `[Observed]` |

### 2.5 หมวดคลิปบอร์ด, สนิปเป็ต, จับภาพหน้าจอ และ OCR (Clips, Snippets & OCR)

| ฟีเจอร์ย่อย | Windows Desktop (`v1.0.1.33`) | Android (`v3.1.0.6`) | เว็บไซต์ทางการ / macOS & iOS | สถานะหลักฐาน |
|---|---|---|---|---|
| **Clipboard History & Snippets** | แยกถาดด้านล่าง 2 ตัว: **Clipboard (`Alt+V`)** และ **Snippets (`Alt+S`)** เก็บข้อความ/รูป/ไฟล์ พร้อมไอคอนแอปต้นทาง, ปักหมุด, ค้นหา, แท็กจัดลำดับได้, สูงสุด **2,000 Unicode code points/snippet**, ไฟล์เดี่ยวสูงสุด **30 MB** / แคช **2 GB LRU** | แท็บคู่ในคีย์บอร์ด (`Clipboard` / `Snippet`) บน `ClipsDatabase` (Room), กรอง Text/Links/Images, ปัดซ้ายบันทึก/ปักหมุด, ตั้งวันหมดอายุ (1/3/7/30 วัน), และ `ContentObserver` จับภาพ **Screenshot ล่าสุด** มาแสดงทันที | ตรงกัน (บน Android มี Quick Send latest screenshot card) | `[Observed]` |
| **Template Variables & Text Expansion** | รองรับ **ตัวแปรใน Snippet** (`clips-variables.html`, ใช้กับ `@` ใน Acti AI ได้ด้วย) + ขยายคำอัตโนมัติ `;keyword` หรือกดคีย์ลัด — **แต่คีย์เวิร์ดบังคับ ASCII-only (`[A-Za-z0-9_-]`, สูงสุด 32 ตัว)** ทำให้พิมพ์ตอนคีย์บอร์ดไทยไม่ได้ | รองรับการบันทึก Title + Abbreviation Shortcut เพื่อขยายข้อความในคีย์บอร์ด | เว็บระบุ Shortcut Expansion (`⌥ Enter` บน Mac) แต่ไม่แจ้งข้อจำกัด ASCII-only | `[Observed]` |
| **Screen Capture, Markup, OCR & QR** | จับภาพเลือกพื้นที่ + เครื่องมือวาด **กรอบ/ลูกศร/ปากกา/เบลอพิกเซล/ข้อความ** + **Scrolling Capture** ต่อภาพยาว + **Local OCR 100%** ผ่านโปรเซสแยก `acti-ocr.exe` (`Windows.Media.Ocr.OcrEngine`) + **Local QR Decoder** (`quircs 0.10.3`) | ไม่มี Screen Region OCR (มีเฉพาะกล้องสแกน QR จับคู่เครื่องด้วย CameraX + Google ML Kit `libbarhopper_v3.so` และตัวจับภาพ Screenshot จากคลังภาพ) | เว็บระบุ AI Screenshot / On-Device OCR (Mac `⌥ ⇧ A` & Windows multi-DPI) แต่ไม่แจ้งว่า Windows OCR ไทยต้องลง OS Thai OCR pack เอง | `[Observed]` / `[Inferred]` |

### 2.6 หมวดเชื่อมต่อข้ามอุปกรณ์ (Cross-Device Bridge, Phone Mic & Sync)

| ฟีเจอร์ย่อย | Windows Desktop (`v1.0.1.33`) | Android (`v3.1.0.6`) | เว็บไซต์ทางการ / macOS & iOS | สถานะหลักฐาน |
|---|---|---|---|---|
| **การจับคู่ (Pairing & Identity)** | สร้าง QR Code PKCE (`/api/v4/secure/device-link/start`) + คีย์ประจำเครื่องใน **Windows CNG TPM** (fallback Software KSP) เพื่อรับใบรับรอง mTLS (`/v1/identity/challenge`, `/credentials`, `/trust-bundle`) | สแกน QR ด้วย ML Kit → `/api/v5/secure/device-link/inspect` + `/approve` + สร้างคีย์ประจำเครื่องใน **Android Keystore** + ตรวจ JWS (`pze.java`, `"aud": "acti-lan-peer-v1"`) | ระบุการล็อกอิน/จับคู่ผ่าน QR Code ด้วยแอปมือถือ | `[Observed]` |
| **ช่องทางส่งข้อมูล (Transport & Encryption)** | **Broadcast v2 Hybrid:** ควบคุมผ่าน Cloud WebSocket (`/api/v4/desktop-broadcast/v2/control/stream`) + **Direct mTLS LAN Fast Path (`acti-lan-peer-v1`, `/v2/lan/prove`)** + Cloud Relay Fallback (`/v2/events/*`, `/v2/deliveries/*`) — **ไม่พบสตริง `acti-sealed-v1`** ใน `acti-service.exe` | **100% Cloud Relay ในรุ่น `3.1.0.6`** ผ่าน `/api/v4/desktop-broadcast/v2/control/stream` & `/v1/*` (ไม่มี `/v2/lan/prove`, ไม่มี mDNS/WebRTC) แต่**มี E2EE `acti-sealed-v1`** (ECDH P-256 + HKDF-HMAC-SHA256 + AES-256-GCM ใน `cp2.java`) สำหรับ Clipboard/Images | เว็บไม่ได้เปิดเผยสถาปัตยกรรม Broadcast v2; ระบุว่า Clipboard Sync เปลี่ยนเป็น **ปิดโดยค่าเริ่มต้น (Opt-In)** ตั้งแต่ Desktop v1.0.1 | `[Observed]` / `[Derived]` |
| **Phone Mic (มือถือเป็นไมค์ให้คอม)** | รับคำสั่ง Lifecycle RPC (`/v2/voice/prepare`, `/freeze`, `/heartbeat`, `/release`, `/cancel`, `/get`) และฉีดข้อความที่ถอดเสียงแล้วลงเคอร์เซอร์ผ่าน UIA/Output Router พร้อม `desktop_ledger.sqlite` กันข้อความซ้ำ | `PhoneMicActivity` + `ze9.java`: อัดเสียง 16kHz AAC → ส่ง Cloud STT (`c4d.java`) → Cloud ส่งข้อความที่ขัดเกลาแล้วต่อไปยังเป้าหมาย (`desktop_voice_target:`) — **ไม่ได้สตรีมเสียงสดตรงเข้า PC** | โฆษณาว่า *"Whisper on your phone. Polished text on your computer."* | `[Observed]` / `[Derived]` |

### 2.7 หมวดบัญชี, การชำระเงิน, ความเป็นส่วนตัว และ Telemetry (Auth, Billing, Privacy & Telemetry)

| ฟีเจอร์ย่อย | Windows Desktop (`v1.0.1.33`) | Android (`v3.1.0.6`) | เว็บไซต์ทางการ / macOS & iOS | สถานะหลักฐาน |
|---|---|---|---|---|
| **การยืนยันตัวตน (Auth)** | Browser OAuth (`openacti-win://`) + QR PKCE Device Link; เก็บ Token ด้วย **Windows DPAPI** (`CryptProtectData`); Email OTP ถูกคอมไพล์ไว้แต่**ปิดกั้นไม่ให้ใช้**ใน `bridge-handlers.ts` | Google Sign-In (Credentials + Legacy), Apple Sign-In (WebView), Email OTP (`/api/v5/user/requestCode` + `/login`), Guest + Migration | รองรับบัญชีเดียวข้ามทุกอุปกรณ์ | `[Observed]` |
| **แพ็กเกจและการเก็บเงิน (Billing)** | Stripe Web Checkout (`account.openacti.com/subscription/`), Redeem Code 6 หลัก; แสดงสิทธิ์ **Free** (daily runs) / **Pro** (**1,000 credits/เดือน**) / **Genesis** (Unlimited); **Offline grace 60 นาที** | **RevenueCat (`10.21.0`) + Google Play Billing (`8.3.0`)** + WebView `sub.openacti.com` + Activation Code + **AppSumo Lifetime Tier (`APPSUMO`)** | Free = \$0 (10 credits/วัน, เสียงฟรี), Pro = **\$9.99/เดือน หรือ \$94.99/ปี** (US App Store IAP); AppSumo \$59–\$399 `[Observed — 3rd Party]` | `[Observed]` |
| **การเข้ารหัสทราฟฟิก (Transport Security)** | HTTPS/TLS (`rustls`/`schannel`) + **Application-layer RSA+AES Envelope (`tpx.rs`, `request_security_v1`)** | HTTPS/WSS + `tpx` references แต่ **`network_security_config.xml` ตั้ง `cleartextTrafficPermitted="true"`** ทั่วทั้งแอป | Privacy Policy ระบุว่าเข้ารหัสข้อมูลระหว่างส่ง | `[Observed]` |
| **Telemetry & Ad Trackers** | **ไม่มี 3rd-party tracker** (0 Firebase/Sentry/PostHog) แต่มี First-Party Queue `events.sqlite` → `/api/v4/client/state` (**ไม่มีปุ่ม Opt-Out**) | **Facebook SDK** (`AdvertiserIDCollectionEnabled=true`), **TikTok Business SDK**, **Firebase Analytics/Crashlytics/Sessions**, **Tencent Beacon** (`otheve.beacon.qq.com`), + First-Party `AnalyticsDatabase` | เว็บ `openacti.com` ใช้ Google Analytics + **Microsoft Clarity** session replay; Privacy Policy ระบุกว้าง ๆ ว่าเก็บ diagnostics/analytics/attribution | `[Observed]` |

### 2.8 ฟีเจอร์ซ่อนเร้น, รุ่นทดสอบ และโค้ดค้างจากอดีต (Hidden, Beta & Legacy Features)

1. **ร่องรอยชื่อดั้งเดิมและสภาพแวดล้อม Dev `[Observed]`:** พบโดเมน `https://api-dev.typex.cc`, `https://account-dev.typex.cc`, `https://api-dev.acti.com`, ชื่อแพ็กเกจ Android `ltd.xyzer.app.bongocat`, และ IPC action `com.crypto.future.keyboard3.BIND_REMOTE_IME` รวมถึงตัวแปร `ACTI_ENV` (`online`/`test`/`debug`) และ `ACTI_DEBUG_RECORDING_LIMIT_SECONDS` บน Windows
2. **Email OTP ที่ถูกปิดตายบน Windows `[Observed]`:** โค้ด Rust มี `crates\acti-core\src\auth\email_login.rs` ครบชุด แต่ Electron `src/bridge-handlers.ts` สั่ง `return void 0` เพื่อบังคับใช้เฉพาะ QR/Browser OAuth
3. **Legacy Custom Quick Actions & บุคลิกจีนที่ถูกลบจาก UI `[Observed]`:** โค้ด `acti-core\src\ai\quick_actions.rs` ยังหลงเหลือรายการ Persona แบบจีน เช่น *Li Bai, Su Shi, Elon Musk, Taiwan Mandarin, Hong Kong Cantonese* (แต่ไม่มีภาษาไทย)
4. **การรองรับ Linux Desktop ใน Phone Mic `[Observed]`:** พบสตริง `phone_mic_device_linux = Linux PC` ใน `strings.xml` ของ Android แม้บนเว็บทางการยังไม่มีหน้าดาวน์โหลด Linux
5. **Unshipped Native TCP Diagnostics `[Observed]`:** คลาส `DesktopTcpInfoTrace.java` บน Android ประกาศ JNI `readNative`/`receiveNative`/`sendNative` เพื่ออ่าน Linux `TCP_INFO` แต่ไม่มีไฟล์ `.so` ใดส่งออกสัญลักษณ์นี้
6. **AppSumo 5-Star Review Gating & Onboarding A/B Tests `[Observed]`:** คลาส `zo9.java` มีแฟล็ก `appsumoFiveStarReviewed` / `showAppsumoReviewCard` และ `er8.java` รองรับ A/B Testing ของหน้า Onboarding จากเซิร์ฟเวอร์
7. **ระบบ Neural Pack `ACTPACK1` ที่เปิดให้แค่ 2 ภาษา `[Observed]`:** โครงสร้างดาวน์โหลดแพ็กเกจภาษาอัจฉริยะใน `qb7.java`/`wb7.java` ถูก Hardcode ไว้เฉพาะภาษาสเปน (`es-20261206-v4.zip`) และฝรั่งเศส (`fr-20261206-v2.zip`) เท่านั้น (นอกเหนือจาก `en_US` ที่ฝังมาและ `ja_JP` แบบแยก)

---

## 3. เจาะลึกสถาปัตยกรรมและเทคโนโลยีของ Acti ต้นฉบับ

### 3.1 สถาปัตยกรรม Windows Desktop (`v1.0.1.33`) `[Observed]`
Acti สำหรับ Windows ไม่ใช่แอป Electron ล้วน และไม่ใช่ Tauri แต่ใช้สถาปัตยกรรม **2-Tier Hybrid (Hardened Electron UI + Rust Core Service)** เพื่อดึงความสามารถระดับระบบปฏิบัติการจาก Rust โดยยังใช้ React สร้างหน้าต่าง UI ที่ซับซ้อน:

- **ตัวติดตั้ง (`Acti-Setup-1.0.1.33-x64.exe`, 125.35 MB):** เป็น Custom Rust Direct2D GUI Bootstrapper (`crates\acti-setup`) ที่ฝัง NSIS v3.04 stub (177 KB) และไฟล์บีบอัด 7-Zip LZMA2/BCJ2 (123.83 MB, 77 ไฟล์) ไว้ในส่วน `.rdata` ติดตั้งแบบ User-scope (`%LOCALAPPDATA%\Acti\`) โดยไม่ต้องขอสิทธิ์ Admin แต่**ไม่ได้เซ็น Authenticode**
- **UI Shell (`Acti.exe` 245.79 MB + `app.asar` 22.33 MB):** รัน **Electron 44.10.0 (`Chrome/152`) + React/Vite** จัดการหน้าต่าง 11 แบบ (`index`, `panels`, `hud`, `pet`, `status-menu`, `clips-tray`, `clips-editor`, `clips-image`, `clips-variables`, `capture-scroll`, `update`) โดยเสริมความปลอดภัยเข้มงวด (`contextIsolation: true`, `sandbox: true`, `nodeIntegration: false`, บล็อก external request ทั้งหมดใน `webRequest`) และจำกัด IPC เหลือ 4 ช่องทาง (`acti:get-store`, `acti:dispatch`, `acti:store`, `acti:hud-level`) เพื่อสื่อสารกับ Rust ผ่าน **NDJSON JSON-RPC 2.0 บน stdio** ซิงก์สถานะผ่าน **28 Reactive Stores**
- **Core Daemon (`resources\acti-service.exe`, 35.05 MB):** เขียนด้วย **Rust** (242 ไฟล์ `.rs`, 95 crates เช่น `tokio`, `reqwest`, `tungstenite`, `rusqlite`, `rustls`, `windows 0.62`, `quircs`) รับผิดชอบงานหนักทั้งหมด: Global Low-Level Hooks, UIA Selection/Injection, WASAPI + Media Foundation AAC, SQLite (`desktop_ledger.sqlite`, `events.sqlite`), Broadcast v2, และเครือข่ายทั้งหมด
- **โมดูลเสริมเฉพาะทาง:**
  - `resources\acti-ocr.exe` (321.5 KB, Rust): โปรเซสลูกที่ถูกเรียกใช้และสั่ง Kill แยกต่อครั้งเพื่อกัน WinRT `Windows.Media.Ocr.OcrEngine` ค้าง
  - `resources\glasslens.node` (535.6 KB, C++/WinRT N-API): จับภาพพื้นหลังผ่าน DXGI Desktop Duplication + HLSL Shader + DirectComposition เพื่อทำเอฟเฟกต์กระจกหักเหแสง ("Liquid Glass")
  - `resources\main-window-frame.node` (274.4 KB, C++ N-API): จัดการ Frameless Window Chrome และ DWM hit-testing
- **Auto-Updater:** ตรวจสอบอัปเดตพื้นหลังจาก `/api/v5/desktop/updates/` และตรวจ **SHA-256 + Ed25519 Signature** ด้วย Public Key ที่ฝังไว้ก่อนรันไฟล์ติดตั้งใหม่ `--updated`

### 3.2 สถาปัตยกรรม Android (`v3.1.0.6`) `[Observed]`
Acti สำหรับ Android เป็น **Native Kotlin (`2.3.21`) + Jetpack Compose** (สำหรับหน้าจอแอปหลัก v2) ผสมผสานกับ **Android View/XML** (สำหรับคีย์บอร์ด IME) โดยไม่ใช้ Flutter หรือ React Native:

- **โครงสร้าง Dual-Process:**
  - **Main Process (`ltd.xyzer.app.bongocat`):** ทำงานหน้าจอ Compose (`HomeV2Activity`, `PhoneMicActivity`, `DesktopClipsActivity`, `ActV2Activity`), `BallAccessibilityService` (Acti Bubble), `BallVoiceFgService`, และฐานข้อมูล Room 6 ตัว (`AppDatabase`, `UserDatabase`, `ApiCacheDatabase`, `ClipsDatabase`, `ClipboardShareDatabase`, `AnalyticsDatabase`)
  - **IME Process (`:ime`):** แยก `K3IMEService`, `RimePrewarmService`, `GifFileProvider`, `MediaClipFileProvider` ออกมาเพื่อแยกหน่วยความจำและสื่อสารกลับโปรเซสหลักผ่าน `AppRemoteService` (`BIND_REMOTE_IME`)
- **Native Engine & Assets:** ใช้ `libxyzer_k3.so` (3.09 MB) คู่กับโมเดลภาษาอังกฤษใน `assets/nextword/` (40.5 MB) + `assets/dict/en_US/` (19.2 MB) และใช้ `libxyzer_rime.so` (81.93 MB ซึ่งมี ~75 MB เป็น DWARF debug symbols ที่ลืม strip!) คู่กับข้อมูลภาษาจีน RIME/OpenCC (10.5 MB) รวมถึง `libbarhopper_v3.so` (ML Kit QR) และ `libpag.so` + `libffavc.so` (Tencent PAG animation)

### 3.3 สถาปัตยกรรมเชื่อมต่อข้ามอุปกรณ์และการเข้ารหัส (Cross-Device & Crypto Protocol) `[Observed]` / `[Derived]`
- **API Envelope Security (`tpx.rs`):** นอกเหนือจาก TLS ปกติ ไคลเอนต์มีการขอ RSA Public Key + AES Session Key (`/api/v4/secure/acquire`, `/submit`) เพื่อห่อหุ้ม Payload คำร้องขอ (`request_security_v1`)
- **Broadcast v2 Control Plane:** ทั้ง Windows และ Android เชื่อมต่อ WebSocket ไปยัง `https://api.openacti.com/api/v4/desktop-broadcast/v2/control/stream` เพื่อควบคุมการซิงก์และ Phone Mic โดยใช้คีย์ประจำอุปกรณ์จาก **Windows TPM CNG** หรือ **Android Keystore** เพื่อยืนยันตัวตนและรับ JWS Credential (`"aud": "acti-lan-peer-v1"`)
- **ความต่างระหว่างแพลตฟอร์มที่ตรวจพบ (Async Protocol Rollout):**
  - **Windows `v1.0.1.33`** มีโค้ด **Direct LAN Fast Path (`acti-lan-peer-v1`)** ที่ใช้เซิร์ฟเวอร์ช่วยพิสูจน์การเข้าถึงวง LAN (`/v2/lan/prove`) แล้วเปิดท่อ mTLS ตรงระหว่างเครื่อง ก่อนตกกลับไป Cloud Relay (`/v2/events/body-upload`, `/v2/events/file-chunk-upload`)
  - **Android `v3.1.0.6`** ตรวจพบคลาส **`acti-sealed-v1`** (`cp2.java`: ECDH P-256 + HKDF-HMAC-SHA256 + AES-256-GCM) สำหรับเข้ารหัส Clipboard/รูปภาพแบบ End-to-End ผ่าน Cloud Relay แต่ยังไม่มี `/v2/lan/prove` และ Phone Mic ยังส่งเสียงไปถอดความบน Cloud ก่อนส่งข้อความกลับไปที่ Desktop

### 3.4 แผนภาพสถาปัตยกรรมของ Acti ต้นฉบับ (Observed Architecture)

```mermaid
flowchart TD
    subgraph WIN["Windows Desktop (v1.0.1.33 — 444 MB Unpacked)"]
        W_UI["Electron 44 UI Shell (11 Windows + Aki Pet 11 MB)"]
        W_GLASS["C++ N-API Addons (glasslens.node + frame.node)"]
        W_SVC["Rust Core Daemon (acti-service.exe — 35 MB)"]
        W_OCR["Isolated Rust WinRT OCR (acti-ocr.exe)"]
        W_OS["Windows OS APIs (WASAPI + AAC MFT + UIA + Hooks + TPM CNG)"]
        W_DB["Local SQLite (desktop_ledger + events.sqlite)"]

        W_UI <-->|"NDJSON JSON-RPC 2.0 (stdio)"| W_SVC
        W_UI --> W_GLASS
        W_SVC --> W_OCR
        W_SVC <--> W_OS
        W_SVC <--> W_DB
    end

    subgraph AND["Android App (v3.1.0.6 — 178 MB XAPK)"]
        A_UI["Kotlin + Jetpack Compose (Main Process)"]
        A_BUBBLE["Acti Bubble (BallAccessibilityService + lb1 Filter)"]
        A_IME["IME Process :ime (K3IMEService + k3.so + 82MB RIME)"]
        A_AUD["AudioRecord 16kHz PCM + MediaCodec AAC"]
        A_DB["6 Room SQLite DBs + Keystore + acti-sealed-v1 E2EE"]
        A_SDK["3rd-Party SDKs (FB + TikTok + Firebase + Tencent Beacon)"]

        A_UI <-->|"BIND_REMOTE_IME IPC"| A_IME
        A_UI <--> A_BUBBLE
        A_UI --> A_AUD
        A_UI <--> A_DB
        A_UI --> A_SDK
    end

    subgraph CLOUD["OpenActi Proprietary Cloud (api.openacti.com / TypeX)"]
        C_VOICE["Voice Stream v2 (WS /api/v5/voice-input/stream-v2)"]
        C_AI["Acti AI + Acts SSE + Nango 300+ OAuth SkillHub"]
        C_BCAST["Broadcast v2 Control + Cloud Relay + mTLS Trust Bundle"]
        C_BILL["Auth + Entitlements (Free/Pro 1000cr/Genesis) + Telemetry"]
    end

    W_SVC <-->|"WSS AAC Audio / Text"| C_VOICE
    A_AUD -->|"WSS AAC Audio"| C_VOICE
    W_SVC <-->|"HTTPS + tpx.rs RSA/AES"| C_AI
    A_UI <-->|"HTTPS (cleartextTrafficPermitted=true!)"| C_AI
    W_SVC <-->|"WS Control + /v2/lan/prove + Relay"| C_BCAST
    A_UI <-->|"WS Control + acti-sealed-v1 Relay"| C_BCAST
    W_SVC -.->|"acti-lan-peer-v1 mTLS (Windows-ready; Android v3.1.0.6 pending)"| A_UI
    W_SVC -->|"events.sqlite (No Opt-Out)"| C_BILL
    A_UI -->|"Attribution + Entitlements"| C_BILL
```

---

## 4. การวิเคราะห์จุดอ่อน ช่องว่าง และความเสี่ยงที่ตรวจพบ

### 4.1 ช่องว่างด้านภาษาไทยและไทย-อังกฤษ (Thai & "Tinglish" Gaps)
1. **ไม่มีระบบช่วยพิมพ์ภาษาไทยระดับ Native บน Android `[Observed]` / `[Derived]`:** แม้จะมีเลย์เอาต์เกษมณี (`kbd_thai.xml`) แต่ไม่มีพจนานุกรมไทย ไม่มีระบบตัดคำไทย ไม่มี Neural Next-Word และไม่มี Glide/Swipe Pack (`ACTPACK1` จำกัดเฉพาะ `es`/`fr` ส่วน `en_US` บันเดิลมาในเครื่อง) ทำให้ประสบการณ์พิมพ์ไทยด้อยกว่า Gboard หรือแป้นพิมพ์ไทยเฉพาะทางอย่างมาก
2. **คีย์เวิร์ดขยายข้อความ (Snippets) บน Windows ใช้ภาษาไทยไม่ได้ `[Observed]`:** ข้อจำกัด `windows.clips.shortcutRule` บังคับเฉพาะ ASCII (`[A-Za-z0-9_-]`) ผู้ใช้ที่ค้างแป้นพิมพ์อยู่ภาษาไทยต้องกดสลับภาษาเป็นอังกฤษทุกครั้งเพื่อพิมพ์ `;keyword`
3. **ขาดการรองรับระดับภาษาไทยและคำทับศัพท์ ("Tinglish") `[Observed]` / `[Inferred]`:** ไม่พบ Preset ปรับระดับภาษาไทย (กันเอง / สุภาพ ครับ-ค่ะ / ทางการ-อีเมล / กระชับสำหรับแชท LINE) ขณะที่ในโค้ดเก่ามีบุคลิกจีนหลายแบบ (Li Bai, Su Shi, TW/HK); กฎ Deterministic Normalization ของ Smart Voice เน้นการเว้นวรรคตัวเลขและเครื่องหมายจบประโยคแบบอังกฤษ/CJK ไม่ได้ระบุกฎวรรคตอนไทย; และ Act แปลข้อความเข้าอย่าง *Understand Any Language* ถูก Hardcode ให้แปลเป็นภาษาอังกฤษเท่านั้น
4. **OCR ภาษาไทยบน Windows เปราะบาง `[Inferred]`:** เนื่องจาก `acti-ocr.exe` พึ่ง WinRT `Windows.Media.Ocr.OcrEngine` เพียงอย่างเดียว หากเครื่อง Windows ไม่ได้ติดตั้ง Thai OCR Language Pack ไว้ การดึงข้อความไทยจากรูปภาพจะไม่ทำงานหรือเพี้ยน
5. **การแปล UI ไทยบน Windows ยังมีข้อความ macOS หลุดปน `[Observed]`:** ไฟล์ `th-CozAaAX3.js` แชร์ร่วมกับ macOS ทำให้ผู้ใช้ Windows ยังเห็นคำว่า *"Mac"*, *"Finder"*, *"Touch ID"* และ *"ปุ่ม Fn"* ปรากฏในเมนูภาษาไทย

### 4.2 ปัญหาความบวมของซอฟต์แวร์ (Severe Binary & Memory Bloat)
- **Windows Desktop — 444.14 MB Unpacked `[Observed]` / `[Derived]`:** ทั้งที่ลอจิกหลักทั้งหมดอยู่ใน `acti-service.exe` (35.05 MB) แต่การครอบด้วย Electron 44 ทำให้ต้องแบก `Acti.exe` (245.79 MB), ไฟล์ภาษา Chromium `locales\*.pak` (50.6 MB), `dxcompiler.dll` (25.7 MB), `LICENSES.chromium.html` (20.5 MB), และแอนิเมชันสัตว์เลี้ยง Aki (`11.07 MB` เกือบครึ่งหนึ่งของ `app.asar`) ส่งผลให้กิน RAM สองต่อ (Chromium multi-process + Rust service) ตลอดเวลาที่เปิดเครื่อง
- **Android XAPK — 177.96 MB (เสียเปล่าเกือบครึ่ง!) `[Observed]` / `[Derived]`:** ไฟล์ `libxyzer_rime.so` มีขนาดถึง **81.93 MB** โดยเป็นโค้ด `.text` จริงแค่ **3.03 MB** อีก **~75 MB** คือ DWARF Debug Sections ที่หลุดติดมาในไฟล์ Production นอกจากนี้ยังมีโมเดลภาษาจีน RIME/OpenCC (~10.5 MB), Tencent PAG + FFmpeg (~4.25 MB), วิดีโอ MP4 และรูป WebP อีกกว่า 12 MB ที่ผู้ใช้ไทย-อังกฤษแทบไม่ได้ใช้

### 4.3 ช่องว่างด้านความเป็นส่วนตัวและความปลอดภัย (Privacy & Security Risks)
1. **การฝัง Ad/Tracking SDKs และ Tencent Beacon บน Android `[Observed]`:** ขัดแย้งกับภาพลักษณ์ "Privacy-first Keyboard" อย่างชัดเจน ได้แก่ **Facebook Core SDK** (`AdvertiserIDCollectionEnabled=true`), **TikTok Business SDK (`1.7.1`)**, **Firebase Analytics/Crashlytics/Sessions**, สิทธิ์โฆษณา 6 ตัว (`AD_ID`, `ADSERVICES_*`), และ **Tencent Beacon** (`https://otheve.beacon.qq.com/analytics/v2_upload` ใน `defpackage/pt4.java` ของ `libpag`)
2. **การอนุญาต Cleartext HTTP ทั่วทั้งแอป Android `[Observed]`:** `res/xml/network_security_config.xml` ตั้ง `<base-config cleartextTrafficPermitted="true">` เปิดช่องเสี่ยงต่อการดักฟังหรือโจมตี MITM หากมีส่วนใดเรียกใช้ HTTP ธรรมดา
3. **ช่องโหว่การป้องกันแอปธนาคารไทยบน Android และ Windows `[Observed]`:**
   - Android Acti Bubble (`lb1.java`) บล็อก 49 ธนาคารต่างประเทศ แต่**ไม่รู้จักธนาคารไทยและ e-Wallet ไทยเลยสักแอปเดียว** รวมถึงไม่รู้จักคีย์เวิร์ด `รหัสผ่าน`, `บัตรเครดิต`, `OTP` ทั้งที่ถือสิทธิ์ `canRetrieveWindowContent="true"`
   - Windows Desktop ไม่มีรายการ **Excluded Apps** ให้ผู้ใช้สั่งหยุด Clipboard Monitor หรือ Hotkey ในแอปธนาคาร/Password Manager/Terminal ที่ไม่ได้ตั้ง Windows Clipboard Privacy Marker
4. **Telemetry บน Windows ปิดไม่ได้ และไฟล์ติดตั้งไม่ลงนาม `[Observed]`:** `events.sqlite` ส่งข้อมูลการใช้งานกลับ `/api/v4/client/state` โดยไม่มีปุ่ม Opt-Out และ `Acti-Setup-1.0.1.33-x64.exe` มีสถานะ Authenticode เป็น `NotSigned`

### 4.4 การผูกขาดระบบและอุปสรรคด้านประสบการณ์ผู้ใช้ (Vendor Lock-In & UX Friction)
- **ไม่มี BYOK และไม่เปิดเผยโมเดล AI `[Observed]`:** ผู้ใช้ถูกบังคับจ่าย \$9.99/เดือน (\$94.99/ปี) เพื่อได้เพียง 1,000 เครดิต/เดือน (ไม่ทบยอด) และ Acti สงวนสิทธิ์เปลี่ยนโมเดล/ปรับราคาเครดิตเมื่อไรก็ได้ตาม Terms §9 & §14.1
- **ใช้งานออฟไลน์ไม่ได้จริง `[Observed]`:** ไม่มี Local STT/LLM Fallback และบน Windows แคชสิทธิ์สมาชิกเก็บไว้ได้แค่ **60 นาที**
- **พึ่งพา Windows Media Feature Pack `[Observed]`:** การเรียก `AACMFTEncoder` ของ Windows Media Foundation เพื่อบีบอัดเสียง ทำให้แอปใช้งานเสียงไม่ได้บน Windows 10/11 N Editions หากไม่ลงแพ็กเกจเสริม
- **Desktop เป็นพลเมืองชั้นสองด้าน Workflows `[Observed]`:** สร้าง/แก้ไข Acts บน Windows ไม่ได้ และไม่รองรับ Local MCP, CLI Script หรือ Webhook ส่วนตัว

### 4.5 รูปแบบ UX และวิศวกรรมของ Acti ที่ทำได้ดีและควรนำมาต่อยอด (Best Patterns Worth Keeping) `[Observed]`
1. **Hybrid Single Dictation Key:** กดปล่อย (`<1s`) = Toggle อัดเสียงต่อเนื่อง, กดค้าง (`>1s`) = Push-to-Talk, กด `Esc` = ยกเลิก — ลดภาระจำคีย์ลัดได้ดีเยี่ยม
2. **15-Minute Missed-Field Recovery Buffer + Audio Pre-Warming + Audio Ducking:** อุ่นไมโครโฟนล่วงหน้าไม่ให้พยางค์แรกขาด, หรี่เสียงสื่ออัตโนมัติขณะพูด, และเก็บข้อความสำรอง 15 นาทีหากลืมคลิกช่องพิมพ์
3. **UIA + Clipboard-Restore Fallback Injection:** อ่าน/แทรกข้อความด้วย UIA ก่อนแล้วค่อย fallback ไป Ctrl+C/Ctrl+V แบบคืนค่าคลิปบอร์ดเดิม พร้อมกฎเหล็ก *"ไม่กด Enter อัตโนมัติ"*
4. **Fidelity-Constrained Smart Voice Pipeline:** แยกขั้น ASR ออกจาก LLM Semantic Editing ที่รักษาข้อเท็จจริง/เหตุผล/ตัวเลขเมื่อผู้ใช้พูดแก้คำกลางประโยค
5. **Android Floating Bubble (`AccessibilityService`) + 3-Tier Injection:** ช่วยให้ผู้ใช้ Android ยังใช้คีย์บอร์ดไทยที่ถนัด (เช่น Gboard) ได้ต่อไป โดยเรียกใช้ความสามารถ Voice/AI/Translate จากปุ่มลอยได้ทุกแอป
6. **Isolated OCR Subprocess (`acti-ocr.exe`):** แยกงาน OCR ไปรันเป็นโปรเซสลูกเพื่อสั่ง Kill ได้ทันทีหากเอนจินค้าง ไม่ลากแอปหลักพังไปด้วย
7. **`@` Clipboard/Snippet References + Template Variables + Local QR Decoding (`quircs`):** ช่วยให้แทรกบริบทเข้า Prompt และใช้งานข้อความแม่แบบได้รวดเร็วมาก

---

## 5. ข้อเสนอแนะการปรับปรุงและฟีเจอร์ใหม่สำหรับแอปส่วนตัว (Prioritized Roadmap Features)

ออกแบบเฉพาะสำหรับเป้าหมายของผู้ใช้: **แอปส่วนตัวที่เชื่อมต่อ Windows Desktop + Android โดยเน้น Workflow ภาษาไทย + อังกฤษ (Voice, Translation, Tone/Grammar Polishing) บนสถาปัตยกรรม Hybrid (BYOK Cloud AI + Local Privacy)**

### ลำดับความสำคัญ P0 — ฟีเจอร์หลักที่ต้องมีตั้งแต่วันแรก (Core Thai+EN & Hybrid BYOK MVP)

| รหัส | ฟีเจอร์ / การปรับปรุง | การแก้ปัญหาจาก Acti ต้นฉบับ | รายละเอียดการทำงานสำหรับ Thai + English |
|---|---|---|---|
| **P0-1** | **BYOK Multi-Provider AI Router** | แก้ปัญหา Lock-in, เครดิต \$94.99/ปี และปิดบังชื่อโมเดล | ผู้ใช้กรอก API Key ของตัวเอง (เก็บเข้ารหัสใน Windows DPAPI / Android Keystore) และเลือกโมเดลแยกตามงานได้อิสระ เช่น **Groq (`whisper-large-v3-turbo`)** หรือ **OpenAI (`gpt-4o-mini-transcribe`)** สำหรับ STT + **Gemini 2.5 Flash / Claude Sonnet / GPT-4o-mini** สำหรับ Polish & Translate |
| **P0-2** | **Thai-First & "Tinglish" Code-Switching Dictation** | แก้ปัญหา ASR แปลงคำอังกฤษเป็นทับศัพท์ไทยเพี้ยน และขาดกฎวรรคตอนไทย | ใช้ Hybrid Single Key (Tap/Hold + Pre-warm + Ducking) ผสาน **Fidelity-Constrained System Prompt เฉพาะไทย-อังกฤษ**: คงคำศัพท์เทคนิค/แบรนด์ภาษาอังกฤษเป็นตัวอักษรละติน (เช่น *"deploy production เย็นนี้"* ไม่ใช่ *"ดีพลอย โปรดักชัน"*), ตัดคำฟุ่มเฟือย (*เอ่อ, แบบว่า, ก็คือ*), จัดวรรคตอนไทยเป็นธรรมชาติ, และรองรับการแก้คำพูดกลางประโยค |
| **P0-3** | **Auto-Detect Bidirectional `TH ↔ EN` Translation** | แก้ปัญหา *Understand Any Language* ที่บังคับแปลเข้าอังกฤษ และลดการคลิกเลือกภาษาปลายทาง | กดคีย์ลัดหรือปุ่มเดียวระบบตรวจจับภาษาอัตโนมัติ: **พูด/คลุมภาษาไทย → แปลเป็นภาษาอังกฤษธรรมชาติ**, **พูด/คลุมภาษาอังกฤษ → แปลเป็นภาษาไทยธรรมชาติ** (รองรับสลับภาษาปลายทางสดบน HUD ได้เช่นเดียวกับ Acti) |
| **P0-4** | **Thai Politeness & Register Presets (โหมดระดับภาษาไทย)** | แก้ปัญหาไม่มี Thai Tone Presets (Acti มีแต่บุคลิกจีน) | ปุ่มสลับระดับภาษาทันทีหลังพูดหรือคลุมข้อความ: (1) **กันเอง/แชท (LINE/Slack)**, (2) **สุภาพทำงาน** (ตั้งค่าคำลงท้ายประจำตัวได้: `ครับ` / `ค่ะ-คะ-นะคะ`), (3) **ทางการ/อีเมลธุรกิจ (TH/EN)**, (4) **กระชับ/สรุปเป็น Bullet** + โหมดตรวจแก้ไวยากรณ์อังกฤษแบบธรรมชาติ |
| **P0-5** | **Post-Dictation Floating Action Pill + Diff Preview** | แก้ข้อติจากผู้ใช้เรื่องขาดตัวช่วยปรับข้อความหลังพูดและขาดการเทียบความต่าง | หลังพูดจบหรือเลือกข้อความ แสดงแถบลอยกะทัดรัดเหนือเคอร์เซอร์: `[Insert]` · `[Polish]` · `[TH ↔ EN]` · `[สุภาพ/ทางการ]` · `[Diff / Undo]` พร้อม **15-min Recovery Buffer** หากไม่มีช่องพิมพ์โฟกัส |
| **P0-6** | **Android Floating Bubble + Thai Banking Privacy Guard** | แก้ปัญหาคีย์บอร์ดไทยพิมพ์ไม่ลื่น และช่องโหว่ `0` ธนาคารไทยใน `lb1.java` | เริ่มบน Android ด้วย **Floating Bubble (`AccessibilityService`) + Quick Settings Tile** เพื่อให้ผู้ใช้ยังพิมพ์ไทยบน Gboard ได้ตามปกติ; บล็อกอัตโนมัติใน **แอปธนาคารและวอลเล็ตไทยทุกเจ้า** (`com.kasikorn.retail.mbanking.wap`, `com.scb.phone`, `ktbcs.netbank`, `com.krungsri.kma`, `com.bbl.mobilebanking`, `com.ttbbank.oneapp`, `th.co.truemoney.wallet`, Password Managers, Authenticator) + คีย์เวิร์ดไทย (`รหัสผ่าน`, `เลขบัตร`, `OTP`, `PIN`) และผู้ใช้เพิ่ม/ลบรายชื่อแอปเองได้ |
| **P0-7** | **Zero-Telemetry, Zero-Ad, Pure Rust Audio (No Media Feature Pack)** | แก้ปัญหา Facebook/TikTok/Beacon, Cleartext HTTP และปัญหา Windows N | ไม่ใส่ Ad SDK/Analytics ใด ๆ, ตั้ง `cleartextTrafficPermitted="false"` บน Android, และบีบอัดเสียงด้วย **Pure Rust Opus/FLAC/WAV** ตัดการพึ่งพา `AACMFTEncoder` ของ Windows |

### ลำดับความสำคัญ P1 — การเชื่อมต่อข้ามเครื่องและเวิร์กโฟลว์ระดับ Power User

| รหัส | ฟีเจอร์ / การปรับปรุง | คุณค่าที่เหนือกว่า Acti ต้นฉบับ |
|---|---|---|
| **P1-1** | **Serverless LAN-First + Tailscale E2EE Bridge** | จับคู่ Windows ↔ Android ผ่าน QR Code (บรรจุ LAN IP/Port + Public Key Fingerprint) ค้นหาเครื่องอัตโนมัติด้วย **mDNS** ใน Wi-Fi บ้าน/ออฟฟิศ และสลับไป **Tailscale** เมื่ออยู่นอกบ้าน เข้ารหัส End-to-End (**X25519 + AES-256-GCM**) โดย**ไม่มีเซิร์ฟเวอร์คนกลาง** |
| **P1-2** | **True Low-Latency Phone Mic → PC Cursor** | พูดใส่มือถือ Android แล้วส่งเสียงบีบอัด Opus ตรงผ่าน LAN/Tailscale ไปยัง Windows Daemon เพื่อยิง STT หรือประมวลผลบนมือถือแล้วส่งข้อความตรงเข้าเคอร์เซอร์ PC ผ่าน UIA (ลด Latency และไม่ผ่าน Cloud Relay ของบุคคลที่สาม) |
| **P1-3** | **Desktop-First Prompt/Act Studio + Cross-Device Sync** | สร้าง/แก้ไข Custom Prompts & Acts เป็นไฟล์ JSON/SQLite อย่างสะดวกบน **Windows Desktop** แล้วซิงก์อัตโนมัติไปโผล่บน Android Bubble/Wheel (แก้จุดบอดที่ Acti บังคับให้สร้างบนมือถือเท่านั้น) |
| **P1-4** | **Layout-Agnostic Dual-Script Snippets & Local Clips** | รองรับ **Snippets + Template Variables** ที่พิมพ์ Trigger ได้แม้คีย์บอร์ด Windows ค้างอยู่ภาษาไทย (ตรวจจับจาก Physical Scan Code หรือรองรับทั้ง `;keyword` และคำย่อไทย เช่น `;ที่อยู่`, `;บัญชี`) + ซิงก์ Clipboard/รูปภาพแบบ Opt-in ผ่าน LAN/Tailscale พร้อม Per-App Exclusion List บน Windows |
| **P1-5** | **Hybrid Screen Capture + Local WinRT OCR + Vision-LLM Fallback** | จับภาพหน้าจอ + ใส่ลูกศร/เบลอข้อมูล + สแกน QR ในเครื่อง (`quircs`/`rxing`) + ใช้ WinRT OCR แยกโปรเซสเป็นอันดับแรก และหากเครื่องไม่มี Thai OCR Pack หรือรูปซับซ้อน (เช่น สลิปโอนเงิน/ตาราง PDF) ให้กด 1 คลิกส่งต่อ **Gemini Vision / GPT-4o Vision** ผ่าน BYOK |

### ลำดับความสำคัญ P2 — ความเป็นอิสระเต็มรูปแบบและ Agentic Local Tools

| รหัส | ฟีเจอร์ / การปรับปรุง | คุณค่าที่เหนือกว่า Acti ต้นฉบับ |
|---|---|---|
| **P2-1** | **Optional Offline Local STT & Local LLM Mode** | เพิ่มปุ่มสลับ **"Private / Offline Mode"**: ใช้ **Whisper.cpp / Sherpa-ONNX (Thai-finetuned Whisper / SenseVoice)** ในเครื่อง และต่อกับ **Ollama / LM Studio** (`localhost:11434`) เมื่อไม่มีอินเทอร์เน็ตหรือต้องการจัดการเอกสารความลับสูงสุด |
| **P2-2** | **Local MCP Client, CLI & Webhook Actions (Desktop-Native)** | ให้ Acts บน Windows เรียกใช้ **Local MCP Servers**, สคริปต์ PowerShell/Python, Obsidian/Notion API, หรือ Webhook ส่วนตัวได้โดยตรง (พร้อมกล่องยืนยัน Human-in-the-Loop) ไม่ต้องฝาก OAuth Token ไว้ที่เซิร์ฟเวอร์ Nango ของบริษัทอื่น |
| **P2-3** | **Optional Lightweight Android Voice/AI IME** | หากต้องการมากกว่า Floating Bubble สามารถเพิ่มตัวเลือก Android IME น้ำหนักเบาที่มีปุ่ม Voice, Translate, Clips, และ Select-All/Copy/Paste Utility Bar โดยไม่แบก RIME 82 MB |
| **P2-4** | **Custom Personal Glossary (พจนานุกรมคำเฉพาะส่วนตัว)** | เก็บรายชื่อบุคคล, ชื่อบริษัท, ศัพท์เฉพาะสายงาน, และคู่คำไทย-อังกฤษที่ผู้ใช้ใช้บ่อย เพื่อฉีดเข้า STT `prompt` parameter และ LLM context โดยอัตโนมัติ เพิ่มความแม่นยำเฉพาะบุคคลอย่างก้าวกระโดด |

---

## 6. พิมพ์เขียวสถาปัตยกรรม Tech Stack และ Roadmap การสร้างแอปส่วนตัว

### 6.1 แผนภาพสถาปัตยกรรมแอปส่วนตัวแบบ Hybrid (Proposed Architecture)

```mermaid
flowchart TD
    subgraph P_WIN["Windows Desktop App (Tauri 2 + Rust Core — ~15-25 MB)"]
        PW_UI["WebView2 UI (React/Vite — Tray, Dictation HUD, Action Pill, Prompt Studio)"]
        PW_CORE["Rust Core Engine (Hooks, UIA/SendInput, WASAPI + Pure Rust Opus, Clips, Snippets)"]
        PW_OCR["Isolated Local OCR + QR Worker (WinRT OCR + rxing)"]
        PW_DB["Local SQLite + SQLCipher (Clips, Snippets, Prompts, Voice History, Glossary)"]
        PW_KEY["Windows DPAPI / Credential Manager (BYOK API Keys + Device Identity)"]

        PW_UI <-->|"Tauri IPC"| PW_CORE
        PW_CORE --> PW_OCR
        PW_CORE <--> PW_DB
        PW_CORE <--> PW_KEY
    end

    subgraph P_AND["Android Companion App (Native Kotlin + Compose — ~10-15 MB)"]
        PA_UI["Jetpack Compose UI (Settings, Phone Mic, Clips, Prompt Runner)"]
        PA_BUB["Floating Bubble (AccessibilityService + 3-Tier Injection + Thai Bank Blocklist)"]
        PA_AUD["AudioRecord 16kHz PCM + Opus Encoder"]
        PA_DB["Local Room SQLite + Android Keystore (BYOK Keys + Device Identity)"]

        PA_UI <--> PA_BUB
        PA_UI --> PA_AUD
        PA_UI <--> PA_DB
    end

    subgraph P_SYNC["Zero-Cloud Private Sync Layer (Serverless)"]
        PS_LAN["Local Wi-Fi LAN (mDNS Discovery + WebSocket over TLS)"]
        PS_VPN["Away-from-Home Fallback (Tailscale Private Mesh IP)"]
        PS_E2E["End-to-End Encryption (QR Pairing + X25519 + AES-256-GCM)"]

        PS_LAN --- PS_E2E
        PS_VPN --- PS_E2E
    end

    subgraph P_AI["Hybrid AI Execution Layer (User-Controlled)"]
        PA_BYOK["Direct BYOK Cloud APIs (Groq Whisper v3 Turbo / Gemini 2.5 Flash / OpenAI / Claude)"]
        PA_LOC["Optional Offline Fallback (Whisper.cpp / Sherpa-ONNX + Ollama Localhost)"]
    end

    PW_CORE <-->|"E2EE Phone Mic + Clips + Prompt Sync"| PS_E2E
    PA_UI <-->|"E2EE Phone Mic + Clips + Prompt Sync"| PS_E2E
    PW_CORE -->|"Direct HTTPS (Zero Middleman)"| PA_BYOK
    PA_UI -->|"Direct HTTPS (Zero Middleman)"| PA_BYOK
    PW_CORE -.->|"Offline / Confidential Mode"| PA_LOC
```

### 6.2 ตารางเปรียบเทียบและคัดเลือก Tech Stack ที่แนะนำ

| เลเยอร์ | ตัวเลือกที่แนะนำ (Recommended) | ทางเลือกรอง (Alternatives) | เหตุผลเชิงวิศวกรรมและขนาดไฟล์คาดการณ์ |
|---|---|---|---|
| **Windows Desktop App** | **Tauri 2 (Rust Backend + WebView2 / React + Tailwind)** | Electron + Rust (แบบ Acti) / Pure Rust `egui` / WinUI 3 | ได้ความแรงระดับระบบของ Rust (`windows-rs`, `cpal`/`wasapi`, `rusqlite`, `opus`) โดยใช้ WebView2 ที่มีอยู่แล้วใน Windows 10/11 ลดขนาดจาก **444 MB เหลือ ~15–25 MB** และลด Idle RAM ลง ~5–10 เท่า ขณะที่สร้าง HUD/Floating Pill/Prompt Studio สวยงามได้เร็วกว่า `egui` มาก |
| **Android App** | **Native Kotlin + Jetpack Compose** (เริ่มจาก Floating Bubble + Quick Tile + Companion UI) | Flutter / React Native | การทำ `AccessibilityService`, `WindowManager` overlay, `InputConnection`, `AudioRecord` และ Android Keystore ใน Kotlin Native ไม่มี Overhead ของ Bridge และควบคุมขนาด APK ให้อยู่ที่ **~10–15 MB** (เทียบกับ Acti 178 MB) |
| **Local Storage & Secrets** | **SQLite** (`rusqlite` / Android Room + FTS5) + **Windows DPAPI** & **Android Keystore** | JSON flat files / Cloud DB | ค้นหา Clips/Snippets/Voice History แบบ Full-Text (รองรับ Tokenization ไทย) ได้ในระดับมิลลิวินาที ข้อมูลอยู่บนเครื่อง 100% และ API Key ไม่เคยถูกเก็บเป็น Plaintext |
| **Audio Pipeline** | **WASAPI (`windows-rs`) / Android `AudioRecord` → Pure Rust/JNI `Opus` หรือ `FLAC/WAV 16kHz`** | Windows Media Foundation AAC (`AACMFTEncoder`) | ตัดขาดการพึ่งพา Windows Media Feature Pack (ทำงานได้บน Windows ทุกรุ่น) ไฟล์เสียง 16 kHz Opus ขนาดเล็กมาก (~12–24 kbps) ส่งเข้า Groq/OpenAI/Gemini ได้เร็วและประหยัดแบนด์วิดท์ |
| **Cross-Device Sync** | **mDNS (`mdns-sd` / Android `NsdManager`) + Direct WebSocket (TLS/Noise) + Tailscale Fallback** | Cloud Relay Server / WebRTC / Firebase | ไม่ต้องเช่าหรือดูแลเซิร์ฟเวอร์กลาง Latency บน Wi-Fi ต่ำกว่า 5 ms และเมื่อออกนอกบ้านใช้ **Tailscale (ฟรีสำหรับบัญชีส่วนตัวสูงสุด 100 อุปกรณ์)** เป็น Private Mesh ทันทีโดยไม่ต้องเปิด Port Router |
| **AI Routing (BYOK)** | **Unified Provider Adapter** (OpenAI-compatible REST + Gemini REST + Anthropic REST) | ผูกติด SDK เจ้าเดียว | สลับโมเดลได้ทันทีตามความคุ้มค่าและคุณภาพภาษาไทย ณ เวลานั้น เช่น **Groq Whisper Large v3 Turbo** (STT เร็วสุด) + **Gemini 2.5 Flash** (เก่งภาษาไทย-อังกฤษและถูกมาก) หรือ **Claude Sonnet** (งานเขียนระดับสูง) |

### 6.3 การออกแบบความปลอดภัยของข้อมูลและการซิงก์ (Data & Sync Security Design)
1. **การจับคู่แบบไร้เซิร์ฟเวอร์ (Serverless QR Pairing):** Windows สร้างคีย์ถาวร `Ed25519` (Identity) + `X25519` (Key Exchange) เก็บใน DPAPI แล้วแสดง QR Code ที่มี `{device_id, lan_ip, tailscale_ip, port, pubkey_fp, one_time_pairing_secret}` (อายุ 2 นาที) เมื่อ Android สแกนจะทำ Handshake แลก Public Key และยืนยัน Fingerprint กันครั้งเดียว
2. **การเข้ารหัสข้อมูลระหว่างเครื่อง (Transport + Payload E2EE):** ทุกข้อความ Clipboard, รูปภาพ, Prompts และเสียง Phone Mic เข้ารหัสด้วย **X25519 ECDH + HKDF-SHA256 + AES-256-GCM** (แนวคิดเดียวกับ `acti-sealed-v1` ที่ดีอยู่แล้วของ Acti แต่ตัด Cloud Relay ออก)
3. **การปกป้องข้อมูลอ่อนไหว (Defense-in-Depth):**
   - **Windows:** เช็ก UIA `CurrentIsPassword` + เคารพ Windows Clipboard Privacy Formats + **Per-App & Window-Title Blocklist** ที่ผู้ใช้แก้ได้ (เช่น KeePass, 1Password, Bitwarden, แท็บเว็บธนาคาร)
   - **Android:** เช็ก `isPassword()`, `isAccessibilityDataSensitive()`, ช่องตัวเลข/PIN + **Thai Banking & Wallet Blocklist** + คีย์เวิร์ดไทย/อังกฤษ + ตั้ง `android:allowBackup="false"` และ `cleartextTrafficPermitted="false"`
4. **Zero-Retention API Calls:** เรียกตรงจากอุปกรณ์ไปยัง Endpoint ของผู้ให้บริการ AI (OpenAI/Anthropic/Google/Groq แบบ API Tier ซึ่งมีนโยบายไม่นำข้อมูล API ไปเทรนโมเดลโดยค่าเริ่มต้น) และไม่เก็บไฟล์เสียงลงดิสก์หลังถอดความเสร็จ

### 6.4 แผนการพัฒนาแบบ 4 เฟส (4-Phase Implementation Roadmap)

| เฟส | ระยะเวลาโดยประมาณ | เป้าหมายหลัก (Deliverables) | เกณฑ์ผ่าน (Exit Criteria) |
|---|---|---|---|
| **Phase 1: Windows Core + BYOK Thai/EN Voice** | สัปดาห์ที่ 1–3 | สร้างแอป **Tauri 2 + Rust** System Tray, Global Hook (`Left Ctrl` Tap/Hold), WASAPI Pre-warm + Ducking + Opus, UIA/Clipboard-Restore Injection, **BYOK Router (Groq Whisper + Gemini/OpenAI/Claude)**, Post-Dictation Action Pill (`Insert`/`Polish`/`TH↔EN`/`Thai Register`), และ 15-min Recovery Buffer | กดพูดไทยปนอังกฤษบน Windows ใน Chrome/LINE/VS Code/Word แล้วแทรกข้อความสวยงามใน `< 1.5–2.5 วินาที`, ใช้พื้นที่ติดตั้ง `< 25 MB`, ไม่พิมพ์ลงช่องรหัสผ่าน |
| **Phase 2: Android Companion + Floating Bubble** | สัปดาห์ที่ 4–6 | สร้างแอป **Native Kotlin + Compose** พร้อม **Acti-style Floating Bubble** (`AccessibilityService` + 3-Tier Injection `commitText`/`ACTION_SET_TEXT`/Clipboard), BYOK Voice/Translate/Thai Register, และ **Thai Banking & Sensitive Field Blocklist** | ใช้งานร่วมกับ Gboard บน Android ได้ลื่นทุกแอป, ซ่อนตัวอัตโนมัติ 100% ใน K PLUS / SCB EASY / Krungthai NEXT / TrueMoney / ช่องรหัสผ่าน |
| **Phase 3: Serverless LAN/Tailscale Bridge & Studio** | สัปดาห์ที่ 7–9 | ระบบจับคู่ QR E2EE (`X25519 + AES-GCM`), mDNS + Tailscale Auto-Discovery, **Phone Mic → PC Cursor**, Opt-in **Clipboard/Image Sync**, **Desktop Prompt/Act Studio** (ซิงก์ไป Android), และ **Dual-Script Snippets + Template Variables** | พูดใส่มือถือแล้วขึ้นเคอร์เซอร์ Windows ผ่าน Wi-Fi/Tailscale แบบไม่ผ่าน Cloud ภายนอก, สร้าง Prompt ไทยบน PC แล้วโผล่บน Android Bubble ภายใน 1 วินาที |
| **Phase 4: Local OCR, Offline Mode & Local MCP** | สัปดาห์ที่ 10–12 | Screen Region Capture + Markup + Isolated WinRT OCR + Vision-LLM Fallback + Local QR (`rxing`), โหมด **Offline Whisper.cpp / Sherpa-ONNX + Ollama**, **Personal Glossary**, และ **Local MCP/Webhook Runner** | ดึงข้อความไทยจากสลิป/PDF ได้แม่นยำแม้ไม่มี OS Thai OCR Pack, สลับโหมดออฟไลน์ 100% ได้เมื่อไม่ต่อเน็ต, และเรียกสคริปต์/MCP ส่วนตัวจากคีย์ลัดได้ |

### 6.5 การประมาณการค่าใช้จ่าย BYOK ส่วนตัว เทียบกับ Acti Pro (\$94.99/ปี)

> **หมายเหตุ:** ราคาอ้างอิงจากอัตรา API สาธารณะช่วงปี 2026 ของผู้ให้บริการหลัก (เช่น Groq `whisper-large-v3-turbo` ประมาณ \$0.04/ชั่วโมงเสียง, Gemini 2.5 Flash ประมาณ \$0.15–\$0.30/1M input tokens & \$0.60–\$2.50/1M output tokens, หรือ OpenAI `gpt-4o-mini` ประมาณ \$0.15/1M in, \$0.60/1M out) `[Derived]` — ตัวเลขจริงอาจเปลี่ยนแปลงเล็กน้อยตามโปรโมชันหรือรุ่นโมเดลที่ผู้ใช้เลือก

| ระดับการใช้งานส่วนตัว | ปริมาณการใช้เสียง/เดือน (STT) | ปริมาณการใช้ LLM Polish/Translate/AI/เดือน | ค่าใช้จ่าย BYOK โดยประมาณ (Groq Whisper + Gemini Flash / GPT-4o-mini) | ค่าใช้จ่าย BYOK (หากใช้รุ่นท็อป เช่น Claude Sonnet สำหรับงานเขียนหลัก) | เทียบกับ **Acti Pro (\$9.99/เดือน หรือ \$94.99/ปี)** |
|---|---|---|---|---|---|
| **Light (เบา)** | ~2 ชม./เดือน (~4 นาที/วัน) | ~150 คำสั่ง (~0.3M tokens) | **~\$0.20 – \$0.50 / เดือน** (~\$2.4 – \$6 / ปี) | ~\$1.50 / เดือน (~\$18 / ปี) | ประหยัดกว่า **81% – 94%** และไม่มีเพดานรายวัน |
| **Medium (ปานกลาง — ทำงานทุกวัน)** | ~8 ชม./เดือน (~15 นาที/วัน) | ~600 คำสั่ง (~1.5M tokens) | **~\$0.80 – \$1.80 / เดือน** (~\$10 – \$22 / ปี) | ~\$5.00 / เดือน (~\$60 / ปี) | ประหยัดกว่า **77% – 89%** (โหมด Flash) และได้โมเดลเก่งภาษาไทยกว่า |
| **Heavy (หนัก — พูดแทนพิมพ์ทั้งวัน + แปล/Vision)** | ~25 ชม./เดือน (~50 นาที/วัน) | ~2,000 คำสั่ง (~5M tokens + Vision) | **~\$2.50 – \$4.50 / เดือน** (~\$30 – \$54 / ปี) | ~\$12 – \$18 / เดือน (เฉพาะถ้าใช้ Sonnet ทุกคำสั่ง) | โหมด Hybrid (Groq + Flash + Sonnet เฉพาะงานสำคัญ) ประหยัดกว่า **43% – 68%** และ**ทะลุเพดาน 1,000 เครดิตของ Acti Pro ได้ไม่จำกัด** |

---

## 7. ขอบเขตการตรวจสอบและสิ่งที่ยังไม่ทราบ (Known Unknowns & Static Analysis Boundaries)

เพื่อรักษาความถูกต้องตามหลักฐานอย่างเคร่งครัด ขอระบุขอบเขตและข้อจำกัดของการวิเคราะห์ครั้งนี้ไว้อย่างชัดเจน:

1. **การวิเคราะห์แบบ Static Read-Only เท่านั้น:** ไม่มีการรันไฟล์ `Acti-Setup-1.0.1.33-x64.exe` หรือติดตั้ง `Acti_+Agentic+Keyboard_3.1.0.6_APKPure.xapk` และไม่มีการดักจับทราฟฟิกเครือข่ายจริง (Dynamic Analysis / MITM) ดังนั้นพฤติกรรมฝั่งเซิร์ฟเวอร์และเวลาตอบสนองจริง (Latency) จึงไม่ได้ถูกวัดโดยตรง
2. **สิ่งที่อยู่ฝั่งเซิร์ฟเวอร์ปิด (Server-Side Black Box):**
   - ไม่สามารถยืนยันรายชื่อผู้ให้บริการ ASR และ LLM เบื้องหลัง `wss://api.openacti.com/api/v5/voice-input/stream-v2` และ `/api/v5/acts/*` ได้จากไฟล์ไคลเอนต์
   - ไม่สามารถยืนยันได้ว่าไฟล์พจนานุกรม legacy `language/th.dic` ยังมีอยู่จริงบน S3 CDN (`s3CDNUrl`) ของ Acti หรือมีคุณภาพ/ขนาดเท่าใด หากไม่ส่งคำร้องขอเครือข่ายจริง
   - ไม่สามารถยืนยันสูตรการหักเครดิตจริงต่อ 1 Act หรือต่อ 1 คำสั่ง Enhanced Command เนื่องจากคำนวณบนเซิร์ฟเวอร์ทั้งหมด
3. **ขอบเขตการ Decompile Android:** จากคลาสทั้งหมด 12,148 คลาสใน `classes.dex` และ `classes2.dex` มี 324 เมธอดที่ JADX 1.5.7 ถอดรหัสได้ไม่สมบูรณ์ (ส่วนใหญ่เป็นเมธอด UI/helper ที่ถูก R8 obfuscate) อย่างไรก็ตาม API routes (`ij0.java`, `ee4.java`), ตัวเข้ารหัส (`cp2.java`, `mz4.java`), ตัวกรองช่องอ่อนไหว (`lb1.java`), และท่อส่งเสียง (`a2d.java`, `c4d.java`) ถูกอ่านตรวจสอบโดยตรงครบถ้วน
4. **ความต่างของรุ่นข้ามแพลตฟอร์ม:** ไบนารีที่ตรวจสอบคือ **Windows `v1.0.1.33`** (7 ธ.ค. 2026) และ **Android `v3.1.0.6`** (ช่วง ธ.ค. 2026) ส่วน **macOS (`v1.0.1.126`)** และ **iOS (`v3.1.5`)** อ้างอิงจากข้อมูลทางการบนเว็บไซต์, Release API, และ App Store Listing เท่านั้น (ยังไม่ได้แกะไบนารี macOS/iOS โดยตรง) จึงอาจมีรายละเอียดการอัปเดตย่อย เช่น การเปิดใช้ `/v2/lan/prove` บน Android รุ่นที่ใหม่กว่า `3.1.0.6` ที่เกิดขึ้นหลังรุ่นที่ตรวจสอบนี้
