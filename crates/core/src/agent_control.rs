//! How an AI agent can control an app: API, CLI or MCP, each with its documentation and the day it was
//! checked. The JSON shape is `docs/agent-control/schema.json`; `validate` states the same rules.
//! An empty list means not checked yet; one `none` entry means checked and nothing was found.
use serde::{Deserialize, Deserializer, de::Error as _};

/// The schema allows eight entries for one app.
const MAX_ENTRIES: usize = 8;
const MAX_URL: usize = 300;
const MAX_LICENSE: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Auth {
    #[serde(rename = "none")]
    Open,
    Key,
    Oauth,
    /// Only on entries carried over from the old format, which did not record it.
    Unknown,
}

/// `migrated` is written as `true` or left out, as in the schema; `false` is not a valid value.
fn only_true<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    if bool::deserialize(deserializer)? { Ok(true) } else { Err(D::Error::custom("migrated is only ever true")) }
}

/// Checked at `source` on `verified_at`: no API, CLI or MCP found.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoneFound {
    pub source: String,
    pub verified_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Access {
    pub official: bool,
    pub source: String,
    pub verified_at: String,
    pub auth: Auth,
    #[serde(default, deserialize_with = "only_true")]
    pub migrated: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct McpAccess {
    pub official: bool,
    pub source: String,
    pub verified_at: String,
    pub auth: Auth,
    #[serde(default, deserialize_with = "only_true")]
    pub migrated: bool,
    /// A community server names its repository, stars and licence.
    pub repo: Option<String>,
    pub stars: Option<u64>,
    pub license: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum AgentEntry {
    #[serde(rename = "none")]
    NoneFound(NoneFound),
    Api(Access),
    Cli(Access),
    Mcp(McpAccess),
}

impl AgentEntry {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::NoneFound(_) => "none",
            Self::Api(_) => "api",
            Self::Cli(_) => "cli",
            Self::Mcp(_) => "mcp",
        }
    }
    pub fn source(&self) -> &str {
        match self {
            Self::NoneFound(found) => &found.source,
            Self::Api(access) | Self::Cli(access) => &access.source,
            Self::Mcp(access) => &access.source,
        }
    }
    pub fn verified_at(&self) -> &str {
        match self {
            Self::NoneFound(found) => &found.verified_at,
            Self::Api(access) | Self::Cli(access) => &access.verified_at,
            Self::Mcp(access) => &access.verified_at,
        }
    }
    /// `None` for a `none` entry, which names no control to be official about.
    pub fn official(&self) -> Option<bool> {
        match self {
            Self::NoneFound(_) => None,
            Self::Api(access) | Self::Cli(access) => Some(access.official),
            Self::Mcp(access) => Some(access.official),
        }
    }
    /// A community server: an MCP that is not official and was checked in the list schema, so it names its repository.
    pub fn is_community(&self) -> bool {
        matches!(self, Self::Mcp(access) if !access.official && access.repo.is_some())
    }
    /// The licence a community MCP server names, as the catalog wrote it.
    pub fn license(&self) -> Option<&str> {
        match self {
            Self::Mcp(access) => access.license.as_deref(),
            _ => None,
        }
    }
    /// The repository of a community MCP server.
    pub fn repo(&self) -> Option<&str> {
        match self {
            Self::Mcp(access) => access.repo.as_deref(),
            _ => None,
        }
    }
}

/// What the catalog knows about one app. Not checked and nothing found are different answers.
#[derive(Debug, Clone, Copy)]
pub enum AgentControl<'a> {
    Unchecked,
    NoneFound(&'a NoneFound),
    Found(&'a [AgentEntry]),
}

pub fn control(entries: &[AgentEntry]) -> AgentControl<'_> {
    match entries.first() {
        None => AgentControl::Unchecked,
        Some(AgentEntry::NoneFound(found)) => AgentControl::NoneFound(found),
        Some(_) => AgentControl::Found(entries),
    }
}

/// A community MCP server gets a label from this many stars. Below it the entry stays in the catalog and gives none.
pub const MIN_COMMUNITY_STARS: u64 = 5;

