//! Headless live proof of the AI automation executor (#223) on Linux.
//!
//! Reads queued `ai-request.json` files from the scoped MCP bridge, enforces `--automation-read-root`
//! and `--automation-write-root` plus the profile roots, requires explicit `--approve` or `--reject`
//! confirmation before writing anything, reuses `artcraft_launcher_native::ai_install` via
//! `AiAutomationSession`, and publishes the updated `snapshot.json` back to the bridge.

use artcraft_launcher_native::ai_automation::{AiAutomationRoots, AiAutomationSession};
use std::path::PathBuf;

struct Config {
    read_root: PathBuf,
    write_root: PathBuf,
    home: PathBuf,
    state: PathBuf,
    bridge: PathBuf,
    action: Action,
}

enum Action {
    Publish,
    Status { entry: Option<String>, project: Option<String> },
    Process { approve: bool, dry_open: bool },
}

fn next_arg(args: &mut std::iter::Peekable<std::vec::IntoIter<String>>, flag: &str) -> Result<String, String> {
    args.next().ok_or_else(|| format!("missing value for {flag}"))
}

fn parse_args(raw: Vec<String>) -> Result<Config, String> {
    let mut read_root = None;
    let mut write_root = None;
    let mut home = None;
    let mut state = None;
    let mut bridge = None;
    let mut rest = Vec::new();
    let mut iter = raw.into_iter().peekable();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--automation-read-root" => read_root = Some(PathBuf::from(next_arg(&mut iter, "--automation-read-root")?)),
            "--automation-write-root" => write_root = Some(PathBuf::from(next_arg(&mut iter, "--automation-write-root")?)),
            "--home" => home = Some(PathBuf::from(next_arg(&mut iter, "--home")?)),
            "--state" => state = Some(PathBuf::from(next_arg(&mut iter, "--state")?)),
            "--bridge" => bridge = Some(PathBuf::from(next_arg(&mut iter, "--bridge")?)),
            _ => rest.push(arg),
        }
    }
    let read_root = read_root.ok_or("--automation-read-root is required")?;
    let write_root = write_root.ok_or("--automation-write-root is required")?;
    let home = home.ok_or("--home is required")?;
    let state = state.ok_or("--state is required")?;
    let bridge = bridge.ok_or("--bridge is required")?;
    let action = parse_action(rest)?;
    Ok(Config { read_root, write_root, home, state, bridge, action })
}

fn parse_action(rest: Vec<String>) -> Result<Action, String> {
    let mut iter = rest.into_iter().peekable();
    let Some(cmd) = iter.next() else {
        return Err("missing subcommand: publish | status | process".into());
    };
    match cmd.as_str() {
        "publish" => Ok(Action::Publish),
        "status" => {
            let mut entry = None;
            let mut project = None;
            while let Some(arg) = iter.next() {
                match arg.as_str() {
                    "--entry" => entry = Some(next_arg(&mut iter, "--entry")?),
                    "--project" => project = Some(next_arg(&mut iter, "--project")?),
                    other => return Err(format!("unknown status option {other}")),
                }
            }
            Ok(Action::Status { entry, project })
        }
        "process" => {
            let mut decision = None;
            let mut dry_open = false;
            for arg in iter {
                match arg.as_str() {
                    "--approve" => decision = Some(true),
                    "--reject" => decision = Some(false),
                    "--dry-open" => dry_open = true,
                    other => return Err(format!("unknown process option {other}")),
                }
            }
            let approve = decision.ok_or("process requires explicit --approve or --reject")?;
            Ok(Action::Process { approve, dry_open })
        }
        other => Err(format!("unknown subcommand {other}")),
    }
}

fn main() -> Result<(), String> {
    let cfg = parse_args(std::env::args().skip(1).collect())?;
    let config_dir = if cfg!(target_os = "macos") {
        cfg.home.join("Library/Application Support")
    } else if cfg!(windows) {
        cfg.home.join("AppData/Roaming")
    } else {
        cfg.home.join(".config")
    };
    let roots = AiAutomationRoots::new(cfg.home, config_dir, cfg.state, cfg.read_root, cfg.write_root)?;
    let mut session = AiAutomationSession::new(roots, Some(cfg.bridge))?;
    match cfg.action {
        Action::Publish => {
            let snap = session.publish()?;
            println!("{}", serde_json::json!({"published": true, "ai_entries": snap.ai.len()}));
        }
        Action::Status { entry, project } => {
            let rows = session.roots().status(entry.as_deref(), project.as_deref())?;
            let text = serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?;
            println!("{text}");
        }
        Action::Process { approve, dry_open } => {
            let Some(pending) = session.poll_bridge()? else {
                return Err("no valid ai-request.json queued on the bridge".into());
            };
            let outcome = if dry_open {
                session.decide_with_opener(&pending.id, approve, |path| {
                    eprintln!("DRY_OPEN {}", path.display());
                    Ok(())
                })?
            } else {
                session.decide(&pending.id, approve)?
            };
            let text = serde_json::to_string_pretty(&outcome).map_err(|e| e.to_string())?;
            println!("{text}");
        }
    }
    Ok(())
}
