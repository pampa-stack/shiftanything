//! Recipes that are data: an app that passed the automatic check (#208) installs from what the
//! signed list says about it, so a new one needs a new edition of the list and no new launcher.
//!
//! What the list cannot choose: the card (only a card built into this version), the repository and
//! the name (the card's), the download host (GitHub's release of that repository), the bytes (the
//! published SHA-256 of one file) and, on macOS, anything short of a notarized Developer ID bundle
//! with the identity the list names. What it adds: that identity (bundle id, bundle name, team).
//!
//! The two macOS rules this version has, an app Apple has not checked and a disk image with a
//! licence, are the exception, and only behind the person's own yes in the window
//! ([`crate::mac_consent`]): the list names the bundle, the person decides.
//!
//! The recipes of a run are built once, at start-up, from every entry of the list, also the stale
//! ones: a stale check offers nothing, but the copy it once installed must still be found, opened
//! and removed.

use std::sync::OnceLock;

use crate::CraftApp;
use crate::archivi_linux::{ArchiveRecipe, Limits};
use crate::auto_check::{AutoCheck, AutoChecked};
use crate::catalog::AppKind;
use crate::mac_consent::Recipe;
use crate::pending::{ArchiveLayout, Receipt};
use crate::platform::{Arch, Os, PackageKind, Platform};

struct Standard {
    /// The compiled recipes, then the ones made from the list.
    apps: Vec<CraftApp>,
    /// The recipes whose macOS identity comes from the list.
    mac: Vec<Completed>,
    /// The recipes of the `.tar.gz`, `.zip` and `.deb` app folders the list describes, one per app.
    archives: Vec<&'static ArchiveRecipe>,
    /// The recipes that ask the person first, read from the list.
    consent: Vec<&'static Recipe>,
}

struct Completed {
    id: &'static str,
    kind: PackageKind,
    minimum: Option<(u16, u16)>,
}

static RUN: OnceLock<Standard> = OnceLock::new();

/// A Linux receipt that needs the native Developer ID and notarization checks.
pub(crate) const MAC_CMS_RULE: &str = "copia_developer_id_verifica_mac";

const CONSENT_RULES: [&str; 2] = ["apri_senza_firma_con_consenso", "licenza_dmg_con_consenso"];

/// The bundle id and name of an entry whose rule this version has: a disk image, a zip or a tar archive, and an
/// identity that names one app (Electron's default id is the same in every app that kept it).
fn consent_bundle(entry: &AutoCheck) -> Option<(&str, &str)> {
    if !entry.rule.as_deref().is_some_and(|rule| CONSENT_RULES.contains(&rule))
        || !matches!(entry.kind, PackageKind::Dmg | PackageKind::MacZip | PackageKind::MacTarGz)
    {
        return None;
    }
    let identity = entry.mac.as_ref().filter(|identity| identity.well_formed() && identity.program.is_none())?;
    let id = identity.bundle_id.as_deref().filter(|id| *id != "com.github.Electron")?;
    Some((id, identity.bundle_name.as_deref()?))
}

/// Strings of the recipes live as long as the process, like every other recipe; this runs once.
fn keep(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

fn card_repository(card: &crate::curated::App) -> Option<&str> {
    let repository = card.repo.strip_prefix("https://github.com/")?.trim_end_matches('/');
    let (owner, name) = repository.split_once('/')?;
    let fine = |part: &str| !part.is_empty() && !part.starts_with('.') && part.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b));
    (fine(owner) && fine(name)).then_some(repository)
}

/// Whether the list may give `id` a recipe: a card built into this version, on GitHub, without a remote origin.
pub fn has_card(id: &str) -> bool {
    crate::curated::bundled().iter().any(|card| card.id == id && !card.remote && card_repository(card).is_some())
}

fn minimum_macos(text: Option<&str>) -> Option<(u16, u16)> {
    let mut parts = text?.split('.');
    let major = parts.next()?.parse().ok()?;
    Some((major, parts.next().and_then(|minor| minor.parse().ok()).unwrap_or(0)))
}

