//! Disk images the launcher opens: a note of each one, written when it is mounted, and a file
//! lock every launcher instance shares. Only a noted image that still is what was noted is ever
//! closed at start-up (#456), and never while an install anywhere has an image open.

use std::fs::File;
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::macos::{DISK_IMAGES, is_mounted};
use crate::process;

const HDIUTIL: &str = "/usr/bin/hdiutil";
/// Under the launcher's cache.
const LOCK: &str = "disk-images.lock";
const NOTES: &str = "open-images";

#[derive(Serialize, Deserialize)]
struct Note {
    mount: PathBuf,
    /// The mounted volume's device number.
    device: u64,
    image: PathBuf,
    sha256: String,
}

fn lock_file(cache: &Path) -> Result<File, String> {
    std::fs::create_dir_all(cache).map_err(|e| e.to_string())?;
    File::options().create(true).truncate(false).write(true).open(cache.join(LOCK)).map_err(|e| format!("couldn't open the disk image lock ({e})"))
}

/// Held from before an image is mounted until after it is closed.
pub(super) struct Opened {
    _shared: File,
    notes: PathBuf,
    noted: Option<(PathBuf, PathBuf)>,
}

impl Opened {
    /// Waits for a start-up clean-up in progress, then keeps any other from starting.
    pub(super) fn begin(cache: &Path) -> Result<Self, String> {
        let shared = lock_file(cache)?;
        shared.lock_shared().map_err(|e| format!("couldn't lock the disk images ({e})"))?;
        Ok(Self { _shared: shared, notes: cache.join(NOTES), noted: None })
    }

    /// Writes down the image now mounted at `mount`.
    pub(super) fn note(&mut self, mount: &Path, image: &Path) -> Result<(), String> {
        let image = image.canonicalize().map_err(|e| e.to_string())?;
        let note = Note {
            mount: mount.to_path_buf(),
            device: std::fs::metadata(mount).map_err(|e| e.to_string())?.dev(),
            sha256: sha256_of(&image)?,
            image,
        };
        std::fs::create_dir_all(&self.notes).map_err(|e| e.to_string())?;
        let file = self.notes.join(mount.file_name().ok_or("the disk image's folder has no name")?).with_extension("json");
        crate::paths::write_atomic(&file, &serde_json::to_vec(&note).map_err(|e| e.to_string())?)?;
        self.noted = Some((file, mount.to_path_buf()));
        Ok(())
    }
}

