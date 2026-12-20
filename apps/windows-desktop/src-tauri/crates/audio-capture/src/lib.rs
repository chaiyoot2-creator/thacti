pub mod ducking;
pub mod recorder;
pub mod recovery;
pub mod wav_encoder;

pub use ducking::AudioDuckingGuard;
pub use recorder::{AudioError, PrewarmedRecorder};
pub use recovery::{RecoveryBuffer, RecoveryEntry, RECOVERY_TTL};
pub use wav_encoder::{
    compute_six_band_levels, downmix_and_resample_to_16k, encode_wav_16k_mono, EncodeError,
    EncodedAudio, TARGET_SAMPLE_RATE,
};
