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

    // Already at this tag and hash: nothing is rewritten, so a file the user added stays.
    std::fs::write(dest.join("mine.txt"), "notes").unwrap();
    assert_eq!(update_pinned(&v2, &pin2, &dest, ENTRY, REPO).unwrap(), Pinned::AlreadyCurrent);
    assert!(dest.join("mine.txt").is_file());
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
