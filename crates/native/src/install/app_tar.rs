//! Unpacks a macOS `.tar.gz` app archive whose publisher ships no reviewed layout: the single
//! `<name>.app` bundle the automatic check read, verified afterwards exactly like a Mac ZIP
//! (signature, team, Finder attributes). Only this extraction runs on every Unix for its tests;
//! placing and verifying the bundle stays macOS-only (`super::macos`).
//!
//! Every entry must live inside the bundle; anything else (a link pointing outside it, a file
//! outside it, an invalid AppleDouble sidecar) refuses the whole archive. A link pointing
//! inside the bundle (like `Frameworks/Versions/Current` at `A`) is created, never followed.
//!
//! Links are never reasoned about as strings. Before writing each entry every piece of its
//! path already on the disk is checked with `symlink_metadata`, and the entry is refused when
//! one of them is a link. The links the archive carries are created only after every file is
//! extracted, and only when their target, resolved with `canonicalize` once it exists, stays
//! inside the bundle: chains and platform spellings are decided by the filesystem.

use std::path::{Component, Path, PathBuf};

/// The most entries an app archive may hold, and the most unpacked bytes: the ZIP defaults.
const MAX_ENTRIES: usize = 4096;
const MAX_BYTES: u64 = 768 * 1024 * 1024;
/// The longest entry name the reader allocates: PAX and GNU long names stay usable, hostile
/// headers cannot make it allocate.
const MAX_NAME: usize = 4096;
/// The most bytes a single PAX header block may carry: GNU long names carry only the path
/// itself (bounded by `MAX_NAME` below), but a PAX block mixes the path with other keys.
/// Far above any legitimate block, far below an allocation worth fearing.
const MAX_PAX: u64 = 64 * 1024;

/// First bytes of an AppleDouble file: the magic `0x00051607` and version 2.
const APPLEDOUBLE_V2: [u8; 8] = [0, 5, 0x16, 7, 0, 2, 0, 0];

/// Unpacks `archive` (gzip-compressed tar) into `staging`, keeping only the `bundle` directory
/// (`<name>.app`) and the data files inside it. AppleDouble `._*` sidecars are metadata, never part
/// of the signed bundle, and are skipped after their magic is checked.
/// Refuses an archive whose PAX or GNU long-name headers carry more data than any
/// legitimate block. `tar` reads those blocks whole before the main loop ever sees the
/// entry name, so the name-length check there would come too late and a hostile header
/// could exhaust the memory first. The walk reads only 512-byte headers plus bounded
/// skips and never holds the data itself; anything it cannot parse it leaves to the
/// main loop, which owns format validation.
fn check_extension_sizes(archive: &Path) -> Result<(), String> {
    use std::io::Read;
    let oversized = "The app archive has an oversized extended header.".to_string();
    let too_large = || "The unpacked app archive is too large.".to_string();
    let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
    let mut gz = flate2::read::GzDecoder::new(file);
    let mut header = [0u8; 512];
    let mut zeros = 0u8;
    let mut streamed = 0u64;
    loop {
        match gz.read_exact(&mut header) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(()),
            Err(error) => return Err(error.to_string()),
        }
        // Only entry data counts toward the budget, exactly as the main loop counts it:
        // headers and padding stay free there, so they stay free here and no legitimate
        // archive of many small files is refused for its padding.
        if header.iter().all(|byte| *byte == 0) {
            zeros += 1;
            if zeros >= 2 {
                return Ok(());
            }
            continue;
        }
        zeros = 0;
        let entry_type = header[156];
        if !matches!(entry_type, b'L' | b'K' | b'x' | b'g') {
            streamed = streamed.saturating_add(skip_blocks(&mut gz, header_size(&header))?);
            if streamed > MAX_BYTES {
                return Err(too_large());
            }
            continue;
        }
        let Some(size) = header_size(&header) else {
            return Ok(());
        };
        let limit = if entry_type == b'x' || entry_type == b'g' { MAX_PAX } else { MAX_NAME as u64 + 1 };
        if size > limit {
            return Err(oversized);
        }
        streamed = streamed.saturating_add(skip_blocks(&mut gz, Some(size))?);
        if streamed > MAX_BYTES {
            return Err(too_large());
        }
    }
}

