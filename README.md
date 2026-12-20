# Thacti — Personal Thai-First Hybrid BYOK Voice & Text Assistant

**Thacti** is a lightweight, privacy-first cross-platform assistant (**Windows Desktop + Android**) inspired by our deep static analysis of OpenActi, redesigned from the ground up for **Thai + English ("Tinglish") + Multi-Language Translation** with **BYOK Cloud AI (Groq Whisper + DeepSeek)**, **Optional Offline Mode (Ollama + whisper.cpp)**, and a **Serverless Pinned-TLS E2EE LAN/Tailscale Bridge**.

## Highlights

- **Ultra-Lean Footprint:**
  - Windows Desktop (`Tauri 2 + Rust`): `~2.92 MiB` NSIS installer (vs `125 MB` / `444 MB` unpacked Electron apps)
  - Android Companion & Floating Bubble (`Native Kotlin + Jetpack Compose`): `~2.33 MB` R8-minified APK (vs `178 MB` XAPK)
- **Zero Telemetry & Zero Trackers:**
  - Windows API keys encrypted via **Windows DPAPI** (`CryptProtectData`) + `secrecy::SecretString`
  - Android API keys encrypted via **Android Keystore (`AES-256-GCM`)**, `cleartextTrafficPermitted="false"`, `allowBackup="false"`, **0 Ad/Analytics SDKs**
- **Thai-First & Multi-Language Capabilities:**
  - **Right Ctrl Push-to-Talk** (Windows) & **Draggable Floating Bubble** (Android — keep using Gboard/ManMan!)
  - **Tinglish Preservation** + Self-Correction + 4 Thai Register Presets (`แชท` / `สุภาพ` / `ทางการ` / `Bullet`) with configurable polite particle (`ครับ` / `ค่ะ-คะ-นะคะ` / none)
  - **Free Multi-Language Translation:** Bidirectional auto-detect (`ไทย ↔ อังกฤษ`, `ไทย ↔ จีนตัวย่อ`, `ไทย ↔ จีนตัวเต็ม`, `ไทย ↔ ญี่ปุ่น`, `ไทย ↔ เกาหลี`) + custom target language picker
  - **Thai Banking Privacy Shield:** Automatically hides/blocks in **18 Thai banking & e-Wallet apps** (K PLUS, SCB EASY, Krungthai NEXT, Paotang, KMA, Bualuang, ttb touch, TrueMoney, etc.), password managers, and Thai/EN sensitive fields
- **Serverless Cross-Device Bridge (`thacti-e2ee-v1`):**
  - Pinned-TLS `wss://` over LAN Wi-Fi / Tailscale + **ECDH NIST P-256 + HKDF-SHA256 + AES-256-GCM**
  - QR Pairing (`thacti://pair?d=...`), **Phone Mic → PC Cursor**, Opt-in Clipboard Sync, and Desktop-First Prompt Studio sync
- **Power-User Tools:**
  - Dual-Script Snippets (Thai & English triggers like `;ที่อยู่`, `;email` + `{{date}}`/`{{time}}`)
  - Local Screen Capture + Isolated WinRT OCR + Pure-Rust Local QR Decoder (`rqrr`)
  - Optional **Offline Mode** (`Ollama localhost` + `whisper-cli.exe`) & Human-in-the-Loop Local Webhook Actions

## Repository Layout

```text
├── apps/
│   ├── windows-desktop/    # Tauri 2 + Rust workspace (6 crates + React/Vite/Tailwind UI)
│   └── android/            # Native Kotlin + Jetpack Compose + AccessibilityService Floating Bubble
├── docs/                   # Phase 1–4 Specs, QA Reports & Deep Analysis Blueprint
└── tasks/                  # Implementation Plans & Task Checklists
```

## Quick Build Commands

### Windows Desktop (`apps/windows-desktop/`)
```powershell
pnpm install
cargo test --manifest-path src-tauri/Cargo.toml --workspace
pnpm tauri build --bundles nsis
```

### Android (`apps/android/`)
```powershell
# Requires JDK 21 and Android SDK (compileSdk 36)
.\gradlew.bat testDebugUnitTest lintDebug assembleRelease
```
