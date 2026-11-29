//! The verified-apps list in use for this run (#10): the one built into the app, a saved copy, or
//! the signed file downloaded at start-up. Chosen once, before the window, and never changed after.
use artcraft_launcher_core::{
    Platform,
    shift_catalog::{Active, Catalog, CatalogInfo, Reject, Source},
};
use artcraft_launcher_native::{paths::Paths, shift_catalog};
use std::{collections::BTreeSet, sync::OnceLock};

#[cfg(all(feature = "catalog-test-endpoint", not(debug_assertions)))]
compile_error!("catalog-test-endpoint is for test builds only: it must not be enabled in a release build");

static ACTIVE: OnceLock<Active> = OnceLock::new();
static NONE: BTreeSet<String> = BTreeSet::new();

fn bundled() -> Catalog {
    Catalog::bundled(include_str!("../verified-platforms.json"), include_str!("../catalog-edition.json")).unwrap_or_else(|why| {
        eprintln!("Invalid embedded verified-apps list: {why}");
        Catalog { sequence: 0, date: "1970-01-01".into(), verified: Default::default(), body_sha256: String::new() }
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
    use artcraft_launcher_core::{curated, flathub};
    curated::NATIVE_APPS.iter().any(|app| app.id == id)
        || curated::apps().iter().any(|card| card.id == id && flathub::approved_catalog_identity(card))
}

/// The list built into the app, without looking at the network or at any saved copy.
fn bundled_only(reason: Option<Reject>) -> Active {
    let names = platform_names(Platform::current());
    let platform = names.as_ref().map(|(system, architecture)| (system.as_str(), architecture.as_str()));
    Active::new(&bundled(), Source::Bundled, reason, platform, shift_catalog::today(), has_recipe)
}

fn build(paths: &Paths) -> Active {
    let names = platform_names(Platform::current());
    let platform = names.as_ref().map(|(system, architecture)| (system.as_str(), architecture.as_str()));
    shift_catalog::load_at_startup(paths, &bundled(), platform, shift_catalog::today(), has_recipe)
}

/// Reads the list once, at start-up. A verification profile (isolated) never downloads from GitHub
/// and never touches the user's saved copy: it uses the list built into the app, so a proof gives
/// the same result on every machine. Only the test build, with both test variables set, may
/// download, from its loopback server and into the profile's own folder. Tests do not call this:
/// they see the list built into the app.
pub fn init(isolated: bool, root: &std::path::Path) {
    ACTIVE.get_or_init(|| {
        if isolated {
            #[cfg(feature = "catalog-test-endpoint")]
            if let Some(active) = test_endpoint(&Paths::under(root)) {
                return active;
            }
            let _ = root;
            return bundled_only(Some(Reject::IsolatedProfile));
        }
        match Paths::new() {
            Ok(paths) => build(&paths),
            Err(_) => bundled_only(Some(Reject::NoStorage)),
        }
    });
}

fn active() -> &'static Active {
    ACTIVE.get_or_init(|| bundled_only(None))
}

pub fn info() -> &'static CatalogInfo {
    &active().info
}

/// Verified app ids for this system and architecture.
pub fn verified(platform: Option<Platform>) -> &'static BTreeSet<String> {
    let Some((system, architecture)) = platform_names(platform) else { return &NONE };
    active().ids(&system, &architecture).unwrap_or(&NONE)
}

/// Test builds only: a loopback server and a public key from a file, to prove the whole path
/// (download, signature, fallback) on a real window. Both variables must be set, or nothing changes.
#[cfg(feature = "catalog-test-endpoint")]
fn test_endpoint(paths: &Paths) -> Option<Active> {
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
    let url = format!("{base}shift-catalog-v1.signed");
    let budget = shift_catalog::STARTUP_BUDGET;
    let fetch: shift_catalog::Fetch =
        Box::new(move || artcraft_launcher_native::http::Http::new()?.get_release_asset(&url, &base, MAX_BODY_BYTES + 129, budget));
    let names = platform_names(Platform::current());
    let platform = names.as_ref().map(|(system, architecture)| (system.as_str(), architecture.as_str()));
    let (catalog, source, reason) = shift_catalog::choose(&shift_catalog::cache_path(paths), &bundled(), key, Some(fetch), budget);
    Some(Active::new(&catalog, source, reason, platform, shift_catalog::today(), has_recipe))
}

#[cfg(test)]
mod tests {
    use super::*;
    use artcraft_launcher_core::{Arch, Os};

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
    fn tests_see_the_embedded_list_and_never_the_network() {
        let linux = Some(Platform { os: Os::Linux, arch: Arch::X64 });
        assert!(verified(linux).contains("photocraft"));
        assert!(verified(Some(Platform { os: Os::Linux, arch: Arch::Arm64 })).is_empty());
        assert_eq!(info().source, Source::Bundled);
        assert!(verified(None).is_empty());
    }
}
