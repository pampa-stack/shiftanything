//! One-click installation of AI catalog entries (#211): the pure half.
//!
//! An AI entry installs deterministically, never through an agent: an MCP entry is one named
//! server in a client's configuration file, a skill entry is a folder copied into the client's
//! skills folder, a repo entry is a `git clone`. This module owns the shapes and the formats:
//! which file and key each client reads (from its official documentation, November 2026), how an
//! entry renders in that format, and whether a configuration already holds it. Filesystem work
//! (backup, merge, copy, clone) lives in the native crate.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// A client an AI entry can be installed into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AiTool {
    ClaudeCode,
    Codex,
    Cursor,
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstallScope {
    Project,
    Global,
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

/// The installable form of one AI catalog entry. Absent from `ai-install.json` means the
/// entry is not installable yet: the UI keeps «Installa · in arrivo» for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallSpec {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp: Option<McpSpec>,
    /// Skill folder names (each holding `SKILL.md`) inside the entry's repository.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<String>,
}

/// The parsed `ai-install.json`: install specs by entry id, from a verified source only.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstallCatalog {
    pub format: u32,
    pub checked_on: String,
    pub source: String,
    pub entries: Vec<InstallSpec>,
}

/// Whether a target already holds an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detection {
    NotInstalled,
    Installed,
    /// A server/skill with the same name but a different definition: never overwritten.
    NameConflict,
}

impl McpSpec {
    /// The JSON object this server has in `tool`'s configuration.
    pub fn to_json(&self, tool: AiTool) -> Value {
        let mut entry = serde_json::Map::new();
        if tool == AiTool::VsCode {
            entry.insert("type".into(), json!(if self.url.is_some() { "http" } else { "stdio" }));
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
            let env: serde_json::Map<String, Value> =
                self.env.iter().map(|name| (name.clone(), json!(format!("${{{name}}}")))).collect();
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
    /// env values are the user's, never compared).
    pub fn matches_json(&self, tool: AiTool, entry: &Value) -> bool {
        let want = self.to_json(tool);
        let (Some(got), Some(want)) = (entry.as_object(), want.as_object()) else { return false };
        for key in ["command", "args", "url", "type"] {
            if got.get(key) != want.get(key) {
                return false;
            }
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
    if spec.matches_json(tool, server) {
        Detection::Installed
    } else {
        Detection::NameConflict
    }
}

/// Detect `spec` in Codex's parsed `config.toml`.
pub fn detect_toml(root: &toml::Value, spec: &McpSpec) -> Detection {
    let Some(server) = root.get("mcp_servers").and_then(|s| s.get(&spec.name)) else {
        return Detection::NotInstalled;
    };
    let get = |key: &str| server.get(key).and_then(toml::Value::as_str);
    let matches = get("url") == spec.url.as_deref()
        && get("command") == spec.command.as_deref()
        && server
            .get("args")
            .and_then(toml::Value::as_array)
            .map(|args| args.iter().filter_map(toml::Value::as_str).eq(spec.args.iter().map(String::as_str)))
            .unwrap_or(spec.args.is_empty());
    if matches {
        Detection::Installed
    } else {
        Detection::NameConflict
    }
}

/// A server name clients accept as a key: lowercase letters, digits, `-` and `_`.
pub fn valid_server_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// The bundled install specs (`ai-install.json`, made by `tools/ai_install_dati.py`), after
/// checks. An entry with no spec here is not installable yet.
pub fn install_catalog() -> Result<&'static InstallCatalog, &'static str> {
    use std::sync::OnceLock;
    static DATA: OnceLock<Result<InstallCatalog, String>> = OnceLock::new();
    DATA.get_or_init(|| {
        let catalog: InstallCatalog =
            serde_json::from_str(include_str!("../ai-install.json")).map_err(|e| format!("E_FORMATO: {e}"))?;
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
        }
        Ok(catalog)
    })
    .as_ref()
    .map_err(String::as_str)
}

/// The install spec of one AI catalog entry, if it is installable.
pub fn install_spec(id: &str) -> Option<&'static InstallSpec> {
    install_catalog().ok()?.entries.iter().find(|e| e.id == id)
}

/// The marker file written into folders we install (skills, clones), so removal only ever
/// deletes what is ours.
pub const MARKER_FILE: &str = ".shiftanything-install.json";

/// The marker's contents for one installed folder.
pub fn marker(entry_id: &str, repo: &str) -> Value {
    json!({"entry": entry_id, "repo": repo, "by": "shiftanything"})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> McpSpec {
        McpSpec {
            name: "markitdown".into(),
            command: Some("uvx".into()),
            args: vec!["markitdown-mcp".into()],
            url: None,
            env: vec![],
        }
    }

    #[test]
    fn renders_each_client_format() {
        let s = spec();
        let json = s.to_json(AiTool::ClaudeCode);
        assert_eq!(json["command"], "uvx");
        assert_eq!(json["args"], json!(["markitdown-mcp"]));
        assert!(json.get("type").is_none());
        let vscode = s.to_json(AiTool::VsCode);
        assert_eq!(vscode["type"], "stdio");
        let toml_text = s.to_toml_table();
        assert!(toml_text.starts_with("[mcp_servers.markitdown]\ncommand = \"uvx\""), "{toml_text}");
        let parsed: toml::Value = toml::from_str(&toml_text).unwrap();
        assert_eq!(detect_toml(&parsed, &s), Detection::Installed);
    }

    #[test]
    fn remote_and_env_render_without_secret_values() {
        let s = McpSpec { name: "docs".into(), command: None, args: vec![], url: Some("https://example.com/mcp".into()), env: vec!["API_KEY".into()] };
        let json = s.to_json(AiTool::Cursor);
        assert_eq!(json["url"], "https://example.com/mcp");
        assert_eq!(json["env"]["API_KEY"], "${API_KEY}");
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
}
