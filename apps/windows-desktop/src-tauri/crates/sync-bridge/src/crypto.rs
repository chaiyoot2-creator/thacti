use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use hkdf::Hkdf;
use p256::ecdh::diffie_hellman;
use p256::pkcs8::{DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey};
use p256::{PublicKey, SecretKey};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

pub const E2EE_INFO: &[u8] = b"thacti-e2ee-v1";

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("Invalid P-256 key material: {0}")]
    InvalidKey(String),
    #[error("Invalid Base64 encoding: {0}")]
    Base64(#[from] base64::DecodeError),
    #[error("HKDF derivation failed")]
    Hkdf,
    #[error("AES-256-GCM encryption failed")]
    Encrypt,
    #[error("AES-256-GCM decryption failed (authentication tag mismatch)")]
    Decrypt,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SealedEnvelope {
    pub v: String,
    pub sender_device_id: String,
    pub nonce_b64: String,
    pub ciphertext_b64: String,
}

pub struct DeviceIdentity {
    pub secret: SecretKey,
    pub public: PublicKey,
}

impl DeviceIdentity {
    pub fn generate() -> Self {
        let secret = SecretKey::random(&mut OsRng);
        let public = secret.public_key();
        Self { secret, public }
    }

    pub fn to_pkcs8_b64(&self) -> Result<String, CryptoError> {
        let der = self
            .secret
            .to_pkcs8_der()
            .map_err(|e| CryptoError::InvalidKey(e.to_string()))?;
        Ok(B64.encode(der.as_bytes()))
    }

    pub fn from_pkcs8_b64(encoded: &str) -> Result<Self, CryptoError> {
        let der = B64.decode(encoded.trim())?;
        let secret = SecretKey::from_pkcs8_der(&der)
            .map_err(|e| CryptoError::InvalidKey(e.to_string()))?;
        let public = secret.public_key();
        Ok(Self { secret, public })
    }

    /// Standard X.509 SPKI DER Base64 — directly consumable by Android JCA `X509EncodedKeySpec`.
    pub fn public_spki_b64(&self) -> Result<String, CryptoError> {
        let der = self
            .public
            .to_public_key_der()
            .map_err(|e| CryptoError::InvalidKey(e.to_string()))?;
        Ok(B64.encode(der.as_bytes()))
    }
}

pub fn parse_peer_public_spki_b64(encoded: &str) -> Result<PublicKey, CryptoError> {
    let der = B64.decode(encoded.trim())?;
    PublicKey::from_public_key_der(&der).map_err(|e| CryptoError::InvalidKey(e.to_string()))
}

/// Derive a 32-byte AES-256 key via ECDH P-256 + HKDF-HMAC-SHA256 (`info = "thacti-e2ee-v1"`).
pub fn derive_shared_aes_key(
    my_secret: &SecretKey,
    peer_public: &PublicKey,
) -> Result<[u8; 32], CryptoError> {
    let shared = diffie_hellman(my_secret.to_nonzero_scalar(), peer_public.as_affine());
    let raw_secret = shared.raw_secret_bytes();
    let hk = Hkdf::<Sha256>::new(None, &raw_secret[..]);
    let mut okm = [0u8; 32];
    hk.expand(E2EE_INFO, &mut okm)
        .map_err(|_| CryptoError::Hkdf)?;
    Ok(okm)
}

pub fn seal_json_payload(
    aes_key: &[u8; 32],
    sender_device_id: &str,
    plaintext: &[u8],
) -> Result<SealedEnvelope, CryptoError> {
    let cipher = Aes256Gcm::new_from_slice(aes_key).map_err(|_| CryptoError::Encrypt)?;
    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);

    let nonce = Nonce::from(nonce_bytes);
    let ct = cipher
        .encrypt(
            &nonce,
            Payload {
                msg: plaintext,
                aad: sender_device_id.as_bytes(),
            },
        )
        .map_err(|_| CryptoError::Encrypt)?;

    Ok(SealedEnvelope {
        v: "thacti-e2ee-v1".to_string(),
        sender_device_id: sender_device_id.to_string(),
        nonce_b64: B64.encode(nonce_bytes),
        ciphertext_b64: B64.encode(ct),
    })
}

pub fn open_sealed_envelope(
    aes_key: &[u8; 32],
    envelope: &SealedEnvelope,
) -> Result<Vec<u8>, CryptoError> {
    let nonce_bytes = B64.decode(&envelope.nonce_b64)?;
    let nonce_arr: [u8; 12] = nonce_bytes
        .try_into()
        .map_err(|_| CryptoError::Decrypt)?;
    let ciphertext = B64.decode(&envelope.ciphertext_b64)?;
    let cipher = Aes256Gcm::new_from_slice(aes_key).map_err(|_| CryptoError::Decrypt)?;
    let nonce = Nonce::from(nonce_arr);
    cipher
        .decrypt(
            &nonce,
            Payload {
                msg: &ciphertext,
                aad: envelope.sender_device_id.as_bytes(),
            },
        )
        .map_err(|_| CryptoError::Decrypt)
}

pub fn sha256_hex(data: &[u8]) -> String {
    let digest = Sha256::digest(data);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub fn random_token_hex(bytes_len: usize) -> String {
    let mut buf = vec![0u8; bytes_len];
    OsRng.fill_bytes(&mut buf);
    let mut out = String::with_capacity(bytes_len * 2);
    for b in buf {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ecdh_p256_hkdf_aes_gcm_roundtrips_and_rejects_tampering() {
        let win = DeviceIdentity::generate();
        let android = DeviceIdentity::generate();

        let win_pub = parse_peer_public_spki_b64(&win.public_spki_b64().expect("win spki"))
            .expect("parse win spki");
        let and_pub =
            parse_peer_public_spki_b64(&android.public_spki_b64().expect("android spki"))
                .expect("parse android spki");

        let key_win = derive_shared_aes_key(&win.secret, &and_pub).expect("key win");
        let key_and = derive_shared_aes_key(&android.secret, &win_pub).expect("key android");
        assert_eq!(key_win, key_and, "ECDH P-256 shared keys must match");

        let msg = "สวัสดีจาก Phone Mic ครับ!".as_bytes();
        let env = seal_json_payload(&key_and, "android-1", msg).expect("seal");
        let opened = open_sealed_envelope(&key_win, &env).expect("open");
        assert_eq!(opened, msg);

        // Tampered sender AAD must fail authentication
        let mut tampered = env;
        tampered.sender_device_id = "evil-device".to_string();
        assert!(matches!(
            open_sealed_envelope(&key_win, &tampered),
            Err(CryptoError::Decrypt)
        ));
    }
}
