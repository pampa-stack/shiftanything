//! One-click installation of AI catalog entries (#211): the filesystem half.
//!
//! Deterministic writes only, in the style of [`crate::agents`]: a client configuration that
//! does not parse is never overwritten, a same-named entry that is not the one being installed
//! is never replaced, and every write first leaves a backup copy (`<file>.bak-211`) that
//! [`undo`] restores. Skills are copied folders with a marker file; repos are unpacked tag
//! archives with the same marker, so removal only ever deletes what this module installed.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use artcraft_launcher_core::ai_install::{AiTool, Detection, InstallScope, MARKER_FILE, McpSpec, detect_json, detect_toml, marker, spec_placeholder};
use serde_json::{Map, Value};

/// The roots installs resolve against: the user's home and, for project scope, one project.
#[derive(Clone, Debug)]
pub struct AiRoots {
    pub home: PathBuf,
    pub config_dir: PathBuf,
    pub project: Option<PathBuf>,
}

impl AiRoots {
    /// The roots of this machine.
    pub fn system(project: Option<PathBuf>) -> Option<AiRoots> {
        Some(AiRoots { home: dirs::home_dir()?, config_dir: dirs::config_dir()?, project })
    }

    /// The MCP configuration file for `tool` at `scope`. VS Code's global file is the user
    /// profile `mcp.json` of the default profile (the editor-managed format's user destination,
    /// «MCP: Open User Configuration» in the official reference); other profiles keep their own.
    pub fn config_path(&self, tool: AiTool, scope: InstallScope) -> Result<PathBuf, String> {
        Ok(match scope {
            InstallScope::Project => self.project.as_ref().ok_or("no project folder chosen")?.join(tool.project_config()),
            InstallScope::Global => match tool {
                AiTool::ClaudeCode => self.home.join(".claude.json"),
                AiTool::Codex => self.home.join(".codex").join("config.toml"),
                AiTool::Cursor => self.home.join(".cursor").join("mcp.json"),
                AiTool::VsCode => self.config_dir.join("Code").join("User").join("mcp.json"),
            },
        })
    }

    /// The skills folder for `tool` at `scope`.
    pub fn skills_dir(&self, tool: AiTool, scope: InstallScope) -> Result<PathBuf, String> {
        Ok(match scope {
            InstallScope::Project => self.project.as_ref().ok_or("no project folder chosen")?.join(tool.project_skills_dir()),
            InstallScope::Global => self.home.join(tool.global_skills_dir()),
        })
    }
}

/// Where the launcher keeps configuration backups: inside its own config folder, never
/// inside a user's project (where a `.bak` file could be committed by mistake).
pub fn backup_dir(roots: &AiRoots) -> PathBuf {
    roots.config_dir.join("ShiftAnything").join("ai-backups")
}

fn file_hash(path: &Path) -> Option<String> {
    use sha2::Digest;
    let bytes = std::fs::read(path).ok()?;
    Some(format!("{:x}", sha2::Sha256::digest(&bytes)))
}

pub(crate) fn bytes_hash(bytes: &[u8]) -> String {
    use sha2::Digest;
    format!("{:x}", sha2::Sha256::digest(bytes))
}

/// One recorded write: the backup taken before it and the hash of the file as written.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct BackupEntry {
    /// The server whose install/remove made this write: undo may only invert its own.
    #[serde(default)]
    owner: String,
    file: Option<String>,
    after: String,
    undone: bool,
}

fn manifest_path(roots: &AiRoots, config: &Path) -> PathBuf {
    backup_dir(roots).join(format!("{}.json", bytes_hash(config.to_string_lossy().as_bytes())))
}

