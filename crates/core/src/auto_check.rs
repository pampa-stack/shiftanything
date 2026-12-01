//! The automatic check that can offer «Installa» without a full proof (#208).
//!
//! Internal data only: the interface shows just «Installa», never a label.
//! An app is offered on a system when it is proven (a receipt, the verified
//! list) OR when this check passed: the release package exists, the
//! publisher (or GitHub) published its hash, and its format is one the
//! launcher's own selection takes on that system, in a format already proven
//! there. With neither, nothing is offered (rule 15). An entry binds one
//! release tag, one file and its hash: the launcher offers exactly that
//! package, and a newer release needs a new check. It goes stale after 30 days.
//!
//! The check itself is `tools/controllo_automatico.py`, which asks this
//! crate's `select_asset` which package the launcher would take.

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::platform::{Arch, Os, PackageKind, Platform};
use crate::release::Release;

/// Days an automatic check stays valid: the catalog's own stale threshold.
pub const STALE_AFTER_DAYS: i64 = 30;

/// Where the hash of a checked package was published: only GitHub's digest of
/// the stored file, from the release API — the hash the launcher reads again
/// at install time. A `SHA256SUMS.txt`-only entry would never be accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Digest,
}

/// One passed automatic check, as signed in the v2 catalog file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoCheck {
    /// Day of the check, `AAAA-MM-GG`.
    pub date: String,
    /// Tag of the release whose package passed; any other release needs a new check.
    pub tag: String,
    /// Name of the package that passed.
    pub asset: String,
    /// Its format, one [`proven_kinds`] of the system.
    pub kind: PackageKind,
    /// Lowercase hex SHA-256 published for it.
    pub sha256: String,
    /// Where that hash comes from.
    pub source: Source,
    /// In the repeatable sample that also gets a full proof (about 1 in 10).
    pub sample: bool,
}

/// Automatic checks by system and architecture: `{os: {arch: {id: entry}}}`.
pub type AutoChecked = BTreeMap<String, BTreeMap<String, BTreeMap<String, AutoCheck>>>;

/// The package formats the automatic check may rely on, per system: a format
/// the launcher takes without a per-app receipt, already proven there by a
/// full cycle. Only Linux x64 (an AppImage) qualifies. macOS stays out: a
/// DMG's signing and notarization cannot be read from the check machine
/// (30 Nov Mac verifications: 14 of 16 candidates failed signing or
/// Gatekeeper), Windows installs only reviewed MSIs, and macOS x64, Linux
/// arm64 and FreeBSD have no proven cycle, so the check stays off there.
pub fn proven_kinds(platform: Platform) -> &'static [PackageKind] {
    match (platform.os, platform.arch) {
        (Os::Linux, Arch::X64) => &[PackageKind::AppImage],
        _ => &[],
    }
}

/// The system and architecture names of `platform` in the catalog files.
pub fn names(platform: Platform) -> Option<(&'static str, &'static str)> {
    let arch = match platform.arch {
        Arch::X64 => "x64",
        Arch::Arm64 => "arm64",
        _ => return None,
    };
    let system = match platform.os {
        Os::MacOs => "macos",
        Os::Linux => "linux",
        Os::Windows => "windows",
        Os::FreeBsd => "freebsd",
    };
    Some((system, arch))
}

/// The platform the catalog files name `system`/`architecture`, when it is one of theirs.
pub fn platform_of(system: &str, architecture: &str) -> Option<Platform> {
    use crate::platform::{Os, Platform};
    let os = match system {
        "macos" => Os::MacOs,
        "linux" => Os::Linux,
        "windows" => Os::Windows,
        "freebsd" => Os::FreeBsd,
        _ => return None,
    };
    let arch = match architecture {
        "x64" => Arch::X64,
        "arm64" => Arch::Arm64,
        _ => return None,
    };
    Some(Platform { os, arch })
}

