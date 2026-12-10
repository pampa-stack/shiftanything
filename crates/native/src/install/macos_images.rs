//! Disk images the launcher opens. They are mounted inside one folder of the current user's, where
//! a note of each is written before it is mounted, and a file lock every launcher instance shares.
//! At start-up only a noted image that still is what was noted is closed (#456), and none while an
//! install anywhere has one open. The folder is on the system volume, not in the launcher's cache:
//! a portable cache may be shared, and a note there could be written by someone else.

use std::fs::{File, Metadata};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::macos::{DISK_IMAGES, is_mounted};
use crate::process;

const HDIUTIL: &str = "/usr/bin/hdiutil";
const LOCK: &str = "lock";
const MOUNT_PREFIX: &str = "shiftanything-dmg-";
const MAX_NOTE: u64 = 8192;

#[derive(Serialize, Deserialize)]
struct Note {
    mount: PathBuf,
    /// The mounted volume's device number; `None` while it is being mounted.
    device: Option<u64>,
    image: PathBuf,
    sha256: String,
}

fn current_user() -> u32 {
    rustix::process::getuid().as_raw()
}

/// The current user's folder for mounted images.
pub(super) fn mounts_folder() -> PathBuf {
    PathBuf::from(format!("/private/tmp/shiftanything-mounts-{}", current_user()))
}

/// Owned by `user` and writable by nobody else.
fn trusted(found: &Metadata, user: u32) -> bool {
    found.uid() == user && found.mode() & 0o022 == 0
}

/// Whether macOS gives `path` rights beyond its mode (an access control list): `ls -e` prints
/// one more line per entry. Not being able to look counts as having one.
fn has_acl(path: &Path) -> bool {
    let Some(path) = path.to_str() else { return true };
    process::run("/bin/ls", &["-lde", path], Duration::from_secs(30)).map_or(true, |listed| listed.lines().count() != 1)
}

/// Creates the folder if needed and refuses one that is a link or that others can write.
fn private_folder(folder: &Path) -> Result<(), String> {
    let refused = |why: String| format!("couldn't use the folder for disk images {} ({why})", folder.display());
    match std::fs::DirBuilder::new().mode(0o700).create(folder) {
        Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => return Err(refused(error.to_string())),
        _ => {}
    }
    let found = std::fs::symlink_metadata(folder).map_err(|e| refused(e.to_string()))?;
    if found.is_dir() && trusted(&found, current_user()) && !has_acl(folder) { Ok(()) } else { Err(refused("it isn't private to you".into())) }
}

/// Opens a file of the folder, never through a link.
fn open_own(path: &Path, options: &mut std::fs::OpenOptions) -> std::io::Result<File> {
    options.mode(0o600).custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed()).open(path)
}

fn lock_file(folder: &Path) -> Result<File, String> {
    private_folder(folder)?;
    open_own(&folder.join(LOCK), File::options().create(true).truncate(false).write(true))
        .map_err(|e| format!("couldn't open the disk image lock ({e})"))
}

/// A note the launcher can believe: a plain file of `user`'s with one name, writable by nobody
/// else, naming a mount folder directly inside `folder`.
fn read_note(file: &Path, folder: &Path, user: u32) -> Option<Note> {
    let mut open = open_own(file, File::options().read(true)).ok()?;
    let found = open.metadata().ok()?;
    if !found.is_file() || !trusted(&found, user) || found.nlink() != 1 || found.len() > MAX_NOTE || has_acl(file) {
        return None;
    }
    let mut bytes = Vec::new();
    (&mut open).take(MAX_NOTE).read_to_end(&mut bytes).ok()?;
    let note: Note = serde_json::from_slice(&bytes).ok()?;
    let inside = note.mount.parent() == Some(folder)
        && note.mount.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with(MOUNT_PREFIX))
        && std::fs::symlink_metadata(&note.mount).map_or(true, |m| m.is_dir());
    inside.then_some(note)
}

/// Replaces the note by a new private file: a link in its place is replaced, not written through.
fn write_note(folder: &Path, note: &Note) -> Result<(), String> {
    let failed = |why: String| format!("couldn't note the disk image ({why})");
    let mut new = tempfile::NamedTempFile::new_in(folder).map_err(|e| failed(e.to_string()))?;
    new.write_all(&serde_json::to_vec(note).map_err(|e| failed(e.to_string()))?).map_err(|e| failed(e.to_string()))?;
    new.persist(note.mount.with_extension("json")).map_err(|e| failed(e.error.to_string()))?;
    Ok(())
}

