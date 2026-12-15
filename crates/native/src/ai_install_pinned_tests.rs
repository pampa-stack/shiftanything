use super::*;
use std::io::Write;

const REPO: &str = "https://github.com/acme/widget";
const ENTRY: &str = "ai-acme--widget";

/// A GitHub-style tag archive: a `.tar.gz` with everything under one `<repo>-<tag>/` folder, and
/// the `pax_global_header` entry GitHub puts first.
fn archive(top: &str, files: &[(&str, &str)]) -> Vec<u8> {
    let mut entries: Vec<(String, tar::EntryType, u32, Vec<u8>, String)> =
        vec![(format!("{top}/"), tar::EntryType::Directory, 0o755, vec![], String::new())];
    for (name, body) in files {
        let mode = if name.ends_with(".sh") { 0o755 } else { 0o644 };
        entries.push((format!("{top}/{name}"), tar::EntryType::Regular, mode, body.as_bytes().to_vec(), String::new()));
    }
    build(entries)
}

/// A `.tar.gz` from raw entries `(path, kind, mode, body, link target)`. The path is written into
/// the header as it is, so a hostile one (`..`) can be made, which the builder's own API refuses.
fn build(entries: Vec<(String, tar::EntryType, u32, Vec<u8>, String)>) -> Vec<u8> {
    let mut out = tar::Builder::new(Vec::new());
    let mut global = tar::Header::new_gnu();
    global.set_entry_type(tar::EntryType::XGlobalHeader);
    let comment = b"52 comment=0123456789abcdef0123456789abcdef01234567\n";
    global.set_size(comment.len() as u64);
    global.set_path("pax_global_header").unwrap();
    global.set_cksum();
    out.append(&global, &comment[..]).unwrap();
    for (path, kind, mode, body, link) in entries {
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(kind);
        header.set_mode(mode);
        header.set_size(body.len() as u64);
        {
            let name = &mut header.as_gnu_mut().unwrap().name;
            name[..path.len()].copy_from_slice(path.as_bytes());
        }
        if !link.is_empty() {
            header.set_link_name(&link).unwrap();
        }
        header.set_cksum();
        out.append(&header, &body[..]).unwrap();
    }
    let raw = out.into_inner().unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(&raw).unwrap();
    gz.finish().unwrap()
}

fn source(tag: &str, archive: &[u8]) -> SourceSpec {
    SourceSpec {
        tag: tag.into(),
        commit: "c".repeat(40),
        archive: format!("https://codeload.github.com/acme/widget/tar.gz/refs/tags/{tag}"),
        sha256: bytes_hash(archive),
        bytes: archive.len() as u64,
    }
}

fn names(dir: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    found.sort();
    found
}

#[test]
fn installs_the_tag_source_without_its_top_folder_and_marks_it() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let bytes = archive("widget-v1.0.0", &[("README.md", "one"), ("src/main.rs", "fn main() {}"), ("run.sh", "#!/bin/sh")]);
    let pin = source("v1.0.0", &bytes);
    assert_eq!(install_pinned(&bytes, &pin, &dest, ENTRY, REPO).unwrap(), Pinned::Installed);
    assert_eq!(std::fs::read_to_string(dest.join("src/main.rs")).unwrap(), "fn main() {}");
    assert!(!dest.join("widget-v1.0.0").exists());
    assert_eq!(marker_entry(&dest).as_deref(), Some(ENTRY));
    assert_eq!(marker_tag(&dest).as_deref(), Some("v1.0.0"));
    let marker: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dest.join(MARKER_FILE)).unwrap()).unwrap();
    assert_eq!(marker["commit"], "c".repeat(40));
    assert_eq!(marker_sha256(&dest), Some(pin.sha256.clone()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_ne!(std::fs::metadata(dest.join("run.sh")).unwrap().permissions().mode() & 0o111, 0);
        assert_eq!(std::fs::metadata(dest.join("README.md")).unwrap().permissions().mode() & 0o111, 0);
    }
    // Nothing of the staging is left beside it.
    assert_eq!(names(project.path()), ["widget"]);
}

#[test]
fn a_wrong_hash_is_refused_before_anything_is_written() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let bytes = archive("widget-v1.0.0", &[("README.md", "one")]);
    let wrong = SourceSpec { sha256: "0".repeat(64), ..source("v1.0.0", &bytes) };
    let error = install_pinned(&bytes, &wrong, &dest, ENTRY, REPO).unwrap_err();
    assert!(error.contains("does not match"), "{error}");
    assert!(names(project.path()).is_empty());
    // The same refusal protects an update: the installed folder is untouched.
    let good = source("v1.0.0", &bytes);
    install_pinned(&bytes, &good, &dest, ENTRY, REPO).unwrap();
    let newer = archive("widget-v1.1.0", &[("README.md", "two")]);
    let lying = SourceSpec { sha256: good.sha256.clone(), ..source("v1.1.0", &newer) };
    assert!(update_pinned(&newer, &lying, &dest, ENTRY, REPO).unwrap_err().contains("does not match"));
    assert_eq!(std::fs::read_to_string(dest.join("README.md")).unwrap(), "one");
}

