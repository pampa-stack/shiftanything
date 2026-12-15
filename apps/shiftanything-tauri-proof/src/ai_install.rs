//! One-click installation of AI catalog entries (#211): the window's registered commands.
//!
//! Deterministic writes through [`artcraft_launcher_native::ai_install`]; the «dove installare»
//! dialog is the confirmation the design asks for, and the same commands are the whole surface:
//! nothing here runs an agent or a shell. Roots resolve through `dirs`, which the isolated
//! verification profile redirects to its own home, and the containment check below refuses any
//! root outside that profile. The launcher remembers what it installed in its own private
//! `ai-installs.json`; the client's own files stay the source of truth for «già installato».

use artcraft_launcher_core::ai_catalog;
use artcraft_launcher_core::ai_install::{self, AiRecord, AiTool, Detection, InstallScope};
use artcraft_launcher_native::ai_install::{
    self as native, AiRoots, install_mcp, install_skills, installed_skill_names, mcp_state, remove_clone, remove_mcp, remove_skill, repo_folder_name,
    undo,
};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::session::NativeState;

/// One thing the launcher installed: shared with headless AI automation (`crates/core`).
pub type Record = AiRecord;

/// What one command did: the records it added or removed, and the errors of the parts that
/// failed. A partial failure keeps what succeeded and says so; the window shows both.
/// `state` is the backend's own one-line verdict (an update that kept `.shiftanything-old-*`
/// says so here instead of a plain «aggiornato»); `notes` is what else the user should know.
#[derive(Default, Serialize)]
pub struct Outcome {
    pub installed: Vec<Record>,
    pub removed: Vec<Record>,
    pub errors: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub state: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// The window-facing outcome of an Aggiorna: the backend's `state` and `notes` are kept, so an
/// update that could not delete the old folder (`InstalledOldKept`) is never reported as a
/// plain «aggiornato».
fn outcome_from_update(done: artcraft_launcher_native::ai_automation::AiOutcome) -> Outcome {
    Outcome { installed: done.installed, removed: done.removed, errors: done.errors, state: done.state, notes: done.notes }
}

#[derive(Serialize)]
pub struct ToolView {
    pub id: String,
    pub name: String,
    pub found: bool,
    pub state: &'static str,
    /// The file or folder this client reads, relative to the project or the home: the window's
    /// «Cosa succede» says it in one sentence.
    pub file: String,
}

#[derive(Serialize)]
pub struct RecordView {
    #[serde(flatten)]
    pub record: Record,
    pub live: &'static str,
    /// The tag and archive hash a repository folder was installed from (its marker), when known.
    pub tag: Option<String>,
    pub sha256: Option<String>,
    /// The catalog pins another tag or hash than the one installed: Aggiorna has something to do.
    pub update: bool,
}

/// The fixed tag and hash a repository entry installs from, shown in the confirmation.
#[derive(Serialize)]
pub struct PinView {
    pub tag: String,
    pub sha256: String,
}

/// The installed tag and hash of a repository record and whether the catalog pins something else.
fn repo_versions(record: &Record) -> (Option<String>, Option<String>, bool) {
    if record.kind != "repo" {
        return (None, None, false);
    }
    let dir = Path::new(&record.path);
    let (tag, sha) = (artcraft_launcher_native::ai_install_pinned::marker_tag(dir), artcraft_launcher_native::ai_install_pinned::marker_sha256(dir));
    let source = ai_install::install_spec(&record.entry).and_then(|spec| spec.source.as_ref());
    // A marker without a recorded hash (a 0.28/0.29 clone) or a vanished folder is never
    // «Aggiorna»: there is nothing the update could compare against.
    let update = dir.is_dir() && sha.as_deref().is_some_and(|sha| source.is_some_and(|source| sha != source.sha256.as_str()));
    (tag, sha, update)
}

#[derive(Serialize)]
pub struct Overview {
    pub entry: String,
    pub name: String,
    pub kind: String,
    pub repo: String,
    pub installable: bool,
    /// Repositories only: the tag and hash the install would fetch.
    pub pin: Option<PinView>,
    pub env: Vec<String>,
    pub tools: Vec<ToolView>,
    pub recorded: Vec<RecordView>,
    pub lifecycle_enabled: bool,
    pub isolated_profile: bool,
    /// `None` without a project folder; otherwise whether it can be written.
    pub project_ok: Option<bool>,
}

fn label(state: Detection) -> &'static str {
    match state {
        Detection::NotInstalled => "not_installed",
        Detection::Installed => "installed",
        Detection::NameConflict => "conflict",
    }
}

