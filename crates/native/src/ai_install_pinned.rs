//! Installing a repository entry from a fixed tag, checked by hash (#578).
//!
//! The source is the ZIP archive GitHub serves for one tag, never a clone of a moving branch.
//! Its SHA-256 must equal the hash the catalog pins before a single file is written; the hash
//! says the bytes are the reviewed ones, not that the code is safe, so the interface says the
//! code is not verified by us. The archive is unpacked next to the destination and moved in
//! place only when whole, so a refused or broken archive leaves the project as it was. Removal
//! touches only a folder carrying our marker (`.shiftanything-install.json`).

use std::io::Read;
use std::path::{Component, Path, PathBuf};

use artcraft_launcher_core::ai_install::{MARKER_FILE, RepoPin, pinned_marker};
use serde_json::Value;

use crate::ai_install::{bytes_hash, marker_entry, valid_github_repo};

/// The largest archive downloaded.
pub const MAX_ARCHIVE: usize = 64 * 1024 * 1024;
/// The most files, and the most unpacked bytes, one archive may hold.
const MAX_FILES: usize = 20_000;
const MAX_UNPACKED: u64 = 512 * 1024 * 1024;

/// What an install or an update did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pinned {
    /// The folder was written from the pinned tag.
    Installed,
    /// The folder already holds exactly this tag and hash: nothing was touched.
    AlreadyCurrent,
}

/// The archive address of `pin`: `https://github.com/<owner>/<repo>/archive/refs/tags/<tag>.zip`.
pub fn archive_url(repo: &str, pin: &RepoPin) -> Result<String, String> {
    if !valid_github_repo(repo) {
        return Err(format!("only https://github.com/<owner>/<repo> repositories can be installed, not {repo}"));
    }
    if !pin.valid() {
        return Err("the pinned tag or hash is not valid".into());
    }
    let base = repo.trim_end_matches('/');
    let base = base.strip_suffix(".git").unwrap_or(base);
    Ok(format!("{base}/archive/refs/tags/{}.zip", pin.tag))
}

/// Download the archive of `pin`. A missing tag is an error with its own words.
pub fn fetch_archive(http: &crate::http::Http, repo: &str, pin: &RepoPin) -> Result<Vec<u8>, String> {
    let url = archive_url(repo, pin)?;
    http.get_bytes(&url, MAX_ARCHIVE)?.ok_or_else(|| format!("the tag {} was not found in {repo}", pin.tag))
}

/// Refuse bytes whose SHA-256 is not the pinned one.
pub fn check_hash(archive: &[u8], pin: &RepoPin) -> Result<(), String> {
    let actual = bytes_hash(archive);
    if actual == pin.sha256 {
        Ok(())
    } else {
        Err(format!("the archive of tag {} does not match its checked hash (expected {}, got {actual}); nothing was installed", pin.tag, pin.sha256))
    }
}

/// Install `archive` (already downloaded) into `dest`, which must not exist, or be ours at the
/// same hash. A folder that is not ours is never touched.
pub fn install_pinned(archive: &[u8], pin: &RepoPin, dest: &Path, entry_id: &str, repo: &str) -> Result<Pinned, String> {
    check_hash(archive, pin)?;
    if dest.exists() {
        if marker_entry(dest).as_deref() != Some(entry_id) {
            return Err(format!("{} already exists and is not this entry's; it is left unchanged", dest.display()));
        }
        if marker_sha256(dest).as_deref() == Some(pin.sha256.as_str()) {
            return Ok(Pinned::AlreadyCurrent);
        }
        return Err(format!("{} holds another version of this entry; use update", dest.display()));
    }
    let staging = stage(archive, pin, dest, entry_id, repo)?;
    std::fs::rename(staging.keep(), dest).map_err(|e| format!("couldn't put {} in place ({e})", dest.display()))?;
    Ok(Pinned::Installed)
}

/// Replace the folder we installed with the source of the new `pin`. The folder must be ours
/// for this entry; when it already holds this hash nothing changes. The new source is unpacked and
/// checked first, then swapped in, and put back if the swap fails.
pub fn update_pinned(archive: &[u8], pin: &RepoPin, dest: &Path, entry_id: &str, repo: &str) -> Result<Pinned, String> {
    if !dest.exists() {
        return Err(format!("{} is not installed here; install it first", dest.display()));
    }
    if marker_entry(dest).as_deref() != Some(entry_id) {
        return Err(format!("{} is not this entry's folder; it is kept", dest.display()));
    }
    check_hash(archive, pin)?;
    if marker_sha256(dest).as_deref() == Some(pin.sha256.as_str()) {
        return Ok(Pinned::AlreadyCurrent);
    }
    let staging = stage(archive, pin, dest, entry_id, repo)?;
    let parent = dest.parent().ok_or("the folder has no parent")?;
    let old = tempfile::Builder::new().prefix(".shiftanything-old-").tempdir_in(parent).map_err(|e| format!("couldn't prepare the swap ({e})"))?;
    let old_path = old.path().join("previous");
    std::fs::rename(dest, &old_path).map_err(|e| format!("couldn't move the old version away ({e}); it is left unchanged"))?;
    if let Err(e) = std::fs::rename(staging.keep(), dest) {
        let _ = std::fs::rename(&old_path, dest);
        return Err(format!("couldn't put the new version in place ({e}); the old one is back"));
    }
    Ok(Pinned::Installed)
}