#[test]
fn a_repeated_install_at_the_same_hash_is_already_current_and_keeps_everything() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let v1 = archive("widget-v1.0.0", &[("README.md", "one"), ("keep.txt", "keep")]);
    let pin = source("v1.0.0", &v1);
    install_pinned(&v1, &pin, &dest, ENTRY, REPO).unwrap();
    // The user ran the repo (`node_modules` was born) and removed a file: installing the
    // same tag again is already current and touches nothing, instead of refusing.
    std::fs::remove_file(dest.join("keep.txt")).unwrap();
    std::fs::write(dest.join(".env"), "SECRET=1").unwrap();
    let before = snapshot(&dest);
    assert_eq!(install_pinned(&v1, &pin, &dest, ENTRY, REPO).unwrap(), Pinned::AlreadyCurrent);
    assert_eq!(snapshot(&dest), before);
    // The same for a marker of an older version (a hash but no list of files).
    let mut marker: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dest.join(MARKER_FILE)).unwrap()).unwrap();
    marker.as_object_mut().unwrap().remove("files");
    std::fs::write(dest.join(MARKER_FILE), marker.to_string()).unwrap();
    assert_eq!(install_pinned(&v1, &pin, &dest, ENTRY, REPO).unwrap(), Pinned::AlreadyCurrent);
    assert_eq!(std::fs::read_to_string(dest.join(".env")).unwrap(), "SECRET=1");
    assert_eq!(names(project.path()), ["widget"], "no staging folder is left");
}

#[test]
fn update_replaces_the_old_source_with_the_new_tag_and_is_idle_when_current() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let v1 = archive("widget-v1.0.0", &[("README.md", "one"), ("old.txt", "gone soon")]);
    let v2 = archive("widget-v1.1.0", &[("README.md", "two"), ("new.txt", "fresh")]);
    let (pin1, pin2) = (source("v1.0.0", &v1), source("v1.1.0", &v2));
    install_pinned(&v1, &pin1, &dest, ENTRY, REPO).unwrap();
    // Installing again at the same hash changes nothing; at another hash it points to update.
    assert_eq!(install_pinned(&v1, &pin1, &dest, ENTRY, REPO).unwrap(), Pinned::AlreadyCurrent);
    assert!(install_pinned(&v2, &pin2, &dest, ENTRY, REPO).unwrap_err().contains("update"));

    assert_eq!(update_pinned(&v2, &pin2, &dest, ENTRY, REPO).unwrap(), Pinned::Installed);
    assert_eq!(std::fs::read_to_string(dest.join("README.md")).unwrap(), "two");
    assert!(dest.join("new.txt").is_file());
    assert!(!dest.join("old.txt").exists());
    assert_eq!(marker_tag(&dest).as_deref(), Some("v1.1.0"));
    assert_eq!(names(project.path()), ["widget"]);

    // Already at this tag and hash: nothing is rewritten.
    assert_eq!(update_pinned(&v2, &pin2, &dest, ENTRY, REPO).unwrap(), Pinned::AlreadyCurrent);
}

/// The folder as the disk holds it: every path with its bytes, the marker included.
fn snapshot(dir: &Path) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = crate::ai_install::tree_hashes(dir).unwrap().into_iter().collect();
    found.push(("marker".into(), std::fs::read_to_string(dir.join(MARKER_FILE)).unwrap()));
    found
}

#[test]
fn update_and_elimina_refuse_when_the_user_added_changed_or_removed_a_file() {
    let v1 = archive("widget-v1.0.0", &[("README.md", "one"), ("src/lib.rs", "code")]);
    let v2 = archive("widget-v1.1.0", &[("README.md", "two")]);
    let (pin1, pin2) = (source("v1.0.0", &v1), source("v1.1.0", &v2));
    type Edit = (&'static str, fn(&Path));
    let edits: [Edit; 3] = [
        ("added .env", |d| std::fs::write(d.join(".env"), "SECRET=1").unwrap()),
        ("changed README.md", |d| std::fs::write(d.join("README.md"), "mine").unwrap()),
        ("removed src/lib.rs", |d| std::fs::remove_file(d.join("src/lib.rs")).unwrap()),
    ];
    for (named, edit) in edits {
        let project = tempfile::tempdir().unwrap();
        let dest = project.path().join("widget");
        install_pinned(&v1, &pin1, &dest, ENTRY, REPO).unwrap();
        edit(&dest);
        let before = snapshot(&dest);
        // Same tag as installed, and a newer one: both refuse; Elimina too.
        for error in [
            update_pinned(&v1, &pin1, &dest, ENTRY, REPO).unwrap_err(),
            update_pinned(&v2, &pin2, &dest, ENTRY, REPO).unwrap_err(),
            crate::ai_install::remove_clone(&dest, ENTRY).unwrap_err(),
        ] {
            assert!(error.contains(named) && error.contains("nothing was touched"), "{error}");
        }
        assert_eq!(snapshot(&dest), before, "{named}");
        assert_eq!(names(project.path()), ["widget"], "no staging or old folder is left");
    }
}

#[test]
fn the_refusal_names_the_first_ten_changes_and_counts_the_rest() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let v1 = archive("widget-v1.0.0", &[("README.md", "one")]);
    install_pinned(&v1, &source("v1.0.0", &v1), &dest, ENTRY, REPO).unwrap();
    for n in 0..13 {
        std::fs::write(dest.join(format!("mine-{n:02}.txt")), "x").unwrap();
    }
    let error = update_pinned(&v1, &source("v1.0.0", &v1), &dest, ENTRY, REPO).unwrap_err();
    assert_eq!(error.matches("added mine-").count(), 10, "{error}");
    assert!(error.contains("and 3 more"), "{error}");
}

