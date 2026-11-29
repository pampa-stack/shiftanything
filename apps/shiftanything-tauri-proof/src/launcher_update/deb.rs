//! The root half of a Linux launcher update.
//!
//! The launcher checks the package's minisign signature on the bytes it downloaded, then asks polkit for
//! root. Whatever sits on disk at that moment is a file the user's own processes can rewrite, so root never
//! installs it: the elevated launcher (`shiftanything --install-update-deb`) copies it into a folder only
//! root can write, checks the copy against the SHA-256 of the signed bytes, and installs the copy. The
//! Windows installer session (`msi_batch::hold`) holds its package for the same reason.
use libc::{O_NOCTTY, O_NOFOLLOW, O_NONBLOCK};
use sha2::{Digest, Sha256};
use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::process::{Command, Stdio};

/// About 5 times the 0.21.0 package (47 MB). Root stops copying here, so a file swapped in at the source can't fill `/run`, which is memory.
const MAX_DEB_BYTES: u64 = 256 * 1024 * 1024;
/// Only root can create entries here, unlike `/tmp`, so the copy's folder can't be pre-made by anyone else.
const ROOT_PARENT: &str = "/run";

/// What the root half exits with when the package changed before it was copied: the bytes no longer match the
/// signed SHA-256, so nothing was installed. `EX_DATAERR` from `sysexits.h`. It must differ from the codes
/// `pkexec` itself uses (126 dismissed, 127 failed) and from the launcher's restart code (75).
pub(crate) const PACKAGE_CHANGED_EXIT_CODE: i32 = 65;

/// The exit code a failure of the root half is reported with, when it has a code of its own. Every other
/// failure exits as before, with the generic code.
pub(crate) fn dedicated_exit_code(error: &str) -> Option<i32> {
    (error == "package_changed").then_some(PACKAGE_CHANGED_EXIT_CODE)
}

/// The programs root runs on the copy.
pub(super) struct Tools<'a> {
    pub dpkg_deb: &'a Path,
    pub apt_get: &'a Path,
}

pub(super) const DPKG_DEB: &str = "/usr/bin/dpkg-deb";
const APT_GET: &str = "/usr/bin/apt-get";

/// A package the signed release names: the launcher's own, for this architecture, at the signed version.
pub(super) fn describes_this_release(dpkg_deb: &Path, deb: &Path, version: &str) -> Result<(), &'static str> {
    for (field, expected) in [("Package", "shiftanything"), ("Architecture", "amd64"), ("Version", version)] {
        let result = Command::new(dpkg_deb).arg("-f").arg(deb).arg(field).output().map_err(|_| "release_invalid")?;
        if !result.status.success() || String::from_utf8_lossy(&result.stdout).trim() != expected {
            return Err("release_invalid");
        }
    }
    Ok(())
}

pub(super) fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Copies `source` into `copy`, which must not exist yet, and fails unless the bytes copied are the ones
/// `sha256` names. The hash covers the bytes that were written, so a source that changes mid-copy, or
/// before it, can't pass.
fn copy_checked(source: &Path, copy: &Path, sha256: &str) -> Result<(), &'static str> {
    // No symlink and no waiting on a pipe: root reads the path a user process chose.
    let mut input = OpenOptions::new().read(true).custom_flags(O_NOFOLLOW | O_NONBLOCK | O_NOCTTY).open(source).map_err(|_| "package_unreadable")?;
    if !input.metadata().is_ok_and(|metadata| metadata.is_file()) {
        return Err("package_unreadable");
    }
    let mut output = OpenOptions::new().write(true).create_new(true).mode(0o600).open(copy).map_err(|_| "installation_failed")?;
    let mut hasher = Sha256::new();
    let mut copied = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = match input.read(&mut buffer) {
            Ok(read) => read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return Err("package_unreadable"),
        };
        if read == 0 {
            break;
        }
        copied += read as u64;
        if copied > MAX_DEB_BYTES {
            return Err("package_changed");
        }
        hasher.update(&buffer[..read]);
        output.write_all(&buffer[..read]).map_err(|_| "installation_failed")?;
    }
    output.sync_all().map_err(|_| "installation_failed")?;
    if format!("{:x}", hasher.finalize()) != sha256 {
        return Err("package_changed");
    }
    Ok(())
}

