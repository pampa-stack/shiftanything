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
    assert!(backup_path(&path).is_file());
    undo(&path).unwrap();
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
    assert_eq!(remove_clone(&dest, "ai-x--y").unwrap(), Detection::NotInstalled);
    assert!(!dest.exists());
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
    remove_clone(&other, "ai-x--y").unwrap();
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
    assert!(undo(&path).unwrap_err().contains("changed since"));
    assert!(std::fs::read_to_string(&path).unwrap().contains("other"));
}