#[test]
fn an_untouched_folder_updates_and_a_marker_without_a_list_is_refused() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let v1 = archive("widget-v1.0.0", &[("README.md", "one")]);
    let v2 = archive("widget-v1.1.0", &[("README.md", "two")]);
    install_pinned(&v1, &source("v1.0.0", &v1), &dest, ENTRY, REPO).unwrap();
    // Opening a file for reading, or the exec bit, is not a change.
    let _ = std::fs::read(dest.join("README.md")).unwrap();
    assert_eq!(update_pinned(&v2, &source("v1.1.0", &v2), &dest, ENTRY, REPO).unwrap(), Pinned::Installed);
    assert_eq!(std::fs::read_to_string(dest.join("README.md")).unwrap(), "two");
    // The new marker lists the new files, so the next update works too.
    assert_eq!(update_pinned(&v1, &source("v1.0.0", &v1), &dest, ENTRY, REPO).unwrap(), Pinned::Installed);

    // A marker of an older version has a hash but no list: both operations refuse.
    let mut marker: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dest.join(MARKER_FILE)).unwrap()).unwrap();
    marker.as_object_mut().unwrap().remove("files");
    std::fs::write(dest.join(MARKER_FILE), marker.to_string()).unwrap();
    let before = snapshot(&dest);
    for error in
        [update_pinned(&v2, &source("v1.1.0", &v2), &dest, ENTRY, REPO).unwrap_err(), crate::ai_install::remove_clone(&dest, ENTRY).unwrap_err()]
    {
        assert!(error.contains("did not record its files") && error.contains("nothing was touched"), "{error}");
    }
    assert_eq!(snapshot(&dest), before);
    // A marker that can't be read at all is refused the same way.
    std::fs::write(dest.join(MARKER_FILE), "{ not json").unwrap();
    assert!(update_pinned(&v2, &source("v1.1.0", &v2), &dest, ENTRY, REPO).is_err());
    assert_eq!(std::fs::read_to_string(dest.join("README.md")).unwrap(), "one");
}

#[test]
fn a_folder_that_is_not_ours_is_never_installed_over_updated_or_removed() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    std::fs::create_dir(&dest).unwrap();
    std::fs::write(dest.join("mine.txt"), "mine").unwrap();
    let bytes = archive("widget-v1.0.0", &[("README.md", "one")]);
    let pin = source("v1.0.0", &bytes);
    assert!(install_pinned(&bytes, &pin, &dest, ENTRY, REPO).unwrap_err().contains("not this entry's"));
    assert!(update_pinned(&bytes, &pin, &dest, ENTRY, REPO).unwrap_err().contains("not this entry's"));
    assert!(crate::ai_install::remove_clone(&dest, ENTRY).unwrap_err().contains("kept"));
    assert_eq!(std::fs::read_to_string(dest.join("mine.txt")).unwrap(), "mine");

    // Ours for another entry: the same refusals.
    let other = project.path().join("other");
    install_pinned(&bytes, &pin, &other, "ai-other--thing", REPO).unwrap();
    assert!(update_pinned(&bytes, &pin, &other, ENTRY, REPO).is_err());
    assert!(crate::ai_install::remove_clone(&other, ENTRY).is_err());
    assert!(other.join("README.md").is_file());

    // Update needs an install first; it never creates a folder.
    assert!(update_pinned(&bytes, &pin, &project.path().join("absent"), ENTRY, REPO).unwrap_err().contains("install it first"));
    assert!(!project.path().join("absent").exists());
}

#[test]
fn elimina_removes_only_the_marked_folder() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let bytes = archive("widget-v1.0.0", &[("README.md", "one")]);
    install_pinned(&bytes, &source("v1.0.0", &bytes), &dest, ENTRY, REPO).unwrap();
    std::fs::write(project.path().join("neighbour.txt"), "stay").unwrap();
    crate::ai_install::remove_clone(&dest, ENTRY).unwrap();
    assert_eq!(names(project.path()), ["neighbour.txt"]);
}

fn file(path: &str, body: &str) -> (String, tar::EntryType, u32, Vec<u8>, String) {
    (path.into(), tar::EntryType::Regular, 0o644, body.as_bytes().to_vec(), String::new())
}

#[test]
fn hostile_archives_are_refused_and_leave_the_project_as_it_was() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let escape = build(vec![file("widget-v1/ok.txt", "ok"), file("widget-v1/../../evil.txt", "evil")]);
    let absolute = build(vec![file("/tmp/evil-absolute.txt", "evil")]);
    let link = build(vec![("widget-v1/link".into(), tar::EntryType::Symlink, 0o777, vec![], "/etc/passwd".into())]);
    let hard_link =
        build(vec![file("widget-v1/a.txt", "a"), ("widget-v1/b.txt".into(), tar::EntryType::Link, 0o644, vec![], "widget-v1/a.txt".into())]);
    let device = build(vec![("widget-v1/null".into(), tar::EntryType::Char, 0o666, vec![], String::new())]);
    let two_tops = build(vec![file("one/a.txt", "a"), file("two/b.txt", "b")]);
    let hostile = [
        ("escape", escape),
        ("absolute", absolute),
        ("link", link),
        ("hard link", hard_link),
        ("device", device),
        ("two tops", two_tops),
        ("not a tar.gz", b"not an archive".to_vec()),
        ("empty", build(vec![])),
    ];
    for (label, bytes) in hostile {
        let source = source("v1", &bytes);
        assert!(install_pinned(&bytes, &source, &dest, ENTRY, REPO).is_err(), "{label}");
        assert!(names(project.path()).is_empty(), "{label}: left {:?}", names(project.path()));
    }
    assert!(!project.path().parent().unwrap().join("evil.txt").exists());
    assert!(!Path::new("/tmp/evil-absolute.txt").exists());
}