/// Installs `source` only if it is the package whose SHA-256 is `sha256`, from a copy in a new folder under `parent`.
/// The folder is root-only (mode 0700) and removed on return. On any `Err` nothing has been installed.
pub(super) fn install_checked(source: &Path, sha256: &str, version: &str, parent: &Path, tools: &Tools) -> Result<(), &'static str> {
    if !is_sha256_hex(sha256) {
        return Err("package_changed");
    }
    let folder = tempfile::Builder::new()
        .prefix("shiftanything-update-")
        // `tempfile` creates folders with the process umask, not 0700.
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir_in(parent)
        .map_err(|_| "installation_failed")?;
    let copy = folder.path().join("shiftanything.deb");
    copy_checked(source, &copy, sha256)?;
    describes_this_release(tools.dpkg_deb, &copy, version)?;
    let status = Command::new(tools.apt_get)
        .args(["-y", "--no-remove", "--only-upgrade", "install", "--"])
        .arg(&copy)
        .stdin(Stdio::null())
        .status()
        .map_err(|_| "installation_failed")?;
    if status.success() { Ok(()) } else { Err("installation_failed") }
}

/// `shiftanything --install-update-deb <package> <sha256> <version>`, run by pkexec as root before any window exists.
pub(crate) fn run_elevated(source: &Path, sha256: &str, version: &str) -> Result<(), &'static str> {
    install_checked(source, sha256, version, Path::new(ROOT_PARENT), &Tools { dpkg_deb: Path::new(DPKG_DEB), apt_get: Path::new(APT_GET) })
}

#[cfg(test)]
mod tests {
    use super::{PACKAGE_CHANGED_EXIT_CODE, Tools, dedicated_exit_code, install_checked, sha256_hex};
    use std::fs;
    use std::os::unix::fs::{OpenOptionsExt, symlink};
    use std::path::{Path, PathBuf};

    const SIGNED: &[u8] = b"the package the publisher signed";
    const SWAPPED: &str = "a package another process wrote";

    fn script(path: &Path, body: &str) {
        use std::io::Write;
        let mut file = fs::OpenOptions::new().write(true).create_new(true).mode(0o755).open(path).unwrap();
        file.write_all(format!("#!/bin/sh\n[ \"$1\" = --probe ] && exit 0\n{body}\n").as_bytes()).unwrap();
        file.sync_all().unwrap();
        drop(file);
        // A process forked by another test while the file was open still holds it for a moment, and
        // running the file then fails with "Text file busy". Run it once, harmlessly, until it starts.
        for _ in 0..200 {
            match std::process::Command::new(path).arg("--probe").status() {
                Err(error) if error.kind() == std::io::ErrorKind::ExecutableFileBusy => std::thread::sleep(std::time::Duration::from_millis(10)),
                result => return assert!(result.unwrap().success()),
            }
        }
        panic!("{} stayed busy", path.display());
    }

    /// A user folder holding the downloaded package, a root-only parent for the copy, and stand-ins for
    /// the two programs root runs. The stand-in installer runs `before_reading`, then records the path
    /// it was given and the hash of what it found there.
    struct Session {
        dir: tempfile::TempDir,
        source: PathBuf,
        parent: PathBuf,
        dpkg_deb: PathBuf,
        apt_get: PathBuf,
    }

    impl Session {
        fn new(version: &str, before_reading: impl Fn(&Path) -> String) -> Session {
            let dir = tempfile::tempdir().unwrap();
            let source = dir.path().join("downloaded.deb");
            fs::write(&source, SIGNED).unwrap();
            let parent = dir.path().join("root-only");
            fs::create_dir(&parent).unwrap();
            let dpkg_deb = dir.path().join("dpkg-deb");
            script(&dpkg_deb, &format!("case \"$3\" in Package) echo shiftanything;; Architecture) echo amd64;; Version) echo {version};; esac"));
            let apt_get = dir.path().join("apt-get");
            let log = dir.path().join("installed");
            let before = before_reading(&source);
            let record = format!(
                "printf '%s' \"$last\" > {log}.path\nsha256sum < \"$last\" | cut -d' ' -f1 > {log}.sha\nstat -c '%a %a' \"$(dirname \"$last\")\" \"$last\" > {log}.modes",
                log = log.display()
            );
            script(&apt_get, &format!("for last; do :; done\n{before}\n{record}"));
            Session { dir, source, parent, dpkg_deb, apt_get }
        }

