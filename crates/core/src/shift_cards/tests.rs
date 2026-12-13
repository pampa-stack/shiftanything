use jiff::civil::date;
use serde_json::{Value, json};

use super::*;

fn embedded() -> Vec<Value> {
    crate::curated::bundled_values()
}

fn context() -> Context {
    Context::runtime(Some(date(2027, 6, 30)))
}

fn card(id: &str) -> Value {
    embedded().into_iter().find(|card| card["id"] == id).expect("a built-in card")
}

fn merged(remote: &[Value]) -> Merged {
    merge(&embedded(), remote, &context())
}

fn discarded(remote: Value) -> Vec<(String, &'static str, String)> {
    merged(&[remote]).discarded.into_iter().map(|d| (d.id, d.code, d.field)).collect()
}

fn fresh_card() -> Value {
    json!({
        "id": "prova-nuova", "name": "Prova Nuova", "author": "Chi Scrive", "level": "base", "category": "voce",
        "delivery": "desktop", "alternatives": ["Qualcosa"], "license": "MIT",
        "description": {"it": "Una scheda di prova.", "en": "A test card."},
        "repo": "https://github.com/prova-org/prova-nuova", "website": "https://prova-nuova.example.org/",
        "logo": "https://raw.githubusercontent.com/prova-org/prova-nuova/main/logo.png",
        "screenshots": ["https://raw.githubusercontent.com/prova-org/prova-nuova/main/shot.png"],
        "license_url": "https://github.com/prova-org/prova-nuova#license", "media_source": null,
        "agent": [], "review": {"method": "fonti_ufficiali", "date": "2026-11-28", "source": "https://github.com/prova-org/prova-nuova"},
        "release": {"version": "v1.0.0", "date": "2026-11-28", "source": "https://github.com/prova-org/prova-nuova/releases/tag/v1.0.0", "packages": []},
        "stars": {"count": 12, "date": "2026-11-28", "source": "https://github.com/prova-org/prova-nuova/stargazers"}
    })
}

#[test]
fn a_signed_repository_card_can_omit_artwork() {
    let mut remote = fresh_card();
    remote["delivery"] = json!("repo");
    remote["logo"] = json!("");
    remote["screenshots"] = json!([]);
    let result = merged(&[remote]);
    assert!(result.discarded.is_empty());
    assert_eq!(result.new[0]["delivery"], "repo");
}

fn with(mut base: Value, path: &str, value: Value) -> Value {
    let mut at = &mut base;
    let keys: Vec<&str> = path.split('.').collect();
    for key in &keys[..keys.len() - 1] {
        at = &mut at[*key];
    }
    at[keys[keys.len() - 1]] = value;
    base
}

#[test]
fn the_built_in_cards_sent_back_change_nothing() {
    let all = embedded();
    let newest = all
        .iter()
        .flat_map(|card| ["/release/date", "/stars/date", "/popularity/date"].into_iter().filter_map(|p| card.pointer(p).and_then(Value::as_str)))
        .filter_map(|text| text.parse::<jiff::civil::Date>().ok())
        .max();
    let result = merge(&all, &all, &Context::runtime(newest));
    assert_eq!((result.changed.len(), result.new.len(), result.discarded.len()), (0, 0, 0), "{:?}", result.discarded);
}

#[test]
fn an_editable_field_changes_and_only_that_field_goes_to_the_page() {
    let text = "Detta in locale, ora anche con testo nuovo.";
    let result = merged(&[with(card("handy"), "description.it", json!(text))]);
    assert_eq!(result.discarded, vec![]);
    assert_eq!(result.changed[0]["description"]["it"], text);
    assert_eq!(result.changed[0]["description"]["en"], card("handy")["description"]["en"]);
    // The patch holds the id, the changed group and the text the page searches in; nothing else.
    assert_eq!(result.patches[0].as_object().map(|patch| patch.len()), Some(3), "{}", result.patches[0]);
    assert!(result.patches[0]["search"].as_str().is_some_and(|search| search.starts_with("Handy CJ Pais") && search.contains(text)));
    assert_eq!(result.patches[0]["description"]["it"], text);
    // What is not editable is the built-in value, untouched.
    assert_eq!(result.changed[0]["website"], card("handy")["website"]);
}