#[test]
fn an_archive_of_too_many_files_is_refused_before_it_is_written() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let many: Vec<_> = (0..=MAX_FILES).map(|n| file(&format!("widget-v1/f{n}"), "")).collect();
    let bytes = build(many);
    let error = install_pinned(&bytes, &source("v1", &bytes), &dest, ENTRY, REPO).unwrap_err();
    assert!(error.contains("too many files"), "{error}");
    assert!(names(project.path()).is_empty());
}

#[test]
fn the_archive_address_is_the_tag_of_a_github_repository_only() {
    let one = source("v1.2.3", b"x");
    for repo in [REPO, "https://github.com/acme/widget/", "https://github.com/acme/widget.git"] {
        assert_eq!(archive_url(repo, &one).unwrap(), "https://codeload.github.com/acme/widget/tar.gz/refs/tags/v1.2.3", "{repo}");
    }
    for repo in [
        "https://gitlab.com/acme/widget",
        "git@github.com:acme/widget",
        "https://github.com/acme",
        "https://github.com/acme/widget/tree/main",
        "/tmp/x",
    ] {
        assert!(archive_url(repo, &one).is_err(), "{repo}");
    }
    // A catalog line pointing anywhere else than its own repository and tag is refused.
    let elsewhere = SourceSpec { archive: "https://codeload.github.com/evil/widget/tar.gz/refs/tags/v1.2.3".into(), ..one.clone() };
    assert!(archive_url(REPO, &elsewhere).is_err());
    let other_host = SourceSpec { archive: "https://example.com/acme/widget/tar.gz/refs/tags/v1.2.3".into(), ..one.clone() };
    assert!(archive_url(REPO, &other_host).is_err());
    assert!(archive_url(REPO, &SourceSpec { sha256: "xyz".into(), ..one.clone() }).is_err());
    // A tag that needs encoding is encoded as one segment.
    let scoped =
        SourceSpec { tag: "pkg/v1@2".into(), archive: "https://codeload.github.com/acme/widget/tar.gz/refs/tags/pkg%2Fv1%402".into(), ..one };
    assert!(archive_url(REPO, &scoped).is_ok());
}

#[test]
fn a_skill_source_is_unpacked_once_and_replaced_by_a_newer_tag() {
    let cache = tempfile::tempdir().unwrap();
    let dest = cache.path().join(ENTRY);
    let v1 = archive("widget-v1", &[("skills/a/SKILL.md", "one")]);
    let v2 = archive("widget-v2", &[("skills/a/SKILL.md", "two")]);
    assert_eq!(ensure_pinned(&v1, &source("v1", &v1), &dest, ENTRY, REPO).unwrap(), Pinned::Installed);
    assert_eq!(ensure_pinned(&v1, &source("v1", &v1), &dest, ENTRY, REPO).unwrap(), Pinned::AlreadyCurrent);
    assert_eq!(ensure_pinned(&v2, &source("v2", &v2), &dest, ENTRY, REPO).unwrap(), Pinned::Installed);
    assert_eq!(std::fs::read_to_string(dest.join("skills/a/SKILL.md")).unwrap(), "two");
    // A wrong hash writes nothing over the good copy.
    let lying = SourceSpec { sha256: "0".repeat(64), ..source("v3", &v1) };
    assert!(ensure_pinned(&v1, &lying, &dest, ENTRY, REPO).unwrap_err().contains("does not match"));
    assert_eq!(std::fs::read_to_string(dest.join("skills/a/SKILL.md")).unwrap(), "two");
}

/// A tar header that announces `size` bytes of `kind` and nothing after it, gzipped: what a
/// hostile archive sends before any data that would have to be read.
fn header_only(kind: tar::EntryType, size: u64, name: &str) -> Vec<u8> {
    let mut header = tar::Header::new_gnu();
    header.set_entry_type(kind);
    header.set_size(size);
    header.set_path(name).unwrap();
    header.set_cksum();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(header.as_bytes()).unwrap();
    gz.finish().unwrap()
}

fn small(files: usize, unpacked: u64, extended: u64) -> Limits {
    Limits { files, unpacked, extended }
}

fn unpack_small(bytes: &[u8], limits: Limits) -> Result<(), String> {
    let to = tempfile::tempdir().unwrap();
    unpack_with(bytes, to.path(), &limits)
}

#[test]
fn a_decompression_bomb_is_cut_at_the_limit_not_unpacked() {
    // 4 MiB of zeros is a few KiB of gzip; the limit is 1 MiB.
    let bomb = build(vec![file("widget-v1/zeros", &"\0".repeat(4 << 20))]);
    assert!(bomb.len() < 64 * 1024, "{}", bomb.len());
    let limits = small(100, 1 << 20, 1024);
    let error = unpack_small(&bomb, limits).unwrap_err();
    assert!(error.contains("too much data"), "{error}");
    // Whatever tar asks for, the stream itself ends at the limit.
    let mut read = 0u64;
    let mut input = stream(&bomb, &limits);
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        match input.read(&mut buf).unwrap() {
            0 => break,
            n => read += n as u64,
        }
    }
    assert_eq!(read, limits.stream());
    assert!(read < 4 << 20);
}