        fn tools(&self) -> Tools<'_> {
            Tools { dpkg_deb: &self.dpkg_deb, apt_get: &self.apt_get }
        }

        fn install(&self, sha256: &str) -> Result<(), &'static str> {
            install_checked(&self.source, sha256, "0.22.0", &self.parent, &self.tools())
        }

        /// What the installer was handed: its path and the SHA-256 of the bytes it read there. `None`: it never ran.
        fn installed(&self) -> Option<(PathBuf, String)> {
            let path = fs::read_to_string(self.dir.path().join("installed.path")).ok()?;
            let sha = fs::read_to_string(self.dir.path().join("installed.sha")).ok()?;
            Some((PathBuf::from(path), sha.trim().to_owned()))
        }

        /// The permission bits of the folder and the file the installer was handed.
        fn installed_modes(&self) -> Vec<u32> {
            let text = fs::read_to_string(self.dir.path().join("installed.modes")).unwrap();
            text.split_whitespace().map(|mode| u32::from_str_radix(mode, 8).unwrap()).collect()
        }

        fn leftovers(&self) -> usize {
            fs::read_dir(&self.parent).unwrap().count()
        }
    }

    #[test]
    fn a_package_swapped_before_the_copy_is_not_installed() {
        let session = Session::new("0.22.0", |_| String::new());
        fs::write(&session.source, SWAPPED).unwrap();
        let error = session.install(&sha256_hex(SIGNED)).unwrap_err();
        assert_eq!(error, "package_changed");
        assert_eq!(dedicated_exit_code(error), Some(PACKAGE_CHANGED_EXIT_CODE));
        assert!(session.installed().is_none(), "the installer never ran");
        assert_eq!(session.leftovers(), 0);
    }

    #[test]
    fn a_package_swapped_while_the_installer_runs_is_not_the_one_it_installs() {
        let session = Session::new("0.22.0", |source| format!("printf '%s' '{SWAPPED}' > '{}'", source.display()));
        assert!(session.install(&sha256_hex(SIGNED)).is_ok());
        assert_eq!(fs::read_to_string(&session.source).unwrap(), SWAPPED, "the swap happened");
        let (path, sha) = session.installed().unwrap();
        assert_ne!(path, session.source);
        assert!(path.starts_with(&session.parent));
        assert_eq!(sha, sha256_hex(SIGNED));
        assert!(
            session.installed_modes().iter().all(|mode| mode & 0o077 == 0),
            "only the owner can touch the folder and the copy: {:?}",
            session.installed_modes()
        );
        assert_eq!(session.leftovers(), 0);
    }

    #[test]
    fn only_a_plain_file_is_copied() {
        let session = Session::new("0.22.0", |_| String::new());
        let link = session.dir.path().join("link.deb");
        symlink(&session.source, &link).unwrap();
        let pipe = session.dir.path().join("pipe.deb");
        assert!(std::process::Command::new("mkfifo").arg(&pipe).status().unwrap().success());
        for source in [link.as_path(), session.dir.path(), pipe.as_path()] {
            assert!(install_checked(source, &sha256_hex(SIGNED), "0.22.0", &session.parent, &session.tools()).is_err());
        }
        assert!(session.installed().is_none());
    }

    #[test]
    fn a_package_that_is_not_this_release_is_not_installed() {
        let session = Session::new("0.21.0", |_| String::new());
        assert!(session.install(&sha256_hex(SIGNED)).is_err());
        assert!(session.installed().is_none());
        assert_eq!(session.leftovers(), 0);
    }

    #[test]
    fn a_hash_that_is_not_a_sha256_is_refused_before_anything_is_read() {
        let session = Session::new("0.22.0", |_| String::new());
        fs::remove_file(&session.source).unwrap();
        for bad in ["", "abc", &sha256_hex(SIGNED).to_uppercase(), &format!("{}0", sha256_hex(SIGNED))] {
            assert_eq!(session.install(bad), Err("package_changed"));
        }
        assert_eq!(session.leftovers(), 0);
    }

    #[test]
    fn a_failing_installer_is_an_error() {
        let session = Session::new("0.22.0", |_| "exit 100".into());
        let error = session.install(&sha256_hex(SIGNED)).unwrap_err();
        assert_eq!(error, "installation_failed");
        assert_eq!(dedicated_exit_code(error), None, "a broken apt keeps the generic exit code");
        assert_eq!(session.leftovers(), 0);
    }
}