fn from_card(card: &crate::curated::App, repository: &str) -> CraftApp {
    let publisher = keep(&card.author);
    CraftApp {
        id: keep(&card.id),
        name: keep(&card.name),
        tagline: keep(&card.description.en),
        color: [140, 150, 170],
        ink_light: [50, 60, 80],
        ink_dark: [190, 200, 220],
        repo: keep(repository),
        former_repo: None,
        former_ids: &[],
        former_names: &[],
        former_bundles: &[],
        mac_bundle_name: None,
        kind: AppKind::Community,
        publisher,
        msi_publisher: None,
        // Never ArtCraft's namespace for someone else's program: the desktop entry names its repository.
        bundle: Some(keep(&format!("io.github.{}", repository.replace('/', ".").to_ascii_lowercase()))),
        site: Some(keep(&card.website)),
        mac_team: None,
    }
}

/// The recipes of `platform`: the compiled ones, completed or joined by those `entries` describe.
fn build(entries: &AutoChecked, platform: Platform, compiled: &[CraftApp], cards: &[crate::curated::App]) -> Standard {
    let mut standard = Standard { apps: compiled.to_vec(), mac: Vec::new(), archives: Vec::new(), consent: Vec::new() };
    let Some((system, architecture)) = crate::auto_check::names(platform) else { return standard };
    let Some(entries) = entries.get(system).and_then(|architectures| architectures.get(architecture)) else { return standard };
    for (id, entry) in entries {
        if !installable(entry, platform) && !(entry.rule.is_none() && platform.os != Os::MacOs) {
            continue;
        }
        let Some(card) = cards.iter().find(|card| &card.id == id && !card.remote) else { continue };
        let Some(repository) = card_repository(card) else { continue };
        // An app installed with the person's consent has its own recipe and its own checks.
        if platform.os == Os::MacOs && crate::mac_consent::recipe_of(id, repository).is_some() {
            continue;
        }
        let found = standard.apps.iter().position(|app| app.id == id);
        // A compiled recipe for another repository is another program: the list never rewrites it.
        if found.and_then(|at| standard.apps.get(at)).is_some_and(|app| app.repo != repository) {
            continue;
        }
        let mut app = found.and_then(|at| standard.apps.get(at).copied()).unwrap_or_else(|| from_card(card, repository));
        if platform.os == Os::MacOs && entry.rule.is_some() && entry.rule.as_deref() != Some(MAC_CMS_RULE) {
            // A reviewed team means this version already installs the app with Apple's checks.
            let Some((bundle_id, bundle_name)) = consent_bundle(entry).filter(|_| app.mac_team.is_none()) else { continue };
            if standard.apps.iter().any(|other| other.id != app.id && other.bundle == Some(bundle_id)) {
                continue;
            }
            app.bundle = Some(keep(bundle_id));
            app.mac_bundle_name = Some(keep(bundle_name));
            let identity = entry.mac.as_ref();
            standard.consent.push(Box::leak(Box::new(Recipe {
                id: app.id,
                repo: app.repo,
                // The checked file itself: which release it is, the check binds.
                asset: keep(&entry.asset),
                kind: entry.kind,
                inner: identity.and_then(|identity| identity.inner.as_deref()).map(keep),
                program: None,
                bundle: keep(bundle_name),
                bundle_id: keep(bundle_id),
                team: identity.and_then(|identity| identity.team.as_deref()).map(keep),
                min_macos: minimum_macos(identity.and_then(|identity| identity.minimum_macos.as_deref())),
                known: None,
            })));
        } else if platform.os == Os::MacOs {
            // A team compiled into this version is reviewed: the list never replaces it.
            if app.mac_team.is_none() {
                let Some(identity) = entry.mac.as_ref() else { continue };
                let Some((bundle_id, bundle_name, team)) = identity.complete() else { continue };
                if standard.apps.iter().any(|other| other.id != app.id && other.bundle == Some(bundle_id)) {
                    continue;
                }
                app.bundle = Some(keep(bundle_id));
                app.mac_bundle_name = Some(keep(bundle_name));
                app.mac_team = Some(keep(team));
                standard.mac.push(Completed { id: app.id, kind: entry.kind, minimum: minimum_macos(identity.minimum_macos.as_deref()) });
            }
        }
        if platform.os == Os::Linux && entry.kind == PackageKind::TarGzFolder {
            // A recipe compiled for this app is reviewed: the list never replaces it.
            if crate::archivi_linux::RECIPES.iter().any(|recipe| recipe.id == app.id) {
                continue;
            }
            let Some(recipe) = archive_recipe(&app, entry, &card.category) else { continue };
            standard.archives.push(recipe);
        }
        match found.and_then(|at| standard.apps.get_mut(at)) {
            Some(slot) => *slot = app,
            None => standard.apps.push(app),
        }
    }
    standard
}