#[test]
fn headers_of_every_kind_count_as_files() {
    let globals: Vec<_> = (0..1000)
        .map(|_| ("pax_global_header".to_string(), tar::EntryType::XGlobalHeader, 0o644, b"20 comment=abcdefgh\n".to_vec(), String::new()))
        .collect();
    let mut entries = globals;
    entries.push(file("widget-v1/a.txt", "a"));
    let bytes = build(entries);
    let error = unpack_small(&bytes, small(100, 1 << 20, 1024)).unwrap_err();
    assert!(error.contains("too many files"), "{error}");
    // The same archive is fine when the limit is not reached.
    assert!(unpack_small(&bytes, small(2000, 1 << 20, 1024)).is_ok());
}

#[test]
fn a_folder_that_carries_data_is_refused() {
    let inflated = build(vec![("widget-v1/".into(), tar::EntryType::Directory, 0o755, vec![b'x'; 8192], String::new())]);
    let error = unpack_small(&inflated, small(100, 1 << 20, 1024)).unwrap_err();
    assert!(error.contains("folder that carries data"), "{error}");
    // A folder with no data is the ordinary case.
    assert!(unpack_small(&archive("widget-v1", &[("a.txt", "a")]), small(100, 1 << 20, 1024)).is_ok());
}

#[test]
fn an_extended_header_over_the_cap_is_refused_before_it_is_read() {
    // The header announces a gigabyte; none of it follows. Refused by the announcement.
    for kind in [tar::EntryType::XHeader, tar::EntryType::XGlobalHeader, tar::EntryType::GNULongName] {
        let bytes = header_only(kind, 1 << 30, "pax_header");
        let to = tempfile::tempdir().unwrap();
        let error = unpack_with(&bytes, to.path(), &LIMITS).unwrap_err();
        assert!(error.contains("extended header that is too large"), "{kind:?}: {error}");
    }
    // A pax header that sets the size of the next entry would make tar and our walk disagree.
    let sized = build(vec![("pax".into(), tar::EntryType::XHeader, 0o644, b"13 size=9999\n".to_vec(), String::new()), file("widget-v1/a.txt", "a")]);
    let error = unpack_small(&sized, small(100, 1 << 20, 1024)).unwrap_err();
    assert!(error.contains("sets a size"), "{error}");
}

#[test]
fn a_hostile_archive_of_the_production_limits_leaves_the_project_as_it_was() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let bytes = header_only(tar::EntryType::XHeader, 1 << 30, "pax_header");
    assert!(install_pinned(&bytes, &source("v1", &bytes), &dest, ENTRY, REPO).is_err());
    assert!(names(project.path()).is_empty());
}

/// Put `bytes` under `dest` as the installed version, return its path.
fn installed(project: &Path) -> PathBuf {
    let dest = project.join("widget");
    let bytes = archive("widget-v1.0.0", &[("README.md", "mine")]);
    install_pinned(&bytes, &source("v1.0.0", &bytes), &dest, ENTRY, REPO).unwrap();
    dest
}

fn swap_parts(project: &Path) -> (tempfile::TempDir, tempfile::TempDir) {
    let staging = tempfile::Builder::new().prefix(".shiftanything-staging-").tempdir_in(project).unwrap();
    std::fs::write(staging.path().join("README.md"), "new").unwrap();
    let old = tempfile::Builder::new().prefix(".shiftanything-old-").tempdir_in(project).unwrap();
    (staging, old)
}

#[test]
fn when_the_swap_and_the_restore_both_fail_the_old_folder_is_kept_and_named() {
    let project = tempfile::tempdir().unwrap();
    let dest = installed(project.path());
    let (staging, old) = swap_parts(project.path());
    let old_path = old.path().join("previous");
    let calls = std::cell::Cell::new(0);
    // The first move (the old one aside) works; the new one in and the old one back are refused.
    let rename = |from: &Path, to: &Path| {
        calls.set(calls.get() + 1);
        if calls.get() == 1 { std::fs::rename(from, to) } else { Err(std::io::Error::other("locked")) }
    };
    let error = swap(staging, old, &dest, None, rename).unwrap_err();
    assert!(error.contains("couldn't put the old one back"), "{error}");
    assert!(error.contains(&old_path.display().to_string()), "{error}");
    assert!(!error.contains("the old one is back"), "{error}");
    // The user's folder is where the error says it is, whole.
    assert_eq!(std::fs::read_to_string(old_path.join("README.md")).unwrap(), "mine");
    assert!(marker_entry(&old_path).is_some());
    assert!(!dest.exists());
    // The staging folder is not left behind.
    assert!(names(project.path()).iter().all(|n| !n.starts_with(".shiftanything-staging-")), "{:?}", names(project.path()));
}

#[test]
fn when_only_the_new_version_fails_to_move_in_the_old_one_is_back_and_nothing_is_left() {
    let project = tempfile::tempdir().unwrap();
    let dest = installed(project.path());
    let (staging, old) = swap_parts(project.path());
    let calls = std::cell::Cell::new(0);
    let rename = |from: &Path, to: &Path| {
        calls.set(calls.get() + 1);
        if calls.get() == 2 { Err(std::io::Error::other("locked")) } else { std::fs::rename(from, to) }
    };
    let error = swap(staging, old, &dest, None, rename).unwrap_err();
    assert!(error.contains("the old one is back"), "{error}");
    assert_eq!(std::fs::read_to_string(dest.join("README.md")).unwrap(), "mine");
    assert_eq!(names(project.path()), ["widget"]);
}

