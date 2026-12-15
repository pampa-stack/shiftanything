//! Installing a repository or skill entry from a fixed tag, checked by hash (#578).
//!
//! The source is the `.tar.gz` archive of one tag on codeload.github.com, never a clone of a
//! moving branch. Its SHA-256 must equal the hash the catalog gives before a single file is
//! written; the hash says the bytes are the tag's, not that the code is safe, so the interface
//! says the code is not verified by us. The archive is unpacked next to the destination and moved
//! in place only when whole, so a refused or broken archive leaves the project as it was. Removal
//! touches only a folder carrying our marker (`.shiftanything-install.json`).

use std::collections::{BTreeMap, HashSet};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use artcraft_launcher_core::ai_install::{MARKER_FILE, SourceSpec, pinned_marker};
use serde_json::Value;

use crate::ai_install::{
    Folder, Recorded, bytes_hash, changes_since, changes_text, is_old_clone, marker_entry, refuse_user_changes, tree_hashes, valid_github_repo,
};

/// The largest archive downloaded.
pub const MAX_ARCHIVE: usize = artcraft_launcher_core::ai_install::MAX_ARCHIVE_BYTES as usize;
/// The most files, and the most unpacked bytes, one archive may hold.
const MAX_FILES: usize = 20_000;
const MAX_UNPACKED: u64 = 512 * 1024 * 1024;
/// The largest extended header (PAX or GNU long name) one entry may carry: `tar` reads it whole
/// into memory, so it is refused by its announced size before `tar` sees it.
const MAX_EXTENDED: u64 = 1024 * 1024;

/// What one archive may hold. A value, not constants, so a test can use small ones.
#[derive(Clone, Copy)]
struct Limits {
    /// Entries of every kind, headers included.
    files: usize,
    /// Bytes of content, extended headers included.
    unpacked: u64,
    extended: u64,
}

const LIMITS: Limits = Limits { files: MAX_FILES, unpacked: MAX_UNPACKED, extended: MAX_EXTENDED };

impl Limits {
    /// The most bytes the decompressed stream may have: the content plus the 512-byte header
    /// and the padding of every entry.
    fn stream(&self) -> u64 {
        self.unpacked + self.files as u64 * 1024
    }
}

/// What an install or an update did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pinned {
    /// The folder was written from the fixed tag.
    Installed,
    /// The folder was written from the fixed tag, but the previous version could not be deleted
    /// completely afterwards: what is left of it is in this folder.
    InstalledOldKept(PathBuf),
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
        return Err(format!("the catalog gives no usable size for the archive of tag {} (1 byte to {} MiB)", source.tag, MAX_ARCHIVE >> 20));
    }
    http.get_archive_bytes(&url, source.bytes as usize)?.ok_or_else(|| format!("the tag {} was not found in {repo}", source.tag))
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

/// Where a repository entry is installed: `dest`, unless `dest` is a git clone that version
/// 0.28/0.29 made for this same entry. That clone is never written into, so the new copy goes in the
/// first folder beside it that is free: `<name>-2`, `<name>-3`, and so on.
pub fn install_dest(dest: &Path, entry_id: &str) -> Result<PathBuf, String> {
    if !(present(dest) && marker_entry(dest).as_deref() == Some(entry_id) && is_old_clone(dest)) {
        return Ok(dest.to_path_buf());
    }
    let name = dest.file_name().ok_or("the folder has no name")?.to_string_lossy().into_owned();
    (2..1000)
        .map(|n| dest.with_file_name(format!("{name}-{n}")))
        .find(|candidate| !present(candidate))
        .ok_or_else(|| format!("{} is a clone from an earlier version and no folder beside it is free", dest.display()))
}