/// Whether the entry is still valid on `today`: neither stale nor from the future.
pub fn fresh(entry: &AutoCheck, today: Date) -> bool {
    entry
        .date
        .parse::<Date>()
        .is_ok_and(|checked| today.since(checked).is_ok_and(|span| (0..=STALE_AFTER_DAYS).contains(&i64::from(span.get_days()))))
}

/// The entries worth using in this run: fresh on `today` (none when the day is unknown) and with
/// a recipe compiled into this version of the app.
pub fn usable(auto: &AutoChecked, today: Option<Date>, known: impl Fn(&str) -> bool) -> AutoChecked {
    let mut kept = AutoChecked::new();
    let Some(today) = today else { return kept };
    for (system, architectures) in auto {
        for (architecture, entries) in architectures {
            let fresh: BTreeMap<_, _> =
                entries.iter().filter(|(id, entry)| known(id) && fresh(entry, today)).map(|(id, entry)| (id.clone(), entry.clone())).collect();
            if !fresh.is_empty() {
                kept.entry(system.clone()).or_default().insert(architecture.clone(), fresh);
            }
        }
    }
    kept
}

/// Whether the automatic checks in `auto` let `app` take `(asset, kind)` of `release` on `platform`:
/// an entry of one of its ids, on a proven format, for this very tag, file and hash. The launcher
/// reads the hash from the publisher again at install time, so a replaced file is never taken.
pub fn passed(auto: &AutoChecked, stems: &[&str], platform: Platform, release: &Release, asset: &crate::release::Asset, kind: PackageKind) -> bool {
    let Some((system, architecture)) = names(platform) else { return false };
    if !proven_kinds(platform).contains(&kind) {
        return false;
    }
    let Some(entries) = auto.get(system).and_then(|architectures| architectures.get(architecture)) else { return false };
    stems.iter().any(|id| {
        entries.get(*id).is_some_and(|entry| {
            entry.kind == kind && entry.tag == release.tag && entry.asset == asset.name && asset.sha256.as_deref() == Some(entry.sha256.as_str())
        })
    })
}

static RUN: std::sync::RwLock<Option<AutoChecked>> = std::sync::RwLock::new(None);

fn run() -> std::sync::RwLockReadGuard<'static, Option<AutoChecked>> {
    RUN.read().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The automatic checks of this run, chosen once at start-up from the signed list. `false` when
/// they were already chosen: the first choice stands.
pub fn install(auto: AutoChecked) -> bool {
    let mut run = RUN.write().unwrap_or_else(|poisoned| poisoned.into_inner());
    if run.is_some() {
        return false;
    }
    *run = Some(auto);
    true
}

/// Replaces the run's checks, whatever they were: for tests, so each one sets
/// the exact state it needs and none depends on the order they run in.
pub fn reset_for_test(auto: AutoChecked) {
    *RUN.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(auto);
}

/// The automatic checks of this run; empty when none were installed (tests, the egui shell).
pub fn active() -> AutoChecked {
    run().clone().unwrap_or_default()
}

