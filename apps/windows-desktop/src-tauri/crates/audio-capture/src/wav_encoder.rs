use std::io::Cursor;

use hound::{SampleFormat, WavSpec, WavWriter};
use thiserror::Error;

pub const TARGET_SAMPLE_RATE: u32 = 16_000;

#[derive(Debug, Error)]
pub enum EncodeError {
    #[error("No audio samples captured")]
    EmptyAudio,
    #[error("WAV encoding failed: {0}")]
    Wav(#[from] hound::Error),
}

#[derive(Debug, Clone)]
pub struct EncodedAudio {
    pub wav_bytes: Vec<u8>,
    pub duration_ms: u64,
    pub sample_rate: u32,
}

/// Downmix interleaved multi-channel f32 PCM to mono and resample linearly to 16 kHz.
pub fn downmix_and_resample_to_16k(
    interleaved: &[f32],
    channels: u16,
    input_sample_rate: u32,
) -> Vec<f32> {
    if interleaved.is_empty() || channels == 0 || input_sample_rate == 0 {
        return Vec::new();
    }

    let ch = usize::from(channels);
    let frame_count = interleaved.len() / ch;
    let mut mono = Vec::with_capacity(frame_count);
    for frame in interleaved.chunks_exact(ch) {
        let sum: f32 = frame.iter().copied().sum();
        mono.push((sum / ch as f32).clamp(-1.0, 1.0));
    }

    if input_sample_rate == TARGET_SAMPLE_RATE {
        return mono;
    }

    let ratio = input_sample_rate as f64 / TARGET_SAMPLE_RATE as f64;
    let out_len = ((mono.len() as f64) / ratio).floor().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_len);

    for i in 0..out_len {
        let src_pos = i as f64 * ratio;
        let idx = src_pos.floor() as usize;
        let frac = (src_pos - idx as f64) as f32;
        let s0 = mono.get(idx).copied().unwrap_or(0.0);
        let s1 = mono.get(idx + 1).copied().unwrap_or(s0);
        out.push(s0 + (s1 - s0) * frac);
    }

    out
}

/// Encode 16 kHz mono f32 samples directly into an in-memory 16-bit PCM WAV buffer.
pub fn encode_wav_16k_mono(samples_16k: &[f32]) -> Result<EncodedAudio, EncodeError> {
    if samples_16k.is_empty() {
        return Err(EncodeError::EmptyAudio);
    }

    let spec = WavSpec {
        channels: 1,
        sample_rate: TARGET_SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };

    let mut cursor = Cursor::new(Vec::with_capacity(samples_16k.len() * 2 + 64));
    {
        let mut writer = WavWriter::new(&mut cursor, spec)?;
        for &sample in samples_16k {
            let clamped = sample.clamp(-1.0, 1.0);
            let pcm = (clamped * f32::from(i16::MAX)).round() as i16;
            writer.write_sample(pcm)?;
        }
        writer.finalize()?;
    }

    let duration_ms = ((samples_16k.len() as u64) * 1000) / u64::from(TARGET_SAMPLE_RATE);
    Ok(EncodedAudio {
        wav_bytes: cursor.into_inner(),
        duration_ms,
        sample_rate: TARGET_SAMPLE_RATE,
    })
}

/// Compute 6 normalized amplitude bands [0.0..=1.0] for the live HUD waveform.
pub fn compute_six_band_levels(samples: &[f32]) -> [f32; 6] {
    if samples.is_empty() {
        return [0.0; 6];
    }

    let chunk_size = (samples.len() / 6).max(1);
    let mut bands = [0.0_f32; 6];
    for (band_idx, band_slot) in bands.iter_mut().enumerate() {
        let start = band_idx * chunk_size;
        if start >= samples.len() {
            break;
        }
        let end = ((band_idx + 1) * chunk_size).min(samples.len());
        let slice = &samples[start..end];
        let sum_sq: f32 = slice.iter().map(|s| s * s).sum();
        let rms = (sum_sq / slice.len() as f32).sqrt();
        // Boost speech RMS gently so normal mic voice fills ~30%-90% of HUD bar height.
        *band_slot = (rms * 4.5).clamp(0.0, 1.0);
    }
    bands
}

#[cfg(test)]
mod tests {
    use super::*;
    use hound::WavReader;

    #[test]
    fn resamples_48k_stereo_to_16k_mono_wav_validly() {
        // 1 second of 48 kHz stereo sine wave (440 Hz)
        let mut stereo = Vec::with_capacity(48_000 * 2);
        for i in 0..48_000 {
            let v = (2.0 * std::f32::consts::PI * 440.0 * (i as f32) / 48_000.0).sin() * 0.5;
            stereo.push(v);
            stereo.push(v);
        }

        let mono_16k = downmix_and_resample_to_16k(&stereo, 2, 48_000);
        assert_eq!(mono_16k.len(), 16_000);

        let encoded = encode_wav_16k_mono(&mono_16k).expect("encode wav");
        assert_eq!(encoded.sample_rate, 16_000);
        assert_eq!(encoded.duration_ms, 1000);
        assert!(encoded.wav_bytes.len() > 32_000);

        let reader = WavReader::new(Cursor::new(&encoded.wav_bytes)).expect("read wav");
        let spec = reader.spec();
        assert_eq!(spec.channels, 1);
        assert_eq!(spec.sample_rate, 16_000);
        assert_eq!(spec.bits_per_sample, 16);
    }

    #[test]
    fn computes_six_band_levels_for_silence_and_signal() {
        let silence = vec![0.0_f32; 600];
        assert_eq!(compute_six_band_levels(&silence), [0.0; 6]);

        let loud = vec![0.2_f32; 600];
        let bands = compute_six_band_levels(&loud);
        assert!(bands.iter().all(|&b| b > 0.5 && b <= 1.0));
    }

    #[test]
    fn rejects_empty_wav_encoding() {
        assert!(matches!(encode_wav_16k_mono(&[]), Err(EncodeError::EmptyAudio)));
    }
}
