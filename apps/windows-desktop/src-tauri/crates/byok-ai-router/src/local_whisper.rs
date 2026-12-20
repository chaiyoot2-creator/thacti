use std::path::PathBuf;
use std::time::Duration;

use async_trait::async_trait;
use secrecy::SecretString;
use tokio_util::sync::CancellationToken;

use crate::{RouterError, SttOptions, SttProvider, SttResult};

/// Optional Offline Local STT Provider wrapping a user-supplied `whisper-cli.exe` (whisper.cpp) binary.
/// Writes WAV only to an ephemeral temp file that is wiped immediately upon completion.
pub struct LocalWhisperCliProvider {
    binary_path: PathBuf,
    model_path: PathBuf,
}

impl LocalWhisperCliProvider {
    pub fn new(binary_path: impl Into<PathBuf>, model_path: impl Into<PathBuf>) -> Self {
        Self {
            binary_path: binary_path.into(),
            model_path: model_path.into(),
        }
    }
}

#[async_trait]
impl SttProvider for LocalWhisperCliProvider {
    fn id(&self) -> &'static str {
        "local_whisper"
    }

    async fn transcribe(
        &self,
        _api_key: &SecretString,
        wav_bytes: Vec<u8>,
        _opts: &SttOptions,
        cancel: CancellationToken,
    ) -> Result<SttResult, RouterError> {
        if !self.binary_path.exists() {
            return Err(RouterError::Transport(format!(
                "ไม่พบไฟล์ whisper-cli ที่ {}",
                self.binary_path.display()
            )));
        }
        if !self.model_path.exists() {
            return Err(RouterError::Transport(format!(
                "ไม่พบไฟล์โมเดล Whisper ที่ {}",
                self.model_path.display()
            )));
        }

        let temp_wav = std::env::temp_dir().join(format!(
            "thacti_whisper_{}.wav",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        tokio::fs::write(&temp_wav, &wav_bytes)
            .await
            .map_err(|e| RouterError::Transport(e.to_string()))?;

        let cmd_fut = tokio::process::Command::new(&self.binary_path)
            .arg("-m")
            .arg(&self.model_path)
            .arg("-f")
            .arg(&temp_wav)
            .arg("-l")
            .arg("auto")
            .arg("--no-timestamps")
            .output();

        let res = tokio::select! {
            _ = cancel.cancelled() => {
                let _ = tokio::fs::remove_file(&temp_wav).await;
                return Err(RouterError::Cancelled);
            }
            out = tokio::time::timeout(Duration::from_secs(45), cmd_fut) => out,
        };

        let _ = tokio::fs::remove_file(&temp_wav).await;

        let output = res
            .map_err(|_| RouterError::Timeout(45_000))?
            .map_err(|e| RouterError::Transport(e.to_string()))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(RouterError::Transport(format!("whisper-cli error: {stderr}")));
        }

        let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(SttResult {
            text,
            provider_id: self.id().to_string(),
        })
    }
}
