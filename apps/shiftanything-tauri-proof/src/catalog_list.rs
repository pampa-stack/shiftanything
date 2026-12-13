//! The verified-apps list and the cards in use for this run (#10, #81): the ones built into the app, a saved
//! copy, or the signed file downloaded at start-up. Chosen once, before the window, and never changed after.
use artcraft_launcher_core::{
    Platform,
    auto_check::NotOffered,
    curated,
    shift_cards::{self, Context, Merged},
    shift_catalog::{Active, Catalog, CatalogInfo, Format, Reject, Source},
    verified_versions::{self, Proof},
};
use artcraft_launcher_native::{paths::Paths, shift_catalog};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Mutex, OnceLock},
};

#[cfg(all(feature = "catalog-test-endpoint", not(debug_assertions)))]
compile_error!("catalog-test-endpoint is for test builds only: it must not be enabled in a release build");

static ACTIVE: OnceLock<Active> = OnceLock::new();
static OFFERED: OnceLock<std::collections::BTreeMap<(String, String), BTreeSet<String>>> = OnceLock::new();
/// What the page draws from the file (#81): `{new: [card…], patches: [{id, …}…]}`, as JSON.
static PAGE: OnceLock<String> = OnceLock::new();
static NONE: BTreeSet<String> = BTreeSet::new();
const NO_CARDS: &str = r#"{"new":[],"patches":[]}"#;

/// The list built into the app, as the v2 file sees it: the same verified apps, the v2 edition's sequence and no known bytes.
fn bundled() -> Catalog {
    Catalog::bundled_v2_with(
        include_str!("../verified-platforms.json"),
        include_str!("../catalog-edition.json"),
        Some(include_str!("../auto-checked-platforms.json")),
        shift_catalog::today(),
    )
    .unwrap_or_else(|why| {
        eprintln!("Invalid embedded verified-apps list: {why}");
        Catalog {
            sequence: 0,
            date: "1970-01-01".into(),
            verified: Default::default(),
            body_sha256: String::new(),
            cards: Vec::new(),
            auto_checked: Default::default(),
        }
    })
}

fn platform_names(platform: Option<Platform>) -> Option<(String, String)> {
    platform.map(|p| (p.os.label().to_ascii_lowercase(), p.arch.label().to_ascii_lowercase()))
}

/// Only an id with a recipe compiled into this version can be listed as installable: a native
/// recipe, or an approved Flathub identity for its card. This is a filter on what a signed file can
/// name, not the install gate: every install request is still checked by
/// `automation::Request::validate` (which also pins the repository), then by asset, checksum and
/// publisher checks. (A stricter copy of `validate` here would drop `invoke-community`, whose
/// recipe downloads from `invoke-ai/launcher` while its card points at `invoke-ai/InvokeAI`.)
fn has_recipe(id: &str) -> bool {
    use artcraft_launcher_core::flathub;
    // Only the cards built into this version: a card from the signed file never has a recipe.
    curated::NATIVE_APPS.iter().any(|app| app.id == id)
        || curated::bundled()
            .iter()
            .any(|card| card.id == id && (flathub::approved_catalog_identity(card) || flathub::catalog_flatpak_id(card).is_some()))
}

/// The list built into the app, without looking at the network or at any saved copy.
fn bundled_only(reason: Option<Reject>) -> (Active, Merged) {
    let names = platform_names(Platform::current());
    let platform = names.as_ref().map(|(system, architecture)| (system.as_str(), architecture.as_str()));
    (Active::new(&bundled(), Source::Bundled, reason, platform, shift_catalog::today(), has_recipe), Merged::default())
}

/// The cards of the chosen file, read against the cards built into this version and installed before anything reads
/// them. Only a file newer than the built-in edition brings cards; an older or equal one only its verified list.
fn brings_cards(catalog: &Catalog, built_in: &Catalog) -> bool {
    !catalog.cards.is_empty() && catalog.sequence > built_in.sequence
}

fn cards_of(catalog: &Catalog, built_in: &Catalog) -> (Merged, bool) {
    if !brings_cards(catalog, built_in) {
        return (Merged::default(), false);
    }
    let merged = shift_cards::merge(&curated::bundled_values(), &catalog.cards, &Context::runtime(shift_catalog::today()));
    for card in &merged.discarded {
        eprintln!("card {} of the signed file not used: {} ({})", card.id, card.code, card.field);
    }
    let applied = curated::install_remote(merged.changed.clone(), merged.new.clone());
    (merged, applied)
}