/// The profile facts a command needs, taken under the lock and released before any file work:
/// a clone can take seconds and must not hold the snapshot lock.
fn profile(state: &Mutex<NativeState>) -> Result<(bool, bool, PathBuf), String> {
    let state = state.lock().map_err(|e| e.to_string())?;
    Ok((state.lifecycle_enabled(), state.isolated_profile(), state.diagnostics.clone()))
}

fn roots_for(isolated: bool, root: &Path, project: Option<PathBuf>) -> Result<AiRoots, String> {
    let roots = AiRoots::system(project).ok_or("this computer has no home directory")?;
    if isolated {
        let home = root.join("home");
        if !roots.home.starts_with(&home) || !roots.config_dir.starts_with(&home) {
            return Err("AI install roots escaped the verification profile".into());
        }
    }
    Ok(roots)
}

/// Confined automation roots for this launcher profile, reused by the bridge consumer and local API.
pub fn automation_roots(isolated: bool, root: &Path) -> Result<artcraft_launcher_native::ai_automation::AiAutomationRoots, String> {
    let roots = roots_for(isolated, root, None)?;
    let bound = if isolated {
        root.to_path_buf()
    } else {
        let home = roots.home.canonicalize().unwrap_or_else(|_| roots.home.clone());
        let root_real = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let cfg_real = roots.config_dir.canonicalize().unwrap_or_else(|_| roots.config_dir.clone());
        if root_real.starts_with(&home) && cfg_real.starts_with(&home) { home } else { return Err("profile directories escaped home".into()) }
    };
    artcraft_launcher_native::ai_automation::AiAutomationRoots::new(roots.home, roots.config_dir, root.to_path_buf(), bound.clone(), bound)
}

/// A chosen project folder: absolute, real, a directory, and inside the user's home, so a
/// project-scope write can never land in a system folder. Canonicalized so a symlink cannot
/// move the write somewhere else after the check.
fn validate_project(project: Option<&str>) -> Result<Option<PathBuf>, String> {
    let Some(text) = project else { return Ok(None) };
    let home = AiRoots::system(None).and_then(|r| r.home.canonicalize().ok()).ok_or("this computer has no home directory")?;
    validate_project_in(Some(text), &home).map(Some)
}

/// [`validate_project`] against a given home, so tests never touch the real one.
fn validate_project_in(project: Option<&str>, home: &Path) -> Result<PathBuf, String> {
    let text = project.ok_or("no project folder chosen")?;
    let path = PathBuf::from(text);
    if !path.is_absolute() {
        return Err("the project folder must be an absolute path".into());
    }
    let real = path.canonicalize().map_err(|e| format!("the project folder cannot be read ({e})"))?;
    if !real.is_dir() {
        return Err("the project folder is not a directory".into());
    }
    let home = home.canonicalize().unwrap_or_else(|_| home.to_path_buf());
    if !real.starts_with(&home) {
        return Err("the project folder must be inside your home folder".into());
    }
    Ok(real)
}

fn writable(dir: &Path) -> bool {
    tempfile::Builder::new().prefix(".ai-").tempfile_in(dir).is_ok()
}

fn records_path(root: &Path) -> PathBuf {
    root.join("ai-installs.json")
}

fn load_records(root: &Path) -> Result<Vec<Record>, String> {
    let path = records_path(root);
    match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| format!("ai-installs.json is not readable ({e})")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("couldn't read {} ({e})", path.display())),
    }
}

fn save_records(root: &Path, records: &[Record]) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(records).map_err(|e| e.to_string())?;
    artcraft_launcher_native::paths::write_atomic(&records_path(root), &bytes)
}

fn push_record(records: &mut Vec<Record>, record: Record) {
    if !records.contains(&record) {
        records.push(record);
    }
}