/// The data size a raw tar header names, octal or base-256: `None` when it names none the
/// pre-scan can parse, which the main loop then validates or refuses on its own terms.
fn header_size(header: &[u8; 512]) -> Option<u64> {
    let raw = header.get(124..136)?;
    if raw[0] & 0x80 != 0 {
        let mut size = 0u64;
        for byte in &raw[1..] {
            size = size.checked_mul(256)?.checked_add(*byte as u64)?;
        }
        return Some(size);
    }
    let end = raw.iter().position(|byte| *byte == 0 || *byte == b' ').unwrap_or(raw.len());
    if end == 0 {
        return Some(0);
    }
    std::str::from_utf8(&raw[..end]).ok().and_then(|digits| u64::from_str_radix(digits, 8).ok())
}

/// Streams `size` bytes of entry data past in small chunks, returning how many streamed:
/// the pre-scan skips what it does not need without ever holding it.
fn skip_blocks(gz: &mut flate2::read::GzDecoder<std::fs::File>, size: Option<u64>) -> Result<u64, String> {
    use std::io::Read;
    let Some(size) = size else {
        return Ok(0);
    };
    let mut rest = size.div_ceil(512) * 512;
    let mut streamed = 0u64;
    let mut chunk = [0u8; 8192];
    while rest > 0 {
        let take = rest.min(8192) as usize;
        match gz.read_exact(&mut chunk[..take]) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(streamed),
            Err(error) => return Err(error.to_string()),
        }
        rest -= take as u64;
        streamed = streamed.saturating_add(take as u64);
    }
    Ok(streamed)
}