fn load_manifest(roots: &AiRoots, config: &Path) -> Vec<BackupEntry> {
    std::fs::read(manifest_path(roots, config)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn save_manifest(roots: &AiRoots, config: &Path, entries: &[BackupEntry]) -> Result<(), String> {
    let dir = backup_dir(roots);
    std::fs::create_dir_all(&dir).map_err(|e| format!("couldn't create {} ({e})", dir.display()))?;
    let bytes = serde_json::to_vec_pretty(entries).map_err(|e| e.to_string())?;
    crate::paths::write_atomic(&manifest_path(roots, config), &bytes)
}

/// Snapshot `config` into the backup folder before a write. Returns the snapshot's file
/// name (`None` when there is no file yet: undo then removes the file we created).
pub fn backup(roots: &AiRoots, config: &Path) -> Result<Option<String>, String> {
    if !config.is_file() {
        return Ok(None);
    }
    let dir = backup_dir(roots);
    std::fs::create_dir_all(&dir).map_err(|e| format!("couldn't create {} ({e})", dir.display()))?;
    let seq = load_manifest(roots, config).len();
    let name = config.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let key = bytes_hash(config.to_string_lossy().as_bytes());
    let file = format!("{}-{name}-{seq}.bak", &key[..16]);
    std::fs::copy(config, dir.join(&file)).map_err(|e| format!("couldn't back up {} ({e})", config.display()))?;
    Ok(Some(file))
}

/// Record a finished write in the manifest, so [`undo`] can invert exactly this write.
pub fn note_write(roots: &AiRoots, config: &Path, backup_file: Option<String>, owner: &str) -> Result<(), String> {
    let mut entries = load_manifest(roots, config);
    entries.push(BackupEntry { owner: owner.to_string(), file: backup_file, after: file_hash(config).unwrap_or_default(), undone: false });
    save_manifest(roots, config, &entries)
}

/// Undo the most recent not-yet-undone write to `config`. Refused when the file changed
/// since that write, so undo never erases newer changes by the client or the user.
pub fn undo(roots: &AiRoots, config: &Path, owner: &str) -> Result<(), String> {
    let mut entries = load_manifest(roots, config);
    let Some(index) = entries.iter().rposition(|e| !e.undone && e.owner == owner) else {
        return Err(format!("no backup to restore for {}", config.display()));
    };
    // Only the newest write on the file can be inverted: undoing an older one would
    // silently remove a later install of another entry on the same file.
    if entries.iter().rposition(|e| !e.undone) != Some(index) {
        return Err("a later install changed this file after this one; undo that one first".into());
    }
    if file_hash(config).as_deref() != Some(entries[index].after.as_str()) {
        return Err(format!("{} changed since the install; undo is refused so newer changes are kept", config.display()));
    }
    match &entries[index].file {
        Some(file) => {
            let bytes = std::fs::read(backup_dir(roots).join(file)).map_err(|e| format!("couldn't read the backup ({e})"))?;
            crate::paths::write_atomic(config, &bytes)?;
        }
        None => {
            std::fs::remove_file(config).map_err(|e| format!("couldn't remove {} ({e})", config.display()))?;
        }
    }
    entries[index].undone = true;
    save_manifest(roots, config, &entries)
}

fn read_json_config(path: &Path) -> Result<Option<Map<String, Value>>, String> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("couldn't read {} ({e})", path.display())),
    };
    if bytes.iter().all(u8::is_ascii_whitespace) {
        return Ok(Some(Map::new()));
    }
    match serde_json::from_slice::<Value>(&bytes) {
        Ok(Value::Object(m)) => Ok(Some(m)),
        _ => Err(format!("{} is not valid JSON; it is left unchanged", path.display())),
    }
}

fn read_toml_config(path: &Path) -> Result<Option<String>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("couldn't read {} ({e})", path.display())),
    };
    toml::from_str::<toml::Value>(&text).map_err(|e| format!("{} is not valid TOML ({e}); it is left unchanged", path.display()))?;
    Ok(Some(text))
}

/// Whether `spec` is already in the target configuration.
pub fn mcp_state(roots: &AiRoots, tool: AiTool, scope: InstallScope, spec: &McpSpec) -> Result<Detection, String> {
    let path = roots.config_path(tool, scope)?;
    if tool.is_toml() {
        let Some(text) = read_toml_config(&path)? else { return Ok(Detection::NotInstalled) };
        let parsed: toml::Value = toml::from_str(&text).map_err(|e| e.to_string())?;
        return Ok(detect_toml(&parsed, spec));
    }
    let Some(root) = read_json_config(&path)? else { return Ok(Detection::NotInstalled) };
    Ok(detect_json(&Value::Object(root), tool, spec))
}

/// Refuse placeholder commands from catalog data (e.g. `/path/to/…`, `<python>`): writing one
/// would install a server that can never start.
fn check_no_placeholder(spec: &McpSpec) -> Result<(), String> {
    if spec_placeholder(spec).is_some() {
        return Err(format!("the verified command for `{}` still contains a placeholder; it is not installed", spec.name));
    }
    Ok(())
}

/// Refuse literal secret values unless the user explicitly consented to writing them.
fn check_secrets(spec: &McpSpec, values: &BTreeMap<String, String>, allow_secrets: bool) -> Result<(), String> {
    if allow_secrets {
        return Ok(());
    }
    let written: Vec<&str> =
        spec.env.iter().filter(|name| values.get(*name).is_some_and(|v| !v.is_empty() && !v.starts_with("${"))).map(String::as_str).collect();
    if written.is_empty() {
        Ok(())
    } else {
        Err(format!("writing secret values for {} needs explicit consent; only the variable names were kept", written.join(", ")))
    }
}

