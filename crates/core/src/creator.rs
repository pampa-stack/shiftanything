//! The Creator section's entries (#212, data phase): people or small studios who teach or report on AI,
//! each with over 10,000 followers on at least one official channel and a latest content item within
//! three months of `checked_on`. Public profiles only; every count carries its source and reading date.
//! `creator.json` is checked here and by `tools/tests/test_creator_catalogo.py` (JSON Schema in
//! `creator.schema.json`), with the same rule codes.
use crate::shifter::Text;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, sync::OnceLock};

/// «Over»: exactly 10,000 followers is not enough.
pub const MIN_FOLLOWERS_EXCLUSIVE: u64 = 10_000;
pub const MAX_INACTIVITY_MONTHS: i32 = 3;
pub const MIN_ENTRIES: usize = 100;
pub const MIN_ITALIAN: usize = 15;
const CHANNEL_TYPES: [&str; 6] = ["youtube", "x", "newsletter", "podcast", "corso", "sito"];
const LEVELS: [&str; 3] = ["principiante", "intermedio", "esperto"];
const TOPICS: [&str; 7] = ["programmazione-ai", "immagini-video", "business", "ricerca", "agenti", "strumenti-notizie", "formazione-ml"];
const REQUIRED_TOPICS: [&str; 5] = ["programmazione-ai", "immagini-video", "business", "ricerca", "agenti"];