#[test]
fn a_refused_move_into_place_removes_the_staging_folder() {
    let project = tempfile::tempdir().unwrap();
    let (staging, _old) = swap_parts(project.path());
    let staged = staging.path().to_path_buf();
    let error = place(staging, &project.path().join("widget"), |_, _| Err(std::io::Error::other("locked"))).unwrap_err();
    assert!(error.contains("couldn't put"), "{error}");
    assert!(!staged.exists());
    // A move that works keeps the folder, now at its place.
    let (staging, _old2) = swap_parts(project.path());
    let dest = project.path().join("widget");
    place(staging, &dest, |from, to| std::fs::rename(from, to)).unwrap();
    assert_eq!(std::fs::read_to_string(dest.join("README.md")).unwrap(), "new");
}

#[cfg(unix)]
#[test]
fn a_link_at_the_destination_is_never_followed_replaced_or_removed() {
    use std::os::unix::fs::symlink;
    let project = tempfile::tempdir().unwrap();
    let bytes = archive("widget-v1.0.0", &[("README.md", "one")]);
    let pin = source("v1.0.0", &bytes);

    // A broken link: nothing is unpacked, nothing is left, the link stays.
    let broken = project.path().join("broken");
    symlink(project.path().join("nowhere"), &broken).unwrap();
    for result in [install_pinned(&bytes, &pin, &broken, ENTRY, REPO), update_pinned(&bytes, &pin, &broken, ENTRY, REPO)] {
        assert!(result.unwrap_err().contains("is a link"));
    }
    assert!(ensure_pinned(&bytes, &pin, &broken, ENTRY, REPO).is_err());
    assert!(std::fs::symlink_metadata(&broken).unwrap().file_type().is_symlink());
    assert_eq!(names(project.path()), ["broken"]);

    // A link to a folder of ours: its marker is not read through the link, the folder is untouched.
    let real = installed(project.path());
    let link = project.path().join("link");
    symlink(&real, &link).unwrap();
    let newer = archive("widget-v1.1.0", &[("README.md", "two")]);
    assert!(update_pinned(&newer, &source("v1.1.0", &newer), &link, ENTRY, REPO).unwrap_err().contains("is a link"));
    assert!(crate::ai_install::remove_clone(&link, ENTRY).is_err());
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read_to_string(real.join("README.md")).unwrap(), "mine");
}

fn link(path: &str, target: &str) -> (String, tar::EntryType, u32, Vec<u8>, String) {
    (path.into(), tar::EntryType::Symlink, 0o777, vec![], target.into())
}

fn dir(path: &str) -> (String, tar::EntryType, u32, Vec<u8>, String) {
    (path.into(), tar::EntryType::Directory, 0o755, vec![], String::new())
}

#[cfg(unix)]
#[test]
fn relative_links_that_stay_inside_the_folder_are_installed_as_links() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let bytes = build(vec![
        dir("widget-v1/"),
        dir("widget-v1/docs/"),
        dir("widget-v1/skills/"),
        file("widget-v1/README.md", "readme"),
        file("widget-v1/docs/guide.md", "guide"),
        // A link written before its target in the archive, a link up one level, one onto a folder.
        link("widget-v1/docs/readme-link", "../README.md"),
        link("widget-v1/docs/same", "./guide.md"),
        link("widget-v1/skills/docs", "../docs"),
        link("widget-v1/root", "."),
    ]);
    install_pinned(&bytes, &source("v1", &bytes), &dest, ENTRY, REPO).unwrap();
    assert_eq!(std::fs::read_to_string(dest.join("docs/readme-link")).unwrap(), "readme");
    assert_eq!(std::fs::read_to_string(dest.join("docs/same")).unwrap(), "guide");
    assert_eq!(std::fs::read_to_string(dest.join("skills/docs/guide.md")).unwrap(), "guide");
    assert!(std::fs::symlink_metadata(dest.join("docs/readme-link")).unwrap().file_type().is_symlink());
    // Removing the install removes the links and never what they point at.
    crate::ai_install::remove_clone(&dest, ENTRY).unwrap();
    assert!(names(project.path()).is_empty());
}

#[test]
fn links_that_leave_the_folder_or_lead_elsewhere_are_refused_and_leave_the_project_as_it_was() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let base = || vec![dir("widget-v1/"), dir("widget-v1/a/"), file("widget-v1/a/x.txt", "x"), file("widget-v1/top.txt", "top")];
    let with = |extra: Vec<(String, tar::EntryType, u32, Vec<u8>, String)>| {
        let mut all = base();
        all.extend(extra);
        build(all)
    };
    let hostile = [
        ("absolute", with(vec![link("widget-v1/l", "/etc/passwd")])),
        ("absolute inside", with(vec![link("widget-v1/l", "/widget-v1/top.txt")])),
        ("up out of the folder", with(vec![link("widget-v1/l", "../top.txt")])),
        ("up out of a deep folder", with(vec![link("widget-v1/a/l", "../../../x")])),
        ("up and back in by name", with(vec![link("widget-v1/l", "../widget-v1/top.txt")])),
        ("to another link", with(vec![link("widget-v1/one", "top.txt"), link("widget-v1/two", "one")])),
        ("through a link to a folder", with(vec![link("widget-v1/d", "a"), link("widget-v1/l", "d/x.txt")])),
        ("a link inside a link", with(vec![link("widget-v1/d", "a"), link("widget-v1/d/l", "../top.txt")])),
        ("to nothing", with(vec![link("widget-v1/l", "missing.txt")])),
        ("empty target", with(vec![link("widget-v1/l", "")])),
        ("backslash", with(vec![link("widget-v1/l", "a\\x.txt")])),
        ("hard link", with(vec![("widget-v1/h".into(), tar::EntryType::Link, 0o644, vec![], "widget-v1/top.txt".into())])),
        (
            "link to a device entry",
            with(vec![("widget-v1/null".into(), tar::EntryType::Char, 0o666, vec![], String::new()), link("widget-v1/l", "null")]),
        ),
        ("link where a file is", with(vec![link("widget-v1/top.txt", "a/x.txt")])),
    ];
    for (label, bytes) in hostile {
        assert!(install_pinned(&bytes, &source("v1", &bytes), &dest, ENTRY, REPO).is_err(), "{label}");
        assert!(names(project.path()).is_empty(), "{label}: left {:?}", names(project.path()));
    }
}