/// Most entries and bytes a list-described archive may unpack to, from its own size: a package that unpacks to far more
/// than it weighs fails the extraction instead of filling the disk.
const ARCHIVE_ENTRIES: usize = 30_000;
const ARCHIVE_RATIO: u64 = 12;
const ARCHIVE_BYTES_CEILING: u64 = 3_000_000_000;
const ARCHIVE_BYTES_FLOOR: u64 = 200_000_000;

/// The recipe of a `.tar.gz` or `.zip` app folder the list names: the checked file is its only receipt, the program
/// and the folder shape are the list's, and nothing else is promised (no service, no key, no system library).
fn archive_recipe(app: &CraftApp, entry: &AutoCheck, category: &str) -> Option<&'static ArchiveRecipe> {
    let shape = entry.archive.as_ref().filter(|shape| shape.well_formed())?;
    // A `.deb` is taken only with the folder of its own files to unpack; the other formats have none.
    let suffix_fits = if shape.deb_root.is_some() {
        entry.asset.ends_with(".deb")
    } else {
        [".tar.gz", ".tgz", ".zip"].iter().any(|suffix| entry.asset.ends_with(suffix))
    };
    if entry.size == 0 || !suffix_fits {
        return None;
    }
    let bytes = entry.size.saturating_mul(ARCHIVE_RATIO).clamp(ARCHIVE_BYTES_FLOOR, ARCHIVE_BYTES_CEILING);
    let receipts: &'static [Receipt] =
        Box::leak(Box::new([Receipt { tag: keep(&entry.tag), name: keep(&entry.asset), size: entry.size, sha256: keep(&entry.sha256) }]));
    Some(Box::leak(Box::new(ArchiveRecipe {
        id: app.id,
        repo: app.repo,
        layout: ArchiveLayout { entry: keep(&shape.program), keep: &[], user_folders: &[], libraries: &[], plain_path_only: true },
        icon: None,
        categories: match category {
            "agenti" | "sviluppo" | "re" => "Development;",
            "infra" | "sistema" | "backup" | "sic" => "System;",
            "rete" | "vpn" | "comm" => "Network;",
            "ufficio" | "note" | "progetti" | "contabilita" | "crm" | "marketing" | "ecommerce" => "Office;",
            "foto" | "design" => "Graphics;",
            "video" => "AudioVideo;Video;",
            "voce" => "AudioVideo;Audio;",
            "didattica" => "Education;",
            "dati" | "architettura" | "gis" => "Science;",
            _ => "Utility;",
        },
        wm_class: None,
        programs: &[],
        limits: Limits { entries: ARCHIVE_ENTRIES, bytes },
        flat: shape.flat,
        service: None,
        secrets: &[],
        entry_from: None,
        deb_root: shape.deb_root.as_deref().map(keep),
        receipts,
    })))
}

/// The recipes of the archives the list described, for a run: the compiled ones are in [`crate::archivi_linux::RECIPES`].
pub(crate) fn archive_recipes() -> &'static [&'static ArchiveRecipe] {
    RUN.get().map_or(&[], |run| run.archives.as_slice())
}