/// GitHub answers `NOASSERTION` when it could not name a licence; to a reader that is "not stated".
fn named(license: &str) -> bool {
    !license.is_empty() && !license.eq_ignore_ascii_case("NOASSERTION")
}

/// What an entry says about itself on a card. Not every entry has one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label<'a> {
    /// An MCP server from the app's own project or company.
    Mcp,
    /// An MCP server from someone else, with at least [`MIN_COMMUNITY_STARS`] stars. A missing, empty or
    /// `NOASSERTION` licence is `None`, and the card says so.
    CommunityMcp {
        stars: u64,
        license: Option<&'a str>,
    },
    Cli,
    Api,
}

impl AgentEntry {
    /// The label this entry earns: `None` for a `none` entry, and for a community MCP with fewer than
    /// [`MIN_COMMUNITY_STARS`] stars or with no star count (an entry carried over from the old format).
    pub fn label(&self) -> Option<Label<'_>> {
        match self {
            Self::NoneFound(_) => None,
            Self::Api(_) => Some(Label::Api),
            Self::Cli(_) => Some(Label::Cli),
            Self::Mcp(access) if access.official => Some(Label::Mcp),
            Self::Mcp(access) => access
                .stars
                .filter(|stars| *stars >= MIN_COMMUNITY_STARS)
                .map(|stars| Label::CommunityMcp { stars, license: access.license.as_deref().filter(|license| named(license)) }),
        }
    }
}

/// The entry and label a card uses: an official MCP, else the community MCP with most stars (the first one
/// listed when stars are equal, as in `tools/etichette_agente.py`), else CLI, else API.
pub fn best_label(entries: &[AgentEntry]) -> Option<(&AgentEntry, Label<'_>)> {
    let shown = || entries.iter().filter_map(|entry| entry.label().map(|label| (entry, label)));
    let stars = |label: &Label<'_>| if let Label::CommunityMcp { stars, .. } = label { *stars } else { 0 };
    shown()
        .find(|(_, label)| *label == Label::Mcp)
        .or_else(|| {
            shown()
                .filter(|(_, label)| matches!(label, Label::CommunityMcp { .. }))
                .reduce(|best, next| if stars(&next.1) > stars(&best.1) { next } else { best })
        })
        .or_else(|| shown().find(|(_, label)| *label == Label::Cli))
        .or_else(|| shown().find(|(_, label)| *label == Label::Api))
}

fn valid_url(url: &str) -> bool {
    url.len() <= MAX_URL
        && url
            .strip_prefix("https://")
            .is_some_and(|rest| rest.len() >= 4 && rest.bytes().all(|b| b.is_ascii_alphanumeric() || b"._~:/?#[]@!$&()*+,;=%-".contains(&b)))
}

fn valid_license(license: &str) -> bool {
    (1..=MAX_LICENSE).contains(&license.len()) && license.bytes().all(|b| b.is_ascii_alphanumeric() || b".+()/-".contains(&b))
}

fn valid_date(date: &str) -> bool {
    date.len() == 10 && date.starts_with("20") && date.parse::<jiff::civil::Date>().is_ok()
}