pub fn extract_app_tar(archive: &Path, staging: &Path, bundle: &str) -> Result<(), String> {
    use std::io::Read;
    use std::os::unix::fs::PermissionsExt;

    if bundle.is_empty() || bundle.split('/').any(|part| matches!(part, "" | "." | "..")) || bundle.contains([':', '\\']) {
        return Err("The app archive names no bundle the launcher can take.".into());
    }
    check_extension_sizes(archive)?;
    let root = Path::new(bundle);
    let home = staging.join(root);
    let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));
    let mut paths = std::collections::BTreeSet::new();
    // The links the archive carries, created only once every file is on the disk.
    let mut pending: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut bytes = 0u64;
    // PAX and GNU long-name headers are applied to the entry they describe, so a valid
    // archive using them for long paths is accepted; the name itself stays bounded so a
    // hostile header cannot make the reader allocate.
    for entry in tar.entries().map_err(|e| e.to_string())? {
        let mut entry = entry.map_err(|e| e.to_string())?;
        let kind = entry.header().entry_type();
        if entry.path_bytes().len() > MAX_NAME {
            return Err("The app archive contains an unsafe or duplicate entry.".into());
        }
        let path = entry.path().map_err(|e| e.to_string())?;
        let name = path.to_str().ok_or("The app archive contains an invalid path.")?;
        let name = if kind.is_dir() { name.trim_end_matches('/') } else { name };
        let relative = Path::new(name);
        let bad_part = name.split('/').any(|part| matches!(part, "" | "." | ".."));
        let bad_char = name.contains([':', '\\']) || name.chars().any(char::is_control);
        if bad_part
            || bad_char
            || relative.components().next() != Some(Component::Normal(root.as_os_str()))
            || (relative == root && !kind.is_dir() && !kind.is_symlink())
            || !paths.insert(relative.to_string_lossy().to_lowercase())
            || paths.len() > MAX_ENTRIES
        {
            return Err("The app archive contains an unsafe or duplicate entry.".into());
        }
        let appledouble = relative.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with("._"));
        if appledouble {
            // Sidecars count toward the limits like any entry: skipping them must not
            // let an archive past the entry or byte bounds.
            bytes = bytes.checked_add(entry.size()).filter(|total| *total <= MAX_BYTES).ok_or("The unpacked app archive is too large.")?;
            let mut header = [0u8; 8];
            let valid = entry.size() >= 26 && entry.read_exact(&mut header).is_ok_and(|()| header == APPLEDOUBLE_V2) && kind.is_file();
            if !valid {
                return Err("The app archive contains an invalid AppleDouble sidecar.".into());
            }
            continue;
        }
        // A link at the bundle root would replace the bundle itself; the rest wait until
        // every file is extracted.
        if kind.is_symlink() {
            if relative == root {
                return Err("The app archive contains an unsafe or duplicate entry.".into());
            }
            let target = entry.link_name().map_err(|e| e.to_string())?.ok_or("The app archive contains an unsafe or duplicate entry.")?;
            pending.push((relative.to_path_buf(), target.into_owned()));
            continue;
        }
        if !kind.is_file() && !kind.is_dir() {
            return Err("The app archive contains an unsafe or duplicate entry.".into());
        }
        let output = staging.join(relative);
        // Nothing is ever written through a link: every piece of the path already on the
        // disk is checked, never compared as a string.
        if !no_link_on_disk(staging, &output) {
            return Err("The app archive contains an unsafe or duplicate entry.".into());
        }
        if kind.is_dir() {
            if entry.size() != 0 {
                return Err("The app archive has an invalid directory.".into());
            }
            std::fs::create_dir_all(&output).map_err(|e| e.to_string())?;
            continue;
        }
        bytes = bytes.checked_add(entry.size()).filter(|total| *total <= MAX_BYTES).ok_or("The unpacked app archive is too large.")?;
        let parent = output.parent().ok_or("The app archive has no bundle folder.")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let mode = entry.header().mode().map_err(|e| e.to_string())?;
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&output).map_err(|e| e.to_string())?;
        if std::io::copy(&mut entry, &mut file).map_err(|e| e.to_string())? != entry.size() {
            return Err("The app archive contains an incomplete file.".into());
        }
        file.set_permissions(std::fs::Permissions::from_mode(if mode & 0o111 == 0 { 0o644 } else { 0o755 })).map_err(|e| e.to_string())?;
    }
    // The recorded links are created now that their targets exist, each resolved by the
    // filesystem: a target outside the bundle, or reaching nothing, refuses the archive and
    // takes back what was extracted, so a refusal never leaves a bundle behind. Links with
    // nothing extracted are unsafe entries, not an absent bundle.
    let settled = home.canonicalize().map_err(|_| {
        if pending.is_empty() { "The app archive holds no app bundle to install." } else { "The app archive contains an unsafe or duplicate entry." }
            .to_string()
    })?;
    // Links are retried until none is left or a pass creates none: a link through another
    // link is created once that other link exists, whatever the order in the archive. What
    // no pass can create dangles, loops, or never existed.
    let mut remaining = pending;
    while !remaining.is_empty() {
        let mut progressed = false;
        let mut deferred = Vec::new();
        for (relative, target) in remaining {
            let output = staging.join(&relative);
            let parent = output.parent().ok_or("The app archive has no bundle folder.")?;
            // A recorded link never meets another entry, nor a link: the name is still
            // free, or the archive names it twice or through a link.
            if !no_link_on_disk(staging, parent) || std::fs::symlink_metadata(&output).is_ok() {
                let _ = std::fs::remove_dir_all(&home);
                return Err("The app archive contains an unsafe or duplicate entry.".into());
            }
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            std::os::unix::fs::symlink(&target, &output).map_err(|e| e.to_string())?;
            // A target the filesystem cannot resolve yet waits for a later link; one
            // outside, once resolved, refuses at once: later links all land inside and
            // cannot pull it back in.
            match output.canonicalize() {
                Ok(resolved) if resolved.starts_with(&settled) => progressed = true,
                Ok(_) => {
                    let _ = std::fs::remove_file(&output);
                    let _ = std::fs::remove_dir_all(&home);
                    return Err("The app archive contains an unsafe or duplicate entry.".into());
                }
                Err(_) => {
                    let _ = std::fs::remove_file(&output);
                    deferred.push((relative, target));
                }
            }
        }
        if !progressed {
            let _ = std::fs::remove_dir_all(&home);
            return Err("The app archive contains an unsafe or duplicate entry.".into());
        }
        remaining = deferred;
    }
    if !std::fs::symlink_metadata(&home).is_ok_and(|meta| meta.is_dir()) {
        return Err("The app archive holds no app bundle to install.".into());
    }
    Ok(())
}