/// Builds the run's recipes from the list, once, before anything asks for the apps.
pub fn activate(entries: &AutoChecked, platform: Platform) {
    RUN.get_or_init(|| build(entries, platform, &crate::curated::NATIVE_APPS, crate::curated::bundled()));
}

/// Every recipe of this run: the compiled ones alone when no list was activated.
pub fn apps() -> &'static [CraftApp] {
    RUN.get().map_or(&crate::curated::NATIVE_APPS, |run| run.apps.as_slice())
}

/// The recipes the list added to the compiled ones, for the callers that keep their own base list.
pub(crate) fn added() -> &'static [CraftApp] {
    RUN.get().map_or(&[], |run| run.apps.get(crate::curated::NATIVE_APPS.len()..).unwrap_or(&[]))
}

/// The recipe whose macOS identity the list completed, when `id` is one.
pub(crate) fn completed(id: &str) -> Option<&'static CraftApp> {
    let run = RUN.get()?;
    run.mac.iter().any(|found| found.id == id).then(|| run.apps.iter().find(|app| app.id == id)).flatten()
}

/// The consent recipe the list gave `id`, when it did.
pub(crate) fn consent_recipe(id: &str, repo: &str) -> Option<&'static Recipe> {
    RUN.get()?.consent.iter().copied().find(|recipe| recipe.id == id && recipe.repo == repo)
}

/// The package format of a macOS identity that came from the list.
pub fn mac_kind(id: &str) -> Option<PackageKind> {
    RUN.get()?.mac.iter().find(|found| found.id == id).map(|found| found.kind)
}

/// The oldest macOS the checked bundle says it runs on.
pub fn mac_minimum(id: &str) -> Option<(u16, u16)> {
    RUN.get()?.mac.iter().find(|found| found.id == id).and_then(|found| found.minimum)
}

