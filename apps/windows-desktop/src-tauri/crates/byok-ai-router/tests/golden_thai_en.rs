use byok_ai_router::{
    build_system_prompt, clean_llm_output, resolve_auto_translate_direction, DeepSeekLlmProvider,
    LlmProvider, LlmTransformRequest, TransformMode, TranslateDirection,
};
use config_secrets::{ThaiParticleProfile, ThaiRegisterPreset};
use secrecy::SecretString;
use tokio_util::sync::CancellationToken;

struct GoldenCase {
    name: &'static str,
    input: &'static str,
    mode: TransformMode,
    particle: ThaiParticleProfile,
    expected_direction: Option<TranslateDirection>,
    expected_prompt_substring: &'static str,
}

fn golden_15_cases() -> Vec<GoldenCase> {
    vec![
        GoldenCase {
            name: "01_tinglish_deploy",
            input: "เอ่อ ช่วยเช็ก PR แล้ว deploy staging เย็นนี้",
            mode: TransformMode::TinglishDictation,
            particle: ThaiParticleProfile::Krab,
            expected_direction: None,
            expected_prompt_substring: "Tinglish Rule",
        },
        GoldenCase {
            name: "02_self_correction_day",
            input: "นัดประชุมวันอังคาร เอ้ยไม่ใช่วันพุธบ่ายสอง",
            mode: TransformMode::TinglishDictation,
            particle: ThaiParticleProfile::Krab,
            expected_direction: None,
            expected_prompt_substring: "Self-Correction",
        },
        GoldenCase {
            name: "03_ka_question_particle",
            input: "ส่งไฟล์รายงานให้หรือยัง",
            mode: TransformMode::ThaiRegister(ThaiRegisterPreset::Polite),
            particle: ThaiParticleProfile::Ka,
            expected_direction: None,
            expected_prompt_substring: "ใช้ 'คะ' สำหรับประโยคคำถาม",
        },
        GoldenCase {
            name: "04_ka_statement_particle",
            input: "ได้รับเอกสารเรียบร้อยแล้ว",
            mode: TransformMode::ThaiRegister(ThaiRegisterPreset::Polite),
            particle: ThaiParticleProfile::Ka,
            expected_direction: None,
            expected_prompt_substring: "ใช้ 'ค่ะ' สำหรับประโยคบอกเล่า",
        },
        GoldenCase {
            name: "05_no_particle_mode",
            input: "สรุปยอดขายไตรมาส 3 อยู่ที่ 1,250,000 บาท",
            mode: TransformMode::ThaiRegister(ThaiRegisterPreset::Polite),
            particle: ThaiParticleProfile::None,
            expected_direction: None,
            expected_prompt_substring: "ห้ามเติมคำลงท้าย",
        },
        GoldenCase {
            name: "06_casual_line_chat",
            input: "เดี๋ยวอีกสิบนาทีถึงร้านนะ สั่งกาแฟรอเลย",
            mode: TransformMode::ThaiRegister(ThaiRegisterPreset::Casual),
            particle: ThaiParticleProfile::Krab,
            expected_direction: None,
            expected_prompt_substring: "โทนแชทกันเอง",
        },
        GoldenCase {
            name: "07_formal_business_email",
            input: "ขอเลื่อนการส่งมอบงานออกไปอีก 2 วันเนื่องจากรอผลทดสอบระบบ",
            mode: TransformMode::ThaiRegister(ThaiRegisterPreset::Formal),
            particle: ThaiParticleProfile::Krab,
            expected_direction: None,
            expected_prompt_substring: "โทนทางการ/อีเมลธุรกิจ",
        },
        GoldenCase {
            name: "08_concise_bullet",
            input: "วันนี้ทำสามอย่างคือแก้บั๊กล็อกอิน อัปเดตฐานข้อมูล แล้วก็เทสต์ระบบชำระเงิน",
            mode: TransformMode::ThaiRegister(ThaiRegisterPreset::Concise),
            particle: ThaiParticleProfile::Krab,
            expected_direction: None,
            expected_prompt_substring: "โทนกระชับ Bullet",
        },
        GoldenCase {
            name: "09_auto_th_to_en_email",
            input: "ขอขอบคุณสำหรับข้อเสนอแนะ เราจะอัปเดตเวอร์ชันใหม่ภายในวันศุกร์นี้",
            mode: TransformMode::AutoTranslateThEn,
            particle: ThaiParticleProfile::Krab,
            expected_direction: Some(TranslateDirection::ThaiToEnglish),
            expected_prompt_substring: "Natural Professional English",
        },
        GoldenCase {
            name: "10_auto_en_to_th_tech",
            input: "Please review the pull request before merging into main.",
            mode: TransformMode::AutoTranslateThEn,
            particle: ThaiParticleProfile::Krab,
            expected_direction: Some(TranslateDirection::EnglishToThai),
            expected_prompt_substring: "แปลข้อความภาษาอังกฤษเป็นภาษาไทย",
        },
        GoldenCase {
            name: "11_auto_th_to_en_tinglish",
            input: "ระบบ API มี latency สูงช่วงเย็น ต้องเพิ่ม cache",
            mode: TransformMode::AutoTranslateThEn,
            particle: ThaiParticleProfile::Krab,
            expected_direction: Some(TranslateDirection::ThaiToEnglish),
            expected_prompt_substring: "Natural Professional English",
        },
        GoldenCase {
            name: "12_auto_en_to_th_support",
            input: "Your invoice has been processed and the receipt is attached.",
            mode: TransformMode::AutoTranslateThEn,
            particle: ThaiParticleProfile::Ka,
            expected_direction: Some(TranslateDirection::EnglishToThai),
            expected_prompt_substring: "ใช้ 'ค่ะ'",
        },
        GoldenCase {
            name: "13_numbers_currency_fidelity",
            input: "โอนมัดจำ 45,500 บาทภายในวันที่ 25 ธันวาคม 2026",
            mode: TransformMode::TinglishDictation,
            particle: ThaiParticleProfile::Krab,
            expected_direction: None,
            expected_prompt_substring: "ห้ามแต่งข้อมูล/ตัวเลข/วันที่เพิ่ม",
        },
        GoldenCase {
            name: "14_quick_ai_summarize",
            input: "Meeting notes about Q1 roadmap and Android Floating Bubble launch.",
            mode: TransformMode::QuickAi {
                instruction: "สรุปเป็นภาษาไทย 2 บรรทัด".to_string(),
            },
            particle: ThaiParticleProfile::Krab,
            expected_direction: None,
            expected_prompt_substring: "สรุปเป็นภาษาไทย 2 บรรทัด",
        },
        GoldenCase {
            name: "15_glossary_injection",
            input: "ทดสอบแอป ทอรี บนวินโดวส์",
            mode: TransformMode::TinglishDictation,
            particle: ThaiParticleProfile::Krab,
            expected_direction: None,
            expected_prompt_substring: "Thacti",
        },
    ]
}

