//! Portable Windows packages: bounded extraction and replacement of recorded files only.

use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

use crate::manifest::Record;
use crate::paths::Paths;
#[cfg(windows)]
use artcraft_launcher_core::{Arch, Os, Platform};
use artcraft_launcher_core::{CraftApp, PackageKind};

const MAX_FILES: usize = 10_000;
const MAX_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// Custom destinations may have OS-managed links in their host ancestors.
pub fn validate_directory(path: &Path) -> Result<(), String> {
    if !path.is_absolute() || path.components().any(|c| matches!(c, Component::ParentDir | Component::CurDir)) {
        return Err("Choose an absolute installation folder without parent-directory components.".into());
    }
    // Resolve the closest existing ancestor: /home and /var can be OS-managed
    // symlinks, and a custom destination need not exist yet.
    for ancestor in path.ancestors() {
        match std::fs::canonicalize(ancestor) {
            Ok(resolved) => {
                if !resolved.is_dir() {
                    return Err("The installation folder contains a non-directory component.".into());
                }
                return Ok(());
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                // A dangling link is not a missing directory we can safely create.
                if std::fs::symlink_metadata(ancestor).is_ok() {
                    return Err("The installation folder contains a dangling link.".into());
                }
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    Err("The installation folder has no existing ancestor.".into())
}

/// Links are allowed above the ownership boundary, never inside it (including root).
pub(crate) fn validate_owned_directory(root: &Path, path: &Path) -> Result<(), String> {
    validate_directory(path)?;
    if !path.starts_with(root) {
        return Err("An installation path points outside its folder.".into());
    }
    for ancestor in path.ancestors().take_while(|ancestor| ancestor.starts_with(root)) {
        match std::fs::symlink_metadata(ancestor) {
            Ok(meta) if linked(&meta) || !meta.is_dir() => {
                return Err("The installation folder contains a link or a non-directory component.".into());
            }
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.to_string()),
            _ => {}
        }
    }
    Ok(())
}

pub(crate) fn resolve_missing(path: &Path) -> Result<PathBuf, String> {
    for ancestor in path.ancestors() {
        match std::fs::canonicalize(ancestor) {
            Ok(resolved) => {
                let suffix = path.strip_prefix(ancestor).map_err(|e| e.to_string())?;
                return Ok(resolved.join(suffix));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                if std::fs::symlink_metadata(ancestor).is_ok() {
                    return Err("The installation folder contains a dangling link.".into());
                }
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    Err("The installation folder has no existing ancestor.".into())
}

/// Whether two paths name the same Windows folder or file: case, trailing separators and the
/// verbatim `\\?\` form that `canonicalize` returns don't count.
pub(crate) fn same_windows_path(left: &Path, right: &Path) -> bool {
    /// `canonicalize` writes `\\?\C:\…` and, for a network share, `\\?\UNC\server\share\…`;
    /// Windows reads either prefix in any case.
    fn normalized(path: &Path) -> String {
        let text = path.to_string_lossy().to_lowercase();
        let text = match text.strip_prefix(r"\\?\unc\") {
            Some(share) => format!(r"\\{share}"),
            None => text.strip_prefix(r"\\?\").unwrap_or(&text).to_string(),
        };
        text.trim_end_matches(['\\', '/']).to_string()
    }
    normalized(left) == normalized(right)
}

pub(crate) fn linked(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

struct Staging(PathBuf);
impl Staging {
    /// Stop cleaning up and hand the directory back: used when a rollback failed and the backup
    /// is the only copy left for manual recovery.
    fn keep(self) -> PathBuf {
        let path = self.0.clone();
        // Deliberately skipping Drop here is the whole point — it would delete the recovery
        // files. The directory is handed to the operator, not leaked into nothing.
        std::mem::forget(self); // NOSONAR
        path
    }
}
impl Drop for Staging {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn extract(file: &Path, destination: &Path) -> Result<(Vec<PathBuf>, Vec<PathBuf>), String> {
    let file = std::fs::File::open(file).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("couldn't read the portable ZIP ({e})"))?;
    if archive.len() > MAX_FILES {
        return Err("The portable ZIP contains too many files.".into());
    }
    let mut files = Vec::new();
    let mut entries = Vec::new();
    let mut total = 0u64;
    let mut seen = std::collections::BTreeSet::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| e.to_string())?;
        let relative = entry.enclosed_name().ok_or("The portable ZIP contains an unsafe path.")?;
        if relative.components().any(|c| !matches!(c, Component::Normal(_)))
            // zip 9: a name that doesn't decode is as unsafe as one with `\` or `:`.
            || entry.name().map_or(true, |name| name.contains(['\\', ':']))
            || entry.unix_mode().is_some_and(|mode| mode & 0o170000 == 0o120000)
        {
            return Err("The portable ZIP contains an unsafe path or link.".into());
        }
        // Windows treats case variants as the same file; reject duplicate and colliding names.
        if !seen.insert(relative.to_string_lossy().to_lowercase()) {
            return Err("The portable ZIP contains duplicate paths.".into());
        }
        let target = destination.join(&relative);
        entries.push(relative.clone());
        if entry.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| e.to_string())?;
            continue;
        }
        total = total.checked_add(entry.size()).filter(|size| *size <= MAX_BYTES).ok_or("The portable ZIP is too large.")?;
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut output = std::fs::OpenOptions::new().write(true).create_new(true).open(&target).map_err(|e| e.to_string())?;
        use std::io::Read;
        let declared = entry.size();
        let copied = std::io::copy(&mut (&mut entry).take(declared.saturating_add(1)), &mut output).map_err(|e| e.to_string())?;
        if copied != declared {
            return Err("The portable ZIP has an unexpected unpacked size.".into());
        }
        files.push(relative);
    }
    Ok((files, entries))
}

fn recorded_files<'a>(app: &CraftApp, record: &'a Record) -> Result<(&'a Path, Vec<PathBuf>), String> {
    let root = record.path.parent().ok_or("The portable installation has no parent folder.")?;
    if record.kind != PackageKind::PortableZip || root.file_name().is_none_or(|n| n != app.id) {
        return Err("The launcher has no valid ownership record for this portable folder.".into());
    }
    let resolved = resolve_missing(root)?;
    if !same_windows_path(root, &resolved) {
        return Err("The recorded portable folder resolves through a changed alias. Reinstall it to choose a safe location.".into());
    }
    validate_owned_directory(root, root)?;
    let mut files = Vec::new();
    for file in &record.files {
        let relative = file.strip_prefix(root).map_err(|_| "An installation record points outside its folder.")?;
        if relative.as_os_str().is_empty() || relative.components().any(|c| !matches!(c, Component::Normal(_))) {
            return Err("The installation record contains an unsafe path.".into());
        }
        validate_owned_directory(root, file.parent().ok_or("A recorded file has no parent folder.")?)?;
        if let Ok(meta) = std::fs::symlink_metadata(file)
            && (linked(&meta) || !meta.is_file())
        {
            return Err("A recorded file was replaced by a link or directory.".into());
        }
        files.push(relative.to_path_buf());
    }
    Ok((root, files))
}

/// The folders between `root` and a file, as paths relative to `root`, shallowest first.
fn folders_above(relative: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = relative.ancestors().skip(1).filter(|a| !a.as_os_str().is_empty()).map(Path::to_path_buf).collect();
    found.reverse();
    found
}

/// The folders the launcher made for `record`, relative to `root` and checked like its files
/// (#354), and whether it made `root` itself. Only what the record names is the launcher's: a
/// record from before folders were recorded, or from an install that made none, names nothing,
/// and then no folder is ever taken away.
fn recorded_folders(root: &Path, record: &Record) -> Result<(std::collections::BTreeSet<PathBuf>, bool), String> {
    let mut folders = std::collections::BTreeSet::new();
    let mut owns_root = false;
    for dir in &record.dirs {
        if same_windows_path(dir, root) {
            owns_root = true;
            continue;
        }
        let relative = dir.strip_prefix(root).map_err(|_| "An installation record points outside its folder.")?;
        if relative.as_os_str().is_empty() || relative.components().any(|c| !matches!(c, Component::Normal(_))) {
            return Err("The installation record contains an unsafe path.".into());
        }
        validate_owned_directory(root, dir)?;
        folders.insert(relative.to_path_buf());
    }
    Ok((folders, owns_root))
}

/// A folder that is a real folder right now: not a link, junction or file in its place.
fn is_real_folder(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir() && !linked(&meta))
}

/// Removes the folders in `folders` (relative to `root`) that are empty, deepest first, and
/// returns those that are still there. `remove_dir` never takes a folder with anything in it,
/// so a file that is not the launcher's keeps its folder and every folder above it.
fn remove_empty_folders(root: &Path, folders: impl IntoIterator<Item = PathBuf>) -> Vec<PathBuf> {
    remove_empty_folders_with(root, folders, &mut |_| {})
}

/// [`remove_empty_folders`], calling `step` with each level's path right before it is looked at,
/// so a test can swap a folder for a link at the moment that matters.
fn remove_empty_folders_with(root: &Path, folders: impl IntoIterator<Item = PathBuf>, step: &mut dyn FnMut(&Path)) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = folders.into_iter().collect();
    folders.sort_by_key(|folder| std::cmp::Reverse(folder.components().count()));
    let mut left = Vec::new();
    for folder in folders {
        if remove_one_folder(root, &folder, step) {
            continue;
        }
        if std::fs::symlink_metadata(root.join(&folder)).is_ok() {
            left.push(folder);
        }
    }
    left
}

