use super::*;
use artcraft_launcher_core::ai_install::{AiTool, Detection, InstallScope, McpSpec};
use std::collections::BTreeMap;

fn roots(dir: &Path) -> AiRoots {
    AiRoots { home: dir.join("home"), config_dir: dir.join("config"), project: Some(dir.join("proj")) }
}

fn spec() -> McpSpec {
    McpSpec { name: "markitdown".into(), command: Some("uvx".into()), args: vec!["markitdown-mcp".into()], url: None, env: vec![] }
}

const TOOLS: [AiTool; 4] = [AiTool::ClaudeCode, AiTool::Codex, AiTool::Cursor, AiTool::VsCode];
const SCOPES: [InstallScope; 2] = [InstallScope::Project, InstallScope::Global];

#[test]
fn install_detect_remove_for_every_tool_and_scope() {
    for tool in TOOLS {
        for scope in SCOPES {
            let dir = tempfile::tempdir().unwrap();
            let r = roots(dir.path());
            assert_eq!(mcp_state(&r, tool, scope, &spec()).unwrap(), Detection::NotInstalled, "{tool:?}/{scope:?}");
            assert_eq!(install_mcp(&r, tool, scope, &spec(), &BTreeMap::new(), false).unwrap(), Detection::Installed);
            assert_eq!(mcp_state(&r, tool, scope, &spec()).unwrap(), Detection::Installed, "{tool:?}/{scope:?}");
            // Idempotent: a second install changes nothing, byte for byte.
            let path = r.config_path(tool, scope).unwrap();
            let before = std::fs::read(&path).unwrap();
            install_mcp(&r, tool, scope, &spec(), &BTreeMap::new(), false).unwrap();
            assert_eq!(std::fs::read(&path).unwrap(), before, "{tool:?}/{scope:?}");
            assert_eq!(remove_mcp(&r, tool, scope, &spec()).unwrap(), Detection::NotInstalled);
            assert_eq!(mcp_state(&r, tool, scope, &spec()).unwrap(), Detection::NotInstalled, "{tool:?}/{scope:?}");
        }
    }
}

#[test]
fn existing_content_and_comments_survive_and_undo_restores() {
    let dir = tempfile::tempdir().unwrap();
    let r = roots(dir.path());
    // JSON: another server and another top-level key survive.
    let path = r.config_path(AiTool::Cursor, InstallScope::Global).unwrap();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, r#"{"mcpServers": {"mine": {"command": "x"}}, "other": 1}"#).unwrap();
    install_mcp(&r, AiTool::Cursor, InstallScope::Global, &spec(), &BTreeMap::new(), false).unwrap();
    let root: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(root["mcpServers"]["mine"]["command"], "x");
    assert_eq!(root["other"], 1);
    assert!(backup_dir(&r).read_dir().unwrap().next().is_some());
    // No backup file ever lands next to the configuration itself. Backups are named
    // `<hash>-<name>-<n>.bak`, so any `.bak` sibling is a leak, whatever precedes it.
    let siblings: Vec<String> =
        std::fs::read_dir(path.parent().unwrap()).unwrap().flatten().filter_map(|e| e.file_name().into_string().ok()).collect();
    assert!(!siblings.iter().any(|n| n.ends_with(".bak")), "{siblings:?}");
    undo(&r, &path, "markitdown").unwrap();
    let root: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert!(root["mcpServers"].get("markitdown").is_none());
    // TOML: a comment and another table survive install and removal.
    let toml_path = r.config_path(AiTool::Codex, InstallScope::Global).unwrap();
    std::fs::create_dir_all(toml_path.parent().unwrap()).unwrap();
    std::fs::write(&toml_path, "# my settings\nmodel = \"gpt\"\n\n[mcp_servers.other]\ncommand = \"y\"\n").unwrap();
    install_mcp(&r, AiTool::Codex, InstallScope::Global, &spec(), &BTreeMap::new(), false).unwrap();
    let text = std::fs::read_to_string(&toml_path).unwrap();
    assert!(text.contains("# my settings") && text.contains("[mcp_servers.other]") && text.contains("[mcp_servers.markitdown]"), "{text}");
    remove_mcp(&r, AiTool::Codex, InstallScope::Global, &spec()).unwrap();
    let text = std::fs::read_to_string(&toml_path).unwrap();
    assert!(text.contains("[mcp_servers.other]") && !text.contains("markitdown"), "{text}");
}