/// Whether a list entry is complete enough to be a recipe on `platform`.
pub fn installable(entry: &AutoCheck, platform: Platform) -> bool {
    if !crate::auto_check::proven_kinds(platform).contains(&entry.kind) {
        return false;
    }
    // A package of a folder needs the shape of its folder: without it there is nothing to start.
    if entry.kind == PackageKind::TarGzFolder && !entry.archive.as_ref().is_some_and(crate::auto_check::ArchiveShape::well_formed) {
        return false;
    }
    match (platform.os, platform.arch) {
        (Os::MacOs, Arch::Arm64) if entry.rule.as_deref() == Some(MAC_CMS_RULE) => {
            matches!(entry.kind, PackageKind::Dmg | PackageKind::MacZip | PackageKind::MacTarGz)
                && entry.mac.as_ref().is_some_and(|identity| identity.inner.is_none() && identity.program.is_none() && identity.complete().is_some())
        }
        (Os::MacOs, Arch::Arm64) if entry.rule.is_some() => consent_bundle(entry).is_some(),
        _ => entry.rule.is_none() && (platform.os != Os::MacOs || entry.mac.as_ref().and_then(crate::auto_check::MacIdentity::complete).is_some()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auto_check::{MacIdentity, Source};
    use std::collections::BTreeMap;

    const MAC: Platform = Platform { os: Os::MacOs, arch: Arch::Arm64 };

    fn entry(kind: PackageKind, mac: Option<MacIdentity>, rule: Option<&str>) -> AutoCheck {
        AutoCheck {
            date: "2026-12-08".into(),
            tag: "v1.0".into(),
            asset: "App.dmg".into(),
            kind,
            sha256: "a".repeat(64),
            size: 1,
            source: Source::Digest,
            url: None,
            scope: None,
            file_version: None,
            sample: false,
            mac,
            rule: rule.map(str::to_string),
            archive: None,
            expired: false,
        }
    }

    fn identity(bundle: &str) -> MacIdentity {
        MacIdentity {
            bundle_id: Some(bundle.into()),
            bundle_name: Some("Example".into()),
            team: Some("ABCDE12345".into()),
            minimum_macos: Some("13.0".into()),
            ..Default::default()
        }
    }

    #[test]
    fn linux_developer_id_copy_requires_a_team_and_uses_the_native_signed_recipe() {
        let cards = crate::curated::bundled();
        let card = cards
            .iter()
            .find(|card| {
                card_repository(card).is_some()
                    && !crate::curated::NATIVE_APPS.iter().any(|app| app.id == card.id)
                    && card_repository(card).is_some_and(|repo| crate::mac_consent::recipe_of(&card.id, repo).is_none())
            })
            .unwrap();
        let signed = entry(PackageKind::Dmg, Some(identity("org.example.linux-cms")), Some(MAC_CMS_RULE));
        assert!(installable(&signed, MAC));
        let mut incomplete = signed.clone();
        incomplete.mac.as_mut().unwrap().team = None;
        assert!(!installable(&incomplete, MAC));
        assert!(!installable(&signed, Platform { os: Os::MacOs, arch: Arch::X64 }));
        let entries = BTreeMap::from([("macos".into(), BTreeMap::from([("arm64".into(), BTreeMap::from([(card.id.clone(), signed)]))]))]);
        let built = build(&entries, MAC, &crate::curated::NATIVE_APPS, cards);
        let app = built.apps.iter().find(|app| app.id == card.id).unwrap();
        assert_eq!(app.mac_team, Some("ABCDE12345"));
        assert_eq!(built.mac.first().map(|recipe| recipe.id), Some(app.id));
        assert!(built.consent.is_empty());
    }

    /// A card with no compiled recipe and one the cards do not have: only the first gets a recipe,
    /// with the card's repository and the list's identity; a rule this version lacks or no identity gets none.
    #[test]
    fn only_a_built_in_card_with_a_complete_entry_becomes_a_recipe() {
        let cards = crate::curated::bundled();
        let free: Vec<&crate::curated::App> = cards
            .iter()
            .filter(|card| card_repository(card).is_some() && !crate::curated::NATIVE_APPS.iter().any(|app| app.id == card.id))
            .take(3)
            .collect();
        assert_eq!(free.len(), 3, "the cards have apps without a compiled recipe");
        let entries: AutoChecked = BTreeMap::from([(
            "macos".to_string(),
            BTreeMap::from([(
                "arm64".to_string(),
                BTreeMap::from([
                    (free[0].id.clone(), entry(PackageKind::Dmg, Some(identity("org.example.one")), None)),
                    (free[1].id.clone(), entry(PackageKind::Dmg, Some(identity("org.example.two")), Some("installatore_pkg"))),
                    (free[2].id.clone(), entry(PackageKind::Dmg, None, None)),
                    ("not-a-card".to_string(), entry(PackageKind::Dmg, Some(identity("org.example.three")), None)),
                ]),
            )]),
        )]);
        let built = build(&entries, MAC, &crate::curated::NATIVE_APPS, cards);
        let added: Vec<&CraftApp> = built.apps.iter().skip(crate::curated::NATIVE_APPS.len()).collect();
        assert_eq!(added.len(), 1);
        assert_eq!((added[0].id, added[0].mac_team), (free[0].id.as_str(), Some("ABCDE12345")));
        assert_eq!(format!("https://github.com/{}", added[0].repo), free[0].repo.trim_end_matches('/'));
        assert_eq!(built.mac.len(), 1);
    }

    /// The rules this version has make a recipe that asks the person: no team is pinned unless the
    /// list read one Apple accepted, and only a disk image or a zip naming one app gets it.
    #[test]
    fn a_consent_or_licence_rule_becomes_a_recipe_that_asks() {
        let cards = crate::curated::bundled();
        let free: Vec<&crate::curated::App> = cards
            .iter()
            .filter(|card| card_repository(card).is_some() && !crate::curated::NATIVE_APPS.iter().any(|app| app.id == card.id))
            .take(5)
            .collect();
        assert_eq!(free.len(), 5);
        let unsigned = |bundle: &str| MacIdentity { team: None, ..identity(bundle) };
        let list = [
            entry(PackageKind::Dmg, Some(unsigned("org.example.a")), Some("apri_senza_firma_con_consenso")),
            entry(PackageKind::MacZip, Some(identity("org.example.b")), Some("licenza_dmg_con_consenso")),
            entry(PackageKind::Dmg, Some(unsigned("com.github.Electron")), Some("apri_senza_firma_con_consenso")),
            entry(PackageKind::MacPkg, Some(unsigned("org.example.d")), Some("apri_senza_firma_con_consenso")),
            entry(PackageKind::Dmg, Some(unsigned("../e")), Some("apri_senza_firma_con_consenso")),
        ];
        let named: BTreeMap<String, AutoCheck> = free.iter().zip(list).map(|(card, entry)| (card.id.clone(), entry)).collect();
        let entries: AutoChecked = BTreeMap::from([("macos".to_string(), BTreeMap::from([("arm64".to_string(), named)]))]);
        let built = build(&entries, MAC, &crate::curated::NATIVE_APPS, cards);
        let mut got: Vec<(&str, Option<&str>)> = built.consent.iter().map(|recipe| (recipe.bundle_id, recipe.team)).collect();
        got.sort_unstable();
        assert_eq!(got, [("org.example.a", None), ("org.example.b", Some("ABCDE12345"))]);
        // The app itself carries no team: without the person's yes nothing treats it as checked.
        let added: Vec<&CraftApp> = built.apps.iter().skip(crate::curated::NATIVE_APPS.len()).collect();
        assert!(added.len() == 2 && added.iter().all(|app| app.mac_team.is_none()));
        assert!(built.mac.is_empty());
    }

    #[test]
    fn a_reviewed_team_is_never_replaced_by_the_list() {
        let handy = crate::curated::HANDY;
        let entries: AutoChecked = BTreeMap::from([(
            "macos".to_string(),
            BTreeMap::from([(
                "arm64".to_string(),
                BTreeMap::from([("handy".to_string(), entry(PackageKind::Dmg, Some(identity("evil.app")), None))]),
            )]),
        )]);
        let built = build(&entries, MAC, &crate::curated::NATIVE_APPS, crate::curated::bundled());
        let found = built.apps.iter().find(|app| app.id == "handy").map(|app| (app.mac_team, app.bundle));
        assert_eq!(found, Some((handy.mac_team, handy.bundle)));
        assert!(built.mac.is_empty());
    }

    const LINUX: Platform = Platform { os: Os::Linux, arch: Arch::X64 };

    fn archive_entry(asset: &str, program: &str, flat: bool, deb_root: Option<&str>) -> AutoCheck {
        AutoCheck {
            asset: asset.into(),
            tag: "v1.2.3".into(),
            kind: PackageKind::TarGzFolder,
            size: 1_000_000,
            archive: Some(crate::auto_check::ArchiveShape { program: program.into(), flat, deb_root: deb_root.map(str::to_string) }),
            ..entry(PackageKind::TarGzFolder, None, None)
        }
    }

    fn linux_entries(rows: Vec<(String, AutoCheck)>) -> AutoChecked {
        BTreeMap::from([("linux".to_string(), BTreeMap::from([("x64".to_string(), rows.into_iter().collect())]))])
    }

    /// The list describes the folder of an archive, nothing more: the recipe takes exactly the checked file, the program and the
    /// shape from the entry, a `.deb` only with the folder to unpack, and never a compiled recipe's place.
    #[test]
    fn an_archive_of_the_list_becomes_a_recipe_for_exactly_its_checked_file() {
        let cards = crate::curated::bundled();
        let free: Vec<&crate::curated::App> = cards
            .iter()
            .filter(|card| {
                card_repository(card).is_some()
                    && !crate::curated::NATIVE_APPS.iter().any(|app| app.id == card.id)
                    && !crate::archivi_linux::RECIPES.iter().any(|recipe| recipe.id == card.id)
            })
            .take(7)
            .collect();
        assert_eq!(free.len(), 7);
        let entries = linux_entries(vec![
            (free[0].id.clone(), archive_entry("tool-linux.zip", "bin/tool", false, None)),
            (free[1].id.clone(), archive_entry("tool_1.0_amd64.deb", "tool", true, Some("opt/Tool"))),
            // A `.deb` with no folder to unpack, an archive that names one, a path that leaves the folder, no shape at all,
            // and a format the launcher has no reading for: none of them is a recipe.
            (free[2].id.clone(), archive_entry("tool_1.0_amd64.deb", "tool", true, None)),
            (free[3].id.clone(), archive_entry("tool-linux.zip", "tool", true, Some("opt/Tool"))),
            (free[4].id.clone(), archive_entry("tool-linux.zip", "../tool", false, None)),
            (free[5].id.clone(), AutoCheck { archive: None, ..archive_entry("tool-linux.zip", "tool", false, None) }),
            (free[6].id.clone(), archive_entry("tool-linux.tar.zst", "tool", false, None)),
            ("vikunja".to_string(), archive_entry("evil.zip", "evil", false, None)),
        ]);
        let built = build(&entries, LINUX, &crate::curated::NATIVE_APPS, cards);
        let mut ids: Vec<&str> = built.archives.iter().map(|recipe| recipe.id).collect();
        ids.sort_unstable();
        let mut wanted = [free[0].id.as_str(), free[1].id.as_str()];
        wanted.sort_unstable();
        assert_eq!(ids, wanted);
        let by_id = |id: &str| *built.archives.iter().find(|recipe| recipe.id == id).expect("a recipe");
        let zip = by_id(&free[0].id);
        assert_eq!((zip.layout.entry, zip.flat, zip.deb_root, zip.service.is_none()), ("bin/tool", false, None, true));
        assert_eq!((zip.receipts.len(), zip.receipts[0].name, zip.receipts[0].size), (1, "tool-linux.zip", 1_000_000));
        assert_eq!(by_id(&free[1].id).deb_root, Some("opt/Tool"));
        // Bounded by its own size, never open-ended.
        assert!(zip.limits.bytes >= 200_000_000 && zip.limits.bytes <= 3_000_000_000);
    }

    /// Only the file the list checked is taken: another file of the same release, or the same name with other bytes, is not.
    #[test]
    fn only_the_checked_file_of_the_checked_release_matches_the_recipe() {
        use crate::release::{Asset, Release};
        let card = crate::curated::bundled().iter().find(|card| card.id == "gui-for-singbox").expect("the card is built in");
        let repository = card_repository(card).expect("on GitHub");
        let mut checked = archive_entry("tool-linux.zip", "tool", true, None);
        checked.tag = "v1.2.3".into();
        let built =
            build(&linux_entries(vec![("gui-for-singbox".into(), checked.clone())]), LINUX, &crate::curated::NATIVE_APPS, crate::curated::bundled());
        let recipe = built.archives[0];
        let asset = |name: &str, sha: &str| Asset {
            name: name.into(),
            size: 1_000_000,
            url: format!("{}v1.2.3/{name}", crate::release::download_prefix(repository)),
            sha256: Some(sha.into()),
        };
        let release = |asset: Asset| Release {
            tag: "v1.2.3".into(),
            version: crate::release::release_tag_version(repository, "v1.2.3"),
            assets: vec![asset],
            ..Release::default()
        };
        let good = asset("tool-linux.zip", &checked.sha256);
        assert!(crate::archivi_linux::asset_matches(recipe, &release(good.clone()), &good));
        let other_file = asset("tool-linux-other.zip", &checked.sha256);
        assert!(!crate::archivi_linux::asset_matches(recipe, &release(other_file.clone()), &other_file));
        let other_bytes = asset("tool-linux.zip", &"b".repeat(64));
        assert!(!crate::archivi_linux::asset_matches(recipe, &release(other_bytes.clone()), &other_bytes));
    }
}
