//! Where explanations are kept: `<data>/explanations/<id>/<commit>.json` (the v2 entry, as the Explain
//! tool renders it) and `<commit>.local.json` (the sheet). The entry is written first: a sheet
//! without an entry means nothing. Everything goes to a temporary file and is renamed.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use artcraft_launcher_core::explain::assembla::{Assemblata, Scheda};
use artcraft_launcher_core::explain::voce::{self, Scope, Voce};

/// One run at a time per data folder: two engines would double the memory and write the same files.
pub struct RunLock {
    path: PathBuf,
}

/// A lock older than this is a run that was killed: it is taken over.
const STALE: std::time::Duration = std::time::Duration::from_secs(3 * 3600);

impl RunLock {
    pub fn acquire(data_dir: &Path) -> Result<RunLock, String> {
        fs::create_dir_all(data_dir).map_err(|why| format!("couldn't create {} ({why})", data_dir.display()))?;
        let path = data_dir.join("run.lock");
        for _ in 0..2 {
            match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    let _ = writeln!(file, "{}", std::process::id());
                    return Ok(RunLock { path });
                }
                Err(why) if why.kind() == std::io::ErrorKind::AlreadyExists => {
                    let old =
                        fs::metadata(&path).and_then(|meta| meta.modified()).ok().and_then(|time| time.elapsed().ok()).is_some_and(|age| age > STALE);
                    if !old {
                        return Err("another explanation is running".into());
                    }
                    let _ = fs::remove_file(&path);
                }
                Err(why) => return Err(format!("couldn't take the run lock ({why})")),
            }
        }
        Err("another explanation is running".into())
    }
}

impl Drop for RunLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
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
