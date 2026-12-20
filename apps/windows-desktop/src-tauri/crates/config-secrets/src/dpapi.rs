use secrecy::{ExposeSecret, SecretString};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SecretError {
    #[error("API key cannot be empty")]
    EmptySecret,
    #[error("Windows DPAPI encryption failed: {0}")]
    ProtectFailed(String),
    #[error("Windows DPAPI decryption failed: {0}")]
    UnprotectFailed(String),
    #[error("Decrypted secret is not valid UTF-8")]
    InvalidUtf8,
}

/// Produce a safe, non-reversible display hint for UI (never reveals full key).
pub fn mask_api_key(secret: &SecretString) -> String {
    let raw = secret.expose_secret().trim();
    let chars: Vec<char> = raw.chars().collect();
    let len = chars.len();
    if len <= 6 {
        return "••••••".to_string();
    }
    let prefix_len = if raw.starts_with("gsk_") {
        4
    } else if raw.starts_with("sk-") {
        3
    } else {
        2
    };
    let prefix: String = chars[..prefix_len].iter().collect();
    let suffix: String = chars[len - 4..].iter().collect();
    format!("{prefix}...{suffix}")
}

#[cfg(windows)]
pub fn protect_secret(secret: &SecretString) -> Result<Vec<u8>, SecretError> {
    use std::ffi::c_void;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    let bytes = secret.expose_secret().trim().as_bytes();
    if bytes.is_empty() {
        return Err(SecretError::EmptySecret);
    }

    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(bytes.len())
            .map_err(|_| SecretError::ProtectFailed("secret exceeds u32 length".to_string()))?,
        pbData: bytes.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB::default();

    // SAFETY: `in_blob` points to valid slice memory for the duration of the Win32 call.
    // `out_blob.pbData` is allocated by Windows DPAPI and freed below via `LocalFree`.
    unsafe {
        CryptProtectData(
            &in_blob,
            PCWSTR::null(),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
        .map_err(|err| SecretError::ProtectFailed(err.to_string()))?;

        let result = if out_blob.pbData.is_null() || out_blob.cbData == 0 {
            Err(SecretError::ProtectFailed("empty DPAPI output".to_string()))
        } else {
            let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
            Ok(slice.to_vec())
        };

        if !out_blob.pbData.is_null() {
            let _ = LocalFree(HLOCAL(out_blob.pbData as *mut c_void));
        }
        result
    }
}

#[cfg(windows)]
pub fn unprotect_secret(blob: &[u8]) -> Result<SecretString, SecretError> {
    use std::ffi::c_void;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    if blob.is_empty() {
        return Err(SecretError::EmptySecret);
    }

    let in_blob = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(blob.len())
            .map_err(|_| SecretError::UnprotectFailed("blob exceeds u32 length".to_string()))?,
        pbData: blob.as_ptr() as *mut u8,
    };
    let mut out_blob = CRYPT_INTEGER_BLOB::default();

    // SAFETY: `in_blob` points to valid slice memory for the duration of the Win32 call.
    // `out_blob.pbData` is zeroized before calling `LocalFree`.
    unsafe {
        CryptUnprotectData(
            &in_blob,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        )
        .map_err(|err| SecretError::UnprotectFailed(err.to_string()))?;

        let result = if out_blob.pbData.is_null() || out_blob.cbData == 0 {
            Err(SecretError::UnprotectFailed(
                "empty DPAPI output".to_string(),
            ))
        } else {
            let slice =
                std::slice::from_raw_parts_mut(out_blob.pbData, out_blob.cbData as usize);
            let copied = slice.to_vec();
            slice.fill(0);
            String::from_utf8(copied)
                .map(SecretString::from)
                .map_err(|_| SecretError::InvalidUtf8)
        };

        if !out_blob.pbData.is_null() {
            let _ = LocalFree(HLOCAL(out_blob.pbData as *mut c_void));
        }
        result
    }
}

#[cfg(not(windows))]
pub fn protect_secret(secret: &SecretString) -> Result<Vec<u8>, SecretError> {
    let trimmed = secret.expose_secret().trim();
    if trimmed.is_empty() {
        return Err(SecretError::EmptySecret);
    }
    Ok(trimmed.as_bytes().to_vec())
}

#[cfg(not(windows))]
pub fn unprotect_secret(blob: &[u8]) -> Result<SecretString, SecretError> {
    if blob.is_empty() {
        return Err(SecretError::EmptySecret);
    }
    String::from_utf8(blob.to_vec())
        .map(SecretString::from)
        .map_err(|_| SecretError::InvalidUtf8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_groq_and_deepseek_keys_safely() {
        let groq = SecretString::from("gsk_1234567890abcdef9876".to_string());
        assert_eq!(mask_api_key(&groq), "gsk_...9876");

        let deepseek = SecretString::from("sk-abcdef1234567890a9f2".to_string());
        assert_eq!(mask_api_key(&deepseek), "sk-...a9f2");

        let short = SecretString::from("short".to_string());
        assert_eq!(mask_api_key(&short), "••••••");
    }

    #[test]
    fn dpapi_roundtrip_encrypts_and_decrypts() {
        let original = SecretString::from("sk-deepseek-test-key-1234".to_string());
        let encrypted = protect_secret(&original).expect("protect should succeed");
        #[cfg(windows)]
        assert_ne!(
            encrypted,
            original.expose_secret().as_bytes(),
            "DPAPI ciphertext must differ from plaintext"
        );
        let decrypted = unprotect_secret(&encrypted).expect("unprotect should succeed");
        assert_eq!(decrypted.expose_secret(), original.expose_secret());
    }

    #[test]
    fn rejects_empty_secret() {
        let empty = SecretString::from("   ".to_string());
        assert!(matches!(protect_secret(&empty), Err(SecretError::EmptySecret)));
    }
}
