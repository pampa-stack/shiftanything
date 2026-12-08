//! The automatic check of #208 from the launcher's own side: which apps it may check, and which
//! package the launcher would take from a release. `tools/controllo_automatico.py` runs it with the
//! releases it read; nothing here is a network request or an install.
//!
//! ```sh
//! cargo run -q -p artcraft-launcher-core --example auto_check -- candidates
//! cargo run -q -p artcraft-launcher-core --example auto_check -- select < releases.json
//! ```
//!
//! `candidates` prints `[{id, repo, targets: ["macos/arm64", …]}]`: the apps with a recipe and a card
//! that were not proven on a system. `select` reads `{id: {targets, release}}`, with GitHub's release
//! answer, and prints `{id: {targets: {target: {asset, kind}}}}`: the file the launcher's own recipe
//! takes per system. `bundles` prints `{bundle_id: id}` of the compiled recipes. The standard (`tools/standard_installabile.py`) decides whether it passes.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use artcraft_launcher_core::{Arch, Os, Platform, auto_check, curated, platform, release};
use serde::Deserialize;
use serde_json::json;

const SYSTEMS: [Platform; 6] = [
    Platform { os: Os::MacOs, arch: Arch::Arm64 },
    Platform { os: Os::MacOs, arch: Arch::X64 },
    Platform { os: Os::Linux, arch: Arch::X64 },
    Platform { os: Os::Linux, arch: Arch::Arm64 },
    Platform { os: Os::Windows, arch: Arch::X64 },
    Platform { os: Os::FreeBsd, arch: Arch::X64 },
];

fn target(platform: Platform) -> Option<String> {
    auto_check::names(platform).map(|(system, arch)| format!("{system}/{arch}"))
}

fn candidates() -> Result<String, String> {
    let list: serde_json::Value = serde_json::from_str(include_str!("../../../apps/shiftanything-tauri-proof/verified-platforms.json"))
        .map_err(|e| format!("unreadable verified list: {e}"))?;
    // Only apps with a card can travel in the signed list (its own rule for the verified ids).
    let cards: serde_json::Value =
        serde_json::from_str(include_str!("../../../crates/core/curated.json")).map_err(|e| format!("unreadable cards: {e}"))?;
    let card_ids: std::collections::BTreeSet<&str> =
        cards.as_array().map(|cards| cards.iter().filter_map(|card| card["id"].as_str()).collect()).unwrap_or_default();
    let mut rows = vec![];
    for app in curated::NATIVE_APPS.iter().filter(|app| card_ids.contains(app.id)) {
        let stems: Vec<&str> = app.stems().collect();
        let targets: Vec<String> = SYSTEMS
            .iter()
            .filter(|platform| {
                let Some((system, arch)) = auto_check::names(**platform) else { return false };
                let proven = list[system][arch].as_array().is_some_and(|ids| stems.iter().any(|stem| ids.iter().any(|id| id == stem)));
                !proven && app.runs_on(platform.os)
            })
            .filter_map(|platform| target(*platform))
            .collect();
        if !targets.is_empty() {
            rows.push(json!({"id": app.id, "repo": app.release_repository(), "targets": targets}));
        }
    }
    serde_json::to_string(&rows).map_err(|error| error.to_string())
}

/// The macOS identities the compiled recipes hold: the signed list never gives one of them to another app.
fn bundles() -> Result<String, String> {
    let mut held = BTreeMap::new();
    // A recipe installed with the person's consent keeps its identity in its own table.
    for app in
        curated::NATIVE_APPS.iter().filter(|app| app.bundle.is_some() || artcraft_launcher_core::mac_consent::recipe_of(app.id, app.repo).is_some())
    {
        for bundle in app.bundle_ids() {
            held.insert(bundle, app.id);
        }
    }
    serde_json::to_string(&held).map_err(|error| error.to_string())
}

#[derive(Deserialize)]
struct Ask {
    targets: Vec<String>,
    release: serde_json::Value,
}

fn select(asks: BTreeMap<String, Ask>) -> Result<String, String> {
    let mut answer = serde_json::Map::new();
    for (id, ask) in asks {
        let Some(app) = curated::NATIVE_APPS.iter().find(|app| app.id == id) else { continue };
        // A release the launcher cannot read gives no pick; the standard then chooses on its own.
        let Ok(release) = release::parse_github_release(&ask.release.to_string(), app.release_repository()) else { continue };
        if release.prerelease {
            continue;
        }
        let stems: Vec<&str> = app.stems().collect();
        let mut found = serde_json::Map::new();
        for platform in SYSTEMS {
            let Some(name) = target(platform) else { continue };
            if !ask.targets.contains(&name) {
                continue;
            }
            // Every format the launcher knows: a macOS recipe without a signing team still says which file it is.
            let Some((asset, kind)) = platform::select_asset(&release, &stems, platform, platform.download_kinds()) else { continue };
            found.insert(name, json!({"asset": asset.name, "kind": kind}));
        }
        if !found.is_empty() {
            answer.insert(id, json!({"targets": found}));
        }
    }
    serde_json::to_string(&answer).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    /// Only apps with a card, and only on systems where they are not proven already.
    #[test]
    fn candidates_have_a_card_and_are_not_proven_there() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(&super::candidates().unwrap()).unwrap();
        let cards: serde_json::Value = serde_json::from_str(include_str!("../../../crates/core/curated.json")).unwrap();
        let card_ids: std::collections::BTreeSet<&str> = cards.as_array().unwrap().iter().filter_map(|card| card["id"].as_str()).collect();
        let list: serde_json::Value = serde_json::from_str(include_str!("../../../apps/shiftanything-tauri-proof/verified-platforms.json")).unwrap();
        for row in &rows {
            let id = row["id"].as_str().unwrap();
            assert!(card_ids.contains(id), "{id} has no card");
            for target in row["targets"].as_array().unwrap() {
                let (system, arch) = target.as_str().unwrap().split_once('/').unwrap();
                assert!(!list[system][arch].as_array().is_some_and(|ids| ids.iter().any(|listed| listed == id)), "{id} is proven on {target}");
            }
        }
    }
}

fn main() -> Result<(), String> {
    let mut arguments = std::env::args().skip(1);
    let command = arguments.next().ok_or("usage: auto_check candidates | bundles | select")?;
    if arguments.next().is_some() {
        return Err("usage: auto_check candidates | bundles | select".into());
    }
    let output = match command.as_str() {
        "candidates" => candidates()?,
        "bundles" => bundles()?,
        "select" => {
            let mut text = String::new();
            use std::io::Read;
            std::io::stdin().read_to_string(&mut text).map_err(|e| format!("unreadable input: {e}"))?;
            let asks: BTreeMap<String, Ask> = serde_json::from_str(&text).map_err(|e| format!("unreadable input: {e}"))?;
            select(asks)?
        }
        _ => return Err("usage: auto_check candidates | bundles | select".into()),
    };
    println!("{output}");
    Ok(())
}
