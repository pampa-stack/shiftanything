use super::*;
use artcraft_launcher_core::ai_install::{AiRequest, AiTool, InstallScope, MARKER_FILE, marker};
use artcraft_launcher_core::automation::Operation;

struct Sandbox {
    dir: tempfile::TempDir,
    home: PathBuf,
    config: PathBuf,
    state: PathBuf,
    project: PathBuf,
    bridge: PathBuf,
}

impl Sandbox {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let home = root.join("home");
        let config = home.join(".config");
        let state = root.join("state");
        let project = home.join("progetto");
        let bridge = root.join("bridge");
        for folder in [&home, &config, &state, &project, &bridge] {
            std::fs::create_dir_all(folder).unwrap();
        }
        Self { dir, home, config, state, project, bridge }
    }

    fn root(&self) -> PathBuf {
        self.dir.path().canonicalize().unwrap()
    }

    fn roots(&self) -> AiAutomationRoots {
        let root = self.root();
        AiAutomationRoots::new(self.home.clone(), self.config.clone(), self.state.clone(), root.clone(), root).unwrap()
    }

    fn session(&self) -> AiAutomationSession {
        AiAutomationSession::new(self.roots(), Some(self.bridge.clone())).unwrap()
    }
}

fn mcp_entry_id() -> &'static str {
    "ai-modelcontextprotocol--servers"
}

fn repo_entry_id() -> &'static str {
    "ai-openinterpreter--openinterpreter"
}

/// A repository entry the catalog pins to a fixed tag with a checked hash.
fn repo_spec_entry_id() -> String {
    ai_catalog::catalog()
        .unwrap()
        .entries
        .iter()
        .find(|entry| entry.kind == "repo" && artcraft_launcher_core::ai_install::install_spec(&entry.id).is_some())
        .expect("a repository with a fixed tag")
        .id
        .clone()
}

fn mcp_with_env_id() -> String {
    let catalog = ai_catalog::catalog().unwrap();
    catalog
        .entries
        .iter()
        .find(|entry| entry.kind == "mcp" && install_spec(&entry.id).and_then(|s| s.mcp.as_ref()).is_some_and(|m| !m.env.is_empty()))
        .unwrap()
        .id
        .clone()
}

#[test]
fn confirmation_is_required_before_any_file_is_written() {
    let sb = Sandbox::new();
    let mut session = sb.session();
    let req = AiRequest {
        id: "req-confirm-1".into(),
        operation: Operation::Install,
        entry: mcp_entry_id().into(),
        scope: InstallScope::Global,
        tools: vec![AiTool::ClaudeCode, AiTool::Codex],
        project: None,
    };

    // Staging queues the request as awaiting approval without writing any config file.
    session.request(req.clone()).unwrap();
    assert_eq!(session.pending(), Some(&req));
    assert_eq!(session.results().get("req-confirm-1").map(String::as_str), Some("awaiting approval"));
    assert!(!sb.home.join(".claude.json").exists(), "staging must not write Claude config");
    assert!(!sb.home.join(".codex/config.toml").exists(), "staging must not write Codex config");

    // Rejecting clears pending and still writes nothing.
    let rejected = session.decide("req-confirm-1", false).unwrap();
    assert_eq!(rejected.state, "rejected");
    assert!(session.pending().is_none());
    assert!(!sb.home.join(".claude.json").exists(), "rejection must not write Claude config");
    assert!(!sb.home.join(".codex/config.toml").exists(), "rejection must not write Codex config");

    // A duplicate id is refused even after rejection.
    assert!(session.request(req.clone()).unwrap_err().contains("already processed"));

    // A fresh request approved via decide writes both configs and updates status.
    let approved_req = AiRequest { id: "req-confirm-2".into(), ..req };
    session.request(approved_req).unwrap();
    let outcome = session.decide("req-confirm-2", true).unwrap();
    assert!(outcome.errors.is_empty(), "{outcome:?}");
    assert_eq!(outcome.installed.len(), 2);
    assert!(sb.home.join(".claude.json").is_file());
    assert!(sb.home.join(".codex/config.toml").is_file());

    let entries = session.roots().status(Some(mcp_entry_id()), None).unwrap();
    let claude = entries[0].tools.iter().find(|t| t.tool == AiTool::ClaudeCode).unwrap();
    let codex = entries[0].tools.iter().find(|t| t.tool == AiTool::Codex).unwrap();
    assert_eq!(claude.state, "installed");
    assert_eq!(codex.state, "installed");
}

