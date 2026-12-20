pub mod deepseek_llm;
pub mod groq_stt;
pub mod local_whisper;
pub mod prompts;

use async_trait::async_trait;
use config_secrets::{ThaiParticleProfile, ThaiRegisterPreset};
use secrecy::SecretString;
use thiserror::Error;
use tokio_util::sync::CancellationToken;

pub use deepseek_llm::{DeepSeekLlmProvider, DEFAULT_DEEPSEEK_BASE_URL};
pub use groq_stt::{GroqWhisperProvider, DEFAULT_GROQ_BASE_URL};
pub use local_whisper::LocalWhisperCliProvider;
pub use prompts::{
    build_system_prompt, build_whisper_prompt_hint, clean_llm_output, detect_thai_ratio,
    resolve_auto_translate_direction, TransformMode, TranslateDirection,
};

#[derive(Debug, Error)]
pub enum RouterError {
    #[error("API key not configured for provider '{0}'")]
    MissingApiKey(String),
    #[error("Provider '{provider}' returned HTTP {status}: {message}")]
    HttpStatus {
        provider: String,
        status: u16,
        message: String,
    },
    #[error("Network transport error: {0}")]
    Transport(String),
    #[error("Invalid provider response: {0}")]
    InvalidResponse(String),
    #[error("Request timed out after {0}ms")]
    Timeout(u64),
    #[error("Operation cancelled by user")]
    Cancelled,
}

#[derive(Debug, Clone)]
pub struct SttOptions {
    pub model: String,
    pub prompt_hint: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SttResult {
    pub text: String,
    pub provider_id: String,
}

#[derive(Debug, Clone)]
pub struct LlmTransformRequest {
    pub model: String,
    pub input_text: String,
    pub mode: TransformMode,
    pub particle_profile: ThaiParticleProfile,
    pub default_register: ThaiRegisterPreset,
    pub keep_english_terms: bool,
    pub glossary_terms: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct LlmResult {
    pub text: String,
    pub provider_id: String,
}

#[async_trait]
pub trait SttProvider: Send + Sync {
    fn id(&self) -> &'static str;

    async fn transcribe(
        &self,
        api_key: &SecretString,
        wav_bytes: Vec<u8>,
        opts: &SttOptions,
        cancel: CancellationToken,
    ) -> Result<SttResult, RouterError>;
}

#[async_trait]
pub trait LlmProvider: Send + Sync {
    fn id(&self) -> &'static str;

    async fn transform(
        &self,
        api_key: &SecretString,
        req: &LlmTransformRequest,
        cancel: CancellationToken,
    ) -> Result<LlmResult, RouterError>;
}
