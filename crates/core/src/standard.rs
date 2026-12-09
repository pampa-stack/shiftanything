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
use crate::auto_check::{AutoCheck, AutoChecked};
use crate::catalog::AppKind;
use crate::mac_consent::Recipe;
use crate::platform::{Arch, Os, PackageKind, Platform};

struct Standard {
    /// The compiled recipes, then the ones made from the list.
    apps: Vec<CraftApp>,
    /// The recipes whose macOS identity comes from the list.
    mac: Vec<Completed>,
    /// The recipes that ask the person first, read from the list.
    consent: Vec<&'static Recipe>,
}

struct Completed {
    id: &'static str,
    kind: PackageKind,
    minimum: Option<(u16, u16)>,
}

static RUN: OnceLock<Standard> = OnceLock::new();

/// The launcher's rules a macOS entry can ask for. Any other offers nothing.
const CONSENT_RULES: [&str; 2] = ["apri_senza_firma_con_consenso", "licenza_dmg_con_consenso"];

/// The bundle id and name of an entry whose rule this version has: a disk image or a zip, and an
/// identity that names one app (Electron's default id is the same in every app that kept it).
fn consent_bundle(entry: &AutoCheck) -> Option<(&str, &str)> {
    if !entry.rule.as_deref().is_some_and(|rule| CONSENT_RULES.contains(&rule)) || !matches!(entry.kind, PackageKind::Dmg | PackageKind::MacZip) {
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
    let mut standard = Standard { apps: compiled.to_vec(), mac: Vec::new(), consent: Vec::new() };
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
        if platform.os == Os::MacOs && entry.rule.is_some() {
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
        match found.and_then(|at| standard.apps.get_mut(at)) {
            Some(slot) => *slot = app,
            None => standard.apps.push(app),
        }
    }
    standard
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
    match (platform.os, platform.arch) {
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
            sample: false,
            mac,
            rule: rule.map(str::to_string),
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
}
