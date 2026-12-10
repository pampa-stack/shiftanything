//! Unpacks a macOS `.tar.gz` app archive whose publisher ships no reviewed layout: the single
//! `<name>.app` bundle the automatic check read, verified afterwards exactly like a Mac ZIP
//! (signature, team, Finder attributes). Only this extraction runs on every Unix for its tests;
//! placing and verifying the bundle stays macOS-only (`super::macos`).
//!
//! Every entry must live inside the bundle; anything else (a link pointing outside it, a file
//! outside it, an invalid AppleDouble sidecar) refuses the whole archive before anything is
//! written. A link pointing inside the bundle (like `Frameworks/Versions/Current` at `A`) is
//! written as it is, never followed.

use std::path::{Component, Path};

/// The most entries an app archive may hold, and the most unpacked bytes: the ZIP defaults.
const MAX_ENTRIES: usize = 4096;
const MAX_BYTES: u64 = 768 * 1024 * 1024;

/// First bytes of an AppleDouble file: the magic `0x00051607` and version 2.
const APPLEDOUBLE_V2: [u8; 8] = [0, 5, 0x16, 7, 0, 2, 0, 0];

/// Unpacks `archive` (gzip-compressed tar) into `staging`, keeping only the `bundle` directory
/// (`<name>.app`) and the data files inside it. AppleDouble `._*` sidecars are metadata, never part
/// of the signed bundle, and are skipped after their magic is checked.
pub fn extract_app_tar(archive: &Path, staging: &Path, bundle: &str) -> Result<(), String> {
    use std::io::Read;
    use std::os::unix::fs::PermissionsExt;

    if bundle.is_empty() || bundle.split('/').any(|part| matches!(part, "" | "." | "..")) || bundle.contains([':', '\\']) {
        return Err("The app archive names no bundle the launcher can take.".into());
    }
    let root = Path::new(bundle);
    let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));
    let mut paths = std::collections::BTreeSet::new();
    // The links already written, by bundle-relative lowercase path: nothing is ever written
    // through one, and no new link may point at one.
    let mut links = std::collections::BTreeSet::new();
    let mut bytes = 0u64;
    // Extended headers are read raw so they cannot allocate before the size and entry-type checks.
    for entry in tar.entries().map_err(|e| e.to_string())?.raw(true) {
        let mut entry = entry.map_err(|e| e.to_string())?;
        let kind = entry.header().entry_type();
        let path = entry.path().map_err(|e| e.to_string())?;
        let name = path.to_str().ok_or("The app archive contains an invalid path.")?;
        let name = if kind.is_dir() { name.trim_end_matches('/') } else { name };
        let relative = Path::new(name);
        let bad_part = name.split('/').any(|part| matches!(part, "" | "." | ".."));
        let bad_char = name.contains([':', '\\']) || name.chars().any(char::is_control);
        let appledouble = relative.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with("._"));
        if appledouble {
            let mut header = [0u8; 8];
            let size = entry.size();
            let valid =
                size >= 26 && entry.read_exact(&mut header).is_ok_and(|()| header == APPLEDOUBLE_V2) && kind.is_file() && !bad_part && !bad_char;
            if !valid {
                return Err("The app archive contains an invalid AppleDouble sidecar.".into());
            }
            continue;
        }
        // The archive is extracted without ever following a link already on disk: every entry
        // is refused when one of the folders leading to it is a link the archive itself carries,
        // so a later file cannot be written outside through it. Keys are bundle-relative past
        // the bundle root, like the link targets they are compared with.
        if relative.strip_prefix(root).is_ok_and(|rest| passes_through_link(&links, rest)) {
            return Err("The app archive contains an unsafe or duplicate entry.".into());
        }
        // A link is only metadata when what it names stays inside the bundle (like
        // `Frameworks/Versions/Current` pointing at `A`) and names no link itself: a chain
        // (`b` at `a`, `a` outside) resolves outside whatever the single step says.
        if kind.is_symlink() {
            if bad_part || bad_char || relative.components().next() != Some(Component::Normal(root.as_os_str())) || relative == root {
                return Err("The app archive contains an unsafe or duplicate entry.".into());
            }
            let target = entry.link_name().map_err(|e| e.to_string())?.ok_or("The app archive contains an unsafe or duplicate entry.")?;
            let output = staging.join(relative);
            let parent = output.parent().ok_or("The app archive has no bundle folder.")?;
            let home = staging.join(root);
            let resolved = super::app_pkg::normalize_lexically(&if target.as_ref().is_absolute() {
                target.as_ref().to_path_buf()
            } else {
                parent.join(target.as_ref())
            });
            let inside = resolved.starts_with(&home);
            let relative_target = resolved.strip_prefix(&home).map(|rest| rest.to_string_lossy().to_lowercase()).ok();
            let at_link = relative_target.as_deref().is_some_and(|target| links.contains(target));
            let through_link = relative_target.as_deref().is_some_and(|target| passes_through_link(&links, Path::new(target)));
            if !inside
                || at_link
                || through_link
                || resolved == output
                || !paths.insert(relative.to_string_lossy().to_lowercase())
                || paths.len() > MAX_ENTRIES
            {
                return Err("The app archive contains an unsafe or duplicate entry.".into());
            }
            if let Ok(key) = relative.strip_prefix(root) {
                links.insert(key.to_string_lossy().to_lowercase());
            }
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            std::os::unix::fs::symlink(target.as_ref(), output).map_err(|e| e.to_string())?;
            continue;
        }
        if !matches!(kind, tar::EntryType::Regular | tar::EntryType::Directory)
            || bad_part
            || bad_char
            || relative.components().next() != Some(Component::Normal(root.as_os_str()))
            || (relative == root && !kind.is_dir())
            || !paths.insert(relative.to_string_lossy().to_lowercase())
        {
            return Err("The app archive contains an unsafe or duplicate entry.".into());
        }
        bytes = bytes.checked_add(entry.size()).filter(|total| *total <= MAX_BYTES).ok_or("The unpacked app archive is too large.")?;
        if paths.len() > MAX_ENTRIES || (kind.is_dir() && entry.size() != 0) {
            return Err("The app archive has an invalid directory or too many entries.".into());
        }
        let output = staging.join(relative);
        if kind.is_dir() {
            if std::fs::symlink_metadata(&output).is_ok_and(|meta| meta.is_symlink()) {
                return Err("The app archive contains an unsafe or duplicate entry.".into());
            }
            std::fs::create_dir_all(output).map_err(|e| e.to_string())?;
            continue;
        }
        let parent = output.parent().ok_or("The app archive has no bundle folder.")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let mode = entry.header().mode().map_err(|e| e.to_string())?;
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(output).map_err(|e| e.to_string())?;
        if std::io::copy(&mut entry, &mut file).map_err(|e| e.to_string())? != entry.size() {
            return Err("The app archive contains an incomplete file.".into());
        }
        file.set_permissions(std::fs::Permissions::from_mode(if mode & 0o111 == 0 { 0o644 } else { 0o755 })).map_err(|e| e.to_string())?;
    }
    if !std::fs::symlink_metadata(staging.join(root)).is_ok_and(|meta| meta.is_dir()) {
        return Err("The app archive holds no app bundle to install.".into());
    }
    Ok(())
}

