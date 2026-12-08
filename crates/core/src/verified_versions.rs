//! The version each verified app was proven on (#385).
//!
//! `verified-platforms.json` says which apps have a verified package cycle on a system; this file
//! (`verified-versions.json`, same shape with a version per id) says on which version. It is **information
//! only** (decision of Pampa, 8 December 2026, #387): an app verified once on a system stays counted as
//! verified when its card moves to a newer version; the interface, the automation answer and the release notes
//! say «verified on 1.2» and never «not verified», and nothing leaves the count.
//!
//! A version that cannot be told from the cycle reports is written `sconosciuta`: nothing is said about
//! versions for it. The file is built into the app; the signed catalog file (`shift-catalog-v1/v2`) carries
//! only the ids, so an id that only a signed file verifies has no row here and is also «unknown».

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// What the file says when the cycle reports do not tell the version.
pub const UNKNOWN: &str = "sconosciuta";

/// system → architecture → app id → version proven (a tag as the card writes it, or [`UNKNOWN`]).
pub type Proven = BTreeMap<String, BTreeMap<String, BTreeMap<String, String>>>;

/// The file built into the app.
pub const BUNDLED_JSON: &str = include_str!("../../../apps/shiftanything-tauri-proof/verified-versions.json");

/// How the version an app was tested on compares with the one its card shows now (information only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The card's version is the one that was proven.
    Current,
    /// Tested on another version (`proven`): the card has moved on.
    Earlier,
    /// The tested version is not known (or the card shows none).
    Unknown,
}

/// The answer for one app on one system: `proven` is the version it was proven on, when known.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Proof {
    pub state: State,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proven: Option<String>,
}

/// `v1.2.3`, `V1.2.3` and `1.2.3` are the same version.
pub fn same_version(a: &str, b: &str) -> bool {
    let bare = |text: &str| text.trim().trim_start_matches(['v', 'V']).to_ascii_lowercase();
    !bare(a).is_empty() && bare(a) == bare(b)
}

/// Compares the version an app was proven on with the one its card shows.
pub fn judge(proven: Option<&str>, current: Option<&str>) -> Proof {
    let known = proven.map(str::trim).filter(|version| !version.is_empty() && *version != UNKNOWN);
    let state = match (known, current.map(str::trim).filter(|version| !version.is_empty())) {
        (Some(proven), Some(current)) if same_version(proven, current) => State::Current,
        (Some(_), Some(_)) => State::Earlier,
        _ => State::Unknown,
    };
    Proof { state, proven: known.map(str::to_owned) }
}

/// Reads and checks the file: every version is non-empty text.
pub fn parse(json: &str) -> Result<Proven, String> {
    let proven: Proven = serde_json::from_str(json).map_err(|e| format!("invalid verified versions: {e}"))?;
    let empty = proven.values().flat_map(BTreeMap::values).flat_map(BTreeMap::values).any(|version| version.trim().is_empty());
    if empty { Err("invalid verified versions: an empty version".into()) } else { Ok(proven) }
}

/// The file built into the app, or nothing when it is unreadable (every proof is then «unknown», never «current»).
pub fn bundled() -> &'static Proven {
    static BUNDLED: std::sync::OnceLock<Proven> = std::sync::OnceLock::new();
    BUNDLED.get_or_init(|| {
        parse(BUNDLED_JSON).unwrap_or_else(|why| {
            eprintln!("{why}");
            Proven::new()
        })
    })
}

/// The proof of every verified id of one system and architecture, against the versions the cards show now
/// (`current`: app id → card version). An id in `verified` that the file has no row for is «unknown».
pub fn proofs(
    proven: &Proven,
    system: &str,
    architecture: &str,
    verified: &BTreeSet<String>,
    current: impl Fn(&str) -> Option<String>,
) -> BTreeMap<String, Proof> {
    let rows = proven.get(system).and_then(|architectures| architectures.get(architecture));
    verified.iter().map(|id| (id.clone(), judge(rows.and_then(|rows| rows.get(id)).map(String::as_str), current(id).as_deref()))).collect()
}

