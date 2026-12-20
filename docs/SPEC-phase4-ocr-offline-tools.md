# Spec — Phase 4: Local Screen OCR, QR Decoder, Offline Mode (Ollama + Whisper) & Local Actions

- **รหัสเอกสาร:** `SPEC-phase4-ocr-offline-tools` (v1.0)
- **วันที่จัดทำ:** 20 ธันวาคม 2026

## ขอบเขตการทำงาน Phase 4
1. **Local Screen Capture + Isolated WinRT OCR + Local QR Decoder (`crates/screen-ocr`):**
   - จับภาพหน้าจอด้วย Windows GDI (`BitBlt`) เป็น PNG ใน RAM
   - ถอดรหัส QR Code ในเครื่องด้วย Pure Rust (`rqrr` + `image`)
   - ดึงข้อความด้วย `Windows.Media.Ocr.OcrEngine` ผ่านโปรเซสลูกแบบแยก (Isolated Subprocess + 10s Timeout) เพื่อกัน WinRT ค้าง
   - ส่งผลข้อความที่อ่านได้ต่อไปยัง DeepSeek (`TH ↔ EN` / สรุป / ขัดเกลา) หรือคัดลอกได้ทันที
2. **Private / Offline Mode (Ollama + Local `whisper-cli`):**
   - ปุ่มสลับ **Offline Mode** ใน Settings: เปลี่ยน LLM ไปยิง **Ollama / LM Studio** (`http://localhost:11434/v1/chat/completions`) และเปลี่ยน STT ไปเรียก **`whisper-cli.exe`** (`whisper.cpp` sidecar) ในเครื่อง — ทราฟฟิกออกนอกเครื่อง = `0`
3. **Local Actions / Webhook Runner (Human-in-the-Loop):**
   - บันทึก Custom Webhook Actions (POST JSON พร้อม `{{text}}` placeholder) ใน SQLite และแสดงกล่องยืนยันก่อนยิงคำสั่งทุกครั้ง (ไม่ฝาก OAuth Token ไว้ที่ Cloud ของบริษัทอื่น)