/// The ids with an automatic check for one system and architecture.
pub fn ids(auto: &AutoChecked, system: &str, architecture: &str) -> BTreeSet<String> {
    auto.get(system).and_then(|architectures| architectures.get(architecture)).map(|entries| entries.keys().cloned().collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: &str = "2026-11-30";

    fn entry(kind: PackageKind, date: &str) -> AutoCheck {
        AutoCheck {
            date: date.into(),
            tag: "v1.0".into(),
            asset: "alpha-1.0-linux-x86_64.AppImage".into(),
            kind,
            sha256: "a".repeat(64),
            source: Source::Digest,
            sample: false,
        }
    }

    fn auto_with(kind: PackageKind, date: &str) -> AutoChecked {
        BTreeMap::from([("linux".to_string(), BTreeMap::from([("x64".to_string(), BTreeMap::from([("alpha".to_string(), entry(kind, date))]))]))])
    }

    fn release(name: &str, sha256: Option<&str>) -> Release {
        Release {
            tag: "v1.0".into(),
            assets: vec![crate::release::Asset { name: name.into(), size: 1, url: String::new(), sha256: sha256.map(str::to_string) }],
            ..Default::default()
        }
    }

    fn today() -> Date {
        DAY.parse().unwrap()
    }

    fn passed_with(auto: &AutoChecked, release: &Release, asset: &crate::release::Asset, kind: PackageKind) -> bool {
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        passed(auto, &["alpha"], linux, release, asset, kind)
    }

    #[test]
    fn a_fresh_entry_on_a_proven_format_takes_its_exact_package() {
        let auto = auto_with(PackageKind::AppImage, DAY);
        let release = release("alpha-1.0-linux-x86_64.AppImage", Some(&"a".repeat(64)));
        let asset = &release.assets[0];
        assert!(passed_with(&auto, &release, asset, PackageKind::AppImage));
    }

    #[test]
    fn another_file_hash_tag_or_format_is_never_taken() {
        let auto = auto_with(PackageKind::AppImage, DAY);
        let release = release("alpha-1.0-linux-x86_64.AppImage", Some(&"a".repeat(64)));
        let asset = &release.assets[0];
        assert!(
            !passed_with(&auto, &release, &crate::release::Asset { name: "other.AppImage".into(), ..asset.clone() }, PackageKind::AppImage),
            "another file"
        );
        assert!(
            !passed_with(&auto, &release, &crate::release::Asset { sha256: Some("b".repeat(64)), ..asset.clone() }, PackageKind::AppImage),
            "another hash"
        );
        assert!(
            !passed_with(&auto, &release, &crate::release::Asset { sha256: None, ..asset.clone() }, PackageKind::AppImage),
            "no published hash at install time"
        );
        let other_tag = Release { tag: "v1.1".into(), ..release.clone() };
        assert!(!passed_with(&auto, &other_tag, &other_tag.assets[0], PackageKind::AppImage), "another release");
        assert!(!passed_with(&auto, &release, asset, PackageKind::Deb), "another format");
        assert!(!passed_with(&AutoChecked::new(), &release, asset, PackageKind::AppImage), "no check, nothing taken");
    }

    #[test]
    fn a_system_without_a_proven_format_stays_off() {
        let asset = crate::release::Asset { name: "alpha-1.0-macos-arm64.dmg".into(), size: 1, url: String::new(), sha256: Some("a".repeat(64)) };
        let mut mac: AutoChecked = BTreeMap::new();
        mac.insert(
            "macos".to_string(),
            BTreeMap::from([(
                "arm64".to_string(),
                BTreeMap::from([("alpha".to_string(), AutoCheck { asset: "alpha-1.0-macos-arm64.dmg".to_string(), ..entry(PackageKind::Dmg, DAY) })]),
            )]),
        );
        let release = Release { tag: "v1.0".into(), assets: vec![asset.clone()], ..Default::default() };
        // macOS is out of the automatic check (signing/Gatekeeper unreadable from the check machine).
        assert!(!passed(&mac, &["alpha"], Platform { os: Os::MacOs, arch: Arch::Arm64 }, &release, &asset, PackageKind::Dmg));
        for system in [
            Platform { os: Os::MacOs, arch: Arch::Arm64 },
            Platform { os: Os::MacOs, arch: Arch::X64 },
            Platform { os: Os::Linux, arch: Arch::Arm64 },
            Platform { os: Os::Windows, arch: Arch::X64 },
            Platform { os: Os::FreeBsd, arch: Arch::X64 },
        ] {
            assert!(proven_kinds(system).is_empty(), "{system:?}");
        }
        assert!(
            !passed(&mac, &["alpha"], Platform { os: Os::Linux, arch: Arch::X64 }, &release, &asset, PackageKind::Dmg),
            "the entry is for another system"
        );
    }

    #[test]
    fn an_entry_goes_stale_after_thirty_days_and_never_comes_from_the_future() {
        assert!(fresh(&entry(PackageKind::AppImage, DAY), today()));
        assert!(fresh(&entry(PackageKind::AppImage, "2026-10-31"), today()));
        assert!(!fresh(&entry(PackageKind::AppImage, "2026-10-30"), today()));
        assert!(!fresh(&entry(PackageKind::AppImage, "2026-12-01"), today()));
        assert!(!fresh(&entry(PackageKind::AppImage, "yesterday"), today()));
    }

    #[test]
    fn the_entries_of_a_run_are_fresh_and_have_a_recipe() {
        let mut auto = auto_with(PackageKind::AppImage, "2026-10-01");
        auto.get_mut("linux")
            .unwrap()
            .get_mut("x64")
            .unwrap()
            .extend([("beta".to_string(), entry(PackageKind::AppImage, DAY)), ("gamma".to_string(), entry(PackageKind::AppImage, DAY))]);
        let known = |id: &str| id != "gamma";
        let kept = usable(&auto, Some(today()), known);
        assert_eq!(ids(&kept, "linux", "x64"), BTreeSet::from(["beta".to_string()]));
        assert!(usable(&auto, None, known).is_empty(), "an unknown day keeps nothing");
        assert_eq!(ids(&auto, "linux", "x64").len(), 3);
        assert!(ids(&auto, "macos", "arm64").is_empty());
    }

    #[test]
    fn every_proven_format_has_an_app_that_was_proven_there_with_it() {
        let list: serde_json::Value = serde_json::from_str(include_str!("../../../apps/shiftanything-tauri-proof/verified-platforms.json")).unwrap();
        for (os, system) in [(Os::MacOs, "macos"), (Os::Linux, "linux"), (Os::Windows, "windows"), (Os::FreeBsd, "freebsd")] {
            for (arch, architecture) in [(Arch::Arm64, "arm64"), (Arch::X64, "x64")] {
                let platform = Platform { os, arch };
                for kind in proven_kinds(platform) {
                    let proven = crate::curated::NATIVE_APPS.iter().filter(|app| {
                        let stems: Vec<&str> = app.stems().collect();
                        app.installs(*kind)
                            && list[system][architecture].as_array().is_some_and(|ids| stems.iter().any(|stem| ids.iter().any(|id| id == stem)))
                    });
                    let count = proven.count();
                    assert!(count > 0, "{kind:?} is not proven on {system}/{architecture}: take it out of `proven_kinds`");
                }
            }
        }
    }

    #[test]
    fn the_checks_of_a_run_are_chosen_once() {
        reset_for_test(AutoChecked::new());
        assert!(active().is_empty());
        assert!(!install(auto_with(PackageKind::AppImage, DAY)), "a second choice never replaces the first");
        assert!(active().is_empty());
        reset_for_test(auto_with(PackageKind::AppImage, DAY));
        assert_eq!(ids(&active(), "linux", "x64").len(), 1, "a test sets the exact state it needs");
        reset_for_test(AutoChecked::new());
    }

    #[test]
    fn an_entry_reads_and_writes_as_the_catalog_file_carries_it() {
        let entry = entry(PackageKind::AppImage, DAY);
        let json = serde_json::to_value(&entry).unwrap();
        assert_eq!(json["kind"], "AppImage");
        assert_eq!(json["source"], "digest");
        let back: AutoCheck = serde_json::from_value(json).unwrap();
        assert_eq!(back, entry);
        // A `sums` source no longer exists: such an entry does not even read.
        assert!(serde_json::from_value::<AutoCheck>(
            serde_json::json!({"date": DAY, "tag": "v1", "asset": "a", "kind": "Dmg", "sha256": "a".repeat(64), "source": "sums", "sample": true}),
        )
        .is_err());
        assert!(serde_json::from_value::<AutoCheck>(serde_json::json!({"date": DAY, "tag": "v1", "asset": "a", "kind": "exe", "sha256": "a".repeat(64), "source": "digest", "sample": true})).is_err());
    }
}