#[cfg(unix)]
#[test]
fn an_old_folder_that_cannot_be_deleted_after_the_swap_is_named() {
    use std::os::unix::fs::PermissionsExt;
    let project = tempfile::tempdir().unwrap();
    let dest = installed(project.path());
    // A read-only folder inside the old version: its file can't be unlinked (unless root).
    let locked = dest.join("locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::write(locked.join("f"), "x").unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o500)).unwrap();
    let (staging, old) = swap_parts(project.path());
    let left = old.path().join("previous");
    let result = swap(staging, old, &dest, None, |from, to| std::fs::rename(from, to));
    let _ = std::fs::set_permissions(left.join("locked"), std::fs::Permissions::from_mode(0o700));
    if left.exists() {
        assert!(matches!(result, Ok(Swapped::NotDeleted(_))), "{result:?}");
        assert_eq!(std::fs::read_to_string(dest.join("README.md")).unwrap(), "new");
    } else {
        assert!(matches!(result, Ok(Swapped::Clean)), "{result:?}");
    }
}

fn pax(records: &[&str]) -> Vec<u8> {
    let mut body = Vec::new();
    for record in records {
        let mut length = record.len() + 2;
        length += length.to_string().len();
        if (record.len() + 2 + length.to_string().len()).to_string().len() != length.to_string().len() {
            length += 1;
        }
        body.extend(format!("{length} {record}\n").bytes());
    }
    let mut header = tar::Header::new_gnu();
    header.set_entry_type(tar::EntryType::XHeader);
    header.set_size(body.len() as u64);
    header.set_path("PaxHeader").unwrap();
    header.set_cksum();
    let mut raw = header.as_bytes().to_vec();
    raw.extend(&body);
    raw.resize(512 + body.len().div_ceil(512) * 512, 0);
    let mut file = tar::Header::new_gnu();
    file.set_size(0);
    file.set_path("top/a.txt").unwrap();
    file.set_cksum();
    raw.extend(file.as_bytes());
    raw.extend([0u8; 1024]);
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(&raw).unwrap();
    gz.finish().unwrap()
}

#[test]
fn only_a_real_pax_size_key_or_a_sparse_entry_is_refused_not_a_path_that_says_size() {
    let big = Limits { files: 10, unpacked: 1 << 20, extended: 1 << 20 };
    // The path contains " size=" in its value, which is no key.
    assert!(unpack_small(&pax(&["path=top/dir with size=3/a.txt"]), big).is_ok());
    assert!(unpack_small(&pax(&["comment=a size=4 b"]), big).is_ok());
    for hostile in ["size=5", "GNU.sparse.size=9", "GNU.sparse.map=0,1"] {
        let error = unpack_small(&pax(&["path=top/a.txt", hostile]), big).unwrap_err();
        assert!(error.contains("sets a size"), "{hostile}: {error}");
    }
    let sparse = header_only(tar::EntryType::GNUSparse, 0, "top/s");
    assert!(unpack_small(&sparse, big).unwrap_err().contains("sparse"));
}

#[test]
fn a_file_added_between_the_two_checks_stops_the_update_and_the_old_folder_is_back() {
    let project = tempfile::tempdir().unwrap();
    let dest = installed(project.path());
    let v2 = archive("widget-v1.1.0", &[("README.md", "two")]);
    let before = snapshot(&dest);
    // The user's editor saves `.env` after the first comparison, before the old folder is moved aside.
    let late = |d: &Path| std::fs::write(d.join(".env"), "SECRET=1").unwrap();
    let error = update(&v2, &source("v1.1.0", &v2), &dest, ENTRY, REPO, true, &late).unwrap_err();
    assert!(error.contains("added .env") && error.contains("back") && error.contains("nothing was replaced"), "{error}");
    assert!(!error.contains("nothing was touched"), "{error}");
    // The old version and the user's file are where they were, and no new or old folder is left.
    assert_eq!(std::fs::read_to_string(dest.join(".env")).unwrap(), "SECRET=1");
    assert_eq!(std::fs::read_to_string(dest.join("README.md")).unwrap(), "mine");
    std::fs::remove_file(dest.join(".env")).unwrap();
    assert_eq!(snapshot(&dest), before);
    assert_eq!(names(project.path()), ["widget"]);
}

#[test]
fn when_the_second_check_cannot_be_made_the_error_says_so_and_the_old_folder_is_back() {
    let project = tempfile::tempdir().unwrap();
    let dest = installed(project.path());
    let v2 = archive("widget-v1.1.0", &[("README.md", "two")]);
    // A name that is not text makes the comparison itself fail, not find a change.
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let late = |d: &Path| std::fs::write(d.join(std::ffi::OsStr::from_bytes(b"caf\xe9")), "x").unwrap();
        let error = update(&v2, &source("v1.1.0", &v2), &dest, ENTRY, REPO, true, &late).unwrap_err();
        assert!(error.contains("not valid text") && error.contains("could not be checked") && !error.contains("changed while"), "{error}");
        assert_eq!(std::fs::read_to_string(dest.join("README.md")).unwrap(), "mine");
        assert_eq!(names(project.path()), ["widget"]);
    }
}

