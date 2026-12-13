//! Cards from the signed file, installed once before the first read of `curated::apps()` (#81).
//! Its own binary: the set is process-wide, so this runs apart from the unit tests that read the built-in one.
use artcraft_launcher_core::automation::{Operation, Request};
use artcraft_launcher_core::curated;
use artcraft_launcher_core::shift_cards::{Context, is_github_repository, merge};
use serde_json::{Value, json};

fn new_card() -> Value {
    json!({
        "id": "prova-nuova", "name": "Prova Nuova", "author": "Chi Scrive", "level": "base", "category": "voce", "delivery": "desktop",
        "alternatives": ["Qualcosa"], "license": "MIT", "description": {"it": "Una scheda di prova.", "en": "A test card."},
        "repo": "https://github.com/prova-org/prova-nuova", "website": "https://prova-nuova.example.org/",
        "logo": "https://raw.githubusercontent.com/prova-org/prova-nuova/main/logo.png", "screenshots": [],
        "license_url": "https://github.com/prova-org/prova-nuova", "media_source": null, "agent": []
    })
}

#[test]
fn the_cards_of_the_file_join_the_one_set_and_cannot_be_installed() {
    let mut changed = curated::bundled_values().into_iter().find(|card| card["id"] == "handy").expect("handy");
    changed["description"]["it"] = json!("Testo cambiato dal file.");
    let merged = merge(&curated::bundled_values(), &[changed, new_card()], &Context::runtime(None));
    assert_eq!((merged.changed.len(), merged.new.len(), merged.discarded.len()), (1, 1, 0));
    let built_in = curated::bundled().len();

    assert!(curated::install_remote(merged.changed, merged.new), "installed before the first read");
    assert!(!curated::install_remote(vec![], vec![]), "a second install is refused: the set does not change during a run");

    let apps = curated::apps();
    assert_eq!(apps.len(), built_in + 1);
    assert_eq!(apps.last().map(|app| (app.id.as_str(), app.remote)), Some(("prova-nuova", true)), "new cards go last");
    assert_eq!(apps.iter().find(|app| app.id == "handy").map(|app| app.description.it.as_str()), Some("Testo cambiato dal file."));
    assert_eq!(curated::bundled().len(), built_in, "what decides an installation never sees the card from the file");
    assert!(curated::bundled().iter().all(|app| !app.remote));

    let snapshot = curated::snapshot_values();
    assert_eq!(snapshot.len(), built_in + 1);
    assert_eq!(snapshot.last().map(|card| card["remote"] == json!(true)), Some(true));

    for id in ["prova-nuova", "materialcraft"] {
        let request = Request { id: "r1".into(), operation: Operation::Install, apps: vec![id.into()] };
        assert!(request.validate().is_err(), "{id} must not pass the install check");
    }
    let known = Request { id: "r2".into(), operation: Operation::Install, apps: vec!["photocraft".into()] };
    assert!(known.validate().is_ok(), "the built-in recipes still do");
}

/// The tests' example app (#172) is compiled only for tests: this binary is built like a shipped one
/// unless `test-support` is on (a `cargo test --workspace` turns it on for every crate), and then
/// `by_id` must not find it. Run on its own with `cargo test -p artcraft-launcher-core`.
#[cfg(not(feature = "test-support"))]
#[test]
fn without_the_test_feature_the_example_app_is_nowhere() {
    assert!(artcraft_launcher_core::CraftApp::by_id("examplecraft").is_none());
    assert!(artcraft_launcher_core::catalog::SUITE.iter().all(|app| app.id != "examplecraft"));
    assert!(artcraft_launcher_core::hosted_catalog::apps().iter().all(|app| app.id != "examplecraft"));
}

#[test]
fn repository_links_are_only_https_github_roots() {
    assert!(is_github_repository("https://github.com/prova-org/prova-nuova"));
    for other in [
        "http://github.com/prova-org/prova-nuova",
        "https://example.org/prova-org/prova-nuova",
        "https://github.com/prova-org/prova-nuova/releases",
        "https://github.com/prova-org/..",
        "https://github.com/prova-org/prova-nuova#readme",
    ] {
        assert!(!is_github_repository(other), "{other}");
    }
}
