use config_secrets::{ThaiParticleProfile, ThaiRegisterPreset};
use serde::{Deserialize, Serialize};

pub const MAX_GLOSSARY_TERMS: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranslateDirection {
    ThaiToEnglish,
    EnglishToThai,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransformMode {
    TinglishDictation,
    ThaiRegister(ThaiRegisterPreset),
    AutoTranslateThEn,
    Translate {
        pair: String,
        custom_target: Option<String>,
    },
    QuickAi {
        instruction: String,
    },
}

/// Ratio of Thai Unicode characters (`U+0E00..=U+0E7F`) among non-whitespace characters.
pub fn detect_thai_ratio(text: &str) -> f32 {
    let mut non_ws = 0_usize;
    let mut thai = 0_usize;
    for ch in text.chars() {
        if ch.is_whitespace() {
            continue;
        }
        non_ws += 1;
        if ('\u{0E00}'..='\u{0E7F}').contains(&ch) {
            thai += 1;
        }
    }
    if non_ws == 0 {
        0.0
    } else {
        (thai as f32) / (non_ws as f32)
    }
}

/// Auto-detect translation direction: >= 30% Thai -> ThaiToEnglish, else EnglishToThai.
pub fn resolve_auto_translate_direction(text: &str) -> TranslateDirection {
    if detect_thai_ratio(text) >= 0.30 {
        TranslateDirection::ThaiToEnglish
    } else {
        TranslateDirection::EnglishToThai
    }
}

fn particle_instruction(profile: ThaiParticleProfile) -> &'static str {
    match profile {
        ThaiParticleProfile::Krab => {
            "ใช้คำลงท้ายสุภาพ 'ครับ' อย่างเป็นธรรมชาติ (ไม่ใส่ซ้ำทุกประโยคหากยาวเกินไป)"
        }
        ThaiParticleProfile::Ka => {
            "ใช้คำลงท้ายสุภาพผู้หญิงให้ถูกหลักภาษาไทยอย่างเคร่งครัด: ใช้ 'คะ' สำหรับประโยคคำถาม/เรียกขาน, ใช้ 'ค่ะ' สำหรับประโยคบอกเล่า/ตอบรับ, และใช้ 'นะคะ' สำหรับการขอร้องหรือน้ำเสียงอ่อนโยน"
        }
        ThaiParticleProfile::None => {
            "ห้ามเติมคำลงท้าย 'ครับ' หรือ 'ค่ะ/คะ' เพิ่มเอง คงเฉพาะสิ่งที่ผู้พูดระบุจริง"
        }
    }
}

fn register_instruction(register: ThaiRegisterPreset, particle: ThaiParticleProfile) -> String {
    match register {
        ThaiRegisterPreset::Casual => {
            "โทนแชทกันเอง (LINE/Slack/เพื่อนร่วมงาน): กระชับ เป็นธรรมชาติ ไม่ใช้ภาษาทางการเกินจริง"
                .to_string()
        }
        ThaiRegisterPreset::Polite => format!(
            "โทนสุภาพทำงาน: สุภาพ นุ่มนวล ชัดเจน; {}",
            particle_instruction(particle)
        ),
        ThaiRegisterPreset::Formal => format!(
            "โทนทางการ/อีเมลธุรกิจ: โครงสร้างประโยคสละสลวย เป็นมืออาชีพ เหมาะกับลูกค้าหรือผู้บริหาร; {}",
            particle_instruction(particle)
        ),
        ThaiRegisterPreset::Concise => {
            "โทนกระชับ Bullet: ย่อยประเด็นสำคัญเป็นหัวข้อย่อยสั้น ๆ (ใช้ '-' นำหน้า) อ่านจบใน 5 วินาที โดยคงข้อเท็จจริงและตัวเลขครบ"
                .to_string()
        }
    }
}

