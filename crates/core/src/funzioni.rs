//! Il catalogo è l'unica fonte di SHIFTER, Trova app e Kit di lavoro (#15). I tre file letti dal programma sono generati da
//! `tools/funzioni_catalogo.py`; qui, solo nei test, le regole di appartenenza sono ricalcolate in Rust dalle schede e dalle
//! definizioni (`funzioni.json`) e confrontate con quei file. Un file generato che non coincide col catalogo fa fallire i test.
#![cfg(test)]
use crate::shifter::normalize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Funzioni {
    cards: Vec<Value>,
    defs: Value,
}

pub(crate) fn load() -> &'static Funzioni {
    static LOADED: std::sync::OnceLock<Funzioni> = std::sync::OnceLock::new();
    LOADED.get_or_init(|| Funzioni {
        cards: serde_json::from_str(include_str!("../curated.json")).expect("curated.json"),
        defs: serde_json::from_str(include_str!("../funzioni.json")).expect("funzioni.json"),
    })
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}
fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

impl Funzioni {
    fn profiles(&self) -> &[Value] {
        list(&self.defs["shifter"]["profiles"])
    }
    fn profile_ids_named(&self, name: &str) -> BTreeSet<&str> {
        let wanted = normalize(name);
        self.profiles()
            .iter()
            .filter(|profile| std::iter::once(&profile["name"]).chain(list(&profile["aliases"])).any(|known| normalize(text(known)) == wanted))
            .map(|profile| text(&profile["id"]))
            .collect()
    }
    fn card(&self, id: &str) -> &Value {
        self.cards.iter().find(|card| card["id"] == id).expect("app nel catalogo")
    }
    fn evidence_of<'a>(&'a self, app_id: &str, profile_id: &str) -> Option<&'a Value> {
        list(&self.card(app_id)["functions"]["compare"]).iter().find(|entry| entry["profile"] == profile_id).map(|entry| &entry["evidence"])
    }
    /// Le funzioni di una fase per un prodotto: quelle scritte nella fase, oppure l'unica del profilo.
    fn phase_features(&self, step: &Value, profile_id: &str) -> Vec<String> {
        let profile = self.profiles().iter().find(|profile| profile["id"] == profile_id).expect("profilo");
        let listed = step["phase"].get(profile_id).map(|features| list(features).iter().map(|f| text(f).to_owned()).collect::<Vec<_>>());
        let all: Vec<_> = list(&profile["features"]).iter().map(|feature| text(&feature["id"]).to_owned()).collect();
        match listed {
            Some(listed) => {
                assert!(!listed.is_empty() && listed.iter().all(|feature| all.contains(feature)), "fase {}: funzioni di {profile_id}", step["id"]);
                listed
            }
            None => {
                assert_eq!(all.len(), 1, "fase {}: {profile_id} ha {} funzioni e nessuna è indicata", step["id"], all.len());
                all
            }
        }
    }
    /// Una funzione della fase è `supported` per quell'app, nel profilo di quel prodotto a pagamento.
    pub(crate) fn confirms_phase(&self, step: &Value, profile_id: &str, app_id: &str) -> bool {
        self.evidence_of(app_id, profile_id)
            .is_some_and(|evidence| self.phase_features(step, profile_id).iter().any(|feature| evidence[feature]["state"] == "supported"))
    }
    pub(crate) fn profile_id_of(&self, paid: &str) -> &str {
        let ids = self.profile_ids_named(paid);
        assert_eq!(ids.len(), 1, "il prodotto {paid} deve avere un profilo solo");
        ids.into_iter().next().unwrap_or_default()
    }
    pub(crate) fn step(&self, kit_id: &str, step_id: &str) -> &Value {
        list(&self.defs["kits"]["kits"])
            .iter()
            .filter(|kit| kit["id"] == kit_id)
            .flat_map(|kit| list(&kit["steps"]))
            .find(|step| step["id"] == step_id)
            .expect("fase del Kit")
    }
    /// Confermata sulla fase: almeno per uno dei prodotti a pagamento della fase.
    pub(crate) fn confirmed_on_step(&self, step: &Value, app_id: &str) -> bool {
        list(&step["paid"]).iter().any(|paid| self.confirms_phase(step, self.profile_id_of(text(paid)), app_id))
    }
    fn ranked<'a>(&'a self, entries: impl Iterator<Item = (&'a str, &'a Value)>) -> Vec<(&'a str, &'a Value)> {
        let mut entries: Vec<_> = entries.collect();
        entries.sort_by_key(|(id, entry)| (entry["rank"].as_u64().unwrap_or(10_000), *id));
        entries
    }
    fn labelled<'a>(&'a self, section: &'a str, matches: impl Fn(&Value) -> bool + 'a) -> impl Iterator<Item = (&'a str, &'a Value)> {
        self.cards
            .iter()
            .flat_map(move |card| list(&card["functions"][section]).iter().map(move |entry| (text(&card["id"]), entry)))
            .filter(move |(_, entry)| matches(entry))
    }
}

