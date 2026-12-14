//! Installing a repository or skill entry from a fixed tag, checked by hash (#578).
//!
//! The source is the `.tar.gz` archive of one tag on codeload.github.com, never a clone of a
//! moving branch. Its SHA-256 must equal the hash the catalog gives before a single file is
//! written; the hash says the bytes are the tag's, not that the code is safe, so the interface
//! says the code is not verified by us. The archive is unpacked next to the destination and moved
//! in place only when whole, so a refused or broken archive leaves the project as it was. Removal
//! touches only a folder carrying our marker (`.shiftanything-install.json`).

use std::io::Read;
use std::path::{Component, Path, PathBuf};

use artcraft_launcher_core::ai_install::{MARKER_FILE, SourceSpec, pinned_marker};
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
    /// The folder was written from the fixed tag.
    Installed,
    /// The folder already holds exactly this tag and hash: nothing was touched.
    AlreadyCurrent,
}

/// The archive address of `source`: `https://codeload.github.com/<owner>/<repo>/tar.gz/refs/tags/<tag>`,
/// rebuilt from the entry's repository and checked equal to the one the catalog names, so the
/// launcher downloads nothing from any other address.
pub fn archive_url(repo: &str, source: &SourceSpec) -> Result<String, String> {
    if !valid_github_repo(repo) {
        return Err(format!("only https://github.com/<owner>/<repo> repositories can be installed, not {repo}"));
    }
    let expected = source.archive_for(repo).ok_or("the source tag is not usable")?;
    if expected != source.archive {
        return Err("the archive address does not belong to this repository and tag".into());
    }
    if !valid_hash(&source.sha256) {
        return Err("the checked hash is not valid".into());
    }
    Ok(expected)
}