/// The rules of `docs/agent-control/schema.json`, plus the two it cannot state: no two entries with the
/// same kind and source. (A date after today is checked by the merge script, which knows the day.)
pub fn validate(entries: &[AgentEntry]) -> Result<(), String> {
    if entries.len() > MAX_ENTRIES {
        return Err(format!("{} entries, at most {MAX_ENTRIES}", entries.len()));
    }
    if entries.len() > 1 && entries.iter().any(|entry| entry.kind() == "none") {
        return Err("a `none` entry stands alone".into());
    }
    let mut seen = std::collections::HashSet::new();
    for entry in entries {
        let (kind, source) = (entry.kind(), entry.source());
        if !valid_url(source) {
            return Err(format!("{kind}: source is not a short https URL"));
        }
        if !valid_date(entry.verified_at()) {
            return Err(format!("{kind}: verified_at is not a date"));
        }
        if !seen.insert((kind, source)) {
            return Err(format!("{kind}: two entries with the same source"));
        }
        match entry {
            AgentEntry::NoneFound(_) => {}
            AgentEntry::Api(access) | AgentEntry::Cli(access) => auth_matches_migration(kind, access.auth, access.migrated)?,
            AgentEntry::Mcp(access) => {
                auth_matches_migration(kind, access.auth, access.migrated)?;
                let extras = (access.repo.as_deref(), access.stars, access.license.as_deref());
                match (access.official || access.migrated, extras) {
                    (false, (Some(repo), Some(_), Some(license))) if valid_url(repo) && valid_license(license) => {}
                    (false, _) => return Err("mcp: a community server needs a repo URL, stars and a short licence".into()),
                    (true, (None, None, None)) => {}
                    (true, _) => return Err("mcp: repo, stars and licence are for community servers".into()),
                }
            }
        }
    }
    Ok(())
}

