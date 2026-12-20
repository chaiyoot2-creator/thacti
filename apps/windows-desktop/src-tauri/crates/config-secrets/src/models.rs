use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThaiParticleProfile {
    Krab,
    Ka,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThaiRegisterPreset {
    Casual,
    Polite,
    Formal,
    Concise,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DictationMode {
    PushToTalk,
    HybridTapOrHold,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub stt_provider: String,
    pub stt_model: String,
    pub llm_provider: String,
    pub llm_model: String,
    pub custom_llm_base_url: Option<String>,
    pub dictation_hotkey: String,
    pub dictation_mode: DictationMode,
    pub thai_particle: ThaiParticleProfile,
    pub default_register: ThaiRegisterPreset,
    pub auto_insert: bool,
    pub audio_ducking: bool,
    pub keep_english_terms: bool,
    #[serde(default)]
    pub offline_mode: bool,
    #[serde(default = "default_ollama_url")]
    pub ollama_base_url: String,
    #[serde(default = "default_ollama_model")]
    pub ollama_model: String,
    #[serde(default)]
    pub local_whisper_bin: Option<String>,
    #[serde(default)]
    pub local_whisper_model: Option<String>,
    #[serde(default = "default_translation_pair")]
    pub translation_pair: String,
    #[serde(default = "default_custom_target_language")]
    pub custom_target_language: String,
}

fn default_translation_pair() -> String {
    "th_en".to_string()
}

fn default_custom_target_language() -> String {
    "จีนตัวย่อ (Simplified Chinese)".to_string()
}

fn default_ollama_url() -> String {
    "http://localhost:11434/v1".to_string()
}

fn default_ollama_model() -> String {
    "qwen2.5:7b".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            stt_provider: "groq".to_string(),
            stt_model: "whisper-large-v3-turbo".to_string(),
            llm_provider: "deepseek".to_string(),
            llm_model: "deepseek-chat".to_string(),
            custom_llm_base_url: None,
            dictation_hotkey: "RightControl".to_string(),
            dictation_mode: DictationMode::PushToTalk,
            thai_particle: ThaiParticleProfile::Krab,
            default_register: ThaiRegisterPreset::Polite,
            auto_insert: true,
            audio_ducking: true,
            keep_english_terms: true,
            offline_mode: false,
            ollama_base_url: default_ollama_url(),
            ollama_model: default_ollama_model(),
            local_whisper_bin: None,
            local_whisper_model: None,
            translation_pair: default_translation_pair(),
            custom_target_language: default_custom_target_language(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ConfiguredProvider {
    pub provider_id: String,
    pub key_hint: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GlossaryTerm {
    pub id: i64,
    pub term: String,
    pub spoken_hint: Option<String>,
    pub category: String,
    pub enabled: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlocklistMatchType {
    ProcessName,
    WindowTitleContains,
}

impl BlocklistMatchType {
    pub fn as_db_str(self) -> &'static str {
        match self {
            Self::ProcessName => "process_name",
            Self::WindowTitleContains => "window_title_contains",
        }
    }

    pub fn from_db_str(value: &str) -> Option<Self> {
        match value {
            "process_name" => Some(Self::ProcessName),
            "window_title_contains" => Some(Self::WindowTitleContains),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrivacyBlocklistEntry {
    pub id: i64,
    pub match_type: BlocklistMatchType,
    pub pattern: String,
    pub enabled: bool,
    pub is_builtin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VoiceHistoryEntry {
    pub id: String,
    pub created_at: i64,
    pub source_app: Option<String>,
    pub stt_provider: String,
    pub llm_provider: Option<String>,
    pub mode: String,
    pub register_preset: Option<String>,
    pub raw_transcript: String,
    pub final_text: String,
    pub injected: bool,
    pub latency_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SnippetEntry {
    pub id: i64,
    pub trigger: String,
    pub title: String,
    pub body: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CustomPromptEntry {
    pub id: String,
    pub title: String,
    pub instruction: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PairedDeviceEntry {
    pub device_id: String,
    pub device_name: String,
    pub pub_key_spki_b64: String,
    pub paired_at: i64,
    pub clipboard_sync_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LocalActionEntry {
    pub id: String,
    pub name: String,
    pub webhook_url: String,
    pub method: String,
    pub body_template: String,
    pub updated_at: i64,
}