/// Whether no piece of `output` at or below `staging` is a link on the disk: the filesystem
/// decides, never a comparison of names, so chains and platform spellings cannot slip through.
fn no_link_on_disk(staging: &Path, output: &Path) -> bool {
    let Ok(relative) = output.strip_prefix(staging) else { return false };
    let mut prefix = staging.to_path_buf();
    for part in relative.components() {
        prefix.push(part);
        if std::fs::symlink_metadata(&prefix).is_ok_and(|meta| meta.is_symlink()) {
            return false;
        }
    }
    true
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
            ("Foo.app", tar::EntryType::Symlink, b"data"),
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
        // `a` climbs out on its own; `b` only climbs out through `a`. The filesystem resolves
        // the whole chain after extraction: whatever the single steps say, the outside shows.
        let chains: Vec<Vec<(&str, tar::EntryType, &[u8])>> = vec![
            vec![("Foo.app/a", tar::EntryType::Symlink, b"../..")],
            vec![("Foo.app/a", tar::EntryType::Symlink, b"sub"), ("Foo.app/b", tar::EntryType::Symlink, b"a/../..")],
        ];
        for mut entries in chains {
            entries.push(("Foo.app/sub/file", tar::EntryType::Regular, b"x"));
            let (root, output) = packed(&entries);
            let archive = root.path().join("app.tar.gz");
            let refused = extract_app_tar(&archive, &output, BUNDLE).unwrap_err();
            assert!(refused.contains("unsafe or duplicate"), "{refused}");
            assert!(!output.join("Foo.app").exists(), "a refusal takes the bundle back");
            let _ = (root, output);
        }
    }

    #[test]
    fn a_link_accepted_step_by_step_but_outside_once_resolved_is_refused() {
        // `dir/a -> ..` resolves inside on its own; `b -> dir/a/../..` resolves outside only
        // once `a` exists. No normalization of strings is involved: the filesystem decides.
        let (root, output) = packed(&[
            ("Foo.app/dir/a", tar::EntryType::Symlink, b".."),
            ("Foo.app/b", tar::EntryType::Symlink, b"dir/a/../.."),
            ("Foo.app/dir/file", tar::EntryType::Regular, b"x"),
        ]);
        let archive = root.path().join("app.tar.gz");
        let refused = extract_app_tar(&archive, &output, BUNDLE).unwrap_err();
        assert!(refused.contains("unsafe or duplicate"), "{refused}");
        assert!(!output.join("Foo.app").exists(), "a refusal takes the bundle back");
        let _ = (root, output);
    }

    #[test]
    fn a_chain_of_links_pointing_inside_is_kept() {
        // `b` points at the link `a`, but the chain resolves inside: the filesystem decides.
        let (root, output) = unpacked(&[
            ("Foo.app/sub/file", tar::EntryType::Regular, b"x"),
            ("Foo.app/a", tar::EntryType::Symlink, b"sub"),
            ("Foo.app/b", tar::EntryType::Symlink, b"a"),
            (EXECUTABLE, tar::EntryType::Regular, b"x"),
        ]);
        assert_eq!(std::fs::read(output.join("Foo.app/b/file")).unwrap(), b"x");
        let _ = root;
    }

    #[test]
    fn a_file_written_through_an_extracted_link_is_refused() {
        let (root, output) = packed(&[("Foo.app/link", tar::EntryType::Symlink, b"sub"), ("Foo.app/link/evil", tar::EntryType::Regular, b"x")]);
        let archive = root.path().join("app.tar.gz");
        let refused = extract_app_tar(&archive, &output, BUNDLE).unwrap_err();
        assert!(refused.contains("unsafe or duplicate"), "{refused}");
        assert!(!output.join("Foo.app").exists(), "a refusal takes the bundle back");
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
    fn a_link_through_another_link_is_kept_whichever_comes_first() {
        // `Foo -> Versions/Current/Foo` through `Versions/Current -> A`: links wait for one
        // another, so the order in the archive does not matter.
        for first in [true, false] {
            let mut entries: Vec<(&str, tar::EntryType, &[u8])> = vec![
                ("Foo.app/Versions/Current", tar::EntryType::Symlink, b"A"),
                ("Foo.app/Foo", tar::EntryType::Symlink, b"Versions/Current/Foo"),
                ("Foo.app/Versions/A/Foo", tar::EntryType::Regular, b"x"),
                (EXECUTABLE, tar::EntryType::Regular, b"x"),
            ];
            if first {
                entries.swap(0, 1);
            }
            let (root, output) = unpacked(&entries);
            assert_eq!(std::fs::read(output.join("Foo.app/Foo")).unwrap(), b"x", "Foo first: {first}");
            assert_eq!(std::fs::read(output.join("Foo.app/Versions/Current/Foo")).unwrap(), b"x", "Foo first: {first}");
            let _ = root;
        }
    }

    #[test]
    fn a_link_before_its_target_is_kept_once_the_target_exists() {
        // Links wait for every file: order in the archive does not matter.
        let (root, output) =
            unpacked(&[("Foo.app/link", tar::EntryType::Symlink, b"data/file"), ("Foo.app/data/file", tar::EntryType::Regular, b"x")]);
        assert_eq!(std::fs::read(output.join("Foo.app/link")).unwrap(), b"x");
        let _ = root;
    }

    #[test]
    fn a_link_reaching_nothing_is_refused() {
        let (root, output) = packed(&[(EXECUTABLE, tar::EntryType::Regular, b"x"), ("Foo.app/dangling", tar::EntryType::Symlink, b"missing")]);
        let archive = root.path().join("app.tar.gz");
        let refused = extract_app_tar(&archive, &output, BUNDLE).unwrap_err();
        assert!(!output.join("Foo.app").exists(), "{refused}: a refusal takes the bundle back");
        let _ = (root, output);
    }

    #[test]
    fn too_many_links_are_refused_like_too_many_files() {
        let entries: Vec<(String, tar::EntryType, Vec<u8>)> =
            (0..MAX_ENTRIES + 1).map(|n| (format!("Foo.app/l{n}"), tar::EntryType::Symlink, b"sub".to_vec())).collect();
        let borrowed: Vec<(&str, tar::EntryType, &[u8])> = entries.iter().map(|(name, kind, data)| (name.as_str(), *kind, data.as_slice())).collect();
        let (root, output) = packed(&borrowed);
        let archive = root.path().join("app.tar.gz");
        let refused = extract_app_tar(&archive, &output, BUNDLE).unwrap_err();
        assert!(refused.contains("unsafe or duplicate"), "{refused}");
        let _ = (root, output);
    }

    /// Codex #517: an extension header bigger than any legitimate block is refused from
    /// its raw header, before `tar` holds its whole data in memory. The assertion names
    /// the pre-scan's message on purpose: without it the same archive is still refused,
    /// but only later, by the missing-app check, after the allocation these sizes stand
    /// in for.
    #[test]
    fn a_gnu_long_name_past_the_limit_is_refused_up_front() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("hostile.tar.gz");
        write_raw_archive(&archive, b'L', MAX_NAME as u64 + 100);
        let refused = extract_app_tar(&archive, &dir.path().join("out"), "Foo.app").unwrap_err();
        assert!(refused.contains("oversized extended header"), "{refused}");
    }

    #[test]
    fn a_pax_block_past_the_limit_is_refused_up_front() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("hostile.tar.gz");
        write_raw_archive(&archive, b'x', MAX_PAX + 1);
        let refused = extract_app_tar(&archive, &dir.path().join("out"), "Foo.app").unwrap_err();
        assert!(refused.contains("oversized extended header"), "{refused}");
    }

    /// One raw extension header of `kind` carrying `size` bytes of data, then the
    /// end-of-archive zeros: the smallest archive that reaches the reader's extension
    /// handling with a hostile size.
    fn write_raw_archive(archive: &Path, kind: u8, size: u64) {
        use std::io::Write;
        let mut header = [0u8; 512];
        let name = b"././@LongLink";
        header[..name.len()].copy_from_slice(name);
        header[100..108].copy_from_slice(b"0000777\0");
        header[124..136].copy_from_slice(format!("{size:011o}\0").as_bytes());
        header[156] = kind;
        header[257..262].copy_from_slice(b"ustar");
        header[148..156].fill(b' ');
        let sum: u32 = header.iter().map(|byte| *byte as u32).sum();
        header[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
        let file = std::fs::File::create(archive).unwrap();
        let mut gz = flate2::write::GzEncoder::new(file, flate2::Compression::default());
        gz.write_all(&header).unwrap();
        let chunk = [b'A'; 8192];
        let mut rest = size;
        while rest > 0 {
            let take = rest.min(8192) as usize;
            gz.write_all(&chunk[..take]).unwrap();
            rest -= take as u64;
        }
        gz.write_all(&vec![0u8; (512 - (size % 512)) as usize % 512]).unwrap();
        gz.write_all(&[0u8; 1024]).unwrap();
        gz.finish().unwrap();
    }

    #[test]
    fn a_long_path_through_a_gnu_long_name_is_accepted() {
        // Past the ustar limit the builder stores the name in a GNU long-name entry; the
        // reader applies it like any other name instead of refusing its type.
        let long = format!("Foo.app/{}", "d".repeat(120));
        let (root, output) = unpacked(&[(long.as_str(), tar::EntryType::Regular, b"x")]);
        assert_eq!(std::fs::read(output.join(&long)).unwrap(), b"x");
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