/// A mount folder with its note, held from before the image is mounted until after it is closed.
pub(super) struct Opened {
    _shared: File,
    folder: PathBuf,
    note: Note,
}

impl Opened {
    /// Waits for a start-up clean-up in progress and keeps any other from starting; makes the
    /// mount folder and notes that `image` is being mounted there.
    pub(super) fn new(folder: &Path, image: &Path) -> Result<Self, String> {
        let shared = lock_file(folder)?;
        shared.lock_shared().map_err(|e| format!("couldn't lock the disk images ({e})"))?;
        let image = image.canonicalize().map_err(|e| e.to_string())?;
        let sha256 = sha256_of(&image)?;
        let mount = tempfile::Builder::new()
            .prefix(MOUNT_PREFIX)
            .tempdir_in(folder)
            .map_err(|e| format!("couldn't create a folder to open the disk image in ({e})"))?;
        let note = Note { mount: mount.path().to_path_buf(), device: None, image, sha256 };
        write_note(folder, &note)?;
        // Kept: it is removed on drop, once nothing is mounted on it.
        let _ = mount.keep();
        Ok(Self { _shared: shared, folder: folder.to_path_buf(), note })
    }

    pub(super) fn mount(&self) -> &Path {
        &self.note.mount
    }

    /// Completes the note once the image is mounted.
    pub(super) fn mounted(&mut self) -> Result<(), String> {
        self.note.device = Some(std::fs::metadata(&self.note.mount).map_err(|e| e.to_string())?.dev());
        write_note(&self.folder, &self.note)
    }
}

impl Drop for Opened {
    /// Folder and note go only when the volume is surely gone; otherwise the next start tries.
    fn drop(&mut self) {
        if matches!(is_mounted(&self.note.mount), Ok(false)) {
            let _ = std::fs::remove_dir(&self.note.mount);
            let _ = std::fs::remove_file(self.note.mount.with_extension("json"));
        }
    }
}

pub(super) fn sha256_of(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("couldn't read the download ({e})"))?;
    let mut hash = Sha256::new();
    let mut block = vec![0; 1 << 16];
    loop {
        match file.read(&mut block).map_err(|e| format!("couldn't read the download ({e})"))? {
            0 => return Ok(format!("{:x}", hash.finalize())),
            read => hash.update(block.get(..read).unwrap_or_default()),
        }
    }
}

/// Whether the volume at the noted folder is still the noted one: macOS says it comes from the
/// same image file, whose bytes are unchanged, on the same device when that was noted. A missing
/// file proves nothing.
fn still_the_noted_one(note: &Note, info: &plist::Value) -> bool {
    let text = |dict: &plist::Dictionary, key: &str| dict.get(key).and_then(plist::Value::as_string).map(PathBuf::from);
    let list = |dict: &plist::Dictionary, key: &str| dict.get(key).and_then(plist::Value::as_array).cloned().unwrap_or_default();
    let Some(info) = info.as_dictionary() else { return false };
    let mounted_from_it = list(info, "images").iter().filter_map(plist::Value::as_dictionary).any(|image| {
        // macOS reports the path as it was given (`/var/…`); the note holds the resolved one.
        text(image, "image-path").and_then(|path| path.canonicalize().ok()).as_ref() == Some(&note.image)
            && list(image, "system-entities")
                .iter()
                .filter_map(plist::Value::as_dictionary)
                .any(|entity| text(entity, "mount-point").as_ref() == Some(&note.mount))
    });
    mounted_from_it
        && note.device.is_none_or(|device| std::fs::metadata(&note.mount).is_ok_and(|m| m.dev() == device))
        && sha256_of(&note.image).is_ok_and(|sha| sha == note.sha256)
}

/// Closes the noted images an earlier run left open in `folder`. Never by force: one in use stays.
pub(crate) fn close_left_open_in(folder: &Path) {
    if !folder.exists() {
        return;
    }
    // Somebody is installing: their images are in use. Another start will clean up.
    let Ok(exclusive) = lock_file(folder) else { return };
    if exclusive.try_lock().is_err() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    let user = current_user();
    let notes: Vec<Note> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .filter_map(|path| read_note(&path, folder, user))
        .collect();
    if notes.is_empty() {
        return;
    }
    let _one_at_a_time = DISK_IMAGES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Ok(info) = process::run(HDIUTIL, &["info", "-plist"], Duration::from_secs(60)) else { return };
    let Ok(info) = plist::Value::from_reader_xml(info.as_bytes()) else { return };
    for note in notes {
        let gone = matches!(note.mount.try_exists(), Ok(false)) || matches!(is_mounted(&note.mount), Ok(false));
        if !gone {
            if !still_the_noted_one(&note, &info) {
                log::warn!("left the volume at {} alone: it isn't the disk image noted there", note.mount.display());
                continue;
            }
            let Some(path) = note.mount.to_str() else { continue };
            if let Err(reason) = process::run(HDIUTIL, &["detach", path, "-quiet"], Duration::from_secs(60)) {
                log::warn!("a disk image left open at {path} couldn't be closed: {reason}");
                continue;
            }
            log::info!("closed a disk image left open at {path}");
        }
        let _ = std::fs::remove_dir(&note.mount);
        let _ = std::fs::remove_file(note.mount.with_extension("json"));
    }
}