fn finish(active: Active, catalog: &Catalog) -> (Active, Merged) {
    let (merged, applied) = cards_of(catalog, &bundled());
    (active.with_cards(merged.info(applied)), if applied { merged } else { Merged::default() })
}

fn build(paths: &Paths) -> (Active, Merged) {
    let names = platform_names(Platform::current());
    let platform = names.as_ref().map(|(system, architecture)| (system.as_str(), architecture.as_str()));
    let (active, catalog) = shift_catalog::load_at_startup(Format::V2, paths, &bundled(), platform, shift_catalog::today(), has_recipe);
    finish(active, &catalog)
}

/// Reads the list once, at start-up. A verification profile (isolated) never downloads from GitHub
/// and never touches the user's saved copy: it uses the list built into the app, so a proof gives
/// the same result on every machine. Only the test build, with both test variables set, may
/// download, from its loopback server and into the profile's own folder. Tests do not call this:
/// they see the list built into the app.
pub fn init(isolated: bool, root: &std::path::Path) {
    ACTIVE.get_or_init(|| {
        let (active, merged) = chosen(isolated, root);
        // The automatic checks of this run (#208): chosen once, before anything asks for a package.
        use_checks(&active);
        let page = serde_json::json!({"new": merged.new, "patches": merged.patches});
        let _ = PAGE.set(serde_json::to_string(&page).unwrap_or_else(|_| NO_CARDS.into()));
        active
    });
}

/// The recipes the list describes, then its checks (#208): the expired ones too, which offer nothing
/// but keep an installed copy from an unchecked update.
fn use_checks(active: &Active) {
    if let Some(platform) = Platform::current() {
        artcraft_launcher_core::standard::activate(&active.recipes, platform);
    }
    let _ = artcraft_launcher_core::auto_check::install(active.recipes.clone());
}

fn chosen(isolated: bool, root: &std::path::Path) -> (Active, Merged) {
    if isolated {
        #[cfg(feature = "catalog-test-endpoint")]
        if let Some(found) = test_endpoint(&Paths::under(root)) {
            return found;
        }
        let _ = root;
        return bundled_only(Some(Reject::IsolatedProfile));
    }
    match Paths::new() {
        Ok(paths) => build(&paths),
        Err(_) => bundled_only(Some(Reject::NoStorage)),
    }
}

fn active() -> &'static Active {
    ACTIVE.get_or_init(|| {
        let (active, _) = bundled_only(None);
        // Same first choice as `init`: the run's automatic checks stand from the first read.
        use_checks(&active);
        active
    })
}

/// The script the window runs before the page's own: what the page draws from the signed file (#81).
pub fn page_script() -> String {
    format!("window.__shiftCards={};", PAGE.get().map_or(NO_CARDS, String::as_str))
}

pub fn info() -> &'static CatalogInfo {
    &active().info
}

/// Verified app ids for this system and architecture.
pub fn verified(platform: Option<Platform>) -> &'static BTreeSet<String> {
    let Some((system, architecture)) = platform_names(platform) else { return &NONE };
    active().ids(&system, &architecture).unwrap_or(&NONE)
}

/// What each verified app of this system proves against the version its card shows now (#385).
/// Computed once, after the cards of this run are chosen (`init`).
pub fn proofs(platform: Option<Platform>) -> &'static BTreeMap<String, Proof> {
    static EMPTY: BTreeMap<String, Proof> = BTreeMap::new();
    static PROOFS: OnceLock<BTreeMap<(String, String), BTreeMap<String, Proof>>> = OnceLock::new();
    let Some(key) = platform_names(platform) else { return &EMPTY };
    let all = PROOFS.get_or_init(|| {
        let current = |id: &str| {
            curated::apps().iter().find(|card| card.id == id).and_then(|card| card.release.as_ref()).map(|release| release.version.clone())
        };
        let mut map = BTreeMap::new();
        for (system, architectures) in &active().verified {
            for (architecture, ids) in architectures {
                map.insert(
                    (system.clone(), architecture.clone()),
                    verified_versions::proofs(verified_versions::bundled(), system, architecture, ids, current),
                );
            }
        }
        map
    });
    all.get(&key).unwrap_or(&EMPTY)
}