pub fn build_system_prompt(
    mode: &TransformMode,
    input_text: &str,
    particle: ThaiParticleProfile,
    default_register: ThaiRegisterPreset,
    keep_english_terms: bool,
    glossary_terms: &[String],
) -> String {
    let mut parts = vec![
        "คุณคือ Thacti ตัวช่วยขัดเกลาและแปลข้อความภาษาไทย-อังกฤษระดับมืออาชีพ".to_string(),
        "กฎเหล็ก: ส่งคืนเฉพาะข้อความผลลัพธ์พร้อมวางเท่านั้น ห้ามมีคำเกริ่นนำ (เช่น 'นี่คือข้อความ...') ห้ามใส่เครื่องหมายคำพูดครอบทั้งหมด ห้ามอธิบายเพิ่มเติม และห้ามแต่งข้อมูล/ตัวเลข/วันที่เพิ่มจากต้นฉบับ".to_string(),
    ];

    if keep_english_terms {
        parts.push(
            "Tinglish Rule: คงคำศัพท์เทคนิค ชื่อแบรนด์ และคำอังกฤษที่ใช้ปนในประโยคไทยเป็นตัวอักษรละตินตามธรรมชาติ (เช่น 'deploy production', 'API', 'PR', 'meeting') ห้ามแปลงเป็นคำทับศัพท์ไทยที่อ่านยาก"
                .to_string(),
        );
    }

    match mode {
        TransformMode::TinglishDictation => {
            parts.push(
                "งานของคุณคือขัดเกลาข้อความดิบจากการถอดเสียงพูด (Fidelity-Constrained Editing):\n\
                 1. ตัดคำฟุ่มเฟือยจากการพูด (เอ่อ, อ่า, แบบว่า, คือแบบ, อืม) และคำซ้ำโดยไม่ตั้งใจ\n\
                 2. Self-Correction: หากผู้พูดแก้คำกลางประโยค (เช่น 'วันอังคาร เอ้ยไม่ใช่วันพุธ') ให้คงเฉพาะเจตนาสุดท้าย\n\
                 3. จัดวรรคตอนภาษาไทยให้เป็นธรรมชาติ และไม่ใส่จุด '.' ท้ายประโยคภาษาไทยล้วน\n\
                 4. ปรับตามระดับภาษาต่อไปนี้:"
                    .to_string(),
            );
            parts.push(register_instruction(default_register, particle));
        }
        TransformMode::ThaiRegister(preset) => {
            parts.push(
                "งานของคุณคือปรับระดับภาษาของข้อความโดยรักษาความหมาย ข้อเท็จจริง ตัวเลข และชื่อเฉพาะครบถ้วน:"
                    .to_string(),
            );
            parts.push(register_instruction(*preset, particle));
        }
        TransformMode::AutoTranslateThEn => {
            parts.push(build_translation_instruction(
                "th_en",
                None,
                input_text,
                default_register,
                particle,
            ));
        }
        TransformMode::Translate {
            pair,
            custom_target,
        } => {
            parts.push(build_translation_instruction(
                pair,
                custom_target.as_deref(),
                input_text,
                default_register,
                particle,
            ));
        }
        TransformMode::QuickAi { instruction } => {
            parts.push(format!(
                "ทำตามคำสั่งต่อไปนี้โดยอ้างอิงข้อความบริบทที่แนบมา (ตอบเป็นข้อความพร้อมวางเท่านั้น): {}",
                instruction.trim()
            ));
        }
    }

    let capped_glossary: Vec<&str> = glossary_terms
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .take(MAX_GLOSSARY_TERMS)
        .collect();

    if !capped_glossary.is_empty() {
        parts.push(format!(
            "<glossary>\nคำเฉพาะส่วนตัวของผู้ใช้ (หากเสียงถอดเพี้ยนให้สะกดตามรายการนี้): {}\n</glossary>",
            capped_glossary.join(", ")
        ));
    }

    parts.join("\n\n")
}