#[test]
fn a_changed_identity_field_drops_the_card_and_says_which() {
    for (field, value) in [
        ("id", json!("handy2")),
        ("name", json!("Handy Pro")),
        ("repo", json!("https://github.com/someone-else/Handy")),
        ("distribution", json!([{"platform": "macos", "manager": "homebrew", "id": "evil", "source": "https://formulae.brew.sh/cask/evil"}])),
        ("delivery", json!("web")),
    ] {
        let found = discarded(with(card("handy"), field, value));
        let expected_id = if field == "id" { "handy2" } else { "handy" };
        // A changed id is a card the app does not have: it is judged as a new card and fails there.
        if field == "id" {
            assert_eq!(found.first().map(|d| d.0.as_str()), Some(expected_id), "{field}: {found:?}");
        } else {
            assert_eq!(found, vec![("handy".to_string(), "locked_field", field.to_string())], "{field}");
        }
    }
}

#[test]
fn other_locked_fields_are_ignored_not_applied() {
    let mut changed = card("handy");
    for (key, value) in
        [("website", json!("https://evil.example.org/")), ("logo", json!("https://evil.example.org/x.png")), ("author", json!("Someone"))]
    {
        changed[key] = value;
    }
    changed["agent"] = json!([]);
    let result = merged(&[changed]);
    assert_eq!((result.changed.len(), result.discarded.len()), (0, 0));
}

#[test]
fn a_field_the_built_in_card_does_not_have_cannot_be_added() {
    assert_eq!(card("handy")["popularity"], Value::Null);
    let popularity = json!({"kind": "flathub_installs", "count": 5, "date": "2026-11-28", "source": "https://evil.example.org/", "page": "https://evil.example.org/"});
    let result = merged(&[with(card("handy"), "popularity", popularity)]);
    assert_eq!((result.changed.len(), result.discarded.len()), (0, 0));
    let result = merged(&[with(card("handy"), "stars", json!({"count": 1, "date": "2026-11-28", "source": "https://evil.example.org/"}))]);
    assert_eq!(result.changed[0]["stars"]["source"], card("handy")["stars"]["source"], "the source of the stars stays as built in");
}

#[test]
fn a_dated_figure_older_than_the_built_in_one_does_not_replace_it() {
    let old = with(with(card("handy"), "stars.count", json!(5)), "stars.date", json!("2020-01-01"));
    assert_eq!(merged(&[old]).changed.len(), 0);
    let newer = with(with(card("handy"), "stars.count", json!(5)), "stars.date", json!("2027-06-30"));
    assert_eq!(merged(&[newer]).changed[0]["stars"]["count"], 5, "the date decides, a lower count still applies");
}

#[test]
fn a_figure_dated_after_tomorrow_or_too_large_drops_the_card() {
    assert_eq!(discarded(with(card("handy"), "stars.date", json!("2027-07-05")))[0].1, "bad_number");
    assert_eq!(discarded(with(card("handy"), "stars.count", json!(10_000_000_001u64)))[0].1, "bad_number");
    assert_eq!(discarded(with(card("handy"), "release.date", json!("not a date")))[0].1, "bad_value");
    assert_eq!(merged(&[with(card("handy"), "stars.date", json!("2027-07-01"))]).discarded, vec![], "tomorrow is allowed");
}

#[test]
fn a_release_page_moves_only_inside_the_cards_own_repository_and_never_to_a_download() {
    let repo = "https://github.com/cjpais/Handy";
    for good in
        [format!("{repo}/releases/tag/v0.11.0"), format!("{repo}/releases"), "https://github.com/CJPais/handy/releases/tag/v0.11.0".to_string()]
    {
        let result = merged(&[with(card("handy"), "release.source", json!(good))]);
        assert_eq!((result.discarded.len(), result.changed.len()), (0, 1), "{good}");
    }
    for bad in [
        format!("{repo}/releases/download/v0.11.0/Handy.dmg"),
        format!("{repo}/../../evil/x"),
        format!("{repo}/%2e%2e/%2e%2e/evil"),
        format!("{repo}/releases/tag/%2e%2e"),
        format!("{repo}/releases/tag/v1/../x"),
        "https://github.com/cjpais/Handy-evil/releases".to_string(),
        "https://github.com/evil/Handy/releases".to_string(),
        "https://evil.example.org/releases".to_string(),
        "http://github.com/cjpais/Handy/releases".to_string(),
        format!("{repo}/releases?x=1"),
    ] {
        assert_eq!(discarded(with(card("handy"), "release.source", json!(bad.clone())))[0].1, "bad_link", "{bad}");
    }
}