#[test]
fn operations_outside_profile_or_automation_roots_are_refused() {
    let sb = Sandbox::new();
    let outside = tempfile::tempdir().unwrap();
    let outside_proj = outside.path().canonicalize().unwrap();

    // 1. Project outside both home and automation roots is refused.
    let mut session = sb.session();
    let outside_req = AiRequest {
        id: "req-out-1".into(),
        operation: Operation::Install,
        entry: mcp_entry_id().into(),
        scope: InstallScope::Project,
        tools: vec![AiTool::ClaudeCode],
        project: Some(outside_proj.to_string_lossy().into_owned()),
    };
    assert!(session.request(outside_req).is_err());
    assert!(!outside_proj.join(".mcp.json").exists());

    // 2. Narrow write_root refuses writes to home/project outside write_root while reads inside read_root still work.
    let allowed_write = sb.home.join("allowed-only");
    std::fs::create_dir_all(&allowed_write).unwrap();
    let narrow_roots = AiAutomationRoots::new(sb.home.clone(), sb.config.clone(), sb.state.clone(), sb.root(), allowed_write).unwrap();
    assert!(narrow_roots.status(Some(mcp_entry_id()), None).is_ok());
    let mut narrow_session = AiAutomationSession::new(narrow_roots, None).unwrap();
    let project_req = AiRequest {
        id: "req-out-2".into(),
        operation: Operation::Install,
        entry: mcp_entry_id().into(),
        scope: InstallScope::Project,
        tools: vec![AiTool::ClaudeCode],
        project: Some(sb.project.to_string_lossy().into_owned()),
    };
    let err = narrow_session.request(project_req).unwrap_err();
    assert!(err.contains("automation-write-root"), "{err}");
    assert!(!sb.project.join(".mcp.json").exists());

    // 3. Narrow read_root refuses even read-only status outside read_root.
    let read_only_dir = sb.root().join("unrelated-read");
    std::fs::create_dir_all(&read_only_dir).unwrap();
    let bad_read_roots = AiAutomationRoots::new(sb.home.clone(), sb.config.clone(), sb.state.clone(), read_only_dir, sb.root()).unwrap();
    assert!(bad_read_roots.status(Some(mcp_entry_id()), None).unwrap_err().contains("automation-read-root"));

    // 4. A symlink inside the profile pointing outside automation-write-root is refused.
    #[cfg(unix)]
    {
        let escaped_file = outside_proj.join("escaped.json");
        std::fs::write(&escaped_file, "{}").unwrap();
        std::os::unix::fs::symlink(&escaped_file, sb.home.join(".claude.json")).unwrap();
        let mut s = sb.session();
        let req = AiRequest {
            id: "req-out-3".into(),
            operation: Operation::Install,
            entry: mcp_entry_id().into(),
            scope: InstallScope::Global,
            tools: vec![AiTool::ClaudeCode],
            project: None,
        };
        let err = s.request(req).unwrap_err();
        assert!(err.contains("escapes") || err.contains("outside"), "{err}");
        assert_eq!(std::fs::read_to_string(&escaped_file).unwrap(), "{}");
    }
}

