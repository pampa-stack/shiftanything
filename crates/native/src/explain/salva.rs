//! Where explanations are kept: `<data>/explanations/<id>/<commit>.json` (the v2 entry, as the Explain
//! tool renders it) and `<commit>.local.json` (the sheet). The entry is written first: a sheet
//! without an entry means nothing. Everything goes to a temporary file and is renamed.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use artcraft_launcher_core::explain::assembla::{Assemblata, Scheda};
use artcraft_launcher_core::explain::voce::{self, Scope, Voce};

/// One run at a time per data folder: two engines would double the memory and write the same files.
/// An exclusive lock on a file, held open for the whole run: it is released when the run ends, when
/// the process dies, and never taken over from a run that is still going (a time limit would).
///
/// The lock stays a `flock`, as in the versions already released: a newer and an older launcher must
/// exclude each other. A `flock` belongs to the open file, and a process being started (between `fork`
/// and `exec`) holds a copy of it, so closing the file is not enough to free it: `drop` unlocks
/// explicitly, which frees it for every copy (#331).
pub struct RunLock {
    file: fs::File,
}

impl RunLock {
    pub fn acquire(data_dir: &Path) -> Result<RunLock, String> {
        fs::create_dir_all(data_dir).map_err(|why| format!("couldn't create {} ({why})", data_dir.display()))?;
        let path = data_dir.join("run.lock");
        let file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .map_err(|why| format!("couldn't open the run lock ({why})"))?;
        match file.try_lock() {
            Ok(()) => Ok(RunLock { file }),
            Err(fs::TryLockError::WouldBlock) => Err("another explanation is running".into()),
            Err(fs::TryLockError::Error(why)) => Err(format!("couldn't take the run lock ({why})")),
        }
    }
}

impl Drop for RunLock {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Salvata {
    pub voce_path: PathBuf,
    pub scheda_path: PathBuf,
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let dir = path.parent().ok_or("no folder")?;
    fs::create_dir_all(dir).map_err(|why| format!("couldn't create {} ({why})", dir.display()))?;
    let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(|why| format!("couldn't write in {} ({why})", dir.display()))?;
    temp.write_all(bytes).and_then(|()| temp.flush()).map_err(|why| format!("couldn't write {} ({why})", path.display()))?;
    temp.persist(path).map_err(|why| format!("couldn't save {} ({})", path.display(), why.error))?;
    Ok(())
}

/// Writes the entry and then its sheet. The entry is checked against the local rules first.
pub fn salva(data_dir: &Path, assemblata: &Assemblata, scheda: &Scheda) -> Result<Salvata, String> {
    let errors = voce::validate(&assemblata.voce, Scope::Local);
    if !errors.is_empty() {
        return Err(format!("the entry breaks the format: {}", errors.join("; ")));
    }
    let folder = data_dir.join("explanations").join(&assemblata.voce.id);
    let voce_path = folder.join(format!("{}.json", assemblata.voce.commit));
    let scheda_path = folder.join(format!("{}.local.json", assemblata.voce.commit));
    write_atomic(&voce_path, &voce::render(&assemblata.voce)?)?;
    let mut sheet = serde_json::to_string_pretty(scheda).map_err(|why| why.to_string())?;
    sheet.push('\n');
    write_atomic(&scheda_path, sheet.as_bytes())?;
    Ok(Salvata { voce_path, scheda_path })
}

/// Reads a saved entry and the sheet next to it. The entry alone says nothing about frequently asked
/// questions it could not carry: the sheet does (`complete`). An entry without its sheet is an error.
pub fn leggi_completa(voce_path: &Path) -> Result<(Voce, Scheda), String> {
    let voce = leggi_voce(voce_path)?;
    let sheet_path = voce_path.with_extension("local.json");
    let bytes = fs::read(&sheet_path).map_err(|why| format!("the entry has no sheet ({}: {why})", sheet_path.display()))?;
    let scheda: Scheda = serde_json::from_slice(&bytes).map_err(|why| format!("the sheet is not readable ({why})"))?;
    if Some(scheda.entry_sha256.as_str()) != voce.checked.as_ref().map(|checked| checked.content_sha256.as_str()) {
        return Err("the sheet belongs to another version of the entry".into());
    }
    Ok((voce, scheda))
}

/// Reads a saved entry back. It is checked as a local one: a catalog entry is not read from here.
pub fn leggi_voce(path: &Path) -> Result<Voce, String> {
    let bytes = fs::read(path).map_err(|why| format!("couldn't read {} ({why})", path.display()))?;
    let voce = voce::parse(&bytes)?;
    let errors = voce::validate(&voce, Scope::Local);
    if errors.is_empty() { Ok(voce) } else { Err(errors.join("; ")) }
}

/// "Delete the data of the engine": its `home/` (copies of the source, indexes, logs) and the
/// explanations. Refuses while a run holds the lock.
pub fn forget(data_dir: &Path) -> Result<(), String> {
    let lock = RunLock::acquire(data_dir)?;
    for name in ["home", "work", "logs", "tmp", "empty-path", "explanations"] {
        let path = data_dir.join(name);
        match fs::remove_dir_all(&path) {
            Ok(()) => {}
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => {}
            Err(why) => return Err(format!("couldn't delete {} ({why})", path.display())),
        }
    }
    drop(lock);
    Ok(())
}
