//! Live proof of the AI install engine (#211) on Linux: write one catalog entry into a fake HOME,
//! then let the real `claude mcp list` / `codex mcp list` read it back. The crate tests prove the
//! writes with temporary folders; this example is the half that needs the actual clients.
//!
//! ```text
//! cargo run -p artcraft-launcher-native --example ai_install_live -- \
//!     install <home> <entry-id> <project|global> <project-dir-or-empty> <tools-csv>
//! HOME=<home> claude mcp list
//! HOME=<home> codex mcp list
//! ```
//!
//! `remove` and `undo` take the same arguments minus the tools. Everything stays under `<home>`
//! and the chosen project directory: never the real user configuration.

use artcraft_launcher_core::ai_catalog;
use artcraft_launcher_core::ai_install::{self, AiTool, InstallScope};
use artcraft_launcher_native::ai_install::{
    AiRoots, install_mcp, install_skills, mcp_state, remove_mcp, remove_skill, repo_destination, repo_folder_name, undo,
};
use sha2::Digest;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Download the archive of `entry_id`'s fixed tag and say, before anything is written, the hash the
/// catalog expects and the one that arrived.
fn fetch_checked(entry: &ai_catalog::Entry, source: &ai_install::SourceSpec) -> Result<Vec<u8>, String> {
    let http = artcraft_launcher_native::http::Http::new()?;
    let archive = artcraft_launcher_native::ai_install_pinned::fetch_archive(&http, &entry.repo, source)?;
    let received = format!("{:x}", sha2::Sha256::digest(&archive));
    println!(
        "{} tag {}: expected {} received {received} ({} bytes, catalog says {})",
        entry.id,
        source.tag,
        source.sha256,
        archive.len(),
        source.bytes
    );
    Ok(archive)
}

fn tool(id: &str) -> Result<AiTool, String> {
    AiTool::ALL.into_iter().find(|tool| tool.program_id() == id).ok_or_else(|| format!("unknown tool {id}"))
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [action, home, entry_id, scope, project, tools] = args.as_slice() else {
        return Err(
            "usage: ai_install_live <install|update|remove|undo> <home> <entry-id> <project|global> <project-dir-or-empty> <tools-csv>".into()
        );
    };
    let home = PathBuf::from(home);
    let config_dir = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else if cfg!(windows) {
        home.join("AppData/Roaming")
    } else {
        home.join(".config")
    };
    let project = if project.is_empty() { None } else { Some(PathBuf::from(project)) };
    let scope = match scope.as_str() {
        "project" => InstallScope::Project,
        "global" => InstallScope::Global,
        other => return Err(format!("unknown scope {other}")),
    };
    let roots = AiRoots { home: home.clone(), config_dir, project: project.clone() };
    let entry = ai_catalog::entry(entry_id).ok_or("unknown AI entry")?;
    // A repository can always be taken away; installing it needs its fixed tag and hash.
    let spec = ai_install::install_spec(entry_id);
    let need = || spec.ok_or("entry has no installation");
    let tools: Vec<AiTool> = if tools.is_empty() { Vec::new() } else { tools.split(',').map(tool).collect::<Result<_, _>>()? };
    match action.as_str() {
        "install" => match entry.kind.as_str() {
            "mcp" => {
                let mcp = need()?.mcp.as_ref().ok_or("no verified MCP command")?;
                for tool in &tools {
                    install_mcp(&roots, *tool, scope, mcp, &BTreeMap::new(), false)?;
                    println!("{} {:?} -> {}", tool.program_id(), mcp_state(&roots, *tool, scope, mcp)?, roots.config_path(*tool, scope)?.display());
                }
            }
            "skill" => {
                let fixed = need()?.source.as_ref().ok_or("this skill has no fixed tag with a checked hash")?;
                let source = home.join(".cache/ai-install-live").join(entry_id);
                let archive = fetch_checked(entry, fixed)?;
                artcraft_launcher_native::ai_install_pinned::ensure_pinned(&archive, fixed, &source, entry_id, &entry.repo)?;
                for tool in &tools {
                    let dir = roots.skills_dir(*tool, scope)?;
                    for folder in install_skills(&source, &need()?.skills, &dir, entry_id, &entry.repo)? {
                        println!("{} skill -> {}", tool.program_id(), folder.display());
                    }
                }
            }
            "repo" => {
                let project = project.as_ref().ok_or("a repo install needs a project directory")?;
                let name = repo_folder_name(&entry.repo).ok_or("no folder name")?;
                // An old git clone of this entry is never written to: the install goes beside it.
                let dest = repo_destination(project, name, entry_id);
                let fixed = need()?.source.as_ref().ok_or("this repository has no fixed tag with a checked hash")?;
                let archive = fetch_checked(entry, fixed)?;
                artcraft_launcher_native::ai_install_pinned::install_pinned(&archive, fixed, &dest, entry_id, &entry.repo)?;
                println!("repo {} ({}) -> {}", fixed.tag, fixed.sha256, dest.display());
            }
            other => return Err(format!("unknown kind {other}")),
        },
        // Aggiorna of a repository to the catalog's tag: refuses, with nothing touched, when the user changed the folder.
        "update" => {
            let project = project.as_ref().ok_or("a repo update needs the project directory")?;
            let name = repo_folder_name(&entry.repo).ok_or("no folder name")?;
            let fixed = need()?.source.as_ref().ok_or("this repository has no fixed tag with a checked hash")?;
            let archive = fetch_checked(entry, fixed)?;
            // The folder we installed; when only an old git clone is there, it is the one named, and refused.
            let first = project.join(name);
            let found = repo_destination(project, name, entry_id);
            let dest = if found != first && !found.exists() { first } else { found };
            let done = artcraft_launcher_native::ai_install_pinned::update_pinned(&archive, fixed, &dest, entry_id, &entry.repo)?;
            println!("repo update: {done:?}");
        }
        "remove" => match entry.kind.as_str() {
            "mcp" => {
                let mcp = need()?.mcp.as_ref().ok_or("no verified MCP command")?;
                for tool in &tools {
                    remove_mcp(&roots, *tool, scope, mcp)?;
                    println!("{} removed", tool.program_id());
                }
            }
            "skill" => {
                for tool in &tools {
                    let dir = roots.skills_dir(*tool, scope)?;
                    for name in artcraft_launcher_native::ai_install::installed_skill_names(&dir, entry_id) {
                        remove_skill(&dir, &name, entry_id)?;
                        println!("{} skill {name} removed", tool.program_id());
                    }
                }
            }
            "repo" => {
                let project = project.as_ref().ok_or("a repo removal needs the project directory")?;
                let name = repo_folder_name(&entry.repo).ok_or("no folder name")?;
                artcraft_launcher_native::ai_install::remove_clone(&project.join(name), entry_id)?;
                println!("repo removed");
            }
            other => return Err(format!("unknown kind {other}")),
        },
        "undo" => {
            for tool in &tools {
                let path = roots.config_path(*tool, scope)?;
                let owner = need()?.mcp.as_ref().map(|m| m.name.clone()).unwrap_or_default();
                undo(&roots, &path, &owner)?;
                println!("{} undone ({})", tool.program_id(), path.display());
            }
        }
        other => return Err(format!("unknown action {other}")),
    }
    Ok(())
}