/// A clone as version 0.28/0.29 left it: a marker with no list of files, and a `.git` folder.
fn old_clone(dest: &Path) {
    std::fs::create_dir_all(dest.join(".git")).unwrap();
    std::fs::write(dest.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    std::fs::write(dest.join("README.md"), "one").unwrap();
    std::fs::write(dest.join(MARKER_FILE), artcraft_launcher_core::ai_install::marker(ENTRY, REPO).to_string()).unwrap();
}

#[test]
fn an_old_clone_is_never_removed_updated_or_written_into_with_or_without_files_of_the_user() {
    let v2 = archive("widget-v1.1.0", &[("README.md", "two")]);
    let pin = source("v1.1.0", &v2);
    for added in [false, true] {
        let project = tempfile::tempdir().unwrap();
        let dest = project.path().join("widget");
        old_clone(&dest);
        if added {
            std::fs::write(dest.join(".env"), "SECRET=1").unwrap();
        }
        let before = snapshot(&dest);
        for error in [
            crate::ai_install::remove_clone(&dest, ENTRY).unwrap_err(),
            update_pinned(&v2, &pin, &dest, ENTRY, REPO).unwrap_err(),
            install_pinned(&v2, &pin, &dest, ENTRY, REPO).unwrap_err(),
        ] {
            assert!(!error.is_empty());
            if !error.contains("use update") {
                assert!(error.contains("earlier version with git") && error.contains(&dest.display().to_string()), "{error}");
            }
        }
        assert_eq!(snapshot(&dest), before, "added: {added}");
        assert_eq!(names(project.path()), ["widget"]);
        // Installa goes to a new folder beside it, which the old one never sees.
        let target = install_dest(&dest, ENTRY).unwrap();
        assert_eq!(target, project.path().join("widget-2"));
        install_pinned(&v2, &pin, &target, ENTRY, REPO).unwrap();
        assert_eq!(install_dest(&dest, ENTRY).unwrap(), project.path().join("widget-3"));
        assert_eq!(snapshot(&dest), before);
    }
}

#[test]
fn an_archive_of_too_many_entries_stays_refused_when_links_make_up_the_count() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let mut all = vec![file("widget-v1/t", "t")];
    all.extend((0..=MAX_FILES).map(|n| link(&format!("widget-v1/l{n}"), "t")));
    let bytes = build(all);
    let error = install_pinned(&bytes, &source("v1", &bytes), &dest, ENTRY, REPO).unwrap_err();
    assert!(error.contains("too many files"), "{error}");
}

#[test]
fn install_dest_keeps_the_folder_when_it_is_not_an_old_clone() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    assert_eq!(install_dest(&dest, ENTRY).unwrap(), dest);
    let v1 = archive("widget-v1.0.0", &[("README.md", "one")]);
    install_pinned(&v1, &source("v1.0.0", &v1), &dest, ENTRY, REPO).unwrap();
    assert_eq!(install_dest(&dest, ENTRY).unwrap(), dest);
}

#[test]
fn a_swap_with_nothing_new_in_the_old_folder_deletes_it() {
    let project = tempfile::tempdir().unwrap();
    let dest = installed(project.path());
    let v2 = archive("widget-v1.1.0", &[("README.md", "two")]);
    let done = update(&v2, &source("v1.1.0", &v2), &dest, ENTRY, REPO, true, &|_| {}).unwrap();
    assert_eq!(done, Pinned::Installed);
    assert_eq!(names(project.path()), ["widget"]);
}

#[cfg(unix)]
#[test]
fn a_link_whose_dotdot_crosses_a_link_is_refused_even_before_its_target() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    // The hostile link comes before its target entries: validation must not depend on order.
    // `a/l` reads `sub/../../evil.txt`, which stays inside only while `a/sub` is a real
    // folder; the archive makes it a link to `..`, so the kernel resolves outside the folder.
    let bytes = build(vec![
        link("widget-v1/a/l", "sub/../../evil.txt"),
        dir("widget-v1/"),
        dir("widget-v1/a/"),
        link("widget-v1/a/sub", ".."),
        file("widget-v1/evil.txt", "evil"),
    ]);
    let error = install_pinned(&bytes, &source("v1", &bytes), &dest, ENTRY, REPO).unwrap_err();
    assert!(error.contains("through another link"), "{error}");
    assert!(names(project.path()).is_empty(), "left {:?}", names(project.path()));
}

#[test]
fn a_link_at_the_sentinel_name_is_refused() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    // The marker is written through `write_atomic`, which follows links: an archive link at
    // the sentinel name would receive the marker instead of the folder. The name stays reserved.
    let bytes = build(vec![dir("widget-v1/"), file("widget-v1/data.txt", "data"), link(&format!("widget-v1/{MARKER_FILE}"), "data.txt")]);
    let error = install_pinned(&bytes, &source("v1", &bytes), &dest, ENTRY, REPO).unwrap_err();
    assert!(error.contains("sentinel"), "{error}");
    assert!(names(project.path()).is_empty(), "left {:?}", names(project.path()));
}
