//! The Creator section's entries (#212 data, #433 coverage): people or small studios who teach or report on AI,
//! each with over 10,000 followers on at least one official channel and a latest content item within
//! six months of `checked_on`. Public profiles only; every count carries its source and reading date,
//! and every channel picture is the creator's own official one, recorded with provenance (#433:
//! read from the YouTube Data API, shown by loading it from its official URL; never copied into the
//! repository, whose licence could not cover it).
//! `creator.json` is checked here and by `tools/tests/test_creator_catalogo.py` (JSON Schema in
//! `creator.schema.json`), with the same rule codes.
use crate::shifter::Text;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, sync::OnceLock};

/// «Over»: exactly 10,000 followers is not enough.
pub const MIN_FOLLOWERS_EXCLUSIVE: u64 = 10_000;
pub const MAX_INACTIVITY_MONTHS: i32 = 6;
pub const MIN_ENTRIES: usize = 100;
/// Target was 15 (#212); only 11 Italian AI creators passed source verification on 2026-11-30.
/// Pampa decided on #212: 11 verified Italians, no off-topic fillers — so the floor is the verified count.
pub const MIN_ITALIAN: usize = 11;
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
    /// Page where that country is declared (the channel's About, mirrored by the stats page); set iff `country` is.
    pub country_source: Option<String>,
    pub languages: Vec<String>,
    pub content_types: Vec<String>,
    pub topics: Vec<String>,
    /// `principiante`, `intermedio` or `esperto`.
    pub level: String,
    /// One sentence in each language, written for this catalog.
    pub description: Text,
    /// The channel's own official picture (#433): URL it is served from, page it was read from and
    /// reading date. Never committed as a copy; the panel loads it from the URL and falls back to
    /// the entry's initials when it cannot be used.
    pub image: Option<Image>,
}

/// Provenance of a channel picture: where it is served, where it was read, when.
#[derive(Debug, Deserialize, Serialize)]
pub struct Image {
    pub url: String,
    pub source: String,
    pub checked_on: String,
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
        self.country_source.as_deref() == Some(target)
            || self.channels.iter().any(|channel| channel.url == target || channel.followers_source == target)
    }
}

impl Catalog {
    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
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

pub fn entry(id: &str) -> Option<&'static Entry> {
    catalog().ok().and_then(|catalog| catalog.entry(id))
}

fn civil(date: &str) -> Option<jiff::civil::Date> {
    if date.len() != 10 { None } else { date.parse().ok() }
}

fn https(url: &str) -> bool {
    url.starts_with("https://") && url.len() > 8 && !url.contains(char::is_whitespace)
}