#[test]
fn conflict_and_broken_files_are_left_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let r = roots(dir.path());
    let path = r.config_path(AiTool::ClaudeCode, InstallScope::Global).unwrap();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, r#"{"mcpServers": {"markitdown": {"command": "someone-elses"}}}"#).unwrap();
    assert_eq!(mcp_state(&r, AiTool::ClaudeCode, InstallScope::Global, &spec()).unwrap(), Detection::NameConflict);
    assert!(install_mcp(&r, AiTool::ClaudeCode, InstallScope::Global, &spec(), &BTreeMap::new(), false).is_err());
    assert!(remove_mcp(&r, AiTool::ClaudeCode, InstallScope::Global, &spec()).is_err());
    std::fs::write(&path, "{not json").unwrap();
    assert!(install_mcp(&r, AiTool::ClaudeCode, InstallScope::Global, &spec(), &BTreeMap::new(), false).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{not json");
}

#[test]
fn secret_values_need_explicit_consent() {
    let dir = tempfile::tempdir().unwrap();
    let r = roots(dir.path());
    let mut s = spec();
    s.env = vec!["API_KEY".into()];
    let values = BTreeMap::from([("API_KEY".to_string(), "sk-live-secret".to_string())]);
    assert!(install_mcp(&r, AiTool::Cursor, InstallScope::Global, &s, &values, false).is_err());
    // Without values, only the placeholder name is written.
    install_mcp(&r, AiTool::Cursor, InstallScope::Global, &s, &BTreeMap::new(), false).unwrap();
    let path = r.config_path(AiTool::Cursor, InstallScope::Global).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("${env:API_KEY}") && !text.contains("sk-live"), "{text}");
    remove_mcp(&r, AiTool::Cursor, InstallScope::Global, &s).unwrap();
    install_mcp(&r, AiTool::Cursor, InstallScope::Global, &s, &values, true).unwrap();
    assert!(std::fs::read_to_string(&path).unwrap().contains("sk-live-secret"));
}

#[test]
fn skills_copy_detect_and_remove_only_ours() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    let skill = repo.join("deep-research");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(skill.join("SKILL.md"), "---\nname: deep-research\n---\n").unwrap();
    let r = roots(dir.path());
    let skills = r.skills_dir(AiTool::ClaudeCode, InstallScope::Project).unwrap();
    let done = install_skills(&repo, &[], &skills, "ai-x--y", "https://github.com/x/y").unwrap();
    assert_eq!(done, vec![skills.join("deep-research")]);
    assert_eq!(skill_state(&skills, "deep-research", "ai-x--y"), Detection::Installed);
    assert_eq!(skill_state(&skills, "deep-research", "ai-other"), Detection::NameConflict);
    assert!(remove_skill(&skills, "deep-research", "ai-other").is_err());
    assert_eq!(remove_skill(&skills, "deep-research", "ai-x--y").unwrap(), Detection::NotInstalled);
    // A hand-made folder is never overwritten.
    std::fs::create_dir_all(skills.join("deep-research")).unwrap();
    assert!(install_skills(&repo, &[], &skills, "ai-x--y", "https://github.com/x/y").is_err());
}

#[test]
fn clone_marks_and_removes_only_ours() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("README.md"), "x").unwrap();
    let git = |args: &[&str], cwd: &Path| std::process::Command::new("git").args(args).current_dir(cwd).output().unwrap();
    assert!(git(&["init", "-q"], &src).status.success());
    assert!(git(&["add", "."], &src).status.success());
    assert!(git(&["-c", "user.email=t@t", "-c", "user.name=t", "commit", "-qm", "x"], &src).status.success());
    let dest = dir.path().join("proj").join("ai-tools").join("y");
    clone_repo(&src.to_string_lossy(), &dest, "ai-x--y").unwrap();
    assert!(dest.join("README.md").is_file());
    assert!(remove_clone(&dest, "ai-other").unwrap_err().contains("kept"));
    // A git clone is never deleted by the launcher: the reason is given and the folder stays.
    assert!(remove_clone(&dest, "ai-x--y").unwrap_err().contains("earlier version"));
    assert!(dest.join("README.md").is_file() && dest.join(".git").is_dir());
}

