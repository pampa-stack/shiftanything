//! One-click installation of AI catalog entries (#211): the pure half.
//!
//! An AI entry installs deterministically, never through an agent: an MCP entry is one named
//! server in a client's configuration file, a skill entry is a folder copied into the client's
//! skills folder, a repo entry is a tag archive unpacked from `codeload.github.com` after its
//! SHA-256 is checked. This module owns the shapes and the formats:
//! which file and key each client reads, how an entry renders in that format, and whether a
//! configuration already holds it. Filesystem work (backup, merge, copy, clone) lives in the
//! native crate.
//!
//! Formats re-checked against the official documentation on 30 November 2026:
//! - Claude Code: `.mcp.json` (project) and `~/.claude.json` `mcpServers` (user); `${VAR}` expansion.
//! - Codex: `~/.codex/config.toml` and project `.codex/config.toml` (trusted projects),
//!   `[mcp_servers.<name>]` with `env_vars` forwarding; skills in `.agents/skills` (learn.chatgpt.com).
//! - Cursor: `.cursor/mcp.json` and `~/.cursor/mcp.json` `mcpServers`, `type` required,
//!   `${env:VAR}` interpolation; skills in `.cursor/skills` (docs.grok.com, which cursor.com/docs serves).
//! - VS Code: the editor-managed format Pampa chose — `.vscode/mcp.json` (project) and the user
//!   profile `mcp.json` (`servers` key, `type` required, `${env:VAR}`); skills in `.github/skills`
//!   and `~/.copilot/skills` (code.visualstudio.com reference + docs.github.com). The newer native
//!   Copilot files (workspace `.mcp.json`, `~/.copilot/mcp-config.json`) are a different format and
//!   are not written here.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// A client an AI entry can be installed into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AiTool {
    ClaudeCode,
    Codex,
    Cursor,
    #[serde(rename = "vscode", alias = "vs-code")]
    VsCode,
}

impl AiTool {
    pub const ALL: [AiTool; 4] = [AiTool::ClaudeCode, AiTool::Codex, AiTool::Cursor, AiTool::VsCode];

    /// The `program` id the AI catalog uses for this client in `compatible[]`.
    pub fn program_id(self) -> &'static str {
        match self {
            AiTool::ClaudeCode => "claude-code",
            AiTool::Codex => "codex",
            AiTool::Cursor => "cursor",
            AiTool::VsCode => "vscode",
        }
    }

    /// The official documentation this module's formats come from.
    pub fn docs(self) -> &'static str {
        match self {
            AiTool::ClaudeCode => "https://code.claude.com/docs/en/mcp",
            AiTool::Codex => "https://developers.openai.com/codex/mcp",
            AiTool::Cursor => "https://cursor.com/docs/mcp",
            AiTool::VsCode => "https://code.visualstudio.com/docs/agent-customization/mcp-servers",
        }
    }

    /// Whether the client's configuration is TOML (Codex) rather than JSON.
    pub fn is_toml(self) -> bool {
        self == AiTool::Codex
    }

    /// The top-level key holding MCP servers in the client's JSON format. VS Code's editor
    /// format uses `servers` with a `type`; the others use `mcpServers`.
    pub fn servers_key(self) -> &'static str {
        match self {
            AiTool::VsCode => "servers",
            _ => "mcpServers",
        }
    }

    /// The MCP configuration file inside a project, relative to the project root.
    pub fn project_config(self) -> &'static str {
        match self {
            AiTool::ClaudeCode => ".mcp.json",
            AiTool::Codex => ".codex/config.toml",
            AiTool::Cursor => ".cursor/mcp.json",
            AiTool::VsCode => ".vscode/mcp.json",
        }
    }

    /// The skills folder inside a project, relative to the project root (official docs:
    /// Claude `.claude/skills`, Codex `.agents/skills`, Cursor `.cursor/skills`,
    /// VS Code/Copilot `.github/skills`).
    pub fn project_skills_dir(self) -> &'static str {
        match self {
            AiTool::ClaudeCode => ".claude/skills",
            AiTool::Codex => ".agents/skills",
            AiTool::Cursor => ".cursor/skills",
            AiTool::VsCode => ".github/skills",
        }
    }

    /// The global skills folder, relative to the user's home (`~/.claude/skills`,
    /// `~/.agents/skills`, `~/.cursor/skills`, `~/.copilot/skills`).
    pub fn global_skills_dir(self) -> &'static str {
        match self {
            AiTool::ClaudeCode => ".claude/skills",
            AiTool::Codex => ".agents/skills",
            AiTool::Cursor => ".cursor/skills",
            AiTool::VsCode => ".copilot/skills",
        }
    }
}

/// Where an entry is installed: in one project, or for every project.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstallScope {
    Project,
    Global,
}

/// One AI operation an agent may ask for. It is the same closed [`crate::automation::Operation`]
/// a curated app uses: no command, no secret and no free path. Nothing is written until the
/// request is confirmed. `project` is the destination folder for a project-scope install, never
/// a path to open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiRequest {
    pub id: String,
    pub operation: crate::automation::Operation,
    pub entry: String,
    pub scope: InstallScope,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<AiTool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
}

impl AiRequest {
    /// Request identities are the same shape as a curated automation request.
    pub fn valid_id(id: &str) -> bool {
        !id.is_empty() && id.len() <= 64 && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    }

    /// The request names one installable catalog entry and an operation that entry can do.
    /// A secret, a shell command or any other field is rejected by the schema before this runs.
    pub fn validate(&self) -> Result<(), String> {
        self.validate_with(install_spec)
    }

    /// [`Self::validate`] against a given source of install specs, so a test can offer one.
    fn validate_with(&self, spec_of: impl Fn(&str) -> Option<&'static InstallSpec>) -> Result<(), String> {
        if !Self::valid_id(&self.id) {
            return Err("invalid request identity".into());
        }
        if !matches!(
            self.operation,
            crate::automation::Operation::Install
                | crate::automation::Operation::Remove
                | crate::automation::Operation::Update
                | crate::automation::Operation::Open
                | crate::automation::Operation::Cancel
        ) {
            return Err("this operation is not available for an AI entry".into());
        }
        let entry = crate::ai_catalog::entry(&self.entry).ok_or("unknown AI entry")?;
        // Taking away or opening a repository we installed, or taking away a skill, never needs a
        // source: what was put there earlier can always be removed.
        let repo_housekeeping = (entry.kind == "repo"
            && matches!(self.operation, crate::automation::Operation::Remove | crate::automation::Operation::Open))
            || (entry.kind == "skill" && self.operation == crate::automation::Operation::Remove);
        if spec_of(&self.entry).is_none() && !repo_housekeeping {
            return Err(if entry.kind == "repo" {
                "this repository has no fixed tag with a checked hash, so it is not installed".into()
            } else {
                "this entry has no installation yet".into()
            });
        }
        self.check_tools(entry)?;
        self.check_kind(entry.kind.as_str())?;
        if let Some(project) = &self.project {
            check_project_shape(project)?;
        }
        Ok(())
    }