/// Install (or refresh) `spec` in the target configuration. Already-installed is a no-op
/// success; a same-named different server is an error and the file is left unchanged.
pub fn install_mcp(
    roots: &AiRoots,
    tool: AiTool,
    scope: InstallScope,
    spec: &McpSpec,
    values: &BTreeMap<String, String>,
    allow_secrets: bool,
) -> Result<Detection, String> {
    check_no_placeholder(spec)?;
    check_secrets(spec, values, allow_secrets)?;
    match mcp_state(roots, tool, scope, spec)? {
        Detection::Installed => return Ok(Detection::Installed),
        Detection::NameConflict => {
            return Err(format!("{} already has its own `{}` server; it is left unchanged", roots.config_path(tool, scope)?.display(), spec.name));
        }
        Detection::NotInstalled => {}
    }
    let path = roots.config_path(tool, scope)?;
    if tool.is_toml() {
        let text = read_toml_config(&path)?.unwrap_or_default();
        let bak = backup(roots, &path)?;
        let next = insert_toml_table(&text, spec);
        toml::from_str::<toml::Value>(&next).map_err(|e| format!("internal: rendered TOML does not parse ({e})"))?;
        crate::paths::write_atomic(&path, next.as_bytes())?;
        note_write(roots, &path, bak, &spec.name)?;
        return Ok(Detection::Installed);
    }
    let mut root = read_json_config(&path)?.unwrap_or_default();
    let servers = root.entry(tool.servers_key()).or_insert_with(|| Value::Object(Map::new()));
    let Value::Object(servers) = servers else {
        return Err(format!("`{}` in {} is not an object; it is left unchanged", tool.servers_key(), path.display()));
    };
    let mut entry = spec.to_json(tool);
    if !values.is_empty()
        && let Value::Object(map) = &mut entry
    {
        let env: Map<String, Value> = spec
            .env
            .iter()
            .map(|name| (name.clone(), Value::String(values.get(name).cloned().unwrap_or_else(|| McpSpec::env_reference(tool, name)))))
            .collect();
        if !env.is_empty() {
            map.insert("env".into(), Value::Object(env));
        }
    }
    servers.insert(spec.name.clone(), entry);
    let bak = backup(roots, &path)?;
    let text = serde_json::to_string_pretty(&Value::Object(root)).map_err(|e| e.to_string())?;
    crate::paths::write_atomic(&path, text.as_bytes())?;
    note_write(roots, &path, bak, &spec.name)?;
    Ok(Detection::Installed)
}

/// Remove `spec` from the target configuration. Only the exact entry we would install is
/// removed; a same-named different server is kept and reported.
pub fn remove_mcp(roots: &AiRoots, tool: AiTool, scope: InstallScope, spec: &McpSpec) -> Result<Detection, String> {
    let path = roots.config_path(tool, scope)?;
    match mcp_state(roots, tool, scope, spec)? {
        Detection::NotInstalled => return Ok(Detection::NotInstalled),
        Detection::NameConflict => {
            return Err(format!("the `{}` server in {} is not the one this entry installs; it is kept", spec.name, path.display()));
        }
        Detection::Installed => {}
    }
    if tool.is_toml() {
        let text = read_toml_config(&path)?.unwrap_or_default();
        let next = remove_toml_table(&text, &spec.name);
        // Verify before writing: a form we cannot remove (a multi-line inline table, say)
        // is reported, never written as a half-removal that still claims success.
        let parsed: toml::Value = toml::from_str(&next).map_err(|e| format!("internal: TOML after removal does not parse ({e})"))?;
        if detect_toml(&parsed, spec) != Detection::NotInstalled {
            return Err(format!("the `{}` server in {} could not be removed in its written form; it is left unchanged", spec.name, path.display()));
        }
        let bak = backup(roots, &path)?;
        crate::paths::write_atomic(&path, next.as_bytes())?;
        note_write(roots, &path, bak, &spec.name)?;
        // Re-read what was actually written and confirm the entry is gone.
        if mcp_state(roots, tool, scope, spec)? != Detection::NotInstalled {
            return Err(format!("the `{}` server is still in {} after removal", spec.name, path.display()));
        }
        return Ok(Detection::NotInstalled);
    }
    let mut root = read_json_config(&path)?.unwrap_or_default();
    if let Some(Value::Object(servers)) = root.get_mut(tool.servers_key()) {
        servers.remove(&spec.name);
    }
    let bak = backup(roots, &path)?;
    let text = serde_json::to_string_pretty(&Value::Object(root)).map_err(|e| e.to_string())?;
    crate::paths::write_atomic(&path, text.as_bytes())?;
    note_write(roots, &path, bak, &spec.name)?;
    Ok(Detection::NotInstalled)
}