/// Takes one empty folder away without ever resolving a level by name (Unix): the root is opened
/// without following a link, each level is opened from the one above it the same way, and the
/// folder goes with `unlinkat` relative to its parent's descriptor. A level swapped for a link
/// or another folder at any moment is either the one already held or refused, never followed.
#[cfg(unix)]
fn remove_one_folder(root: &Path, folder: &Path, step: &mut dyn FnMut(&Path)) -> bool {
    use rustix::fs::{AtFlags, Mode, OFlags, openat, unlinkat};
    let names: Vec<&OsStr> = folder.components().filter_map(|part| if let Component::Normal(name) = part { Some(name) } else { None }).collect();
    if names.len() != folder.components().count() {
        return false;
    }
    let Some((last, parents)) = names.split_last() else { return false };
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let Ok(mut dir) = rustix::fs::open(root, flags, Mode::empty()) else { return false };
    let mut here = root.to_path_buf();
    for name in parents {
        here.push(name);
        step(&here);
        match openat(&dir, *name, flags, Mode::empty()) {
            Ok(next) => dir = next,
            Err(_) => return false,
        }
    }
    here.push(last);
    step(&here);
    unlinkat(&dir, *last, AtFlags::REMOVEDIR).is_ok()
}

/// Walk one name at a time from the open root without following reparse points. Inspect the
/// object each handle refers to and ask Windows to delete the final directory through that
/// same handle. The filesystem checks that it is empty as part of deletion.
#[cfg(windows)]
fn remove_one_folder(root: &Path, folder: &Path, step: &mut dyn FnMut(&Path)) -> bool {
    use fs_at::os::windows::{FileExt, OpenOptionsExt as _};
    use std::os::windows::fs::OpenOptionsExt as _;
    use windows::Win32::Storage::FileSystem::{
        DELETE, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES, FILE_TRAVERSE,
    };

    // Match Win32's ordinary case-insensitive lookup for recorded folder names.
    const OBJ_CASE_INSENSITIVE: u32 = 0x40;
    let traverse = FILE_READ_ATTRIBUTES.0 | FILE_TRAVERSE.0;
    let mut parts = folder.components().peekable();
    if parts.peek().is_none() {
        return false;
    }
    let Ok(mut dir) =
        std::fs::File::options().access_mode(traverse).custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0 | FILE_FLAG_OPEN_REPARSE_POINT.0).open(root)
    else {
        return false;
    };
    let real_directory = |dir: &std::fs::File| dir.metadata().is_ok_and(|meta| meta.is_dir() && !linked(&meta));
    if !real_directory(&dir) {
        return false;
    }
    let mut here = root.to_path_buf();
    while let Some(part) = parts.next() {
        let Component::Normal(name) = part else { return false };
        if name.as_encoded_bytes().contains(&0) {
            return false;
        }
        here.push(name);
        step(&here);

        let access = if parts.peek().is_some() { traverse } else { FILE_READ_ATTRIBUTES.0 | DELETE.0 };
        // open_path_at opens the reparse point itself. Check attributes through the handle,
        // including tags other than those used by symlinks and junctions.
        let Ok(next) = fs_at::OpenOptions::default().object_attributes(OBJ_CASE_INSENSITIVE).desired_access(access).open_path_at(&dir, name) else {
            return false;
        };
        if !real_directory(&next) {
            return false;
        }
        dir = next;
    }
    dir.delete_by_handle().is_ok()
}

#[cfg(not(any(unix, windows)))]
fn remove_one_folder(root: &Path, folder: &Path, step: &mut dyn FnMut(&Path)) -> bool {
    let mut here = root.to_path_buf();
    if !is_real_folder(&here) {
        return false;
    }
    for part in folder.components() {
        here.push(part);
        step(&here);
        if !is_real_folder(&here) {
            return false;
        }
    }
    std::fs::remove_dir(&here).is_ok()
}

/// Creates the folders above `relative` inside `root` one at a time and adds to `made` only those
/// this call made: a folder that was already there, whoever made it, is not the launcher's.
fn make_folders(root: &Path, relative: &Path, made: &mut Vec<PathBuf>) -> Result<(), String> {
    make_folders_with(root, relative, made, &mut |_| {})
}

/// [`make_folders`], calling `before` with each folder's path right before it is created.
fn make_folders_with(root: &Path, relative: &Path, made: &mut Vec<PathBuf>, before: &mut dyn FnMut(&Path)) -> Result<(), String> {
    for folder in folders_above(relative) {
        let path = root.join(&folder);
        before(&path);
        match std::fs::create_dir(&path) {
            Ok(()) => made.push(folder),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                if !is_real_folder(&path) {
                    return Err("The installation folder contains a link or a non-directory component.".into());
                }
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(())
}

/// Keeps existing portable installations at their location and preserves unrecorded user files,
/// unless `replace` allows writing over them.
#[allow(clippy::too_many_arguments)]
pub fn install(
    app: &CraftApp,
    file: &Path,
    version: &str,
    previous: Option<&Record>,
    paths: &Paths,
    directory: Option<&Path>,
    replace: bool,
    commit: &mut dyn FnMut(&Record) -> Result<(), String>,
) -> Result<Record, String> {
    install_checked(Package { app, file, version, previous, paths, directory, replace }, &|_, _| Ok(()), commit)
}

pub(crate) struct Package<'a> {
    pub app: &'a CraftApp,
    pub file: &'a Path,
    pub version: &'a str,
    pub previous: Option<&'a Record>,
    pub paths: &'a Paths,
    pub directory: Option<&'a Path>,
    pub replace: bool,
}

type CheckLayout<'a> = dyn Fn(&[PathBuf], &[PathBuf]) -> Result<(), String> + 'a;

/// Extra flavor policy is checked on the actually extracted archive, before old files move.
pub(crate) fn install_checked(
    package: Package<'_>,
    check_layout: &CheckLayout<'_>,
    commit: &mut dyn FnMut(&Record) -> Result<(), String>,
) -> Result<Record, String> {
    install_with_authentication(package, check_layout, None, commit)
}

/// The signed Nightly entry point always authenticates its permitted staged executable.
/// Stable's transaction entry point and policy are unchanged.
#[cfg(windows)]
pub(crate) fn install_signed(
    package: Package<'_>,
    check_layout: &CheckLayout<'_>,
    commit: &mut dyn FnMut(&Record) -> Result<(), String>,
) -> Result<Record, String> {
    // The staged payload is authenticated as the row's own executable, whatever the app.
    let adapter = windows_nightly_adapter(package.app)?;
    install_with_authentication(
        package,
        check_layout,
        Some(&move |root, files| crate::nightly_signing::authenticate_windows(adapter, root, files)),
        commit,
    )
}

/// The source-owned Windows row for this app: it names the executable Authenticode must vouch
/// for. Every Windows Nightly row is that app's x86_64 ZIP, which an ARM64 Windows host runs
/// too, so the row is looked up by app rather than by the host's architecture.
#[cfg(windows)]
fn windows_nightly_adapter(app: &CraftApp) -> Result<crate::nightly_profile::Adapter, String> {
    crate::nightly_profile::for_app(app, Platform { os: Os::Windows, arch: Arch::X64 })
}

type Authenticate = dyn Fn(&Path, &[PathBuf]) -> Result<std::fs::File, String>;

fn install_with_authentication(
    package: Package<'_>,
    check_layout: &CheckLayout<'_>,
    authenticate: Option<&Authenticate>,
    commit: &mut dyn FnMut(&Record) -> Result<(), String>,
) -> Result<Record, String> {
    let Package { app, file, version, previous, paths, directory, replace } = package;
    let (destination, mut old_files, owned_before, owned_root_before) = match previous {
        Some(record) => {
            let (root, files) = recorded_files(app, record)?;
            let (folders, owns_root) = recorded_folders(root, record)?;
            (root.to_path_buf(), files, folders, owns_root)
        }
        None => {
            let parent = directory.map(Path::to_path_buf).unwrap_or_else(|| paths.apps());
            validate_directory(&parent)?;
            let parent = resolve_missing(&parent)?;
            (parent.join(app.id), Vec::new(), std::collections::BTreeSet::new(), false)
        }
    };
    validate_owned_directory(&destination, &destination)?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos();
    let staging = paths.cache.join("staging").join(format!("{}-{}-{stamp}", app.id, std::process::id()));
    validate_owned_directory(&paths.cache, &staging)?;
    std::fs::create_dir_all(staging.parent().ok_or("no staging folder")?).map_err(|e| e.to_string())?;
    std::fs::create_dir(&staging).map_err(|e| e.to_string())?;
    let staging = Staging(staging);
    let unpacked = staging.0.join("unpacked");
    std::fs::create_dir(&unpacked).map_err(|e| e.to_string())?;
    let (files, entries) = extract(file, &unpacked)?;
    check_layout(&files, &entries)?;
    let _held_verified_executable = authenticate.map(|verify| verify(&unpacked, &files)).transpose()?;
    // Accept both a flat layout (files at the ZIP root) and a single wrapper-folder layout,
    // but never arbitrary nesting.
    let (unpacked, files) = flatten_zip_layout(app, &unpacked, files, &entries)?;
    let executable = files
        .iter()
        .find(|relative| is_root_executable(relative, app))
        .ok_or("The portable ZIP does not contain the expected executable at its root.")?
        .clone();
    // Validate the entire transaction before moving any existing program file.
    for relative in &files {
        let target = destination.join(relative);
        validate_owned_directory(&destination, target.parent().ok_or("no destination folder")?)?;
        if let Ok(meta) = std::fs::symlink_metadata(&target) {
            let recorded = old_files.iter().any(|old| same_windows_path(old, relative));
            if linked(&meta) || !meta.is_file() || !(recorded || replace) {
                return Err("The installation would overwrite an unrecorded file.".into());
            }
            if !recorded {
                old_files.push(relative.clone());
            }
        }
    }
    std::fs::create_dir_all(destination.parent().ok_or("no destination parent")?).map_err(|e| e.to_string())?;
    // Only create_dir success grants this transaction ownership of the directory itself.
    // An existing empty folder still belongs to its owner, not to rollback housekeeping.
    let created_destination = match std::fs::create_dir(&destination) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            validate_owned_directory(&destination, &destination)?;
            false
        }
        Err(error) => return Err(error.to_string()),
    };
    let backup = staging.0.join("backup");
    // The folders this install needs. The launcher's are those it owned already and those it
    // makes now; a folder that was there before the install is not, whoever made it.
    let needed: std::collections::BTreeSet<PathBuf> = files.iter().flat_map(|relative| folders_above(relative)).collect();
    // What the old version alone used is taken away below, when it is empty.
    let stale: Vec<PathBuf> = owned_before.iter().filter(|folder| !needed.contains(*folder)).cloned().collect();
    let mut record = Record {
        version: version.to_string(),
        kind: PackageKind::PortableZip,
        path: destination.join(executable),
        installed_at: crate::now(),
        files: files.iter().map(|relative| destination.join(relative)).collect(),
        needs_root: false,
        dirs: Vec::new(),
    };
    let mut made: Vec<PathBuf> = Vec::new();
    let mut moved = Vec::new();
    let mut copied = Vec::new();
    let transaction = (|| {
        for relative in &old_files {
            let old = destination.join(relative);
            if !old.exists() {
                continue;
            }
            let saved = backup.join(relative);
            std::fs::create_dir_all(saved.parent().ok_or("no backup folder")?).map_err(|e| e.to_string())?;
            // Copy the rollback copy: cache and custom installation can be on different drives.
            std::fs::copy(&old, &saved).map_err(|e| e.to_string())?;
            std::fs::remove_file(&old).map_err(|e| e.to_string())?;
            moved.push(relative.clone());
        }
        for relative in &files {
            let target = destination.join(relative);
            make_folders(&destination, relative, &mut made)?;
            let mut input = std::fs::File::open(unpacked.join(relative)).map_err(|e| e.to_string())?;
            let mut output = std::fs::OpenOptions::new().write(true).create_new(true).open(&target).map_err(|e| e.to_string())?;
            copied.push(relative.clone());
            std::io::copy(&mut input, &mut output).map_err(|e| e.to_string())?;
        }
        let mut owned: std::collections::BTreeSet<PathBuf> = made.iter().cloned().collect();
        owned.extend(needed.iter().filter(|folder| owned_before.contains(*folder)).cloned());
        owned.extend(stale.iter().cloned());
        record.dirs = (created_destination || owned_root_before)
            .then(|| destination.clone())
            .into_iter()
            .chain(owned.iter().map(|f| destination.join(f)))
            .collect();
        commit(&record)?;
        Ok::<(), String>(())
    })();
    if let Err(error) = transaction {
        for relative in copied {
            let _ = std::fs::remove_file(destination.join(relative));
        }
        // The folders this install made go with its files; the old version's stay as they were.
        remove_empty_folders(&destination, made);
        for relative in moved {
            if let Err(restore) = std::fs::copy(backup.join(&relative), destination.join(&relative)) {
                // Preserve backups for manual recovery if the disk won't accept a rollback.
                let backup_path = staging.keep();
                return Err(format!("{error}; could not restore the previous version ({restore}). Recovery files: {}", backup_path.display()));
            }
        }
        if created_destination
            && is_real_folder(&destination)
            && let Err(cleanup) = std::fs::remove_dir(&destination)
            && cleanup.kind() != std::io::ErrorKind::NotFound
        {
            // Never recurse: a new unrecorded file or failed file removal must be retained.
            return Err(format!("{error}; the installation folder was retained ({cleanup})"));
        }
        return Err(error);
    }
    // The old version's folders that the new one doesn't use go when they are empty; one that
    // holds something of the user's stays, and stays recorded, so the removal tries it again.
    let kept: std::collections::BTreeSet<PathBuf> =
        remove_empty_folders(&destination, stale).into_iter().map(|folder| destination.join(folder)).collect();
    record
        .dirs
        .retain(|dir| *dir == destination || dir.strip_prefix(&destination).is_ok_and(|relative| needed.contains(relative)) || kept.contains(dir));
    Ok(record)
}