/// Whether a client is on this computer: its own folder under the profile roots, or its
/// executable on PATH. Presence only — nothing inside a client's configuration is read here.
fn tool_found(roots: &AiRoots, tool: AiTool) -> bool {
    let folder = match tool {
        AiTool::ClaudeCode => roots.home.join(".claude"),
        AiTool::Codex => roots.home.join(".codex"),
        AiTool::Cursor => roots.home.join(".cursor"),
        AiTool::VsCode => roots.config_dir.join("Code"),
    };
    if folder.exists() || (tool == AiTool::ClaudeCode && roots.home.join(".claude.json").exists()) {
        return true;
    }
    let name = match tool {
        AiTool::ClaudeCode => "claude",
        AiTool::Codex => "codex",
        AiTool::Cursor => "cursor",
        AiTool::VsCode => "code",
    };
    let Some(paths) = std::env::var_os("PATH") else { return false };
    std::env::split_paths(&paths).any(|dir| {
        let candidate = dir.join(name);
        let Ok(metadata) = std::fs::metadata(&candidate) else { return false };
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
        }
        #[cfg(not(unix))]
        {
            metadata.is_file()
        }
    })
}

fn program_name(id: &str) -> String {
    ai_catalog::programs().ok().and_then(|p| p.programs.iter().find(|p| p.id == id).map(|p| p.name.clone())).unwrap_or_else(|| id.to_string())
}