/// The hash recorded in the marker of `dir`, if any.
pub fn marker_sha256(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join(MARKER_FILE)).ok()?;
    serde_json::from_str::<Value>(&text).ok()?.get("sha256")?.as_str().map(str::to_owned)
}

/// The tag recorded in the marker of `dir`, if any.
pub fn marker_tag(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join(MARKER_FILE)).ok()?;
    serde_json::from_str::<Value>(&text).ok()?.get("tag")?.as_str().map(str::to_owned)
}

/// Unpack `archive` into a new folder beside `dest`, add the marker, and return it. The folder
/// is deleted on drop unless the caller keeps it.
fn stage(archive: &[u8], pin: &RepoPin, dest: &Path, entry_id: &str, repo: &str) -> Result<tempfile::TempDir, String> {
    let parent = dest.parent().ok_or("the folder has no parent")?;
    std::fs::create_dir_all(parent).map_err(|e| format!("couldn't create {} ({e})", parent.display()))?;
    let staging = tempfile::Builder::new()
        .prefix(".shiftanything-staging-")
        .tempdir_in(parent)
        .map_err(|e| format!("couldn't prepare {} ({e})", parent.display()))?;
    unpack(archive, staging.path())?;
    let text = serde_json::to_string_pretty(&pinned_marker(entry_id, repo, pin)).map_err(|e| e.to_string())?;
    // Written last, so a file of the archive named like the marker can never stand in for ours.
    crate::paths::write_atomic(&staging.path().join(MARKER_FILE), text.as_bytes())?;
    Ok(staging)
}

/// Unpack a GitHub tag archive into `to`, dropping its single top folder. Refuses a path that
/// leaves the folder, a link, a second top folder, and an archive of too many or too large files.
fn unpack(archive: &[u8], to: &Path) -> Result<(), String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(archive)).map_err(|e| format!("the archive is not a ZIP file ({e})"))?;
    if zip.len() > MAX_FILES {
        return Err("the archive holds too many files".into());
    }
    let mut top: Option<std::ffi::OsString> = None;
    let mut written = 0u64;
    for index in 0..zip.len() {
        let mut file = zip.by_index(index).map_err(|e| format!("the archive is damaged ({e})"))?;
        let raw = file.name().map(|n| n.into_owned()).unwrap_or_default();
        let name = file.enclosed_name().ok_or_else(|| format!("the archive has an unsafe path: {raw}"))?;
        let mut parts = name.components();
        let first = match parts.next() {
            Some(Component::Normal(first)) => first.to_owned(),
            _ => return Err(format!("the archive has an unsafe path: {raw}")),
        };
        match &top {
            None => top = Some(first),
            Some(known) if *known == first => {}
            Some(_) => return Err("the archive does not have a single top folder".into()),
        }
        let relative: PathBuf = parts.collect();
        if relative.as_os_str().is_empty() {
            continue;
        }
        if file.unix_mode().is_some_and(|mode| mode & 0o170000 == 0o120000) {
            return Err(format!("the archive holds a link ({raw}); it is not installed"));
        }
        let target = to.join(&relative);
        if file.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| format!("couldn't create {} ({e})", target.display()))?;
            continue;
        }
        if let Some(dir) = target.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("couldn't create {} ({e})", dir.display()))?;
        }
        let mut out = std::fs::File::create(&target).map_err(|e| format!("couldn't write {} ({e})", target.display()))?;
        let room = MAX_UNPACKED - written;
        let copied =
            std::io::copy(&mut file.by_ref().take(room + 1), &mut out).map_err(|e| format!("couldn't unpack {} ({e})", relative.display()))?;
        written += copied;
        if written > MAX_UNPACKED {
            return Err("the archive unpacks to too much data".into());
        }
        #[cfg(unix)]
        if file.unix_mode().is_some_and(|mode| mode & 0o111 != 0) {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755));
        }
    }
    if top.is_none() {
        return Err("the archive is empty".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "ai_install_pinned_tests.rs"]
mod tests;