/// Whether a ZIP-relative path sits at the archive root and is one of the app's executables.
fn is_root_executable(relative: &Path, app: &CraftApp) -> bool {
    relative.parent().is_some_and(|parent| parent.as_os_str().is_empty())
        && relative.file_name().and_then(OsStr::to_str).is_some_and(|name| {
            if app.id == "kopia" {
                return name.eq_ignore_ascii_case("KopiaUI.exe");
            }
            app.stems().any(|stem| name.eq_ignore_ascii_case(&format!("{stem}.exe")))
                || (app.id == "localsend" && name.eq_ignore_ascii_case("localsend_app.exe"))
                || artcraft_launcher_core::release::windows_zip_recipe(app.id)
                    .is_some_and(|recipe| !recipe.exe.is_empty() && name.eq_ignore_ascii_case(recipe.exe))
                || (app.id == "caesium" && name.eq_ignore_ascii_case("Caesium Image Compressor.exe"))
                || (app.id == "logseq-db" && name.eq_ignore_ascii_case("Logseq.exe"))
                || (app.id == "material-maker" && name.eq_ignore_ascii_case("material_maker.exe"))
                || (app.id == "godot-engine"
                    && ["Godot_v4.7.1-stable_win64.exe", "Godot_v4.7.2-stable_win64.exe"].iter().any(|allowed| name.eq_ignore_ascii_case(allowed)))
        })
}

/// Flattens a portable ZIP whose files all sit in one top-level folder (the official Windows
/// packaging script's `Compress-Archive -Path $Portable` puts everything under a versioned
/// directory) into the flat layout a root launcher exe requires, passing already-flat layouts
/// through. ZIPs mixing unrelated top-level folders are rejected.
fn flatten_zip_layout(app: &CraftApp, unpacked: &Path, files: Vec<PathBuf>, entries: &[PathBuf]) -> Result<(PathBuf, Vec<PathBuf>), String> {
    if files.iter().any(|relative| is_root_executable(relative, app)) {
        return Ok((unpacked.to_path_buf(), files));
    }
    let prefix = files.first().and_then(|path| path.components().next()).ok_or("The portable ZIP contains no files.")?.as_os_str().to_os_string();
    let prefix = PathBuf::from(prefix);
    // Include explicit ZIP directory entries as well as extracted files.
    // The wrapper directory itself is allowed; unrelated roots are not.
    if !entries.iter().all(|path| path.starts_with(&prefix))
        || !files.iter().all(|path| path.strip_prefix(&prefix).is_ok_and(|relative| relative.components().next().is_some()))
    {
        return Err("The portable ZIP has an unsupported directory layout.".into());
    }
    let unpacked = unpacked.join(&prefix);
    let files: Vec<PathBuf> =
        files.into_iter().map(|path| path.strip_prefix(&prefix).map(Path::to_path_buf).map_err(|e| e.to_string())).collect::<Result<Vec<_>, _>>()?;
    Ok((unpacked, files))
}

/// Do not inspect a saved directory before proving that its spelling is the owned app folder.
#[cfg(windows)]
pub(crate) fn validate_record_at(app: &CraftApp, record: &Record, expected: &Path) -> Result<(), String> {
    let expected = resolve_missing(expected)?;
    let parent = record.path.parent().ok_or("The nightly executable has no program folder.")?;
    if !same_windows_path(parent, &expected)
        || record.path.file_name() != Some(std::ffi::OsStr::new(&format!("{}.exe", app.id)))
        || !record.files.iter().any(|file| same_windows_path(file, &record.path))
    {
        return Err("The saved nightly copy is outside its owned program folder.".into());
    }
    recorded_files(app, record)?;
    Ok(())
}

/// Removes only recorded program files and the folders the launcher made (the record names them),
/// when they are empty.
/// Personal settings and documents remain, and so does any folder that holds them.
pub fn remove(app: &CraftApp, record: &Record) -> Result<(), String> {
    let (root, files) = recorded_files(app, record)?;
    let (folders, owns_root) = recorded_folders(root, record)?;
    for relative in &files {
        let file = root.join(relative);
        if file.exists() {
            std::fs::remove_file(&file).map_err(|e| e.to_string())?;
        }
    }
    remove_empty_folders(root, folders);
    // The app's own folder goes last, only when the launcher made it and nothing is left in it.
    if owns_root && is_real_folder(root) {
        let _ = std::fs::remove_dir(root);
    }
    Ok(())
}

