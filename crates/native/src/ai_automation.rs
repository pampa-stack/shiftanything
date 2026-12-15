//! Headless automation executor for AI catalog entries (#223).
//!
//! Exposes the same operations as the GUI (`ai_install`, `ai_remove`, `ai_undo`, `ai_open_folder`,
//! status per entry/tool) without any window, reusing [`crate::ai_install`] rather than copying it.
//! Uses the same closed [`artcraft_launcher_core::automation::Operation`] confirmation contract as
//! curated apps: nothing is written until a staged request is explicitly confirmed, every read and
//! write is confined to both the profile roots and `--automation-read-root` /
//! `--automation-write-root`, no secret value is ever written, and `open` touches only a recorded
//! repository clone.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use artcraft_launcher_core::ai_catalog;
use artcraft_launcher_core::ai_install::{
    AiInventoryEntry, AiRecord, AiRecordState, AiRequest, AiTool, AiToolState, Detection, InstallScope, MARKER_FILE, SourceSpec, install_spec,
    tools_for,
};
use artcraft_launcher_core::automation::{Operation, Snapshot};
use serde::{Deserialize, Serialize};

use crate::ai_install::{
    AiRoots, backup_dir, install_mcp, install_skills, installed_skill_names, mcp_state, remove_clone, remove_mcp, remove_skill, repo_folder_name,
    skill_state, undo,
};
use crate::ai_install_pinned::{Pinned, ensure_pinned, fetch_archive, install_dest, install_pinned, update_pinned};

/// Profile and automation roots that bound every AI read and write.
#[derive(Clone, Debug)]
pub struct AiAutomationRoots {
    home: PathBuf,
    config_dir: PathBuf,
    state_dir: PathBuf,
    read_root: PathBuf,
    write_root: PathBuf,
}

impl AiAutomationRoots {
    /// Build a confined root set. `read_root` and `write_root` must be existing directories
    /// (corresponding to `--automation-read-root` and `--automation-write-root`).
    pub fn new(home: PathBuf, config_dir: PathBuf, state_dir: PathBuf, read_root: PathBuf, write_root: PathBuf) -> Result<Self, String> {
        let read_root = canonical_existing_dir(&read_root, "automation-read-root")?;
        let write_root = canonical_existing_dir(&write_root, "automation-write-root")?;
        let home = check_absolute_shape(&home, "home")?;
        let config_dir = check_absolute_shape(&config_dir, "config_dir")?;
        let state_dir = check_absolute_shape(&state_dir, "state_dir")?;
        Ok(Self { home, config_dir, state_dir, read_root, write_root })
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    pub fn state_dir(&self) -> &Path {
        &self.state_dir
    }

    pub fn read_root(&self) -> &Path {
        &self.read_root
    }

    pub fn write_root(&self) -> &Path {
        &self.write_root
    }

    pub fn records_path(&self) -> PathBuf {
        self.state_dir.join("ai-installs.json")
    }

    /// Verify `path` stays inside `--automation-read-root` (following no escaping symlink).
    pub fn check_read(&self, path: &Path) -> Result<PathBuf, String> {
        check_within_root(path, &self.read_root, "automation-read-root")
    }

    /// Verify `path` stays inside both `--automation-read-root` and `--automation-write-root`.
    pub fn check_write(&self, path: &Path) -> Result<PathBuf, String> {
        check_within_root(path, &self.read_root, "automation-read-root")?;
        check_within_root(path, &self.write_root, "automation-write-root")
    }

    /// Validate a project directory: absolute, real directory, inside `home`, `read_root`, and
    /// (when `for_write`) `write_root`.
    pub fn validate_project(&self, project: Option<&str>, for_write: bool) -> Result<Option<PathBuf>, String> {
        let Some(text) = project else { return Ok(None) };
        let path = check_absolute_shape(Path::new(text), "project folder")?;
        let real = path.canonicalize().map_err(|e| format!("the project folder cannot be read ({e})"))?;
        if !real.is_dir() {
            return Err("the project folder is not a directory".into());
        }
        let canonical_home = self.home.canonicalize().unwrap_or_else(|_| self.home.clone());
        if !real.starts_with(&canonical_home) {
            return Err("the project folder must be inside the profile home folder".into());
        }
        if !real.starts_with(&self.read_root) {
            return Err("the project folder is outside automation-read-root".into());
        }
        if for_write && !real.starts_with(&self.write_root) {
            return Err("the project folder is outside automation-write-root".into());
        }
        Ok(Some(real))
    }

    fn ai_roots(&self, project: Option<PathBuf>) -> AiRoots {
        AiRoots { home: self.home.clone(), config_dir: self.config_dir.clone(), project }
    }

    /// Load `ai-installs.json` from `state_dir`, refusing reads outside `--automation-read-root`.
    pub fn load_records(&self) -> Result<Vec<AiRecord>, String> {
        let path = self.records_path();
        self.check_read(&path)?;
        match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| format!("ai-installs.json is not readable ({e})")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(format!("couldn't read {} ({e})", path.display())),
        }
    }

