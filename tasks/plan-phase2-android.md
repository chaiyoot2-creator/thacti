# Implementation Plan: Thacti Phase 2 — Android Companion & Floating Bubble

- **อ้างอิง Spec:** [docs/SPEC-phase2-android.md](../docs/SPEC-phase2-android.md) (v1.1 — Approved)
- **รายการงานละเอียด:** [tasks/todo-phase2-android.md](todo-phase2-android.md)
- **รายงาน QA:** [docs/PHASE2_QA_REPORT.md](../docs/PHASE2_QA_REPORT.md)
- **สถานะ:** เสร็จสมบูรณ์ (Automated Tests, Lint, Debug & Release APK `2.26 MB` ผ่านทั้งหมด)

## Task Index
- [x] **Task P2-0:** ติดตั้ง Temurin JDK 21 คู่ขนานและเตรียม Gradle 8.11.1 Wrapper + `local.properties`
- [x] **Task P2-1:** สร้าง Android Project Scaffold (`apps/android/`), `AndroidManifest.xml` (`allowBackup=false`, `cleartextTrafficPermitted=false`) และ Resources
- [x] **Task P2-2:** สร้าง `storage/` (`core-storage`: Room DB, Android Keystore AES-256-GCM, 18 Thai Banks Seed, 15-min Recovery Buffer)
- [x] **Task P2-3:** สร้าง `audio/` (`audio-engine`: Pure Kotlin 16 kHz WAV Encoder, `AudioRecord`, `VoiceCaptureForegroundService`)
- [x] **Task P2-4:** สร้าง `ai/` (`byok-router`: `ThaiPromptEngine` 100% parity กับ Windows + `GroqSttClient` + `DeepSeekLlmClient`)
- [x] **Task P2-5:** สร้าง `bubble/` (`bubble-accessibility`: `ThaiPrivacyGuard`, `SafeTextInjector` 3-Tier, `ThactiBubbleService` Draggable Overlay + Action Sheet, `ThactiQuickTileService`)
- [x] **Task P2-6:** สร้าง `ui/` (`companion-ui`: Jetpack Compose 4 แท็บ + Permission Onboarding Guide)
- [x] **Task P2-7:** เขียน JVM Unit Tests + `MockWebServer` Tests, รัน `testDebugUnitTest` + `lintDebug`, และ Build `assembleDebug` + `assembleRelease` (**`2.26 MB`**) พร้อมสรุป `docs/PHASE2_QA_REPORT.md`