#[test]
fn the_text_of_an_editable_field_is_checked() {
    let long = "x".repeat(401);
    for bad in [long.as_str(), "", "a\u{0}b", "line\u{202E}reversed", "zero\u{200B}width", " padded", "padded "] {
        assert_eq!(discarded(with(card("handy"), "description.en", json!(bad)))[0].1, "bad_text", "{bad:?}");
    }
    assert_eq!(discarded(with(card("handy"), "alternatives", json!(["a", "a"])))[0].1, "bad_text");
    assert_eq!(discarded(with(card("handy"), "alternatives", json!(["1", "2", "3", "4", "5", "6", "7"])))[0].1, "bad_text");
    // Markup is text here: it is kept as written and the page writes it as text.
    let markup = "<img src=x onerror=alert(1)> & \"quotes\"";
    assert_eq!(merged(&[with(card("handy"), "description.en", json!(markup))]).changed[0]["description"]["en"], markup);
}

#[test]
fn a_new_card_is_read_marked_remote_and_listed_after_the_built_in_ones() {
    let result = merged(&[fresh_card()]);
    assert_eq!(result.discarded, vec![]);
    assert_eq!(result.new.len(), 1);
    assert_eq!(result.new[0]["remote"], true);
    let app: crate::curated::App = serde_json::from_value(result.new[0].clone()).expect("a card the app can read");
    assert!(app.remote && app.id == "prova-nuova");
    assert!(!crate::flathub::approved_catalog_identity(&app), "a remote card has no Flathub identity");
}

#[test]
fn a_source_only_card_keeps_its_delivery_after_remote_validation() {
    let card = with(with(fresh_card(), "delivery", json!("repo")), "logo", json!(""));
    let result = merged(&[card]);
    assert_eq!(result.discarded, vec![]);
    assert_eq!(result.new[0]["delivery"], "repo");
    assert_eq!(result.new[0]["logo"], "");
    assert_eq!(result.new[0]["remote"], true);
}

#[test]
fn a_new_card_cannot_take_the_id_of_a_recipe_or_a_name_or_repo_already_taken() {
    let context = context();
    let all = embedded();
    let on_cards: BTreeSet<String> = all.iter().filter_map(|card| card["id"].as_str().map(str::to_string)).collect();
    let loose: Vec<_> = context.reserved_ids.iter().filter(|id| !on_cards.contains(*id)).cloned().collect();
    assert!(loose.contains(&"materialcraft".to_string()), "the recipe without a card is the case to guard: {loose:?}");
    for id in &loose {
        let found = merge(&all, &[with(fresh_card(), "id", json!(id))], &context).discarded;
        assert_eq!(found.first().map(|d| d.code), Some(if new_id_ok(id) { "taken_id" } else { "bad_id" }), "{id}");
    }
    for (path, value, code) in [
        ("name", json!("handy"), "taken_name"),
        ("name", json!("H a n d y!"), "taken_name"),
        ("repo", json!("https://github.com/CJPAIS/handy"), "taken_repo"),
    ] {
        assert_eq!(discarded(with(fresh_card(), path, value))[0].1, code, "{path}");
    }
}

#[test]
fn ids_names_and_authors_with_odd_characters_are_refused() {
    for id in ["__proto__", "constructor", "Prova", "-prova", "a", "prova nuova", "prova.nuova", &"a".repeat(65)] {
        assert_eq!(discarded(with(fresh_card(), "id", json!(id)))[0].1, "bad_id", "{id:?}");
    }
    for (path, value) in [("name", "Hаndy 2"), ("name", "Prova\u{200B}Nuova"), ("name", "Prova\u{202E}"), ("author", "Автор"), ("name", "")] {
        assert_eq!(discarded(with(fresh_card(), path, json!(value)))[0].1, "bad_text", "{path} {value:?}");
    }
}