#[test]
fn remove_and_undo_require_a_record_and_restore_previous_configuration() {
    let sb = Sandbox::new();
    let claude_path = sb.home.join(".claude.json");
    let mcp = install_spec(mcp_entry_id()).unwrap().mcp.as_ref().unwrap();

    // 1. A hand-written server (not recorded in ai-installs.json) is NEVER removed, even if its spec matches.
    let hand_written = serde_json::json!({
        "mcpServers": {
            "existing": {"command": "keep-me"},
            &mcp.name: mcp.to_json(AiTool::ClaudeCode),
        }
    })
    .to_string();
    std::fs::write(&claude_path, &hand_written).unwrap();
    let mut session = sb.session();
    let remove_unrecorded = AiRequest {
        id: "req-unrec-rem".into(),
        operation: Operation::Remove,
        entry: mcp_entry_id().into(),
        scope: InstallScope::Global,
        tools: vec![AiTool::ClaudeCode],
        project: None,
    };
    assert!(session.request(remove_unrecorded).unwrap_err().contains("nothing the launcher installed here to remove"));
    assert_eq!(std::fs::read_to_string(&claude_path).unwrap(), hand_written);

    // 2. A backup created outside our record (no entry in ai-installs.json) is NEVER restored by cancel/undo.
    let original = r#"{"mcpServers":{"existing":{"command":"keep-me"}}}"#;
    std::fs::write(&claude_path, original).unwrap();
    let raw_roots = AiRoots { home: sb.home.clone(), config_dir: sb.config.clone(), project: None };
    crate::ai_install::install_mcp(&raw_roots, AiTool::ClaudeCode, InstallScope::Global, mcp, &BTreeMap::new(), false).unwrap();
    let after_raw = std::fs::read_to_string(&claude_path).unwrap();
    let undo_unrecorded = AiRequest {
        id: "req-unrec-undo".into(),
        operation: Operation::Cancel,
        entry: mcp_entry_id().into(),
        scope: InstallScope::Global,
        tools: vec![AiTool::ClaudeCode],
        project: None,
    };
    assert!(session.request(undo_unrecorded).unwrap_err().contains("nothing the launcher installed here to undo"));
    assert_eq!(std::fs::read_to_string(&claude_path).unwrap(), after_raw);

    // 3. Recorded install -> cancel (undo) restores the pre-install file byte for byte and clears the record.
    let sb2 = Sandbox::new();
    let claude2 = sb2.home.join(".claude.json");
    std::fs::write(&claude2, original).unwrap();
    let mut session2 = sb2.session();
    let install = AiRequest {
        id: "req-u-1".into(),
        operation: Operation::Install,
        entry: mcp_entry_id().into(),
        scope: InstallScope::Global,
        tools: vec![AiTool::ClaudeCode],
        project: None,
    };
    session2.request(install.clone()).unwrap();
    session2.decide("req-u-1", true).unwrap();
    let installed_text = std::fs::read_to_string(&claude2).unwrap();
    assert!(installed_text.contains("existing") && installed_text.contains(&mcp.name), "{installed_text}");

    let undo_install = AiRequest { id: "req-u-2".into(), operation: Operation::Cancel, ..install.clone() };
    session2.request(undo_install).unwrap();
    let undone = session2.decide("req-u-2", true).unwrap();
    assert!(undone.undone.is_some());
    assert_eq!(std::fs::read_to_string(&claude2).unwrap(), original);
    let after_undo = session2.roots().status(Some(mcp_entry_id()), None).unwrap();
    assert_eq!(after_undo[0].tools.iter().find(|t| t.tool == AiTool::ClaudeCode).unwrap().state, "not_installed");
    assert!(after_undo[0].recorded.is_empty());
    // A second undo without a record is refused.
    assert!(session2.request(AiRequest { id: "req-u-3".into(), operation: Operation::Cancel, ..install.clone() }).is_err());

    // 4. Recorded install -> remove deletes our server while keeping existing config, and clears the record.
    session2.request(AiRequest { id: "req-u-4".into(), ..install.clone() }).unwrap();
    session2.decide("req-u-4", true).unwrap();
    let remove = AiRequest { id: "req-u-5".into(), operation: Operation::Remove, ..install.clone() };
    session2.request(remove).unwrap();
    session2.decide("req-u-5", true).unwrap();
    let after_remove = session2.roots().status(Some(mcp_entry_id()), None).unwrap();
    assert_eq!(after_remove[0].tools.iter().find(|t| t.tool == AiTool::ClaudeCode).unwrap().state, "not_installed");
    assert!(after_remove[0].recorded.is_empty());
    assert!(std::fs::read_to_string(&claude2).unwrap().contains("keep-me"));
    // Without a record left, both remove and cancel are refused.
    assert!(session2.request(AiRequest { id: "req-u-6".into(), operation: Operation::Remove, ..install.clone() }).is_err());
    assert!(session2.request(AiRequest { id: "req-u-7".into(), operation: Operation::Cancel, ..install }).is_err());
}

#[test]
fn env_variables_keep_placeholders_and_never_write_secrets() {
    let sb = Sandbox::new();
    let mut session = sb.session();
    let entry_id = mcp_with_env_id();
    let spec = install_spec(&entry_id).unwrap().mcp.as_ref().unwrap();
    let req = AiRequest {
        id: "req-env-1".into(),
        operation: Operation::Install,
        entry: entry_id,
        scope: InstallScope::Project,
        tools: vec![AiTool::ClaudeCode, AiTool::VsCode],
        project: Some(sb.project.to_string_lossy().into_owned()),
    };
    session.request(req).unwrap();
    session.decide("req-env-1", true).unwrap();

    let claude = std::fs::read_to_string(sb.project.join(".mcp.json")).unwrap();
    let vscode = std::fs::read_to_string(sb.project.join(".vscode/mcp.json")).unwrap();
    for var in &spec.env {
        assert!(claude.contains(&format!("${{{var}}}")), "{claude}");
        assert!(vscode.contains(&format!("${{env:{var}}}")), "{vscode}");
    }
}