impl Drop for Opened {
    /// The note goes only when the volume is surely gone; otherwise the next start tries again.
    fn drop(&mut self) {
        if let Some((file, mount)) = &self.noted
            && matches!(is_mounted(mount), Ok(false))
        {
            let _ = std::fs::remove_file(file);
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

/// Whether the volume at the noted folder is still the noted one: same device, and macOS says it
/// comes from the same image file, whose bytes are unchanged. A missing file proves nothing.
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
        && std::fs::metadata(&note.mount).is_ok_and(|m| m.dev() == note.device)
        && sha256_of(&note.image).is_ok_and(|sha| sha == note.sha256)
}

/// Closes the noted images an earlier run left open. Never by force: one in use stays.
pub(crate) fn close_images_left_open(cache: &Path) {
    let Ok(entries) = std::fs::read_dir(cache.join(NOTES)) else { return };
    let files: Vec<PathBuf> =
        entries.filter_map(|entry| Some(entry.ok()?.path())).filter(|path| path.extension().is_some_and(|e| e == "json")).collect();
    if files.is_empty() {
        return;
    }
    // Somebody is installing: their images are in use. Another start will clean up.
    let Ok(exclusive) = lock_file(cache) else { return };
    if exclusive.try_lock().is_err() {
        return;
    }
    let _one_at_a_time = DISK_IMAGES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let Ok(info) = process::run(HDIUTIL, &["info", "-plist"], Duration::from_secs(60)) else { return };
    let Ok(info) = plist::Value::from_reader_xml(info.as_bytes()) else { return };
    for file in files {
        let Some(note) = std::fs::read(&file).ok().and_then(|bytes| serde_json::from_slice::<Note>(&bytes).ok()) else { continue };
        // Nothing there any more, or something else: the note is of no further use.
        let gone = matches!(note.mount.try_exists(), Ok(false)) || matches!(is_mounted(&note.mount), Ok(false));
        if !gone && !still_the_noted_one(&note, &info) {
            log::warn!("left the volume at {} alone: it isn't the disk image noted there", note.mount.display());
            continue;
        }
        if !gone {
            let Some(path) = note.mount.to_str() else { continue };
            if let Err(reason) = process::run(HDIUTIL, &["detach", path, "-quiet"], Duration::from_secs(60)) {
                log::warn!("a disk image left open at {path} couldn't be closed: {reason}");
                continue;
            }
            log::info!("closed a disk image left open at {path}");
            let _ = std::fs::remove_dir(&note.mount);
        }
        let _ = std::fs::remove_file(&file);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hdiutil(args: &[&str]) {
        process::run(HDIUTIL, args, Duration::from_secs(120)).unwrap();
    }

    /// Our own empty-ish image mounted in a folder like the launcher's; closed on drop.
    struct Volume {
        mount: tempfile::TempDir,
        image: PathBuf,
    }

    impl Volume {
        fn new(root: &Path, name: &str) -> Self {
            let source = root.join(format!("{name}-source"));
            std::fs::create_dir(&source).unwrap();
            std::fs::write(source.join("file"), name).unwrap();
            let image = root.join(format!("{name}.dmg"));
            let mount = tempfile::Builder::new().prefix("shiftanything-dmg-").tempdir_in("/private/tmp").unwrap();
            let _one_at_a_time = DISK_IMAGES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            hdiutil(&["create", "-quiet", "-fs", "HFS+", "-format", "UDZO", "-srcfolder", source.to_str().unwrap(), image.to_str().unwrap()]);
            hdiutil(&["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint", mount.path().to_str().unwrap(), image.to_str().unwrap()]);
            Self { mount, image }
        }

        fn mounted(&self) -> bool {
            is_mounted(self.mount.path()).unwrap_or(false)
        }
    }

    impl Drop for Volume {
        fn drop(&mut self) {
            if self.mounted() {
                let _ = super::super::macos::close_image(self.mount.path());
            }
        }
    }

    #[test]
    fn start_up_closes_only_the_noted_image_and_never_during_an_install() {
        let root = tempfile::tempdir().unwrap();
        let cache = root.path().join("cache");
        let ours = Volume::new(root.path(), "ours");
        let someone_elses = Volume::new(root.path(), "other");
        let mut opened = Opened::begin(&cache).unwrap();
        opened.note(ours.mount.path(), &ours.image).unwrap();
        // An install still holds its lock, here or in another instance.
        close_images_left_open(&cache);
        assert!(ours.mounted());
        // The launcher is killed: the lock goes, the note and the volume stay.
        opened.noted = None;
        drop(opened);
        close_images_left_open(&cache);
        assert!(!ours.mounted());
        // No note, so never touched, though its folder looks like one of the launcher's.
        assert!(someone_elses.mounted());
        assert_eq!(std::fs::read_dir(cache.join(NOTES)).unwrap().count(), 0);
    }

    #[test]
    fn a_volume_that_is_no_longer_what_was_noted_is_left_alone() {
        let root = tempfile::tempdir().unwrap();
        let cache = root.path().join("cache");
        let volume = Volume::new(root.path(), "changed");
        let mut opened = Opened::begin(&cache).unwrap();
        opened.note(volume.mount.path(), &volume.image).unwrap();
        let file = opened.noted.take().unwrap().0;
        drop(opened);
        let good = std::fs::read(&file).unwrap();
        for wrong in ["device", "sha256", "image"] {
            let mut note: serde_json::Value = serde_json::from_slice(&good).unwrap();
            note[wrong] = if wrong == "device" { 1.into() } else { "/elsewhere".into() };
            std::fs::write(&file, serde_json::to_vec(&note).unwrap()).unwrap();
            close_images_left_open(&cache);
            assert!(volume.mounted(), "{wrong}");
        }
        std::fs::write(&file, b"{not a note").unwrap();
        close_images_left_open(&cache);
        assert!(volume.mounted());
    }

    #[test]
    fn a_half_open_image_is_found_and_an_unreadable_folder_is_not_a_success() {
        let root = tempfile::tempdir().unwrap();
        let volume = Volume::new(root.path(), "half");
        super::super::macos::close_leftover(volume.mount.path()).unwrap();
        assert!(!volume.mounted());
        // An ordinary folder holds no volume; one that can't be looked at might.
        super::super::macos::close_leftover(root.path()).unwrap();
        let error = super::super::macos::close_leftover(&root.path().join("missing")).unwrap_err();
        assert!(error.contains("couldn't check"), "{error}");
    }
}