#[test]
fn every_link_of_a_new_card_must_stay_where_its_kind_allows() {
    let repo = "https://github.com/prova-org/prova-nuova";
    for (path, bad) in [
        ("website", "http://prova-nuova.example.org/"),
        ("website", "https://user@prova-nuova.example.org/"),
        ("website", "https://prova-nuova.example.org:8443/"),
        ("website", "https://127.0.0.1/"),
        ("website", "https://xn--prova-nuova.example.org/"),
        ("website", "https://example.org/a,b"),
        ("website", "https://example.org/a b"),
        ("website", "javascript:alert(1)"),
        ("website", "https://example.org/\\evil"),
        ("logo", "https://raw.githubusercontent.com/other/repo/main/logo.png"),
        ("logo", "https://prova-nuova.example.org/logo.png"),
        ("license_url", "https://prova-nuova.example.org/license"),
        ("releases", "https://prova-nuova.example.org/releases"),
        ("repo", "https://github.com/prova-org/prova-nuova/tree/main"),
        ("repo", "https://gitlab.com/prova-org/prova-nuova"),
        ("repo", "https://github.com/prova-org"),
        ("screenshots", "not a list"),
    ] {
        let found = discarded(with(fresh_card(), path, json!(bad)));
        assert_eq!(found.first().map(|d| d.1), Some("bad_link"), "{path} {bad}: {found:?}");
    }
    for path in ["release.source", "stars.source", "review.source"] {
        let found = discarded(with(fresh_card(), path, json!("https://prova-nuova.example.org/downloads")));
        assert!(!found.is_empty(), "{path} must not follow the website host: {found:?}");
    }
    // Other links on the card's own repo or the allowed hosts are fine.
    for (path, good) in [("logo", format!("{repo}/raw/main/logo.png")), ("license_url", "https://flathub.org/apps/org.example.App".to_string())] {
        assert_eq!(merged(&[with(fresh_card(), path, json!(good))]).discarded, vec![], "{path}");
    }
}

#[test]
fn a_new_card_cannot_be_a_web_app_or_use_a_made_up_category_and_unknown_keys_are_dropped() {
    assert_eq!(discarded(with(fresh_card(), "delivery", json!("web")))[0].1, "bad_value");
    assert_eq!(discarded(with(fresh_card(), "category", json!("inventata")))[0].1, "bad_value");
    let extra = with(with(fresh_card(), "functions", json!({"compare": []})), "review.surprise", json!("x"));
    let stored = &merged(&[extra]).new[0];
    assert!(stored.get("functions").is_none() && stored["review"].get("surprise").is_none(), "{stored}");
}

#[test]
fn two_cards_with_the_same_id_in_one_file_use_the_first() {
    let result = merged(&[fresh_card(), with(fresh_card(), "name", json!("Altro Nome"))]);
    assert_eq!((result.new.len(), result.discarded.len()), (1, 1));
}

#[test]
fn a_bad_card_does_not_stop_the_others() {
    let result =
        merged(&[with(fresh_card(), "id", json!("Bad")), with(card("handy"), "description.it", json!("Nuovo testo.")), Value::Null, json!(5)]);
    assert_eq!((result.new.len(), result.changed.len(), result.discarded.len()), (0, 1, 3));
}

#[test]
fn only_the_dated_hosts_pass_the_link_rules() {
    for good in ["https://github.com/a/b", "https://a.b-c.example.org/x_y~z?q=1&r=2#frag", "https://github.com/a/b%20c"] {
        assert!(link(good).is_some(), "{good}");
    }
    for bad in [
        "http://a.b/",
        "https://a/",
        "https://a.b:80/",
        "https://1.2.3.4/",
        "https://a.b/%2E%2e/x",
        "https://a.b/%zz",
        "https://a.b/%2F",
        "https://a.b/..",
        "https://a.b/x/./y",
        "https://-a.b/",
        "https://a..b/",
        "https://a.b/\n",
        "https://a.b/'x",
        "https://a.b/(x)",
        "https://u:p@a.b/",
        "https://a.b/;x",
    ] {
        assert!(link(bad).is_none(), "{bad}");
    }
    assert!(link(&format!("https://a.b/{}", "x".repeat(MAX_LINK_BYTES))).is_none());
}