/// The live state of one record: the client's own file or folder is the source of truth.
fn record_live(isolated: bool, root: &Path, record: &Record) -> Detection {
    let project = record.project.as_ref().map(PathBuf::from);
    let Ok(roots) = roots_for(isolated, root, project) else { return Detection::NotInstalled };
    match record.kind.as_str() {
        "mcp" => {
            let Some(tool) = record.tool else { return Detection::NotInstalled };
            let Some(spec) = ai_install::install_spec(&record.entry).and_then(|s| s.mcp.as_ref()) else { return Detection::NotInstalled };
            mcp_state(&roots, tool, record.scope, spec).unwrap_or(Detection::NotInstalled)
        }
        "skill" => {
            let Some(tool) = record.tool else { return Detection::NotInstalled };
            let Ok(dir) = roots.skills_dir(tool, record.scope) else { return Detection::NotInstalled };
            let name = Path::new(&record.path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            native::skill_state(&dir, &name, &record.entry)
        }
        "repo" => {
            let dest = Path::new(&record.path);
            if !dest.exists() {
                return Detection::NotInstalled;
            }
            let text = std::fs::read_to_string(dest.join(ai_install::MARKER_FILE)).unwrap_or_default();
            let entry =
                serde_json::from_str::<serde_json::Value>(&text).ok().and_then(|v| v.get("entry").and_then(|e| e.as_str()).map(str::to_owned));
            if entry.as_deref() == Some(record.entry.as_str()) { Detection::Installed } else { Detection::NameConflict }
        }
        _ => Detection::NotInstalled,
    }
}

/// The button state of every installable entry: installed when any recorded install is still
/// live in its client. One call for the whole section.
#[tauri::command]
pub fn ai_install_states(state: tauri::State<'_, Mutex<NativeState>>) -> Result<BTreeMap<String, bool>, String> {
    let (_, isolated, root) = profile(&state)?;
    let records = load_records(&root)?;
    let mut states = BTreeMap::new();
    for entry in ai_catalog::catalog().map_err(str::to_owned)?.entries.iter() {
        if ai_install::install_spec(&entry.id).is_some() {
            states.insert(entry.id.clone(), false);
        }
    }
    for record in &records {
        if !states.contains_key(&record.entry) {
            continue;
        }
        if record_live(isolated, &root, record) == Detection::Installed {
            states.insert(record.entry.clone(), true);
        }
    }
    Ok(states)
}

/// The repository entries whose installed folder is behind the catalog's pinned tag: the card
/// button says «Aggiorna» for them.
#[tauri::command]
pub fn ai_update_states(state: tauri::State<'_, Mutex<NativeState>>) -> Result<BTreeMap<String, bool>, String> {
    let (_, _, root) = profile(&state)?;
    let mut updates = BTreeMap::new();
    for record in load_records(&root)? {
        if repo_versions(&record).2 {
            updates.insert(record.entry.clone(), true);
        }
    }
    Ok(updates)
}

/// Aggiorna: bring the recorded repository folder to the tag and hash the catalog pins now. It goes
/// through the same confined request the headless interface uses, so both do the same thing.
/// Asynchronous with the download and unpacking on a blocking thread, so the window never freezes.
#[tauri::command]
pub async fn ai_update(entry_id: String, project: Option<String>, state: tauri::State<'_, Mutex<NativeState>>) -> Result<Outcome, String> {
    let (enabled, isolated, root) = profile(&state)?;
    if !enabled {
        return Err("Read-only proof".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        // Like install, remove and overview: the folder must be absolute, real and inside home,
        // so a symlink cannot move the update somewhere else after the check.
        let project_path = validate_project(project.as_deref())?;
        let request = artcraft_launcher_core::ai_install::AiRequest {
            id: "ui-update".into(),
            operation: artcraft_launcher_core::automation::Operation::Update,
            entry: entry_id,
            scope: InstallScope::Project,
            tools: Vec::new(),
            project: project_path.as_ref().map(|path| path.to_string_lossy().into_owned()),
        };
        let done = automation_roots(isolated, &root)?.execute_confirmed(&request)?;
        Ok(outcome_from_update(done))
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Everything the «dove installare» window shows for one entry at one destination.
#[tauri::command]
pub fn ai_install_overview(entry_id: String, project: Option<String>, state: tauri::State<'_, Mutex<NativeState>>) -> Result<Overview, String> {
    let (enabled, isolated, root) = profile(&state)?;
    let entry = ai_catalog::entry(&entry_id).ok_or("unknown AI entry")?;
    let spec = ai_install::install_spec(&entry_id);
    let project_path = validate_project(project.as_deref())?;
    let roots = roots_for(isolated, &root, project_path.clone())?;
    let scope = if project_path.is_some() { InstallScope::Project } else { InstallScope::Global };
    let tools = ai_install::tools_for(entry)
        .into_iter()
        .map(|tool| {
            let state = match entry.kind.as_str() {
                "mcp" => spec.and_then(|s| s.mcp.as_ref()).map(|mcp| mcp_state(&roots, tool, scope, mcp)).unwrap_or(Ok(Detection::NotInstalled)),
                "skill" => Ok(if installed_skill_names(&roots.skills_dir(tool, scope).unwrap_or_default(), &entry_id).is_empty() {
                    Detection::NotInstalled
                } else {
                    Detection::Installed
                }),
                _ => Ok(Detection::NotInstalled),
            };
            let path = match entry.kind.as_str() {
                "mcp" => roots.config_path(tool, scope).ok(),
                "skill" => roots.skills_dir(tool, scope).ok(),
                _ => None,
            };
            let file = path
                .map(|p| {
                    p.strip_prefix(&roots.home)
                        .or_else(|_| p.strip_prefix(&roots.config_dir))
                        .map(|relative| relative.to_string_lossy().into_owned())
                        .unwrap_or_else(|_| p.to_string_lossy().into_owned())
                })
                .unwrap_or_default();
            ToolView {
                id: tool.program_id().into(),
                name: program_name(tool.program_id()),
                found: tool_found(&roots, tool),
                state: label(state.unwrap_or(Detection::NotInstalled)),
                file,
            }
        })
        .collect();
    let recorded = load_records(&root)?
        .into_iter()
        .filter(|record| record.entry == entry_id)
        .map(|record| {
            let live = record_live(isolated, &root, &record);
            let (tag, sha256, update) = repo_versions(&record);
            RecordView { record, live: label(live), tag, sha256, update }
        })
        .collect();
    Ok(Overview {
        entry: entry_id,
        name: entry.name.clone(),
        kind: entry.kind.clone(),
        repo: entry.repo.clone(),
        installable: spec.is_some(),
        pin: spec.and_then(|s| s.source.as_ref()).map(|source| PinView { tag: source.tag.clone(), sha256: source.sha256.clone() }),
        env: spec.and_then(|s| s.mcp.as_ref()).map(|mcp| mcp.env.clone()).unwrap_or_default(),
        tools,
        recorded,
        lifecycle_enabled: enabled,
        isolated_profile: isolated,
        project_ok: project_path.as_deref().map(writable),
    })
}

/// Install one entry into the chosen clients at the chosen destination. The dialog has already
/// shown what will be written; this validates again and writes deterministically, tool by tool.
/// No secret value is ever written: environment variables keep their placeholder form.
#[tauri::command]
pub fn ai_install(
    entry_id: String,
    scope: InstallScope,
    project: Option<String>,
    tools: Vec<AiTool>,
    state: tauri::State<'_, Mutex<NativeState>>,
) -> Result<Outcome, String> {
    let (enabled, isolated, root) = profile(&state)?;
    if !enabled {
        return Err("Read-only proof".into());
    }
    let entry = ai_catalog::entry(&entry_id).ok_or("unknown AI entry")?;
    let spec = ai_install::install_spec(&entry_id).ok_or("this entry has no installation yet")?;
    let project_path = validate_project(project.as_deref())?;
    if scope == InstallScope::Project && project_path.is_none() {
        return Err("choose a project folder first".into());
    }
    if scope == InstallScope::Global && project_path.is_some() {
        return Err("a global install takes no project folder".into());
    }
    let allowed = ai_install::tools_for(entry);
    if entry.kind != "repo" && (tools.is_empty() || tools.iter().any(|tool| !allowed.contains(tool))) {
        return Err("choose at least one program this entry works with".into());
    }
    let roots = roots_for(isolated, &root, project_path.clone())?;
    let mut records = load_records(&root)?;
    let mut outcome = Outcome::default();
    let project_text = project_path.as_ref().map(|p| p.to_string_lossy().into_owned());
    match entry.kind.as_str() {
        "mcp" => {
            let Some(mcp) = spec.mcp.as_ref() else { return Err("this MCP entry has no command".into()) };
            for tool in &tools {
                match install_mcp(&roots, *tool, scope, mcp, &BTreeMap::new(), false) {
                    Ok(_) => {
                        let path = roots.config_path(*tool, scope)?.to_string_lossy().into_owned();
                        let record =
                            Record { entry: entry_id.clone(), kind: "mcp".into(), tool: Some(*tool), scope, project: project_text.clone(), path };
                        push_record(&mut records, record.clone());
                        outcome.installed.push(record);
                    }
                    Err(error) => outcome.errors.push(format!("{}: {error}", program_name(tool.program_id()))),
                }
            }
        }
        "skill" => {
            // The same download, hash check and unpacking as a repository; then only the skill
            // folders named in the catalog are copied out of it.
            let fixed = spec.source.as_ref().ok_or("this entry has no fixed tag with a checked hash, so it is not installed")?;
            let source = root.join("ai-cache").join(&entry_id);
            artcraft_launcher_native::http::Http::new()
                .and_then(|http| artcraft_launcher_native::ai_install_pinned::fetch_archive(&http, &entry.repo, fixed))
                .and_then(|archive| artcraft_launcher_native::ai_install_pinned::ensure_pinned(&archive, fixed, &source, &entry_id, &entry.repo))?;
            for tool in &tools {
                let dir = roots.skills_dir(*tool, scope)?;
                match install_skills(&source, &spec.skills, &dir, &entry_id, &entry.repo) {
                    Ok(folders) => {
                        for folder in folders {
                            let record = Record {
                                entry: entry_id.clone(),
                                kind: "skill".into(),
                                tool: Some(*tool),
                                scope,
                                project: project_text.clone(),
                                path: folder.to_string_lossy().into_owned(),
                            };
                            push_record(&mut records, record.clone());
                            outcome.installed.push(record);
                        }
                    }
                    Err(error) => outcome.errors.push(format!("{}: {error}", program_name(tool.program_id()))),
                }
            }
        }
        "repo" => {
            let project = project_path.as_ref().ok_or("choose a folder for the repository first")?;
            let name = repo_folder_name(&entry.repo).ok_or("the repository address has no folder name")?;
            // A clone of version 0.28/0.29 is never written into: the new copy goes in a folder beside it.
            let dest = artcraft_launcher_native::ai_install_pinned::install_dest(&project.join(name), &entry_id)?;
            let fixed = spec.source.as_ref().ok_or("this repository has no fixed tag with a checked hash")?;
            let installed = artcraft_launcher_native::http::Http::new()
                .and_then(|http| artcraft_launcher_native::ai_install_pinned::fetch_archive(&http, &entry.repo, fixed))
                .and_then(|archive| artcraft_launcher_native::ai_install_pinned::install_pinned(&archive, fixed, &dest, &entry_id, &entry.repo));
            match installed {
                Ok(_) => {
                    let record = Record {
                        entry: entry_id.clone(),
                        kind: "repo".into(),
                        tool: None,
                        scope: InstallScope::Project,
                        project: project_text.clone(),
                        path: dest.to_string_lossy().into_owned(),
                    };
                    push_record(&mut records, record.clone());
                    outcome.installed.push(record);
                }
                Err(error) => outcome.errors.push(error),
            }
        }
        other => return Err(format!("unknown entry kind {other}")),
    }
    save_records(&root, &records)?;
    Ok(outcome)
}

/// Remove what the launcher installed for one entry in one client at one destination. A record
/// whose file is no longer ours is kept and reported, never deleted.
#[tauri::command]
pub fn ai_remove(
    entry_id: String,
    tool: Option<AiTool>,
    scope: InstallScope,
    project: Option<String>,
    state: tauri::State<'_, Mutex<NativeState>>,
) -> Result<Outcome, String> {
    let (enabled, isolated, root) = profile(&state)?;
    if !enabled {
        return Err("Read-only proof".into());
    }
    let project_path = validate_project(project.as_deref())?;
    let roots = roots_for(isolated, &root, project_path.clone())?;
    let project_text = project_path.as_ref().map(|p| p.to_string_lossy().into_owned());
    let mut records = load_records(&root)?;
    let mut outcome = Outcome::default();
    let mut keep = Vec::new();
    for record in records.drain(..) {
        let matches = record.entry == entry_id && record.tool == tool && record.scope == scope && record.project == project_text;
        if !matches {
            keep.push(record);
            continue;
        }
        let result = match record.kind.as_str() {
            "mcp" => {
                let Some(mcp) = ai_install::install_spec(&record.entry).and_then(|s| s.mcp.clone()) else {
                    outcome.errors.push(format!("{}: no spec to remove", record.entry));
                    keep.push(record);
                    continue;
                };
                remove_mcp(&roots, record.tool.ok_or("an MCP record has no client")?, scope, &mcp).map(|_| ())
            }
            "skill" => {
                let dir = roots.skills_dir(record.tool.ok_or("a skill record has no client")?, scope)?;
                let name = Path::new(&record.path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                remove_skill(&dir, &name, &record.entry).map(|_| ())
            }
            "repo" => remove_clone(Path::new(&record.path), &record.entry).map(|_| ()),
            other => Err(format!("unknown entry kind {other}")),
        };
        match result {
            Ok(()) => outcome.removed.push(record),
            Err(error) => {
                outcome.errors.push(error);
                keep.push(record);
            }
        }
    }
    keep.extend(records);
    save_records(&root, &keep)?;
    Ok(outcome)
}

/// Restore the backup copy of one client's configuration (the last write the launcher made).
/// Offered only where the launcher has a record: undo is the inverse of its own last write.
#[tauri::command]
pub fn ai_undo(
    entry_id: String,
    tool: AiTool,
    scope: InstallScope,
    project: Option<String>,
    state: tauri::State<'_, Mutex<NativeState>>,
) -> Result<(), String> {
    let (enabled, isolated, root) = profile(&state)?;
    if !enabled {
        return Err("Read-only proof".into());
    }
    let project_path = validate_project(project.as_deref())?;
    let project_text = project_path.as_ref().map(|p| p.to_string_lossy().into_owned());
    let records = load_records(&root)?;
    if !records.iter().any(|r| r.entry == entry_id && r.tool == Some(tool) && r.scope == scope && r.project == project_text && r.kind == "mcp") {
        return Err("nothing the launcher installed here to undo".into());
    }
    let roots = roots_for(isolated, &root, project_path)?;
    let path = roots.config_path(tool, scope)?;
    let owner = artcraft_launcher_core::ai_install::install_spec(&entry_id).and_then(|s| s.mcp.as_ref()).map(|m| m.name.clone()).unwrap_or_default();
    undo(&roots, &path, &owner)
}

/// The native folder picker («Scegli cartella»). `None` when the user cancels.
#[tauri::command]
pub async fn ai_choose_folder() -> Result<Option<String>, String> {
    let folder = rfd::AsyncFileDialog::new().pick_folder().await;
    Ok(folder.map(|handle| handle.path().to_string_lossy().into_owned()))
}

/// Open a repository clone the launcher made («apri»). Only a recorded path, never a free one.
#[tauri::command]
pub fn ai_open_folder(entry_id: String, state: tauri::State<'_, Mutex<NativeState>>) -> Result<(), String> {
    let (_, _, root) = profile(&state)?;
    let records = load_records(&root)?;
    let record = records.iter().find(|r| r.entry == entry_id && r.kind == "repo").ok_or("no repository clone to open")?;
    let path = Path::new(&record.path);
    if !path.is_dir() {
        return Err("the clone folder is no longer there".into());
    }
    artcraft_launcher_native::process::open(path.as_os_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_folders_must_be_absolute_real_directories() {
        // The home is a fixture folder: the real one is never touched.
        let home = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir_in(home.path()).unwrap();
        assert_eq!(validate_project(None).unwrap(), None);
        assert!(validate_project_in(Some("relative/path"), home.path()).is_err());
        assert!(validate_project_in(Some(&dir.path().join("missing").to_string_lossy()), home.path()).is_err());
        let file = dir.path().join("file");
        std::fs::write(&file, "x").unwrap();
        assert!(validate_project_in(Some(&file.to_string_lossy()), home.path()).is_err());
        let real = validate_project_in(Some(&dir.path().to_string_lossy()), home.path()).unwrap();
        assert_eq!(real, dir.path().canonicalize().unwrap());
        assert!(writable(&real));
        assert!(validate_project_in(Some("/etc"), home.path()).unwrap_err().contains("inside your home"));
    }

    #[test]
    fn records_dedupe_and_survive_a_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let record = Record {
            entry: "ai-x--y".into(),
            kind: "mcp".into(),
            tool: Some(AiTool::Cursor),
            scope: InstallScope::Global,
            project: None,
            path: "/home/u/.cursor/mcp.json".into(),
        };
        let mut records = load_records(dir.path()).unwrap();
        assert!(records.is_empty());
        push_record(&mut records, record.clone());
        push_record(&mut records, record.clone());
        assert_eq!(records.len(), 1);
        save_records(dir.path(), &records).unwrap();
        assert_eq!(load_records(dir.path()).unwrap(), records);
        std::fs::write(records_path(dir.path()), "{not json").unwrap();
        assert!(load_records(dir.path()).is_err());
    }

    #[test]
    fn found_clients_are_profile_folders_or_executables() {
        let dir = tempfile::tempdir().unwrap();
        let roots = AiRoots { home: dir.path().join("home"), config_dir: dir.path().join("config"), project: None };
        std::fs::create_dir_all(&roots.home).unwrap();
        std::fs::create_dir_all(&roots.config_dir).unwrap();
        // Nothing of any client in this profile: the PATH half may still find a real executable,
        // so only the negative marker check is asserted here, and the positive one with markers.
        std::fs::create_dir_all(roots.home.join(".codex")).unwrap();
        assert!(tool_found(&roots, AiTool::Codex));
        std::fs::create_dir_all(roots.config_dir.join("Code").join("User")).unwrap();
        assert!(tool_found(&roots, AiTool::VsCode));
        std::fs::write(roots.home.join(".claude.json"), "{}").unwrap();
        assert!(tool_found(&roots, AiTool::ClaudeCode));
        std::fs::create_dir_all(roots.home.join(".cursor")).unwrap();
        assert!(tool_found(&roots, AiTool::Cursor));
    }

    // Directory symlinks need developer mode on a normal Windows machine (error 1314), so
    // like the rest of the repository this control runs on Unix only.
    #[cfg(unix)]
    #[test]
    fn project_symlinks_cannot_escape_home() {
        // The control `ai_update` shares with install, remove and overview: a folder that
        // looks inside home but points outside is refused after canonicalization.
        let home = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let link = home.path().join("progetto");
        std::os::unix::fs::symlink(outside.path(), &link).unwrap();
        assert!(validate_project_in(Some(&link.to_string_lossy()), home.path()).unwrap_err().contains("inside your home"));
    }

    #[test]
    fn repo_versions_compares_the_installed_hash_with_the_pin() {
        // `ai_update_states` reads this, not a flag the window mocks: the same hash as the
        // catalog pin means nothing to do, another hash means «Aggiorna».
        let entry = "ai-firecrawl--firecrawl";
        let source = ai_install::install_spec(entry).expect("a repo entry with a fixed tag").source.clone().expect("a fixed tag");
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("firecrawl");
        std::fs::create_dir_all(&dest).unwrap();
        let write_marker = |tag: &str, sha: &str| {
            let text = serde_json::json!({"entry": entry, "tag": tag, "sha256": sha}).to_string();
            std::fs::write(dest.join(ai_install::MARKER_FILE), text).unwrap();
        };
        let record = || Record {
            entry: entry.into(),
            kind: "repo".into(),
            tool: None,
            scope: InstallScope::Project,
            project: None,
            path: dest.to_string_lossy().into_owned(),
        };
        write_marker(&source.tag, &source.sha256);
        assert_eq!(repo_versions(&record()), (Some(source.tag.clone()), Some(source.sha256.clone()), false));
        let other_sha = "cd".repeat(32);
        write_marker("v0.0.0", &other_sha);
        let (tag, sha, update) = repo_versions(&record());
        assert_eq!((tag.as_deref(), sha.as_deref(), update), (Some("v0.0.0"), Some(other_sha.as_str()), true));
        // Another kind or a missing folder never asks for «Aggiorna», even with a pin.
        let mut other = record();
        other.kind = "skill".into();
        assert_eq!(repo_versions(&other), (None, None, false));
        let mut gone = record();
        gone.path = dest.join("missing").to_string_lossy().into_owned();
        assert_eq!(repo_versions(&gone).2, false);
        // A 0.28/0.29 clone whose marker has no hash never asks for «Aggiorna»: the update
        // could not compare anything and the backend would refuse with «earlier version».
        std::fs::write(dest.join(ai_install::MARKER_FILE), serde_json::json!({"entry": entry, "tag": source.tag}).to_string()).unwrap();
        assert_eq!(repo_versions(&record()), (Some(source.tag.clone()), None, false));
        // No marker at all: nothing installed, nothing to update.
        std::fs::remove_file(dest.join(ai_install::MARKER_FILE)).unwrap();
        assert_eq!(repo_versions(&record()), (None, None, false));
    }

    #[test]
    fn update_outcome_keeps_the_backend_state_and_notes() {
        // The Windows case from the review: the old folder could not be deleted completely,
        // `errors` is empty, and the state says where what is left of it is. The window must
        // show that state and the notes, never a plain «aggiornato».
        let done = artcraft_launcher_native::ai_automation::AiOutcome {
            id: "ui-update".into(),
            state: "completed: updated ai-x--y to v2; the previous version could not be deleted completely, and what is left of it is in /tmp/.shiftanything-old-1".into(),
            errors: Vec::new(),
            notes: vec!["/tmp/progetto/repo was installed by an earlier version with git and is not touched; the new copy is in /tmp/progetto/repo-2".into()],
            ..Default::default()
        };
        let outcome = outcome_from_update(done.clone());
        assert!(outcome.errors.is_empty());
        assert_eq!(outcome.state, done.state);
        assert_eq!(outcome.notes, done.notes);
        // A failed update keeps its reason the same way.
        let failed = artcraft_launcher_native::ai_automation::AiOutcome {
            id: "ui-update".into(),
            state: "failed: the folder changed while the update ran; the old folder is back and nothing was replaced".into(),
            errors: vec!["the folder changed while the update ran; the old folder is back and nothing was replaced".into()],
            ..Default::default()
        };
        let outcome = outcome_from_update(failed.clone());
        assert_eq!(outcome.errors, failed.errors);
        assert_eq!(outcome.state, failed.state);
    }

    #[test]
    fn isolated_roots_must_stay_inside_the_profile() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("home")).unwrap();
        // The real home of this machine is outside the profile: an isolated install must refuse it.
        let outside = AiRoots::system(None).unwrap();
        assert!(!outside.home.starts_with(root.join("home")));
        let err = roots_for(true, root, None).unwrap_err();
        assert!(err.contains("escaped"), "{err}");
    }
}
