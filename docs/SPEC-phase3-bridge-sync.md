# Spec — Phase 3: Serverless LAN/Tailscale E2EE Bridge, Phone Mic, Prompt Studio & Dual-Script Snippets

- **รหัสเอกสาร:** `SPEC-phase3-bridge-sync` (v1.0 — Approved)
- **วันที่จัดทำ:** 20 ธันวาคม 2026
- **ขอบเขต:** เชื่อมต่อ **Thacti Windows (`apps/windows-desktop`) ↔ Thacti Android (`apps/android`)** โดยตรงแบบ **Zero-Cloud Server**

## 1. สถาปัตยกรรมความปลอดภัย (`thacti-e2ee-v1` over Pinned TLS)
1. **Zero Cleartext Traffic:** Windows รัน embedded WebSocket server (`wss://0.0.0.0:47821/ws`) พร้อม Self-Signed TLS Certificate (`rcgen`) ที่ฝัง SHA-256 Fingerprint ลงใน QR Code; Android ใช้ OkHttp Pinned TrustManager ยืนยัน Fingerprint ตรงกัน 100% จึงรักษา `cleartextTrafficPermitted="false"` ได้ตลอดกาล
2. **Application-Layer E2EE (`thacti-e2ee-v1`):**
   - Key Agreement: **ECDH NIST P-256 (`secp256r1`)** (มาตรฐานที่มีอยู่ใน Android JCA ตั้งแต่ API 21 และ Rust `p256`)
   - Key Derivation: **HKDF-HMAC-SHA256** (info = `"thacti-e2ee-v1"`, output = 32-byte AES-256 key)
   - AEAD Cipher: **AES-256-GCM** พร้อมสุ่ม Nonce 96-bit ใหม่ทุกข้อความ (AAD = `senderDeviceId`)
3. **Serverless Pairing Payload (`thacti://pair?...`):**
   - แสดงเป็น **QR Code (SVG)** + รหัสคัดลอกบนหน้า Windows Settings (อายุ 2 นาที, One-Time Token):
     `{ v: 1, deviceId, deviceName, lanIp, tailscaleIp, port, tlsCertSha256, pubKeySpkiB64, pairingToken, expiresAt }`
   - Android เชื่อมต่อ `lanIp` ก่อน หากอยู่นอกบ้านสลับไป `tailscaleIp` (`100.64.0.0/10`) อัตโนมัติ

## 2. ฟีเจอร์หลักใน Phase 3
1. **Phone Mic → PC Cursor (`phone_mic_text`):** พูดใส่มือถือ Android (Groq + DeepSeek) → ส่งข้อความ E2EE ตรงเข้า Windows → ตรวจ `PrivacyGuard` → วางลงเคอร์เซอร์ PC ทันที (ไม่กด Enter)
2. **Opt-in Clipboard Sync (`clipboard_sync`):** ปิดเป็นค่าเริ่มต้น ส่งข้อความ Clipboard ข้ามเครื่องได้เมื่อเปิดใช้งานหรือกดส่งด้วยตัวเอง
3. **Desktop-First Prompt Studio (`custom_prompts` + `prompts_sync`):** สร้าง/แก้ไข Custom AI Prompts บน Windows แล้วรันได้ทั้งใน Quick AI (`Alt+Space`) และซิงก์ไป Android
4. **Dual-Script Snippets (`snippets`):** รองรับ Trigger **ทั้งภาษาไทยและอังกฤษ** (เช่น `;ที่อยู่`, `;บัญชี`, `;email` แก้ข้อจำกัด ASCII-only ของ Acti) พร้อมตัวแปร `{{date}}`, `{{time}}`, `{{clipboard}}`