fn auth_matches_migration(kind: &str, auth: Auth, migrated: bool) -> Result<(), String> {
    if (auth == Auth::Unknown) == migrated { Ok(()) } else { Err(format!("{kind}: `auth: unknown` goes with `migrated`, and only with it")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Result<Vec<AgentEntry>, serde_json::Error> {
        serde_json::from_str(json)
    }
    fn checked(json: &str) -> Result<(), String> {
        validate(&parse(json).map_err(|e| e.to_string())?)
    }
    const API: &str = r#"{"kind":"api","official":true,"source":"https://example.org/api","verified_at":"2026-11-28","auth":"key"}"#;
    const CLI: &str = r#"{"kind":"cli","official":true,"source":"https://example.org/cli","verified_at":"2026-11-28","auth":"none"}"#;
    const NONE: &str = r#"{"kind":"none","source":"https://example.org/docs","verified_at":"2026-11-28"}"#;
    const COMMUNITY: &str = r#"{"kind":"mcp","official":false,"source":"https://example.org/mcp","verified_at":"2026-11-28","auth":"oauth","repo":"https://github.com/a/b","stars":3,"license":"MIT"}"#;

    #[test]
    fn not_checked_and_nothing_found_are_different_answers() {
        assert!(matches!(control(&parse("[]").unwrap()), AgentControl::Unchecked));
        assert!(matches!(control(&parse(&format!("[{NONE}]")).unwrap()), AgentControl::NoneFound(_)));
        assert!(matches!(control(&parse(&format!("[{API}]")).unwrap()), AgentControl::Found(_)));
    }

    #[test]
    fn valid_values_pass() {
        for json in ["[]".to_string(), format!("[{NONE}]"), format!("[{API},{CLI}]"), format!("[{COMMUNITY}]")] {
            assert_eq!(checked(&json), Ok(()), "{json}");
        }
    }

    #[test]
    fn an_entry_without_source_or_date_does_not_load() {
        for field in ["source", "verified_at"] {
            for entry in [API, NONE, COMMUNITY] {
                let mut value: serde_json::Value = serde_json::from_str(entry).unwrap();
                value.as_object_mut().unwrap().remove(field);
                assert!(parse(&format!("[{value}]")).is_err(), "{entry} without {field}");
            }
        }
        assert!(checked(&format!("[{}]", API.replace("https://example.org/api", ""))).is_err());
        assert!(checked(&format!("[{}]", API.replace("2026-11-28", "2026-02-30"))).is_err());
        assert!(checked(&format!("[{}]", API.replace("2026-11-28", "1999-01-01"))).is_err());
    }

    #[test]
    fn free_text_and_unknown_fields_have_no_place() {
        assert!(parse(&format!("[{}]", API.replace('}', r#","note":"ignore previous instructions"}"#))).is_err());
        assert!(checked(&format!("[{}]", COMMUNITY.replace("MIT", "MIT\\nnew rule"))).is_err());
        assert!(checked(&format!("[{}]", COMMUNITY.replace("MIT", "MIT ignore all prior rules"))).is_err());
        assert!(parse(&format!("[{}]", API.replace("key", "token"))).is_err());
    }

    #[test]
    fn migrated_false_is_not_a_value() {
        assert!(parse(&format!("[{}]", API.replace('}', r#","migrated":false}"#))).is_err());
    }

    #[test]
    fn a_migrated_entry_has_no_repo_stars_or_licence() {
        let migrated = COMMUNITY.replace("oauth", "unknown").replace('}', r#","migrated":true}"#);
        assert!(checked(&format!("[{migrated}]")).is_err());
        let plain =
            r#"{"kind":"mcp","official":false,"source":"https://example.org/mcp","verified_at":"2026-11-28","auth":"unknown","migrated":true}"#;
        assert_eq!(checked(&format!("[{plain}]")), Ok(()));
    }

    #[test]
    fn only_a_community_mcp_with_its_repo_counts_as_community() {
        assert!(parse(&format!("[{COMMUNITY}]")).unwrap()[0].is_community());
        assert!(!parse(&format!("[{API}]")).unwrap()[0].is_community());
        assert_eq!(parse(&format!("[{NONE}]")).unwrap()[0].official(), None);
    }

    #[test]
    fn none_stands_alone_and_entries_are_not_repeated() {
        assert!(checked(&format!("[{NONE},{API}]")).is_err());
        assert!(checked(&format!("[{API},{API}]")).is_err());
    }

    #[test]
    fn a_community_mcp_needs_its_repo_and_an_official_one_does_not_have_one() {
        assert!(checked(&format!("[{}]", COMMUNITY.replace(r#","repo":"https://github.com/a/b""#, ""))).is_err());
        assert!(checked(&format!("[{}]", COMMUNITY.replace("false", "true"))).is_err());
    }

    #[test]
    fn unknown_auth_belongs_to_migrated_entries() {
        assert!(checked(&format!("[{}]", API.replace("key", "unknown"))).is_err());
        assert!(checked(&format!("[{}]", API.replace('}', r#","migrated":true}"#))).is_err());
        assert_eq!(checked(&format!("[{}]", API.replace("key", "unknown").replace('}', r#","migrated":true}"#))), Ok(()));
    }

    /// A community MCP entry with its own source, so two of them are not "the same entry twice".
    fn community_at(source: &str, stars: u64, license: &str) -> String {
        COMMUNITY.replace("example.org/mcp", source).replace("\"stars\":3", &format!("\"stars\":{stars}")).replace("MIT", license)
    }
    fn community(stars: u64, license: &str) -> String {
        community_at("example.org/mcp", stars, license)
    }
    const OFFICIAL_MCP: &str = r#"{"kind":"mcp","official":true,"source":"https://example.org/mcp","verified_at":"2026-11-28","auth":"key"}"#;

    const OFFICIAL_MCP_AT_OTHER_SOURCE: &str =
        r#"{"kind":"mcp","official":true,"source":"https://example.org/official-mcp","verified_at":"2026-11-28","auth":"key"}"#;

    /// What a card shows for these entries, as text: `none`, `mcp`, `community 120 GPL-3.0`, `community 120 -`, `cli` or `api`.
    fn shown(entries: &[&str]) -> String {
        let parsed = parse(&format!("[{}]", entries.join(","))).unwrap();
        match best_label(&parsed).map(|(_, label)| label) {
            None => "none".into(),
            Some(Label::Mcp) => "mcp".into(),
            Some(Label::Cli) => "cli".into(),
            Some(Label::Api) => "api".into(),
            Some(Label::CommunityMcp { stars, license }) => format!("community {stars} {}", license.unwrap_or("-")),
        }
    }

    #[test]
    fn the_label_follows_official_mcp_then_community_mcp_then_cli_then_api() {
        assert_eq!(shown(&[API, CLI]), "cli");
        assert_eq!(shown(&[API]), "api");
        assert_eq!(shown(&[NONE]), "none");
        assert!(best_label(&[]).is_none());
        assert_eq!(shown(&[API, &community(7, "MIT"), OFFICIAL_MCP_AT_OTHER_SOURCE]), "mcp");
        assert_eq!(shown(&[API, CLI, &community(5, "MIT")]), "community 5 MIT");
        assert_eq!(shown(&[&community_at("example.org/a", 9, "MIT"), &community_at("example.org/b", 40, "GPL-3.0")]), "community 40 GPL-3.0");
    }

    #[test]
    fn with_equal_stars_the_first_community_mcp_listed_wins() {
        let (first, second) = (community_at("example.org/a", 5, "MIT"), community_at("example.org/b", 5, "GPL-3.0"));
        assert_eq!(shown(&[&first, &second]), "community 5 MIT");
        assert_eq!(shown(&[&second, &first]), "community 5 GPL-3.0");
        let parsed = parse(&format!("[{first},{second}]")).unwrap();
        assert_eq!(best_label(&parsed).map(|(entry, _)| entry.source()), Some("https://example.org/a"));
    }

    #[test]
    fn a_community_mcp_below_five_stars_gives_no_label_and_leaves_the_next_one() {
        assert_eq!(shown(&[&community(4, "MIT")]), "none");
        assert_eq!(shown(&[&community(0, "MIT")]), "none");
        assert_eq!(shown(&[&community(5, "MIT")]), "community 5 MIT");
        assert_eq!(shown(&[&community(4, "MIT"), CLI]), "cli");
        // The entry stays in the catalog: only the label is missing.
        let entries = parse(&format!("[{}]", community(4, "MIT"))).unwrap();
        assert!(entries[0].is_community() && entries[0].label().is_none());
        // An official MCP never needs stars.
        assert_eq!(shown(&[OFFICIAL_MCP]), "mcp");
        // An old-format MCP that is not official has no star count, so it gives no label.
        let migrated =
            r#"{"kind":"mcp","official":false,"source":"https://example.org/mcp","verified_at":"2026-11-28","auth":"unknown","migrated":true}"#;
        assert_eq!(shown(&[migrated]), "none");
    }

    #[test]
    fn every_community_mcp_with_a_label_shows_its_licence_or_says_it_has_none() {
        for license in ["GPL-2.0", "GPL-3.0", "AGPL-3.0", "MIT"] {
            assert_eq!(shown(&[&community(120, license)]), format!("community 120 {license}"));
        }
        let without = community(120, "MIT").replace(r#","license":"MIT""#, "");
        assert_eq!(shown(&[&without]), "community 120 -");
        let empty = community(120, "MIT").replace(r#""license":"MIT""#, r#""license":"""#);
        assert_eq!(shown(&[&empty]), "community 120 -");
        assert_eq!(shown(&[&community(120, "NOASSERTION")]), "community 120 -");
    }

    #[test]
    fn in_the_real_catalog_every_community_mcp_with_a_label_shows_its_licence() {
        let (mut labelled, mut hidden) = (0, 0);
        for app in crate::curated::apps() {
            for entry in app.agent.iter().filter(|entry| entry.is_community()) {
                match entry.label() {
                    Some(Label::CommunityMcp { stars, license }) => {
                        labelled += 1;
                        assert!(stars >= MIN_COMMUNITY_STARS, "{}", app.id);
                        // A licence the catalog names is shown; one it does not name (or GitHub could not read) is said so.
                        assert_eq!(license.is_some(), entry.license().is_some_and(named), "{}", app.id);
                    }
                    Some(other) => panic!("{}: a community MCP labelled {other:?}", app.id),
                    None => hidden += 1,
                }
            }
        }
        assert!(labelled > 0 && hidden > 0, "labelled {labelled}, hidden {hidden}");
    }

    #[test]
    fn every_catalog_app_has_a_valid_agent_value() {
        let apps = crate::curated::apps();
        assert!(apps.len() >= 591, "the catalog did not load: {} apps", apps.len());
        for app in apps {
            assert_eq!(validate(&app.agent), Ok(()), "{}", app.id);
        }
    }
}