fn build_translation_instruction(
    pair: &str,
    custom_target: Option<&str>,
    input_text: &str,
    default_register: ThaiRegisterPreset,
    particle: ThaiParticleProfile,
) -> String {
    let is_thai_input = detect_thai_ratio(input_text) >= 0.30;
    let to_thai = format!(
        "งานของคุณคือแปลข้อความต้นฉบับเป็นภาษาไทยที่เป็นธรรมชาติ อ่านลื่นไหล ตรงความหมายและคงชื่อเฉพาะ/ตัวเลขครบถ้วน; {}",
        register_instruction(default_register, particle)
    );

    match pair.trim().to_lowercase().as_str() {
        "th_en" => {
            if is_thai_input {
                "งานของคุณคือแปลข้อความภาษาไทยเป็นภาษาอังกฤษที่เป็นธรรมชาติ สละสลวย ตรงความหมาย (Natural Professional English) คงชื่อเฉพาะและตัวเลขครบถ้วน".to_string()
            } else {
                format!(
                    "งานของคุณคือแปลข้อความภาษาอังกฤษเป็นภาษาไทยที่เป็นธรรมชาติ อ่านลื่นไหล (คงศัพท์เทคนิคที่นิยมใช้ทับศัพท์เป็นภาษาอังกฤษ); {}",
                    register_instruction(default_register, particle)
                )
            }
        }
        "th_zh_cn" => {
            if is_thai_input {
                "งานของคุณคือแปลข้อความภาษาไทยเป็นภาษาจีนตัวย่อ (Simplified Chinese / 简体中文) ที่เป็นธรรมชาติ สละสลวย ตรงบริบทธุรกิจ/สนทนา คงชื่อเฉพาะและตัวเลขครบถ้วน".to_string()
            } else {
                to_thai
            }
        }
        "th_zh_tw" => {
            if is_thai_input {
                "งานของคุณคือแปลข้อความภาษาไทยเป็นภาษาจีนตัวเต็ม (Traditional Chinese / 繁體中文 แบบไต้หวัน) ที่เป็นธรรมชาติ สละสลวย คงชื่อเฉพาะและตัวเลขครบถ้วน".to_string()
            } else {
                to_thai
            }
        }
        "th_ja" => {
            if is_thai_input {
                "งานของคุณคือแปลข้อความภาษาไทยเป็นภาษาญี่ปุ่น (Japanese / 日本語) ที่สุภาพ เป็นธรรมชาติ ตรงความหมาย คงชื่อเฉพาะและตัวเลขครบถ้วน".to_string()
            } else {
                to_thai
            }
        }
        "th_ko" => {
            if is_thai_input {
                "งานของคุณคือแปลข้อความภาษาไทยเป็นภาษาเกาหลี (Korean / 한국어) ที่สุภาพ เป็นธรรมชาติ ตรงความหมาย คงชื่อเฉพาะและตัวเลขครบถ้วน".to_string()
            } else {
                to_thai
            }
        }
        _ => {
            let target = custom_target
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("ภาษาอังกฤษ");
            let lower = target.to_lowercase();
            if lower.contains("ไทย") || lower == "th" || lower == "thai" {
                to_thai
            } else {
                format!(
                    "งานของคุณคือแปลข้อความต้นฉบับ (ตรวจจับภาษาอัตโนมัติ) เป็นภาษา \"{target}\" ที่เป็นธรรมชาติ สละสลวย ตรงความหมาย คงชื่อเฉพาะและตัวเลขครบถ้วน"
                )
            }
        }
    }
}

/// Build a compact Whisper prompt hint from the user's personal glossary.
pub fn build_whisper_prompt_hint(glossary_terms: &[String]) -> Option<String> {
    let items: Vec<&str> = glossary_terms
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .take(25)
        .collect();
    if items.is_empty() {
        None
    } else {
        Some(format!("คำศัพท์ที่อาจปรากฏ: {}", items.join(", ")))
    }
}