/// Whether writing `relative` (bundle-relative) would pass through a link the archive already
/// carries: only proper ancestors count, never the entry itself.
fn passes_through_link(links: &std::collections::BTreeSet<String>, relative: &Path) -> bool {
    let mut prefix = std::path::PathBuf::new();
    let mut parts = relative.components().peekable();
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            break;
        }
        prefix.push(part);
        if links.contains(&prefix.to_string_lossy().to_lowercase()) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const BUNDLE: &str = "Foo.app";

    /// The staging dir of a test unpack, with `bundle` inside or not. A symlink entry carries
    /// its target in `data`.
    fn packed(names: &[(&str, tar::EntryType, &[u8])]) -> (tempfile::TempDir, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("app.tar.gz");
        let file = std::fs::File::create(&archive).unwrap();
        let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(file, flate2::Compression::fast()));
        for (name, kind, data) in names {
            let mut header = tar::Header::new_ustar();
            header.set_entry_type(*kind);
            header.set_mode(0o755);
            if kind.is_symlink() {
                header.set_size(0);
                let target = std::str::from_utf8(data).unwrap();
                builder.append_link(&mut header, name, target).unwrap();
            } else {
                header.set_size(data.len() as u64);
                builder.append_data(&mut header, name, *data).unwrap();
            }
        }
        builder.into_inner().unwrap().finish().unwrap();
        let output = root.path().join("out");
        std::fs::create_dir(&output).unwrap();
        (root, output)
    }
    const EXECUTABLE: &str = "Foo.app/Contents/MacOS/foo";

    fn unpacked(names: &[(&str, tar::EntryType, &[u8])]) -> (tempfile::TempDir, PathBuf) {
        let (root, output) = packed(names);
        let archive = root.path().join("app.tar.gz");
        (
            root,
            match extract_app_tar(&archive, &output, BUNDLE) {
                Ok(()) => output,
                Err(why) => panic!("{why}"),
            },
        )
    }

    #[test]
    fn a_single_bundle_installs_but_a_link_outside_the_folder_refuses_everything() {
        let (root, output) = unpacked(&[(EXECUTABLE, tar::EntryType::Regular, b"x")]);
        assert_eq!(std::fs::read(output.join(EXECUTABLE)).unwrap(), b"x");
        let _ = root;
        for (name, kind, data) in [
            ("Other.app/Contents/MacOS/foo", tar::EntryType::Regular, b"x".as_slice()),
            (EXECUTABLE, tar::EntryType::Symlink, b"../../../escape"),
            ("Foo.app/Contents/link", tar::EntryType::Symlink, b"/etc/passwd"),
            ("Foo.app/link", tar::EntryType::Symlink, b"../Other.app/x"),
            ("top-level.txt", tar::EntryType::Regular, b"x"),
        ] {
            let (root, output) = packed(&[(name, kind, data)]);
            let archive = root.path().join("app.tar.gz");
            let refused = extract_app_tar(&archive, &output, BUNDLE).unwrap_err();
            assert!(refused.contains("unsafe or duplicate"), "{name:?}: {refused}");
            assert_eq!(std::fs::read_dir(&output).unwrap().count(), 0, "{name:?} writes nothing");
        }
    }

    #[test]
    fn a_chain_of_links_pointing_outside_is_refused() {
        // `a` climbs out on its own; `b` only climbs out through `a`, or at `a` itself.
        let chains: Vec<Vec<(&str, tar::EntryType, &[u8])>> = vec![
            vec![("Foo.app/a", tar::EntryType::Symlink, b"../..")],
            vec![("Foo.app/a", tar::EntryType::Symlink, b"sub"), ("Foo.app/b", tar::EntryType::Symlink, b"a/../..")],
            vec![("Foo.app/a", tar::EntryType::Symlink, b"sub"), ("Foo.app/b", tar::EntryType::Symlink, b"a")],
        ];
        for mut entries in chains {
            entries.push(("Foo.app/sub/file", tar::EntryType::Regular, b"x"));
            let (root, output) = packed(&entries);
            let archive = root.path().join("app.tar.gz");
            let refused = extract_app_tar(&archive, &output, BUNDLE).unwrap_err();
            assert!(refused.contains("unsafe or duplicate"), "{refused}");
            let _ = (root, output);
        }
    }

    #[test]
    fn a_file_written_through_an_extracted_link_is_refused() {
        let (root, output) = packed(&[("Foo.app/link", tar::EntryType::Symlink, b"sub"), ("Foo.app/link/evil", tar::EntryType::Regular, b"x")]);
        let archive = root.path().join("app.tar.gz");
        let refused = extract_app_tar(&archive, &output, BUNDLE).unwrap_err();
        assert!(refused.contains("unsafe or duplicate"), "{refused}");
        assert!(!output.join("Foo.app/sub/evil").exists());
        let _ = (root, output);
    }

    #[test]
    fn a_link_pointing_inside_the_bundle_is_kept_as_it_is() {
        let (root, output) = unpacked(&[
            ("Foo.app/Frameworks/Versions/A/lib", tar::EntryType::Regular, b"x"),
            ("Foo.app/Frameworks/Versions/Current", tar::EntryType::Symlink, b"A"),
            (EXECUTABLE, tar::EntryType::Regular, b"x"),
        ]);
        let link = output.join("Foo.app/Frameworks/Versions/Current");
        assert_eq!(std::fs::read_link(&link).unwrap(), Path::new("A"));
        assert!(output.join(EXECUTABLE).is_file());
        let _ = root;
    }

    #[test]
    fn apple_double_sidecars_are_skipped_not_installed() {
        let sidecar = [APPLEDOUBLE_V2.as_slice(), &[0u8; 18]].concat();
        let (root, output) = unpacked(&[(EXECUTABLE, tar::EntryType::Regular, b"x"), ("Foo.app/._Contents", tar::EntryType::Regular, &sidecar)]);
        assert!(!output.join("Foo.app/._Contents").exists());
        assert!(output.join(EXECUTABLE).is_file());
        let _ = root;
        let (root, output) = packed(&[("Foo.app/._Contents", tar::EntryType::Regular, b"not appledouble")]);
        let archive = root.path().join("app.tar.gz");
        assert!(extract_app_tar(&archive, &output, BUNDLE).unwrap_err().contains("AppleDouble"));
    }
}