#[test]
fn skill_source_reuses_our_clone_and_keeps_other_folders() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src");
    let skill = src.join("deep-research");
    std::fs::create_dir_all(&skill).unwrap();
    std::fs::write(skill.join("SKILL.md"), "---\nname: deep-research\n---\n").unwrap();
    let git = |args: &[&str], cwd: &Path| std::process::Command::new("git").args(args).current_dir(cwd).output().unwrap();
    assert!(git(&["init", "-q"], &src).status.success());
    assert!(git(&["add", "."], &src).status.success());
    assert!(git(&["-c", "user.email=t@t", "-c", "user.name=t", "commit", "-qm", "x"], &src).status.success());
    let cache = dir.path().join("cache");
    let source = skill_source(&src.to_string_lossy(), &cache, "ai-x--y").unwrap();
    assert!(source.starts_with(&cache));
    assert!(source.join("deep-research").join("SKILL.md").is_file());
    // A second call reuses the marked clone instead of cloning again.
    let again = skill_source(&src.to_string_lossy(), &cache, "ai-x--y").unwrap();
    assert_eq!(again, source);
    // The skills install from that source into a client folder, and removal leaves the cache.
    let r = roots(dir.path());
    let skills = r.skills_dir(AiTool::ClaudeCode, InstallScope::Project).unwrap();
    install_skills(&source, &[], &skills, "ai-x--y", &src.to_string_lossy()).unwrap();
    assert_eq!(skill_state(&skills, "deep-research", "ai-x--y"), Detection::Installed);
    remove_skill(&skills, "deep-research", "ai-x--y").unwrap();
    assert!(source.join("deep-research").join("SKILL.md").is_file());
    // A folder that is not ours is never replaced by the clone.
    let other = cache.join("ai-x--y");
    std::fs::remove_dir_all(&other).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("mine.txt"), "x").unwrap();
    assert!(skill_source(&src.to_string_lossy(), &cache, "ai-x--y").is_err());
    assert!(other.join("mine.txt").is_file());
}

#[test]
fn repo_folder_name_is_the_repos_own_name() {
    assert_eq!(repo_folder_name("https://github.com/x/y"), Some("y"));
    assert_eq!(repo_folder_name("https://github.com/x/y/"), Some("y"));
    assert_eq!(repo_folder_name("https://github.com/x/.."), None);
    assert_eq!(repo_folder_name(""), None);
}

#[test]
fn nested_skill_folders_are_found_and_placeholder_commands_refused() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    let nested = repo.join("skills").join("deep-research");
    std::fs::create_dir_all(&nested).unwrap();
    std::fs::write(nested.join("SKILL.md"), "---\nname: deep-research\n---\n").unwrap();
    let folders = skill_folders(&repo, &[]).unwrap();
    assert_eq!(folders, vec![nested]);

    let r = roots(dir.path());
    let mut s = spec();
    s.command = Some("/path/to/server".into());
    assert!(install_mcp(&r, AiTool::ClaudeCode, InstallScope::Global, &s, &BTreeMap::new(), false).unwrap_err().contains("placeholder"));
}

#[test]
fn undo_refuses_when_the_file_changed_after_our_write() {
    let dir = tempfile::tempdir().unwrap();
    let r = roots(dir.path());
    let path = r.config_path(AiTool::ClaudeCode, InstallScope::Global).unwrap();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "{}").unwrap();
    install_mcp(&r, AiTool::ClaudeCode, InstallScope::Global, &spec(), &BTreeMap::new(), false).unwrap();
    std::fs::write(&path, "{\"mcpServers\": {\"other\": {\"command\": \"x\"}}}").unwrap();
    assert!(undo(&r, &path, "markitdown").unwrap_err().contains("changed since"));
    assert!(std::fs::read_to_string(&path).unwrap().contains("other"));
}

#[test]
fn two_installs_on_one_file_undo_in_reverse_and_only_once_each() {
    let dir = tempfile::tempdir().unwrap();
    let r = roots(dir.path());
    let path = r.config_path(AiTool::ClaudeCode, InstallScope::Global).unwrap();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "{}").unwrap();
    install_mcp(&r, AiTool::ClaudeCode, InstallScope::Global, &spec(), &BTreeMap::new(), false).unwrap();
    let mut second = spec();
    second.name = "other-server".into();
    install_mcp(&r, AiTool::ClaudeCode, InstallScope::Global, &second, &BTreeMap::new(), false).unwrap();
    // Undoing the first entry while the second is newer is refused: B is not touched.
    assert!(undo(&r, &path, "markitdown").unwrap_err().contains("later install"));
    assert_eq!(mcp_state(&r, AiTool::ClaudeCode, InstallScope::Global, &second).unwrap(), Detection::Installed);
    // Undo removes only the second install; the first stays.
    undo(&r, &path, "other-server").unwrap();
    assert_eq!(mcp_state(&r, AiTool::ClaudeCode, InstallScope::Global, &spec()).unwrap(), Detection::Installed);
    assert_eq!(mcp_state(&r, AiTool::ClaudeCode, InstallScope::Global, &second).unwrap(), Detection::NotInstalled);
    // A second undo removes the first; a third has nothing left and refuses.
    undo(&r, &path, "markitdown").unwrap();
    assert_eq!(mcp_state(&r, AiTool::ClaudeCode, InstallScope::Global, &spec()).unwrap(), Detection::NotInstalled);
    assert!(undo(&r, &path, "markitdown").is_err());
    // Backups live in the launcher's folder, never next to the configuration.
    assert!(backup_dir(&r).starts_with(&r.config_dir));
    let stray: Vec<String> = std::fs::read_dir(dir.path().join("home"))
        .unwrap()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".bak"))
        .collect();
    assert!(stray.is_empty(), "{stray:?}");
}