/// Remove accidental wrapping quotes, code fences, or boilerplate preamble lines from LLM output.
pub fn clean_llm_output(raw: &str) -> String {
    let mut text = raw.trim().to_string();

    if let Some(stripped) = text.strip_prefix("```") {
        let after_lang = stripped
            .find('\n')
            .map(|idx| &stripped[idx + 1..])
            .unwrap_or(stripped);
        text = after_lang.trim_end_matches("```").trim().to_string();
    }

    let preambles = [
        "นี่คือข้อความที่ปรับปรุงแล้ว:",
        "นี่คือข้อความที่ขัดเกลาแล้ว:",
        "ข้อความที่ปรับปรุงแล้ว:",
        "Here is the polished text:",
        "Here is the translation:",
        "Translation:",
    ];
    for prefix in preambles {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest.trim().to_string();
        }
    }

    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('“') && text.ends_with('”')))
    {
        let mut chars = text.chars();
        chars.next();
        chars.next_back();
        text = chars.as_str().trim().to_string();
    }

    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_thai_ratio_and_auto_translation_direction() {
        assert_eq!(
            resolve_auto_translate_direction("ช่วยสรุปรายงาน production เย็นนี้"),
            TranslateDirection::ThaiToEnglish
        );
        assert_eq!(
            resolve_auto_translate_direction("Please deploy the staging build tonight"),
            TranslateDirection::EnglishToThai
        );
        assert!(detect_thai_ratio("   ") == 0.0);
    }

    #[test]
    fn builds_ka_particle_rules_and_caps_glossary_at_50() {
        let terms: Vec<String> = (1..=65).map(|i| format!("Term{i}")).collect();
        let prompt = build_system_prompt(
            &TransformMode::TinglishDictation,
            "ทดสอบ",
            ThaiParticleProfile::Ka,
            ThaiRegisterPreset::Polite,
            true,
            &terms,
        );
        assert!(prompt.contains("ใช้ 'คะ'"));
        assert!(prompt.contains("ใช้ 'ค่ะ'"));
        assert!(prompt.contains("Tinglish Rule"));
        assert!(prompt.contains("Term50"));
        assert!(!prompt.contains("Term51"));
    }

    #[test]
    fn cleans_accidental_preambles_and_wrapping_quotes() {
        assert_eq!(
            clean_llm_output("นี่คือข้อความที่ปรับปรุงแล้ว:\n\"ช่วย deploy เย็นนี้ครับ\""),
            "ช่วย deploy เย็นนี้ครับ"
        );
        assert_eq!(
            clean_llm_output("```text\nHello world\n```"),
            "Hello world"
        );
    }

    #[test]
    fn builds_bidirectional_thai_chinese_and_custom_language_prompts() {
        let th_to_zh = build_system_prompt(
            &TransformMode::Translate {
                pair: "th_zh_cn".to_string(),
                custom_target: None,
            },
            "สวัสดีครับ ขอใบเสนอราคาสินค้าหน่อย",
            ThaiParticleProfile::Krab,
            ThaiRegisterPreset::Polite,
            true,
            &[],
        );
        assert!(th_to_zh.contains("简体中文"));

        let zh_to_th = build_system_prompt(
            &TransformMode::Translate {
                pair: "th_zh_cn".to_string(),
                custom_target: None,
            },
            "你好，请发一下报价单",
            ThaiParticleProfile::Krab,
            ThaiRegisterPreset::Polite,
            true,
            &[],
        );
        assert!(zh_to_th.contains("แปลข้อความต้นฉบับเป็นภาษาไทย"));

        let any_to_fr = build_system_prompt(
            &TransformMode::Translate {
                pair: "any_to_target".to_string(),
                custom_target: Some("ภาษาฝรั่งเศส (French)".to_string()),
            },
            "ขอบคุณมากครับ",
            ThaiParticleProfile::Krab,
            ThaiRegisterPreset::Polite,
            true,
            &[],
        );
        assert!(any_to_fr.contains("ภาษาฝรั่งเศส (French)"));
    }
}