/// Insert or replace the `[mcp_servers.<name>]` table in Codex TOML text. Only that table is
/// touched; everything else (comments included) is kept byte for byte.
fn insert_toml_table(text: &str, spec: &McpSpec) -> String {
    let without = remove_toml_table(text, &spec.name);
    let sep = if without.is_empty() || without.ends_with('\n') { "" } else { "\n" };
    format!("{without}{sep}{}", spec.to_toml_table())
}

/// Remove the `[mcp_servers.<name>]` table (and its sub-tables) from Codex TOML text.
fn remove_toml_table(text: &str, name: &str) -> String {
    let header = format!("[mcp_servers.{name}]");
    let quoted = format!("[mcp_servers.\"{name}\"]");
    let prefix = format!("[mcp_servers.{name}.");
    let quoted_prefix = format!("[mcp_servers.\"{name}\".");
    let dotted = format!("mcp_servers.{name}.");
    let dotted_quoted = format!("mcp_servers.\"{name}\".");
    let bare = format!("{name}.");
    let bare_quoted = format!("\"{name}\".");
    let inline = format!("{name} = {{");
    let inline_quoted = format!("\"{name}\" = {{");
    let mut in_servers = false;
    let mut current_is_root = true;
    let mut out = String::new();
    let mut skipping = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            skipping = trimmed == header || trimmed == quoted || trimmed.starts_with(&prefix) || trimmed.starts_with(&quoted_prefix);
            in_servers = trimmed == "[mcp_servers]";
            current_is_root = false;
        }
        // Dotted keys (`mcp_servers.<name>.command = …`) name this server only at the
        // top level or inside `[mcp_servers]`; under another table they belong to that
        // table (e.g. `[profiles.x]`) and are kept.
        let dotted_key =
            (in_servers || !trimmed.starts_with('[') && current_is_root) && (trimmed.starts_with(&dotted) || trimmed.starts_with(&dotted_quoted));
        // Bare keys (`<name>.command = …`) are this server only inside `[mcp_servers]`:
        // at the top level they would be a different table (`[<name>]`), so they stay.
        let bare_key = in_servers && (trimmed.starts_with(&bare) || trimmed.starts_with(&bare_quoted));
        let inline_entry = in_servers && (trimmed.starts_with(&inline) || trimmed.starts_with(&inline_quoted));
        if !skipping && !dotted_key && !bare_key && !inline_entry {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("couldn't create {} ({e})", to.display()))?;
    for entry in std::fs::read_dir(from).map_err(|e| format!("couldn't read {} ({e})", from.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.file_type().map_err(|e| e.to_string())?.is_symlink() {
            continue;
        }
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if src.is_dir() {
            if entry.file_name() != ".git" {
                copy_dir(&src, &dst)?;
            }
        } else if entry.file_type().map_err(|e| e.to_string())?.is_file() {
            std::fs::copy(&src, &dst).map_err(|e| format!("couldn't copy {} ({e})", src.display()))?;
        }
    }
    Ok(())
}

/// What `dir` holds, for the marker: every file's SHA-256 by its path with `/`, a folder as `dir`
/// and a link as `link`, the marker itself left out. Exec bits and times are not recorded. A name
/// that is not valid text, or anything but a regular file, a folder or a link (a pipe, a socket, a
/// device), is an error: it can't be recorded, and a pipe would block the read.
pub(crate) fn tree_hashes(dir: &Path) -> Result<std::collections::BTreeMap<String, String>, String> {
    tree(dir, true)
}

/// The same walk as [`tree_hashes`]; without `hash`, a file is just `file`, so the names can be
/// compared before a single byte is read.
fn tree(dir: &Path, hash: bool) -> Result<std::collections::BTreeMap<String, String>, String> {
    fn walk(root: &Path, at: &Path, hash: bool, out: &mut std::collections::BTreeMap<String, String>) -> Result<(), String> {
        let unreadable = |path: &Path, e: std::io::Error| format!("couldn't read {} ({e})", path.display());
        for entry in std::fs::read_dir(at).map_err(|e| unreadable(at, e))? {
            let path = entry.map_err(|e| unreadable(at, e))?.path();
            let relative = path.strip_prefix(root).unwrap_or(&path);
            if relative.as_os_str() == MARKER_FILE {
                continue;
            }
            let parts = relative
                .components()
                .map(|part| part.as_os_str().to_str().ok_or_else(|| format!("{} has a name that is not valid text", path.display())))
                .collect::<Result<Vec<_>, _>>()?;
            let name = parts.join("/");
            let kind = std::fs::symlink_metadata(&path).map_err(|e| unreadable(&path, e))?.file_type();
            if kind.is_symlink() {
                out.insert(name, "link".into());
            } else if kind.is_dir() {
                out.insert(name, "dir".into());
                walk(root, &path, hash, out)?;
            } else if kind.is_file() {
                if hash {
                    use sha2::Digest;
                    let mut hasher = sha2::Sha256::new();
                    let mut file = std::fs::File::open(&path).map_err(|e| unreadable(&path, e))?;
                    std::io::copy(&mut file, &mut hasher).map_err(|e| unreadable(&path, e))?;
                    out.insert(name, format!("{:x}", hasher.finalize()));
                } else {
                    out.insert(name, "file".into());
                }
            } else {
                return Err(format!("{} is not a regular file, a folder or a link", path.display()));
            }
        }
        Ok(())
    }
    let mut out = std::collections::BTreeMap::new();
    walk(dir, dir, hash, &mut out)?;
    Ok(out)
}