/// The apps offered «Installa» for every system of the list, from the same `Active::offered_ids` the status bar counts
/// (#468). Apple Silicon is always a key: its consent recipes (`mac_consent`) are offered even when the list names no
/// macOS at all, and the bar counts them (#477).
fn offered_map(active: &Active) -> std::collections::BTreeMap<(String, String), BTreeSet<String>> {
    let mut keys: BTreeSet<(String, String)> = BTreeSet::from([("macos".to_owned(), "arm64".to_owned()), ("linux".to_owned(), "x64".to_owned())]);
    for (system, architectures) in &active.verified {
        keys.extend(architectures.keys().map(|architecture| (system.clone(), architecture.clone())));
    }
    for (system, architectures) in &active.auto {
        keys.extend(architectures.keys().map(|architecture| (system.clone(), architecture.clone())));
    }
    keys.into_iter().map(|(system, architecture)| ((system.clone(), architecture.clone()), active.offered_ids(&system, &architecture))).collect()
}

/// App ids offered «Installa» on this system (#208): proven, or passed the
/// automatic check. Internal only: the page shows the same button for both.
pub fn offered(platform: Option<Platform>) -> &'static BTreeSet<String> {
    let Some((system, architecture)) = platform_names(platform) else { return &NONE };
    let offered = OFFERED.get_or_init(|| offered_map(active()));
    offered.get(&(system, architecture)).unwrap_or(&NONE)
}

/// Why each card has no «Installa» on this system, as a code the page turns into a sentence. Only the signed list
/// speaks here: a card that is proven, or has a fresh installable check or a compiled consent recipe, has no entry;
/// for those only today's release can stand in the way, and the page says so itself. Computed once per system.
pub fn reasons(platform: Option<Platform>) -> &'static BTreeMap<String, NotOffered> {
    type Reasons = BTreeMap<String, NotOffered>;
    static EMPTY: Reasons = BTreeMap::new();
    static CACHE: Mutex<BTreeMap<(String, String), &'static Reasons>> = Mutex::new(BTreeMap::new());
    let (Some(key), Some(platform)) = (platform_names(platform), platform) else { return &EMPTY };
    let mut cache = CACHE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    cache.entry(key).or_insert_with(|| {
        let proven = verified(Some(platform));
        let consent: BTreeSet<&str> = artcraft_launcher_core::mac_consent::offered(platform).collect();
        let found = curated::apps()
            .iter()
            .filter(|card| {
                !proven.contains(&card.id)
                    && !consent.contains(card.id.as_str())
                    && !(artcraft_launcher_core::snap::supported(platform) && artcraft_launcher_core::snap::approved(card))
            })
            .filter_map(|card| {
                artcraft_launcher_core::auto_check::not_offered(&active().recipes, &card.id, platform).map(|why| (card.id.clone(), why))
            })
            .collect();
        Box::leak(Box::new(found))
    })
}

/// Test builds only: a loopback server and a public key from a file, to prove the whole path
/// (download, signature, fallback) on a real window. Both variables must be set, or nothing changes.
#[cfg(feature = "catalog-test-endpoint")]
fn test_endpoint(paths: &Paths) -> Option<(Active, Merged)> {
    use artcraft_launcher_core::shift_catalog::{MAX_BODY_BYTES, key_from_pem};
    let base = std::env::var("SHIFT_CATALOG_TEST_BASE").ok()?;
    let key_file = std::env::var_os("SHIFT_CATALOG_TEST_PUBLIC_KEY_FILE")?;
    if !artcraft_launcher_native::http::is_loopback(&base) || !base.ends_with('/') {
        eprintln!("SHIFT_CATALOG_TEST_BASE must be a loopback http:// address ending in /");
        return None;
    }
    let key = std::fs::read_to_string(key_file)
        .map_err(|_| artcraft_launcher_core::shift_catalog::Reject::KeyNotConfigured)
        .and_then(|pem| key_from_pem(&pem));
    let url = format!("{base}{}", Format::V2.file_name());
    let budget = shift_catalog::STARTUP_BUDGET;
    let fetch: shift_catalog::Fetch = Box::new(move || {
        artcraft_launcher_native::http::Http::new()?.get_release_asset(&url, &base, MAX_BODY_BYTES + 129, shift_catalog::DOWNLOAD_BUDGET)
    });
    let names = platform_names(Platform::current());
    let platform = names.as_ref().map(|(system, architecture)| (system.as_str(), architecture.as_str()));
    let (catalog, source, reason) = shift_catalog::choose_as(
        Format::V2,
        &shift_catalog::cache_path_for(paths, Format::V2),
        &bundled(),
        key,
        Some(fetch),
        budget,
        shift_catalog::today(),
    );
    Some(finish(Active::new(&catalog, source, reason, platform, shift_catalog::today(), has_recipe), &catalog))
}

#[cfg(test)]
mod tests {
    use super::*;
    use artcraft_launcher_core::{Arch, Os};

