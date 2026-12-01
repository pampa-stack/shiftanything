//! The automatic check of #208 from the launcher's own side: which apps it may check, and which
//! package the launcher would take from a release. `tools/controllo_automatico.py` runs it with the
//! releases it read; nothing here is a network request or an install.
//!
//! ```sh
//! cargo run -q -p artcraft-launcher-core --example auto_check -- candidates
//! cargo run -q -p artcraft-launcher-core --example auto_check -- select < releases.json
//! ```
//!
//! `candidates` prints `[{id, repo, targets: ["macos/arm64", …]}]`: the apps with a recipe that were
//! not proven on a system where a format is. `select` reads `{id: {targets, release, sums}}`, with
//! GitHub's release answer and the text of its checksum manifest, and prints
//! `{id: {sums, targets: {target: {asset, kind, sha256, tag}}}}`: the manifest the launcher reads
//! (`null` without one), the package the launcher takes per system, and the hash published for it
//! (`null` when nobody did).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use artcraft_launcher_core::{Arch, Os, PackageKind, Platform, auto_check, curated, platform, release};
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
                let takes = auto_check::proven_kinds(**platform).iter().any(|kind| app.installs(*kind) && platform.download_kinds().contains(kind))
                    && (platform.os != artcraft_launcher_core::Os::Linux || curated::verified_linux_appimage(app, **platform));
                !proven && takes && app.runs_on(platform.os)
            })
            .filter_map(|platform| target(*platform))
            .collect();
        if !targets.is_empty() {
            rows.push(json!({"id": app.id, "repo": app.release_repository(), "targets": targets}));
        }
    }
    serde_json::to_string(&rows).map_err(|error| error.to_string())
}

#[derive(Deserialize)]
struct Ask {
    targets: Vec<String>,
    release: serde_json::Value,
    #[serde(default)]
    sums: Option<String>,
}

fn select(asks: BTreeMap<String, Ask>) -> Result<String, String> {
    let mut answer = serde_json::Map::new();
    for (id, ask) in asks {
        let Some(app) = curated::NATIVE_APPS.iter().find(|app| app.id == id) else { continue };
        let mut release = match release::parse_github_release(&ask.release.to_string(), app.release_repository()) {
            Ok(release) => release,
            Err(why) => return Err(format!("{id}: {why}")),
        };
        if release.prerelease {
            continue;
        }
        if let Some(text) = ask.sums {
            release.apply_sums(&release::parse_sha256sums(&text));
        }
        let stems: Vec<&str> = app.stems().collect();
        let mut found = serde_json::Map::new();
        for platform in SYSTEMS {
            let Some(name) = target(platform) else { continue };
            if !ask.targets.contains(&name) || auto_check::proven_kinds(platform).is_empty() {
                continue;
            }
            let kinds: Vec<PackageKind> = platform.download_kinds().iter().filter(|kind| app.installs(**kind)).copied().collect();
            let Some((asset, kind)) = platform::select_asset(&release, &stems, platform, &kinds) else { continue };
            if !auto_check::proven_kinds(platform).contains(&kind) || asset.size == 0 {
                continue;
            }
            found.insert(name, json!({"asset": asset.name, "kind": kind, "sha256": asset.sha256, "tag": release.tag}));
        }
        if !found.is_empty() {
            let mut result = serde_json::Map::new();
            // The manifest the launcher reads for this release, when there is one: the hash of a file
            // without a digest comes from there.
            result.insert("sums".into(), json!(release.sums_asset().filter(|asset| asset.size > 0).map(|asset| asset.name.as_str())));
            result.insert("targets".into(), serde_json::Value::Object(found));
            answer.insert(id, serde_json::Value::Object(result));
        }
    }
    serde_json::to_string(&answer).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    /// Every candidate the tool may check could really be installed by the
    /// session on that system: the same Linux filter as `compatible_asset`
    /// (`verified_linux_appimage`, #208 review), a card, and not proven there.
    #[test]
    fn candidates_pass_the_session_linux_filter_and_have_a_card() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(&super::candidates().unwrap()).unwrap();
        let cards: serde_json::Value = serde_json::from_str(include_str!("../../../crates/core/curated.json")).unwrap();
        let card_ids: std::collections::BTreeSet<&str> = cards.as_array().unwrap().iter().filter_map(|card| card["id"].as_str()).collect();
        let list: serde_json::Value = serde_json::from_str(include_str!("../../../apps/shiftanything-tauri-proof/verified-platforms.json")).unwrap();
        for row in &rows {
            let id = row["id"].as_str().unwrap();
            assert!(card_ids.contains(id), "{id} has no card");
            let app = artcraft_launcher_core::curated::NATIVE_APPS.iter().find(|app| app.id == id).unwrap();
            for target in row["targets"].as_array().unwrap() {
                let (system, arch) = target.as_str().unwrap().split_once('/').unwrap();
                assert!(!list[system][arch].as_array().unwrap().iter().any(|listed| listed == id), "{id} is already proven on {target}");
                if target == &"linux/x64" {
                    let linux = artcraft_launcher_core::Platform { os: artcraft_launcher_core::Os::Linux, arch: artcraft_launcher_core::Arch::X64 };
                    assert!(artcraft_launcher_core::curated::verified_linux_appimage(app, linux), "{id} would never be installable in the session");
                }
            }
        }
    }
}

fn main() -> Result<(), String> {
    let mut arguments = std::env::args().skip(1);
    let command = arguments.next().ok_or("usage: auto_check candidates | select")?;
    if arguments.next().is_some() {
        return Err("usage: auto_check candidates | select".into());
    }
    let output = match command.as_str() {
        "candidates" => candidates()?,
        "select" => {
            let mut text = String::new();
            use std::io::Read;
            std::io::stdin().read_to_string(&mut text).map_err(|e| format!("unreadable input: {e}"))?;
            let asks: BTreeMap<String, Ask> = serde_json::from_str(&text).map_err(|e| format!("unreadable input: {e}"))?;
            select(asks)?
        }
        _ => return Err("usage: auto_check candidates | select".into()),
    };
    println!("{output}");
    Ok(())
}