    fn check_tools(&self, entry: &crate::ai_catalog::Entry) -> Result<(), String> {
        if self.tools.len() > AiTool::ALL.len() || self.tools.iter().collect::<std::collections::BTreeSet<_>>().len() != self.tools.len() {
            return Err("invalid tool list".into());
        }
        let allowed = tools_for(entry);
        if self.tools.iter().any(|tool| !allowed.contains(tool)) {
            return Err("choose a program this entry works with".into());
        }
        Ok(())
    }

    fn check_kind(&self, kind: &str) -> Result<(), String> {
        use crate::automation::Operation;
        match (kind, &self.operation) {
            ("repo", Operation::Install | Operation::Update | Operation::Remove) => {
                if !self.tools.is_empty() || self.scope != InstallScope::Project || self.project.is_none() {
                    return Err("a repository install needs a project folder and no client".into());
                }
            }
            ("repo", Operation::Open) => {
                if !self.tools.is_empty() || self.scope != InstallScope::Project || self.project.is_some() {
                    return Err("open takes no path and no client".into());
                }
            }
            ("repo", Operation::Cancel) => return Err("a repository clone has no configuration to undo".into()),
            ("mcp" | "skill", Operation::Install) => {
                if self.tools.is_empty() {
                    return Err("choose at least one program this entry works with".into());
                }
                self.check_scope()?;
            }
            ("mcp", Operation::Remove | Operation::Cancel) | ("skill", Operation::Remove) => {
                if self.tools.len() != 1 {
                    return Err("remove or undo one program at a time".into());
                }
                self.check_scope()?;
            }
            ("skill", Operation::Cancel) => return Err("undo restores a configuration file".into()),
            ("mcp" | "skill", Operation::Update) => return Err("only a repository installed from a fixed tag can be updated here".into()),
            ("mcp" | "skill", Operation::Open) => return Err("open is only for a repository clone the launcher recorded".into()),
            _ => return Err("unknown entry kind".into()),
        }
        Ok(())
    }

    fn check_scope(&self) -> Result<(), String> {
        match self.scope {
            InstallScope::Global if self.project.is_some() => Err("a global install takes no project folder".into()),
            InstallScope::Project if self.project.is_none() => Err("choose a project folder first".into()),
            _ => Ok(()),
        }
    }
}

/// The project text an agent sent: absolute, with no `.` or `..` segment. Whether it sits
/// inside the profile is checked where the folders exist.
fn check_project_shape(text: &str) -> Result<(), String> {
    if text.is_empty() || text.contains('\0') || text.len() > 4096 {
        return Err("the project folder is not a usable path".into());
    }
    let path = std::path::Path::new(text);
    if !path.is_absolute() {
        return Err("the project folder must be an absolute path".into());
    }
    if path.components().any(|part| matches!(part, std::path::Component::CurDir | std::path::Component::ParentDir)) {
        return Err("the project folder must not contain . or ..".into());
    }
    Ok(())
}

/// How one MCP server starts: a local command, or a remote URL. `env` names the environment
/// variables the server needs; values are never catalog data (a value in the file is a
/// `${VAR}` placeholder unless the user explicitly consented to writing a secret).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpSpec {
    /// The server's key in the client's configuration.
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Environment variable names this server needs (no values).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub env: Vec<String>,
}

/// The fixed source of a repo or skill entry: one release tag of the entry's repository, the
/// full commit it points to, and the SHA-256 of the tag's `.tar.gz` archive. Install fetches
/// `archive` and refuses the bytes unless their SHA-256 is `sha256`; it never follows a branch.
/// The hash proves the bytes are the tag's, not that the code is safe (see
/// [`InstallSpec::verified_by_us`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceSpec {
    pub tag: String,
    /// The 40-hex commit the tag pointed to when the hash was taken.
    pub commit: String,
    /// `https://codeload.github.com/<owner>/<repo>/tar.gz/refs/tags/<tag>`.
    pub archive: String,
    /// Lowercase 64-hex SHA-256 of the archive bytes.
    pub sha256: String,
    pub bytes: u64,
}

impl SourceSpec {
    /// The archive address this source must have for `repo` (`https://github.com/<owner>/<repo>`):
    /// `https://codeload.github.com/<owner>/<repo>/tar.gz/refs/tags/<tag>`, the tag percent-encoded
    /// as one path segment. `None` when `repo` is not exactly such an address. The launcher
    /// downloads only this address, so a catalog line cannot send it somewhere else.
    pub fn archive_for(&self, repo: &str) -> Option<String> {
        let path = repo.strip_prefix("https://github.com/")?;
        if path.contains(['?', '#', '%']) || path.chars().any(char::is_whitespace) {
            return None;
        }
        let path = path.trim_end_matches('/');
        let path = path.strip_suffix(".git").unwrap_or(path);
        let mut parts = path.split('/');
        let (owner, name) = match (parts.next(), parts.next(), parts.next()) {
            (Some(owner), Some(name), None) => (owner, name),
            _ => return None,
        };
        if [owner, name].iter().any(|part| part.is_empty() || *part == "." || *part == "..") {
            return None;
        }
        if !plain_tag(&self.tag) {
            return None;
        }
        let mut tag = String::new();
        for byte in self.tag.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                tag.push(char::from(byte));
            } else {
                tag.push_str(&format!("%{byte:02X}"));
            }
        }
        Some(format!("https://codeload.github.com/{owner}/{name}/tar.gz/refs/tags/{tag}"))
    }
}

/// The installable form of one AI catalog entry. Absent from `entries` in `ai-install.json`
/// means the entry has no safe way to install: it is then listed in `unavailable` with its reason.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallSpec {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp: Option<McpSpec>,
    /// Skill folders (each holding `SKILL.md`) inside the entry's repository, relative to its root;
    /// the root itself is the empty name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<String>,
    /// The pinned tag and hash of a repo or skill entry (`None` for an MCP entry).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<SourceSpec>,
    /// Whether we read the code. `false`: the UI shows «codice non verificato da noi».
    #[serde(default)]
    pub verified_by_us: bool,
}