/// How many of the user's changes the error names.
const NAMED_CHANGES: usize = 10;

/// What a folder of ours is compared with before it is replaced or deleted: the SHA-256 of every
/// file we wrote, from the marker.
pub(crate) type Recorded = std::collections::BTreeMap<String, String>;

/// Which kind of folder a marker without a list of files stands for. The marker alone can't say:
/// a skill copy and a clone of version 0.28/0.29 carry the same one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Folder {
    /// A repository folder: a git clone or an unpacked tag.
    Repo,
    /// A skill copied out of a source.
    Skill,
}

/// What we can prove `dir` held when we wrote it, or why we can't: nothing is deleted on a guess.
/// A marker that can't be read, a folder of a fixed tag from a version that recorded no list, and
/// a skill folder with no list, and a git clone of version 0.28/0.29 are all refused: git is never
/// asked whether such a clone is clean, because no answer of git proves that nothing of the user's
/// is in it (local commits, other branches, linked worktrees).
pub(crate) fn recorded(dir: &Path, folder: Folder) -> Result<Recorded, String> {
    let unprovable = |why: &str| {
        format!(
            "{} {why}, so changes of yours can't be told apart; nothing was touched. Delete the folder yourself if you want it gone",
            dir.display()
        )
    };
    let old_clone = || {
        format!(
            "{} was installed by an earlier version with git: remove it by hand, or install into another folder. It is not touched",
            dir.display()
        )
    };
    let text = std::fs::read_to_string(dir.join(MARKER_FILE)).map_err(|e| {
        format!("couldn't read the marker of {} ({e}); nothing was touched. Delete the folder yourself if you want it gone", dir.display())
    })?;
    let marker: Value = serde_json::from_str(&text).map_err(|e| {
        format!("the marker of {} is not readable ({e}); nothing was touched. Delete the folder yourself if you want it gone", dir.display())
    })?;
    if let Some(files) = marker.get("files") {
        return serde_json::from_value(files.clone()).map_err(|_| unprovable("has a marker whose list of files is not readable"));
    }
    if marker.get("sha256").is_some() {
        return Err(unprovable("was installed by an older version that did not record its files"));
    }
    match folder {
        Folder::Skill => Err(unprovable("was installed by an older version that did not record its files")),
        Folder::Repo if is_old_clone(dir) => Err(old_clone()),
        Folder::Repo => Err(unprovable("has no list of its files and is not a git clone")),
    }
}

/// A git clone left by version 0.28/0.29: a marker with no list of files, and a `.git` beside it.
/// Only the names are looked at; git is never started.
pub(crate) fn is_old_clone(dir: &Path) -> bool {
    let no_list = std::fs::read_to_string(dir.join(MARKER_FILE))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .is_some_and(|marker| marker.get("files").is_none() && marker.get("sha256").is_none());
    no_list && std::fs::symlink_metadata(dir.join(".git")).is_ok()
}

/// What differs between `dir` and what `recorded` says it held: `added x`, `changed x` or
/// `removed x`. Empty when it is as we left it. The names are
/// compared first; the files are read only when the names agree.
pub(crate) fn changes_since(dir: &Path, recorded: &Recorded) -> Result<Vec<String>, String> {
    let list = recorded;
    let kinds: std::collections::BTreeMap<String, String> =
        list.iter().map(|(path, value)| (path.clone(), if value == "dir" || value == "link" { value.clone() } else { "file".into() })).collect();
    let by_names = diff(&tree(dir, false)?, &kinds);
    if !by_names.is_empty() {
        return Ok(by_names);
    }
    Ok(diff(&tree(dir, true)?, list))
}