    /// Persist `ai-installs.json` into `state_dir`, refusing writes outside `--automation-write-root`.
    pub fn save_records(&self, records: &[AiRecord]) -> Result<(), String> {
        let path = self.records_path();
        self.check_write(&path)?;
        let bytes = serde_json::to_vec_pretty(records).map_err(|e| e.to_string())?;
        crate::paths::write_atomic(&path, &bytes)
    }

    /// Live status per entry and compatible tool (read-only). When `entry_id` is `None`, returns
    /// every installable catalog entry; when `project` is `Some`, checks project scope in that
    /// folder instead of global scope.
    pub fn status(&self, entry_id: Option<&str>, project: Option<&str>) -> Result<Vec<AiInventoryEntry>, String> {
        self.check_read(&self.home)?;
        self.check_read(&self.config_dir)?;
        let project_path = self.validate_project(project, false)?;
        let scope = if project_path.is_some() { InstallScope::Project } else { InstallScope::Global };
        let project_text = project_path.as_ref().map(|p| p.to_string_lossy().into_owned());
        let roots = self.ai_roots(project_path);
        let records = self.load_records()?;
        let entries: Vec<&ai_catalog::Entry> = match entry_id {
            Some(id) => vec![ai_catalog::entry(id).ok_or("unknown AI entry")?],
            None => ai_catalog::catalog().map_err(str::to_owned)?.entries.iter().filter(|entry| install_spec(&entry.id).is_some()).collect(),
        };
        entries.into_iter().map(|entry| self.entry_status(entry, &roots, scope, project_text.as_deref(), &records)).collect()
    }

    fn entry_status(
        &self,
        entry: &ai_catalog::Entry,
        roots: &AiRoots,
        scope: InstallScope,
        project_text: Option<&str>,
        records: &[AiRecord],
    ) -> Result<AiInventoryEntry, String> {
        let spec = install_spec(&entry.id);
        let mut tools = Vec::new();
        for tool in tools_for(entry) {
            let (state, file) = self.tool_status(entry, spec, roots, tool, scope)?;
            tools.push(AiToolState { tool, scope, project: project_text.map(str::to_owned), state: state.as_str().into(), file });
        }
        let recorded = records
            .iter()
            .filter(|record| record.entry == entry.id)
            .map(|record| AiRecordState { record: record.clone(), live: self.record_live(record).as_str().into() })
            .collect();
        Ok(AiInventoryEntry { id: entry.id.clone(), kind: entry.kind.clone(), installable: spec.is_some(), tools, recorded })
    }

    fn tool_status(
        &self,
        entry: &ai_catalog::Entry,
        spec: Option<&artcraft_launcher_core::ai_install::InstallSpec>,
        roots: &AiRoots,
        tool: AiTool,
        scope: InstallScope,
    ) -> Result<(Detection, String), String> {
        let (path, state) = match entry.kind.as_str() {
            "mcp" => {
                let path = roots.config_path(tool, scope)?;
                self.check_read(&path)?;
                let detected = match spec.and_then(|s| s.mcp.as_ref()) {
                    Some(mcp) => mcp_state(roots, tool, scope, mcp).unwrap_or(Detection::NotInstalled),
                    None => Detection::NotInstalled,
                };
                (Some(path), detected)
            }
            "skill" => {
                let dir = roots.skills_dir(tool, scope)?;
                self.check_read(&dir)?;
                let detected = if installed_skill_names(&dir, &entry.id).is_empty() { Detection::NotInstalled } else { Detection::Installed };
                (Some(dir), detected)
            }
            _ => (None, Detection::NotInstalled),
        };
        let file = path
            .map(|p| {
                p.strip_prefix(&roots.home)
                    .or_else(|_| p.strip_prefix(&roots.config_dir))
                    .map(|rel| rel.to_string_lossy().into_owned())
                    .unwrap_or_else(|_| p.to_string_lossy().into_owned())
            })
            .unwrap_or_default();
        Ok((state, file))
    }

