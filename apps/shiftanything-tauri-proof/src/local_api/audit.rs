//! One JSON line per API request. Never a key or a query string. Requests with a valid key and
//! refusals without one go to separate files, so a flood of refusals cannot rotate actions away.
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

const LIMIT: u64 = 1_048_576;
const MAX_PATH: usize = 200;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub at: i64,
    pub key: Option<String>,
    pub method: String,
    pub path: String,
    pub status: u16,
    pub reason: String,
    pub request_id: Option<String>,
}

pub struct Audit {
    actions: PathBuf,
    refused: PathBuf,
    lock: Mutex<()>,
}

impl Audit {
    pub fn new(directory: &std::path::Path) -> Self {
        Self { actions: directory.join("audit.jsonl"), refused: directory.join("refused.jsonl"), lock: Mutex::default() }
    }

    /// Drops any path segment shaped like a key, so a key pasted into a URL is not logged.
    pub fn clean_path(path: &str) -> String {
        let cleaned: Vec<&str> = path.split('/').map(|segment| if super::keys::looks_like_key(segment) { "[redacted]" } else { segment }).collect();
        cleaned.join("/").chars().take(MAX_PATH).collect()
    }

    pub fn record(&self, entry: &Entry) {
        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let path = if entry.key.is_some() { &self.actions } else { &self.refused };
        if std::fs::metadata(path).is_ok_and(|metadata| metadata.len() > LIMIT) {
            let _ = std::fs::rename(path, path.with_extension("jsonl.1"));
        }
        let Ok(mut line) = serde_json::to_vec(entry) else { return };
        line.push(b'\n');
        let mut options = std::fs::OpenOptions::new();
        options.create(true).append(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let written = options.open(path).and_then(|mut file| file.write_all(&line));
        if let Err(error) = written {
            eprintln!("Local API audit log unavailable: {error}");
        }
    }

    pub fn recent(&self, count: usize) -> Vec<Entry> {
        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let Ok(text) = std::fs::read_to_string(&self.actions) else { return Vec::new() };
        let mut entries: Vec<Entry> = text.lines().rev().filter_map(|line| serde_json::from_str(line).ok()).take(count).collect();
        entries.reverse();
        entries
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn key_shaped_segments_are_dropped_from_logged_paths() {
        let path = super::Audit::clean_path("/v1/apps/sfa_0011223344556677_abcdef");
        assert!(!path.contains("abcdef"));
        assert!(path.starts_with("/v1/apps/"));
    }

    #[test]
    fn refusals_cannot_rotate_recorded_actions_away() {
        let dir = tempfile::tempdir().unwrap();
        let audit = super::Audit::new(dir.path());
        let entry = |key: Option<&str>| super::Entry {
            at: 1,
            key: key.map(Into::into),
            method: "POST".into(),
            path: "/v1/requests".into(),
            status: 202,
            reason: "x".repeat(4096),
            request_id: None,
        };
        audit.record(&entry(Some("0011223344556677")));
        for _ in 0..600 {
            audit.record(&entry(None));
        }
        let recent = audit.recent(10);
        assert_eq!(recent.len(), 1);
        assert_eq!(recent[0].key.as_deref(), Some("0011223344556677"));
    }
}