#[test]
fn open_only_opens_a_recorded_marked_repository_inside_roots() {
    let sb = Sandbox::new();
    let mut session = sb.session();
    let open_req = AiRequest {
        id: "req-open-1".into(),
        operation: Operation::Open,
        entry: repo_entry_id().into(),
        scope: InstallScope::Project,
        tools: vec![],
        project: None,
    };
    // Nothing recorded yet: refused.
    assert!(session.request(open_req.clone()).unwrap_err().contains("no repository clone recorded"));

    // Record a clone directory with our marker inside the fake home/project.
    let clone_dir = sb.project.join("openinterpreter");
    std::fs::create_dir_all(&clone_dir).unwrap();
    std::fs::write(clone_dir.join(MARKER_FILE), marker(repo_entry_id(), "https://github.com/OpenInterpreter/open-interpreter").to_string()).unwrap();
    let record = AiRecord {
        entry: repo_entry_id().into(),
        kind: "repo".into(),
        tool: None,
        scope: InstallScope::Project,
        project: Some(sb.project.to_string_lossy().into_owned()),
        path: clone_dir.to_string_lossy().into_owned(),
    };
    session.roots().save_records(&[record]).unwrap();

    let mut opened_path = None;
    session.request(AiRequest { id: "req-open-2".into(), ..open_req.clone() }).unwrap();
    let outcome = session
        .decide_with_opener("req-open-2", true, |path| {
            opened_path = Some(path.to_path_buf());
            Ok(())
        })
        .unwrap();
    assert_eq!(opened_path, Some(clone_dir.canonicalize().unwrap()));
    assert_eq!(outcome.opened, Some(clone_dir.canonicalize().unwrap().to_string_lossy().into_owned()));

    // A tampered record pointing outside home/roots is refused.
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join(MARKER_FILE), marker(repo_entry_id(), "https://github.com/OpenInterpreter/open-interpreter").to_string())
        .unwrap();
    session
        .roots()
        .save_records(&[AiRecord {
            entry: repo_entry_id().into(),
            kind: "repo".into(),
            tool: None,
            scope: InstallScope::Project,
            project: Some(sb.project.to_string_lossy().into_owned()),
            path: outside.path().to_string_lossy().into_owned(),
        }])
        .unwrap();
    assert!(session.request(AiRequest { id: "req-open-3".into(), ..open_req }).unwrap_err().contains("outside"));
}

#[test]
fn bridge_queues_polls_approves_and_publishes_ai_snapshot() {
    let sb = Sandbox::new();
    let mut session = sb.session();
    let initial = session.publish().unwrap();
    assert!(!initial.ai.is_empty());

    let req = AiRequest {
        id: "bridge-1".into(),
        operation: Operation::Install,
        entry: mcp_entry_id().into(),
        scope: InstallScope::Global,
        tools: vec![AiTool::Cursor],
        project: None,
    };
    crate::automation::queue_ai_in(&sb.bridge, &req).unwrap();
    assert_eq!(crate::automation::queue_ai_in(&sb.bridge, &req), Err(crate::automation::QueueError::Busy));

    // Polling moves the request to pending (awaiting approval); nothing written yet.
    let pending = session.poll_bridge().unwrap().unwrap();
    assert_eq!(pending.id, "bridge-1");
    assert!(!sb.home.join(".cursor/mcp.json").exists());
    let snap = crate::automation::published_snapshot_in(&sb.bridge).unwrap();
    assert_eq!(snap.results.get("bridge-1").map(String::as_str), Some("awaiting approval"));

    // Approval executes and publishes updated AI status + outcome to snapshot.json.
    session.decide("bridge-1", true).unwrap();
    let snap = crate::automation::published_snapshot_in(&sb.bridge).unwrap();
    assert!(snap.results.get("bridge-1").is_some_and(|s| s.starts_with("completed:")));
    let entry = snap.ai.iter().find(|e| e.id == mcp_entry_id()).unwrap();
    assert_eq!(entry.tools.iter().find(|t| t.tool == AiTool::Cursor).unwrap().state, "installed");
}

fn tag_archive(tag: &str, readme: &str) -> Vec<u8> {
    use std::io::Write;
    let mut out = tar::Builder::new(Vec::new());
    let mut header = tar::Header::new_gnu();
    header.set_size(readme.len() as u64);
    header.set_mode(0o644);
    out.append_data(&mut header, format!("openinterpreter-{tag}/README.md"), readme.as_bytes()).unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(&out.into_inner().unwrap()).unwrap();
    gz.finish().unwrap()
}