/// [`close_left_open_in`] the current user's folder.
pub(crate) fn close_images_left_open() {
    close_left_open_in(&mounts_folder());
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    fn hdiutil(args: &[&str]) {
        process::run(HDIUTIL, args, Duration::from_secs(120)).unwrap();
    }

    fn image(root: &Path, name: &str) -> PathBuf {
        let source = root.join(format!("{name}-source"));
        std::fs::create_dir(&source).unwrap();
        std::fs::write(source.join("file"), name).unwrap();
        let image = root.join(format!("{name}.dmg"));
        let _one_at_a_time = DISK_IMAGES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        hdiutil(&["create", "-quiet", "-fs", "HFS+", "-format", "UDZO", "-srcfolder", source.to_str().unwrap(), image.to_str().unwrap()]);
        image
    }

    fn attach(image: &Path, mount: &Path) {
        let _one_at_a_time = DISK_IMAGES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        hdiutil(&["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint", mount.to_str().unwrap(), image.to_str().unwrap()]);
    }

    /// Our own images in our own folder; whatever is still mounted is closed on drop.
    struct Bench {
        root: tempfile::TempDir,
        folder: PathBuf,
        mounts: Vec<PathBuf>,
    }

    impl Bench {
        fn new() -> Self {
            let root = tempfile::Builder::new().prefix("shiftanything-test-").tempdir_in("/private/tmp").unwrap();
            let folder = root.path().join("mounts");
            Self { root, folder, mounts: Vec::new() }
        }

        /// A noted image mounted by a launcher that was then killed: the note and volume stay.
        fn left_open(&mut self, name: &str, completed: bool) -> PathBuf {
            let image = image(self.root.path(), name);
            let mut opened = Opened::new(&self.folder, &image).unwrap();
            let mount = opened.mount().to_path_buf();
            attach(&image, &mount);
            self.mounts.push(mount.clone());
            if completed {
                opened.mounted().unwrap();
            }
            // Only the lock goes with the process.
            opened._shared.unlock().unwrap();
            std::mem::forget(opened);
            mount
        }

        fn mounted(mount: &Path) -> bool {
            is_mounted(mount).unwrap_or(false)
        }
    }

    impl Drop for Bench {
        fn drop(&mut self) {
            for mount in &self.mounts {
                if Self::mounted(mount) {
                    let _ = super::super::macos::close_image(mount);
                }
            }
        }
    }

    #[test]
    fn start_up_closes_a_noted_image_even_if_killed_while_mounting_it() {
        for completed in [true, false] {
            let mut bench = Bench::new();
            let ours = bench.left_open("ours", completed);
            // Mounted inside the folder by someone else, without a note.
            let other = bench.folder.join("shiftanything-dmg-other");
            std::fs::create_dir(&other).unwrap();
            attach(&image(bench.root.path(), "other"), &other);
            bench.mounts.push(other.clone());
            close_left_open_in(&bench.folder);
            assert!(!Bench::mounted(&ours), "completed {completed}");
            assert!(Bench::mounted(&other));
            assert!(!ours.exists() && !ours.with_extension("json").exists());
        }
    }

    #[test]
    fn a_forged_or_changed_note_closes_nothing() {
        let mut bench = Bench::new();
        let mount = bench.left_open("kept", true);
        let file = mount.with_extension("json");
        let good = std::fs::read(&file).unwrap();
        let check = |bench: &Bench, what: &str| {
            close_left_open_in(&bench.folder);
            assert!(Bench::mounted(&mount), "{what}");
        };

        // Others can write it.
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o666)).unwrap();
        check(&bench, "writable by others");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
        // Someone else's: the same file read for another user.
        assert!(read_note(&file, &bench.folder, current_user() + 1).is_none());
        assert!(read_note(&file, &bench.folder, current_user()).is_some());
        // A link, symbolic or hard, to a file written elsewhere.
        let elsewhere = bench.root.path().join("planted.json");
        std::fs::write(&elsewhere, &good).unwrap();
        std::fs::set_permissions(&elsewhere, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::fs::remove_file(&file).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &file).unwrap();
        check(&bench, "symbolic link");
        std::fs::remove_file(&file).unwrap();
        std::fs::hard_link(&elsewhere, &file).unwrap();
        check(&bench, "hard link");
        std::fs::remove_file(&file).unwrap();
        // Other contents than what is mounted.
        for wrong in ["device", "sha256", "image"] {
            let mut note: serde_json::Value = serde_json::from_slice(&good).unwrap();
            note[wrong] = if wrong == "device" { 1.into() } else { "/elsewhere".into() };
            std::fs::write(&file, serde_json::to_vec(&note).unwrap()).unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
            check(&bench, wrong);
        }
        // Not a note at all.
        std::fs::write(&file, b"{not a note").unwrap();
        check(&bench, "malformed");
        // Rights given beyond the mode, on the note or on its folder.
        std::fs::write(&file, &good).unwrap();
        let acl = |path: &Path, args: &[&str]| {
            process::run("/bin/chmod", &[args, &[path.to_str().unwrap()]].concat(), Duration::from_secs(30)).unwrap();
        };
        for (path, right) in [(file.clone(), "everyone allow write"), (bench.folder.clone(), "everyone allow add_file")] {
            acl(&path, &["+a", right]);
            check(&bench, right);
            acl(&path, &["-N"]);
        }
        // Naming a volume outside the folder, with everything about it true.
        let outside = bench.root.path().join("shiftanything-dmg-outside");
        std::fs::create_dir(&outside).unwrap();
        let own = image(bench.root.path(), "outside");
        attach(&own, &outside);
        bench.mounts.push(outside.clone());
        let note = Note {
            mount: outside.clone(),
            device: Some(std::fs::metadata(&outside).unwrap().dev()),
            image: own.canonicalize().unwrap(),
            sha256: sha256_of(&own).unwrap(),
        };
        std::fs::write(&file, serde_json::to_vec(&note).unwrap()).unwrap();
        close_left_open_in(&bench.folder);
        assert!(Bench::mounted(&outside) && Bench::mounted(&mount));
        // The good note in a folder others can write is not believed either.
        std::fs::write(&file, &good).unwrap();
        std::fs::set_permissions(&bench.folder, std::fs::Permissions::from_mode(0o777)).unwrap();
        check(&bench, "shared folder");
        assert!(Opened::new(&bench.folder, &own).is_err());
        std::fs::set_permissions(&bench.folder, std::fs::Permissions::from_mode(0o700)).unwrap();
        close_left_open_in(&bench.folder);
        assert!(!Bench::mounted(&mount), "the untouched note still works");
    }

    const HOLD: &str = "SHIFTANYTHING_TEST_HOLD_IN";

    /// Run as a second process by the test below: holds the lock as an install does.
    #[test]
    fn hold_the_lock_for_another_process() {
        let Some(root) = std::env::var_os(HOLD).map(PathBuf::from) else { return };
        let image = root.join("held.dmg");
        std::fs::write(&image, "an install in progress").unwrap();
        let _opened = Opened::new(&root.join("mounts"), &image).unwrap();
        std::fs::write(root.join("ready"), "").unwrap();
        for _ in 0..3000 {
            if root.join("release").exists() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    #[test]
    fn an_install_in_another_process_stops_the_clean_up() {
        let mut bench = Bench::new();
        let mount = bench.left_open("waiting", true);
        let mut other = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "install::macos_images::tests::hold_the_lock_for_another_process"])
            .env(HOLD, bench.root.path())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let ready = bench.root.path().join("ready");
        for _ in 0..600 {
            if ready.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(ready.exists(), "the other process never took the lock");
        close_left_open_in(&bench.folder);
        assert!(Bench::mounted(&mount));
        std::fs::write(bench.root.path().join("release"), "").unwrap();
        assert!(other.wait().unwrap().success());
        close_left_open_in(&bench.folder);
        assert!(!Bench::mounted(&mount));
    }

    #[test]
    fn a_half_open_image_is_found_and_an_unreadable_folder_is_not_a_success() {
        let mut bench = Bench::new();
        let mount = bench.left_open("half", false);
        super::super::macos::close_leftover(&mount).unwrap();
        assert!(!Bench::mounted(&mount));
        // An ordinary folder holds no volume; one that can't be looked at might.
        super::super::macos::close_leftover(bench.root.path()).unwrap();
        let error = super::super::macos::close_leftover(&bench.root.path().join("missing")).unwrap_err();
        assert!(error.contains("couldn't check"), "{error}");
    }
}
