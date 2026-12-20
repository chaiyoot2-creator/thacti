use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use thiserror::Error;

use crate::ducking::AudioDuckingGuard;
use crate::wav_encoder::{
    compute_six_band_levels, downmix_and_resample_to_16k, encode_wav_16k_mono, EncodeError,
    EncodedAudio,
};

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("No default microphone input device found")]
    NoInputDevice,
    #[error("Failed to read default input config: {0}")]
    InputConfig(String),
    #[error("Failed to build audio capture stream: {0}")]
    StreamBuild(String),
    #[error("Recorder is not currently capturing")]
    NotRecording,
    #[error("Audio encoding error: {0}")]
    Encode(#[from] EncodeError),
    #[error("Recording too short (< 200ms)")]
    TooShort,
}

type LevelCallback = Arc<dyn Fn([f32; 6]) + Send + Sync>;

struct CaptureShared {
    capturing: AtomicBool,
    samples: Mutex<Vec<f32>>,
    last_emit: Mutex<Instant>,
    level_callback: Mutex<Option<LevelCallback>>,
}

/// Pre-warmed microphone recorder using `cpal` (WASAPI on Windows).
/// Keeps the stream warm in RAM so Right Ctrl Push-to-Talk starts in <1ms with zero disk I/O.
pub struct PrewarmedRecorder {
    _stream: Option<Stream>,
    channels: u16,
    sample_rate: u32,
    shared: Arc<CaptureShared>,
    ducking: Mutex<Option<AudioDuckingGuard>>,
    started_at: Mutex<Option<Instant>>,
}

// SAFETY: `_stream` is kept alive solely for ownership inside `PrewarmedRecorder` managed by AppState.
unsafe impl Send for PrewarmedRecorder {}
unsafe impl Sync for PrewarmedRecorder {}

impl PrewarmedRecorder {
    /// Attempt to pre-warm the default microphone. If no mic is present, starts dormant cleanly.
    pub fn try_new() -> Result<Self, AudioError> {
        let host = cpal::default_host();
        let device = host.default_input_device().ok_or(AudioError::NoInputDevice)?;
        let supported = device
            .default_input_config()
            .map_err(|e| AudioError::InputConfig(e.to_string()))?;

        let sample_format = supported.sample_format();
        let config: StreamConfig = supported.into();
        let channels = config.channels;
        let sample_rate = config.sample_rate.0;

        let shared = Arc::new(CaptureShared {
            capturing: AtomicBool::new(false),
            samples: Mutex::new(Vec::with_capacity(sample_rate as usize * 15)),
            last_emit: Mutex::new(Instant::now()),
            level_callback: Mutex::new(None),
        });

        let err_fn = |err| {
            tracing::warn!("Audio input stream error: {}", err);
        };

        let stream = match sample_format {
            SampleFormat::F32 => {
                let s = Arc::clone(&shared);
                device.build_input_stream(
                    &config,
                    move |data: &[f32], _| Self::handle_samples(&s, data),
                    err_fn,
                    None,
                )
            }
            SampleFormat::I16 => {
                let s = Arc::clone(&shared);
                device.build_input_stream(
                    &config,
                    move |data: &[i16], _| {
                        let converted: Vec<f32> =
                            data.iter().map(|&v| f32::from(v) / f32::from(i16::MAX)).collect();
                        Self::handle_samples(&s, &converted);
                    },
                    err_fn,
                    None,
                )
            }
            SampleFormat::U16 => {
                let s = Arc::clone(&shared);
                device.build_input_stream(
                    &config,
                    move |data: &[u16], _| {
                        let converted: Vec<f32> = data
                            .iter()
                            .map(|&v| (f32::from(v) / f32::from(u16::MAX)) * 2.0 - 1.0)
                            .collect();
                        Self::handle_samples(&s, &converted);
                    },
                    err_fn,
                    None,
                )
            }
            other => {
                return Err(AudioError::InputConfig(format!(
                    "Unsupported sample format: {other:?}"
                )));
            }
        }
        .map_err(|e| AudioError::StreamBuild(e.to_string()))?;

        stream
            .play()
            .map_err(|e| AudioError::StreamBuild(e.to_string()))?;

        tracing::info!(
            "Pre-warmed WASAPI microphone ({} Hz, {} ch)",
            sample_rate,
            channels
        );

        Ok(Self {
            _stream: Some(stream),
            channels,
            sample_rate,
            shared,
            ducking: Mutex::new(None),
            started_at: Mutex::new(None),
        })
    }

    pub fn set_level_callback(&self, cb: LevelCallback) {
        if let Ok(mut guard) = self.shared.level_callback.lock() {
            *guard = Some(cb);
        }
    }

    pub fn start(&self, enable_ducking: bool) {
        if let Ok(mut buf) = self.shared.samples.lock() {
            buf.clear();
        }
        if enable_ducking && let Ok(mut duck) = self.ducking.lock() {
            *duck = Some(AudioDuckingGuard::engage(0.25));
        }
        if let Ok(mut started) = self.started_at.lock() {
            *started = Some(Instant::now());
        }
        self.shared.capturing.store(true, Ordering::SeqCst);
    }

    pub fn cancel(&self) {
        self.shared.capturing.store(false, Ordering::SeqCst);
        if let Ok(mut buf) = self.shared.samples.lock() {
            buf.clear();
        }
        if let Ok(mut duck) = self.ducking.lock() {
            *duck = None; // RAII Drop restores system audio volumes immediately
        }
        if let Ok(mut started) = self.started_at.lock() {
            *started = None;
        }
    }

    pub fn stop_and_encode(&self) -> Result<EncodedAudio, AudioError> {
        if !self.shared.capturing.swap(false, Ordering::SeqCst) {
            return Err(AudioError::NotRecording);
        }

        // Always restore media audio immediately upon release
        if let Ok(mut duck) = self.ducking.lock() {
            *duck = None;
        }

        let elapsed = self
            .started_at
            .lock()
            .ok()
            .and_then(|mut s| s.take())
            .map(|t| t.elapsed())
            .unwrap_or_default();

        let raw = if let Ok(mut buf) = self.shared.samples.lock() {
            std::mem::take(&mut *buf)
        } else {
            Vec::new()
        };

        if elapsed < Duration::from_millis(200) || raw.is_empty() {
            return Err(AudioError::TooShort);
        }

        let mono_16k = downmix_and_resample_to_16k(&raw, self.channels, self.sample_rate);
        let encoded = encode_wav_16k_mono(&mono_16k)?;
        Ok(encoded)
    }

    fn handle_samples(shared: &CaptureShared, data: &[f32]) {
        if !shared.capturing.load(Ordering::Relaxed) {
            return;
        }
        if let Ok(mut buf) = shared.samples.lock() {
            // Cap at 5 minutes of audio in RAM to avoid unbounded memory growth
            if buf.len() < 48_000 * 2 * 300 {
                buf.extend_from_slice(data);
            }
        }
        if let Ok(mut last) = shared.last_emit.lock()
            && last.elapsed() >= Duration::from_millis(33)
        {
            *last = Instant::now();
            if let Ok(cb_guard) = shared.level_callback.lock()
                && let Some(cb) = cb_guard.as_ref()
            {
                cb(compute_six_band_levels(data));
            }
        }
    }
}