#[derive(Debug, Deserialize, Serialize)]
pub struct Catalog {
    pub format: u32,
    pub checked_on: String,
    pub criteria: Criteria,
    pub sources: Vec<String>,
    pub entries: Vec<Entry>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Criteria {
    pub min_followers_exclusive: u64,
    pub max_inactivity_months: i32,
    pub public_only: bool,
    pub note: Text,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub channels: Vec<Channel>,
    /// ISO country publicly declared by the creator; `None` means «not declared», never a guess.
    pub country: Option<String>,
    pub languages: Vec<String>,
    pub content_types: Vec<String>,
    pub topics: Vec<String>,
    /// `principiante`, `intermedio` or `esperto`.
    pub level: String,
    /// One sentence in each language, written for this catalog.
    pub description: Text,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Channel {
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
    pub followers: u64,
    pub followers_source: String,
    pub followers_checked_on: String,
    pub last_content_on: String,
}

impl Entry {
    pub fn max_followers(&self) -> u64 {
        self.channels.iter().map(|channel| channel.followers).max().unwrap_or(0)
    }
    pub fn allows_link(&self, target: &str) -> bool {
        self.channels.iter().any(|channel| channel.url == target || channel.followers_source == target)
    }
}

pub fn catalog() -> Result<&'static Catalog, &'static str> {
    static DATA: OnceLock<Result<Catalog, String>> = OnceLock::new();
    DATA.get_or_init(|| {
        let catalog: Catalog = serde_json::from_str(include_str!("../creator.json")).map_err(|error| format!("E_FORMATO: {error}"))?;
        check(&catalog)?;
        Ok(catalog)
    })
    .as_ref()
    .map_err(String::as_str)
}

fn civil(date: &str) -> Option<jiff::civil::Date> {
    if date.len() != 10 { None } else { date.parse().ok() }
}

fn https(url: &str) -> bool {
    url.starts_with("https://") && url.len() > 8 && !url.contains(char::is_whitespace)
}

fn valid_id(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("creator-") else { return false };
    !rest.is_empty()
        && rest.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && rest.ends_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && rest.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Every rule of `creator.json`. The error starts with the rule's code, as in `ai_catalog`.
pub fn check(catalog: &Catalog) -> Result<usize, String> {
    let no = |code: &str, detail: String| Err(format!("{code}: {detail}"));
    if catalog.format != 1 {
        return no("E_FORMATO", "format deve essere 1".into());
    }
    let Some(today) = civil(&catalog.checked_on) else {
        return no("E_DATA", "checked_on non è una data AAAA-MM-GG".into());
    };
    if catalog.criteria.min_followers_exclusive != MIN_FOLLOWERS_EXCLUSIVE
        || catalog.criteria.max_inactivity_months != MAX_INACTIVITY_MONTHS
        || !catalog.criteria.public_only
    {
        return no("E_CRITERI", "criteri diversi da quelli dichiarati per #212".into());
    }
    if catalog.entries.len() < MIN_ENTRIES {
        return no("E_NUMERO", format!("{} voci, ne servono almeno {MIN_ENTRIES}", catalog.entries.len()));
    }
    let earliest = today.checked_sub(jiff::Span::new().months(MAX_INACTIVITY_MONTHS)).map_err(|error| format!("E_DATA: {error}"))?;
    let mut seen = BTreeSet::new();
    let (mut italian, mut topics_seen) = (0usize, BTreeSet::new());
    for entry in &catalog.entries {
        let id = entry.id.as_str();
        if !valid_id(id) {
            return no("E_ID", format!("{id}: formato non valido"));
        }
        if !seen.insert(id) {
            return no("E_ID_DOPPIO", id.into());
        }
        if entry.name.trim().is_empty() || entry.channels.is_empty() {
            return no("E_CANALE", format!("{id}: nome o canali mancanti"));
        }
        if entry.languages.iter().any(|l| l.len() != 2 || !l.chars().all(|c| c.is_ascii_lowercase())) || entry.languages.is_empty() {
            return no("E_LINGUA", id.into());
        }
        if entry.languages.iter().any(|l| l.as_str() == "it") {
            italian += 1;
        }
        if let Some(country) = &entry.country
            && (country.len() != 2 || !country.chars().all(|c| c.is_ascii_uppercase()))
        {
            return no("E_PAESE", id.into());
        }
        if !LEVELS.contains(&entry.level.as_str()) {
            return no("E_LIVELLO", id.into());
        }
        if entry.topics.is_empty() || entry.topics.iter().any(|t| !TOPICS.contains(&t.as_str())) {
            return no("E_ARGOMENTO", id.into());
        }
        for topic in &entry.topics {
            topics_seen.insert(topic.as_str());
        }
        if entry.content_types.is_empty() || entry.content_types.iter().any(|t| !CHANNEL_TYPES.contains(&t.as_str())) {
            return no("E_TIPO", id.into());
        }
        for (language, value) in [("it", &entry.description.it), ("en", &entry.description.en)] {
            if value.trim().is_empty() || value.chars().count() > 220 {
                return no("E_TESTO", format!("{id}: descrizione {language} mancante o oltre 220 caratteri"));
            }
        }
        let mut qualifies = false;
        for channel in &entry.channels {
            if !CHANNEL_TYPES.contains(&channel.kind.as_str()) {
                return no("E_TIPO", id.into());
            }
            if !https(&channel.url) || !https(&channel.followers_source) {
                return no("E_LINK", format!("{id}: link non https"));
            }
            let Some(read) = civil(&channel.followers_checked_on) else {
                return no("E_DATA", format!("{id}: followers_checked_on non valida"));
            };
            let Some(last) = civil(&channel.last_content_on) else {
                return no("E_DATA", format!("{id}: last_content_on non valida"));
            };
            if read > today || last > today {
                return no("E_DATA", format!("{id}: data futura rispetto a {today}"));
            }
            if last < earliest {
                return no("E_ATTIVITA", format!("{id}: ultimo contenuto {last}, oltre {MAX_INACTIVITY_MONTHS} mesi prima di {today}"));
            }
            if channel.followers > MIN_FOLLOWERS_EXCLUSIVE {
                qualifies = true;
            }
        }
        if !qualifies {
            return no("E_SOGLIA", format!("{id}: nessun canale oltre {MIN_FOLLOWERS_EXCLUSIVE} seguaci"));
        }
    }
    if italian < MIN_ITALIAN {
        return no("E_ITALIANO", format!("{italian} voci in italiano, ne servono almeno {MIN_ITALIAN}"));
    }
    for topic in REQUIRED_TOPICS {
        if !topics_seen.contains(topic) {
            return no("E_VARIETA", format!("argomento richiesto assente: {topic}"));
        }
    }
    Ok(catalog.entries.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one_entry() -> Catalog {
        let text = include_str!("../creator.json");
        serde_json::from_str(text).expect("creator.json")
    }

    #[test]
    fn the_real_file_passes_and_has_at_least_100_creators_and_15_italian() {
        let catalog = catalog().expect("creator.json");
        assert!(catalog.entries.len() >= MIN_ENTRIES);
        assert!(catalog.entries.iter().filter(|e| e.languages.iter().any(|l| l == "it")).count() >= MIN_ITALIAN);
        assert!(catalog.entries.iter().all(|e| e.max_followers() > MIN_FOLLOWERS_EXCLUSIVE));
    }

    #[test]
    fn exactly_10000_followers_is_not_enough() {
        let mut catalog = one_entry();
        for channel in &mut catalog.entries[0].channels {
            channel.followers = MIN_FOLLOWERS_EXCLUSIVE;
        }
        assert!(check(&catalog).unwrap_err().starts_with("E_SOGLIA:"));
    }

    #[test]
    fn a_non_https_link_is_refused() {
        let mut catalog = one_entry();
        catalog.entries[0].channels[0].url = "http://example.com/".into();
        assert!(check(&catalog).unwrap_err().starts_with("E_LINK:"));
    }

    #[test]
    fn content_older_than_three_months_is_refused() {
        let mut catalog = one_entry();
        catalog.entries[0].channels[0].last_content_on = "2026-08-01".into();
        assert!(check(&catalog).unwrap_err().starts_with("E_ATTIVITA:"));
    }

    #[test]
    fn a_card_opens_only_its_own_links() {
        let entry = &catalog().expect("creator.json").entries[0];
        assert!(entry.allows_link(&entry.channels[0].url));
        assert!(!entry.allows_link("https://example.org/"));
    }
}