#[test]
fn placeholder_in_url_is_refused_and_clone_hosts_are_limited() {
    let dir = tempfile::tempdir().unwrap();
    let r = roots(dir.path());
    let mut s = spec();
    s.command = None;
    s.url = Some("https://mcp.example.com/mcp".into());
    assert!(install_mcp(&r, AiTool::ClaudeCode, InstallScope::Global, &s, &BTreeMap::new(), false).unwrap_err().contains("placeholder"));
    let dest = dir.path().join("x");
    assert_refused_before_git("https://gitlab.com/x/y", &dest);
    assert_refused_before_git("git@github.com:x/y", &dest);
}

#[test]
fn toml_removal_handles_quoted_dotted_and_inline_forms() {
    for text in [
        "[mcp_servers.\"markitdown\"]\ncommand = \"uvx\"\nargs = [\"markitdown-mcp\"]\n",
        "mcp_servers.markitdown.command = \"uvx\"\nmcp_servers.markitdown.args = [\"markitdown-mcp\"]\n",
        "[mcp_servers]\nmarkitdown = { command = \"uvx\", args = [\"markitdown-mcp\"] }\n",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let r = roots(dir.path());
        let path = r.config_path(AiTool::Codex, InstallScope::Global).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        assert_eq!(mcp_state(&r, AiTool::Codex, InstallScope::Global, &spec()).unwrap(), Detection::Installed, "{text}");
        remove_mcp(&r, AiTool::Codex, InstallScope::Global, &spec()).unwrap();
        assert_eq!(mcp_state(&r, AiTool::Codex, InstallScope::Global, &spec()).unwrap(), Detection::NotInstalled, "{text}");
    }
}

#[test]
fn toml_removal_handles_bare_keys_inside_mcp_servers() {
    for text in [
        "[mcp_servers]\nmarkitdown.command = \"uvx\"\nmarkitdown.args = [\"markitdown-mcp\"]\n",
        "[mcp_servers]\n\"markitdown\".command = \"uvx\"\n\"markitdown\".args = [\"markitdown-mcp\"]\n",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let r = roots(dir.path());
        let path = r.config_path(AiTool::Codex, InstallScope::Global).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        assert_eq!(mcp_state(&r, AiTool::Codex, InstallScope::Global, &spec()).unwrap(), Detection::Installed, "{text}");
        remove_mcp(&r, AiTool::Codex, InstallScope::Global, &spec()).unwrap();
        assert_eq!(mcp_state(&r, AiTool::Codex, InstallScope::Global, &spec()).unwrap(), Detection::NotInstalled, "{text}");
        assert!(!std::fs::read_to_string(&path).unwrap().contains("markitdown"), "{text}");
    }
    // Bare keys under any other table are not this server and are kept.
    let kept = "[profiles.x]\nmarkitdown.command = \"uvx\"\n";
    let out = remove_toml_table(kept, "markitdown");
    assert!(out.contains("markitdown.command"), "{out}");
}