fn diff(now: &std::collections::BTreeMap<String, String>, before: &std::collections::BTreeMap<String, String>) -> Vec<String> {
    let mut changes: Vec<String> = Vec::new();
    for (path, value) in now {
        match before.get(path) {
            None => changes.push(format!("added {path}")),
            Some(was) if was != value => changes.push(format!("changed {path}")),
            Some(_) => {}
        }
    }
    changes.extend(before.keys().filter(|path| !now.contains_key(*path)).map(|path| format!("removed {path}")));
    changes
}

/// The first ten of `changes`, named, and how many more there are.
pub(crate) fn summary(changes: &[String]) -> String {
    let more = changes.len().saturating_sub(NAMED_CHANGES);
    let mut shown = changes.iter().take(NAMED_CHANGES).cloned().collect::<Vec<_>>().join(", ");
    if more > 0 {
        shown.push_str(&format!(" and {more} more"));
    }
    shown
}

/// What the changes of `dir` are, in words; the caller adds what was or wasn't done.
pub(crate) fn changes_text(dir: &Path, changes: &[String]) -> String {
    format!("{} has changes of yours since it was installed ({})", dir.display(), summary(changes))
}

/// Refuse to replace or delete `dir` unless it is proved to hold exactly what we put there: a
/// file added, changed or removed since stops the operation before anything is touched, naming
/// the first ten so the user decides. See [`recorded`] for the folders that can't be proved.
pub(crate) fn refuse_user_changes(dir: &Path, folder: Folder) -> Result<Recorded, String> {
    let recorded = recorded(dir, folder)?;
    let changes = changes_since(dir, &recorded)?;
    if changes.is_empty() {
        Ok(recorded)
    } else {
        Err(format!("{}; nothing was touched. Move your files out, or put the folder back as it was, and try again", changes_text(dir, &changes)))
    }
}

/// Folders of an operation that was cut short (a crash, a power loss):
/// `.shiftanything-removing-*`, `.shiftanything-old-*` and `.shiftanything-staging-*`
/// beside `dir`. They are named, never deleted: they may hold the user's files.
pub fn leftovers(dir: &Path) -> Vec<PathBuf> {
    let Some(parent) = dir.parent() else { return Vec::new() };
    let Ok(read) = std::fs::read_dir(parent) else { return Vec::new() };
    let mut found: Vec<PathBuf> = read
        .flatten()
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name.starts_with(".shiftanything-removing-") || name.starts_with(".shiftanything-old-") || name.starts_with(".shiftanything-staging-")
        })
        .map(|entry| entry.path())
        .collect();
    found.sort();
    found
}

/// Delete `dir` only when it is proved to hold what we put there, and still held it when it was
/// taken out of the way: the first check is not enough, because the folder can change between it
/// and the delete (an editor saving). So it is moved aside, checked again there, and deleted only
/// if equal; if not, it is put back and the removal refused, and if it can't be put back it is
/// kept where it is and the error says where. `between` runs after the first check, before the move.
pub(crate) fn remove_checked(dir: &Path, folder: Folder, between: &dyn Fn(&Path)) -> Result<(), String> {
    if std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.file_type().is_symlink()) {
        return Err(format!("{} is a link; it is kept", dir.display()));
    }
    let recorded = refuse_user_changes(dir, folder)?;
    between(dir);
    let parent = dir.parent().ok_or_else(|| format!("{} has no parent", dir.display()))?;
    let aside = tempfile::Builder::new()
        .prefix(".shiftanything-removing-")
        .tempdir_in(parent)
        .map_err(|e| format!("couldn't prepare to remove {} ({e}); nothing was touched", dir.display()))?
        .keep();
    let moved = aside.join("previous");
    if let Err(e) = std::fs::rename(dir, &moved) {
        let _ = std::fs::remove_dir(&aside);
        return Err(format!("couldn't move {} out of the way ({e}); nothing was touched", dir.display()));
    }
    let why = match changes_since(&moved, &recorded) {
        Ok(changes) if changes.is_empty() => None,
        Ok(changes) => Some(format!("{}: it changed while it was being removed", changes_text(dir, &changes))),
        Err(e) => Some(format!("{e}: the folder could not be checked after it was moved aside")),
    };
    if let Some(why) = why {
        return match std::fs::rename(&moved, dir) {
            Ok(()) => {
                let _ = std::fs::remove_dir(&aside);
                Err(format!("{why}; it was put back and nothing was deleted"))
            }
            Err(back) => Err(format!("{why}; it couldn't be put back ({back}) and nothing was deleted: it is kept in {}", moved.display())),
        };
    }
    std::fs::remove_dir_all(&aside).map_err(|e| format!("couldn't remove {} completely ({e}); what is left is in {}", dir.display(), aside.display()))
}