/// An entry with no safe way to install: the reason is written, in both languages, in
/// [`InstallCatalog::reasons`] under `reason`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unavailable {
    pub id: String,
    pub reason: String,
}

/// A written reason, shown on the entry that cannot be installed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reason {
    pub it: String,
    pub en: String,
}

/// The parsed `ai-install.json`: install specs by entry id, from a verified source only.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstallCatalog {
    pub format: u32,
    pub checked_on: String,
    pub source: String,
    pub entries: Vec<InstallSpec>,
    /// Entries without a safe installation, each with a reason code from `reasons`.
    #[serde(default)]
    pub unavailable: Vec<Unavailable>,
    #[serde(default)]
    pub reasons: std::collections::BTreeMap<String, Reason>,
}

/// One AI entry the launcher installed: where, and for which client. `tool` is `None` for a
/// repo clone, which belongs to no client. `path` is the configuration file, the skill folder or
/// the clone folder — the only paths removal and «apri» ever touch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiRecord {
    pub entry: String,
    pub kind: String,
    pub tool: Option<AiTool>,
    pub scope: InstallScope,
    pub project: Option<String>,
    pub path: String,
}

/// One recorded AI install paired with its live detection state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiRecordState {
    #[serde(flatten)]
    pub record: AiRecord,
    pub live: String,
}

/// Live detection state of one AI entry for one client at one scope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiToolState {
    pub tool: AiTool,
    pub scope: InstallScope,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    pub state: String,
    pub file: String,
}

/// Status of one installable AI catalog entry published on the automation bridge.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiInventoryEntry {
    pub id: String,
    pub kind: String,
    pub installable: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<AiToolState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recorded: Vec<AiRecordState>,
}

/// Whether a target already holds an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detection {
    NotInstalled,
    Installed,
    /// A server/skill with the same name but a different definition: never overwritten.
    NameConflict,
}

impl Detection {
    pub fn as_str(self) -> &'static str {
        match self {
            Detection::NotInstalled => "not_installed",
            Detection::Installed => "installed",
            Detection::NameConflict => "conflict",
        }
    }
}

impl McpSpec {
    /// The environment-variable reference this client's documentation describes: Claude Code
    /// expands `${VAR}` in `.mcp.json`; Cursor and VS Code's editor-managed format use `${env:VAR}`.
    pub fn env_reference(tool: AiTool, name: &str) -> String {
        match tool {
            AiTool::ClaudeCode => format!("${{{name}}}"),
            _ => format!("${{env:{name}}}"),
        }
    }

    /// The JSON object this server has in `tool`'s configuration. `type` is written where the
    /// client's documentation requires it (Cursor, VS Code) and for remote servers everywhere;
    /// a Claude Code stdio server needs none (stdio is the default).
    pub fn to_json(&self, tool: AiTool) -> Value {
        let mut entry = serde_json::Map::new();
        let remote = self.url.is_some();
        if remote || matches!(tool, AiTool::Cursor | AiTool::VsCode) {
            entry.insert("type".into(), json!(if remote { "http" } else { "stdio" }));
        }
        if let Some(url) = &self.url {
            entry.insert("url".into(), json!(url));
        } else if let Some(command) = &self.command {
            entry.insert("command".into(), json!(command));
            if !self.args.is_empty() {
                entry.insert("args".into(), json!(self.args));
            }
        }
        if !self.env.is_empty() {
            let env: serde_json::Map<String, Value> = self.env.iter().map(|name| (name.clone(), json!(Self::env_reference(tool, name)))).collect();
            entry.insert("env".into(), Value::Object(env));
        }
        Value::Object(entry)
    }

    /// The `[mcp_servers.<name>]` table this server has in Codex's `config.toml`.
    pub fn to_toml_table(&self) -> String {
        let quote = |s: &str| Value::String(s.to_string()).to_string();
        let mut out = format!("[mcp_servers.{}]\n", self.name);
        if let Some(url) = &self.url {
            out += &format!("url = {}\n", quote(url));
        } else if let Some(command) = &self.command {
            out += &format!("command = {}\n", quote(command));
            if !self.args.is_empty() {
                let args: Vec<String> = self.args.iter().map(|a| quote(a)).collect();
                out += &format!("args = [{}]\n", args.join(", "));
            }
        }
        if !self.env.is_empty() {
            let names: Vec<String> = self.env.iter().map(|n| quote(n)).collect();
            out += &format!("env_vars = [{}]\n", names.join(", "));
        }
        out
    }

    /// Whether a JSON server object is this spec (command/args/url and env names equal;
    /// env values are the user's, never compared). A missing `type` reads as the transport the
    /// other fields imply, so a hand-written entry without one is still «already installed».
    pub fn matches_json(&self, tool: AiTool, entry: &Value) -> bool {
        let want = self.to_json(tool);
        let (Some(got), Some(want)) = (entry.as_object(), want.as_object()) else { return false };
        for key in ["command", "args", "url"] {
            if got.get(key) != want.get(key) {
                return false;
            }
        }
        let transport = |map: &serde_json::Map<String, Value>| -> String {
            map.get("type")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| if map.contains_key("url") { "http".into() } else { "stdio".into() })
        };
        if transport(got) != transport(want) {
            return false;
        }
        let env_names = |v: Option<&Value>| -> Vec<String> {
            let mut names: Vec<String> = v.and_then(Value::as_object).map(|m| m.keys().cloned().collect()).unwrap_or_default();
            names.sort();
            names
        };
        env_names(got.get("env")) == env_names(want.get("env"))
    }
}

/// Detect `spec` in a parsed JSON client configuration.
pub fn detect_json(root: &Value, tool: AiTool, spec: &McpSpec) -> Detection {
    let Some(server) = root.get(tool.servers_key()).and_then(|s| s.get(&spec.name)) else {
        return Detection::NotInstalled;
    };
    if spec.matches_json(tool, server) { Detection::Installed } else { Detection::NameConflict }
}