#[test]
fn golden_15_prompt_contracts_and_language_routing_pass() {
    let glossary = vec!["Thacti".to_string(), "Tauri".to_string(), "K PLUS".to_string()];
    let cases = golden_15_cases();
    assert_eq!(cases.len(), 15);

    for case in cases {
        if let Some(expected_dir) = case.expected_direction {
            assert_eq!(
                resolve_auto_translate_direction(case.input),
                expected_dir,
                "Case {} failed direction detection",
                case.name
            );
        }

        let prompt = build_system_prompt(
            &case.mode,
            case.input,
            case.particle,
            ThaiRegisterPreset::Polite,
            true,
            &glossary,
        );
        assert!(
            prompt.contains(case.expected_prompt_substring),
            "Case {} missing expected rule '{}'",
            case.name,
            case.expected_prompt_substring
        );
        assert!(
            prompt.contains("กฎเหล็ก: ส่งคืนเฉพาะข้อความผลลัพธ์พร้อมวางเท่านั้น"),
            "Case {} missing output-only rule",
            case.name
        );
    }

    assert_eq!(
        clean_llm_output("ข้อความที่ปรับปรุงแล้ว:\n“ช่วยเช็ก PR ครับ”"),
        "ช่วยเช็ก PR ครับ"
    );
}

/// Optional live DeepSeek regression test (run manually with DEEPSEEK_API_KEY env var):
/// `cargo test -p byok-ai-router --test golden_thai_en -- --ignored`
#[tokio::test]
#[ignore = "Requires live DEEPSEEK_API_KEY environment variable"]
async fn live_deepseek_golden_regression() {
    let key = std::env::var("DEEPSEEK_API_KEY").expect("DEEPSEEK_API_KEY must be set");
    let secret = SecretString::from(key);
    let provider = DeepSeekLlmProvider::new(reqwest::Client::new());
    let glossary = vec!["Thacti".to_string(), "Tauri".to_string(), "PR".to_string()];

    let mut passed = 0usize;
    let cases = golden_15_cases();
    for case in &cases {
        let req = LlmTransformRequest {
            model: "deepseek-chat".to_string(),
            input_text: case.input.to_string(),
            mode: case.mode.clone(),
            particle_profile: case.particle,
            default_register: ThaiRegisterPreset::Polite,
            keep_english_terms: true,
            glossary_terms: glossary.clone(),
        };
        let res = provider
            .transform(&secret, &req, CancellationToken::new())
            .await
            .expect("live deepseek call");
        if !res.text.is_empty() && !res.text.starts_with("นี่คือ") {
            passed += 1;
        }
    }
    assert!(passed >= 14, "Expected >= 14/15 (93%), got {passed}/15");
}
