pub mod db;
pub mod dpapi;
pub mod models;

pub use db::{expand_snippet_template, ConfigStore, ConfigStoreError};
pub use dpapi::{mask_api_key, protect_secret, unprotect_secret, SecretError};
pub use models::{
    AppSettings, BlocklistMatchType, ConfiguredProvider, CustomPromptEntry, DictationMode,
    GlossaryTerm, LocalActionEntry, PairedDeviceEntry, PrivacyBlocklistEntry, SnippetEntry,
    ThaiParticleProfile, ThaiRegisterPreset, VoiceHistoryEntry,
};
