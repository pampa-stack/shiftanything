use super::*;
use std::io::Write;

const REPO: &str = "https://github.com/acme/widget";
const ENTRY: &str = "ai-acme--widget";

/// A GitHub-style tag archive: everything under one `<repo>-<tag>/` folder.
fn archive(top: &str, files: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, body) in files {
        let mode = if name.ends_with(".sh") { 0o755 } else { 0o644 };
        let options = zip::write::SimpleFileOptions::default().unix_permissions(mode);
        zip.start_file(format!("{top}/{name}"), options).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn pin(tag: &str, archive: &[u8]) -> RepoPin {
    RepoPin { tag: tag.into(), sha256: bytes_hash(archive) }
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
    let pin = pin("v1.0.0", &bytes);
    assert_eq!(install_pinned(&bytes, &pin, &dest, ENTRY, REPO).unwrap(), Pinned::Installed);
    assert_eq!(std::fs::read_to_string(dest.join("src/main.rs")).unwrap(), "fn main() {}");
    assert!(!dest.join("widget-v1.0.0").exists());
    assert_eq!(marker_entry(&dest).as_deref(), Some(ENTRY));
    assert_eq!(marker_tag(&dest).as_deref(), Some("v1.0.0"));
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
    let wrong = RepoPin { tag: "v1.0.0".into(), sha256: "0".repeat(64) };
    let error = install_pinned(&bytes, &wrong, &dest, ENTRY, REPO).unwrap_err();
    assert!(error.contains("does not match"), "{error}");
    assert!(names(project.path()).is_empty());
    // The same refusal protects an update: the installed folder is untouched.
    let good = pin("v1.0.0", &bytes);
    install_pinned(&bytes, &good, &dest, ENTRY, REPO).unwrap();
    let newer = archive("widget-v1.1.0", &[("README.md", "two")]);
    let lying = RepoPin { tag: "v1.1.0".into(), sha256: good.sha256.clone() };
    assert!(update_pinned(&newer, &lying, &dest, ENTRY, REPO).unwrap_err().contains("does not match"));
    assert_eq!(std::fs::read_to_string(dest.join("README.md")).unwrap(), "one");
}

#[test]
fn update_replaces_the_old_source_with_the_new_tag_and_is_idle_when_current() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let v1 = archive("widget-v1.0.0", &[("README.md", "one"), ("old.txt", "gone soon")]);
    let v2 = archive("widget-v1.1.0", &[("README.md", "two"), ("new.txt", "fresh")]);
    let (pin1, pin2) = (pin("v1.0.0", &v1), pin("v1.1.0", &v2));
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
    let pin = pin("v1.0.0", &bytes);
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
    install_pinned(&bytes, &pin("v1.0.0", &bytes), &dest, ENTRY, REPO).unwrap();
    std::fs::write(project.path().join("neighbour.txt"), "stay").unwrap();
    crate::ai_install::remove_clone(&dest, ENTRY).unwrap();
    assert_eq!(names(project.path()), ["neighbour.txt"]);
}

#[test]
fn hostile_archives_are_refused_and_leave_the_project_as_it_was() {
    let project = tempfile::tempdir().unwrap();
    let dest = project.path().join("widget");
    let escape = {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("widget-v1/ok.txt", options).unwrap();
        zip.write_all(b"ok").unwrap();
        zip.start_file("widget-v1/../../evil.txt", options).unwrap();
        zip.write_all(b"evil").unwrap();
        zip.finish().unwrap().into_inner()
    };
    let link = {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        zip.add_symlink("widget-v1/link", "/etc/passwd", options).unwrap();
        zip.finish().unwrap().into_inner()
    };
    let two_tops = {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("one/a.txt", options).unwrap();
        zip.start_file("two/b.txt", options).unwrap();
        zip.finish().unwrap().into_inner()
    };
    for (label, bytes) in
        [("escape", escape), ("link", link), ("two tops", two_tops), ("not a zip", b"not a zip".to_vec()), ("empty", archive_empty())]
    {
        let pin = pin("v1", &bytes);
        assert!(install_pinned(&bytes, &pin, &dest, ENTRY, REPO).is_err(), "{label}");
        assert!(names(project.path()).is_empty(), "{label}: left {:?}", names(project.path()));
    }
    assert!(!project.path().parent().unwrap().join("evil.txt").exists());
}

fn archive_empty() -> Vec<u8> {
    zip::ZipWriter::new(std::io::Cursor::new(Vec::new())).finish().unwrap().into_inner()
}

#[test]
fn the_archive_address_is_the_tag_of_a_github_repository_only() {
    let pin = RepoPin { tag: "v1.2.3".into(), sha256: "a".repeat(64) };
    for repo in [REPO, "https://github.com/acme/widget/", "https://github.com/acme/widget.git"] {
        assert_eq!(archive_url(repo, &pin).unwrap(), "https://github.com/acme/widget/archive/refs/tags/v1.2.3.zip", "{repo}");
    }
    for repo in [
        "https://gitlab.com/acme/widget",
        "git@github.com:acme/widget",
        "https://github.com/acme",
        "https://github.com/acme/widget/tree/main",
        "/tmp/x",
    ] {
        assert!(archive_url(repo, &pin).is_err(), "{repo}");
    }
    for tag in ["", "../x", "a/b", "-x", "v1?x"] {
        assert!(archive_url(REPO, &RepoPin { tag: tag.into(), sha256: "a".repeat(64) }).is_err(), "{tag}");
    }
    assert!(archive_url(REPO, &RepoPin { tag: "v1".into(), sha256: "xyz".into() }).is_err());
}