/// Install `archive` (already downloaded) into `dest`, which must not exist, or be ours at the
/// same hash. A folder that is not ours is never touched. When the hash matches, a repeated
/// install is already current and changes nothing: the user's files (a `node_modules` born from
/// running the repo, a marker of an older version with no list of files) are left alone, and an
/// update stays the operation that checks them.
pub fn install_pinned(archive: &[u8], source: &SourceSpec, dest: &Path, entry_id: &str, repo: &str) -> Result<Pinned, String> {
    check_hash(archive, source)?;
    refuse_link(dest)?;
    if present(dest) {
        if marker_entry(dest).as_deref() != Some(entry_id) {
            return Err(format!("{} already exists and is not this entry's; it is left unchanged", dest.display()));
        }
        if marker_sha256(dest).as_deref() == Some(source.sha256.as_str()) {
            return Ok(Pinned::AlreadyCurrent);
        }
        return Err(format!("{} holds another version of this entry; use update", dest.display()));
    }
    let staging = stage(archive, source, dest, entry_id, repo)?;
    place(staging, dest, |from, to| std::fs::rename(from, to))?;
    Ok(Pinned::Installed)
}

/// Replace the folder we installed with the source of the new `source`. The folder must be ours
/// for this entry; when it already holds this hash nothing changes. The new source is unpacked and
/// checked first, then swapped in, and put back if the swap fails. The folder is compared with the
/// list of files we wrote before anything is touched, and again after it is moved aside, before the
/// new one takes its place: a file the user added, changed or removed stops the update, and the old
/// folder is back where it was. A clone of version 0.28/0.29 is never updated.
pub fn update_pinned(archive: &[u8], source: &SourceSpec, dest: &Path, entry_id: &str, repo: &str) -> Result<Pinned, String> {
    update(archive, source, dest, entry_id, repo, true, &|_| {})
}

/// `between` runs after the first comparison and the unpacking, before the old folder is moved
/// aside: a test puts a file there to prove that one added in that window stops the update.
fn update(
    archive: &[u8],
    source: &SourceSpec,
    dest: &Path,
    entry_id: &str,
    repo: &str,
    guard_user_files: bool,
    between: &dyn Fn(&Path),
) -> Result<Pinned, String> {
    refuse_link(dest)?;
    if !present(dest) {
        return Err(format!("{} is not installed here; install it first", dest.display()));
    }
    if marker_entry(dest).as_deref() != Some(entry_id) {
        return Err(format!("{} is not this entry's folder; it is kept", dest.display()));
    }
    check_hash(archive, source)?;
    let recorded = if guard_user_files { Some(refuse_user_changes(dest, Folder::Repo)?) } else { None };
    if marker_sha256(dest).as_deref() == Some(source.sha256.as_str()) {
        return Ok(Pinned::AlreadyCurrent);
    }
    let staging = stage(archive, source, dest, entry_id, repo)?;
    let parent = dest.parent().ok_or("the folder has no parent")?;
    let old = tempfile::Builder::new().prefix(".shiftanything-old-").tempdir_in(parent).map_err(|e| format!("couldn't prepare the swap ({e})"))?;
    between(dest);
    Ok(match swap(staging, old, dest, recorded.as_ref(), |from, to| std::fs::rename(from, to))? {
        Swapped::Clean => Pinned::Installed,
        Swapped::NotDeleted(left) => Pinned::InstalledOldKept(left),
    })
}

/// Put the staged folder at `dest`. It is kept only once it is there: a refused move leaves
/// nothing behind.
fn place(staging: tempfile::TempDir, dest: &Path, rename: impl Fn(&Path, &Path) -> std::io::Result<()>) -> Result<(), String> {
    rename(staging.path(), dest).map_err(|e| format!("couldn't put {} in place ({e})", dest.display()))?;
    let _ = staging.keep();
    Ok(())
}

/// How a swap that put the new folder in place ended.
#[derive(Debug)]
enum Swapped {
    /// The old folder is gone.
    Clean,
    /// The old folder could not be deleted completely: what is left is here.
    NotDeleted(PathBuf),
}