#[cfg(unix)]
#[test]
fn a_symlinked_config_keeps_its_link_and_writes_the_target() {
    let dir = tempfile::tempdir().unwrap();
    let r = roots(dir.path());
    let path = r.config_path(AiTool::Cursor, InstallScope::Global).unwrap();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let target = dir.path().join("real-mcp.json");
    std::fs::write(&target, "{}").unwrap();
    std::os::unix::fs::symlink(&target, &path).unwrap();
    install_mcp(&r, AiTool::Cursor, InstallScope::Global, &spec(), &BTreeMap::new(), false).unwrap();
    assert!(std::fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
    assert!(std::fs::read_to_string(&target).unwrap().contains("markitdown"));
}

#[test]
fn toml_dotted_keys_under_other_tables_are_kept() {
    let text = "[profiles.x]\nmcp_servers.markitdown.command = \"uvx\"\n\n[mcp_servers.markitdown]\ncommand = \"uvx\"\nargs = [\"markitdown-mcp\"]\n";
    let out = remove_toml_table(text, "markitdown");
    assert!(out.contains("[profiles.x]") && out.contains("mcp_servers.markitdown.command"), "{out}");
    assert!(!out.contains("[mcp_servers.markitdown]"), "{out}");
}

#[test]
fn clone_repo_refuses_scp_like_and_other_hosts() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("x");
    // The scp form is not an absolute local path: it is refused by the check, not by a failed `ssh github.com`.
    for repo in ["github.com:x/y", "git@github.com:x/y", "ssh://git@github.com/x/y", "x/y", "../y", "https://github.com.evil.example/x/y"] {
        assert_refused_before_git(repo, &dest);
    }
}

/// The refusal is the check's own message, which git never produces (a clone that ran and failed says `git clone of …`),
/// and nothing was made on disk: a bare `is_err()` would also pass for a clone that went out over the network and failed.
fn assert_refused_before_git(repo: &str, dest: &Path) {
    let error = clone_repo(repo, dest, "ai-x--y").unwrap_err();
    assert_eq!(error, format!("only https://github.com/<owner>/<repo> repositories can be cloned, not {repo}"));
    assert!(!dest.exists(), "{repo} left {} behind", dest.display());
}

#[test]
fn a_local_fixture_is_an_absolute_path_that_exists_as_given() {
    let dir = tempfile::tempdir().unwrap();
    // Absolute: accepted by the check (git then runs on the local folder and fails here, which is a different error).
    let error = clone_repo(&dir.path().join("none").to_string_lossy(), &dir.path().join("dest"), "ai-x--y").unwrap_err();
    assert!(error.starts_with("git clone of "), "{error}");
}

#[test]
fn clone_repo_accepts_only_owner_slash_repo() {
    let dir = tempfile::tempdir().unwrap();
    // Every destination already carries this entry's marker, so a passed validation
    // is enough for `Ok` and no test ever reaches the network: a form the old code
    // accepted (any `https://github.com/…` path) returns `Ok` here, the fix rejects it.
    let marked = |tag: &str| {
        let dest = dir.path().join(tag);
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join(MARKER_FILE), serde_json::json!({"entry": "ai-x--y", "repo": tag}).to_string()).unwrap();
        dest
    };
    for (i, repo) in ["https://github.com/x/y", "https://github.com/x/y/", "https://github.com/x/y.git"].iter().enumerate() {
        assert!(clone_repo(repo, &marked(&format!("ok-{i}")), "ai-x--y").is_ok(), "{repo}");
    }
    for (i, repo) in [
        "https://github.com/x",
        "https://github.com/x/",
        "https://github.com/",
        "https://github.com",
        "https://github.com/x/y/tree/main",
        "https://github.com/x/y/blob/main/README.md",
        "http://github.com/x/y",
        "https://gitlab.com/x/y",
    ]
    .iter()
    .enumerate()
    {
        assert!(clone_repo(repo, &marked(&format!("no-{i}")), "ai-x--y").is_err(), "{repo}");
    }
}

#[cfg(unix)]
#[test]
fn write_atomic_keeps_the_files_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(&path, "{}").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
    crate::paths::write_atomic(&path, b"{ }").unwrap();
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o640);
}

/// A git repository with one committed file and an ignore rule, to clone from.
fn git_source(root: &Path) -> PathBuf {
    let src = root.join("src");
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("README.md"), "x").unwrap();
    std::fs::write(src.join(".gitignore"), "*.log\n").unwrap();
    let git = |args: &[&str]| assert!(std::process::Command::new("git").args(args).current_dir(&src).output().unwrap().status.success());
    git(&["init", "-q"]);
    git(&["add", "."]);
    git(&["-c", "user.email=t@t", "-c", "user.name=t", "commit", "-qm", "x"]);
    src
}

fn names_in(dir: &Path) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    found.sort();
    found
}

