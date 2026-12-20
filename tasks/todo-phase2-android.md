# Task List: Thacti Phase 2 — Android Companion & Floating Bubble

- **อ้างอิงแผน:** [tasks/plan-phase2-android.md](plan-phase2-android.md)
- **อ้างอิง Spec:** [docs/SPEC-phase2-android.md](../docs/SPEC-phase2-android.md)

- [x] **Task P2-0:** ติดตั้ง Temurin JDK 21 (`21.0.13`) และเตรียม Gradle 8.11.1 Wrapper + `local.properties` (`compileSdk = 36`)
- [x] **Task P2-1:** สร้าง Gradle Kotlin DSL, `AndroidManifest.xml` (5 permissions + Accessibility, `allowBackup="false"`, `cleartextTrafficPermitted="false"`), Accessibility XML และ Launcher/Tile icons
- [x] **Task P2-2:** สร้าง `storage/` (`ThactiModels`, `KeystoreVault`, `ThaiBanksSeed`, `ThactiDatabase`, `RecoveryBuffer`)
- [x] **Task P2-3:** สร้าง `audio/` (`WavEncoder`, `AudioRecorderEngine`, `VoiceCaptureForegroundService`)
- [x] **Task P2-4:** สร้าง `ai/` (`ThaiPromptEngine`, `GroqSttClient`, `DeepSeekLlmClient`)
- [x] **Task P2-5:** สร้าง `bubble/` (`ThaiPrivacyGuard`, `SafeTextInjector`, `ThactiBubbleService`, `ThactiQuickTileService`)
- [x] **Task P2-6:** สร้าง `ui/` (`ThactiApp`, `MainActivity` Jetpack Compose 4 แท็บ + Onboarding Banner)
- [x] **Task P2-7:** รัน `testDebugUnitTest` + `lintDebug` + `assembleDebug` + `assembleRelease` (**`2.26 MB` APK**) ผ่านทั้งหมด และบันทึก [docs/PHASE2_QA_REPORT.md](../docs/PHASE2_QA_REPORT.md)
- [ ] **Manual Device QA:** ติดตั้ง `app-debug.apk` ผ่าน ADB เพื่อทดสอบจริงบนมือถือ (LINE, Chrome, K PLUS/SCB EASY)