/// Move `dest` aside into `old`, compare it there, again, with what we wrote (`recorded`), and only
/// then put the staged folder in its place and drop the old one. When the second comparison finds
/// a difference (a file that appeared after the first one is the user's) or can't be made, the old
/// folder goes back, the staged one is deleted (it is only our own unpacking) and the update is an
/// error: nothing was replaced. When the old one can't be put back, it is the user's only copy, so
/// it is kept and the error says where it is. When the staged folder can't be moved in, the old one
/// is moved back too. When the swap worked but the old folder can't be deleted (completely), it is
/// `Ok` with where it is, not silence.
fn swap(
    staging: tempfile::TempDir,
    old: tempfile::TempDir,
    dest: &Path,
    recorded: Option<&Recorded>,
    rename: impl Fn(&Path, &Path) -> std::io::Result<()>,
) -> Result<Swapped, String> {
    let old_path = old.path().join("previous");
    rename(dest, &old_path).map_err(|e| format!("couldn't move the old version away ({e}); it is left unchanged"))?;
    if let Some(recorded) = recorded {
        let why = match changes_since(&old_path, recorded) {
            Ok(changes) if changes.is_empty() => None,
            Ok(changes) => Some(format!("{}: it changed while the update ran", changes_text(dest, &changes))),
            Err(e) => Some(format!("{e}: the folder could not be checked after it was moved aside")),
        };
        if let Some(why) = why {
            return match rename(&old_path, dest) {
                Ok(()) => Err(format!("{why}; the old folder is back and nothing was replaced")),
                Err(back) => {
                    let _ = old.keep();
                    Err(format!("{why}; the old folder couldn't be put back ({back}) and nothing was replaced: it is kept in {}", old_path.display()))
                }
            };
        }
    }
    match rename(staging.path(), dest) {
        Ok(()) => {
            let _ = staging.keep();
            let left = old.path().to_path_buf();
            Ok(old.close().map_or(Swapped::NotDeleted(left), |()| Swapped::Clean))
        }
        Err(e) => match rename(&old_path, dest) {
            Ok(()) => Err(format!("couldn't put the new version in place ({e}); the old one is back")),
            Err(back) => {
                let _ = old.keep();
                Err(format!(
                    "couldn't put the new version in place ({e}) and couldn't put the old one back ({back}); the old version is in {}",
                    old_path.display()
                ))
            }
        },
    }
}