    /// The signed list's own words reach the page: a card whose check found a system installer says so, and no
    /// proven card, nor one the system has no check for, is given a reason it does not have.
    #[test]
    fn a_card_without_installa_gets_the_reason_of_its_check_and_a_proven_one_none() {
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let found = reasons(Some(mac));
        assert!(found.values().any(|why| *why == NotOffered::InstallerPkg), "the list has Mac apps whose package is a .pkg");
        assert!(found.values().any(|why| *why == NotOffered::Unchecked), "most cards have no check at all");
        for id in verified(Some(mac)) {
            assert!(!found.contains_key(id), "{id} is proven here: no reason to show");
        }
        let linux_arm = Platform { os: Os::Linux, arch: Arch::Arm64 };
        assert!(reasons(Some(linux_arm)).values().all(|why| *why == NotOffered::System), "no check runs on this system");
        assert!(reasons(None).is_empty());
    }

    #[test]
    fn the_list_built_into_the_app_is_valid_and_every_listed_app_has_a_recipe() {
        let catalog = bundled();
        assert!(catalog.sequence >= 1 && !catalog.verified.is_empty(), "the embedded list or its edition is unreadable");
        for (system, architectures) in &catalog.verified {
            for (architecture, ids) in architectures {
                for id in ids {
                    assert!(has_recipe(id), "{id} is verified for {system}/{architecture} but this version has no recipe for it");
                }
            }
        }
    }

    #[test]
    fn every_verified_app_has_a_proof_that_follows_the_version_of_its_card() {
        use artcraft_launcher_core::verified_versions::{State, same_version};
        for platform in [
            Platform { os: Os::Linux, arch: Arch::X64 },
            Platform { os: Os::MacOs, arch: Arch::Arm64 },
            Platform { os: Os::Windows, arch: Arch::X64 },
        ] {
            let (system, architecture) = platform_names(Some(platform)).unwrap();
            let listed = proofs(Some(platform));
            assert_eq!(
                listed.keys().collect::<BTreeSet<_>>(),
                verified(Some(platform)).iter().collect::<BTreeSet<_>>(),
                "{system}: one proof per verified app"
            );
            for (id, proof) in listed {
                let proven = verified_versions::bundled()[&system][&architecture].get(id).map(String::as_str);
                let card =
                    curated::apps().iter().find(|card| &card.id == id).and_then(|card| card.release.as_ref()).map(|release| release.version.as_str());
                match proof.state {
                    State::Current => {
                        assert!(same_version(proven.unwrap(), card.unwrap()), "{id}: current but proven on {proven:?} and the card shows {card:?}");
                    }
                    State::Earlier => {
                        assert!(!same_version(proven.unwrap(), card.unwrap()) && proof.proven.as_deref() == proven, "{id}");
                    }
                    State::Unknown => assert!(proof.proven.is_none() && (proven == Some(verified_versions::UNKNOWN) || card.is_none()), "{id}"),
                }
            }
            assert!(!listed.is_empty(), "{system}: no verified app");
        }
    }

    #[test]
    fn the_built_in_v2_edition_is_a_day_sequence_and_only_a_newer_file_brings_cards() {
        let built_in = bundled();
        assert_eq!(built_in.sequence / 100, built_in.date.replace('-', "").parse::<u64>().unwrap_or(0), "{} {}", built_in.sequence, built_in.date);
        assert!(built_in.cards.is_empty() && built_in.baseline().body_sha256.is_none());
        let file = |sequence: u64| Catalog { sequence, cards: vec![serde_json::json!({"id": "x"})], ..built_in.clone() };
        assert!(brings_cards(&file(built_in.sequence + 1), &built_in));
        assert!(!brings_cards(&file(built_in.sequence), &built_in), "the same edition: its cards are the ones built in");
        assert!(!brings_cards(&Catalog { cards: vec![], ..file(built_in.sequence + 1) }, &built_in));
    }

    #[test]
    fn a_checked_flatpak_can_be_offered_for_a_gitlab_card() {
        let catalog = bundled();
        let platform = ("linux", "x64");
        let checked = &catalog.auto_checked[platform.0][platform.1]["firmware"];
        let day = checked.date.parse().unwrap();
        let active = Active::new(&catalog, Source::Bundled, None, Some(platform), Some(day), has_recipe);
        assert!(active.offered_ids(platform.0, platform.1).contains("firmware"));
    }