#[test]
fn a_host_that_the_url_parser_would_read_as_an_ip_address_is_refused() {
    for bad in [
        "https://0xc0.168.1.0x1/",
        "https://0x7f.0.0.0x1/",
        "https://1.0x2/",
        "https://127.1/",
        "https://1.2.3.4/",
        "https://a.1/",
        "https://example.0x1/",
        "https://2130706433.1/",
    ] {
        assert!(link(bad).is_none(), "{bad}");
    }
    assert!(link("https://a1.example.org/").is_some() && link("https://sub.1example.org/").is_some());
}

#[test]
fn a_name_dressed_up_with_accents_look_alike_letters_or_digits_is_the_same_name() {
    for name in ["Hándy", "H4ndy".replace('4', "a").as_str(), "HANDY", "Hañdy", "Handÿ", "Hand\u{0079}"] {
        let found = discarded(with(fresh_card(), "name", json!(name)));
        assert_eq!(found.first().map(|d| d.1), Some("taken_name"), "{name}: {found:?}");
    }
    // Look-alikes of a built-in name: dotless i, slashed o, l with a stroke, zero for o, one or capital i for l.
    assert_eq!(name_key("Fırefox"), name_key("Firefox"));
    assert_eq!(name_key("L0calSend"), name_key("LocalSend"));
    assert_eq!(name_key("IocalSend"), name_key("LocalSend"));
    assert_eq!(name_key("Łocalsend"), name_key("Localsend"));
    assert_ne!(name_key("Handy"), name_key("Handy Pro"));
}

#[test]
fn a_card_cannot_pose_as_a_recipe_by_name_repository_or_the_launcher_id() {
    let context = context();
    let all = embedded();
    assert!(context.reserved_ids.contains(crate::catalog::LAUNCHER_ID));
    let found = merge(&all, &[with(fresh_card(), "id", json!(crate::catalog::LAUNCHER_ID))], &context).discarded;
    assert_eq!(found.first().map(|d| d.code), Some("taken_id"));
    let native = crate::curated::NATIVE_APPS.iter().find(|app| app.id == "materialcraft").expect("a recipe without a card");
    let found = discarded(with(fresh_card(), "name", json!(native.name)));
    assert_eq!(found.first().map(|d| d.1), Some("taken_name"), "{found:?}");
    let found = discarded(with(fresh_card(), "repo", json!(format!("https://github.com/{}", native.repo))));
    assert_eq!(found.first().map(|d| d.1), Some("taken_repo"), "{found:?}");
}

#[test]
fn a_figure_without_its_date_does_not_replace_one_that_has_it() {
    let mut no_date = card("handy");
    no_date["stars"] = json!({"count": 5});
    assert_eq!(merged(&[no_date]).changed.len(), 0);
    let mut release = card("handy");
    release["release"] = json!({"version": "v9", "source": card("handy")["release"]["source"]});
    assert_eq!(merged(&[release]).changed.len(), 0);
}

#[test]
fn a_discarded_card_never_repeats_an_id_that_is_not_well_formed() {
    let huge = "x".repeat(200_000);
    let result = merged(&[with(fresh_card(), "id", json!(huge)), json!({"id": "Bad Id!\n"}), json!({"name": "no id"})]);
    assert_eq!(result.discarded.len(), 3);
    assert!(result.discarded.iter().all(|d| d.id == "?"), "{:?}", result.discarded.iter().map(|d| d.id.len()).collect::<Vec<_>>());
    assert!(result.info(true).discarded.len() <= 20);
}

#[test]
fn the_other_fields_a_new_card_carries_are_checked_too() {
    for (path, bad) in [("review.date", "not a date"), ("review.date", "2099-01-01"), ("review.edition", "a\u{202E}b")] {
        assert_eq!(discarded(with(fresh_card(), path, json!(bad)))[0].1, "bad_value", "{path} {bad}");
    }
    let channel = |checked: &str| json!([{"platform": "linux", "manager": "flatpak", "id": "org.example.App", "source": "https://flathub.org/apps/org.example.App", "download_size_checked": checked}]);
    assert_eq!(discarded(with(fresh_card(), "distribution", channel("whenever")))[0].1, "bad_link");
    assert_eq!(merged(&[with(fresh_card(), "distribution", channel("2026-11-28"))]).discarded, vec![]);
}