/// Installing, updating and removing a repository entry through the confined session path: the
/// record is written once, Aggiorna swaps in the new tag, Elimina takes away only the marked folder.
#[test]
fn a_repository_installs_updates_and_is_removed_from_its_pinned_tag() {
    let sb = Sandbox::new();
    let roots = sb.roots();
    let entry = ai_catalog::entry(repo_entry_id()).unwrap();
    let (v1, v2) = (tag_archive("v1", "one"), tag_archive("v2", "two"));
    let pin = |tag: &str, bytes: &[u8]| SourceSpec {
        tag: tag.into(),
        commit: "c".repeat(40),
        archive: format!("https://codeload.github.com/OpenInterpreter/open-interpreter/tar.gz/refs/tags/{tag}"),
        sha256: crate::ai_install::bytes_hash(bytes),
        bytes: bytes.len() as u64,
    };
    let (pin1, pin2) = (pin("v1", &v1), pin("v2", &v2));
    let request = AiRequest {
        id: "req-pin-1".into(),
        operation: Operation::Install,
        entry: repo_entry_id().into(),
        scope: InstallScope::Project,
        tools: vec![],
        project: Some(sb.project.to_string_lossy().into_owned()),
    };
    let project_roots = roots.ai_roots(roots.validate_project(request.project.as_deref(), true).unwrap());
    let mut records = Vec::new();
    let mut outcome = AiOutcome { id: request.id.clone(), ..Default::default() };
    let serve = |bytes: Vec<u8>| move |_: &str, _: &SourceSpec| Ok(bytes.clone());
    roots
        .install_repo_entry(&project_roots, entry, &request, &PinnedSource { source: &pin1, fetch: &serve(v1.clone()) }, &mut records, &mut outcome)
        .unwrap();
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
    assert_eq!(records.len(), 1);
    let folder = PathBuf::from(&records[0].path);
    assert_eq!(std::fs::read_to_string(folder.join("README.md")).unwrap(), "one");
    roots.save_records(&records).unwrap();

    let update = AiRequest { id: "req-pin-2".into(), operation: Operation::Update, ..request.clone() };
    let done = roots.update_repo_entry(entry, &update, &PinnedSource { source: &pin2, fetch: &serve(v2.clone()) }).unwrap();
    assert!(done.state.starts_with("completed: updated"), "{}", done.state);
    assert_eq!(std::fs::read_to_string(folder.join("README.md")).unwrap(), "two");
    let again = roots.update_repo_entry(entry, &update, &PinnedSource { source: &pin2, fetch: &serve(v2.clone()) }).unwrap();
    assert!(again.state.contains("already at v2"), "{}", again.state);

    // A download that does not match the pinned hash fails with the reason, and the folder stays.
    let refused = roots.update_repo_entry(entry, &update, &PinnedSource { source: &pin("v3", &v1), fetch: &serve(v2.clone()) }).unwrap();
    assert!(refused.state.starts_with("failed") && refused.state.contains("does not match"), "{}", refused.state);
    assert_eq!(std::fs::read_to_string(folder.join("README.md")).unwrap(), "two");

    let removed = roots.execute_remove(&AiRequest { id: "req-pin-3".into(), operation: Operation::Remove, ..request }).unwrap();
    assert!(removed.errors.is_empty(), "{:?}", removed.errors);
    assert!(!folder.exists());
    assert!(sb.project.is_dir());
}

/// A skill comes from the same checked archive as a repository: only the folders the catalog names
/// are copied, and a download that does not match its hash leaves the client's folder as it was.
#[test]
fn a_skill_installs_the_named_folders_from_its_checked_archive_only() {
    use std::io::Write;
    let sb = Sandbox::new();
    let roots = sb.roots();
    let catalog = artcraft_launcher_core::ai_install::install_catalog().unwrap();
    let spec = catalog
        .entries
        .iter()
        .find(|s| s.source.is_some() && !s.skills.is_empty() && ai_catalog::entry(&s.id).is_some_and(|e| e.kind == "skill"))
        .unwrap();
    let entry = ai_catalog::entry(&spec.id).unwrap();
    let tool = tools_for(entry)[0];
    let wanted = &spec.skills[0];
    let name = wanted.rsplit('/').next().unwrap_or(wanted).to_string();

    let mut out = tar::Builder::new(Vec::new());
    let files = spec.skills.iter().map(|folder| (format!("{folder}/SKILL.md"), "the skill")).chain([("other/SKILL.md".to_string(), "not asked for")]);
    for (path, body) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(body.len() as u64);
        header.set_mode(0o644);
        out.append_data(&mut header, format!("top-v1/{path}"), body.as_bytes()).unwrap();
    }
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gz.write_all(&out.into_inner().unwrap()).unwrap();
    let bytes = gz.finish().unwrap();
    let good = SourceSpec { sha256: crate::ai_install::bytes_hash(&bytes), bytes: bytes.len() as u64, ..spec.source.clone().unwrap() };
    let request = AiRequest {
        id: "req-skill-1".into(),
        operation: Operation::Install,
        entry: spec.id.clone(),
        scope: InstallScope::Global,
        tools: vec![tool],
        project: None,
    };
    let skills_dir = roots.ai_roots(None).skills_dir(tool, InstallScope::Global).unwrap();
    let serve = |bytes: Vec<u8>| move |_: &str, _: &SourceSpec| Ok(bytes.clone());
    let mut outcome = AiOutcome { id: request.id.clone(), ..Default::default() };

    // A hash that is not the archive's: nothing reaches the client's folder.
    let lying = SourceSpec { sha256: "0".repeat(64), ..good.clone() };
    let refused = roots.install_skill_entry(
        &roots.ai_roots(None),
        &request,
        spec,
        &PinnedSource { source: &lying, fetch: &serve(bytes.clone()) },
        &mut Vec::new(),
        &mut outcome,
    );
    assert!(refused.unwrap_err().contains("does not match"));
    assert!(!skills_dir.exists());

    let mut records = Vec::new();
    roots
        .install_skill_entry(&roots.ai_roots(None), &request, spec, &PinnedSource { source: &good, fetch: &serve(bytes) }, &mut records, &mut outcome)
        .unwrap();
    assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);
    assert_eq!(std::fs::read_to_string(skills_dir.join(&name).join("SKILL.md")).unwrap(), "the skill");
    assert!(!skills_dir.join("other").exists());
    assert_eq!(records.len(), spec.skills.len());
}