    #[test]
    fn a_card_from_the_file_has_no_recipe_even_with_a_recipe_id_or_a_flathub_identity() {
        assert!(!has_recipe("prova-scheda-nuova"));
        assert!(has_recipe("photocraft"));
        let remote: artcraft_launcher_core::curated::App = serde_json::from_value(serde_json::json!({
            "id": "kopia", "name": "Kopia", "author": "x", "level": "base", "delivery": "desktop", "category": "backup",
            "description": {"it": "a", "en": "b"}, "alternatives": [], "license": "MIT", "repo": "https://github.com/kopia/kopia",
            "website": "https://kopia.io/", "logo": "https://raw.githubusercontent.com/kopia/kopia/main/l.png", "screenshots": [],
            "license_url": "https://github.com/kopia/kopia", "media_source": null, "agent": [], "remote": true
        }))
        .unwrap();
        assert!(!artcraft_launcher_core::flathub::approved_catalog_identity(&remote));
    }

    /// #474: what the app offers «Installa» per system, written to the file `SHIFT_WRITE_COUNTS` names (the Python test
    /// `test_i_conti_di_python_sono_quelli_dell_app` runs this and compares it with `controllo_automatico.py counts`).
    /// Without the variable it only checks that every proven app of the list is offered.
    #[test]
    fn counts_for_the_python_check() {
        let catalog = bundled();
        let mut counts = serde_json::Map::new();
        for (system, architecture) in
            [("macos", "arm64"), ("macos", "x64"), ("linux", "x64"), ("linux", "arm64"), ("windows", "x64"), ("freebsd", "x64")]
        {
            let active = Active::new(&catalog, Source::Bundled, None, Some((system, architecture)), shift_catalog::today(), has_recipe);
            let offered = active.offered_ids(system, architecture);
            assert!(active.ids(system, architecture).is_none_or(|proven| proven.is_subset(&offered)), "{system}/{architecture}");
            counts.insert(format!("{system}/{architecture}"), offered.len().into());
        }
        if let Some(path) = std::env::var_os("SHIFT_WRITE_COUNTS") {
            std::fs::write(path, serde_json::Value::Object(counts).to_string()).unwrap();
        }
    }

    /// #468: the number in the status bar is the number of apps offered «Installa», one source for both,
    /// for every system the list names.
    #[test]
    fn the_status_bar_counts_the_apps_offered_install() {
        for platform in [
            Platform { os: Os::Linux, arch: Arch::X64 },
            Platform { os: Os::MacOs, arch: Arch::Arm64 },
            Platform { os: Os::Windows, arch: Arch::X64 },
        ] {
            let (system, architecture) = platform_names(Some(platform)).unwrap();
            let active = Active::new(&bundled(), Source::Bundled, None, Some((&system, &architecture)), shift_catalog::today(), has_recipe);
            let offered = active.offered_ids(&system, &architecture);
            eprintln!("{system}/{architecture}: {} offered, {} proven", offered.len(), verified_count(&active, &system, &architecture));
            assert_eq!(active.info.platform_count, Some(offered.len()), "{system}");
            assert!(offered.len() >= verified_count(&active, &system, &architecture), "{system}: every proven app is offered");
        }
        let host = Platform::current();
        assert_eq!(info().platform_count, host.map(|platform| offered(Some(platform)).len()), "the bar and the button list are one set");
    }

    fn verified_count(active: &Active, system: &str, architecture: &str) -> usize {
        active.ids(system, architecture).map_or(0, BTreeSet::len)
    }

    /// #477: a list that names no macOS still has the consent recipes offered «Installa» on Apple Silicon, and the
    /// bar counts them: the button's list must hold the same apps.
    #[test]
    fn a_list_without_macos_still_offers_the_consent_apps_to_button_and_bar() {
        let mut catalog = bundled();
        catalog.verified.remove("macos");
        catalog.auto_checked.remove("macos");
        let active = Active::new(&catalog, Source::Bundled, None, Some(("macos", "arm64")), shift_catalog::today(), has_recipe);
        let button = offered_map(&active).get(&("macos".to_owned(), "arm64".to_owned())).map(BTreeSet::len);
        assert!(active.info.platform_count.is_some_and(|count| count > 0), "the bar counts the consent apps");
        assert_eq!(button, active.info.platform_count, "the button's list is the bar's number");
    }

    #[test]
    fn tests_see_the_embedded_list_and_never_the_network() {
        let linux = Some(Platform { os: Os::Linux, arch: Arch::X64 });
        assert!(verified(linux).contains("photocraft"));
        assert!(verified(Some(Platform { os: Os::Linux, arch: Arch::Arm64 })).is_empty());
        assert_eq!(info().source, Source::Bundled);
        assert!(verified(None).is_empty());
    }
}