/// Detect `spec` in Codex's parsed `config.toml`. `env_vars` names the variables Codex forwards;
/// its values may be plain names or `{ name = ..., source = ... }` tables (official docs).
pub fn detect_toml(root: &toml::Value, spec: &McpSpec) -> Detection {
    let Some(server) = root.get("mcp_servers").and_then(|s| s.get(&spec.name)) else {
        return Detection::NotInstalled;
    };
    let get = |key: &str| server.get(key).and_then(toml::Value::as_str);
    let mut env_names: Vec<String> = server
        .get("env_vars")
        .and_then(toml::Value::as_array)
        .map(|vars| {
            vars.iter()
                .filter_map(|var| match var {
                    toml::Value::String(name) => Some(name.clone()),
                    toml::Value::Table(table) => table.get("name").and_then(toml::Value::as_str).map(str::to_owned),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    env_names.sort();
    let mut want_names = spec.env.clone();
    want_names.sort();
    let matches = get("url") == spec.url.as_deref()
        && get("command") == spec.command.as_deref()
        && server
            .get("args")
            .and_then(toml::Value::as_array)
            .map(|args| args.iter().filter_map(toml::Value::as_str).eq(spec.args.iter().map(String::as_str)))
            .unwrap_or(spec.args.is_empty())
        && env_names == want_names;
    if matches { Detection::Installed } else { Detection::NameConflict }
}

/// Placeholder fragments that must never be installed: a command, argument or URL containing
/// one can never start. Case-insensitive; covers template paths, example hosts and markers.
pub fn placeholder_fragment(value: &str) -> Option<&'static str> {
    const FRAGMENTS: [&str; 10] = ["path/to", "your-", "your_", "your ", "absolute", "example.com", "<", ">", "{", "}"];
    let lower = value.to_lowercase();
    FRAGMENTS.into_iter().find(|f| lower.contains(f))
}

/// The first placeholder found in a spec's command, arguments or URL, if any.
pub fn spec_placeholder(spec: &McpSpec) -> Option<&'static str> {
    spec.command.iter().chain(spec.args.iter()).chain(spec.url.iter()).find_map(|v| placeholder_fragment(v))
}

/// A server name clients accept as a key: lowercase letters, digits, `-` and `_`.
pub fn valid_server_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// A skill path inside its repository, like `source`: relative, with `/` only, no `.` or
/// `..` segment, no absolute path and no strange separator. The empty name is the repo root
/// itself.
pub fn valid_skill_path(name: &str) -> bool {
    if name.is_empty() {
        return true;
    }
    if name.len() > 512 || name.contains('\0') || name.contains('\\') {
        return false;
    }
    if name.starts_with('/') || name.contains("//") || name.ends_with('/') {
        return false;
    }
    if name.chars().any(|c| c.is_control() || c.is_whitespace() && c != ' ') {
        return false;
    }
    // No whitespace at all is safer for a path copied into folders; the generator
    // (`tools/ai_install_dati.py`) drops such paths before writing the catalog, so
    // `check_skills` refusing them here is the backstop, never the common case.
    if name.chars().any(char::is_whitespace) {
        return false;
    }
    let mut parts = name.split('/');
    for part in &mut parts {
        if part.is_empty() || part == "." || part == ".." {
            return false;
        }
    }
    true
}

/// The folder name a skill path installs as: its last segment. The empty path is the repo
/// root itself, installed from the source folder the launcher unpacks for this entry
/// (`ai-cache/<entry_id>`), so it takes the whole entry id, not its suffix.
pub fn skill_dest_name(skill: &str, entry_id: &str) -> String {
    if skill.is_empty() {
        return entry_id.to_string();
    }
    skill.rsplit('/').next().unwrap_or(skill).to_string()
}

/// The skill folders of one catalog entry, checked like `source`: every path is a valid
/// relative skill path, and no two map to the same folder name (the second would silently
/// replace the first and the outcome would count folders that are not there).
fn check_skills(entry_id: &str, skills: &[String]) -> Result<(), &'static str> {
    let mut names = std::collections::BTreeSet::new();
    for skill in skills {
        if !valid_skill_path(skill) {
            return Err("PERCORSO");
        }
        let dest = skill_dest_name(skill, entry_id);
        if !names.insert(dest) {
            return Err("DOPPIA");
        }
    }
    Ok(())
}

/// The bundled install specs (`ai-install.json`, made by `tools/ai_install_dati.py`), after
/// checks. An entry with no spec here is not installable yet.
pub fn install_catalog() -> Result<&'static InstallCatalog, &'static str> {
    use std::sync::OnceLock;
    static DATA: OnceLock<Result<InstallCatalog, String>> = OnceLock::new();
    DATA.get_or_init(|| {
        let catalog: InstallCatalog = serde_json::from_str(include_str!("../ai-install.json")).map_err(|e| format!("E_FORMATO: {e}"))?;
        if catalog.format != 1 {
            return Err("E_FORMATO: ai-install.json format".into());
        }
        let mut ids = std::collections::BTreeSet::new();
        for entry in &catalog.entries {
            if !ids.insert(entry.id.as_str()) {
                return Err(format!("E_ID_DOPPIO: {}", entry.id));
            }
            if let Some(mcp) = &entry.mcp
                && !valid_server_name(&mcp.name)
            {
                return Err(format!("E_NOME: {}", entry.id));
            }
            if let Some(source) = &entry.source {
                check_source(source).map_err(|e| format!("E_SORGENTE: {} ({e})", entry.id))?;
            }
            check_skills(&entry.id, &entry.skills).map_err(|e| format!("E_SKILL_{}: {} ({})", e, entry.id, entry.skills.join(",")))?;
        }
        for item in &catalog.unavailable {
            if !ids.insert(item.id.as_str()) {
                return Err(format!("E_ID_DOPPIO: {}", item.id));
            }
            if !catalog.reasons.contains_key(&item.reason) {
                return Err(format!("E_MOTIVO: {}", item.id));
            }
        }
        Ok(catalog)
    })
    .as_ref()
    .map_err(String::as_str)
}

/// The install spec of one AI catalog entry, if it is installable. A repository or skill entry is
/// installable only with a fixed tag and hash ([`SourceSpec`]); without them it has no spec, so no
/// «Installa» is offered and a request for it is refused. The launcher never takes a branch.
pub fn install_spec(id: &str) -> Option<&'static InstallSpec> {
    let spec = install_catalog().ok()?.entries.iter().find(|e| e.id == id)?;
    let needs_source = crate::ai_catalog::entry(id).is_some_and(|entry| matches!(entry.kind.as_str(), "repo" | "skill"));
    if needs_source && spec.source.is_none() { None } else { Some(spec) }
}

/// The written reason an entry has no safe installation, or `None` when it installs (or is unknown).
pub fn unavailable_reason(id: &str) -> Option<&'static Reason> {
    let catalog = install_catalog().ok()?;
    let item = catalog.unavailable.iter().find(|u| u.id == id)?;
    catalog.reasons.get(&item.reason)
}