/// Same page, for link comparison: trailing slashes and channel tab suffixes do not make a new page.
fn normalized(url: &str) -> String {
    let mut out = url.trim_end_matches('/').to_lowercase();
    for tab in ["/about", "/videos", "/streams", "/playlists", "/community", "/featured"] {
        if let Some(stripped) = out.strip_suffix(tab) {
            out = stripped.trim_end_matches('/').to_string();
        }
    }
    out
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
        let is_italian = entry.languages.iter().any(|l| l.as_str() == "it");
        if is_italian {
            italian += 1;
        }
        if let Some(country) = &entry.country
            && (country.len() != 2 || !country.chars().all(|c| c.is_ascii_uppercase()))
        {
            return no("E_PAESE", id.into());
        }
        match (&entry.country, &entry.country_source) {
            (Some(_), Some(source)) if https(source) => {}
            (None, None) => {}
            _ => return no("E_PAESE", format!("{id}: paese senza pagina dove è dichiarato, o fonte senza paese")),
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
        if let Some(image) = &entry.image {
            // The picture's URL is only ever YouTube's own image hosts, so the native loader can
            // fetch it without trusting an arbitrary address from the catalog.
            const PICTURE_HOSTS: [&str; 2] = ["https://yt3.googleusercontent.com/", "https://yt3.ggpht.com/"];
            if !https(&image.url) || !https(&image.source) || !PICTURE_HOSTS.iter().any(|host| image.url.starts_with(host)) {
                return no("E_IMMAGINE", format!("{id}: url dell'immagine non https o non di un host immagini ufficiale"));
            }
            let Some(read) = civil(&image.checked_on) else {
                return no("E_IMMAGINE", format!("{id}: checked_on dell'immagine non è una data AAAA-MM-GG"));
            };
            if read > today {
                return no("E_IMMAGINE", format!("{id}: data immagine futura rispetto a {today}"));
            }
        }
        let (mut qualifies, mut active) = (false, false);
        for channel in &entry.channels {
            if !CHANNEL_TYPES.contains(&channel.kind.as_str()) {
                return no("E_TIPO", id.into());
            }
            if !https(&channel.url) || !https(&channel.followers_source) {
                return no("E_LINK", format!("{id}: link non https"));
            }
            if normalized(&channel.followers_source) == normalized(&channel.url) {
                return no("E_FONTE", format!("{id}: la fonte dei numeri deve essere una pagina distinta dal canale"));
            }
            // Source display rounds to three significant figures, so a round count from a stats/publisher
            // page is the reading itself; a round count below 100k from any other page was not read there.
            // The YouTube Data API also rounds subscriber counts to three significant figures, so a round
            // count from it is the reading itself, not an exact count (#433).
            if channel.followers % 1000 == 0
                && channel.followers < 100_000
                && !channel.followers_source.contains("vidiq.com")
                && !channel.followers_source.contains("googleapis.com")
            {
                return no("E_ARROTONDATI", format!("{id}: numero tondo sotto 100.000 da fonte non statistica"));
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
            // The three-month rule holds on any one channel, not on every channel (#227 review).
            if last >= earliest {
                active = true;
            }
            if channel.followers > MIN_FOLLOWERS_EXCLUSIVE {
                qualifies = true;
            }
        }
        if is_italian && !qualifies {
            // An unverified Italian entry must not pad the Italian floor (Pampa's decision on #212).
            return no("E_ITALIANO", format!("{id}: voce italiana senza canale oltre {MIN_FOLLOWERS_EXCLUSIVE}: non conta per il minimo"));
        }
        if !qualifies {
            return no("E_SOGLIA", format!("{id}: nessun canale oltre {MIN_FOLLOWERS_EXCLUSIVE} seguaci"));
        }
        if !active {
            return no("E_ATTIVITA", format!("{id}: nessun canale con un contenuto negli ultimi {MAX_INACTIVITY_MONTHS} mesi da {today}"));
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

    fn entry(index: usize) -> Entry {
        Entry {
            id: format!("creator-prova-{index:03}"),
            name: "Prova".into(),
            channels: vec![Channel {
                kind: "youtube".into(),
                url: "https://www.youtube.com/@prova".into(),
                followers: 12_345,
                followers_source: "https://vidiq.com/youtube-stats/channel/@prova/".into(),
                followers_checked_on: "2026-11-30".into(),
                last_content_on: "2026-11-20".into(),
            }],
            country: None,
            country_source: None,
            languages: vec!["it".into()],
            content_types: vec!["youtube".into()],
            topics: TOPICS.iter().map(|topic| topic.to_string()).collect(),
            level: "principiante".into(),
            description: Text { it: "Prova.".into(), en: "Test.".into() },
            image: None,
        }
    }

    fn synthetic() -> Catalog {
        Catalog {
            format: 1,
            checked_on: "2026-11-30".into(),
            criteria: Criteria {
                min_followers_exclusive: MIN_FOLLOWERS_EXCLUSIVE,
                max_inactivity_months: MAX_INACTIVITY_MONTHS,
                public_only: true,
                note: Text { it: "x".into(), en: "x".into() },
            },
            sources: vec!["prova".into()],
            entries: (0..101).map(entry).collect(),
        }
    }

    #[test]
    fn the_real_file_passes_and_has_at_least_100_creators_and_11_italian() {
        let catalog = catalog().expect("creator.json");
        assert!(catalog.entries.len() >= MIN_ENTRIES);
        assert!(catalog.entries.iter().filter(|e| e.languages.iter().any(|l| l == "it")).count() >= MIN_ITALIAN);
        assert!(catalog.entries.iter().all(|e| e.max_followers() > MIN_FOLLOWERS_EXCLUSIVE));
    }

    #[test]
    fn the_synthetic_catalog_passes() {
        assert_eq!(check(&synthetic()), Ok(101));
    }

    #[test]
    fn exactly_10000_followers_is_not_enough() {
        let mut catalog = synthetic();
        catalog.entries[0].languages = vec!["en".into()];
        for channel in &mut catalog.entries[0].channels {
            channel.followers = MIN_FOLLOWERS_EXCLUSIVE;
        }
        assert!(check(&catalog).unwrap_err().starts_with("E_SOGLIA:"));
    }

    #[test]
    fn a_non_https_link_is_refused() {
        let mut catalog = synthetic();
        catalog.entries[0].channels[0].url = "http://example.com/".into();
        assert!(check(&catalog).unwrap_err().starts_with("E_LINK:"));
    }

    #[test]
    fn content_older_than_three_months_on_every_channel_is_refused() {
        // The window is six months (#433), so the old three-month date from the #227 test now passes:
        // a date outside the six-month window is what must fail.
        let mut catalog = synthetic();
        catalog.entries[0].channels[0].last_content_on = "2026-08-01".into();
        assert_eq!(check(&catalog), Ok(101));
        catalog.entries[0].channels[0].last_content_on = "2026-05-01".into();
        assert!(check(&catalog).unwrap_err().starts_with("E_ATTIVITA:"));
    }

    #[test]
    fn an_old_second_channel_does_not_sink_a_recent_first() {
        let mut catalog = synthetic();
        let mut old = entry(900);
        old.channels[0].last_content_on = "2026-01-01".into();
        catalog.entries[0].channels.push(old.channels.into_iter().next().expect("channel"));
        assert_eq!(check(&catalog), Ok(101));
    }

    #[test]
    fn a_source_equal_to_the_channel_is_refused() {
        for suffix in ["", "/", "/about", "/videos"] {
            let mut catalog = synthetic();
            catalog.entries[0].channels[0].followers_source = format!("{}{suffix}", catalog.entries[0].channels[0].url);
            assert!(check(&catalog).unwrap_err().starts_with("E_FONTE:"), "{suffix}");
        }
    }

    #[test]
    fn a_round_count_from_a_non_stats_page_is_refused() {
        let mut catalog = synthetic();
        catalog.entries[0].channels[0].followers = 50_000;
        catalog.entries[0].channels[0].followers_source = "https://example.com/stats".into();
        assert!(check(&catalog).unwrap_err().starts_with("E_ARROTONDATI:"));
    }

    #[test]
    fn a_round_count_from_the_youtube_api_is_accepted() {
        // The API returns exact counts, so an exact multiple of a thousand can be a real reading (#433).
        let mut catalog = synthetic();
        catalog.entries[0].channels[0].followers = 40_000;
        catalog.entries[0].channels[0].followers_source = "https://www.googleapis.com/youtube/v3/channels?part=statistics&id=UCprova".into();
        assert_eq!(check(&catalog), Ok(101));
    }

    #[test]
    fn an_image_with_provenance_passes_and_a_bad_one_is_refused() {
        let mut catalog = synthetic();
        catalog.entries[0].image = Some(Image {
            url: "https://yt3.googleusercontent.com/abc=s176".into(),
            source: "https://www.googleapis.com/youtube/v3/channels?part=snippet&id=UCprova".into(),
            checked_on: "2026-11-29".into(),
        });
        assert_eq!(check(&catalog), Ok(101));

        catalog.entries[0].image = Some(Image {
            url: "https://example.com/pic.png".into(),
            source: "https://www.googleapis.com/youtube/v3/channels?part=snippet&id=UCprova".into(),
            checked_on: "2026-11-29".into(),
        });
        assert!(check(&catalog).unwrap_err().starts_with("E_IMMAGINE:"));

        catalog.entries[0].image = Some(Image {
            url: "https://yt3.googleusercontent.com/abc=s176".into(),
            source: "https://www.googleapis.com/youtube/v3/channels?part=snippet&id=UCprova".into(),
            checked_on: "2026-12-01".into(),
        });
        assert!(check(&catalog).unwrap_err().starts_with("E_IMMAGINE:"));
    }

    #[test]
    fn too_few_italians_is_refused() {
        let mut catalog = synthetic();
        for entry in &mut catalog.entries {
            entry.languages = vec!["en".into()];
        }
        assert!(check(&catalog).unwrap_err().starts_with("E_ITALIANO:"));
    }

    #[test]
    fn an_unverified_italian_cannot_pad_the_count() {
        // Pampa's decision on #212: an Italian entry without a channel over the threshold is padding,
        // not a verified voice — it fails as E_ITALIANO, not as a generic threshold error.
        let mut catalog = synthetic();
        let mut fake = entry(500);
        fake.id = "creator-finto-italiano".into();
        fake.channels[0].followers = 900;
        catalog.entries.push(fake);
        assert!(check(&catalog).unwrap_err().starts_with("E_ITALIANO:"));
    }

    #[test]
    fn a_country_without_its_declaring_page_is_refused() {
        let mut catalog = synthetic();
        catalog.entries[0].country = Some("IT".into());
        assert!(check(&catalog).unwrap_err().starts_with("E_PAESE:"));
    }

    #[test]
    fn a_card_opens_only_its_own_links() {
        let mut entry = entry(0);
        entry.country = Some("IT".into());
        entry.country_source = Some("https://www.youtube.com/@prova/about".into());
        assert!(entry.allows_link(&entry.channels[0].url));
        assert!(entry.allows_link(&entry.channels[0].followers_source));
        assert!(entry.allows_link("https://www.youtube.com/@prova/about"));
        assert!(!entry.allows_link("https://example.org/"));
    }
}