/// The proof of one app on one system from the file built into the app, for a shell that has no signed list
/// (the egui launcher): `None` when the built-in file has no row for the id, i.e. the app is not verified there.
pub fn bundled_proof(system: &str, architecture: &str, id: &str, current: Option<&str>) -> Option<Proof> {
    let proven = bundled().get(system)?.get(architecture)?.get(id)?;
    Some(judge(Some(proven), current))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_version_is_current_with_or_without_the_v() {
        assert_eq!(judge(Some("v0.10.3"), Some("0.10.3")).state, State::Current);
        assert_eq!(judge(Some("0.10.3"), Some("v0.10.3")).state, State::Current);
    }

    #[test]
    fn another_version_is_proven_earlier_and_names_the_proven_one() {
        let proof = judge(Some("v0.10.2"), Some("v0.10.3"));
        assert_eq!(proof, Proof { state: State::Earlier, proven: Some("v0.10.2".into()) });
        // A longer number is not the same version: 1.2 is not 1.20.
        assert_eq!(judge(Some("1.2"), Some("1.20")).state, State::Earlier);
    }

    #[test]
    fn an_unknown_version_is_never_current() {
        for proven in [Some(UNKNOWN), Some(""), None] {
            assert_eq!(judge(proven, Some("v1.0.0")), Proof { state: State::Unknown, proven: None });
        }
        // A card without a version cannot be compared: nothing says the current version was proven.
        assert_eq!(judge(Some("v1.0.0"), None).state, State::Unknown);
    }

    #[test]
    fn an_id_without_a_row_is_unknown_and_the_rows_follow_the_system() {
        let proven = parse(r#"{"linux":{"x64":{"a":"v1","b":"sconosciuta"}},"macos":{"arm64":{"a":"v2"}}}"#).unwrap();
        let verified: BTreeSet<String> = ["a", "b", "c"].into_iter().map(String::from).collect();
        let current = |_: &str| Some("v1".to_owned());
        let linux = proofs(&proven, "linux", "x64", &verified, current);
        assert_eq!(linux["a"].state, State::Current);
        assert_eq!(linux["b"].state, State::Unknown);
        assert_eq!(linux["c"].state, State::Unknown);
        assert_eq!(proofs(&proven, "macos", "arm64", &verified, current)["a"].state, State::Earlier);
        assert_eq!(proofs(&proven, "windows", "x64", &verified, current)["a"].state, State::Unknown);
    }

    #[test]
    fn a_bundled_proof_exists_only_for_a_verified_app_and_follows_the_card_version() {
        let (system, architecture, id, version) = bundled()
            .iter()
            .flat_map(|(system, a)| a.iter().map(move |(architecture, rows)| (system, architecture, rows)))
            .find_map(|(system, architecture, rows)| rows.iter().find(|(_, v)| *v != UNKNOWN).map(|(id, v)| (system, architecture, id, v)))
            .expect("a row with a known version");
        assert_eq!(bundled_proof(system, architecture, id, Some(version)).unwrap().state, State::Current);
        let later = bundled_proof(system, architecture, id, Some("99.99.99")).unwrap();
        assert_eq!((later.state, later.proven.as_deref()), (State::Earlier, Some(version.as_str())));
        assert!(bundled_proof(system, architecture, "not-a-verified-app", Some(version)).is_none());
    }

    #[test]
    fn an_empty_version_in_the_file_is_refused() {
        assert!(parse(r#"{"linux":{"x64":{"a":" "}}}"#).is_err());
    }

    #[test]
    fn the_built_in_file_has_a_row_for_exactly_the_verified_apps() {
        let list: BTreeMap<String, BTreeMap<String, Vec<String>>> =
            serde_json::from_str(include_str!("../../../apps/shiftanything-tauri-proof/verified-platforms.json")).unwrap();
        let proven = parse(BUNDLED_JSON).unwrap();
        for (system, architectures) in &list {
            for (architecture, ids) in architectures {
                let ids: BTreeSet<_> = ids.iter().cloned().collect();
                let rows: BTreeSet<_> = proven.get(system).and_then(|a| a.get(architecture)).map(|r| r.keys().cloned().collect()).unwrap_or_default();
                let missing: Vec<_> = ids.difference(&rows).collect();
                let extra: Vec<_> = rows.difference(&ids).collect();
                assert!(
                    missing.is_empty() && extra.is_empty(),
                    "{system} {architecture}: verified-versions.json has no row for {missing:?} and has rows for {extra:?} that verified-platforms.json does not list. \
                     Whoever adds an app to verified-platforms.json writes its row in the same commit, with the version the cycle proved (from its report): \
                     `python3 tools/versioni_provate.py set {system} {architecture} <id> <version>` (Linux lot tools: `aggiungi_verificata.py <id>=<version>`)"
                );
            }
        }
        assert_eq!(proven.keys().collect::<Vec<_>>(), list.keys().collect::<Vec<_>>());
    }

    #[test]
    fn a_version_in_the_file_that_is_not_unknown_was_ever_a_version_of_the_app() {
        // Guards the shape, not the values: a proven version has at least one digit.
        for version in bundled().values().flat_map(BTreeMap::values).flat_map(BTreeMap::values) {
            assert!(version == UNKNOWN || version.chars().any(|c| c.is_ascii_digit()), "{version}");
        }
    }
}