/// Something is at `path`, a link included (a broken one too).
fn present(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// A link at `dest` is never followed, written over or replaced.
fn refuse_link(dest: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(dest) {
        Ok(meta) if meta.file_type().is_symlink() => Err(format!("{} is a link; it is left unchanged", dest.display())),
        _ => Ok(()),
    }
}

/// Put the verified source of `source` in `dest`, whatever `dest` held of ours before: the folder
/// a skill's folders are copied from. A folder that is not ours is never touched.
/// This folder is the launcher's own cache, never the user's data, so it is not compared with the
/// list of files first.
pub fn ensure_pinned(archive: &[u8], source: &SourceSpec, dest: &Path, entry_id: &str, repo: &str) -> Result<Pinned, String> {
    if present(dest) && marker_entry(dest).as_deref() == Some(entry_id) {
        update(archive, source, dest, entry_id, repo, false, &|_| {})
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
    // The marker is written through `write_atomic`, which follows links: whatever the file
    // system equates with the sentinel name, a link the archive made must never receive it.
    let marker = staging.path().join(MARKER_FILE);
    if std::fs::symlink_metadata(&marker).is_ok_and(|meta| meta.file_type().is_symlink()) {
        return Err(format!("the archive has a link where the sentinel belongs ({MARKER_FILE}); it is not installed"));
    }
    let files: BTreeMap<String, String> = tree_hashes(staging.path())?;
    let text = serde_json::to_string_pretty(&pinned_marker(entry_id, repo, source, &files)).map_err(|e| e.to_string())?;
    // Written last, so a file of the archive named like the marker can never stand in for ours.
    crate::paths::write_atomic(&staging.path().join(MARKER_FILE), text.as_bytes())?;
    Ok(staging)
}

/// The decompressed stream of `archive`, cut at what `limits` allow, so a small `.tar.gz` can
/// never be read out to more than that.
fn stream(archive: &[u8], limits: &Limits) -> impl Read {
    flate2::read::GzDecoder::new(archive).take(limits.stream())
}

/// Walk the headers of the decompressed archive without unpacking it, and refuse what `tar`
/// would otherwise buffer or decompress before the caller sees an entry: an extended header over
/// `limits.extended` (read whole into memory), a PAX `size` that makes `tar` and this walk
/// disagree, a folder that carries data, more entries than `limits.files` (every kind counts) and
/// more content than `limits.unpacked`.
fn scan(archive: &[u8], limits: &Limits) -> Result<(), String> {
    let mut input = stream(archive, limits);
    let (mut entries, mut declared) = (0usize, 0u64);
    loop {
        let mut block = [0u8; 512];
        let mut filled = 0;
        while filled < block.len() {
            match input.read(&mut block[filled..]).map_err(|e| format!("the archive is damaged ({e})"))? {
                0 => break,
                n => filled += n,
            }
        }
        if filled == 0 || block.iter().all(|b| *b == 0) {
            return Ok(());
        }
        if filled < block.len() {
            return Err("the archive is damaged or unpacks to too much data".into());
        }
        let header = tar::Header::from_byte_slice(&block);
        let size = header.entry_size().map_err(|e| format!("the archive is damaged ({e})"))?;
        entries += 1;
        if entries > limits.files {
            return Err("the archive holds too many files".into());
        }
        let kind = header.entry_type();
        let extended = kind.is_gnu_longname() || kind.is_gnu_longlink() || kind.is_pax_local_extensions() || kind.is_pax_global_extensions();
        if extended && size > limits.extended {
            return Err("the archive has an extended header that is too large".into());
        }
        if kind.is_gnu_sparse() {
            return Err("the archive has a sparse file; it is not installed".into());
        }
        if kind.is_dir() && size > 0 {
            return Err("the archive has a folder that carries data; it is not installed".into());
        }
        declared = declared.saturating_add(size);
        if declared > limits.unpacked {
            return Err("the archive unpacks to too much data".into());
        }
        let padded = size.div_ceil(512) * 512;
        let mut part = input.by_ref().take(padded);
        let pax = kind.is_pax_local_extensions() || kind.is_pax_global_extensions();
        let (taken, sets_size) = if pax {
            let mut data = Vec::new();
            let n = std::io::copy(&mut part, &mut data).map_err(|e| format!("the archive is damaged ({e})"))?;
            (n, pax_sets_size(&data[..data.len().min(size as usize)]))
        } else {
            (std::io::copy(&mut part, &mut std::io::sink()).map_err(|e| format!("the archive is damaged ({e})"))?, false)
        };
        if sets_size {
            return Err("the archive has an extended header that sets a size or a sparse file; it is not installed".into());
        }
        if taken != padded {
            return Err("the archive is damaged or unpacks to too much data".into());
        }
    }
}

/// Whether the PAX records `data` (`<length> <key>=<value>\n`, the length counting the whole
/// record) set `size`, or a GNU sparse map: only the key is read, so a path that contains
/// ` size=` in its value is not taken for it. A record that doesn't parse counts as one: `tar`
/// might read it differently from this walk.
fn pax_sets_size(data: &[u8]) -> bool {
    let mut rest = data;
    while !rest.is_empty() {
        let Some(space) = rest.iter().position(|b| *b == b' ') else { return true };
        let Some(length) = std::str::from_utf8(&rest[..space]).ok().and_then(|n| n.parse::<usize>().ok()) else { return true };
        if length <= space + 1 || length > rest.len() {
            return true;
        }
        let record = &rest[space + 1..length];
        let key = record.split(|b| *b == b'=').next().unwrap_or_default();
        if key == b"size" || key.starts_with(b"GNU.sparse") {
            return true;
        }
        rest = &rest[length..];
    }
    false
}

/// Unpack a GitHub tag `.tar.gz` into `to`, dropping its single top folder. Refuses a path that
/// leaves the folder, a link that is absolute, leaves the folder, crosses another link on the
/// way, points at another link, sits where the sentinel belongs, or at nothing, a hard link or
/// any entry that is not a plain file, folder or link, a second top folder, and an archive of
/// too many or too large files.
fn unpack(archive: &[u8], to: &Path) -> Result<(), String> {
    unpack_with(archive, to, &LIMITS)
}

fn unpack_with(archive: &[u8], to: &Path, limits: &Limits) -> Result<(), String> {
    use tar::EntryType;
    scan(archive, limits)?;
    let mut tarball = tar::Archive::new(stream(archive, limits));
    let entries = tarball.entries().map_err(|e| format!("the archive is not a .tar.gz file ({e})"))?;
    let mut top: Option<std::ffi::OsString> = None;
    let mut links: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut count = 0usize;
    let mut written = 0u64;
    for entry in entries {
        let mut entry = entry.map_err(|e| format!("the archive is damaged ({e})"))?;
        let kind = entry.header().entry_type();
        count += 1;
        if count > limits.files {
            return Err("the archive holds too many files".into());
        }
        // The comment header GitHub puts first (the commit) names no file.
        if kind == EntryType::XGlobalHeader {
            continue;
        }
        if kind == EntryType::Directory && entry.size() > 0 {
            return Err("the archive has a folder that carries data; it is not installed".into());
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
            EntryType::Symlink => {
                // Created after every file is written, once the target can be checked.
                let target = entry
                    .link_name()
                    .map_err(|e| format!("the archive has an unreadable link ({e})"))?
                    .map(std::borrow::Cow::into_owned)
                    .unwrap_or_default();
                if relative.as_os_str().is_empty() {
                    return Err(format!("the archive has a link where its top folder should be: {shown}"));
                }
                links.push((relative, target));
                continue;
            }
            EntryType::Link => return Err(format!("the archive holds a hard link ({shown}); it is not installed")),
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
        let room = limits.unpacked - written;
        let copied =
            std::io::copy(&mut entry.by_ref().take(room + 1), &mut out).map_err(|e| format!("couldn't unpack {} ({e})", relative.display()))?;
        written += copied;
        if written > limits.unpacked {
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
    make_links(to, &links)
}

/// Whether `path` is a link the archive holds, or sits under one: the lexical check against
/// every link entry, before anything is created, so the order of the entries changes nothing.
fn under_link(path: &Path, links: &HashSet<&Path>) -> bool {
    path.ancestors().any(|up| !up.as_os_str().is_empty() && links.contains(up))
}

/// A link the archive holds, with its target validated: `resolved` is the target as a path
/// inside the unpacked folder, `written` is the target to create the link with, relative to the
/// folder holding the link.
struct ValidLink {
    resolved: PathBuf,
    written: PathBuf,
}

/// The place a relative link at `link` points to, as a path inside the unpacked folder, and the
/// target to write into the link: no root, no drive, and `..` never above the folder. Every
/// component the target names is checked against the links the archive holds, including the
/// ones a later `..` removes: the kernel follows a link before going up, so checking only the
/// final path would miss a link the walk crosses. Nothing on disk is read.
fn link_target(link: &Path, target: &Path, links: &HashSet<&Path>) -> Result<ValidLink, String> {
    let mut at: Vec<&std::ffi::OsStr> = link.parent().into_iter().flat_map(Path::components).filter_map(|c| c.as_os_str().into()).collect();
    if target.as_os_str().is_empty() || target.to_string_lossy().contains('\\') {
        return Err(format!("the archive has a link ({}) with no usable target; it is not installed", link.display()));
    }
    for part in target.components() {
        match part {
            Component::Normal(name) => {
                at.push(name);
                let here: PathBuf = at.iter().collect();
                if under_link(&here, links) {
                    return Err(format!("the archive has a link ({}) through another link; it is not installed", link.display()));
                }
            }
            Component::CurDir => {}
            Component::ParentDir if at.pop().is_some() => {}
            _ => return Err(format!("the archive has a link ({}) that leaves its folder; it is not installed", link.display())),
        }
    }
    let resolved: PathBuf = at.iter().collect();
    Ok(ValidLink { written: relative_to_link(link, &resolved), resolved })
}

/// The target to write into the link at `link` so it reads `resolved`: relative to the folder
/// holding the link, never above the unpacked folder. Both stay inside the folder, so the walk
/// up ends at the folder itself, never above it. A link that reads its own folder is written
/// as `.`.
fn relative_to_link(link: &Path, resolved: &Path) -> PathBuf {
    let mut from: Vec<&std::ffi::OsStr> =
        link.parent().map(|parent| parent.components().filter_map(|c| c.as_os_str().into()).collect()).unwrap_or_default();
    let mut into: Vec<&std::ffi::OsStr> = resolved.components().filter_map(|c| c.as_os_str().into()).collect();
    let mut shared = 0;
    while shared < from.len() && shared < into.len() && from[shared] == into[shared] {
        shared += 1;
    }
    from.drain(..shared);
    into.drain(..shared);
    let mut out = PathBuf::new();
    out.extend(from.iter().map(|_| ".."));
    out.extend(into);
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}

/// The parents `rel` has on the disk under `to` hold no link: a name the file system equates
/// with a written link (another case, another spelling) is refused under the name the archive
/// uses, without following anything. A parent that is not there yet appears with its own
/// files; only one that is there and is a link stops the install.
fn anchor(to: &Path, rel: &Path) -> Result<(), String> {
    for up in rel.ancestors().skip(1) {
        if up.as_os_str().is_empty() {
            continue;
        }
        if std::fs::symlink_metadata(to.join(up)).is_ok_and(|meta| meta.file_type().is_symlink()) {
            return Err(format!("the archive has a link ({}) through another link; it is not installed", rel.display()));
        }
    }
    Ok(())
}

/// Create the links an archive holds, only the relative ones whose target is, once resolved, a
/// file or folder of the archive itself: not another link, not under or through one, not
/// missing, and never where the sentinel belongs. Every link is validated against the whole
/// archive before any is created, so the order of the entries changes nothing; each is then
/// anchored to the folder as the disk holds it before it is created, so a name the file system
/// equates with a written link is refused too. A link is written last so nothing is ever
/// written through it, and with its validated target so the kernel never walks a component the
/// check did not see.
fn make_links(to: &Path, links: &[(PathBuf, PathBuf)]) -> Result<(), String> {
    if links.is_empty() {
        return Ok(());
    }
    let link_paths: HashSet<&Path> = links.iter().map(|(path, _)| path.as_path()).collect();
    let mut checked: Vec<(PathBuf, ValidLink)> = Vec::with_capacity(links.len());
    for (path, target) in links {
        if path.ancestors().skip(1).any(|up| under_link(up, &link_paths)) {
            return Err(format!("the archive has something inside a link ({}); it is not installed", path.display()));
        }
        if path.as_path() == Path::new(MARKER_FILE) {
            return Err(format!("the archive has a link where the sentinel belongs ({}); it is not installed", path.display()));
        }
        checked.push((path.clone(), link_target(path, target, &link_paths)?));
    }
    for (path, valid) in &checked {
        anchor(to, path)?;
        anchor(to, &valid.resolved)?;
        let real = to.join(&valid.resolved);
        let kind = std::fs::symlink_metadata(&real).map(|meta| meta.file_type());
        if !kind.is_ok_and(|kind| kind.is_file() || kind.is_dir()) {
            return Err(format!("the archive has a link ({}) to something it does not hold; it is not installed", path.display()));
        }
        make_link(&to.join(path), &valid.written)?;
    }
    Ok(())
}

#[cfg(unix)]
fn make_link(at: &Path, target: &Path) -> Result<(), String> {
    std::os::unix::fs::symlink(target, at).map_err(|e| format!("couldn't create the link {} ({e})", at.display()))
}

#[cfg(not(unix))]
fn make_link(at: &Path, _target: &Path) -> Result<(), String> {
    Err(format!("the archive holds a link ({}); links are not installed on this system", at.display()))
}

#[cfg(test)]
#[path = "ai_install_pinned_tests.rs"]
mod tests;