/// Unpacks the launcher's own portable zip into `staging`, with the same checks as an app's, and
/// copies it over `folder` for a self-update. `check` must accept every unpacked file before
/// any is copied, and again before the backup is removed. The archive must include `executable`.
/// When every file sits in one top-level folder, that folder's contents are the program. A copy
/// that fails puts the previous files back. When one of them can't be put back,
/// the previous files move to a `<staging>-recovery-<time>` folder beside `staging`, which no
/// later update removes, and the error names it. `staging` is removed afterwards.
pub fn unpack_over(
    zip: &Path,
    staging: &Path,
    folder: &Path,
    executable: &std::ffi::OsStr,
    check: &dyn Fn(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let backup = staging.join("backup");
    // A failed update whose files couldn't be moved to a recovery folder: never clear them.
    if backup.exists() {
        return Err(format!("the previous files of a failed update are in {}; move them out of the way first", backup.display()));
    }
    let _ = std::fs::remove_dir_all(staging);
    let mut keep = false;
    let result = replace_with(zip, staging, folder, executable, check, &mut keep);
    if !keep {
        let _ = std::fs::remove_dir_all(staging);
    }
    result
}

fn replace_with(
    zip: &Path,
    staging: &Path,
    folder: &Path,
    executable: &std::ffi::OsStr,
    check: &dyn Fn(&Path) -> Result<(), String>,
    keep: &mut bool,
) -> Result<(), String> {
    let unpacked = staging.join("unpacked");
    let backup = staging.join("backup");
    std::fs::create_dir_all(&unpacked).map_err(|e| e.to_string())?;
    let (files, _) = extract(zip, &unpacked)?;
    let top = single_top_folder(&files);
    let files = files
        .into_iter()
        .map(|relative| {
            let inside = match &top {
                Some(top) => relative.strip_prefix(top).map_err(|e| e.to_string())?.to_path_buf(),
                None => relative.clone(),
            };
            Ok((relative, inside))
        })
        .collect::<Result<Vec<_>, String>>()?;
    if !files.iter().any(|(_, inside)| inside == Path::new(executable)) {
        return Err(format!("the update doesn't contain {}", executable.to_string_lossy()));
    }
    for (relative, _) in &files {
        check(&unpacked.join(relative))?;
    }
    let mut saved = Vec::new();
    let mut created = Vec::new();
    let copied = (|| {
        for (relative, inside) in &files {
            let target = folder.join(inside);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            if target.is_file() {
                let previous = backup.join(inside);
                std::fs::create_dir_all(previous.parent().ok_or("no backup folder")?).map_err(|e| e.to_string())?;
                std::fs::copy(&target, &previous).map_err(|e| e.to_string())?;
                saved.push(inside.to_path_buf());
            } else {
                created.push(target.clone());
            }
            std::fs::copy(unpacked.join(relative), &target).map_err(|e| format!("couldn't replace {} ({e})", target.display()))?;
        }
        // Keep the previous files until the installed copies have passed the same checks.
        for (_, inside) in &files {
            check(&folder.join(inside))?;
        }
        Ok::<(), String>(())
    })();
    if let Err(error) = copied {
        for target in &created {
            let _ = std::fs::remove_file(target);
        }
        for inside in &saved {
            if let Err(restore) = std::fs::copy(backup.join(inside), folder.join(inside)) {
                let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
                let mut recovery = staging.as_os_str().to_owned();
                recovery.push(format!("-recovery-{stamp}"));
                let recovery = PathBuf::from(recovery);
                let kept = if std::fs::rename(&backup, &recovery).is_ok() {
                    recovery
                } else {
                    *keep = true;
                    backup.clone()
                };
                return Err(format!(
                    "{error}; couldn't put back {} ({restore}). The previous files are in {}",
                    folder.join(inside).display(),
                    kept.display()
                ));
            }
        }
        return Err(error);
    }
    Ok(())
}

/// The one folder that holds every file, when there is one.
fn single_top_folder(files: &[PathBuf]) -> Option<PathBuf> {
    let first = files.first()?.components().next()?;
    files
        .iter()
        .all(|file| {
            let mut parts = file.components();
            parts.next() == Some(first) && parts.next().is_some()
        })
        .then(|| PathBuf::from(first.as_os_str()))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn material_maker_zip_accepts_its_executable_only_at_the_root() {
        let app = CraftApp::by_id("material-maker").unwrap();
        let other = CraftApp::by_id("appflowy").unwrap();
        assert!(is_root_executable(Path::new("material_maker.exe"), app));
        assert!(!is_root_executable(Path::new("nested/material_maker.exe"), app));
        assert!(!is_root_executable(Path::new("material_maker.exe"), other));
    }

    #[test]
    fn logseq_db_zip_accepts_its_executable_only_at_the_root() {
        let db = CraftApp::by_id("logseq-db").unwrap();
        let other = CraftApp::by_id("appflowy").unwrap();
        assert!(is_root_executable(Path::new("Logseq.exe"), db));
        assert!(!is_root_executable(Path::new("nested/Logseq.exe"), db));
        assert!(!is_root_executable(Path::new("Logseq.exe"), other));
    }

    #[test]
    fn kopia_zip_accepts_only_its_root_ui_executable() {
        let app = CraftApp::by_id("kopia").unwrap();
        let other = CraftApp::by_id("photocraft").unwrap();
        assert!(is_root_executable(Path::new("KopiaUI.exe"), app));
        assert!(!is_root_executable(Path::new("nested/KopiaUI.exe"), app));
        assert!(!is_root_executable(Path::new("kopia.exe"), app));
        assert!(!is_root_executable(Path::new("KopiaUI.exe"), other));
    }

    #[test]
    fn godot_zip_selects_only_reviewed_editors_at_the_root() {
        let app = CraftApp::by_id("godot-engine").unwrap();
        let other = CraftApp::by_id("photocraft").unwrap();
        assert!(is_root_executable(Path::new("Godot_v4.7.2-stable_win64.exe"), app));
        assert!(!is_root_executable(Path::new("Godot_v4.7.2-stable_win64_console.exe"), app));
        assert!(!is_root_executable(Path::new("nested/Godot_v4.7.2-stable_win64.exe"), app));
        assert!(!is_root_executable(Path::new("Godot_v4.7.2-stable_win64.exe"), other));
    }

    #[test]
    fn localsend_zip_executable_is_accepted_only_at_the_root_for_localsend() {
        let localsend = CraftApp::by_id("localsend").unwrap();
        let other = CraftApp::by_id("photocraft").unwrap();
        assert!(is_root_executable(Path::new("localsend_app.exe"), localsend));
        assert!(!is_root_executable(Path::new("nested/localsend_app.exe"), localsend));
        assert!(!is_root_executable(Path::new("localsend_app.exe"), other));
    }

    #[test]
    fn caesium_zip_executable_is_accepted_only_at_the_root_for_caesium() {
        let caesium = CraftApp::by_id("caesium").unwrap();
        let other = CraftApp::by_id("photocraft").unwrap();
        assert!(is_root_executable(Path::new("Caesium Image Compressor.exe"), caesium));
        assert!(!is_root_executable(Path::new("nested/Caesium Image Compressor.exe"), caesium));
        assert!(!is_root_executable(Path::new("Caesium Image Compressor.exe"), other));
    }

    /// A folder on a network share is the same folder after `canonicalize`.
    #[cfg(windows)]
    #[test]
    fn verbatim_paths_match_their_plain_form() {
        assert!(same_windows_path(Path::new(r"C:\Apps\ArtCraft"), Path::new(r"\\?\C:\apps\artcraft\")));
        assert!(same_windows_path(Path::new(r"\\server\share\Apps\ArtCraft"), Path::new(r"\\?\UNC\server\share\Apps\ArtCraft")));
        assert!(same_windows_path(Path::new(r"\\?\unc\server\share\Apps\ArtCraft"), Path::new(r"\\Server\Share\Apps\ArtCraft")));
        assert!(!same_windows_path(Path::new(r"C:\Apps\ArtCraft"), Path::new(r"\\?\D:\Apps\ArtCraft")));
    }

    /// Previous files left in the staging folder by a failed update are never cleared by the next one.
    #[test]
    fn a_self_update_keeps_the_previous_files_of_a_failed_one() {
        let dir = tempfile::tempdir().unwrap();
        let staging = dir.path().join("launcher-update");
        std::fs::create_dir_all(staging.join("backup")).unwrap();
        std::fs::write(staging.join("backup").join("artcraft-launcher.exe"), "0.1.0").unwrap();
        let zip = archive(dir.path(), "update.zip", &[("artcraft-launcher.exe", b"0.2.0")]);
        let folder = dir.path().join("ArtCraft Launcher");
        std::fs::create_dir_all(&folder).unwrap();
        let error = unpack_over(&zip, &staging, &folder, std::ffi::OsStr::new("artcraft-launcher.exe"), &|_| Ok(())).unwrap_err();
        assert!(error.contains("previous files"), "{error}");
        assert_eq!(std::fs::read_to_string(staging.join("backup").join("artcraft-launcher.exe")).unwrap(), "0.1.0");
        assert!(!folder.join("artcraft-launcher.exe").exists());
    }

    /// Validation of the installed copy is part of the transaction, while a backup still exists.
    #[test]
    fn a_self_update_that_fails_validation_puts_the_previous_files_back() {
        let dir = tempfile::tempdir().unwrap();
        let staging = dir.path().join("launcher-update");
        let folder = dir.path().join("ArtCraft Launcher");
        std::fs::create_dir_all(&folder).unwrap();
        let exe = folder.join("artcraft-launcher.exe");
        std::fs::write(&exe, "old launcher").unwrap();
        let zip = archive(dir.path(), "update.zip", &[("launcher/artcraft-launcher.exe", b"new launcher"), ("launcher/README.md", b"new readme")]);
        let checked = std::cell::Cell::new(false);
        let error = unpack_over(&zip, &staging, &folder, std::ffi::OsStr::new("artcraft-launcher.exe"), &|file| {
            if file == exe {
                assert_eq!(std::fs::read(file).unwrap(), b"new launcher");
                assert!(folder.join("README.md").is_file());
                checked.set(true);
                Err("installed launcher failed validation".into())
            } else {
                Ok(())
            }
        })
        .unwrap_err();
        assert_eq!(error, "installed launcher failed validation");
        assert!(checked.get());
        assert_eq!(std::fs::read(&exe).unwrap(), b"old launcher");
        assert!(!folder.join("README.md").exists());
        assert!(!staging.exists());
    }

    #[test]
    fn refused_nightly_authentication_never_moves_old_files_or_commits_records() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(&dir.path().canonicalize().unwrap()).for_channel(artcraft_launcher_core::nightly::InstallChannel::Nightly);
        let app = CraftApp::by_id("photocraft").unwrap();
        let adapter = crate::nightly_profile::Adapter::PhotoCraftWindowsV1;
        let file = archive(dir.path(), "signed-successor.zip", &[("photocraft.exe", b"old program"), ("LICENSE-MIT", b"notice")]);
        let old = install_checked(
            Package {
                app,
                file: &file,
                version: "1.0.0-nightly.20261121.2.1.gabcdefabcdef",
                previous: None,
                paths: &paths,
                directory: None,
                replace: false,
            },
            &|files, entries| adapter.validate_layout(files, entries),
            &mut |_| Ok(()),
        )
        .unwrap();
        let profile = adapter.profile_root(&paths).unwrap();
        std::fs::create_dir_all(&profile).unwrap();
        let personal = profile.join("preferences.json");
        std::fs::write(&personal, b"personal state").unwrap();
        std::fs::write(paths.manifest(), b"old ownership record").unwrap();
        let new = archive(dir.path(), "new-signed-successor.zip", &[("photocraft.exe", b"new program"), ("NOTICE", b"new notice")]);
        let before = std::fs::metadata(&old.path).unwrap().modified().unwrap();
        let mut committed = false;
        let result = install_with_authentication(
            Package {
                app,
                file: &new,
                version: "1.0.0-nightly.20261121.3.1.gabcdefabcdef",
                previous: Some(&old),
                paths: &paths,
                directory: None,
                replace: false,
            },
            &|files, entries| adapter.validate_layout(files, entries),
            Some(&|root, files| {
                assert!(root.join("photocraft.exe").is_file());
                assert!(files.contains(&PathBuf::from("photocraft.exe")));
                Err("wrong publisher or invalid timestamp".into())
            }),
            &mut |_| {
                committed = true;
                Ok(())
            },
        );
        assert!(result.unwrap_err().contains("wrong publisher"));
        assert!(!committed);
        assert_eq!(std::fs::read(&old.path).unwrap(), b"old program");
        assert_eq!(std::fs::metadata(&old.path).unwrap().modified().unwrap(), before);
        assert!(!old.path.parent().unwrap().join("NOTICE").exists());
        assert_eq!(std::fs::read(personal).unwrap(), b"personal state");
        assert_eq!(std::fs::read(paths.manifest()).unwrap(), b"old ownership record");
    }

    #[test]
    fn failed_fresh_nightly_commit_removes_its_empty_program_folder_and_allows_retry() {
        let dir = tempfile::tempdir().unwrap();
        let stable = Paths::under(&dir.path().canonicalize().unwrap());
        let paths = stable.clone().for_channel(artcraft_launcher_core::nightly::InstallChannel::Nightly);
        let app = CraftApp::by_id("photocraft").unwrap();
        let adapter = crate::nightly_profile::Adapter::PhotoCraftWindowsV1;
        let profile = adapter.profile_root(&paths).unwrap();
        std::fs::create_dir_all(&profile).unwrap();
        let personal = profile.join("preferences.json");
        std::fs::write(&personal, b"nightly preferences").unwrap();
        let sentinel = stable.data.join("stable-sentinel");
        std::fs::write(&sentinel, b"stable bytes").unwrap();
        let modified = std::fs::metadata(&sentinel).unwrap().modified().unwrap();
        let zip = archive(dir.path(), "nightly.zip", &[("photocraft.exe", b"new program"), ("LICENSE-MIT", b"notice")]);
        let package = || Package {
            app,
            file: &zip,
            version: "1.0.0-nightly.20261120.1.1.gabcdefabcdef",
            previous: None,
            paths: &paths,
            directory: None,
            replace: false,
        };
        let committed = std::cell::Cell::new(false);
        let error = install_checked(package(), &|files, entries| adapter.validate_layout(files, entries), &mut |record| {
            assert_eq!(std::fs::read(&record.path).unwrap(), b"new program");
            committed.set(true);
            Err("Developer builds were turned off before commit".into())
        })
        .unwrap_err();
        assert!(committed.get());
        assert_eq!(error, "Developer builds were turned off before commit");
        assert!(!paths.apps().join(app.id).exists(), "a refused fresh install must not block the next admission");
        assert!(!paths.manifest().exists());
        let record = install_checked(package(), &|files, entries| adapter.validate_layout(files, entries), &mut |_| Ok(())).unwrap();
        assert_eq!(std::fs::read(record.path).unwrap(), b"new program");
        assert_eq!(std::fs::read(&personal).unwrap(), b"nightly preferences");
        assert_eq!(std::fs::read(&sentinel).unwrap(), b"stable bytes");
        assert_eq!(std::fs::metadata(&sentinel).unwrap().modified().unwrap(), modified);
    }

    #[test]
    fn failed_fresh_commit_preserves_preexisting_unrecorded_folders_and_files() {
        for keep_personal_file in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let paths = Paths::under(&dir.path().canonicalize().unwrap());
            let app = CraftApp::by_id("photocraft").unwrap();
            let destination = paths.apps().join(app.id);
            std::fs::create_dir_all(&destination).unwrap();
            let personal = destination.join("personal.txt");
            if keep_personal_file {
                std::fs::write(&personal, b"unrecorded user file").unwrap();
            }
            let zip = archive(dir.path(), "app.zip", &[("photocraft.exe", b"new program")]);
            let error = install(app, &zip, "1.0.0", None, &paths, None, false, &mut |_| Err("manifest save failed".into())).unwrap_err();
            assert_eq!(error, "manifest save failed");
            assert!(destination.is_dir(), "even a preexisting empty folder must not be deleted");
            assert!(!destination.join("photocraft.exe").exists());
            if keep_personal_file {
                assert_eq!(std::fs::read(&personal).unwrap(), b"unrecorded user file");
            }
        }
    }

    #[test]
    fn failed_fresh_commit_retains_a_new_program_folder_if_an_unrecorded_file_arrives() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(&dir.path().canonicalize().unwrap());
        let app = CraftApp::by_id("photocraft").unwrap();
        let personal = paths.apps().join(app.id).join("personal.txt");
        let zip = archive(dir.path(), "app.zip", &[("photocraft.exe", b"new program")]);
        let error = install(app, &zip, "1.0.0", None, &paths, None, false, &mut |_| {
            std::fs::write(&personal, b"new unrecorded user file").unwrap();
            Err("commit refused".into())
        })
        .unwrap_err();
        assert!(error.contains("commit refused"));
        assert!(error.contains("folder was retained"));
        assert_eq!(std::fs::read(&personal).unwrap(), b"new unrecorded user file");
        assert!(!personal.parent().unwrap().join("photocraft.exe").exists());
    }

    pub(crate) fn archive(root: &Path, name: &str, files: &[(&str, &[u8])]) -> PathBuf {
        let path = root.join(name);
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        for (name, content) in files {
            if name.ends_with('/') {
                zip.add_directory(*name, zip::write::SimpleFileOptions::default()).unwrap();
            } else {
                zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
                zip.write_all(content).unwrap();
            }
        }
        zip.finish().unwrap();
        path
    }

    #[test]
    fn wrapped_layout_validates_explicit_directory_entries() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let invalid = archive(dir.path(), "invalid-dirs.zip", &[("wrapper/", b""), ("wrapper/photocraft.exe", b"program"), ("outside/", b"")]);
        let error = install(app, &invalid, "0.12.0", None, &paths, None, false, &mut |_| Ok(())).unwrap_err();
        assert!(error.contains("unsupported directory layout"), "{error}");
        assert!(!paths.apps().join(app.id).exists());

        let valid = archive(dir.path(), "valid-dirs.zip", &[("wrapper/", b""), ("wrapper/photocraft.exe", b"program")]);
        let record = install(app, &valid, "0.12.0", None, &paths, None, false, &mut |_| Ok(())).unwrap();
        assert!(record.path.exists());
    }

    #[test]
    fn wrapped_packages_install_update_and_remove_at_a_stable_location() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let parent = dir.path().join("My Tools");
        let mut previous = None;
        // The published ZIPs wrap the app, CLI and resources in a versioned directory.
        // Also exercise transitions to and from the older, flat layout.
        for (version, prefix) in [
            ("0.12.0", "photocraft-0.12.0-windows-x64-portable/"),
            ("0.13.0", "photocraft-0.13.0-windows-x64-portable/"),
            ("0.11.0", ""),
            ("0.12.0", "photocraft-0.12.0-windows-x64-portable/"),
        ] {
            let zip = archive(
                dir.path(),
                "app.zip",
                &[
                    (&format!("{prefix}photocraft-cli.exe"), b"cli"),
                    (&format!("{prefix}PhotoCraft.exe"), version.as_bytes()),
                    (&format!("{prefix}lib/runtime.dll"), b"library"),
                    (&format!("{prefix}LICENSE-MIT"), b"license"),
                ],
            );
            let record = install(app, &zip, version, previous.as_ref(), &paths, Some(&parent), false, &mut |_| Ok(())).unwrap();
            let root = std::fs::canonicalize(parent.join(app.id)).unwrap();
            assert_eq!(record.path, root.join("PhotoCraft.exe"));
            assert_eq!(std::fs::read(&record.path).unwrap(), version.as_bytes());
            assert_eq!(std::fs::read(root.join("lib/runtime.dll")).unwrap(), b"library");
            assert_eq!(record.files, ["photocraft-cli.exe", "PhotoCraft.exe", "lib/runtime.dll", "LICENSE-MIT"].map(|p| root.join(p)));
            let personal = root.join("settings.json");
            if previous.is_some() {
                assert_eq!(std::fs::read(&personal).unwrap(), b"personal");
            } else {
                std::fs::write(&personal, b"personal").unwrap();
            }
            previous = Some(record);
        }
        let record = previous.unwrap();
        remove(app, &record).unwrap();
        assert!(record.files.iter().all(|p| !p.exists()));
        assert_eq!(std::fs::read(parent.join("photocraft/settings.json")).unwrap(), b"personal");
    }

    /// #495 review: an update of a reviewed portable ZIP keeps what the person put beside the program, in a folder too, and
    /// replaces only the files the launcher recorded.
    #[test]
    fn an_update_keeps_the_users_folder_and_files_beside_the_program() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let parent = dir.path().join("My Tools");
        let zip = |version: &str| {
            archive(
                dir.path(),
                "app.zip",
                &[("PhotoCraft.exe", version.as_bytes()), ("photocraft-cli.exe", b"cli"), ("lib/runtime.dll", version.as_bytes())],
            )
        };
        let first = install(app, &zip("0.12.0"), "0.12.0", None, &paths, Some(&parent), false, &mut |_| Ok(())).unwrap();
        let root = std::fs::canonicalize(parent.join(app.id)).unwrap();
        std::fs::create_dir_all(root.join("data/profiles")).unwrap();
        std::fs::write(root.join("data/settings.json"), b"mine").unwrap();
        std::fs::write(root.join("data/profiles/a.json"), b"mine too").unwrap();
        std::fs::write(root.join("lib/plugin-of-mine.dll"), b"plugin").unwrap();
        let second = install(app, &zip("0.13.0"), "0.13.0", Some(&first), &paths, Some(&parent), false, &mut |_| Ok(())).unwrap();
        assert_eq!(std::fs::read(&second.path).unwrap(), b"0.13.0");
        assert_eq!(std::fs::read(root.join("data/settings.json")).unwrap(), b"mine");
        assert_eq!(std::fs::read(root.join("data/profiles/a.json")).unwrap(), b"mine too");
        assert_eq!(std::fs::read(root.join("lib/plugin-of-mine.dll")).unwrap(), b"plugin", "a file of the person in a folder of the program stays");
        assert_eq!(std::fs::read(root.join("lib/runtime.dll")).unwrap(), b"0.13.0");
    }

    #[test]
    fn rejects_missing_executables_and_ambiguous_or_deep_wrappers() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        for names in [
            vec![],
            vec!["package/photocraft-cli.exe"],
            vec!["package/bin/photocraft.exe"],
            vec!["one/photocraft.exe", "two/photocraft.exe"],
            vec!["package/photocraft.exe", "outside.txt"],
            vec!["package/photocraft.exe", "other/runtime.dll"],
        ] {
            let files: Vec<_> = names.iter().map(|name| (*name, b"content".as_slice())).collect();
            let zip = archive(dir.path(), "invalid.zip", &files);
            assert!(install(app, &zip, "0.12.0", None, &paths, None, false, &mut |_| Ok(())).is_err(), "{names:?}");
            assert!(!paths.apps().join(app.id).exists());
        }
    }

    #[test]
    fn wrapped_update_keeps_collision_checks_and_rolls_back_failed_commits() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let old = archive(dir.path(), "old.zip", &[("photocraft.exe", b"old"), ("lib.dll", b"library")]);
        let record = install(app, &old, "0.11.0", None, &paths, None, false, &mut |_| Ok(())).unwrap();
        let personal = paths.apps().join("photocraft/settings.json");
        std::fs::write(&personal, b"keep").unwrap();
        let collision = archive(dir.path(), "collision.zip", &[("package/photocraft.exe", b"new"), ("package/settings.json", b"overwrite")]);
        let error = install(app, &collision, "0.12.0", Some(&record), &paths, None, false, &mut |_| Ok(())).unwrap_err();
        assert_eq!(error, "The installation would overwrite an unrecorded file.");
        let next = archive(dir.path(), "next.zip", &[("package/photocraft.exe", b"new"), ("package/new.dll", b"new")]);
        let error = install(app, &next, "0.12.0", Some(&record), &paths, None, false, &mut |_| Err("manifest disk full".into())).unwrap_err();
        assert_eq!(error, "manifest disk full");
        assert_eq!(std::fs::read(record.path).unwrap(), b"old");
        assert_eq!(std::fs::read(paths.apps().join("photocraft/lib.dll")).unwrap(), b"library");
        assert!(!paths.apps().join("photocraft/new.dll").exists());
        assert_eq!(std::fs::read(personal).unwrap(), b"keep");
    }

    #[cfg(unix)]
    #[test]
    fn host_symlinks_are_allowed_but_owned_links_are_rejected() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().unwrap();
        let host = dir.path().join("var-home");
        std::fs::create_dir(&host).unwrap();
        let home = dir.path().join("home");
        symlink(&host, &home).unwrap();
        let root = home.join("photocraft");
        assert!(validate_directory(&root).is_ok());
        assert!(validate_owned_directory(&root, &root).is_ok());

        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(&home);
        let zip = archive(dir.path(), "app.zip", &[("photocraft.exe", b"program"), ("lib/runtime.dll", b"library")]);
        let record = install(app, &zip, "0.5.0", None, &paths, Some(&home), false, &mut |_| Ok(())).unwrap();
        assert_eq!(std::fs::read(&record.path).unwrap(), b"program");

        std::fs::remove_file(root.join("lib/runtime.dll")).unwrap();
        std::fs::remove_dir(root.join("lib")).unwrap();
        symlink(&host, root.join("lib")).unwrap();
        assert!(validate_owned_directory(&root, &root.join("lib/nested")).is_err());
        assert!(remove(app, &record).is_err());
        assert!(install(app, &zip, "0.6.0", Some(&record), &paths, None, false, &mut |_| Ok(())).is_err());
        assert_eq!(std::fs::read(&record.path).unwrap(), b"program");

        let linked_root = home.join("linked-app");
        symlink(&root, &linked_root).unwrap();
        assert!(validate_owned_directory(&linked_root, &linked_root).is_err());
        assert!(validate_owned_directory(&root, &home).is_err());
        let dangling = home.join("dangling");
        symlink(home.join("missing"), &dangling).unwrap();
        assert!(validate_directory(&dangling.join("nested")).is_err());
    }

    #[cfg(windows)]
    fn junction(link: &Path, target: &Path) {
        let status = std::process::Command::new("cmd.exe").args(["/D", "/C", "mklink", "/J"]).arg(link).arg(target).status().unwrap();
        assert!(status.success());
    }

    #[cfg(windows)]
    #[test]
    fn stale_junction_record_cannot_remove_files_after_retargeting() {
        let dir = tempfile::tempdir().unwrap();
        let first = dir.path().join("first");
        let second = dir.path().join("second");
        let link = dir.path().join("Apps junction");
        std::fs::create_dir(&first).unwrap();
        std::fs::create_dir(&second).unwrap();
        junction(&link, &first);
        let alias_root = link.join("photocraft");
        std::fs::create_dir(&alias_root).unwrap();
        std::fs::write(alias_root.join("photocraft.exe"), b"old program").unwrap();
        let record = Record {
            version: "0.5.0".into(),
            kind: PackageKind::PortableZip,
            path: alias_root.join("photocraft.exe"),
            installed_at: 0,
            files: vec![alias_root.join("photocraft.exe")],
            needs_root: false,
            dirs: Vec::new(),
        };
        std::process::Command::new("cmd.exe").args(["/C", "rmdir"]).arg(&link).status().unwrap();
        junction(&link, &second);
        let foreign_root = link.join("photocraft");
        std::fs::create_dir(&foreign_root).unwrap();
        std::fs::write(foreign_root.join("photocraft.exe"), b"foreign program").unwrap();
        assert!(remove(CraftApp::by_id("photocraft").unwrap(), &record).is_err());
        assert_eq!(std::fs::read(foreign_root.join("photocraft.exe")).unwrap(), b"foreign program");
    }

    #[test]
    fn upgrade_downgrade_and_uninstall_preserve_personal_files_and_location() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let parent = dir.path().join("My Tools");
        let first = archive(dir.path(), "first.zip", &[("photocraft.exe", b"first"), ("obsolete.dll", b"old")]);
        let mut record = install(app, &first, "0.5.0", None, &paths, Some(&parent), false, &mut |_| Ok(())).unwrap();
        let personal = parent.join("photocraft").join("settings.json");
        std::fs::write(&personal, b"personal").unwrap();
        for (version, exe) in [("0.6.0", b"new".as_slice()), ("0.4.0", b"older".as_slice())] {
            let executable = if version == "0.4.0" { "PhotoCraft.exe" } else { "photocraft.exe" };
            let package = archive(dir.path(), "next.zip", &[(executable, exe), ("lib/runtime.dll", b"dll")]);
            record = install(app, &package, version, Some(&record), &paths, Some(&dir.path().join("Ignored")), false, &mut |_| Ok(())).unwrap();
            assert_eq!(std::fs::read(&record.path).unwrap(), exe);
            assert_eq!(record.path.parent().unwrap(), std::fs::canonicalize(personal.parent().unwrap()).unwrap());
            assert!(!parent.join("photocraft/obsolete.dll").exists());
            assert_eq!(std::fs::read(&personal).unwrap(), b"personal");
            let mut manifest = crate::manifest::Manifest::default();
            manifest.apps.insert(app.id.into(), record.clone());
            manifest.save(&paths.manifest()).unwrap();
            let restored = crate::manifest::Manifest::load(&paths.manifest());
            let detected = crate::detect::detect(app, &restored, &crate::detect::Snapshot::take()).unwrap();
            assert_eq!(detected.version, artcraft_launcher_core::version::parse(version));
            assert_eq!(detected.location, record.path.to_string_lossy());
        }
        remove(app, &record).unwrap();
        assert!(!record.path.exists());
        assert_eq!(std::fs::read(personal).unwrap(), b"personal");
    }

    #[test]
    fn a_failed_manifest_commit_restores_the_previous_program() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let old = archive(dir.path(), "old.zip", &[("photocraft.exe", b"old"), ("lib.dll", b"library")]);
        let record = install(app, &old, "0.5.0", None, &paths, None, false, &mut |_| Ok(())).unwrap();
        let next = archive(dir.path(), "next.zip", &[("photocraft.exe", b"new"), ("new.dll", b"new")]);
        let result = install(app, &next, "0.6.0", Some(&record), &paths, None, false, &mut |_| Err("manifest disk full".into()));
        assert_eq!(result.unwrap_err(), "manifest disk full");
        assert_eq!(std::fs::read(record.path).unwrap(), b"old");
        assert_eq!(std::fs::read(paths.apps().join("photocraft/lib.dll")).unwrap(), b"library");
        assert!(!paths.apps().join("photocraft/new.dll").exists());
    }

    #[test]
    fn collision_is_rejected_before_replacing_any_old_file() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let old = archive(dir.path(), "old.zip", &[("photocraft.exe", b"old")]);
        let record = install(app, &old, "0.5.0", None, &paths, None, false, &mut |_| Ok(())).unwrap();
        let personal = paths.apps().join("photocraft/settings.json");
        std::fs::write(&personal, b"keep").unwrap();
        let next = archive(dir.path(), "next.zip", &[("photocraft.exe", b"new"), ("settings.json", b"overwrite")]);
        assert!(install(app, &next, "0.6.0", Some(&record), &paths, None, false, &mut |_| Ok(())).is_err());
        assert_eq!(std::fs::read(record.path).unwrap(), b"old");
        assert_eq!(std::fs::read(personal).unwrap(), b"keep");
    }

    #[test]
    fn a_new_install_writes_over_unrecorded_files_only_when_asked_to() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let folder = paths.apps().join("photocraft");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("photocraft.exe"), b"theirs").unwrap();
        std::fs::write(folder.join("notes.txt"), b"keep").unwrap();
        let zip = archive(dir.path(), "new.zip", &[("photocraft.exe", b"new")]);
        assert!(install(app, &zip, "0.5.0", None, &paths, None, false, &mut |_| Ok(())).is_err());
        assert_eq!(std::fs::read(folder.join("photocraft.exe")).unwrap(), b"theirs");
        install(app, &zip, "0.5.0", None, &paths, None, true, &mut |_| Ok(())).unwrap();
        assert_eq!(std::fs::read(folder.join("photocraft.exe")).unwrap(), b"new");
        assert_eq!(std::fs::read(folder.join("notes.txt")).unwrap(), b"keep");
    }

    #[test]
    fn installs_official_single_directory_portable_zip() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let zip = archive(
            dir.path(),
            "release.zip",
            &[
                ("photocraft-0.6.1-windows-x64-portable/photocraft.exe", b"program"),
                ("photocraft-0.6.1-windows-x64-portable/portable.txt", b""),
                ("photocraft-0.6.1-windows-x64-portable/lib/runtime.dll", b"library"),
            ],
        );
        let record = install(app, &zip, "0.6.1", None, &paths, None, false, &mut |_| Ok(())).unwrap();
        assert_eq!(record.path.file_name().unwrap(), "photocraft.exe");
        assert_eq!(record.path.parent().unwrap().file_name().unwrap(), "photocraft");
        assert_eq!(std::fs::read(&record.path).unwrap(), b"program");
        assert_eq!(std::fs::read(paths.apps().join("photocraft/lib/runtime.dll")).unwrap(), b"library");
        assert_eq!(record.files.len(), 3);
        remove(app, &record).unwrap();
        assert!(!record.path.exists());
    }

    #[test]
    fn rejects_mixed_root_and_multiple_directory_archives() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        for (name, entries) in [
            ("mixed.zip", vec![("package/photocraft.exe", b"program".as_slice()), ("another/readme.txt", b"other".as_slice())]),
            ("nested.zip", vec![("wrapper/inner/photocraft.exe", b"program".as_slice())]),
        ] {
            let zip = archive(dir.path(), name, &entries);
            assert!(install(app, &zip, "0.6.1", None, &paths, None, false, &mut |_| Ok(())).is_err(), "{name}");
            assert!(!paths.apps().join("photocraft/photocraft.exe").exists());
        }
    }

    #[test]
    fn rejects_traversal_and_case_collisions() {
        let dir = tempfile::tempdir().unwrap();
        for (name, files) in [
            ("traversal.zip", vec![("../escape.exe", b"bad".as_slice())]),
            ("colon.zip", vec![("data:stream", b"bad".as_slice())]),
            ("duplicate.zip", vec![("PhotoCraft.exe", b"one".as_slice()), ("photocraft.exe", b"two".as_slice())]),
        ] {
            let zip = archive(dir.path(), name, &files);
            let output = dir.path().join(name.replace('.', "-"));
            std::fs::create_dir(&output).unwrap();
            assert!(extract(&zip, &output).is_err(), "{name}");
        }
        assert!(!dir.path().join("escape.exe").exists());
        assert!(validate_directory(Path::new("relative/folder")).is_err());
        assert!(validate_directory(&dir.path().join("../escape")).is_err());
    }

    /// Every folder under `root` (not `root` itself), as paths relative to it.
    fn folders(root: &Path) -> Vec<String> {
        fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
            // A folder that is not there holds nothing.
            let Ok(entries) = std::fs::read_dir(dir) else { return };
            for entry in entries {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    out.push(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"));
                    walk(&path, root, out);
                }
            }
        }
        let mut out = Vec::new();
        walk(root, root, &mut out);
        out.sort();
        out
    }

    /// Material Maker's report (#354): 1.7 has `doc/_sources`, 1.8 does not, and after the
    /// update and the removal the two empty folders were all that was left of the app.
    #[test]
    fn an_update_and_a_removal_leave_no_empty_folder_of_ours() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let parent = dir.path().join("My Tools");
        let old = archive(
            dir.path(),
            "old.zip",
            &[("photocraft.exe", b"1.7"), ("doc/index.html", b"page"), ("doc/_sources/index.txt", b"source"), ("lib/runtime.dll", b"dll")],
        );
        let record = install(app, &old, "1.7.0", None, &paths, Some(&parent), false, &mut |_| Ok(())).unwrap();
        let root = parent.join("photocraft");
        let new = archive(dir.path(), "new.zip", &[("photocraft.exe", b"1.8"), ("lib/runtime.dll", b"dll")]);
        let record = install(app, &new, "1.8.0", Some(&record), &paths, None, false, &mut |_| Ok(())).unwrap();
        assert_eq!(folders(&root), ["lib"], "the update must take away the folders the old version alone used");
        remove(app, &record).unwrap();
        assert!(!root.exists(), "nothing of the app is left: {:?}", folders(&root));
    }

    /// A folder that holds a file the launcher did not write stays, and so does what is above it.
    #[test]
    fn a_folder_with_a_file_that_is_not_ours_survives_the_update_and_the_removal() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let parent = dir.path().join("My Tools");
        let old = archive(dir.path(), "old.zip", &[("photocraft.exe", b"1"), ("plugins/extra/a.dll", b"dll"), ("lib/runtime.dll", b"dll")]);
        let record = install(app, &old, "1.0.0", None, &paths, Some(&parent), false, &mut |_| Ok(())).unwrap();
        let root = parent.join("photocraft");
        std::fs::write(root.join("plugins/extra/mine.txt"), b"personal").unwrap();
        let new = archive(dir.path(), "new.zip", &[("photocraft.exe", b"2"), ("lib/runtime.dll", b"dll")]);
        let record = install(app, &new, "2.0.0", Some(&record), &paths, None, false, &mut |_| Ok(())).unwrap();
        assert_eq!(std::fs::read(root.join("plugins/extra/mine.txt")).unwrap(), b"personal");
        remove(app, &record).unwrap();
        assert_eq!(std::fs::read(root.join("plugins/extra/mine.txt")).unwrap(), b"personal");
        assert_eq!(folders(&root), ["plugins", "plugins/extra"], "only the folders of the user remain");
    }

    /// A folder the user made before the install is theirs: the removal takes its files, not it.
    #[test]
    fn a_folder_that_existed_before_the_install_is_not_removed() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let parent = dir.path().join("My Tools");
        let root = parent.join("photocraft");
        std::fs::create_dir_all(root.join("lib")).unwrap();
        let zip = archive(dir.path(), "app.zip", &[("photocraft.exe", b"1"), ("lib/runtime.dll", b"dll"), ("data/table.bin", b"x")]);
        let record = install(app, &zip, "1.0.0", None, &paths, Some(&parent), false, &mut |_| Ok(())).unwrap();
        remove(app, &record).unwrap();
        assert_eq!(folders(&root), ["lib"], "`lib` was the user's before the install");
    }

    /// A record from before folders were recorded names none, so none is taken away (Codex 1).
    #[test]
    fn an_older_record_without_folders_removes_no_folder() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let zip = archive(dir.path(), "app.zip", &[("photocraft.exe", b"1"), ("lib/deep/runtime.dll", b"dll")]);
        let mut record = install(app, &zip, "1.0.0", None, &paths, Some(&dir.path().join("Tools")), false, &mut |_| Ok(())).unwrap();
        record.dirs.clear();
        remove(app, &record).unwrap();
        assert!(record.files.iter().all(|file| !file.exists()));
        assert_eq!(folders(&dir.path().join("Tools/photocraft")), ["lib", "lib/deep"], "no folder is the launcher's by this record");
    }

    /// An install that made no folder (all of them were the user's) records none, so the removal
    /// takes the files and nothing else (Codex 1).
    #[test]
    fn an_install_into_folders_that_were_there_records_and_removes_none() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let parent = dir.path().join("My Tools");
        let root = parent.join("photocraft");
        std::fs::create_dir_all(root.join("lib")).unwrap();
        let zip = archive(dir.path(), "app.zip", &[("photocraft.exe", b"1"), ("lib/runtime.dll", b"dll")]);
        let record = install(app, &zip, "1.0.0", None, &paths, Some(&parent), false, &mut |_| Ok(())).unwrap();
        assert!(record.dirs.is_empty(), "{:?}", record.dirs);
        remove(app, &record).unwrap();
        assert!(root.join("lib").is_dir() && record.files.iter().all(|file| !file.exists()));
    }

    /// The app's own folder is taken away only when the install made it (Codex 2).
    #[test]
    fn a_program_folder_that_was_there_before_the_install_is_not_removed() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let parent = dir.path().join("My Tools");
        std::fs::create_dir_all(parent.join("photocraft")).unwrap();
        let zip = archive(dir.path(), "app.zip", &[("photocraft.exe", b"1")]);
        let record = install(app, &zip, "1.0.0", None, &paths, Some(&parent), false, &mut |_| Ok(())).unwrap();
        let record = install(app, &zip, "1.0.1", Some(&record), &paths, None, true, &mut |_| Ok(())).unwrap();
        remove(app, &record).unwrap();
        assert!(parent.join("photocraft").is_dir(), "the user's empty folder was removed");
    }

    /// A folder swapped for a link after the record was checked is not followed (Codex 3).
    #[cfg(any(unix, windows))]
    #[test]
    fn a_link_in_the_place_of_a_folder_is_never_followed_by_the_removal() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("program");
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(root.join("real")).unwrap();
        std::fs::create_dir_all(outside.join("inner")).unwrap();
        let link = root.join("lib");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        #[cfg(windows)]
        junction(&link, &outside);
        let left = remove_empty_folders(&root, [PathBuf::from("lib/inner"), PathBuf::from("lib"), PathBuf::from("real")]);
        assert!(outside.join("inner").is_dir(), "the removal went through a link");
        assert!(linked(&std::fs::symlink_metadata(link).unwrap()), "the link itself is not the launcher's folder");
        assert!(!root.join("real").exists(), "a real empty folder still goes");
        assert!(left.contains(&PathBuf::from("lib/inner")));
    }

    /// A folder someone else makes between two levels is theirs, not the launcher's (Codex 4).
    #[test]
    fn a_folder_made_by_someone_else_between_two_levels_is_not_recorded() {
        let dir = tempfile::tempdir().unwrap();
        let mut made = Vec::new();
        let mut other = |path: &Path| {
            if path.ends_with("lib/deep") {
                std::fs::create_dir(path).unwrap();
            }
        };
        make_folders_with(dir.path(), Path::new("lib/deep/runtime.dll"), &mut made, &mut other).unwrap();
        assert_eq!(made, [PathBuf::from("lib")], "`lib/deep` appeared under the launcher's feet: it is not its own");
        assert!(dir.path().join("lib/deep").is_dir());
    }

    /// Only a folder this call made is recorded as made; a folder that was there is not (Codex 4).
    #[test]
    fn a_folder_that_was_there_is_not_recorded_as_made() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("lib")).unwrap();
        let mut made = Vec::new();
        make_folders(dir.path(), Path::new("lib/deep/runtime.dll"), &mut made).unwrap();
        assert_eq!(made, [PathBuf::from("lib/deep")]);
        std::fs::write(dir.path().join("plain"), b"a file").unwrap();
        assert!(make_folders(dir.path(), Path::new("plain/x.dll"), &mut made).is_err(), "a file where a folder belongs is refused");
    }

    /// A level swapped for a link after the checks and before the removal is not followed (Codex 3).
    #[cfg(unix)]
    #[test]
    fn a_level_swapped_for_a_link_at_the_last_moment_is_not_followed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("program");
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(root.join("lib/inner")).unwrap();
        std::fs::create_dir_all(outside.join("inner")).unwrap();
        let mut swapped = false;
        let mut swap = |path: &Path| {
            if path.ends_with("lib") && !swapped {
                swapped = true;
                std::fs::remove_dir(root.join("lib/inner")).unwrap();
                std::fs::remove_dir(root.join("lib")).unwrap();
                std::os::unix::fs::symlink(&outside, root.join("lib")).unwrap();
            }
        };
        remove_empty_folders_with(&root, [PathBuf::from("lib/inner")], &mut swap);
        assert!(swapped);
        assert!(outside.join("inner").is_dir(), "the removal followed the link out of the program folder");
    }

    /// The folder the descriptor already holds is the one emptied, whatever now has its name.
    #[cfg(unix)]
    #[test]
    fn a_folder_renamed_away_while_held_does_not_take_its_replacement_with_it() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("program");
        std::fs::create_dir_all(root.join("lib/inner")).unwrap();
        let mut moved = false;
        let mut swap = |path: &Path| {
            if path.ends_with("lib/inner") && !moved {
                moved = true;
                // `lib` is already open: a new `lib` (with its own `inner`) takes its name.
                std::fs::rename(root.join("lib"), root.join("lib-old")).unwrap();
                std::fs::create_dir_all(root.join("lib/inner")).unwrap();
            }
        };
        remove_empty_folders_with(&root, [PathBuf::from("lib/inner")], &mut swap);
        assert!(root.join("lib/inner").is_dir(), "the replacement was removed by name");
        assert!(!root.join("lib-old/inner").exists(), "the folder that was held is the one emptied");
    }

    /// A failed commit takes away the folders this install made, not only the files in them.
    #[test]
    fn a_failed_install_leaves_no_folder_it_made() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let parent = dir.path().join("My Tools");
        let zip = archive(dir.path(), "app.zip", &[("photocraft.exe", b"1"), ("lib/deep/runtime.dll", b"dll")]);
        assert!(install(app, &zip, "1.0.0", None, &paths, Some(&parent), false, &mut |_| Err("refused".into())).is_err());
        assert!(!parent.join("photocraft").exists(), "{:?}", folders(&parent));
    }

    /// Live proof for #354 with the real app: `SHIFT_MM_OLD` and `SHIFT_MM_NEW` name the official
    /// Material Maker 1.7 and 1.8 portable ZIPs; `cargo test -p artcraft-launcher-native --lib
    /// material_maker_cycle -- --ignored --nocapture` prints the folders before and after each step.
    #[test]
    #[ignore = "live proof: needs the two official ZIPs named by SHIFT_MM_OLD and SHIFT_MM_NEW"]
    fn material_maker_cycle_leaves_no_folder() {
        let zip = |name: &str, digest: &str| {
            let path = PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("{name} is not set")));
            assert_eq!(crate::http::sha256_file(&path).unwrap(), digest, "{name} is not the official ZIP");
            path
        };
        let old = zip("SHIFT_MM_OLD", "deb4416bc939861d48097a866a8b2bf0363c29ff64874f2e04478658ff900808");
        let new = zip("SHIFT_MM_NEW", "4dc604a09b8f2143f429aaba42e0829a83137c4e8b0d91b79d610c542c5ee9ff");
        let app = CraftApp::by_id("material-maker").unwrap();
        let profile = tempfile::tempdir().unwrap();
        let paths = Paths::under(profile.path());
        let personal = profile.path().join("synthetic-user-data.txt");
        std::fs::write(&personal, b"synthetic").unwrap();
        let show = |step: &str| {
            let list = folders(&paths.apps());
            println!("--- {step}: {} folders under apps/", list.len());
            list.iter().for_each(|line| println!("    {line}"));
        };
        show("before the install");
        let record = install(app, &old, "1.7.0", None, &paths, None, false, &mut |_| Ok(())).unwrap();
        show("Material Maker 1.7.0 installed");
        let record = install(app, &new, "1.8.0", Some(&record), &paths, None, false, &mut |_| Ok(())).unwrap();
        show("updated to 1.8.0");
        remove(app, &record).unwrap();
        show("after the removal");
        println!(
            "REPORT removed {} ({}) {}: {} files and {} folders recorded, {} files left",
            app.name,
            app.id,
            record.version,
            record.files.len(),
            record.dirs.len(),
            record.files.iter().filter(|f| f.exists()).count()
        );
        println!("EXE_PRESENT={}", record.path.exists());
        println!("SYNTHETIC_DATA_UNCHANGED={}", std::fs::read(&personal).unwrap() == b"synthetic");
        assert!(folders(&paths.apps()).is_empty());
        assert!(record.files.iter().all(|f| !f.exists()));
    }
}