/// Aggiorna works on the recorded folder (`record.path`), never on `project.join(name)`: a
/// voice installed beside an old 0.28/0.29 clone lives in `<name>-2`, and an update through
/// the confirmed session path (`request` + `decide`) must refresh that folder, leaving the
/// old clone untouched.
#[test]
fn update_uses_the_recorded_folder_not_the_guessed_name() {
    let sb = Sandbox::new();
    let mut session = sb.session();
    let catalog = ai_catalog::catalog().unwrap();
    let entry = catalog
        .entries
        .iter()
        .find(|e| e.kind == "repo" && artcraft_launcher_core::ai_install::install_spec(&e.id).is_some())
        .expect("a repository with a fixed tag");
    let name = crate::ai_install::repo_folder_name(&entry.repo).unwrap().to_string();
    // An old 0.28/0.29 clone still sits at `<name>`: marked, with `.git`, never touched.
    let old = sb.project.join(&name);
    std::fs::create_dir_all(old.join(".git")).unwrap();
    std::fs::write(old.join("README.md"), "old clone").unwrap();
    std::fs::write(old.join(MARKER_FILE), marker(&entry.id, &entry.repo).to_string()).unwrap();

    let (v1, v2) = (tag_archive("v1", "one"), tag_archive("v2", "two"));
    let pin = |tag: &str, bytes: &[u8]| SourceSpec {
        tag: tag.into(),
        commit: "c".repeat(40),
        archive: format!("https://codeload.github.com/x/y/tar.gz/refs/tags/{tag}"),
        sha256: crate::ai_install::bytes_hash(bytes),
        bytes: bytes.len() as u64,
    };
    let (pin1, pin2) = (pin("v1", &v1), pin("v2", &v2));
    set_mock_source_for_test(&entry.id, pin1.clone(), vec![("v1".into(), v1.clone()), ("v2".into(), v2.clone())], &entry.repo);

    let project = sb.project.to_string_lossy().into_owned();
    let install = AiRequest {
        id: "req-rec-1".into(),
        operation: Operation::Install,
        entry: entry.id.clone(),
        scope: InstallScope::Project,
        tools: vec![],
        project: Some(project.clone()),
    };
    session.request(install).unwrap();
    let done = session.decide("req-rec-1", true).unwrap();
    assert!(done.errors.is_empty(), "{done:?}");
    assert_eq!(done.installed.len(), 1);
    let dest = PathBuf::from(&done.installed[0].path);
    assert_eq!(dest, sb.project.join(format!("{name}-2")), "install goes beside the old clone");
    assert_eq!(std::fs::read_to_string(dest.join("README.md")).unwrap(), "one");
    assert_eq!(std::fs::read_to_string(old.join("README.md")).unwrap(), "old clone");

    set_mock_source_for_test(&entry.id, pin2.clone(), vec![("v1".into(), v1.clone()), ("v2".into(), v2.clone())], &entry.repo);
    let update = AiRequest {
        id: "req-rec-2".into(),
        operation: Operation::Update,
        entry: entry.id.clone(),
        scope: InstallScope::Project,
        tools: vec![],
        project: Some(project.clone()),
    };
    session.request(update).unwrap();
    let updated = session.decide("req-rec-2", true).unwrap();
    assert!(updated.errors.is_empty(), "{updated:?}");
    assert!(updated.state.contains("updated"), "{}", updated.state);
    assert_eq!(std::fs::read_to_string(dest.join("README.md")).unwrap(), "two");
    assert_eq!(std::fs::read_to_string(old.join("README.md")).unwrap(), "old clone");
    clear_mock_source_for_test();
}

/// Aggiorna goes through the session's own validation: it needs a record of an install here, and
/// a repository that has a fixed tag and hash; without either it is refused with its reason.
#[test]
fn update_is_validated_by_the_session_against_its_records() {
    let sb = Sandbox::new();
    let roots = sb.roots();
    let catalog = ai_catalog::catalog().unwrap();
    let entry = catalog
        .entries
        .iter()
        .find(|e| e.kind == "repo" && artcraft_launcher_core::ai_install::install_spec(&e.id).is_some())
        .expect("a repository with a fixed tag");
    let without = catalog.entries.iter().find(|e| e.kind == "repo" && artcraft_launcher_core::ai_install::install_spec(&e.id).is_none()).unwrap();
    let request = |id: &str| AiRequest {
        id: "req-upd-1".into(),
        operation: Operation::Update,
        entry: id.into(),
        scope: InstallScope::Project,
        tools: vec![],
        project: Some(sb.project.to_string_lossy().into_owned()),
    };
    // An entry without a fixed tag is refused before anything is looked at.
    assert!(roots.validate_request(&request(&without.id)).unwrap_err().contains("fixed tag"));
    let error = roots.validate_request(&request(&entry.id)).unwrap_err();
    assert!(error.contains("nothing the launcher installed here to update"), "{error}");
    let record = AiRecord {
        entry: entry.id.clone(),
        kind: "repo".into(),
        tool: None,
        scope: InstallScope::Project,
        project: Some(sb.project.to_string_lossy().into_owned()),
        path: sb.project.join("x").to_string_lossy().into_owned(),
    };
    roots.save_records(&[record]).unwrap();
    assert!(roots.validate_request(&request(&entry.id)).is_ok(), "{:?}", roots.validate_request(&request(&entry.id)));
}