    fn record_live(&self, record: &AiRecord) -> Detection {
        let project = match self.validate_project(record.project.as_deref(), false) {
            Ok(path) => path,
            Err(_) => return Detection::NotInstalled,
        };
        let roots = self.ai_roots(project);
        match record.kind.as_str() {
            "mcp" => {
                let Some(tool) = record.tool else { return Detection::NotInstalled };
                let Some(spec) = install_spec(&record.entry).and_then(|s| s.mcp.as_ref()) else { return Detection::NotInstalled };
                let Ok(path) = roots.config_path(tool, record.scope) else { return Detection::NotInstalled };
                if self.check_read(&path).is_err() {
                    return Detection::NotInstalled;
                }
                mcp_state(&roots, tool, record.scope, spec).unwrap_or(Detection::NotInstalled)
            }
            "skill" => {
                let Some(tool) = record.tool else { return Detection::NotInstalled };
                let Ok(dir) = roots.skills_dir(tool, record.scope) else { return Detection::NotInstalled };
                if self.check_read(&dir).is_err() {
                    return Detection::NotInstalled;
                }
                let name = Path::new(&record.path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                skill_state(&dir, &name, &record.entry)
            }
            "repo" => {
                let dest = Path::new(&record.path);
                if self.check_read(dest).is_err() || !dest.is_dir() {
                    return Detection::NotInstalled;
                }
                if repo_marker_entry(dest).as_deref() == Some(record.entry.as_str()) { Detection::Installed } else { Detection::NameConflict }
            }
            _ => Detection::NotInstalled,
        }
    }

    /// Check that `request` is valid and confined to the profile and automation roots without
    /// writing anything.
    pub fn validate_request(&self, request: &AiRequest) -> Result<(), String> {
        request.validate()?;
        let entry = ai_catalog::entry(&request.entry).ok_or("unknown AI entry")?;
        if request.operation == Operation::Open {
            self.resolve_recorded_repo(&request.entry)?;
            return Ok(());
        }
        let project = self.validate_project(request.project.as_deref(), true)?;
        let project_text = project.as_ref().map(|p| p.to_string_lossy().into_owned());
        let roots = self.ai_roots(project.clone());
        self.check_write(&self.records_path())?;
        if request.operation == Operation::Remove && !self.has_matching_record(request, project_text.as_deref(), false)? {
            return Err("nothing the launcher installed here to remove".into());
        }
        if request.operation == Operation::Update && !self.has_matching_record(request, project_text.as_deref(), false)? {
            return Err("nothing the launcher installed here to update".into());
        }
        if request.operation == Operation::Cancel && !self.has_matching_record(request, project_text.as_deref(), true)? {
            return Err("nothing the launcher installed here to undo".into());
        }
        match entry.kind.as_str() {
            "mcp" => {
                self.check_write(&backup_dir(&roots))?;
                for tool in &request.tools {
                    let path = roots.config_path(*tool, request.scope)?;
                    self.check_write(&path)?;
                }
            }
            "skill" => {
                if request.operation == Operation::Install {
                    self.check_write(&self.state_dir.join("ai-cache"))?;
                }
                for tool in &request.tools {
                    let dir = roots.skills_dir(*tool, request.scope)?;
                    self.check_write(&dir)?;
                }
            }
            "repo" => {
                let project = project.as_ref().ok_or("choose a folder for the repository first")?;
                if request.operation == Operation::Update {
                    let dest = self.recorded_repo_dest(request, project_text.as_deref())?.ok_or("nothing the launcher installed here to update")?;
                    self.check_write(&dest)?;
                } else {
                    let name = repo_folder_name(&entry.repo).ok_or("the repository address has no folder name")?;
                    let dest = project.join(name);
                    self.check_write(&dest)?;
                }
            }
            other => return Err(format!("unknown entry kind {other}")),
        }
        Ok(())
    }

    fn has_matching_record(&self, request: &AiRequest, project_text: Option<&str>, mcp_only: bool) -> Result<bool, String> {
        let tool = request.tools.first().copied();
        let records = self.load_records()?;
        Ok(records.iter().any(|r| {
            r.entry == request.entry
                && r.tool == tool
                && r.scope == request.scope
                && r.project.as_deref() == project_text
                && (!mcp_only || r.kind == "mcp")
        }))
    }

    /// The recorded repository folder an update must work on: the `record.path` of the latest
    /// install of this entry in this project, never `project.join(name)`. An entry installed
    /// beside an old clone lives in `<name>-2`, and only the record knows it.
    fn recorded_repo_dest(&self, request: &AiRequest, project_text: Option<&str>) -> Result<Option<PathBuf>, String> {
        let tool = request.tools.first().copied();
        let records = self.load_records()?;
        Ok(records
            .iter()
            .rev()
            .find(|r| r.entry == request.entry && r.tool == tool && r.scope == request.scope && r.project.as_deref() == project_text)
            .map(|r| PathBuf::from(&r.path)))
    }

    /// Resolve the recorded repository clone for `entry_id`, verifying it still exists, stays inside
    /// `home` and `read_root`, and carries this entry's marker.
    pub fn resolve_recorded_repo(&self, entry_id: &str) -> Result<PathBuf, String> {
        let records = self.load_records()?;
        let record = records.iter().find(|r| r.entry == entry_id && r.kind == "repo").ok_or("no repository clone recorded to open")?;
        let path = Path::new(&record.path);
        let real = path.canonicalize().map_err(|_| "the recorded clone folder is no longer there".to_string())?;
        if !real.is_dir() {
            return Err("the recorded clone path is not a directory".into());
        }
        let canonical_home = self.home.canonicalize().unwrap_or_else(|_| self.home.clone());
        if !real.starts_with(&canonical_home) {
            return Err("the recorded clone folder is outside the profile home".into());
        }
        if !real.starts_with(&self.read_root) {
            return Err("the recorded clone folder is outside automation-read-root".into());
        }
        if repo_marker_entry(&real).as_deref() != Some(entry_id) {
            return Err("the recorded clone folder no longer carries this entry's marker".into());
        }
        Ok(real)
    }

    /// Execute a request that has already been explicitly confirmed by the user (GUI dialog or
    /// headless approval gate). Revalidates request, roots and records before touching disk.
    pub fn execute_confirmed(&self, request: &AiRequest) -> Result<AiOutcome, String> {
        self.execute(request, |path| crate::process::open(path.as_os_str()))
    }

    /// Execute an explicitly confirmed request with a custom opener (for tests and headless proofs).
    pub fn execute_confirmed_with_opener(&self, request: &AiRequest, opener: impl FnOnce(&Path) -> Result<(), String>) -> Result<AiOutcome, String> {
        self.execute(request, opener)
    }

    fn execute(&self, request: &AiRequest, opener: impl FnOnce(&Path) -> Result<(), String>) -> Result<AiOutcome, String> {
        self.validate_request(request)?;
        match request.operation {
            Operation::Install => self.execute_install(request),
            Operation::Update => self.execute_update(request),
            Operation::Remove => self.execute_remove(request),
            Operation::Cancel => self.execute_undo(request),
            Operation::Open => self.execute_open(request, opener),
            _ => Err("this operation is not available for an AI entry".into()),
        }
    }

    fn execute_install(&self, request: &AiRequest) -> Result<AiOutcome, String> {
        let entry = ai_catalog::entry(&request.entry).ok_or("unknown AI entry")?;
        let spec = install_spec(&request.entry).ok_or("this entry has no installation yet")?;
        let pinned = active_source(&request.entry);
        let project_path = self.validate_project(request.project.as_deref(), true)?;
        let roots = self.ai_roots(project_path);
        let mut records = self.load_records()?;
        let mut outcome = AiOutcome { id: request.id.clone(), ..Default::default() };
        match entry.kind.as_str() {
            "mcp" => self.install_mcp_entry(&roots, request, spec, &mut records, &mut outcome)?,
            "skill" => {
                let source = pinned.as_ref().or(spec.source.as_ref()).ok_or(NO_SOURCE)?;
                self.install_skill_entry(&roots, request, spec, &PinnedSource { source, fetch: &fetch_pinned }, &mut records, &mut outcome)?
            }
            "repo" => {
                let source = pinned.as_ref().or(spec.source.as_ref()).ok_or(NO_SOURCE)?;
                self.install_repo_entry(&roots, entry, request, &PinnedSource { source, fetch: &fetch_pinned }, &mut records, &mut outcome)?
            }
            other => return Err(format!("unknown entry kind {other}")),
        }
        self.save_records(&records)?;
        outcome.state = if outcome.errors.is_empty() {
            format!("completed: installed {}", request.entry)
        } else {
            format!("failed: {}", outcome.errors.join("; "))
        };
        Ok(outcome)
    }

    fn install_mcp_entry(
        &self,
        roots: &AiRoots,
        request: &AiRequest,
        spec: &artcraft_launcher_core::ai_install::InstallSpec,
        records: &mut Vec<AiRecord>,
        outcome: &mut AiOutcome,
    ) -> Result<(), String> {
        let project_text = roots.project.as_ref().map(|p| p.to_string_lossy().into_owned());
        let mcp = spec.mcp.as_ref().ok_or("this MCP entry has no command")?;
        for tool in &request.tools {
            let path = roots.config_path(*tool, request.scope)?;
            self.check_write(&path)?;
            // Never write secret values through automation: empty map + allow_secrets = false.
            match install_mcp(roots, *tool, request.scope, mcp, &BTreeMap::new(), false) {
                Ok(_) => {
                    let record = AiRecord {
                        entry: request.entry.clone(),
                        kind: "mcp".into(),
                        tool: Some(*tool),
                        scope: request.scope,
                        project: project_text.clone(),
                        path: path.to_string_lossy().into_owned(),
                    };
                    push_record(records, record.clone());
                    outcome.installed.push(record);
                }
                Err(error) => outcome.errors.push(format!("{}: {error}", tool.program_id())),
            }
        }
        Ok(())
    }

    fn install_skill_entry(
        &self,
        roots: &AiRoots,
        request: &AiRequest,
        spec: &artcraft_launcher_core::ai_install::InstallSpec,
        pinned: &PinnedSource<'_>,
        records: &mut Vec<AiRecord>,
        outcome: &mut AiOutcome,
    ) -> Result<(), String> {
        let entry = ai_catalog::entry(&request.entry).ok_or("unknown AI entry")?;
        let project_text = roots.project.as_ref().map(|p| p.to_string_lossy().into_owned());
        let cache = self.state_dir.join("ai-cache");
        self.check_write(&cache)?;
        // The same download, hash check and unpacking as a repository; only the skill folders named
        // in the catalog are then copied out of it.
        let PinnedSource { source: fixed, fetch } = pinned;
        let source = cache.join(&request.entry);
        self.check_write(&source)?;
        fetch(&entry.repo, fixed).and_then(|archive| ensure_pinned(&archive, fixed, &source, &request.entry, &entry.repo))?;
        for tool in &request.tools {
            let dir = roots.skills_dir(*tool, request.scope)?;
            self.check_write(&dir)?;
            match install_skills(&source, &spec.skills, &dir, &request.entry, &entry.repo) {
                Ok(folders) => {
                    for folder in folders {
                        let record = AiRecord {
                            entry: request.entry.clone(),
                            kind: "skill".into(),
                            tool: Some(*tool),
                            scope: request.scope,
                            project: project_text.clone(),
                            path: folder.to_string_lossy().into_owned(),
                        };
                        push_record(records, record.clone());
                        outcome.installed.push(record);
                    }
                }
                Err(error) => outcome.errors.push(format!("{}: {error}", tool.program_id())),
            }
        }
        Ok(())
    }

    fn install_repo_entry(
        &self,
        roots: &AiRoots,
        entry: &ai_catalog::Entry,
        request: &AiRequest,
        source: &PinnedSource<'_>,
        records: &mut Vec<AiRecord>,
        outcome: &mut AiOutcome,
    ) -> Result<(), String> {
        let project = roots.project.as_deref().ok_or("choose a folder for the repository first")?;
        let project_text = Some(project.to_string_lossy().into_owned());
        let name = repo_folder_name(&entry.repo).ok_or("the repository address has no folder name")?;
        let wanted = project.join(name);
        outcome.notes.extend(left_behind(&wanted));
        let dest = install_dest(&wanted, &request.entry)?;
        if dest != wanted {
            outcome.notes.push(format!(
                "{} was installed by an earlier version with git and is not touched; the new copy is in {}",
                wanted.display(),
                dest.display()
            ));
        }
        self.check_write(&dest)?;
        let PinnedSource { source, fetch } = source;
        let result = fetch(&entry.repo, source).and_then(|archive| install_pinned(&archive, source, &dest, &request.entry, &entry.repo));
        match result {
            Ok(_) => {
                let record = AiRecord {
                    entry: request.entry.clone(),
                    kind: "repo".into(),
                    tool: None,
                    scope: InstallScope::Project,
                    project: project_text,
                    path: dest.to_string_lossy().into_owned(),
                };
                push_record(records, record.clone());
                outcome.installed.push(record);
            }
            Err(error) => outcome.errors.push(error),
        }
        Ok(())
    }

    /// Aggiorna: bring the folder we installed to the tag and hash the catalog pins now.
    /// The folder is the recorded one (`record.path`), never `project.join(name)`: a voice
    /// installed beside an old clone lives in `<name>-2` and only the record knows it.
    fn execute_update(&self, request: &AiRequest) -> Result<AiOutcome, String> {
        let entry = ai_catalog::entry(&request.entry).ok_or("unknown AI entry")?;
        let pinned = active_source(&request.entry);
        let spec_source = install_spec(&request.entry).and_then(|spec| spec.source.clone());
        let source = pinned.or(spec_source).ok_or(NO_SOURCE)?;
        self.update_repo_entry(entry, request, &PinnedSource { source: &source, fetch: &fetch_pinned })
    }

    fn update_repo_entry(&self, entry: &ai_catalog::Entry, request: &AiRequest, source: &PinnedSource<'_>) -> Result<AiOutcome, String> {
        let project = self.validate_project(request.project.as_deref(), true)?.ok_or("choose a folder for the repository first")?;
        let project_text = Some(project.to_string_lossy().into_owned());
        let dest = self
            .recorded_repo_dest(request, project_text.as_deref())?
            .or_else(|| repo_folder_name(&entry.repo).map(|name| project.join(name)))
            .ok_or("nothing the launcher installed here to update")?;
        self.check_write(&dest)?;
        let mut outcome = AiOutcome { id: request.id.clone(), notes: left_behind(&dest), ..Default::default() };
        let PinnedSource { source, fetch } = source;
        let result = fetch(&entry.repo, source).and_then(|archive| update_pinned(&archive, source, &dest, &request.entry, &entry.repo));
        outcome.state = match result {
            Ok(Pinned::Installed) => format!("completed: updated {} to {}", request.entry, source.tag),
            Ok(Pinned::InstalledOldKept(left)) => format!(
                "completed: updated {} to {}; the previous version could not be deleted completely, and what is left of it is in {}",
                request.entry,
                source.tag,
                left.display()
            ),
            Ok(Pinned::AlreadyCurrent) => format!("completed: {} is already at {}", request.entry, source.tag),
            Err(error) => {
                outcome.errors.push(error);
                format!("failed: {}", outcome.errors.join("; "))
            }
        };
        Ok(outcome)
    }

    fn execute_remove(&self, request: &AiRequest) -> Result<AiOutcome, String> {
        let project_path = self.validate_project(request.project.as_deref(), true)?;
        let roots = self.ai_roots(project_path);
        let project_text = roots.project.as_ref().map(|p| p.to_string_lossy().into_owned());
        let tool = request.tools.first().copied();
        let mut records = self.load_records()?;
        let mut outcome = AiOutcome { id: request.id.clone(), ..Default::default() };
        let mut keep = Vec::new();
        let mut matched_any = false;
        for record in records.drain(..) {
            let matches = record.entry == request.entry && record.tool == tool && record.scope == request.scope && record.project == project_text;
            if !matches {
                keep.push(record);
                continue;
            }
            matched_any = true;
            if record.kind == "repo" {
                outcome.notes.extend(left_behind(Path::new(&record.path)));
            }
            match self.remove_one_record(&roots, &record) {
                Ok(()) => outcome.removed.push(record),
                Err(error) => {
                    outcome.errors.push(error);
                    keep.push(record);
                }
            }
        }
        if !matched_any {
            return Err("nothing the launcher installed here to remove".into());
        }
        self.save_records(&keep)?;
        outcome.state = if outcome.errors.is_empty() {
            format!("completed: removed {}", request.entry)
        } else {
            format!("failed: {}", outcome.errors.join("; "))
        };
        Ok(outcome)
    }

    fn remove_one_record(&self, roots: &AiRoots, record: &AiRecord) -> Result<(), String> {
        match record.kind.as_str() {
            "mcp" => {
                let tool = record.tool.ok_or("an MCP record has no client")?;
                let mcp = install_spec(&record.entry).and_then(|s| s.mcp.as_ref()).ok_or("no spec to remove")?;
                self.check_write(&roots.config_path(tool, record.scope)?)?;
                remove_mcp(roots, tool, record.scope, mcp).map(|_| ())
            }
            "skill" => {
                let tool = record.tool.ok_or("a skill record has no client")?;
                let dir = roots.skills_dir(tool, record.scope)?;
                self.check_write(&dir)?;
                let name = Path::new(&record.path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                remove_skill(&dir, &name, &record.entry).map(|_| ())
            }
            "repo" => {
                let dest = Path::new(&record.path);
                self.check_write(dest)?;
                remove_clone(dest, &record.entry).map(|_| ())
            }
            other => Err(format!("unknown entry kind {other}")),
        }
    }

    fn execute_undo(&self, request: &AiRequest) -> Result<AiOutcome, String> {
        let tool = *request.tools.first().ok_or("choose a program to undo")?;
        let project_path = self.validate_project(request.project.as_deref(), true)?;
        let project_text = project_path.as_ref().map(|p| p.to_string_lossy().into_owned());
        let mut records = self.load_records()?;
        if !records
            .iter()
            .any(|r| r.entry == request.entry && r.tool == Some(tool) && r.scope == request.scope && r.project == project_text && r.kind == "mcp")
        {
            return Err("nothing the launcher installed here to undo".into());
        }
        let roots = self.ai_roots(project_path);
        let path = roots.config_path(tool, request.scope)?;
        self.check_write(&path)?;
        self.check_write(&backup_dir(&roots))?;
        let mcp = install_spec(&request.entry).and_then(|s| s.mcp.as_ref()).ok_or("this MCP entry has no command")?;
        undo(&roots, &path, &mcp.name)?;
        // Keep `ai-installs.json` aligned with the restored file state.
        let live = mcp_state(&roots, tool, request.scope, mcp).unwrap_or(Detection::NotInstalled);
        let record = AiRecord {
            entry: request.entry.clone(),
            kind: "mcp".into(),
            tool: Some(tool),
            scope: request.scope,
            project: project_text.clone(),
            path: path.to_string_lossy().into_owned(),
        };
        if live == Detection::Installed {
            push_record(&mut records, record);
        } else {
            records.retain(|r| !(r.entry == request.entry && r.tool == Some(tool) && r.scope == request.scope && r.project == project_text));
        }
        self.save_records(&records)?;
        Ok(AiOutcome {
            id: request.id.clone(),
            state: format!("completed: restored backup for {}", path.display()),
            undone: Some(path.to_string_lossy().into_owned()),
            ..Default::default()
        })
    }

    fn execute_open(&self, request: &AiRequest, opener: impl FnOnce(&Path) -> Result<(), String>) -> Result<AiOutcome, String> {
        let recorded = self.resolve_recorded_repo(&request.entry)?;
        opener(&recorded)?;
        Ok(AiOutcome {
            id: request.id.clone(),
            state: format!("completed: opened {}", recorded.display()),
            opened: Some(recorded.to_string_lossy().into_owned()),
            ..Default::default()
        })
    }
}

/// What one confirmed (or rejected) AI automation request did.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiOutcome {
    pub id: String,
    pub state: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub installed: Vec<AiRecord>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<AiRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opened: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undone: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<String>,
    /// What is true and the user should know, but is not a failure: where a new copy went, or
    /// folders an interrupted operation left behind.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// Stateful headless confirmation session for AI automation requests.
///
/// Mirrors the curated-app approval flow: requests are staged as `pending` (`awaiting approval`)
/// and nothing is written until [`Self::decide`] approves them.
pub struct AiAutomationSession {
    roots: AiAutomationRoots,
    bridge: Option<PathBuf>,
    pending: Option<AiRequest>,
    results: BTreeMap<String, String>,
}

impl AiAutomationSession {
    pub fn new(roots: AiAutomationRoots, bridge: Option<PathBuf>) -> Result<Self, String> {
        let bridge = match bridge {
            Some(dir) => {
                if std::fs::symlink_metadata(&dir).is_ok_and(|m| m.file_type().is_symlink()) {
                    return Err("bridge directory must not be a symlink".into());
                }
                let real = canonical_existing_dir(&dir, "bridge-root")?;
                roots.check_write(&real)?;
                Some(real)
            }
            None => None,
        };
        Ok(Self { roots, bridge, pending: None, results: BTreeMap::new() })
    }

    pub fn roots(&self) -> &AiAutomationRoots {
        &self.roots
    }

    pub fn pending(&self) -> Option<&AiRequest> {
        self.pending.as_ref()
    }

    pub fn results(&self) -> &BTreeMap<String, String> {
        &self.results
    }

    /// Build a bridge snapshot with current AI status and request outcomes, and publish it to the
    /// bridge folder when configured.
    pub fn publish(&self) -> Result<Snapshot, String> {
        let ai = self.roots.status(None, None)?;
        let snapshot = Snapshot { updated_at: crate::now(), apps: Vec::new(), results: self.results.clone(), launcher_update: None, ai };
        if let Some(bridge) = &self.bridge {
            crate::automation::publish_in(bridge, &snapshot);
        }
        Ok(snapshot)
    }

    /// Take at most one queued `ai-request.json` from the bridge folder and stage it for approval.
    /// Invalid requests are recorded as `rejected: ...` without touching any client files.
    pub fn poll_bridge(&mut self) -> Result<Option<AiRequest>, String> {
        if self.pending.is_some() {
            return Ok(None);
        }
        let Some(bridge) = self.bridge.clone() else { return Ok(None) };
        let Some(request) = crate::automation::take_ai_request_in(&bridge) else { return Ok(None) };
        let id = request.id.clone();
        match self.stage_request(request.clone()) {
            Ok(()) => {
                let _ = self.publish();
                Ok(Some(request))
            }
            Err(error) => {
                self.results.insert(id, format!("rejected: {error}"));
                let _ = self.publish();
                Ok(None)
            }
        }
    }

    /// Stage one AI request directly for confirmation. Nothing is written until [`Self::decide`].
    pub fn request(&mut self, request: AiRequest) -> Result<AiRequest, String> {
        self.stage_request(request.clone())?;
        let _ = self.publish();
        Ok(request)
    }

    fn stage_request(&mut self, request: AiRequest) -> Result<(), String> {
        if self.pending.is_some() {
            return Err("another request awaits approval".into());
        }
        if self.results.contains_key(&request.id) {
            return Err("request already processed".into());
        }
        self.roots.validate_request(&request)?;
        self.results.insert(request.id.clone(), "awaiting approval".into());
        self.pending = Some(request);
        Ok(())
    }

    /// Explicitly approve or reject the pending AI request, using the OS opener for `Operation::Open`.
    pub fn decide(&mut self, request_id: &str, approve: bool) -> Result<AiOutcome, String> {
        self.decide_with_opener(request_id, approve, |path| crate::process::open(path.as_os_str()))
    }

    /// Explicitly approve or reject the pending AI request with a custom opener (for tests and
    /// headless proofs).
    pub fn decide_with_opener(
        &mut self,
        request_id: &str,
        approve: bool,
        opener: impl FnOnce(&Path) -> Result<(), String>,
    ) -> Result<AiOutcome, String> {
        if self.pending.as_ref().is_none_or(|pending| pending.id != request_id) {
            return Err("unknown pending request".into());
        }
        let Some(request) = self.pending.take() else {
            return Err("unknown pending request".into());
        };
        if !approve {
            self.results.insert(request.id.clone(), "rejected".into());
            let _ = self.publish();
            return Ok(AiOutcome { id: request.id, state: "rejected".into(), ..Default::default() });
        }
        // Revalidate state and root containment at approval time.
        if let Err(error) = self.roots.validate_request(&request) {
            let msg = format!("rejected: {error}");
            self.results.insert(request.id.clone(), msg);
            let _ = self.publish();
            return Err(error);
        }
        match self.roots.execute(&request, opener) {
            Ok(outcome) => {
                self.results.insert(request.id.clone(), outcome.state.clone());
                self.results.insert(format!("{}:{}", request.id, request.entry), outcome.state.clone());
                let _ = self.publish();
                Ok(outcome)
            }
            Err(error) => {
                let msg = format!("failed: {error}");
                self.results.insert(request.id.clone(), msg.clone());
                self.results.insert(format!("{}:{}", request.id, request.entry), msg);
                let _ = self.publish();
                Err(error)
            }
        }
    }
}

/// The words for an entry the catalog gives no fixed tag and hash for: it is never taken from a branch.
const NO_SOURCE: &str = "this entry has no fixed tag with a checked hash, so it is not installed";

/// A source fixed by tag and hash, and how its archive is fetched (a test supplies its own).
struct PinnedSource<'a> {
    source: &'a SourceSpec,
    fetch: &'a FetchArchive,
}

/// Gives the archive bytes of a repository at a fixed tag.
type FetchArchive = dyn Fn(&str, &SourceSpec) -> Result<Vec<u8>, String>;

/// The archive of a fixed tag, downloaded over HTTPS from codeload.github.com.
fn fetch_pinned(repo: &str, source: &SourceSpec) -> Result<Vec<u8>, String> {
    #[cfg(test)]
    if let Some(bytes) = mock_archive(repo, source) {
        return Ok(bytes);
    }
    fetch_archive(&crate::http::Http::new()?, repo, source)
}

/// The install source the confirmed path uses: the catalog's, unless a test pinned one.
fn active_source(entry_id: &str) -> Option<SourceSpec> {
    #[cfg(test)]
    if let Some(source) = mock_source(entry_id) {
        return Some(source);
    }
    install_spec(entry_id)?.source.clone()
}

#[cfg(test)]
thread_local! {
    static MOCK_SOURCES: std::cell::RefCell<std::collections::HashMap<String, SourceSpec>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    static MOCK_ARCHIVES: std::cell::RefCell<std::collections::HashMap<(String, String), Vec<u8>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

#[cfg(test)]
fn mock_source(entry_id: &str) -> Option<SourceSpec> {
    MOCK_SOURCES.with(|map| map.borrow().get(entry_id).cloned())
}

#[cfg(test)]
fn mock_archive(repo: &str, source: &SourceSpec) -> Option<Vec<u8>> {
    MOCK_ARCHIVES.with(|map| map.borrow().get(&(repo.to_string(), source.tag.clone())).cloned())
}

#[cfg(test)]
pub(crate) fn set_mock_source_for_test(entry_id: &str, source: SourceSpec, archives: Vec<(String, Vec<u8>)>, repo: &str) {
    MOCK_SOURCES.with(|map| map.borrow_mut().insert(entry_id.to_string(), source));
    MOCK_ARCHIVES.with(|map| {
        for (tag, bytes) in archives {
            map.borrow_mut().insert((repo.to_string(), tag), bytes);
        }
    });
}

#[cfg(test)]
pub(crate) fn clear_mock_source_for_test() {
    MOCK_SOURCES.with(|map| map.borrow_mut().clear());
    MOCK_ARCHIVES.with(|map| map.borrow_mut().clear());
}

/// The folders a cut-short operation left beside `dest`, named for the outcome (never deleted).
fn left_behind(dest: &Path) -> Vec<String> {
    crate::ai_install::leftovers(dest)
        .iter()
        .map(|path| format!("{} was left by an operation that did not finish; it may hold your files, so it is kept", path.display()))
        .collect()
}

fn push_record(records: &mut Vec<AiRecord>, record: AiRecord) {
    if !records.contains(&record) {
        records.push(record);
    }
}

fn repo_marker_entry(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join(MARKER_FILE)).ok()?;
    serde_json::from_str::<serde_json::Value>(&text).ok()?.get("entry")?.as_str().map(str::to_owned)
}

fn canonical_existing_dir(path: &Path, label: &str) -> Result<PathBuf, String> {
    let real = path.canonicalize().map_err(|e| format!("{label} must be an existing directory ({e})"))?;
    if !real.is_dir() {
        return Err(format!("{label} must be a directory"));
    }
    Ok(real)
}

fn check_absolute_shape(path: &Path, label: &str) -> Result<PathBuf, String> {
    if path.to_str().is_none_or(|s| s.is_empty() || s.contains('\0')) {
        return Err(format!("{label} is not a usable path"));
    }
    if !path.is_absolute() {
        return Err(format!("{label} must be an absolute path"));
    }
    if path.components().any(|part| matches!(part, Component::CurDir | Component::ParentDir)) {
        return Err(format!("{label} must not contain . or .."));
    }
    Ok(path.to_path_buf())
}

/// Verify `path` resolves inside canonical `root` even when the leaf does not exist yet.
/// Rejects relative paths, `.`/`..`, escaping symlinks and dangling symlinks.
fn check_within_root(path: &Path, root: &Path, label: &str) -> Result<PathBuf, String> {
    let path = check_absolute_shape(path, label)?;
    let mut cur = path.as_path();
    let mut tail = Vec::new();
    loop {
        if let Ok(meta) = std::fs::symlink_metadata(cur) {
            if meta.file_type().is_symlink() {
                let target = cur.canonicalize().map_err(|_| format!("{} is a dangling symlink outside {label}", cur.display()))?;
                if !target.starts_with(root) {
                    return Err(format!("{} escapes {label}", path.display()));
                }
            }
            let base = cur.canonicalize().map_err(|e| format!("cannot resolve {} ({e})", cur.display()))?;
            if !base.starts_with(root) {
                return Err(format!("{} is outside {label}", path.display()));
            }
            let mut resolved = base;
            for part in tail.into_iter().rev() {
                resolved.push(part);
            }
            if !resolved.starts_with(root) {
                return Err(format!("{} is outside {label}", path.display()));
            }
            return Ok(resolved);
        }
        let Some(name) = cur.file_name() else {
            return Err(format!("{} is outside {label}", path.display()));
        };
        tail.push(name.to_os_string());
        let Some(parent) = cur.parent() else {
            return Err(format!("{} is outside {label}", path.display()));
        };
        cur = parent;
    }
}

#[cfg(test)]
#[path = "ai_automation_tests.rs"]
mod tests;