/// The most bytes an archive may have: what the launcher downloads, and so what a catalog may say.
pub const MAX_ARCHIVE_BYTES: u64 = 64 * 1024 * 1024;

/// A tag that names one tag: not empty, not `.` or `..` (which leave `refs/tags/` once the address
/// is normalised), not an option, no control or space.
fn plain_tag(tag: &str) -> bool {
    !(tag.is_empty()
        || tag.len() > 128
        || matches!(tag, "." | "..")
        || tag.starts_with('-')
        || tag.chars().any(|c| c.is_control() || c.is_whitespace()))
}

/// A source is a tag, a full commit, a SHA-256 and an archive on codeload.github.com for that tag.
fn check_source(source: &SourceSpec) -> Result<(), &'static str> {
    let hex = |text: &str, len: usize| text.len() == len && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !plain_tag(&source.tag) {
        return Err("tag");
    }
    if !(1..=MAX_ARCHIVE_BYTES).contains(&source.bytes) {
        return Err("bytes");
    }
    if !hex(&source.commit, 40) {
        return Err("commit");
    }
    if !hex(&source.sha256, 64) {
        return Err("sha256");
    }
    if !source.archive.starts_with("https://codeload.github.com/") || !source.archive.contains("/tar.gz/refs/tags/") {
        return Err("archive");
    }
    Ok(())
}

/// The clients an entry can be installed into: the ones its `compatible[]` names (the programs
/// whose official documentation supports this kind of entry) that this module can write for.
pub fn tools_for(entry: &crate::ai_catalog::Entry) -> Vec<AiTool> {
    AiTool::ALL.into_iter().filter(|tool| entry.compatible.iter().any(|c| c.program == tool.program_id())).collect()
}

/// The marker file written into folders we install (skills, clones), so removal only ever
/// deletes what is ours.
pub const MARKER_FILE: &str = ".shiftanything-install.json";

/// The marker's contents for one installed folder.
pub fn marker(entry_id: &str, repo: &str) -> Value {
    json!({"entry": entry_id, "repo": repo, "by": "shiftanything"})
}