/// Every path under `dir`, `.git` included, with its bytes: what the disk holds, to compare before and after.
fn disk(dir: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, at: &Path, out: &mut std::collections::BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(at).unwrap().flatten() {
            let path = entry.path();
            let name = path.strip_prefix(root).unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                out.insert(format!("{name}/"), Vec::new());
                walk(root, &path, out);
            } else {
                out.insert(name, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

/// A clone of an earlier version: git's own clone and the marker that version wrote (no list of files).
fn old_clone(src: &Path, dest: &Path) {
    clone_repo(&src.to_string_lossy(), dest, "ai-x--y").unwrap();
}

#[test]
fn an_old_clone_is_never_removed_whatever_it_holds() {
    let dir = tempfile::tempdir().unwrap();
    let src = git_source(dir.path());
    let proj = dir.path().join("proj");
    let git = |dest: &Path, args: &[&str]| {
        assert!(
            std::process::Command::new("git")
                .args(["-c", "user.email=t@t", "-c", "user.name=t"])
                .args(args)
                .current_dir(dest)
                .output()
                .unwrap()
                .status
                .success()
        )
    };
    type Edit<'a> = Option<&'a dyn Fn(&Path)>;
    let edits: [(&str, Edit); 4] = [
        ("untouched", None),
        ("a file added", Some(&|d| std::fs::write(d.join(".env"), "SECRET=1").unwrap())),
        ("a file changed", Some(&|d| std::fs::write(d.join("README.md"), "mine").unwrap())),
        ("an empty folder added", Some(&|d| std::fs::create_dir(d.join("notes")).unwrap())),
    ];
    for (n, (what, edit)) in edits.into_iter().enumerate() {
        let dest = proj.join(format!("clone-{n}"));
        old_clone(&src, &dest);
        if let Some(edit) = edit {
            edit(&dest);
        }
        let before = (disk(&dest), names_in(&proj));
        let error = remove_clone(&dest, "ai-x--y").unwrap_err();
        assert!(error.contains("earlier version") && error.contains(&dest.display().to_string()), "{what}: {error}");
        assert_eq!((disk(&dest), names_in(&proj)), before, "{what}: nothing changes on disk");
    }
    // A commit that was never pushed is the case git status can't see: the log is the same after.
    let dest = proj.join("committed");
    old_clone(&src, &dest);
    std::fs::write(dest.join("work.txt"), "mine").unwrap();
    git(&dest, &["add", "work.txt"]);
    git(&dest, &["commit", "-qm", "local work"]);
    let log = |d: &Path| std::process::Command::new("git").args(["log", "--oneline"]).current_dir(d).output().unwrap().stdout;
    let (before, log_before) = (disk(&dest), log(&dest));
    assert!(remove_clone(&dest, "ai-x--y").unwrap_err().contains("earlier version"));
    assert_eq!((disk(&dest), log(&dest)), (before, log_before));
    assert!(String::from_utf8_lossy(&log(&dest)).contains("local work"));
}

#[test]
fn a_clone_whose_git_folder_is_gone_cannot_be_proved_ours_and_stays() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("proj").join("y");
    std::fs::create_dir_all(&dest).unwrap();
    std::fs::write(dest.join("mine.txt"), "mine").unwrap();
    std::fs::write(dest.join(MARKER_FILE), marker("ai-x--y", "https://github.com/x/y").to_string()).unwrap();
    let error = remove_clone(&dest, "ai-x--y").unwrap_err();
    assert!(error.contains("nothing was touched"), "{error}");
    assert!(dest.join("mine.txt").is_file());
}

#[test]
fn the_destination_moves_to_a_new_folder_beside_an_old_clone_only() {
    let dir = tempfile::tempdir().unwrap();
    let src = git_source(dir.path());
    let proj = dir.path().join("proj");
    // Free name: its own.
    assert_eq!(repo_destination(&proj, "y", "ai-x--y"), proj.join("y"));
    old_clone(&src, &proj.join("y"));
    assert_eq!(repo_destination(&proj, "y", "ai-x--y"), proj.join("y-2"));
    old_clone(&src, &proj.join("y-2"));
    assert_eq!(repo_destination(&proj, "y", "ai-x--y"), proj.join("y-3"));
    // Another entry's folder at that name is not skipped: the install refuses it, as before.
    assert_eq!(repo_destination(&proj, "y", "ai-other"), proj.join("y"));
}

#[test]
fn folders_left_by_an_unfinished_operation_are_named_and_never_deleted() {
    let dir = tempfile::tempdir().unwrap();
    assert!(leftovers_note(dir.path()).is_none());
    for name in [".shiftanything-removing-aaa", ".shiftanything-old-bbb", ".shiftanything-staging-ccc", "widget"] {
        std::fs::create_dir(dir.path().join(name)).unwrap();
    }
    std::fs::write(dir.path().join(".shiftanything-removing-aaa").join("mine.txt"), "mine").unwrap();
    let note = leftovers_note(dir.path()).unwrap();
    for named in [".shiftanything-removing-aaa", ".shiftanything-old-bbb", ".shiftanything-staging-ccc"] {
        assert!(note.contains(named), "{note}");
    }
    assert!(!note.contains("widget"), "{note}");
    assert_eq!(names_in(dir.path()).len(), 4);
    assert!(dir.path().join(".shiftanything-removing-aaa").join("mine.txt").is_file());
}

#[test]
fn a_skill_without_a_list_of_its_files_is_neither_deleted_nor_installed_over() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    std::fs::create_dir_all(repo.join("deep")).unwrap();
    std::fs::write(repo.join("deep/SKILL.md"), "one").unwrap();
    let skills = dir.path().join("skills");
    install_skills(&repo, &[], &skills, "ai-x--y", "https://github.com/x/y").unwrap();
    // As version 0.28/0.29 left it: the marker has no list, and the user has edited SKILL.md.
    let skill = skills.join("deep");
    std::fs::write(skill.join(MARKER_FILE), marker("ai-x--y", "https://github.com/x/y").to_string()).unwrap();
    std::fs::write(skill.join("SKILL.md"), "mine").unwrap();
    for error in
        [remove_skill(&skills, "deep", "ai-x--y").unwrap_err(), install_skills(&repo, &[], &skills, "ai-x--y", "https://github.com/x/y").unwrap_err()]
    {
        assert!(error.contains("did not record its files") && error.contains("nothing was touched") && error.contains("yourself"), "{error}");
    }
    assert_eq!(std::fs::read_to_string(skill.join("SKILL.md")).unwrap(), "mine");
    assert_eq!(names_in(&skills), ["deep"]);
}

#[test]
fn a_skill_changed_by_the_user_is_kept_and_an_untouched_one_is_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path().join("repo");
    std::fs::create_dir_all(repo.join("deep")).unwrap();
    std::fs::write(repo.join("deep/SKILL.md"), "one").unwrap();
    let skills = dir.path().join("skills");
    install_skills(&repo, &[], &skills, "ai-x--y", "https://github.com/x/y").unwrap();
    install_skills(&repo, &[], &skills, "ai-x--y", "https://github.com/x/y").unwrap();
    std::fs::write(skills.join("deep/SKILL.md"), "mine").unwrap();
    let error = remove_skill(&skills, "deep", "ai-x--y").unwrap_err();
    assert!(error.contains("changed SKILL.md"), "{error}");
    assert!(install_skills(&repo, &[], &skills, "ai-x--y", "https://github.com/x/y").is_err());
    assert_eq!(std::fs::read_to_string(skills.join("deep/SKILL.md")).unwrap(), "mine");
}