/// Aggiorna without a recorded install refuses, like `validate_request` does: it never falls
/// back to `<project>/<name>`, so an unvalidated path cannot touch a folder never installed.
#[test]
fn update_refuses_without_a_recorded_folder() {
    let sb = Sandbox::new();
    let roots = sb.roots();
    let entry = ai_catalog::entry(repo_entry_id()).unwrap();
    let name = repo_folder_name(&entry.repo).unwrap();
    // A folder with the install name sits in the project, but nothing was recorded.
    let decoy = sb.project.join(&name);
    std::fs::create_dir_all(&decoy).unwrap();
    std::fs::write(decoy.join("mine.txt"), "mine").unwrap();
    let update = AiRequest {
        id: "req-pin-norec".into(),
        operation: Operation::Update,
        entry: repo_entry_id().into(),
        scope: InstallScope::Project,
        tools: vec![],
        project: Some(sb.project.to_string_lossy().into_owned()),
    };
    let v1 = tag_archive("v1", "one");
    let pin = SourceSpec {
        tag: "v1".into(),
        commit: "c".repeat(40),
        archive: format!("https://codeload.github.com/OpenInterpreter/open-interpreter/tar.gz/refs/tags/v1"),
        sha256: crate::ai_install::bytes_hash(&v1),
        bytes: v1.len() as u64,
    };
    let serve = |bytes: Vec<u8>| move |_: &str, _: &SourceSpec| Ok(bytes.clone());
    let error = roots.update_repo_entry(entry, &update, &PinnedSource { source: &pin, fetch: &serve(v1.clone()) }).unwrap_err();
    assert!(error.contains("nothing the launcher installed here to update"), "{error}");
    assert_eq!(std::fs::read_to_string(decoy.join("mine.txt")).unwrap(), "mine");
}

/// Aggiorna writes to the recorded folder, not `<project>/<nome>`: a 0.28/0.29 clone kept
/// beside it as `<nome>-2` is updated in place.
#[test]
fn update_writes_to_the_recorded_folder_beside_an_old_clone() {
    let sb = Sandbox::new();
    let roots = sb.roots();
    let entry = ai_catalog::entry(repo_entry_id()).unwrap();
    let name = repo_folder_name(&entry.repo).unwrap();
    let recorded = sb.project.join(format!("{name}-2"));
    std::fs::create_dir_all(&recorded).unwrap();
    let record = AiRecord {
        entry: entry.id.clone(),
        kind: "repo".into(),
        tool: None,
        scope: InstallScope::Project,
        project: Some(sb.project.to_string_lossy().into_owned()),
        path: recorded.to_string_lossy().into_owned(),
    };
    roots.save_records(&[record]).unwrap();
    let project = roots.validate_project(Some(&sb.project.to_string_lossy()), true).unwrap().unwrap();
    let project_text = Some(project.to_string_lossy().into_owned());
    let probe = AiRequest {
        id: "req-pin-probe".into(),
        operation: Operation::Update,
        entry: repo_entry_id().into(),
        scope: InstallScope::Project,
        tools: vec![],
        project: project_text.clone(),
    };
    assert_eq!(roots.recorded_repo_dest(&probe, project_text.as_deref()).unwrap(), Some(recorded.clone()));

    // The recorded folder is really updated: v1 in, v2 after.
    let (v1, v2) = (tag_archive("v1", "one"), tag_archive("v2", "two"));
    let pin = |tag: &str, bytes: &[u8]| SourceSpec {
        tag: tag.into(),
        commit: "c".repeat(40),
        archive: format!("https://codeload.github.com/OpenInterpreter/open-interpreter/tar.gz/refs/tags/{tag}"),
        sha256: crate::ai_install::bytes_hash(bytes),
        bytes: bytes.len() as u64,
    };
    let (pin1, pin2) = (pin("v1", &v1), pin("v2", &v2));
    let request = AiRequest {
        id: "req-pin-2".into(),
        operation: Operation::Update,
        entry: repo_entry_id().into(),
        scope: InstallScope::Project,
        tools: vec![],
        project: Some(sb.project.to_string_lossy().into_owned()),
    };
    let serve = |bytes: Vec<u8>| move |_: &str, _: &SourceSpec| Ok(bytes.clone());
    // Seed the recorded folder as ours at v1: marker + files the update compares against.
    std::fs::write(recorded.join("README.md"), "one").unwrap();
    let files: std::collections::BTreeMap<String, String> = crate::ai_install::tree_hashes(&recorded).unwrap();
    let marker = artcraft_launcher_core::ai_install::pinned_marker(&entry.id, &entry.repo, &pin1, &files);
    std::fs::write(recorded.join(MARKER_FILE), serde_json::to_string_pretty(&marker).unwrap()).unwrap();
    let done = roots.update_repo_entry(entry, &request, &PinnedSource { source: &pin2, fetch: &serve(v2.clone()) }).unwrap();
    assert!(done.errors.is_empty(), "{done:?}");
    assert!(done.state.starts_with("completed: updated"), "{}", done.state);
    assert_eq!(std::fs::read_to_string(recorded.join("README.md")).unwrap(), "two");
    assert!(!sb.project.join(&name).exists(), "the `<nome>` folder beside the recorded one is untouched");
}

