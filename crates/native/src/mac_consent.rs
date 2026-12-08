//! Where the person's answers about [`artcraft_launcher_core::mac_consent`] are kept: one file in
//! the launcher's data folder. An unreadable file means no answer was given.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use artcraft_launcher_core::mac_consent::{Ledger, Question};

use crate::paths::Paths;

/// The install's message when it stopped to ask. Nothing was placed.
pub const CONSENT_REQUIRED: &str = "it needs your consent first, so nothing was installed. Answer the question in Sh*ftAnything.";

static WRITING: Mutex<()> = Mutex::new(());

fn file(paths: &Paths) -> PathBuf {
    paths.data.join("mac-consent.json")
}

pub fn load(paths: &Paths) -> Ledger {
    std::fs::read(file(paths)).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
}

fn change<T>(paths: &Paths, edit: impl FnOnce(&mut Ledger) -> T) -> Result<T, String> {
    let _one = WRITING.lock().unwrap_or_else(PoisonError::into_inner);
    let mut ledger = load(paths);
    let out = edit(&mut ledger);
    let bytes = serde_json::to_vec_pretty(&ledger).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&paths.data).map_err(|e| e.to_string())?;
    crate::paths::write_atomic(&file(paths), &bytes)?;
    Ok(out)
}

pub fn ask(paths: &Paths, question: Question) -> Result<(), String> {
    change(paths, |ledger| ledger.ask(question))
}

/// Records the answer to a question that is waiting; `false` when none matches.
pub fn answer(paths: &Paths, app: &str, sha256: &str, yes: bool) -> Result<bool, String> {
    change(paths, |ledger| ledger.answer(app, sha256, yes))
}

/// A question left over from an earlier run is not shown out of the blue.
pub fn forget_questions(paths: &Paths) {
    if !load(paths).pending.is_empty() {
        let _ = change(paths, |ledger| ledger.pending.clear());
    }
}