#[test]
fn a_marker_that_cannot_be_read_stops_the_removal() {
    let dir = tempfile::tempdir().unwrap();
    let src = git_source(dir.path());
    let dest = dir.path().join("proj").join("y");
    clone_repo(&src.to_string_lossy(), &dest, "ai-x--y").unwrap();
    // Unreadable as JSON: the folder is no longer ours by entry, so it is kept either way.
    std::fs::write(dest.join(MARKER_FILE), "{ not json").unwrap();
    assert!(remove_clone(&dest, "ai-x--y").is_err());
    // A marker that names the entry but whose list is not a list of hashes is refused by its own words.
    std::fs::write(dest.join(MARKER_FILE), r#"{"entry":"ai-x--y","files":[1,2]}"#).unwrap();
    let error = remove_clone(&dest, "ai-x--y").unwrap_err();
    assert!(error.contains("not readable") && error.contains("nothing was touched"), "{error}");
    assert!(dest.join("README.md").is_file());
}

/// A pinned folder as the install writes it: one file and its marker with the list.
fn pinned_folder(dir: &Path) -> PathBuf {
    let dest = dir.join("proj").join("widget");
    std::fs::create_dir_all(&dest).unwrap();
    std::fs::write(dest.join("README.md"), "one").unwrap();
    let mut marked = marker("ai-x--y", "https://github.com/x/y");
    marked["files"] = serde_json::to_value(tree_hashes(&dest).unwrap()).unwrap();
    std::fs::write(dest.join(MARKER_FILE), marked.to_string()).unwrap();
    dest
}

#[test]
fn an_empty_folder_a_link_or_a_pipe_added_by_the_user_is_a_change() {
    let dir = tempfile::tempdir().unwrap();
    let dest = pinned_folder(dir.path());
    remove_checked(&pinned_folder(&dir.path().join("other")), Folder::Repo, &|_| {}).unwrap();
    std::fs::create_dir(dest.join("notes")).unwrap();
    let error = remove_clone(&dest, "ai-x--y").unwrap_err();
    assert!(error.contains("added notes"), "{error}");
    std::fs::remove_dir(dest.join("notes")).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/nowhere", dest.join("shortcut")).unwrap();
        assert!(remove_clone(&dest, "ai-x--y").unwrap_err().contains("added shortcut"));
        std::fs::remove_file(dest.join("shortcut")).unwrap();
        // A pipe would block a read: it is refused by name, without being opened.
        if std::process::Command::new("mkfifo").arg(dest.join("pipe")).status().is_ok_and(|s| s.success()) {
            let error = remove_clone(&dest, "ai-x--y").unwrap_err();
            assert!(error.contains("not a regular file"), "{error}");
            std::fs::remove_file(dest.join("pipe")).unwrap();
        }
        // A name that is not text is refused, not merged with another by a lossy conversion.
        use std::os::unix::ffi::OsStrExt;
        std::fs::write(dest.join(std::ffi::OsStr::from_bytes(b"caf\xe9")), "x").unwrap();
        assert!(remove_clone(&dest, "ai-x--y").unwrap_err().contains("not valid text"));
        std::fs::remove_file(dest.join(std::ffi::OsStr::from_bytes(b"caf\xe9"))).unwrap();
    }
    remove_clone(&dest, "ai-x--y").unwrap();
}

