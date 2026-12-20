use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};
use secrecy::SecretString;
use thiserror::Error;

use crate::dpapi::{mask_api_key, protect_secret, unprotect_secret, SecretError};
use crate::models::{
    AppSettings, BlocklistMatchType, ConfiguredProvider, CustomPromptEntry, GlossaryTerm,
    LocalActionEntry, PairedDeviceEntry, PrivacyBlocklistEntry, SnippetEntry, VoiceHistoryEntry,
};

#[derive(Debug, Error)]
pub enum ConfigStoreError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("JSON serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Secret storage error: {0}")]
    Secret(#[from] SecretError),
    #[error("Database lock poisoned")]
    LockPoisoned,
    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

const SCHEMA_SQL: &str = r#"
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS encrypted_secrets (
    provider_id TEXT PRIMARY KEY,
    dpapi_blob BLOB NOT NULL,
    key_hint TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS glossary_terms (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    term TEXT NOT NULL UNIQUE,
    spoken_hint TEXT,
    category TEXT NOT NULL DEFAULT 'general',
    enabled INTEGER NOT NULL DEFAULT 1,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS privacy_blocklist (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    match_type TEXT NOT NULL CHECK(match_type IN ('process_name', 'window_title_contains')),
    pattern TEXT NOT NULL UNIQUE,
    enabled INTEGER NOT NULL DEFAULT 1,
    is_builtin INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS voice_history (
    id TEXT PRIMARY KEY,
    created_at INTEGER NOT NULL,
    source_app TEXT,
    stt_provider TEXT NOT NULL,
    llm_provider TEXT,
    mode TEXT NOT NULL,
    register_preset TEXT,
    raw_transcript TEXT NOT NULL,
    final_text TEXT NOT NULL,
    injected INTEGER NOT NULL DEFAULT 0,
    latency_ms INTEGER
);

CREATE VIRTUAL TABLE IF NOT EXISTS voice_history_fts USING fts5(
    raw_transcript,
    final_text,
    source_app,
    content='voice_history',
    content_rowid='rowid'
);

CREATE TRIGGER IF NOT EXISTS voice_history_ai AFTER INSERT ON voice_history BEGIN
    INSERT INTO voice_history_fts(rowid, raw_transcript, final_text, source_app)
    VALUES (new.rowid, new.raw_transcript, new.final_text, COALESCE(new.source_app, ''));
END;

CREATE TRIGGER IF NOT EXISTS voice_history_ad AFTER DELETE ON voice_history BEGIN
    INSERT INTO voice_history_fts(voice_history_fts, rowid, raw_transcript, final_text, source_app)
    VALUES ('delete', old.rowid, old.raw_transcript, old.final_text, COALESCE(old.source_app, ''));
END;

CREATE TRIGGER IF NOT EXISTS voice_history_au AFTER UPDATE ON voice_history BEGIN
    INSERT INTO voice_history_fts(voice_history_fts, rowid, raw_transcript, final_text, source_app)
    VALUES ('delete', old.rowid, old.raw_transcript, old.final_text, COALESCE(old.source_app, ''));
    INSERT INTO voice_history_fts(rowid, raw_transcript, final_text, source_app)
    VALUES (new.rowid, new.raw_transcript, new.final_text, COALESCE(new.source_app, ''));
END;

CREATE TABLE IF NOT EXISTS snippets (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    trigger TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS custom_prompts (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    instruction TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS paired_devices (
    device_id TEXT PRIMARY KEY,
    device_name TEXT NOT NULL,
    pub_key_spki_b64 TEXT NOT NULL,
    paired_at INTEGER NOT NULL,
    clipboard_sync_enabled INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS local_actions (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    webhook_url TEXT NOT NULL,
    method TEXT NOT NULL DEFAULT 'POST',
    body_template TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
"#;

const BUILTIN_BLOCKLIST: &[(&str, &str)] = &[
    ("process_name", "1password.exe"),
    ("process_name", "keepass.exe"),
    ("process_name", "keepassxc.exe"),
    ("process_name", "bitwarden.exe"),
    ("process_name", "dashlane.exe"),
    ("process_name", "lastpass.exe"),
    ("window_title_contains", "K-Cyber"),
    ("window_title_contains", "K PLUS"),
    ("window_title_contains", "SCB EASY"),
    ("window_title_contains", "Krungthai NEXT"),
    ("window_title_contains", "Bualuang iBanking"),
    ("window_title_contains", "ttb internet banking"),
];

pub struct ConfigStore {
    conn: Mutex<Connection>,
}

impl ConfigStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, ConfigStoreError> {
        if let Some(parent) = path.as_ref().parent() {
            std::fs::create_dir_all(parent)
                .map_err(|err| ConfigStoreError::InvalidInput(err.to_string()))?;
        }
        let conn = Connection::open(path)?;
        Self::init(conn)
    }

    pub fn open_in_memory() -> Result<Self, ConfigStoreError> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, ConfigStoreError> {
        conn.execute_batch(SCHEMA_SQL)?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        store.seed_defaults()?;
        Ok(store)
    }

    fn seed_defaults(&self) -> Result<(), ConfigStoreError> {
        let now = unix_timestamp_secs();
        let default_json = serde_json::to_string(&AppSettings::default())?;
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;

        conn.execute(
            "INSERT OR IGNORE INTO settings (key, value_json, updated_at) VALUES ('app_settings', ?1, ?2)",
            params![default_json, now],
        )?;

        for (match_type, pattern) in BUILTIN_BLOCKLIST {
            conn.execute(
                "INSERT OR IGNORE INTO privacy_blocklist (match_type, pattern, enabled, is_builtin) VALUES (?1, ?2, 1, 1)",
                params![match_type, pattern],
            )?;
        }
        Ok(())
    }

    pub fn get_settings(&self) -> Result<AppSettings, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT value_json FROM settings WHERE key = 'app_settings'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        match raw {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => Ok(AppSettings::default()),
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), ConfigStoreError> {
        let now = unix_timestamp_secs();
        let json = serde_json::to_string(settings)?;
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        conn.execute(
            "INSERT INTO settings (key, value_json, updated_at) VALUES ('app_settings', ?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
            params![json, now],
        )?;
        Ok(())
    }

    pub fn save_api_key(
        &self,
        provider_id: &str,
        raw_key: &SecretString,
    ) -> Result<ConfiguredProvider, ConfigStoreError> {
        let provider_id = provider_id.trim().to_lowercase();
        if provider_id.is_empty() {
            return Err(ConfigStoreError::InvalidInput(
                "provider_id cannot be empty".to_string(),
            ));
        }

        let blob = protect_secret(raw_key)?;
        let hint = mask_api_key(raw_key);
        let now = unix_timestamp_secs();

        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        conn.execute(
            "INSERT INTO encrypted_secrets (provider_id, dpapi_blob, key_hint, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(provider_id) DO UPDATE SET
               dpapi_blob = excluded.dpapi_blob,
               key_hint = excluded.key_hint,
               updated_at = excluded.updated_at",
            params![provider_id, blob, hint, now],
        )?;

        Ok(ConfiguredProvider {
            provider_id,
            key_hint: hint,
            updated_at: now,
        })
    }

    pub fn get_api_key(&self, provider_id: &str) -> Result<Option<SecretString>, ConfigStoreError> {
        let provider_id = provider_id.trim().to_lowercase();
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let blob: Option<Vec<u8>> = conn
            .query_row(
                "SELECT dpapi_blob FROM encrypted_secrets WHERE provider_id = ?1",
                params![provider_id],
                |row| row.get(0),
            )
            .optional()?;
        match blob {
            Some(bytes) => Ok(Some(unprotect_secret(&bytes)?)),
            None => Ok(None),
        }
    }

    pub fn delete_api_key(&self, provider_id: &str) -> Result<bool, ConfigStoreError> {
        let provider_id = provider_id.trim().to_lowercase();
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let affected = conn.execute(
            "DELETE FROM encrypted_secrets WHERE provider_id = ?1",
            params![provider_id],
        )?;
        Ok(affected > 0)
    }

    pub fn list_configured_providers(&self) -> Result<Vec<ConfiguredProvider>, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "SELECT provider_id, key_hint, updated_at FROM encrypted_secrets ORDER BY provider_id ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ConfiguredProvider {
                provider_id: row.get(0)?,
                key_hint: row.get(1)?,
                updated_at: row.get(2)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_glossary_term(
        &self,
        term: &str,
        spoken_hint: Option<&str>,
        category: &str,
    ) -> Result<GlossaryTerm, ConfigStoreError> {
        let term = term.trim();
        if term.is_empty() {
            return Err(ConfigStoreError::InvalidInput(
                "glossary term cannot be empty".to_string(),
            ));
        }
        let now = unix_timestamp_secs();
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        conn.execute(
            "INSERT INTO glossary_terms (term, spoken_hint, category, enabled, created_at)
             VALUES (?1, ?2, ?3, 1, ?4)
             ON CONFLICT(term) DO UPDATE SET
               spoken_hint = excluded.spoken_hint,
               category = excluded.category,
               enabled = 1",
            params![term, spoken_hint, category, now],
        )?;
        let entry = conn.query_row(
            "SELECT id, term, spoken_hint, category, enabled, created_at FROM glossary_terms WHERE term = ?1",
            params![term],
            |row| {
                Ok(GlossaryTerm {
                    id: row.get(0)?,
                    term: row.get(1)?,
                    spoken_hint: row.get(2)?,
                    category: row.get(3)?,
                    enabled: row.get::<_, i64>(4)? != 0,
                    created_at: row.get(5)?,
                })
            },
        )?;
        Ok(entry)
    }

    pub fn list_glossary_terms(&self) -> Result<Vec<GlossaryTerm>, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "SELECT id, term, spoken_hint, category, enabled, created_at FROM glossary_terms ORDER BY term ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(GlossaryTerm {
                id: row.get(0)?,
                term: row.get(1)?,
                spoken_hint: row.get(2)?,
                category: row.get(3)?,
                enabled: row.get::<_, i64>(4)? != 0,
                created_at: row.get(5)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn delete_glossary_term(&self, id: i64) -> Result<bool, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let affected = conn.execute("DELETE FROM glossary_terms WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    }

    pub fn list_blocklist(&self) -> Result<Vec<PrivacyBlocklistEntry>, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "SELECT id, match_type, pattern, enabled, is_builtin FROM privacy_blocklist ORDER BY is_builtin DESC, pattern ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let match_str: String = row.get(1)?;
            let match_type = BlocklistMatchType::from_db_str(&match_str)
                .unwrap_or(BlocklistMatchType::ProcessName);
            Ok(PrivacyBlocklistEntry {
                id: row.get(0)?,
                match_type,
                pattern: row.get(2)?,
                enabled: row.get::<_, i64>(3)? != 0,
                is_builtin: row.get::<_, i64>(4)? != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn add_blocklist_entry(
        &self,
        match_type: BlocklistMatchType,
        pattern: &str,
    ) -> Result<PrivacyBlocklistEntry, ConfigStoreError> {
        let pattern = pattern.trim();
        if pattern.is_empty() {
            return Err(ConfigStoreError::InvalidInput(
                "blocklist pattern cannot be empty".to_string(),
            ));
        }
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        conn.execute(
            "INSERT OR IGNORE INTO privacy_blocklist (match_type, pattern, enabled, is_builtin)
             VALUES (?1, ?2, 1, 0)",
            params![match_type.as_db_str(), pattern],
        )?;
        let entry = conn.query_row(
            "SELECT id, match_type, pattern, enabled, is_builtin FROM privacy_blocklist WHERE pattern = ?1",
            params![pattern],
            |row| {
                let match_str: String = row.get(1)?;
                let resolved = BlocklistMatchType::from_db_str(&match_str).unwrap_or(match_type);
                Ok(PrivacyBlocklistEntry {
                    id: row.get(0)?,
                    match_type: resolved,
                    pattern: row.get(2)?,
                    enabled: row.get::<_, i64>(3)? != 0,
                    is_builtin: row.get::<_, i64>(4)? != 0,
                })
            },
        )?;
        Ok(entry)
    }

    pub fn toggle_blocklist_entry(&self, id: i64, enabled: bool) -> Result<bool, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let affected = conn.execute(
            "UPDATE privacy_blocklist SET enabled = ?1 WHERE id = ?2",
            params![i64::from(enabled), id],
        )?;
        Ok(affected > 0)
    }

    pub fn delete_blocklist_entry(&self, id: i64) -> Result<bool, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let affected = conn.execute("DELETE FROM privacy_blocklist WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    }

    pub fn insert_voice_history(&self, entry: &VoiceHistoryEntry) -> Result<(), ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        conn.execute(
            "INSERT INTO voice_history (
                id, created_at, source_app, stt_provider, llm_provider,
                mode, register_preset, raw_transcript, final_text, injected, latency_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                entry.id,
                entry.created_at,
                entry.source_app,
                entry.stt_provider,
                entry.llm_provider,
                entry.mode,
                entry.register_preset,
                entry.raw_transcript,
                entry.final_text,
                i64::from(entry.injected),
                entry.latency_ms,
            ],
        )?;
        Ok(())
    }

    pub fn search_voice_history(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<VoiceHistoryEntry>, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let limit_i64 = i64::try_from(limit.clamp(1, 200)).unwrap_or(50);
        let trimmed = query.trim();

        if trimmed.is_empty() {
            let mut stmt = conn.prepare(
                "SELECT id, created_at, source_app, stt_provider, llm_provider, mode,
                        register_preset, raw_transcript, final_text, injected, latency_ms
                 FROM voice_history ORDER BY created_at DESC LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![limit_i64], map_history_row)?;
            return rows.collect::<Result<Vec<_>, _>>().map_err(Into::into);
        }

        // Fallback to LIKE if FTS5 syntax characters are present, otherwise use FTS5 MATCH + LIKE for Thai substrings.
        let like_pattern = format!("%{trimmed}%");
        let mut stmt = conn.prepare(
            "SELECT h.id, h.created_at, h.source_app, h.stt_provider, h.llm_provider, h.mode,
                    h.register_preset, h.raw_transcript, h.final_text, h.injected, h.latency_ms
             FROM voice_history h
             WHERE h.rowid IN (
                 SELECT rowid FROM voice_history_fts WHERE voice_history_fts MATCH ?1
             )
             OR h.raw_transcript LIKE ?2
             OR h.final_text LIKE ?2
             ORDER BY h.created_at DESC
             LIMIT ?3",
        )?;
        let fts_safe = sanitize_fts_query(trimmed);
        let rows = stmt.query_map(params![fts_safe, like_pattern, limit_i64], map_history_row)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn upsert_snippet(
        &self,
        trigger: &str,
        title: &str,
        body: &str,
    ) -> Result<SnippetEntry, ConfigStoreError> {
        let trigger = trigger.trim();
        if trigger.is_empty() || body.trim().is_empty() {
            return Err(ConfigStoreError::InvalidInput(
                "snippet trigger and body cannot be empty".to_string(),
            ));
        }
        let now = unix_timestamp_secs();
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        conn.execute(
            "INSERT INTO snippets (trigger, title, body, updated_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(trigger) DO UPDATE SET title = excluded.title, body = excluded.body, updated_at = excluded.updated_at",
            params![trigger, title.trim(), body, now],
        )?;
        let entry = conn.query_row(
            "SELECT id, trigger, title, body, updated_at FROM snippets WHERE trigger = ?1",
            params![trigger],
            |row| {
                Ok(SnippetEntry {
                    id: row.get(0)?,
                    trigger: row.get(1)?,
                    title: row.get(2)?,
                    body: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            },
        )?;
        Ok(entry)
    }

    pub fn list_snippets(&self) -> Result<Vec<SnippetEntry>, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "SELECT id, trigger, title, body, updated_at FROM snippets ORDER BY trigger ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(SnippetEntry {
                id: row.get(0)?,
                trigger: row.get(1)?,
                title: row.get(2)?,
                body: row.get(3)?,
                updated_at: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn delete_snippet(&self, id: i64) -> Result<bool, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        Ok(conn.execute("DELETE FROM snippets WHERE id = ?1", params![id])? > 0)
    }

    pub fn upsert_custom_prompt(
        &self,
        id: &str,
        title: &str,
        instruction: &str,
    ) -> Result<CustomPromptEntry, ConfigStoreError> {
        let id = id.trim();
        let title = title.trim();
        let instruction = instruction.trim();
        if id.is_empty() || title.is_empty() || instruction.is_empty() {
            return Err(ConfigStoreError::InvalidInput(
                "prompt id, title, and instruction are required".to_string(),
            ));
        }
        let now = unix_timestamp_secs();
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        conn.execute(
            "INSERT INTO custom_prompts (id, title, instruction, updated_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(id) DO UPDATE SET title = excluded.title, instruction = excluded.instruction, updated_at = excluded.updated_at",
            params![id, title, instruction, now],
        )?;
        Ok(CustomPromptEntry {
            id: id.to_string(),
            title: title.to_string(),
            instruction: instruction.to_string(),
            updated_at: now,
        })
    }

    pub fn list_custom_prompts(&self) -> Result<Vec<CustomPromptEntry>, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "SELECT id, title, instruction, updated_at FROM custom_prompts ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(CustomPromptEntry {
                id: row.get(0)?,
                title: row.get(1)?,
                instruction: row.get(2)?,
                updated_at: row.get(3)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn delete_custom_prompt(&self, id: &str) -> Result<bool, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        Ok(conn.execute("DELETE FROM custom_prompts WHERE id = ?1", params![id])? > 0)
    }

    pub fn upsert_paired_device(
        &self,
        device_id: &str,
        device_name: &str,
        pub_key_spki_b64: &str,
    ) -> Result<PairedDeviceEntry, ConfigStoreError> {
        let now = unix_timestamp_secs();
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        conn.execute(
            "INSERT INTO paired_devices (device_id, device_name, pub_key_spki_b64, paired_at, clipboard_sync_enabled)
             VALUES (?1, ?2, ?3, ?4, 0)
             ON CONFLICT(device_id) DO UPDATE SET
               device_name = excluded.device_name,
               pub_key_spki_b64 = excluded.pub_key_spki_b64,
               paired_at = excluded.paired_at",
            params![device_id, device_name, pub_key_spki_b64, now],
        )?;
        Ok(PairedDeviceEntry {
            device_id: device_id.to_string(),
            device_name: device_name.to_string(),
            pub_key_spki_b64: pub_key_spki_b64.to_string(),
            paired_at: now,
            clipboard_sync_enabled: false,
        })
    }

    pub fn list_paired_devices(&self) -> Result<Vec<PairedDeviceEntry>, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "SELECT device_id, device_name, pub_key_spki_b64, paired_at, clipboard_sync_enabled FROM paired_devices ORDER BY paired_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(PairedDeviceEntry {
                device_id: row.get(0)?,
                device_name: row.get(1)?,
                pub_key_spki_b64: row.get(2)?,
                paired_at: row.get(3)?,
                clipboard_sync_enabled: row.get::<_, i64>(4)? != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn set_device_clipboard_sync(
        &self,
        device_id: &str,
        enabled: bool,
    ) -> Result<bool, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        Ok(conn.execute(
            "UPDATE paired_devices SET clipboard_sync_enabled = ?1 WHERE device_id = ?2",
            params![i64::from(enabled), device_id],
        )? > 0)
    }

    pub fn delete_paired_device(&self, device_id: &str) -> Result<bool, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        Ok(conn.execute("DELETE FROM paired_devices WHERE device_id = ?1", params![device_id])? > 0)
    }

    pub fn upsert_local_action(
        &self,
        id: &str,
        name: &str,
        webhook_url: &str,
        method: &str,
        body_template: &str,
    ) -> Result<LocalActionEntry, ConfigStoreError> {
        let id = id.trim();
        let name = name.trim();
        let webhook_url = webhook_url.trim();
        if id.is_empty() || name.is_empty() || webhook_url.is_empty() {
            return Err(ConfigStoreError::InvalidInput(
                "local action name and webhook_url are required".to_string(),
            ));
        }
        let now = unix_timestamp_secs();
        let method_upper = method.trim().to_uppercase();
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        conn.execute(
            "INSERT INTO local_actions (id, name, webhook_url, method, body_template, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
               name = excluded.name,
               webhook_url = excluded.webhook_url,
               method = excluded.method,
               body_template = excluded.body_template,
               updated_at = excluded.updated_at",
            params![id, name, webhook_url, method_upper, body_template, now],
        )?;
        Ok(LocalActionEntry {
            id: id.to_string(),
            name: name.to_string(),
            webhook_url: webhook_url.to_string(),
            method: method_upper,
            body_template: body_template.to_string(),
            updated_at: now,
        })
    }

    pub fn list_local_actions(&self) -> Result<Vec<LocalActionEntry>, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "SELECT id, name, webhook_url, method, body_template, updated_at FROM local_actions ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(LocalActionEntry {
                id: row.get(0)?,
                name: row.get(1)?,
                webhook_url: row.get(2)?,
                method: row.get(3)?,
                body_template: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn delete_local_action(&self, id: &str) -> Result<bool, ConfigStoreError> {
        let conn = self.conn.lock().map_err(|_| ConfigStoreError::LockPoisoned)?;
        Ok(conn.execute("DELETE FROM local_actions WHERE id = ?1", params![id])? > 0)
    }
}

/// Expand snippet template variables: `{{date}}`, `{{time}}`, `{{clipboard}}`.
pub fn expand_snippet_template(body: &str, date_str: &str, time_str: &str, clipboard: &str) -> String {
    body.replace("{{date}}", date_str)
        .replace("{{time}}", time_str)
        .replace("{{clipboard}}", clipboard)
}

fn map_history_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<VoiceHistoryEntry> {
    Ok(VoiceHistoryEntry {
        id: row.get(0)?,
        created_at: row.get(1)?,
        source_app: row.get(2)?,
        stt_provider: row.get(3)?,
        llm_provider: row.get(4)?,
        mode: row.get(5)?,
        register_preset: row.get(6)?,
        raw_transcript: row.get(7)?,
        final_text: row.get(8)?,
        injected: row.get::<_, i64>(9)? != 0,
        latency_ms: row.get(10)?,
    })
}

fn sanitize_fts_query(input: &str) -> String {
    let escaped = input.replace('"', "\"\"");
    format!("\"{escaped}\"")
}

fn unix_timestamp_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(0))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{DictationMode, ThaiParticleProfile, ThaiRegisterPreset};
    use secrecy::ExposeSecret;

    #[test]
    fn seeds_expected_phase1_defaults() {
        let store = ConfigStore::open_in_memory().expect("open in-memory db");
        let settings = store.get_settings().expect("read default settings");
        assert_eq!(settings.stt_provider, "groq");
        assert_eq!(settings.stt_model, "whisper-large-v3-turbo");
        assert_eq!(settings.llm_provider, "deepseek");
        assert_eq!(settings.llm_model, "deepseek-chat");
        assert_eq!(settings.dictation_hotkey, "RightControl");
        assert_eq!(settings.dictation_mode, DictationMode::PushToTalk);
        assert_eq!(settings.thai_particle, ThaiParticleProfile::Krab);
        assert_eq!(settings.default_register, ThaiRegisterPreset::Polite);

        let blocklist = store.list_blocklist().expect("list blocklist");
        assert!(blocklist.iter().any(|b| b.pattern == "1password.exe"));
        assert!(blocklist.iter().any(|b| b.pattern == "K PLUS"));
    }

    #[test]
    fn saves_reads_and_deletes_dpapi_api_keys() {
        let store = ConfigStore::open_in_memory().expect("open db");
        let key = SecretString::from("gsk_demo_secret_token_9988".to_string());
        let saved = store.save_api_key("groq", &key).expect("save groq key");
        assert_eq!(saved.provider_id, "groq");
        assert_eq!(saved.key_hint, "gsk_...9988");

        let loaded = store
            .get_api_key("groq")
            .expect("get key")
            .expect("key exists");
        assert_eq!(loaded.expose_secret(), "gsk_demo_secret_token_9988");

        let list = store.list_configured_providers().expect("list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].key_hint, "gsk_...9988");

        assert!(store.delete_api_key("groq").expect("delete"));
        assert!(store.get_api_key("groq").expect("get after delete").is_none());
    }

    #[test]
    fn supports_glossary_and_thai_english_fts5_history_search() {
        let store = ConfigStore::open_in_memory().expect("open db");
        let term = store
            .upsert_glossary_term("Tauri", Some("ทอรี"), "tech")
            .expect("upsert glossary");
        assert_eq!(term.term, "Tauri");
        assert_eq!(store.list_glossary_terms().expect("list").len(), 1);

        store
            .insert_voice_history(&VoiceHistoryEntry {
                id: "hist-1".to_string(),
                created_at: 1_700_000_000,
                source_app: Some("Code.exe".to_string()),
                stt_provider: "groq".to_string(),
                llm_provider: Some("deepseek".to_string()),
                mode: "dictation".to_string(),
                register_preset: Some("polite".to_string()),
                raw_transcript: "ช่วย ดีพลอย production เย็นนี้".to_string(),
                final_text: "ช่วย deploy production เย็นนี้ครับ".to_string(),
                injected: true,
                latency_ms: Some(980),
            })
            .expect("insert history");

        let en_hits = store.search_voice_history("production", 10).expect("en search");
        assert_eq!(en_hits.len(), 1);
        assert_eq!(en_hits[0].id, "hist-1");

        let th_hits = store.search_voice_history("เย็นนี้", 10).expect("th search");
        assert_eq!(th_hits.len(), 1);
        assert_eq!(th_hits[0].id, "hist-1");
    }
}