pub(crate) fn marker_entry(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join(MARKER_FILE)).ok()?;
    serde_json::from_str::<Value>(&text).ok()?.get("entry")?.as_str().map(str::to_owned)
}

/// The skill folders a downloaded repo offers: the named ones, or every first-level folder
/// holding a `SKILL.md` (and the repo root itself, named by the caller when it is the skill).
pub fn skill_folders(repo_dir: &Path, named: &[String]) -> Result<Vec<PathBuf>, String> {
    if !named.is_empty() {
        return named
            .iter()
            .map(|name| {
                let dir = repo_dir.join(name);
                if dir.join("SKILL.md").is_file() { Ok(dir) } else { Err(format!("{} has no SKILL.md", dir.display())) }
            })
            .collect();
    }
    let mut found = Vec::new();
    if repo_dir.join("SKILL.md").is_file() {
        found.push(repo_dir.to_path_buf());
    }
    for entry in std::fs::read_dir(repo_dir).map_err(|e| format!("couldn't read {} ({e})", repo_dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if !path.is_dir() || path.file_name().is_some_and(|n| n == ".git") {
            continue;
        }
        if path.join("SKILL.md").is_file() {
            found.push(path);
            continue;
        }
        // Many skill repos nest the folders one level deeper (e.g. `skills/<name>/SKILL.md`).
        if let Ok(inner) = std::fs::read_dir(&path) {
            for child in inner.flatten() {
                let child_path = child.path();
                if child_path.is_dir() && child_path.join("SKILL.md").is_file() {
                    found.push(child_path);
                }
            }
        }
    }
    if found.is_empty() {
        return Err(format!("no SKILL.md found in {}", repo_dir.display()));
    }
    Ok(found)
}

/// Copy a repo's skill folders into `skills_dir`, each with our marker. A folder that already
/// exists without our marker (or for another entry) is never overwritten. Two named skills
/// mapping to the same folder name are refused before anything is written: the second would
/// silently replace the first and the outcome would count folders that are not there.
pub fn install_skills(repo_dir: &Path, named: &[String], skills_dir: &Path, entry_id: &str, repo: &str) -> Result<Vec<PathBuf>, String> {
    let mut seen = std::collections::BTreeSet::new();
    for skill in named {
        // The empty skill is the repo root, installed from the unpacked source folder
        // (`ai-cache/<entry_id>`), so it takes the whole entry id, not its suffix.
        let dest_name = if skill.is_empty() { entry_id.to_string() } else { skill.rsplit('/').next().unwrap_or(skill).to_string() };
        if !seen.insert(dest_name.clone()) {
            return Err(format!("the catalog names two skills of {entry_id} as `{dest_name}`; nothing was installed"));
        }
    }
    let mut installed = Vec::new();
    for folder in skill_folders(repo_dir, named)? {
        let name = folder
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|n| !n.is_empty() && n != ".")
            .unwrap_or_else(|| entry_id.to_string());
        let dest = skills_dir.join(&name);
        if dest.exists() {
            if marker_entry(&dest).as_deref() == Some(entry_id) {
                remove_checked(&dest, Folder::Skill, &|_| {})?;
            } else {
                return Err(format!("{} already exists and is not this entry's; it is left unchanged", dest.display()));
            }
        }
        copy_dir(&folder, &dest)?;
        let mut marked = marker(entry_id, repo);
        marked["files"] = serde_json::to_value(tree_hashes(&dest)?).map_err(|e| e.to_string())?;
        let text = serde_json::to_string_pretty(&marked).map_err(|e| e.to_string())?;
        crate::paths::write_atomic(&dest.join(MARKER_FILE), text.as_bytes())?;
        installed.push(dest);
    }
    Ok(installed)
}

/// Whether the skill folder `name` in `skills_dir` is this entry's.
pub fn skill_state(skills_dir: &Path, name: &str, entry_id: &str) -> Detection {
    let dir = skills_dir.join(name);
    if !dir.is_dir() {
        return Detection::NotInstalled;
    }
    if marker_entry(&dir).as_deref() == Some(entry_id) { Detection::Installed } else { Detection::NameConflict }
}

/// The skill folder names in `skills_dir` that carry this entry's marker.
pub fn installed_skill_names(skills_dir: &Path, entry_id: &str) -> Vec<String> {
    let Ok(read) = std::fs::read_dir(skills_dir) else { return Vec::new() };
    read.flatten()
        .filter(|e| e.path().is_dir() && marker_entry(&e.path()).as_deref() == Some(entry_id))
        .filter_map(|e| e.file_name().into_string().ok())
        .collect()
}