#[test]
fn names_are_compared_before_any_file_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let dest = pinned_folder(dir.path());
    std::fs::write(dest.join("README.md"), "changed too").unwrap();
    std::fs::write(dest.join(".env"), "x").unwrap();
    let error = remove_clone(&dest, "ai-x--y").unwrap_err();
    assert!(error.contains("added .env") && !error.contains("changed README.md"), "{error}");
}

#[test]
fn a_file_that_appears_between_the_check_and_the_delete_is_not_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let dest = pinned_folder(dir.path());
    let proj = dest.parent().unwrap().to_path_buf();
    // The user's editor saves a file after the first check, before the folder is moved aside.
    let error = remove_checked(&dest, Folder::Repo, &|d| std::fs::write(d.join("draft.md"), "mine").unwrap()).unwrap_err();
    assert!(error.contains("added draft.md") && error.contains("put back") && !error.contains("nothing was touched"), "{error}");
    assert_eq!(std::fs::read_to_string(dest.join("draft.md")).unwrap(), "mine");
    assert!(dest.join("README.md").is_file() && dest.join(MARKER_FILE).is_file());
    assert_eq!(names_in(&proj), ["widget"], "no folder set aside is left behind");
    // Without the late file it goes, and nothing is left beside it.
    std::fs::remove_file(dest.join("draft.md")).unwrap();
    remove_checked(&dest, Folder::Repo, &|_| {}).unwrap();
    assert!(names_in(&proj).is_empty());
}

#[test]
fn a_link_at_the_folder_is_kept_by_the_removal() {
    let dir = tempfile::tempdir().unwrap();
    let real = pinned_folder(dir.path());
    let link = dir.path().join("proj").join("link");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&real, &link).unwrap();
        assert!(remove_checked(&link, Folder::Repo, &|_| {}).unwrap_err().contains("is a link"));
        assert!(real.join("README.md").is_file());
    }
    let _ = (real, link);
}

/// A check that can't be made is not «the folder changed»: the message says what is true, and the
/// folder is put back.
#[cfg(unix)]
#[test]
fn a_second_check_that_fails_says_so_and_puts_the_folder_back() {
    let dir = tempfile::tempdir().unwrap();
    let dest = pinned_folder(dir.path());
    let proj = dest.parent().unwrap().to_path_buf();
    let pipe = |d: &Path| assert!(std::process::Command::new("mkfifo").arg(d.join("pipe")).status().unwrap().success());
    let error = remove_checked(&dest, Folder::Repo, &pipe).unwrap_err();
    assert!(error.contains("could not be checked again") && error.contains("put back"), "{error}");
    assert!(!error.contains("changed while") && !error.contains("nothing was touched"), "{error}");
    assert!(dest.join("README.md").is_file() && dest.join("pipe").exists());
    assert_eq!(names_in(&proj), ["widget"]);
}