fn keys(value: &Value) -> BTreeSet<&str> {
    value.as_object().map(|map| map.keys().map(String::as_str).collect()).unwrap_or_default()
}

fn file(name: &str) -> Value {
    let raw = match name {
        "shifter" => include_str!("../shifter.json"),
        "kits" => include_str!("../kit-di-lavoro.json"),
        _ => include_str!("../trova-app.json"),
    };
    serde_json::from_str(raw).expect(name)
}

/// Identity of a page for "one page per function": host lowercase without `www.`, path without trailing `/`, no query, no fragment.
/// Exceptions: a `#page=N` fragment inside a PDF keeps its pages apart (one reference guide, many pages), and the query counts
/// when the path is empty (sites that answer `/?page_id=N`).
fn page_key(source: &str) -> String {
    let rest = source.strip_prefix("https://").unwrap_or(source);
    let (without_fragment, fragment) = rest.split_once('#').unwrap_or((rest, ""));
    let (without_query, query) = without_fragment.split_once('?').unwrap_or((without_fragment, ""));
    let (host, path) = without_query.split_once('/').unwrap_or((without_query, ""));
    let host = host.to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host);
    let path = path.trim_end_matches('/');
    if path.to_lowercase().ends_with(".pdf") && fragment.starts_with("page=") {
        format!("{host}/{path}#{fragment}")
    } else if path.is_empty() && !query.is_empty() {
        format!("{host}/?{query}")
    } else {
        format!("{host}/{path}")
    }
}

#[test]
fn every_shifter_profile_has_three_or_more_functions_each_with_its_own_dated_official_page() {
    let funzioni = load();
    assert!(!funzioni.profiles().is_empty());
    let today = jiff::Timestamp::now().to_zoned(jiff::tz::TimeZone::UTC).date();
    let mut dated_profiles = 0;
    for profile in funzioni.profiles() {
        let id = text(&profile["id"]);
        let features = list(&profile["features"]);
        assert!(features.len() >= 3, "{id}: solo {} funzioni", features.len());
        // Profiles re-read for #21 date every function; older profiles keep their sources until they are re-read.
        let dated = features.iter().any(|feature| feature.get("checked").is_some());
        dated_profiles += usize::from(dated);
        let mut pages = BTreeSet::new();
        for feature in features {
            let name = text(&feature["id"]);
            assert!(text(&feature["source"]).starts_with("https://"), "{id}/{name}: fonte non https");
            if !dated {
                continue;
            }
            assert!(pages.insert(page_key(text(&feature["source"]))), "{id}/{name}: la stessa pagina serve due funzioni");
            let checked = text(&feature["checked"]);
            let day: jiff::civil::Date = checked.parse().unwrap_or_else(|_| panic!("{id}/{name}: data di lettura mancante o non valida"));
            assert!(checked.len() == 10, "{id}/{name}: la data deve essere YYYY-MM-DD");
            assert!(day <= today, "{id}/{name}: data nel futuro");
            assert!(!text(&feature["name"]["it"]).is_empty() && !text(&feature["name"]["en"]).is_empty(), "{id}/{name}: nome");
        }
    }
    // A profile cannot leave the rule by dropping its dates: the 76 short profiles and 15 new ones of #21 stay dated.
    assert!(dated_profiles >= 91, "solo {dated_profiles} profili con funzioni datate");
}

#[test]
fn one_page_per_function_cannot_be_dodged_with_case_query_slash_or_www() {
    let base = page_key("https://example.org/docs/a");
    for variant in ["https://WWW.Example.org/docs/a/", "https://example.org/docs/a?x=1", "https://example.org/docs/a#section"] {
        assert_eq!(page_key(variant), base, "{variant}");
    }
    assert_ne!(page_key("https://example.org/guide.pdf#page=3"), page_key("https://example.org/guide.pdf#page=9"));
    assert_ne!(page_key("https://example.org/docs/a"), page_key("https://example.org/docs/b"));
    assert_ne!(page_key("https://example.org/?page_id=1"), page_key("https://example.org/?page_id=2"));
}