/// Remove this entry's skill folder `name`; a folder that is not ours is kept.
pub fn remove_skill(skills_dir: &Path, name: &str, entry_id: &str) -> Result<Detection, String> {
    match skill_state(skills_dir, name, entry_id) {
        Detection::NotInstalled => Ok(Detection::NotInstalled),
        Detection::NameConflict => Err(format!("{} is not this entry's; it is kept", skills_dir.join(name).display())),
        Detection::Installed => {
            remove_checked(&skills_dir.join(name), Folder::Skill, &|_| {})?;
            Ok(Detection::NotInstalled)
        }
    }
}

/// Whether `repo` is exactly `https://github.com/<owner>/<repo>`: two non-empty path
/// segments, an optional trailing slash and an optional `.git` suffix. Anything longer
/// (`/tree/…`), shorter (a bare owner), another host or scheme is refused.
pub(crate) fn valid_github_repo(repo: &str) -> bool {
    let Some(path) = repo.strip_prefix("https://github.com/") else { return false };
    if path.contains(['?', '#']) || path.chars().any(char::is_whitespace) {
        return false;
    }
    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let mut parts = path.split('/');
    let valid = |part: &str| !part.is_empty() && part != "." && part != "..";
    matches!((parts.next(), parts.next(), parts.next()), (Some(owner), Some(name), None) if valid(owner) && valid(name))
}

/// Only https://github.com/<owner>/<repo> may be cloned. Offline fixtures exist only in test builds, and only as an
/// absolute local path: any other form (`github.com:x/y`, `git@…`, `ssh://…`, a relative path) is refused here, before
/// git is started, so no test or caller can reach the network or `ssh` through it.
fn check_clone_source(repo: &str) -> Result<(), String> {
    let local_fixture = cfg!(test) && Path::new(repo).is_absolute();
    if valid_github_repo(repo) || local_fixture {
        return Ok(());
    }
    Err(format!("only https://github.com/<owner>/<repo> repositories can be cloned, not {repo}"))
}

/// Clone `repo` into `dest` (which must not exist yet, or be ours after an interrupted try)
/// and mark it. Removal is [`remove_clone`].
pub fn clone_repo(repo: &str, dest: &Path, entry_id: &str) -> Result<(), String> {
    check_clone_source(repo)?;
    if dest.exists() && marker_entry(dest).as_deref() != Some(entry_id) {
        return Err(format!("{} already exists and is not this entry's; it is left unchanged", dest.display()));
    }
    if !dest.exists() {
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("couldn't create {} ({e})", parent.display()))?;
        }
        let output = std::process::Command::new("git")
            .env("GIT_TERMINAL_PROMPT", "0")
            .args(["clone", "--depth", "1", "--", repo])
            .arg(dest)
            .output()
            .map_err(|e| format!("couldn't start git ({e})"))?;
        if !output.status.success() {
            let _ = std::fs::remove_dir_all(dest);
            return Err(format!("git clone of {repo} failed: {}", String::from_utf8_lossy(&output.stderr).trim()));
        }
    }
    let text = serde_json::to_string_pretty(&marker(entry_id, repo)).map_err(|e| e.to_string())?;
    crate::paths::write_atomic(&dest.join(MARKER_FILE), text.as_bytes())
}

/// Remove a clone this module made; anything else is kept.
pub fn remove_clone(dest: &Path, entry_id: &str) -> Result<Detection, String> {
    if std::fs::symlink_metadata(dest).is_ok_and(|meta| meta.file_type().is_symlink()) {
        return Err(format!("{} is a link; it is kept", dest.display()));
    }
    if !dest.exists() {
        return Ok(Detection::NotInstalled);
    }
    if marker_entry(dest).as_deref() != Some(entry_id) {
        return Err(format!("{} is not this entry's clone; it is kept", dest.display()));
    }
    remove_checked(dest, Folder::Repo, &|_| {})?;
    Ok(Detection::NotInstalled)
}

/// The local source of an entry's skills: a marked shallow clone of the entry's repository inside
/// the launcher's own cache, never inside a client's folder. A clone this module already made is
/// reused as it is; a folder that is not ours is never touched.
pub fn skill_source(repo: &str, cache: &Path, entry_id: &str) -> Result<PathBuf, String> {
    let dest = cache.join(entry_id);
    clone_repo(repo, &dest, entry_id)?;
    Ok(dest)
}

/// The folder name a repository entry clones into inside the chosen project: the repo's own name.
pub fn repo_folder_name(repo: &str) -> Option<&str> {
    repo.trim_end_matches('/').rsplit('/').next().filter(|name| !name.is_empty() && *name != "." && *name != "..")
}

#[cfg(test)]
#[path = "ai_install_tests.rs"]
mod tests;
