import type {
  AppSettings,
  ThaiParticleProfile,
  ThaiRegisterPreset,
} from "../../lib/ipc";

interface ThaiProfilePanelProps {
  settings: AppSettings;
  onChange: (next: AppSettings) => void;
}

const PARTICLES: { value: ThaiParticleProfile; label: string; desc: string }[] = [
  { value: "krab", label: "ครับ", desc: "ใช้คำลงท้าย \"ครับ\" ในโหมดสุภาพ" },
  { value: "ka", label: "ค่ะ / คะ / นะคะ", desc: "ผัน \"คะ\" คำถาม และ \"ค่ะ\" บอกเล่าอัตโนมัติ" },
  { value: "none", label: "ไม่เติมคำลงท้าย", desc: "คงเฉพาะสิ่งที่ผู้ใช้พูดจริง" },
];

const REGISTERS: { value: ThaiRegisterPreset; label: string; desc: string }[] = [
  { value: "casual", label: "แชทกันเอง", desc: "กระชับ เป็นธรรมชาติ เหมาะกับ LINE / เพื่อนร่วมงาน" },
  { value: "polite", label: "สุภาพทำงาน", desc: "สุภาพ นุ่มนวล ใช้คำลงท้ายตามโปรไฟล์" },
  { value: "formal", label: "ทางการ / อีเมล", desc: "สละสลวย เป็นทางการ สำหรับลูกค้าหรือผู้บริหาร" },
  { value: "concise", label: "กระชับ Bullet", desc: "สรุปเป็นประเด็นสั้น ๆ อ่านจบใน 5 วินาที" },
];

const TRANSLATION_PAIRS: { value: string; label: string; desc: string }[] = [
  { value: "th_en", label: "ไทย ↔ อังกฤษ", desc: "ตรวจจับและแปลสลับไทย-อังกฤษอัตโนมัติ" },
  { value: "th_zh_cn", label: "ไทย ↔ จีนตัวย่อ", desc: "ไทย ↔ 简体中文 อัตโนมัติ" },
  { value: "th_zh_tw", label: "ไทย ↔ จีนตัวเต็ม", desc: "ไทย ↔ 繁體中文 (ไต้หวัน) อัตโนมัติ" },
  { value: "th_ja", label: "ไทย ↔ ญี่ปุ่น", desc: "ไทย ↔ 日本語 อัตโนมัติ" },
  { value: "th_ko", label: "ไทย ↔ เกาหลี", desc: "ไทย ↔ 한국어 อัตโนมัติ" },
  { value: "any_to_target", label: "เลือกภาษาปลายทางอิสระ", desc: "แปลจากภาษาใดก็ได้ไปภาษาที่กำหนดเอง" },
];

const POPULAR_LANGUAGES = [
  "จีนตัวย่อ (Simplified Chinese)",
  "จีนตัวเต็ม (Traditional Chinese)",
  "ภาษาไทย (Thai)",
  "ภาษาอังกฤษ (English)",
  "ภาษาญี่ปุ่น (Japanese)",
  "ภาษาเกาหลี (Korean)",
  "ภาษาเวียดนาม (Vietnamese)",
  "ภาษาฝรั่งเศส (French)",
  "ภาษาเยอรมัน (German)",
  "ภาษาสเปน (Spanish)",
  "ภาษารัสเซีย (Russian)",
  "ภาษาอาหรับ (Arabic)",
];

