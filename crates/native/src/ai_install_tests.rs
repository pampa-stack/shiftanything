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
    assert!(text.contains("${API_KEY}") && !text.contains("sk-live"), "{text}");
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
    let git = |args: &[&str], cwd: &Path| {
        std::process::Command::new("git").args(args).current_dir(cwd).output().unwrap()
    };
    assert!(git(&["init", "-q"], &src).status.success());
    assert!(git(&["add", "."], &src).status.success());
    assert!(git(&["-c", "user.email=t@t", "-c", "user.name=t", "commit", "-qm", "x"], &src).status.success());
    let dest = dir.path().join("proj").join("ai-tools").join("y");
    clone_repo(&src.to_string_lossy(), &dest, "ai-x--y").unwrap();
    assert!(dest.join("README.md").is_file());
    assert_eq!(remove_clone(&dest, "ai-other").unwrap_err().contains("kept"), true);
    assert_eq!(remove_clone(&dest, "ai-x--y").unwrap(), Detection::NotInstalled);
    assert!(!dest.exists());
}