#[test]
fn every_card_declares_its_functions_and_only_for_known_definitions() {
    let funzioni = load();
    assert_eq!(funzioni.cards.len(), crate::curated::apps().len());
    let profiles: BTreeSet<_> = funzioni.profiles().iter().map(|profile| text(&profile["id"])).collect();
    let steps: BTreeSet<_> = list(&funzioni.defs["kits"]["kits"])
        .iter()
        .flat_map(|kit| list(&kit["steps"]).iter().map(move |step| (text(&kit["id"]), text(&step["id"]))))
        .collect();
    let intents: BTreeSet<_> = list(&funzioni.defs["find"]["intents"]).iter().map(|intent| text(&intent["id"])).collect();
    for card in &funzioni.cards {
        let id = text(&card["id"]);
        let functions = &card["functions"];
        assert_eq!(
            functions.as_object().map(|map| map.keys().map(String::as_str).collect::<BTreeSet<_>>()),
            Some(BTreeSet::from(["compare", "kit", "find"])),
            "{id}"
        );
        let mut seen = BTreeSet::new();
        for entry in list(&functions["compare"]) {
            assert!(
                profiles.contains(text(&entry["profile"])) && seen.insert(text(&entry["profile"])),
                "{id}: profilo SHIFTER sconosciuto o ripetuto"
            );
        }
        let mut seen = BTreeSet::new();
        for entry in list(&functions["kit"]) {
            let key = (text(&entry["kit"]), text(&entry["step"]));
            assert!(steps.contains(&key) && seen.insert(key), "{id}: fase del Kit sconosciuta o ripetuta {key:?}");
            assert!(text(&entry["source"]).starts_with("https://"), "{id}: fonte del Kit");
        }
        let mut seen = BTreeSet::new();
        for entry in list(&functions["find"]) {
            assert!(intents.contains(text(&entry["intent"])) && seen.insert(text(&entry["intent"])), "{id}: domanda sconosciuta o ripetuta");
            assert!(text(&entry["source"]).starts_with("https://"), "{id}: fonte di Trova app");
        }
    }
}

#[test]
fn every_app_is_in_every_shifter_profile_its_rule_puts_it_in() {
    let funzioni = load();
    let generated = file("shifter");
    let mut expected_pairs = 0;
    let mut by_profile: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    for card in &funzioni.cards {
        let mut ids: Vec<&str> = list(&card["alternatives"]).iter().flat_map(|alternative| funzioni.profile_ids_named(text(alternative))).collect();
        ids.extend(list(&card["functions"]["compare"]).iter().map(|entry| text(&entry["profile"])));
        for id in ids.into_iter().collect::<BTreeSet<_>>() {
            by_profile.entry(id).or_default().push(card);
            expected_pairs += 1;
        }
    }
    assert_eq!(keys(&generated), BTreeSet::from(["schema_version", "checked_on", "suggested_software", "profiles"]));
    let profiles = list(&generated["profiles"]);
    assert_eq!(profiles.len(), funzioni.profiles().len());
    let mut found_pairs = 0;
    for (profile, definition) in profiles.iter().zip(funzioni.profiles()) {
        let id = text(&definition["id"]);
        assert_eq!(keys(profile), BTreeSet::from(["id", "name", "aliases", "features", "candidates"]), "{id}: campi del profilo");
        for key in ["id", "name", "aliases", "features"] {
            assert_eq!(profile[key], definition[key], "{id}: {key} del profilo diverso dalla definizione");
        }
        let generated_apps: Vec<_> = list(&profile["candidates"]).iter().map(|candidate| text(&candidate["app_id"])).collect();
        let expected_apps: Vec<_> = by_profile.get(id).into_iter().flatten().map(|card| text(&card["id"])).collect();
        assert_eq!(generated_apps, expected_apps, "{id}: candidati diversi da quelli che la regola mette");
        for candidate in list(&profile["candidates"]) {
            assert_eq!(keys(candidate), BTreeSet::from(["app_id", "evidence"]), "{id}: campi del candidato");
            let app = text(&candidate["app_id"]);
            let expected = funzioni.evidence_of(app, id).cloned().unwrap_or_else(|| serde_json::json!({}));
            assert_eq!(candidate["evidence"], expected, "{id}/{app}: evidenze diverse dalla scheda");
        }
        found_pairs += generated_apps.len();
    }
    assert_eq!(found_pairs, expected_pairs);
    for key in ["schema_version", "checked_on", "suggested_software"] {
        assert_eq!(generated[key], funzioni.defs["shifter"][key], "{key}");
    }
}

