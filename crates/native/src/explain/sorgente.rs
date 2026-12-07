//! The extracted source folder: checked once for anything that could read outside it, then read
//! file by file. The engine's guard repeats the check on its side.

use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use artcraft_launcher_core::explain::citazioni::Sorgente;

/// A tree of at most this many entries (the same cap as the engine's guard).
pub const MAX_ENTRIES: usize = 100_000;
/// A file read for a citation is at most this big.
pub const MAX_FILE: u64 = 1 << 20;
const README_BYTES: u64 = 64 << 10;
/// The most text read to look for a sentence the repository wrote itself.
const WHOLE_TEXT_BYTES: usize = 32 << 20;

pub struct Albero {
    root: PathBuf,
    readme: String,
    paths: Vec<String>,
}

/// Windows refuses these names in any folder, with or without an extension.
fn reserved(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or(part).to_ascii_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|ch: char| ch.is_ascii_digit() && ch != '0'))
}

/// A link, a junction, a file with several names or a special file anywhere under `root` is an error.
fn is_plain(meta: &fs::Metadata) -> bool {
    let kind = meta.file_type();
    if kind.is_symlink() || !(kind.is_file() || kind.is_dir()) {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if kind.is_file() && meta.nlink() > 1 {
            return false;
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT: a junction or any other reparse point.
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    true
}

impl Albero {
    pub fn apri(dir: &Path) -> Result<Albero, String> {
        let root = fs::canonicalize(dir).map_err(|why| format!("the source folder {} can't be read ({why})", dir.display()))?;
        let mut paths = Vec::new();
        let mut seen = 0usize;
        let mut stack = vec![root.clone()];
        while let Some(folder) = stack.pop() {
            for entry in fs::read_dir(&folder).map_err(|why| format!("couldn't list {} ({why})", folder.display()))? {
                let entry = entry.map_err(|why| format!("couldn't list {} ({why})", folder.display()))?;
                seen += 1;
                if seen > MAX_ENTRIES {
                    return Err(format!("the source has more than {MAX_ENTRIES} entries"));
                }
                let path = entry.path();
                let meta = fs::symlink_metadata(&path).map_err(|why| format!("couldn't read {} ({why})", path.display()))?;
                if !is_plain(&meta) {
                    return Err(format!("the source contains a link, a file with several names or a special file: {}", path.display()));
                }
                if meta.is_dir() {
                    stack.push(path);
                } else if let Ok(relative) = path.strip_prefix(&root) {
                    let relative = relative.components().filter_map(|part| part.as_os_str().to_str()).collect::<Vec<_>>().join("/");
                    if !relative.starts_with(".git/") {
                        paths.push(relative);
                    }
                }
            }
        }
        paths.sort();
        let mut tree = Albero { root, readme: String::new(), paths };
        let readme_name = tree.paths.iter().find(|path| !path.contains('/') && path.to_ascii_lowercase().starts_with("readme")).cloned();
        if let Some(name) = readme_name {
            // Only the start of a long README (a long one is not an error, and the check needs its words).
            tree.readme = tree.read_prefix(&name, README_BYTES).map(|bytes| String::from_utf8_lossy(&bytes).into_owned()).unwrap_or_default();
        }
        Ok(tree)
    }

    /// The folder name the engine keys its index by: it must be different for every commit.
    pub fn name(&self) -> Option<&str> {
        self.root.file_name().and_then(|name| name.to_str())
    }

    fn read_prefix(&self, path: &str, max: u64) -> Result<Vec<u8>, String> {
        let full = path.split('/').fold(self.root.clone(), |dir, part| dir.join(part));
        let meta = fs::symlink_metadata(&full).map_err(|why| format!("{path}: {why}"))?;
        if !is_plain(&meta) || !meta.is_file() {
            return Err(format!("{path}: not a plain file"));
        }
        let mut data = Vec::new();
        fs::File::open(&full).and_then(|file| file.take(max).read_to_end(&mut data)).map_err(|why| format!("{path}: {why}"))?;
        Ok(data)
    }

    fn read_file(&self, path: &str, max: u64) -> Result<Vec<u8>, String> {
        if path.contains(':') || path.split('/').any(reserved) {
            return Err("a name that Windows would read as a device or a stream".into());
        }
        let full = path.split('/').fold(self.root.clone(), |dir, part| dir.join(part));
        let before = fs::symlink_metadata(&full).map_err(|why| format!("{path}: {why}"))?;
        if !is_plain(&before) || !before.is_file() {
            return Err(format!("{path}: not a plain file"));
        }
        // The name on disk, spelled as asked: a case-insensitive disk would open `SRC/Main.rs` for
        // `src/main.rs`, and the citation would name a file that is not in the commit.
        let canonical = fs::canonicalize(&full).map_err(|why| format!("{path}: {why}"))?;
        let relative: Vec<String> = canonical
            .strip_prefix(&self.root)
            .map_err(|_| format!("{path}: outside the source"))?
            .components()
            .filter_map(|part| match part {
                Component::Normal(name) => name.to_str().map(str::to_string),
                _ => None,
            })
            .collect();
        if relative.join("/") != path {
            return Err(format!("{path}: the file on disk is spelled differently"));
        }
        let file = fs::File::open(&full).map_err(|why| format!("{path}: {why}"))?;
        let opened = file.metadata().map_err(|why| format!("{path}: {why}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if (opened.dev(), opened.ino()) != (before.dev(), before.ino()) {
                return Err(format!("{path}: the file changed while it was opened"));
            }
        }
        if opened.len() > max {
            return Err(format!("{path}: over {max} bytes"));
        }
        let mut data = Vec::new();
        file.take(max + 1).read_to_end(&mut data).map_err(|why| format!("{path}: {why}"))?;
        if data.len() as u64 > max {
            return Err(format!("{path}: over {max} bytes"));
        }
        Ok(data)
    }
}

impl Sorgente for Albero {
    fn leggi(&self, path: &str) -> Result<Vec<u8>, String> {
        self.read_file(path, MAX_FILE)
    }

    fn readme(&self) -> String {
        self.readme.clone()
    }

    fn percorsi(&self) -> Vec<String> {
        self.paths.clone()
    }

    fn tutto_il_testo(&self) -> String {
        let mut text = String::new();
        for path in &self.paths {
            if text.len() >= WHOLE_TEXT_BYTES {
                break;
            }
            let Ok(data) = self.read_file(path, MAX_FILE) else { continue };
            if data.contains(&0) {
                continue;
            }
            text.push_str(&String::from_utf8_lossy(&data));
            text.push('\n');
        }
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn radice(&self) -> Option<String> {
        self.root.to_str().map(str::to_string)
    }
}