/// The marker of a folder installed from a fixed tag: it also records the tag, the commit and the
/// archive hash, which is how «Aggiorna» knows whether the installed source is the current one,
/// and the SHA-256 of every file it wrote (`files`, path → hash), which is how «Aggiorna» and
/// «Elimina» know whether the user has added, changed or removed something since.
pub fn pinned_marker(entry_id: &str, repo: &str, source: &SourceSpec, files: &std::collections::BTreeMap<String, String>) -> Value {
    json!({"entry": entry_id, "repo": repo, "by": "shiftanything", "tag": source.tag, "commit": source.commit, "sha256": source.sha256, "files": files})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> McpSpec {
        McpSpec { name: "markitdown".into(), command: Some("uvx".into()), args: vec!["markitdown-mcp".into()], url: None, env: vec![] }
    }

    /// Every catalog entry is either installable or carries its written reason: never both,
    /// never neither, so no button is a false «Installa» and none is silent.
    #[test]
    fn every_ai_entry_installs_or_says_why_not() {
        let catalog = install_catalog().unwrap();
        for entry in &crate::ai_catalog::catalog().unwrap().entries {
            let installs = install_spec(&entry.id).is_some();
            let reason = unavailable_reason(&entry.id);
            assert!(installs != reason.is_some(), "{}: installs={installs}, reason={reason:?}", entry.id);
            if let Some(reason) = reason {
                assert!(!reason.it.is_empty() && !reason.en.is_empty(), "{} has an empty reason", entry.id);
            }
        }
        let known: std::collections::BTreeSet<&str> = crate::ai_catalog::catalog().unwrap().entries.iter().map(|e| e.id.as_str()).collect();
        assert!(catalog.entries.iter().all(|e| known.contains(e.id.as_str())));
        assert!(catalog.unavailable.iter().all(|u| known.contains(u.id.as_str())));
    }

    /// A repo or skill entry installs from one tag with a hash; an MCP entry from one exact version.
    #[test]
    fn installable_entries_are_pinned() {
        let catalog = install_catalog().unwrap();
        for spec in &catalog.entries {
            let entry = crate::ai_catalog::entry(&spec.id).unwrap();
            match entry.kind.as_str() {
                "mcp" => {
                    assert!(spec.source.is_none(), "{}", spec.id);
                    let mcp = spec.mcp.as_ref().unwrap_or_else(|| panic!("{} has no command", spec.id));
                    if mcp.url.is_none() {
                        let pinned = mcp.args.iter().any(|a| {
                            a.contains("==")
                                || a.rsplit_once('@').is_some_and(|(n, v)| !n.is_empty() && v.chars().next().is_some_and(|c| c.is_ascii_digit()))
                                || a.contains("@sha256:")
                                || a.rsplit_once(':').is_some_and(|(_, v)| v.chars().next().is_some_and(|c| c.is_ascii_digit()))
                        });
                        assert!(pinned, "{} runs {:?} {:?} without an exact version", spec.id, mcp.command, mcp.args);
                    }
                }
                kind => {
                    let source = spec.source.as_ref().unwrap_or_else(|| panic!("{kind} {} has no tag and hash", spec.id));
                    assert!(source.archive.ends_with(&source.tag) || source.archive.contains("/tar.gz/refs/tags/"), "{}", spec.id);
                    assert!(source.archive.contains(entry.repo.trim_start_matches("https://github.com/")), "{}: archive is not of its repo", spec.id);
                    assert_eq!(kind == "skill", !spec.skills.is_empty(), "{}", spec.id);
                }
            }
            assert!(!spec.verified_by_us, "{}: we have read no code, the flag must stay false until we do", spec.id);
        }
    }

    #[test]
    fn a_source_needs_tag_commit_hash_and_a_tag_archive() {
        let good = SourceSpec {
            tag: "v1.0.0".into(),
            commit: "a".repeat(40),
            archive: "https://codeload.github.com/o/r/tar.gz/refs/tags/v1.0.0".into(),
            sha256: "b".repeat(64),
            bytes: 1,
        };
        assert!(check_source(&good).is_ok());
        for (field, bad) in [
            ("tag", SourceSpec { tag: String::new(), ..good.clone() }),
            ("commit", SourceSpec { commit: "main".into(), ..good.clone() }),
            ("sha256", SourceSpec { sha256: "B".repeat(64), ..good.clone() }),
            ("archive", SourceSpec { archive: "https://codeload.github.com/o/r/tar.gz/refs/heads/main".into(), ..good.clone() }),
            ("archive", SourceSpec { archive: "https://example.com/o/r/tar.gz/refs/tags/v1.0.0".into(), ..good.clone() }),
        ] {
            assert_eq!(check_source(&bad), Err(field));
        }
    }

    #[test]
    fn every_catalog_entry_passes_the_placeholder_filter() {
        let catalog = install_catalog().unwrap();
        assert!(!catalog.entries.is_empty());
        for entry in &catalog.entries {
            if let Some(mcp) = &entry.mcp {
                assert_eq!(spec_placeholder(mcp), None, "{} still holds a placeholder", entry.id);
            }
        }
        // The filter itself, case-insensitively and on the URL too.
        let mut bad = spec();
        bad.args = vec!["--key=YOUR-KEY".into()];
        assert!(spec_placeholder(&bad).is_some());
        bad.args = vec!["{ABSOLUTE PATH}/x.js".into()];
        assert!(spec_placeholder(&bad).is_some());
        bad.args = vec![];
        bad.url = Some("https://mcp.example.com/mcp".into());
        assert!(spec_placeholder(&bad).is_some());
    }

    #[test]
    fn renders_each_client_format() {
        let s = spec();
        let json = s.to_json(AiTool::ClaudeCode);
        assert_eq!(json["command"], "uvx");
        assert_eq!(json["args"], json!(["markitdown-mcp"]));
        assert!(json.get("type").is_none());
        // Cursor and VS Code document `type` as required; a remote server carries it everywhere.
        assert_eq!(s.to_json(AiTool::Cursor)["type"], "stdio");
        assert_eq!(s.to_json(AiTool::VsCode)["type"], "stdio");
        let toml_text = s.to_toml_table();
        assert!(toml_text.starts_with("[mcp_servers.markitdown]\ncommand = \"uvx\""), "{toml_text}");
        let parsed: toml::Value = toml::from_str(&toml_text).unwrap();
        assert_eq!(detect_toml(&parsed, &s), Detection::Installed);
    }

    #[test]
    fn remote_and_env_render_without_secret_values() {
        let s =
            McpSpec { name: "docs".into(), command: None, args: vec![], url: Some("https://example.com/mcp".into()), env: vec!["API_KEY".into()] };
        // Each client's documented reference syntax: Claude `${VAR}`, Cursor and VS Code `${env:VAR}`.
        assert_eq!(s.to_json(AiTool::ClaudeCode)["env"]["API_KEY"], "${API_KEY}");
        assert_eq!(s.to_json(AiTool::ClaudeCode)["type"], "http");
        for tool in [AiTool::Cursor, AiTool::VsCode] {
            let json = s.to_json(tool);
            assert_eq!(json["url"], "https://example.com/mcp");
            assert_eq!(json["env"]["API_KEY"], "${env:API_KEY}", "{tool:?}");
            assert_eq!(json["type"], "http");
        }
        let toml_text = s.to_toml_table();
        assert!(toml_text.contains("env_vars = [\"API_KEY\"]"), "{toml_text}");
    }

    #[test]
    fn detect_distinguishes_installed_conflict_and_absent() {
        let s = spec();
        let root = json!({"mcpServers": {"markitdown": s.to_json(AiTool::ClaudeCode)}});
        assert_eq!(detect_json(&root, AiTool::ClaudeCode, &s), Detection::Installed);
        let other = json!({"mcpServers": {"markitdown": {"command": "other"}}});
        assert_eq!(detect_json(&other, AiTool::ClaudeCode, &s), Detection::NameConflict);
        assert_eq!(detect_json(&json!({}), AiTool::ClaudeCode, &s), Detection::NotInstalled);
        let vs_root = json!({"servers": {"markitdown": s.to_json(AiTool::VsCode)}});
        assert_eq!(detect_json(&vs_root, AiTool::VsCode, &s), Detection::Installed);
        // A hand-written entry without `type` is the same stdio server, not a conflict.
        let bare = json!({"mcpServers": {"markitdown": {"command": "uvx", "args": ["markitdown-mcp"]}}});
        assert_eq!(detect_json(&bare, AiTool::Cursor, &s), Detection::Installed);
        // A different transport under the same name is a conflict.
        let sse = json!({"mcpServers": {"docs": {"type": "sse", "url": "https://example.com/mcp"}}});
        let remote = McpSpec { name: "docs".into(), command: None, args: vec![], url: Some("https://example.com/mcp".into()), env: vec![] };
        assert_eq!(detect_json(&sse, AiTool::ClaudeCode, &remote), Detection::NameConflict);
    }

    #[test]
    fn toml_detection_compares_forwarded_variable_names() {
        let s =
            McpSpec { name: "docs".into(), command: Some("npx".into()), args: vec!["-y".into(), "x".into()], url: None, env: vec!["TOKEN".into()] };
        let plain: toml::Value = toml::from_str("[mcp_servers.docs]\ncommand = \"npx\"\nargs = [\"-y\", \"x\"]\nenv_vars = [\"TOKEN\"]\n").unwrap();
        assert_eq!(detect_toml(&plain, &s), Detection::Installed);
        let sourced: toml::Value =
            toml::from_str("[mcp_servers.docs]\ncommand = \"npx\"\nargs = [\"-y\", \"x\"]\nenv_vars = [{ name = \"TOKEN\", source = \"local\" }]\n")
                .unwrap();
        assert_eq!(detect_toml(&sourced, &s), Detection::Installed);
        let other: toml::Value = toml::from_str("[mcp_servers.docs]\ncommand = \"npx\"\nargs = [\"-y\", \"x\"]\nenv_vars = [\"OTHER\"]\n").unwrap();
        assert_eq!(detect_toml(&other, &s), Detection::NameConflict);
    }

    #[test]
    fn paths_come_from_official_docs() {
        assert_eq!(AiTool::ClaudeCode.project_config(), ".mcp.json");
        assert_eq!(AiTool::Codex.project_config(), ".codex/config.toml");
        assert_eq!(AiTool::Cursor.project_skills_dir(), ".cursor/skills");
        assert_eq!(AiTool::Codex.global_skills_dir(), ".agents/skills");
        assert_eq!(AiTool::VsCode.project_skills_dir(), ".github/skills");
        assert!(valid_server_name("a-b_c1"));
        assert!(!valid_server_name("Bad Name"));
    }

    #[test]
    fn tools_come_from_the_entrys_compatible_programs() {
        let catalog = crate::ai_catalog::catalog().unwrap();
        let mcp = catalog.entries.iter().find(|e| e.kind == "mcp").unwrap();
        let tools = tools_for(mcp);
        assert!(tools.contains(&AiTool::ClaudeCode) && tools.contains(&AiTool::VsCode));
        assert_eq!(tools.len(), AiTool::ALL.len());
        let repo = catalog.entries.iter().find(|e| e.kind == "repo" && install_spec(&e.id).is_none()).unwrap();
        assert!(tools_for(repo).is_empty());
    }

    #[test]
    fn ai_tool_serde_matches_program_id() {
        for tool in AiTool::ALL {
            let encoded = serde_json::to_value(tool).unwrap();
            assert_eq!(encoded, json!(tool.program_id()));
            assert_eq!(serde_json::from_value::<AiTool>(encoded).unwrap(), tool);
        }
        assert_eq!(serde_json::from_value::<AiTool>(json!("vs-code")).unwrap(), AiTool::VsCode);
    }

    #[test]
    fn ai_request_validates_closed_operations_tools_and_paths() {
        use crate::automation::Operation;
        let catalog = crate::ai_catalog::catalog().unwrap();
        let mcp = catalog.entries.iter().find(|e| e.kind == "mcp" && install_spec(&e.id).is_some()).unwrap();
        let skill = catalog.entries.iter().find(|e| e.kind == "skill" && install_spec(&e.id).is_some()).unwrap();
        // A repository without a source is not installable: one is offered here.
        let repo = catalog.entries.iter().find(|e| e.kind == "repo" && install_spec(&e.id).is_none()).unwrap();
        let offered: &'static InstallSpec = Box::leak(Box::new(InstallSpec {
            id: repo.id.clone(),
            mcp: None,
            skills: vec![],
            source: Some(SourceSpec {
                tag: "v1.0.0".into(),
                commit: "c".repeat(40),
                archive: "https://codeload.github.com/o/r/tar.gz/refs/tags/v1.0.0".into(),
                sha256: "a".repeat(64),
                bytes: 1,
            }),
            verified_by_us: false,
        }));
        let with_source = |id: &str| if id == repo.id { Some(offered) } else { install_spec(id) };
        let unverified = catalog.entries.iter().find(|e| install_spec(&e.id).is_none() && e.kind != "repo").unwrap();

        let global_mcp = AiRequest {
            id: "req-1".into(),
            operation: Operation::Install,
            entry: mcp.id.clone(),
            scope: InstallScope::Global,
            tools: vec![AiTool::ClaudeCode, AiTool::Codex],
            project: None,
        };
        assert!(global_mcp.validate().is_ok());

        // Duplicate tool, unknown entry, unverified entry, bad id, unsupported operation are refused.
        assert!(AiRequest { tools: vec![AiTool::Codex, AiTool::Codex], ..global_mcp.clone() }.validate().is_err());
        assert!(AiRequest { entry: "ai-missing--entry".into(), ..global_mcp.clone() }.validate().is_err());
        assert!(AiRequest { entry: unverified.id.clone(), ..global_mcp.clone() }.validate().is_err());
        assert!(AiRequest { id: "bad/id".into(), ..global_mcp.clone() }.validate().is_err());
        assert!(AiRequest { operation: Operation::Open, ..global_mcp.clone() }.validate().is_err());
        assert!(AiRequest { project: Some("/tmp/proj".into()), ..global_mcp.clone() }.validate().is_err());

        // Remove and Cancel (undo) work one program at a time on MCP; Cancel is refused on skills and repos.
        let remove_mcp = AiRequest { operation: Operation::Remove, tools: vec![AiTool::ClaudeCode], ..global_mcp.clone() };
        assert!(remove_mcp.validate().is_ok());
        assert!(AiRequest { operation: Operation::Cancel, ..remove_mcp.clone() }.validate().is_ok());
        assert!(AiRequest { operation: Operation::Remove, ..global_mcp.clone() }.validate().is_err());

        let skill_req = AiRequest {
            id: "req-2".into(),
            operation: Operation::Install,
            entry: skill.id.clone(),
            scope: InstallScope::Project,
            tools: vec![AiTool::ClaudeCode],
            project: Some("/home/u/proj".into()),
        };
        assert!(skill_req.validate().is_ok());
        assert!(AiRequest { project: Some("relative/proj".into()), ..skill_req.clone() }.validate().is_err());
        assert!(AiRequest { project: Some("/home/u/../etc".into()), ..skill_req.clone() }.validate().is_err());
        assert!(AiRequest { operation: Operation::Cancel, ..skill_req.clone() }.validate().is_err());

        // Repo install requires project scope and no client; Open takes no path and no client.
        let repo_install = AiRequest {
            id: "req-3".into(),
            operation: Operation::Install,
            entry: repo.id.clone(),
            scope: InstallScope::Project,
            tools: vec![],
            project: Some("/home/u/proj".into()),
        };
        assert!(repo_install.validate_with(with_source).is_ok());
        // Without a fixed tag and hash a repository is refused, with the reason written.
        assert!(repo_install.validate().unwrap_err().contains("fixed tag"));
        // Aggiorna is for repositories only; it needs the same project folder and no client.
        let repo_update = AiRequest { operation: Operation::Update, ..repo_install.clone() };
        assert!(repo_update.validate_with(with_source).is_ok());
        assert!(AiRequest { project: None, ..repo_update.clone() }.validate_with(with_source).is_err());
        assert!(AiRequest { operation: Operation::Update, ..skill_req.clone() }.validate().is_err());
        assert!(AiRequest { operation: Operation::Update, ..global_mcp.clone() }.validate().is_err());
        // Elimina and Apri on a repository need no source.
        assert!(AiRequest { operation: Operation::Remove, ..repo_install.clone() }.validate().is_ok());
        let repo_open = AiRequest { operation: Operation::Open, project: None, ..repo_install.clone() };
        // The repository here has no source in the catalog: Apri works without one, as installed earlier.
        assert!(repo_open.validate().is_ok());
        assert!(repo_open.validate_with(with_source).is_ok());
        assert!(
            AiRequest { operation: Operation::Open, project: Some("/home/u/proj".into()), ..repo_install.clone() }
                .validate_with(with_source)
                .is_err()
        );
        assert!(
            AiRequest { operation: Operation::Open, scope: InstallScope::Global, project: None, ..repo_install }.validate_with(with_source).is_err()
        );
    }

    /// A skill that can no longer be installed can still be taken away; nothing else is offered
    /// for it without a source.
    #[test]
    fn a_skill_without_a_source_can_still_be_removed() {
        use crate::automation::Operation;
        let catalog = crate::ai_catalog::catalog().unwrap();
        let skill = catalog.entries.iter().find(|e| e.kind == "skill" && install_spec(&e.id).is_none()).expect("a skill without a source");
        let request = AiRequest {
            id: "req-9".into(),
            operation: Operation::Remove,
            entry: skill.id.clone(),
            scope: InstallScope::Project,
            tools: vec![AiTool::ClaudeCode],
            project: Some("/home/u/proj".into()),
        };
        assert!(request.validate().is_ok(), "{:?}", request.validate());
        assert!(AiRequest { operation: Operation::Install, ..request }.validate().is_err());
    }

    /// Skill folders are validated like `source`: relative paths with `/` only, no `.` or
    /// `..`, no absolute path and no strange separator; two skills of one entry never map
    /// to the same folder name, or the second would silently replace the first.
    #[test]
    fn skills_are_validated_like_source_and_never_share_a_folder_name() {
        assert!(valid_skill_path("skills/a"));
        assert!(valid_skill_path(""));
        assert!(valid_skill_path(".claude/skills/impeccable"));
        for bad in ["/abs/path", "a/../b", "../b", "a/./b", "a\\b", "a//b", "a/", ".", "..", "a/b "] {
            assert!(!valid_skill_path(bad), "{bad:?}");
        }
        assert!(check_skills("ai-o--r", &["a/x".into(), "b/y".into()]).is_ok());
        assert_eq!(check_skills("ai-o--r", &["a/dup".into(), "b/dup".into()]), Err("DOPPIA"));
        // The repo root installs as the whole entry id, so it never collides with a
        // same-named skill folder (e.g. `""` plus `skills/frontend-slides`).
        assert!(check_skills("ai-o--dup", &["".into(), "skills/dup".into()]).is_ok());
        // A real collision with the root is a skill folder carrying the whole entry id.
        assert_eq!(check_skills("ai-o--dup", &["".into(), "skills/ai-o--dup".into()]), Err("DOPPIA"));
        assert_eq!(check_skills("ai-o--r", &["../evil".into()]), Err("PERCORSO"));
        assert_eq!(check_skills("ai-o--r", &["/abs".into()]), Err("PERCORSO"));
    }

    /// A tag of `.` or `..` would leave `refs/tags/` once the address is normalised, and an empty
    /// one would name the folder itself; the size the catalog gives is the download's cap.
    #[test]
    fn a_tag_that_leaves_the_tag_folder_and_a_size_out_of_range_are_refused() {
        let source = |tag: &str, bytes: u64| SourceSpec {
            tag: tag.into(),
            commit: "a".repeat(40),
            archive: "https://codeload.github.com/o/r/tar.gz/refs/tags/v1".into(),
            sha256: "b".repeat(64),
            bytes,
        };
        for tag in ["", ".", ".."] {
            assert!(source(tag, 1).archive_for("https://github.com/o/r").is_none(), "{tag:?}");
            assert_eq!(check_source(&source(tag, 1)), Err("tag"), "{tag:?}");
        }
        assert!(source("v1..2", 1).archive_for("https://github.com/o/r").is_some());
        assert!(check_source(&source("v1", MAX_ARCHIVE_BYTES)).is_ok());
        for bytes in [0, MAX_ARCHIVE_BYTES + 1] {
            assert_eq!(check_source(&source("v1", bytes)), Err("bytes"), "{bytes}");
        }
    }

    /// Every catalog line names the archive of its own repository and tag, and nothing else: the
    /// address the launcher downloads is the one rebuilt from the entry, not read from the data.
    #[test]
    fn every_source_archive_is_the_one_of_its_entry() {
        let mut checked = 0;
        for spec in &install_catalog().unwrap().entries {
            let Some(source) = &spec.source else { continue };
            let entry = crate::ai_catalog::entry(&spec.id).unwrap();
            assert_eq!(source.archive_for(&entry.repo).as_deref(), Some(source.archive.as_str()), "{}", spec.id);
            checked += 1;
        }
        assert!(checked > 100, "only {checked} sources");
    }

    #[test]
    fn a_source_archive_is_built_only_for_a_plain_github_repository() {
        let source = |tag: &str| SourceSpec { tag: tag.into(), commit: "a".repeat(40), archive: String::new(), sha256: "b".repeat(64), bytes: 1 };
        assert_eq!(
            source("v1.2.3").archive_for("https://github.com/o/r").as_deref(),
            Some("https://codeload.github.com/o/r/tar.gz/refs/tags/v1.2.3")
        );
        assert_eq!(
            source("pkg/v1@2").archive_for("https://github.com/o/r.git/").as_deref(),
            Some("https://codeload.github.com/o/r/tar.gz/refs/tags/pkg%2Fv1%402")
        );
        for repo in [
            "https://gitlab.com/o/r",
            "http://github.com/o/r",
            "https://github.com/o",
            "https://github.com/o/r/tree/x",
            "https://github.com/../r",
            "https://github.com/o/r?x=1",
            "/tmp/r",
        ] {
            assert!(source("v1").archive_for(repo).is_none(), "{repo}");
        }
    }

    #[test]
    fn a_repository_or_skill_without_a_source_has_no_install_spec() {
        let catalog = crate::ai_catalog::catalog().unwrap();
        for entry in catalog.entries.iter().filter(|e| matches!(e.kind.as_str(), "repo" | "skill")) {
            let in_file = install_catalog().unwrap().entries.iter().find(|s| s.id == entry.id);
            assert_eq!(install_spec(&entry.id).is_some(), in_file.is_some_and(|s| s.source.is_some()), "{}", entry.id);
        }
    }

    #[test]
    fn ai_request_rejects_secrets_and_unknown_fields() {
        let base = r#"{"id":"r1","operation":"install","entry":"ai-modelcontextprotocol--servers","scope":"global","tools":["claude-code"]"#;
        assert!(serde_json::from_str::<AiRequest>(&format!("{base}}}")).is_ok());
        for extra in [
            r#","secrets":{"API_KEY":"sk-live"}"#,
            r#","env":{"API_KEY":"sk-live"}"#,
            r#","allow_secrets":true"#,
            r#","command":"sh""#,
            r#","path":"/etc/passwd""#,
        ] {
            assert!(serde_json::from_str::<AiRequest>(&format!("{base}{extra}}}")).is_err(), "{extra}");
        }
    }
}