#[test]
fn every_app_with_a_kit_label_is_in_its_step_when_confirmed_on_the_phase_and_only_then() {
    let funzioni = load();
    let generated = file("kits");
    assert_eq!(generated["checked_on"], funzioni.defs["kits"]["checked_on"]);
    assert_eq!(generated["rankings"], funzioni.defs["kits"]["rankings"]);
    assert_eq!(keys(&generated), BTreeSet::from(["checked_on", "kits", "rankings"]));
    let kits = list(&generated["kits"]);
    assert_eq!(kits.len(), list(&funzioni.defs["kits"]["kits"]).len());
    let mut left_out = Vec::new();
    for (kit, definition) in kits.iter().zip(list(&funzioni.defs["kits"]["kits"])) {
        assert_eq!(keys(kit), BTreeSet::from(["id", "name", "description", "steps"]));
        for key in ["id", "name", "description"] {
            assert_eq!(kit[key], definition[key]);
        }
        assert_eq!(list(&kit["steps"]).len(), list(&definition["steps"]).len(), "{}: fasi diverse dalla definizione", kit["id"]);
        for (step, step_definition) in list(&kit["steps"]).iter().zip(list(&definition["steps"])) {
            assert_eq!(keys(step), BTreeSet::from(["id", "name", "paid", "options"]), "{}/{}", kit["id"], step["id"]);
            for key in ["id", "name", "paid"] {
                assert_eq!(step[key], step_definition[key], "{}/{}", kit["id"], step["id"]);
            }
            let (kit_id, step_id) = (text(&kit["id"]), text(&step["id"]));
            let labelled = funzioni.labelled("kit", |entry| entry["kit"] == kit_id && entry["step"] == step_id);
            let (shown, hidden): (Vec<_>, Vec<_>) =
                funzioni.ranked(labelled).into_iter().partition(|(app, _)| funzioni.confirmed_on_step(step_definition, app));
            left_out.extend(hidden.iter().map(|(app, _)| format!("{kit_id}/{step_id}: {app}")));
            let expected: Vec<Value> =
                shown.iter().map(|(app, entry)| serde_json::json!({"app": app, "use": entry["use"], "source": entry["source"]})).collect();
            assert_eq!(list(&step["options"]), expected.as_slice(), "{kit_id}/{step_id}: opzioni diverse da quelle che la regola mette");
            assert!(!expected.is_empty(), "{kit_id}/{step_id}: nessuna app confermata sulla fase");
        }
    }
    // Le etichette non confermate sulla fase restano nella scheda, fuori dal Kit: l'elenco è questo e nessun altro.
    assert_eq!(left_out, ["designer/review: pdfarranger"]);
}

#[test]
fn every_app_is_in_every_find_question_its_card_names() {
    let funzioni = load();
    let generated = file("find");
    assert_eq!(keys(&generated), BTreeSet::from(["schema_version", "intents"]));
    assert_eq!(generated["schema_version"], funzioni.defs["find"]["schema_version"]);
    let intents = list(&generated["intents"]);
    assert_eq!(intents.len(), list(&funzioni.defs["find"]["intents"]).len());
    for (intent, definition) in intents.iter().zip(list(&funzioni.defs["find"]["intents"])) {
        let id = text(&intent["id"]);
        for (key, value) in definition.as_object().into_iter().flatten() {
            assert_eq!(&intent[key.as_str()], value, "{id}: {key}");
        }
        assert_eq!(intent.as_object().map(|map| map.len()), definition.as_object().map(|map| map.len() + 1), "{id}: campi in più");
        let expected: Vec<Value> = funzioni
            .ranked(funzioni.labelled("find", |entry| entry["intent"] == id))
            .into_iter()
            .map(|(app, entry)| serde_json::json!({"id": app, "reason": entry["reason"], "source": entry["source"]}))
            .collect();
        assert_eq!(list(&intent["apps"]), expected.as_slice(), "{id}: app diverse da quelle che la scheda indica");
        assert!(!expected.is_empty(), "{id}: domanda senza app");
    }
}
