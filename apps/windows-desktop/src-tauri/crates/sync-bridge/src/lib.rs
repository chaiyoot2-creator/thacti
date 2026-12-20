pub mod crypto;
pub mod protocol;
pub mod server;

pub use crypto::{
    derive_shared_aes_key, open_sealed_envelope, parse_peer_public_spki_b64, seal_json_payload,
    sha256_hex, CryptoError, DeviceIdentity, SealedEnvelope,
};
pub use protocol::{
    BridgeMessage, PairingPayload, PairingQrBundle, SyncedPromptItem, WireFrame,
};
pub use server::{BridgeIncomingEvent, LanBridgeServer, PeerRecord, DEFAULT_BRIDGE_PORT};