fn valid_hash(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Download the archive of `source`: at most [`MAX_ARCHIVE`] bytes, and no more than the catalog
/// said it has. A missing tag is an error with its own words.
pub fn fetch_archive(http: &crate::http::Http, repo: &str, source: &SourceSpec) -> Result<Vec<u8>, String> {
    let url = archive_url(repo, source)?;
    if source.bytes == 0 || source.bytes > MAX_ARCHIVE as u64 {
        return Err(format!("the archive of tag {} is larger than the {} MiB limit", source.tag, MAX_ARCHIVE >> 20));
    }
    http.get_archive_bytes(&url, MAX_ARCHIVE)?.ok_or_else(|| format!("the tag {} was not found in {repo}", source.tag))
}

/// Refuse bytes whose SHA-256 is not the catalog's.
pub fn check_hash(archive: &[u8], source: &SourceSpec) -> Result<(), String> {
    let actual = bytes_hash(archive);
    if actual == source.sha256 {
        Ok(())
    } else {
        Err(format!(
            "the archive of tag {} does not match its checked hash (expected {}, got {actual}); nothing was installed",
            source.tag, source.sha256
        ))
    }
}

/// Install `archive` (already downloaded) into `dest`, which must not exist, or be ours at the
/// same hash. A folder that is not ours is never touched.
pub fn install_pinned(archive: &[u8], source: &SourceSpec, dest: &Path, entry_id: &str, repo: &str) -> Result<Pinned, String> {
    check_hash(archive, source)?;
    if dest.exists() {
        if marker_entry(dest).as_deref() != Some(entry_id) {
            return Err(format!("{} already exists and is not this entry's; it is left unchanged", dest.display()));
        }
        if marker_sha256(dest).as_deref() == Some(source.sha256.as_str()) {
            return Ok(Pinned::AlreadyCurrent);
        }
        return Err(format!("{} holds another version of this entry; use update", dest.display()));
    }
    let staging = stage(archive, source, dest, entry_id, repo)?;
    std::fs::rename(staging.keep(), dest).map_err(|e| format!("couldn't put {} in place ({e})", dest.display()))?;
    Ok(Pinned::Installed)
}

/// Replace the folder we installed with the source of the new `source`. The folder must be ours
/// for this entry; when it already holds this hash nothing changes. The new source is unpacked and
/// checked first, then swapped in, and put back if the swap fails.
pub fn update_pinned(archive: &[u8], source: &SourceSpec, dest: &Path, entry_id: &str, repo: &str) -> Result<Pinned, String> {
    if !dest.exists() {
        return Err(format!("{} is not installed here; install it first", dest.display()));
    }
    if marker_entry(dest).as_deref() != Some(entry_id) {
        return Err(format!("{} is not this entry's folder; it is kept", dest.display()));
    }
    check_hash(archive, source)?;
    if marker_sha256(dest).as_deref() == Some(source.sha256.as_str()) {
        return Ok(Pinned::AlreadyCurrent);
    }
    let staging = stage(archive, source, dest, entry_id, repo)?;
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

/// Put the verified source of `source` in `dest`, whatever `dest` held of ours before: the folder
/// a skill's folders are copied from. A folder that is not ours is never touched.
pub fn ensure_pinned(archive: &[u8], source: &SourceSpec, dest: &Path, entry_id: &str, repo: &str) -> Result<Pinned, String> {
    if dest.exists() && marker_entry(dest).as_deref() == Some(entry_id) {
        update_pinned(archive, source, dest, entry_id, repo)
    } else {
        install_pinned(archive, source, dest, entry_id, repo)
    }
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
fn stage(archive: &[u8], source: &SourceSpec, dest: &Path, entry_id: &str, repo: &str) -> Result<tempfile::TempDir, String> {
    let parent = dest.parent().ok_or("the folder has no parent")?;
    std::fs::create_dir_all(parent).map_err(|e| format!("couldn't create {} ({e})", parent.display()))?;
    let staging = tempfile::Builder::new()
        .prefix(".shiftanything-staging-")
        .tempdir_in(parent)
        .map_err(|e| format!("couldn't prepare {} ({e})", parent.display()))?;
    unpack(archive, staging.path())?;
    let text = serde_json::to_string_pretty(&pinned_marker(entry_id, repo, source)).map_err(|e| e.to_string())?;
    // Written last, so a file of the archive named like the marker can never stand in for ours.
    crate::paths::write_atomic(&staging.path().join(MARKER_FILE), text.as_bytes())?;
    Ok(staging)
}

/// Unpack a GitHub tag `.tar.gz` into `to`, dropping its single top folder. Refuses a path that
/// leaves the folder, a link or any entry that is not a plain file or folder, a second top
/// folder, and an archive of too many or too large files.
fn unpack(archive: &[u8], to: &Path) -> Result<(), String> {
    use tar::EntryType;
    let mut tarball = tar::Archive::new(flate2::read::GzDecoder::new(archive));
    let entries = tarball.entries().map_err(|e| format!("the archive is not a .tar.gz file ({e})"))?;
    let mut top: Option<std::ffi::OsString> = None;
    let mut count = 0usize;
    let mut written = 0u64;
    for entry in entries {
        let mut entry = entry.map_err(|e| format!("the archive is damaged ({e})"))?;
        let kind = entry.header().entry_type();
        // The comment header GitHub puts first (the commit) names no file.
        if kind == EntryType::XGlobalHeader {
            continue;
        }
        count += 1;
        if count > MAX_FILES {
            return Err("the archive holds too many files".into());
        }
        let raw = entry.path().map_err(|e| format!("the archive has an unreadable path ({e})"))?.into_owned();
        let shown = raw.display().to_string();
        let mut parts = raw.components();
        let first = match parts.next() {
            Some(Component::Normal(first)) => first.to_owned(),
            _ => return Err(format!("the archive has an unsafe path: {shown}")),
        };
        let relative: PathBuf = parts.collect();
        if relative.components().any(|part| !matches!(part, Component::Normal(_))) {
            return Err(format!("the archive has an unsafe path: {shown}"));
        }
        match &top {
            None => top = Some(first),
            Some(known) if *known == first => {}
            Some(_) => return Err("the archive does not have a single top folder".into()),
        }
        let is_dir = match kind {
            EntryType::Directory => true,
            EntryType::Regular | EntryType::Continuous => false,
            EntryType::Symlink | EntryType::Link => return Err(format!("the archive holds a link ({shown}); it is not installed")),
            _ => return Err(format!("the archive holds something that is not a file or folder ({shown}); it is not installed")),
        };
        if relative.as_os_str().is_empty() {
            if !is_dir {
                return Err(format!("the archive has a file where its top folder should be: {shown}"));
            }
            continue;
        }
        let target = to.join(&relative);
        if is_dir {
            std::fs::create_dir_all(&target).map_err(|e| format!("couldn't create {} ({e})", target.display()))?;
            continue;
        }
        if let Some(dir) = target.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("couldn't create {} ({e})", dir.display()))?;
        }
        let executable = entry.header().mode().is_ok_and(|mode| mode & 0o111 != 0);
        let mut out = std::fs::File::create(&target).map_err(|e| format!("couldn't write {} ({e})", target.display()))?;
        let room = MAX_UNPACKED - written;
        let copied =
            std::io::copy(&mut entry.by_ref().take(room + 1), &mut out).map_err(|e| format!("couldn't unpack {} ({e})", relative.display()))?;
        written += copied;
        if written > MAX_UNPACKED {
            return Err("the archive unpacks to too much data".into());
        }
        #[cfg(unix)]
        if executable {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755));
        }
        #[cfg(not(unix))]
        let _ = executable;
    }
    if top.is_none() {
        return Err("the archive is empty".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "ai_install_pinned_tests.rs"]
mod tests;
