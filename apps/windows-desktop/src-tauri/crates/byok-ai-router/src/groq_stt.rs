use std::time::Duration;

use async_trait::async_trait;
use reqwest::multipart::{Form, Part};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use tokio_util::sync::CancellationToken;

use crate::{RouterError, SttOptions, SttProvider, SttResult};

pub const DEFAULT_GROQ_BASE_URL: &str = "https://api.groq.com/openai/v1";

pub struct GroqWhisperProvider {
    client: reqwest::Client,
    base_url: String,
    timeout: Duration,
}

impl GroqWhisperProvider {
    pub fn new(client: reqwest::Client) -> Self {
        Self::with_base_url(client, DEFAULT_GROQ_BASE_URL)
    }

    pub fn with_base_url(client: reqwest::Client, base_url: impl Into<String>) -> Self {
        Self {
            client,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            timeout: Duration::from_secs(20),
        }
    }
}

#[derive(Debug, Deserialize)]
struct WhisperResponse {
    text: String,
}

#[async_trait]
impl SttProvider for GroqWhisperProvider {
    fn id(&self) -> &'static str {
        "groq"
    }

    async fn transcribe(
        &self,
        api_key: &SecretString,
        wav_bytes: Vec<u8>,
        opts: &SttOptions,
        cancel: CancellationToken,
    ) -> Result<SttResult, RouterError> {
        let url = format!("{}/audio/transcriptions", self.base_url);
        let file_part = Part::bytes(wav_bytes)
            .file_name("audio.wav")
            .mime_str("audio/wav")
            .map_err(|e| RouterError::Transport(e.to_string()))?;

        let mut form = Form::new()
            .part("file", file_part)
            .text("model", opts.model.clone())
            .text("response_format", "json")
            .text("temperature", "0");

        if let Some(prompt) = &opts.prompt_hint
            && !prompt.trim().is_empty()
        {
            form = form.text("prompt", prompt.clone());
        }

        let req_fut = self
            .client
            .post(&url)
            .bearer_auth(api_key.expose_secret())
            .multipart(form)
            .timeout(self.timeout)
            .send();

        let response = tokio::select! {
            _ = cancel.cancelled() => return Err(RouterError::Cancelled),
            res = req_fut => res.map_err(map_reqwest_err)?,
        };

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(RouterError::HttpStatus {
                provider: self.id().to_string(),
                status: status.as_u16(),
                message: truncate_msg(&body),
            });
        }

        let parsed: WhisperResponse = response
            .json()
            .await
            .map_err(|e| RouterError::InvalidResponse(e.to_string()))?;

        Ok(SttResult {
            text: parsed.text.trim().to_string(),
            provider_id: self.id().to_string(),
        })
    }
}

fn map_reqwest_err(err: reqwest::Error) -> RouterError {
    if err.is_timeout() {
        RouterError::Timeout(20_000)
    } else {
        RouterError::Transport(err.to_string())
    }
}

fn truncate_msg(body: &str) -> String {
    let trimmed = body.trim();
    if trimmed.chars().count() > 240 {
        let s: String = trimmed.chars().take(240).collect();
        format!("{s}...")
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn transcribes_wav_via_groq_multipart_endpoint() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/audio/transcriptions"))
            .and(header("authorization", "Bearer gsk_test_123"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({ "text": "  ช่วย deploy production เย็นนี้  " })),
            )
            .mount(&server)
            .await;

        let provider = GroqWhisperProvider::with_base_url(reqwest::Client::new(), server.uri());
        let key = SecretString::from("gsk_test_123".to_string());
        let opts = SttOptions {
            model: "whisper-large-v3-turbo".to_string(),
            prompt_hint: Some("Tauri, DeepSeek".to_string()),
        };

        let result = provider
            .transcribe(&key, vec![1, 2, 3, 4], &opts, CancellationToken::new())
            .await
            .expect("transcribe ok");
        assert_eq!(result.text, "ช่วย deploy production เย็นนี้");
    }

    #[tokio::test]
    async fn maps_groq_401_and_cancellation_cleanly() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/audio/transcriptions"))
            .respond_with(ResponseTemplate::new(401).set_body_string("invalid api key"))
            .mount(&server)
            .await;

        let provider = GroqWhisperProvider::with_base_url(reqwest::Client::new(), server.uri());
        let key = SecretString::from("bad".to_string());
        let opts = SttOptions {
            model: "whisper-large-v3-turbo".to_string(),
            prompt_hint: None,
        };

        let err = provider
            .transcribe(&key, vec![0; 8], &opts, CancellationToken::new())
            .await
            .expect_err("should fail 401");
        assert!(matches!(err, RouterError::HttpStatus { status: 401, .. }));

        let cancel = CancellationToken::new();
        cancel.cancel();
        let cancelled = provider
            .transcribe(&key, vec![0; 8], &opts, cancel)
            .await
            .expect_err("should cancel");
        assert!(matches!(cancelled, RouterError::Cancelled));
    }
}
