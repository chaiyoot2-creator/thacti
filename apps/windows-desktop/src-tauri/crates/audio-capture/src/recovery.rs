use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;

pub const RECOVERY_TTL: Duration = Duration::from_secs(15 * 60);
const MAX_RECOVERY_ITEMS: usize = 30;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryEntry {
    pub id: String,
    pub raw_transcript: String,
    pub final_text: String,
    pub source_app: Option<String>,
    pub age_secs: u64,
}

struct StoredRecovery {
    id: String,
    raw_transcript: String,
    final_text: String,
    source_app: Option<String>,
    created_at: Instant,
}

/// Thread-safe 15-minute in-memory missed-field & failure recovery ring buffer.
pub struct RecoveryBuffer {
    items: Mutex<VecDeque<StoredRecovery>>,
    ttl: Duration,
}

impl Default for RecoveryBuffer {
    fn default() -> Self {
        Self::with_ttl(RECOVERY_TTL)
    }
}

impl RecoveryBuffer {
    pub fn with_ttl(ttl: Duration) -> Self {
        Self {
            items: Mutex::new(VecDeque::new()),
            ttl,
        }
    }

    pub fn push(
        &self,
        id: String,
        raw_transcript: String,
        final_text: String,
        source_app: Option<String>,
    ) {
        if let Ok(mut guard) = self.items.lock() {
            Self::evict_expired(&mut guard, self.ttl);
            guard.push_front(StoredRecovery {
                id,
                raw_transcript,
                final_text,
                source_app,
                created_at: Instant::now(),
            });
            while guard.len() > MAX_RECOVERY_ITEMS {
                guard.pop_back();
            }
        }
    }

    pub fn list(&self) -> Vec<RecoveryEntry> {
        let Ok(mut guard) = self.items.lock() else {
            return Vec::new();
        };
        Self::evict_expired(&mut guard, self.ttl);
        let now = Instant::now();
        guard
            .iter()
            .map(|item| RecoveryEntry {
                id: item.id.clone(),
                raw_transcript: item.raw_transcript.clone(),
                final_text: item.final_text.clone(),
                source_app: item.source_app.clone(),
                age_secs: now.saturating_duration_since(item.created_at).as_secs(),
            })
            .collect()
    }

    pub fn latest(&self) -> Option<RecoveryEntry> {
        self.list().into_iter().next()
    }

    fn evict_expired(queue: &mut VecDeque<StoredRecovery>, ttl: Duration) {
        let now = Instant::now();
        while let Some(back) = queue.back() {
            if now.saturating_duration_since(back.created_at) > ttl {
                queue.pop_back();
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_recent_entries_and_evicts_expired_ones() {
        let buf = RecoveryBuffer::with_ttl(Duration::from_millis(30));
        buf.push(
            "r1".to_string(),
            "ทดสอบ".to_string(),
            "ทดสอบครับ".to_string(),
            Some("Notepad.exe".to_string()),
        );
        assert_eq!(buf.list().len(), 1);
        assert_eq!(buf.latest().expect("latest").id, "r1");

        std::thread::sleep(Duration::from_millis(45));
        assert!(buf.list().is_empty());
    }
}
