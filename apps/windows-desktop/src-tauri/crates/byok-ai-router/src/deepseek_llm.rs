use std::time::Duration;

use async_trait::async_trait;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::prompts::{build_system_prompt, clean_llm_output};
use crate::{LlmProvider, LlmResult, LlmTransformRequest, RouterError};

pub const DEFAULT_DEEPSEEK_BASE_URL: &str = "https://api.deepseek.com/v1";

pub struct DeepSeekLlmProvider {
    client: reqwest::Client,
    base_url: String,
    provider_id: &'static str,
    timeout: Duration,
}

impl DeepSeekLlmProvider {
    pub fn new(client: reqwest::Client) -> Self {
        Self::with_base_url(client, "deepseek", DEFAULT_DEEPSEEK_BASE_URL)
    }

    pub fn with_base_url(
        client: reqwest::Client,
        provider_id: &'static str,
        base_url: impl Into<String>,
    ) -> Self {
        Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            provider_id,
            timeout: Duration::from_secs(25),
        }
    }
}

#[derive(Debug, Serialize)]
struct ChatCompletionRequest<'a> {
    model: &'a str,
    temperature: f32,
    max_tokens: u32,
    messages: [ChatMessage<'a>; 2],
}

#[derive(Debug, Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatChoiceMessage,
}

#[derive(Debug, Deserialize)]
struct ChatChoiceMessage {
    content: Option<String>,
}

#[async_trait]
impl LlmProvider for DeepSeekLlmProvider {
    fn id(&self) -> &'static str {
        self.provider_id
    }

    async fn transform(
        &self,
        api_key: &SecretString,
        req: &LlmTransformRequest,
        cancel: CancellationToken,
    ) -> Result<LlmResult, RouterError> {
        let url = format!("{}/chat/completions", self.base_url);
        let system_prompt = build_system_prompt(
            &req.mode,
            &req.input_text,
            req.particle_profile,
            req.default_register,
            req.keep_english_terms,
            &req.glossary_terms,
        );

        let body = ChatCompletionRequest {
            model: &req.model,
            temperature: 0.15,
            max_tokens: 2048,
            messages: [
                ChatMessage {
                    role: "system",
                    content: &system_prompt,
                },
                ChatMessage {
                    role: "user",
                    content: &req.input_text,
                },
            ],
        };

        let req_fut = self
            .client
            .post(&url)
            .bearer_auth(api_key.expose_secret())
            .json(&body)
            .timeout(self.timeout)
            .send();

        let response = tokio::select! {
            _ = cancel.cancelled() => return Err(RouterError::Cancelled),
            res = req_fut => res.map_err(|err| {
                if err.is_timeout() {
                    RouterError::Timeout(25_000)
                } else {
                    RouterError::Transport(err.to_string())
                }
            })?,
        };

        let status = response.status();
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            let short = if text.chars().count() > 240 {
                let s: String = text.chars().take(240).collect();
                format!("{s}...")
            } else {
                text
            };
            return Err(RouterError::HttpStatus {
                provider: self.id().to_string(),
                status: status.as_u16(),
                message: short,
            });
        }

        let parsed: ChatCompletionResponse = response
            .json()
            .await
            .map_err(|e| RouterError::InvalidResponse(e.to_string()))?;

        let raw_content = parsed
            .choices
            .into_iter()
            .next()
            .and_then(|c| c.message.content)
            .ok_or_else(|| RouterError::InvalidResponse("empty choices from LLM".to_string()))?;

        Ok(LlmResult {
            text: clean_llm_output(&raw_content),
            provider_id: self.id().to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prompts::TransformMode;
    use config_secrets::{ThaiParticleProfile, ThaiRegisterPreset};
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn transforms_tinglish_via_deepseek_and_strips_wrapper() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .and(header("authorization", "Bearer sk-deepseek-test"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "choices": [{
                    "message": {
                        "content": "\"ช่วย deploy production เย็นนี้ครับ\""
                    }
                }]
            })))
            .mount(&server)
            .await;

        let provider =
            DeepSeekLlmProvider::with_base_url(reqwest::Client::new(), "deepseek", server.uri());
        let key = SecretString::from("sk-deepseek-test".to_string());
        let req = LlmTransformRequest {
            model: "deepseek-chat".to_string(),
            input_text: "เอ่อ ช่วย ดีพลอย production เย็นนี้".to_string(),
            mode: TransformMode::TinglishDictation,
            particle_profile: ThaiParticleProfile::Krab,
            default_register: ThaiRegisterPreset::Polite,
            keep_english_terms: true,
            glossary_terms: vec!["production".to_string()],
        };

        let result = provider
            .transform(&key, &req, CancellationToken::new())
            .await
            .expect("transform ok");
        assert_eq!(result.text, "ช่วย deploy production เย็นนี้ครับ");
    }

    #[tokio::test]
    async fn handles_deepseek_500_error() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .respond_with(ResponseTemplate::new(500).set_body_string("upstream overloaded"))
            .mount(&server)
            .await;

        let provider =
            DeepSeekLlmProvider::with_base_url(reqwest::Client::new(), "deepseek", server.uri());
        let key = SecretString::from("sk-test".to_string());
        let req = LlmTransformRequest {
            model: "deepseek-chat".to_string(),
            input_text: "hello".to_string(),
            mode: TransformMode::AutoTranslateThEn,
            particle_profile: ThaiParticleProfile::Krab,
            default_register: ThaiRegisterPreset::Polite,
            keep_english_terms: true,
            glossary_terms: vec![],
        };

        let err = provider
            .transform(&key, &req, CancellationToken::new())
            .await
            .expect_err("should fail 500");
        assert!(matches!(err, RouterError::HttpStatus { status: 500, .. }));
    }
}
