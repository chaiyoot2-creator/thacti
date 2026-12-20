use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64_URL;
use base64::Engine;
use qrcode::render::svg;
use qrcode::QrCode;
use serde::{Deserialize, Serialize};

use crate::crypto::SealedEnvelope;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingPayload {
    pub v: u8,
    pub device_id: String,
    pub device_name: String,
    pub lan_ip: String,
    pub tailscale_ip: Option<String>,
    pub port: u16,
    pub tls_cert_sha256: String,
    pub pub_key_spki_b64: String,
    pub pairing_token: String,
    pub expires_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingQrBundle {
    pub pairing_uri: String,
    pub qr_svg: String,
    pub lan_ip: String,
    pub tailscale_ip: Option<String>,
    pub port: u16,
    pub expires_at: i64,
}

impl PairingPayload {
    pub fn to_pairing_uri(&self) -> Result<String, serde_json::Error> {
        let json = serde_json::to_vec(self)?;
        Ok(format!("thacti://pair?d={}", B64_URL.encode(json)))
    }

    pub fn to_qr_bundle(&self) -> Result<PairingQrBundle, String> {
        let uri = self.to_pairing_uri().map_err(|e| e.to_string())?;
        let code = QrCode::new(uri.as_bytes()).map_err(|e| e.to_string())?;
        let qr_svg = code
            .render::<svg::Color<'_>>()
            .min_dimensions(220, 220)
            .dark_color(svg::Color("#0f172a"))
            .light_color(svg::Color("#ffffff"))
            .build();
        Ok(PairingQrBundle {
            pairing_uri: uri,
            qr_svg,
            lan_ip: self.lan_ip.clone(),
            tailscale_ip: self.tailscale_ip.clone(),
            port: self.port,
            expires_at: self.expires_at,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WireFrame {
    PairHello {
        device_id: String,
        device_name: String,
        pub_key_spki_b64: String,
        pairing_token: String,
    },
    PairAck {
        ok: bool,
        device_id: String,
        device_name: String,
        message: String,
    },
    Sealed {
        envelope: SealedEnvelope,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncedPromptItem {
    pub id: String,
    pub title: String,
    pub instruction: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BridgeMessage {
    PhoneMicText {
        raw_text: String,
        final_text: String,
        latency_ms: u64,
    },
    ClipboardSync {
        text: String,
    },
    PromptsSync {
        prompts: Vec<SyncedPromptItem>,
    },
    Ack {
        ok: bool,
        message: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_pairing_uri_and_svg_qr() {
        let payload = PairingPayload {
            v: 1,
            device_id: "win-1".to_string(),
            device_name: "My Windows PC".to_string(),
            lan_ip: "192.168.1.42".to_string(),
            tailscale_ip: Some("100.64.0.10".to_string()),
            port: 47821,
            tls_cert_sha256: "deadbeef".to_string(),
            pub_key_spki_b64: "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAE".to_string(),
            pairing_token: "token123".to_string(),
            expires_at: 1_900_000_000,
        };
        let bundle = payload.to_qr_bundle().expect("qr bundle");
        assert!(bundle.pairing_uri.starts_with("thacti://pair?d="));
        assert!(bundle.qr_svg.contains("<svg"));
    }
}