export function ThaiProfilePanel({ settings, onChange }: ThaiProfilePanelProps) {
  return (
    <div className="space-y-5 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
      <div>
        <h3 className="text-base font-semibold text-slate-100">
          โปรไฟล์ภาษาไทย + อังกฤษ (Tinglish & Register)
        </h3>
        <p className="mt-1 text-xs text-slate-400">
          กำหนดระดับภาษาและคำลงท้ายเริ่มต้นเมื่อปล่อยปุ่ม <kbd className="rounded bg-slate-800 px-1.5 py-0.5 text-slate-200">Right Ctrl</kbd>
        </p>
      </div>

      <div>
        <label className="text-xs font-medium text-slate-300">โปรไฟล์คำลงท้ายภาษาไทย</label>
        <div className="mt-2 grid grid-cols-1 gap-2 sm:grid-cols-3">
          {PARTICLES.map((item) => {
            const active = settings.thaiParticle === item.value;
            return (
              <button
                key={item.value}
                type="button"
                onClick={() => onChange({ ...settings, thaiParticle: item.value })}
                className={`rounded-xl border p-3 text-left transition ${
                  active
                    ? "border-indigo-500 bg-indigo-500/15 text-slate-100"
                    : "border-slate-800 bg-slate-950/60 text-slate-300 hover:border-slate-700"
                }`}
              >
                <div className="text-sm font-semibold">{item.label}</div>
                <div className="mt-0.5 text-[11px] text-slate-400">{item.desc}</div>
              </button>
            );
          })}
        </div>
      </div>

      <div>
        <label className="text-xs font-medium text-slate-300">ระดับภาษาเริ่มต้น (Default Register)</label>
        <div className="mt-2 grid grid-cols-1 gap-2 sm:grid-cols-2">
          {REGISTERS.map((item) => {
            const active = settings.defaultRegister === item.value;
            return (
              <button
                key={item.value}
                type="button"
                onClick={() => onChange({ ...settings, defaultRegister: item.value })}
                className={`rounded-xl border p-3 text-left transition ${
                  active
                    ? "border-sky-500 bg-sky-500/15 text-slate-100"
                    : "border-slate-800 bg-slate-950/60 text-slate-300 hover:border-slate-700"
                }`}
              >
                <div className="text-sm font-semibold">{item.label}</div>
                <div className="mt-0.5 text-[11px] text-slate-400">{item.desc}</div>
              </button>
            );
          })}
        </div>
      </div>

      <div className="grid grid-cols-1 gap-3 border-t border-slate-800 pt-4 sm:grid-cols-3">
        <label className="flex cursor-pointer items-center justify-between rounded-xl border border-slate-800 bg-slate-950/50 px-3.5 py-2.5 text-xs text-slate-200">
          <span>คงศัพท์อังกฤษ (Tinglish)</span>
          <input
            type="checkbox"
            checked={settings.keepEnglishTerms}
            onChange={(e) => onChange({ ...settings, keepEnglishTerms: e.target.checked })}
            className="h-4 w-4 accent-indigo-500"
          />
        </label>

        <label className="flex cursor-pointer items-center justify-between rounded-xl border border-slate-800 bg-slate-950/50 px-3.5 py-2.5 text-xs text-slate-200">
          <span>วางข้อความทันทีเมื่อปล่อยปุ่ม</span>
          <input
            type="checkbox"
            checked={settings.autoInsert}
            onChange={(e) => onChange({ ...settings, autoInsert: e.target.checked })}
            className="h-4 w-4 accent-indigo-500"
          />
        </label>

        <label className="flex cursor-pointer items-center justify-between rounded-xl border border-slate-800 bg-slate-950/50 px-3.5 py-2.5 text-xs text-slate-200">
          <span>หรี่เสียงสื่อขณะอัด (Ducking)</span>
          <input
            type="checkbox"
            checked={settings.audioDucking}
            onChange={(e) => onChange({ ...settings, audioDucking: e.target.checked })}
            className="h-4 w-4 accent-indigo-500"
          />
        </label>
      </div>

      <div className="space-y-2.5 border-t border-slate-800 pt-4">
        <label className="text-xs font-medium text-slate-300">
          คู่ภาษาแปลเริ่มต้น (สำหรับคีย์ลัด <kbd className="rounded bg-slate-800 px-1.5 py-0.5 text-slate-200">Alt+T</kbd> และปุ่มแปลบน Action Pill)
        </label>
        <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
          {TRANSLATION_PAIRS.map((pair) => {
            const active = settings.translationPair === pair.value;
            return (
              <button
                key={pair.value}
                type="button"
                onClick={() => onChange({ ...settings, translationPair: pair.value })}
                className={`rounded-xl border p-2.5 text-left transition ${
                  active
                    ? "border-emerald-500 bg-emerald-500/15 text-slate-100"
                    : "border-slate-800 bg-slate-950/60 text-slate-300 hover:border-slate-700"
                }`}
              >
                <div className="text-xs font-semibold">{pair.label}</div>
                <div className="mt-0.5 text-[10px] text-slate-400">{pair.desc}</div>
              </button>
            );
          })}
        </div>

        {settings.translationPair === "any_to_target" ? (
          <div className="grid grid-cols-1 gap-2 pt-1 sm:grid-cols-2">
            <select
              value={
                POPULAR_LANGUAGES.includes(settings.customTargetLanguage)
                  ? settings.customTargetLanguage
                  : ""
              }
              onChange={(e) => {
                if (e.target.value) {
                  onChange({ ...settings, customTargetLanguage: e.target.value });
                }
              }}
              className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-200"
            >
              <option value="">— เลือกจากภาษายอดนิยม —</option>
              {POPULAR_LANGUAGES.map((lang) => (
                <option key={lang} value={lang}>
                  {lang}
                </option>
              ))}
            </select>
            <input
              type="text"
              value={settings.customTargetLanguage}
              onChange={(e) => onChange({ ...settings, customTargetLanguage: e.target.value })}
              placeholder="หรือพิมพ์ชื่อภาษาใดก็ได้ เช่น ภาษาลาว, อิตาลี..."
              className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100 focus:border-emerald-500 focus:outline-none"
            />
          </div>
        ) : null}
      </div>
    </div>
  );
}