/// Aggiorna follows the latest matching record: install, folder deleted by hand, reinstall in
/// another name — the update targets the live folder, never the deleted first one.
#[test]
fn update_uses_the_latest_record_after_reinstall_beside_a_deleted_folder() {
    let sb = Sandbox::new();
    let roots = sb.roots();
    let entry = ai_catalog::entry(repo_entry_id()).unwrap();
    let name = repo_folder_name(&entry.repo).unwrap();
    let first = sb.project.join(&name);
    let live = sb.project.join(format!("{name}-2"));
    std::fs::create_dir_all(&live).unwrap();
    // The first folder was deleted by hand; only the reinstall folder is alive.
    assert!(!first.exists());
    let project_text = Some(sb.project.to_string_lossy().into_owned());
    let record = |path: &PathBuf| AiRecord {
        entry: entry.id.clone(),
        kind: "repo".into(),
        tool: None,
        scope: InstallScope::Project,
        project: project_text.clone(),
        path: path.to_string_lossy().into_owned(),
    };
    roots.save_records(&[record(&first), record(&live)]).unwrap();
    let probe = AiRequest {
        id: "req-pin-latest".into(),
        operation: Operation::Update,
        entry: repo_entry_id().into(),
        scope: InstallScope::Project,
        tools: vec![],
        project: project_text.clone(),
    };
    assert_eq!(roots.recorded_repo_dest(&probe, project_text.as_deref()).unwrap(), Some(live.clone()));

    let (v1, v2) = (tag_archive("v1", "one"), tag_archive("v2", "two"));
    let pin = |tag: &str, bytes: &[u8]| SourceSpec {
        tag: tag.into(),
        commit: "c".repeat(40),
        archive: format!("https://codeload.github.com/OpenInterpreter/open-interpreter/tar.gz/refs/tags/{tag}"),
        sha256: crate::ai_install::bytes_hash(bytes),
        bytes: bytes.len() as u64,
    };
    let (pin1, pin2) = (pin("v1", &v1), pin("v2", &v2));
    let serve = |bytes: Vec<u8>| move |_: &str, _: &SourceSpec| Ok(bytes.clone());
    std::fs::write(live.join("README.md"), "one").unwrap();
    let files: std::collections::BTreeMap<String, String> = crate::ai_install::tree_hashes(&live).unwrap();
    let marker = artcraft_launcher_core::ai_install::pinned_marker(&entry.id, &entry.repo, &pin1, &files);
    std::fs::write(live.join(MARKER_FILE), serde_json::to_string_pretty(&marker).unwrap()).unwrap();
    let done = roots.update_repo_entry(entry, &probe, &PinnedSource { source: &pin2, fetch: &serve(v2.clone()) }).unwrap();
    assert!(done.errors.is_empty(), "{done:?}");
    assert!(done.state.starts_with("completed: updated"), "{}", done.state);
    assert_eq!(std::fs::read_to_string(live.join("README.md")).unwrap(), "two");
}

/// A broken `ai-installs.json` surfaces its error on Aggiorna instead of silently falling back
/// to `<project>/<nome>`.
#[test]
fn update_shows_record_read_errors_instead_of_swallowing_them() {
    let sb = Sandbox::new();
    let roots = sb.roots();
    std::fs::write(roots.records_path(), "{ not json").unwrap();
    let project_text = Some(sb.project.to_string_lossy().into_owned());
    let request = AiRequest {
        id: "req-pin-broken".into(),
        operation: Operation::Update,
        entry: repo_spec_entry_id(),
        scope: InstallScope::Project,
        tools: vec![],
        project: project_text.clone(),
    };
    let error = roots.recorded_repo_dest(&request, project_text.as_deref()).unwrap_err();
    assert!(error.contains("ai-installs.json"), "{error}");
    let error = roots.validate_request(&request).unwrap_err();
    assert!(error.contains("ai-installs.json"), "{error}");
}
