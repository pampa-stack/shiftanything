//! The signed list of verified apps that Sh*ftAnything downloads on its own (#10).
//!
//! Pure data and checks: no network and no disk (the desktop shell does those in `crates/native`).
//! The file says which apps are verified for each system and architecture: it only chooses among
//! recipes already compiled into the app. The one exception is the automatic checks (#208), which
//! can make a recipe for a built-in card ([`crate::standard`]). The install checks (asset, checksum,
//! publisher signature) still apply. See `docs/catalogo-remoto.md`.
//!
//! File: one line with the base64 Ed25519 signature, then the exact signed JSON bytes.

use std::collections::{BTreeMap, BTreeSet};

pub use ed25519_dalek::VerifyingKey;
use ed25519_dalek::pkcs8::DecodePublicKey;
pub use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::hosted_catalog::{MAX_SIGNATURE_BYTES, check_signature};
use crate::platform::{Arch, Os, Platform};

/// Release `catalogo` of the project: a fixed name, so the app never follows a different path.
pub const RELEASE_ASSET_PREFIX: &str = "https://github.com/pampa-stack/shiftanything/releases/download/catalogo/";
pub const ASSET_URL: &str = "https://github.com/pampa-stack/shiftanything/releases/download/catalogo/shift-catalog-v1.signed";
/// The file that also carries cards (#81). The v1 file stays as it is for the apps that only read it (0.22.0).
pub const ASSET_URL_V2: &str = "https://github.com/pampa-stack/shiftanything/releases/download/catalogo/shift-catalog-v2.signed";
pub const REPO_ASSET_URL: &str = "https://github.com/pampa-stack/shiftanything/releases/download/catalogo/shift-repo-v1.signed";
/// The AI catalog feed (0.30): up to 10,000 entries in the same envelope and under the same 16 MiB cap as the Repo feed.
pub const AI_ASSET_URL: &str = "https://github.com/pampa-stack/shiftanything/releases/download/catalogo/shift-ai-v1.signed";
pub const MAX_REPO_BODY_BYTES: usize = 16 << 20;
pub const MAX_REPO_FILE_BYTES: usize = MAX_REPO_BODY_BYTES + MAX_SIGNATURE_BYTES + 1;
pub const PUBLIC_KEY_PEM: &str = include_str!("../assets/shift-catalog-public-key.pem");
/// Signed JSON only; the signature line comes on top of this.
pub const MAX_BODY_BYTES: usize = 4 << 20;
pub const MAX_IDS_PER_PLATFORM: usize = 2000;
pub const MAX_SYSTEMS: usize = 8;
pub const MAX_ARCHITECTURES: usize = 8;
pub const MAX_ID_BYTES: usize = 80;
/// Older than this, the interface says so: a signature proves who wrote the file, not when.
pub const STALE_AFTER_DAYS: i64 = 30;
/// At most this many cards in a v2 file.
pub const MAX_CARDS: usize = 2000;

/// Which of the two files: the list of verified apps (v1), or that list plus cards (v2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    V1,
    V2,
}

impl Format {
    pub fn file_name(self) -> &'static str {
        match self {
            Self::V1 => "shift-catalog-v1.signed",
            Self::V2 => "shift-catalog-v2.signed",
        }
    }
    pub fn url(self) -> &'static str {
        match self {
            Self::V1 => ASSET_URL,
            Self::V2 => ASSET_URL_V2,
        }
    }
    fn number(self) -> u32 {
        match self {
            Self::V1 => 1,
            Self::V2 => 2,
        }
    }
}

/// system → architecture → app ids, as in `verified-platforms.json`.
pub type Verified = BTreeMap<String, BTreeMap<String, BTreeSet<String>>>;

/// Why a file was not used. Short codes: the interface turns them into a sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reject {
    KeyNotConfigured,
    Network,
    NotPublished,
    TooLarge,
    MissingSignature,
    BadSignature,
    Malformed,
    UnsupportedFormat,
    Older,
    SameSequenceDifferentBytes,
    CountMismatch,
    InvalidDate,
    /// A v2 file dated after tomorrow: a signature does not prove a date, so a file from the future is refused.
    FutureDate,
    /// A v2 `sequence` is `AAAAMMGGnn`: it must say the same day as `date`.
    SequenceDateMismatch,
    TooManyEntries,
    InvalidId,
    /// No folder to keep the saved copy in.
    NoStorage,
    /// A verification profile: it never downloads, so a proof gives the same result everywhere.
    IsolatedProfile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Remote,
    Cache,
    Bundled,
}

/// What a file must beat: the highest `sequence` already seen (cache or built in), and the exact
/// bytes of that edition, so the same `sequence` with other bytes is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Baseline {
    pub sequence: u64,
    pub body_sha256: Option<String>,
}

/// What the cards of a file did against the cards of this version of the app, for the interface.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CardsInfo {
    pub new: usize,
    pub changed: usize,
    pub discarded_total: usize,
    /// The first ones, with the reason (at most 20).
    pub discarded: Vec<crate::shift_cards::Discard>,
    /// `false` when the cards could not be used (the file had none, was not newer than the built-in one, or the
    /// cards were already read before they could be installed).
    pub applied: bool,
}

/// A verified list. `body_sha256` is lowercase hex of the signed JSON bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
    pub sequence: u64,
    pub date: String,
    pub verified: Verified,
    pub body_sha256: String,
    /// Cards of a v2 file, as signed (not checked yet: `shift_cards::merge` does that). Empty for a v1 file.
    pub cards: Vec<serde_json::Value>,
    /// Automatic checks of a v2 file (#208), internal data only. Empty for a v1 file.
    pub auto_checked: crate::auto_check::AutoChecked,
}

impl Catalog {
    /// An empty `body_sha256` means the bytes of this edition are not known (the built-in v2 list).
    pub fn baseline(&self) -> Baseline {
        Baseline { sequence: self.sequence, body_sha256: (!self.body_sha256.is_empty()).then(|| self.body_sha256.clone()) }
    }

    /// The v2 list built into the app: the same verified apps, the sequence and date of the `v2` block of the edition.
    pub fn bundled_v2(verified_json: &str, edition_json: &str) -> Result<Self, String> {
        Self::bundled_v2_with(verified_json, edition_json, None, None)
    }

    /// [`Self::bundled_v2`] with the automatic checks built into the app (#208).
    /// The embedded checks have their own dates and can be newer than the signed edition (#593).
    pub fn bundled_v2_with(verified_json: &str, edition_json: &str, auto_json: Option<&str>, today: Option<Date>) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Edition {
            v2: Block,
        }
        #[derive(Deserialize)]
        struct Block {
            sequence: u64,
            date: String,
        }
        let edition: Edition = serde_json::from_str(edition_json).map_err(|e| format!("invalid catalog edition: {e}"))?;
        let v1 = Self::bundled(verified_json, edition_json)?;
        let v2_day = parse_date(&edition.v2.date).map_err(|why| format!("invalid v2 edition date: {why:?}"))?;
        let mut catalog = Self { sequence: edition.v2.sequence, date: edition.v2.date, body_sha256: String::new(), ..v1 };
        if let Some(json) = auto_json {
            catalog.auto_checked = read_auto_checked(json, today.unwrap_or(v2_day));
        }
        Ok(catalog)
    }

    /// The list built into the app, from `verified-platforms.json` and `catalog-edition.json`.
    pub fn bundled(verified_json: &str, edition_json: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Edition {
            sequence: u64,
            date: String,
            file_sha256: String,
        }
        let edition: Edition = serde_json::from_str(edition_json).map_err(|e| format!("invalid catalog edition: {e}"))?;
        let verified: BTreeMap<String, BTreeMap<String, Vec<String>>> =
            serde_json::from_str(verified_json).map_err(|e| format!("invalid verified platforms: {e}"))?;
        let verified = sets(verified).map_err(|why| format!("invalid verified platforms: {why:?}"))?;
        parse_date(&edition.date).map_err(|why| format!("invalid edition date: {why:?}"))?;
        Ok(Self {
            sequence: edition.sequence,
            date: edition.date,
            verified,
            body_sha256: edition.file_sha256,
            cards: Vec::new(),
            auto_checked: Default::default(),
        })
    }
}

/// The automatic checks built into the app (#208): a malformed list loses only
/// itself, never the proven apps built in with it.
fn read_auto_checked(json: &str, latest_day: Date) -> crate::auto_check::AutoChecked {
    serde_json::from_str(json).map(|value| read_auto_entries(&value, latest_day)).unwrap_or_default()
}

/// Which list this run uses, ready for the interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CatalogInfo {
    pub source: Source,
    pub sequence: u64,
    pub date: String,
    /// Apps offered «Installa» for this system and architecture in this version: proven plus fresh automatic checks (#468).
    pub platform_count: Option<usize>,
    /// Listed for this platform but without a recipe in this version of the app.
    pub needs_update: usize,
    pub age_days: Option<i64>,
    pub stale: bool,
    /// Why a newer list was not used (network, signature, too old …); absent when the best one won.
    pub reason: Option<Reject>,
    /// What the file's cards did (#81); all zero for a list without cards.
    pub cards: CardsInfo,
}

/// The list the app uses for this run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Active {
    pub verified: Verified,
    /// The automatic checks worth using in this run (#208): fresh on `today` and with a recipe compiled
    /// into this version. Chosen once, before anything asks `pick_asset`.
    pub auto: crate::auto_check::AutoChecked,
    /// Every automatic check of the list, the expired ones marked: what the recipes of this run are built
    /// from ([`crate::standard`]) and what binds the packages they may take, so an app installed on an
    /// old check is still managed and never updated unchecked.
    pub recipes: crate::auto_check::AutoChecked,
    pub info: CatalogInfo,
}

impl Active {
    /// Keeps only ids with a compiled recipe (`known`); the rest only counts as «needs a new version».
    /// The automatic checks are kept by the same rule and only while fresh.
    pub fn new(
        catalog: &Catalog,
        source: Source,
        reason: Option<Reject>,
        platform: Option<(&str, &str)>,
        today: Option<Date>,
        known: impl Fn(&str) -> bool,
    ) -> Self {
        let mut needs_update = 0;
        let mut verified = Verified::new();
        for (system, architectures) in &catalog.verified {
            for (architecture, ids) in architectures {
                let usable: BTreeSet<_> = ids.iter().filter(|id| known(id)).cloned().collect();
                if platform == Some((system.as_str(), architecture.as_str())) {
                    needs_update = ids.len() - usable.len();
                }
                verified.entry(system.clone()).or_default().insert(architecture.clone(), usable);
            }
        }
        let age_days =
            today.zip(parse_date(&catalog.date).ok()).and_then(|(today, date)| today.since(date).ok()).map(|span| i64::from(span.get_days()));
        let stale = age_days.is_some_and(|days| days > STALE_AFTER_DAYS);
        let info = CatalogInfo {
            source,
            sequence: catalog.sequence,
            date: catalog.date.clone(),
            platform_count: None,
            needs_update,
            age_days,
            stale,
            reason,
            cards: CardsInfo::default(),
        };
        // A proven app needs no check, and a check can only name a recipe of this version or a built-in card.
        let mut recipes = catalog.auto_checked.clone();
        for (system, architectures) in &mut recipes {
            for (architecture, entries) in architectures {
                let proven = verified.get(system).and_then(|a| a.get(architecture));
                entries.retain(|id, _| !proven.is_some_and(|ids| ids.contains(id)) && (known(id) || crate::standard::has_card(id)));
            }
        }
        crate::auto_check::mark_expired(&mut recipes, today);
        // #352: an older signed catalog can still offer Clipy. Keep the recipe to manage installed copies.
        if let Some(entry) = recipes.get_mut("macos").and_then(|arches| arches.get_mut("arm64")).and_then(|entries| entries.get_mut("clipy")) {
            entry.expired = true;
        }
        let auto = crate::auto_check::usable(&recipes, today, |_| true);
        let mut active = Self { verified, auto, recipes, info };
        // The number the status bar shows is the number of «Installa» (#468): one source, the same set.
        active.info.platform_count = platform.map(|(system, architecture)| active.offered_ids(system, architecture).len());
        active
    }

    /// The ids offered «Installa» for one system and architecture (#468): the proven apps, the ones that
    /// passed a fresh automatic check, and on Apple Silicon the ones installed after the person's consent.
    /// The one set behind the button, the filter «Si installano qui» and the number in the status bar.
    pub fn offered_ids(&self, system: &str, architecture: &str) -> BTreeSet<String> {
        let mut ids = self.ids(system, architecture).cloned().unwrap_or_default();
        let platform = crate::auto_check::platform_of(system, architecture);
        // Only a check this version can install from: a rule or an identity it lacks gives no button (the same gate as `standard::installable`).
        if let Some((platform, entries)) = platform.zip(self.auto.get(system).and_then(|architectures| architectures.get(architecture))) {
            ids.extend(entries.iter().filter(|(_, entry)| !entry.expired && crate::standard::installable(entry, platform)).map(|(id, _)| id.clone()));
        }
        if platform == Some(Platform { os: Os::MacOs, arch: Arch::Arm64 }) {
            ids.extend(crate::mac_consent::offered(Platform { os: Os::MacOs, arch: Arch::Arm64 }).map(str::to_owned));
        }
        ids
    }

    /// The ids whose automatic check counts for one system and architecture in this run (empty when none).
    pub fn auto_ids(&self, system: &str, architecture: &str) -> BTreeSet<String> {
        crate::auto_check::ids(&self.auto, system, architecture)
    }

    /// The same list with what its cards did (#81).
    pub fn with_cards(mut self, cards: CardsInfo) -> Self {
        self.info.cards = cards;
        self
    }

    /// Verified ids for one system and architecture (empty when the list has none).
    pub fn ids(&self, system: &str, architecture: &str) -> Option<&BTreeSet<String>> {
        self.verified.get(system).and_then(|a| a.get(architecture))
    }
}

/// The public key compiled in, or why there is none.
pub fn pinned_key() -> Result<VerifyingKey, Reject> {
    key_from_pem(PUBLIC_KEY_PEM)
}

/// A public key in PEM (SPKI) form, or `KeyNotConfigured` when the text is not one.
pub fn key_from_pem(pem: &str) -> Result<VerifyingKey, Reject> {
    VerifyingKey::from_public_key_pem(pem).map_err(|_| Reject::KeyNotConfigured)
}

/// Splits the file into the signature line and the signed bytes.
pub fn split(file: &[u8]) -> Result<(&[u8], &[u8]), Reject> {
    split_capped(file, MAX_BODY_BYTES)
}

fn split_capped(file: &[u8], max_bytes: usize) -> Result<(&[u8], &[u8]), Reject> {
    if file.len() > max_bytes + MAX_SIGNATURE_BYTES + 1 {
        return Err(Reject::TooLarge);
    }
    let end = file.iter().position(|b| *b == b'\n').ok_or(Reject::MissingSignature)?;
    if end > MAX_SIGNATURE_BYTES {
        return Err(Reject::MissingSignature);
    }
    Ok((&file[..end], &file[end + 1..]))
}

/// Authenticates the Repo payload with the same envelope and pinned key as the app catalog.
pub fn verify_repo_payload(file: &[u8]) -> Result<&[u8], Reject> {
    verified_body(file, &pinned_key()?, MAX_REPO_BODY_BYTES)
}

/// Authenticates the AI catalog payload: the same envelope, pinned key and cap as the Repo feed.
pub fn verify_ai_payload(file: &[u8]) -> Result<&[u8], Reject> {
    verified_body(file, &pinned_key()?, MAX_REPO_BODY_BYTES)
}

fn verified_body<'a>(file: &'a [u8], key: &VerifyingKey, max_bytes: usize) -> Result<&'a [u8], Reject> {
    let (signature, body) = split_capped(file, max_bytes)?;
    if body.len() > max_bytes {
        return Err(Reject::TooLarge);
    }
    check_signature(body, signature, max_bytes, key).map_err(|_| Reject::BadSignature)?;
    Ok(body)
}

/// Checks a whole downloaded or cached v1 file. Order: size → signature → parse → format → age →
/// shape. Nothing is parsed before the signature is checked.
pub fn verify(file: &[u8], key: &VerifyingKey, baseline: &Baseline) -> Result<Catalog, Reject> {
    verify_as(Format::V1, file, key, baseline, None)
}

/// The same checks for a v2 file, plus its own: `sequence` is `AAAAMMGGnn` and says the day of `date`,
/// `date` is at most tomorrow (`today`, when known), the cards are at most [`MAX_CARDS`] and `card_count` is their number.
pub fn verify_v2(file: &[u8], key: &VerifyingKey, baseline: &Baseline, today: Option<Date>) -> Result<Catalog, Reject> {
    verify_as(Format::V2, file, key, baseline, today)
}

pub fn verify_as(format: Format, file: &[u8], key: &VerifyingKey, baseline: &Baseline, today: Option<Date>) -> Result<Catalog, Reject> {
    let body = verified_body(file, key, MAX_BODY_BYTES)?;
    #[derive(Deserialize)]
    struct Head {
        format: u32,
    }
    let head: Head = serde_json::from_slice(body).map_err(|_| Reject::Malformed)?;
    if head.format != format.number() {
        return Err(Reject::UnsupportedFormat);
    }
    #[derive(Deserialize)]
    struct Document {
        sequence: u64,
        date: String,
        verified_platforms: BTreeMap<String, BTreeMap<String, Vec<String>>>,
        counts: BTreeMap<String, BTreeMap<String, usize>>,
        #[serde(default)]
        cards: Vec<serde_json::Value>,
        card_count: Option<usize>,
        #[serde(default)]
        auto_checked: serde_json::Value,
    }
    let document: Document = serde_json::from_slice(body).map_err(|_| Reject::Malformed)?;
    let body_sha256 = format!("{:x}", Sha256::digest(body));
    if document.sequence < baseline.sequence {
        return Err(Reject::Older);
    }
    if document.sequence == baseline.sequence && baseline.body_sha256.as_ref().is_some_and(|known| *known != body_sha256) {
        return Err(Reject::SameSequenceDifferentBytes);
    }
    let day = parse_date(&document.date)?;
    let cards = if format == Format::V2 {
        v2_checks(&document.date, day, document.sequence, document.cards, document.card_count, today)?
    } else {
        Vec::new()
    };
    let listed: BTreeMap<_, BTreeMap<_, _>> =
        document.verified_platforms.iter().map(|(s, a)| (s.clone(), a.iter().map(|(arch, ids)| (arch.clone(), ids.len())).collect())).collect();
    let verified = sets(document.verified_platforms)?;
    if listed != document.counts {
        return Err(Reject::CountMismatch);
    }
    // Automatic checks travel only in v2 (#208); a v1 file keeps them empty. A bad entry is
    // dropped on its own: a future format must never take the signed list (proven apps included).
    let auto_checked = if format == Format::V2 { read_auto_entries(&document.auto_checked, day) } else { Default::default() };
    Ok(Catalog { sequence: document.sequence, date: document.date, verified, body_sha256, cards, auto_checked })
}

/// The automatic checks of a v2 value (#208), entry by entry: known systems and ids, a format
/// proven on that system, a release tag and a file name the launcher would accept, a lowercase
/// hex hash, and a real date at most `latest_day` (the file date for signed catalogs).
/// Anything else is dropped, never fatal.
fn read_auto_entries(value: &serde_json::Value, latest_day: Date) -> crate::auto_check::AutoChecked {
    use crate::auto_check::{self as auto, AutoCheck, proven_kinds};

    let mut kept = auto::AutoChecked::new();
    let Some(systems) = value.as_object() else { return kept };
    for (system, architectures) in systems.iter().take(MAX_SYSTEMS) {
        let Some(architectures) = architectures.as_object() else { continue };
        for (architecture, entries) in architectures.iter().take(MAX_ARCHITECTURES) {
            let Some(platform) = auto::platform_of(system, architecture) else { continue };
            let Some(entries) = entries.as_object() else { continue };
            let mut kept_entries: BTreeMap<String, AutoCheck> = BTreeMap::new();
            for (id, raw) in entries {
                if !id_ok(id) {
                    continue;
                }
                let Ok(entry) = serde_json::from_value::<AutoCheck>(raw.clone()) else { continue };
                let well_formed = proven_kinds(platform).contains(&entry.kind)
                    && crate::release::valid_tag(&entry.tag)
                    && crate::release::valid_file_name(&entry.asset)
                    && crate::release::is_hex64(&entry.sha256)
                    && entry.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                    && match entry.source {
                        auto::Source::Digest | auto::Source::Flathub => entry.url.is_none(),
                        auto::Source::Winget | auto::Source::Homebrew => entry.url.as_deref().is_some_and(|url| {
                            url.starts_with("https://")
                                && !url.contains([' ', '\\', '?', '#'])
                                && !url.to_ascii_lowercase().contains("%2e")
                                && !url.contains("/../")
                                && !url.contains("/./")
                        }),
                    }
                    && auto::source_carries_kind(entry.source, entry.kind)
                    && (entry.kind != crate::platform::PackageKind::Msi
                        || entry.scope.is_none()
                        || (entry.source == auto::Source::Digest && auto::machine_scope(&entry)))
                    && parse_date(&entry.date).is_ok_and(|checked| checked <= latest_day)
                    && entry.mac.as_ref().is_none_or(auto::MacIdentity::well_formed)
                    && entry.archive.as_ref().is_none_or(auto::ArchiveShape::well_formed)
                    && entry.rule.as_ref().is_none_or(|rule| id_ok(&rule.replace('_', "-")));
                if well_formed {
                    kept_entries.insert(id.clone(), entry);
                }
            }
            let kept_entries: BTreeMap<_, _> = kept_entries.into_iter().take(MAX_IDS_PER_PLATFORM).collect();
            if !kept_entries.is_empty() {
                kept.entry(system.clone()).or_default().insert(architecture.clone(), kept_entries);
            }
        }
    }
    kept
}

fn v2_checks(
    date: &str,
    day: Date,
    sequence: u64,
    cards: Vec<serde_json::Value>,
    card_count: Option<usize>,
    today: Option<Date>,
) -> Result<Vec<serde_json::Value>, Reject> {
    let digits: u64 = date.replace('-', "").parse().map_err(|_| Reject::InvalidDate)?;
    if sequence / 100 != digits {
        return Err(Reject::SequenceDateMismatch);
    }
    if today.is_some_and(|today| today.tomorrow().is_ok_and(|limit| day > limit)) {
        return Err(Reject::FutureDate);
    }
    if cards.len() > MAX_CARDS {
        return Err(Reject::TooManyEntries);
    }
    if card_count != Some(cards.len()) {
        return Err(Reject::CountMismatch);
    }
    Ok(cards)
}

fn parse_date(date: &str) -> Result<Date, Reject> {
    if date.len() != 10 {
        return Err(Reject::InvalidDate);
    }
    date.parse().map_err(|_| Reject::InvalidDate)
}

fn name_ok(name: &str) -> bool {
    !name.is_empty() && name.len() <= 16 && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

pub fn id_ok(id: &str) -> bool {
    !id.is_empty() && id.len() <= MAX_ID_BYTES && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_' | b'.'))
}

/// Applies the caps and turns the lists into sets; a repeated id is an error.
fn sets(lists: BTreeMap<String, BTreeMap<String, Vec<String>>>) -> Result<Verified, Reject> {
    if lists.len() > MAX_SYSTEMS {
        return Err(Reject::TooManyEntries);
    }
    let mut verified = Verified::new();
    for (system, architectures) in lists {
        if architectures.len() > MAX_ARCHITECTURES {
            return Err(Reject::TooManyEntries);
        }
        if !name_ok(&system) {
            return Err(Reject::InvalidId);
        }
        for (architecture, ids) in architectures {
            if ids.len() > MAX_IDS_PER_PLATFORM {
                return Err(Reject::TooManyEntries);
            }
            if !name_ok(&architecture) || !ids.iter().all(|id| id_ok(id)) {
                return Err(Reject::InvalidId);
            }
            let count = ids.len();
            let set: BTreeSet<_> = ids.into_iter().collect();
            if set.len() != count {
                return Err(Reject::Malformed);
            }
            verified.entry(system.clone()).or_default().insert(architecture, set);
        }
    }
    Ok(verified)
}

#[cfg(test)]
mod tests {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use ed25519_dalek::{Signer, SigningKey};

    use super::*;

    // A test-only key made inside the test run: it signs nothing outside the tests.
    fn key() -> SigningKey {
        SigningKey::from_bytes(&[9; 32])
    }

    fn body(sequence: u64, extra: &str) -> String {
        format!(
            r#"{{"format":1,"sequence":{sequence},"date":"2026-12-04","verified_platforms":{{"linux":{{"x64":["alpha","beta"]}},"macos":{{"arm64":["alpha"]}}}},"counts":{{"linux":{{"x64":2}},"macos":{{"arm64":1}}}}{extra}}}"#
        )
    }

    fn signed(body: &str) -> Vec<u8> {
        signed_with(&key(), body.as_bytes())
    }

    fn signed_with(key: &SigningKey, body: &[u8]) -> Vec<u8> {
        let mut file = STANDARD.encode(key.sign(body).to_bytes()).into_bytes();
        file.push(b'\n');
        file.extend_from_slice(body);
        file
    }

    #[test]
    fn repo_envelope_checks_the_same_signature_over_the_exact_bytes() {
        let payload = br#"{"format":"shift-repo-v1","entries":[]}"#;
        let mut file = signed_with(&key(), payload);
        assert_eq!(verified_body(&file, &key().verifying_key(), MAX_REPO_BODY_BYTES), Ok(payload.as_slice()));
        file.push(b' ');
        assert_eq!(verified_body(&file, &key().verifying_key(), MAX_REPO_BODY_BYTES), Err(Reject::BadSignature));
        assert_eq!(verified_body(payload, &key().verifying_key(), MAX_REPO_BODY_BYTES), Err(Reject::MissingSignature));
    }

    #[test]
    fn ai_envelope_accepts_ten_thousand_entries_under_the_cap_and_refuses_a_changed_byte() {
        let entry = r#"{"id":"ai-a--b","text":"x"}"#;
        let payload = format!(r#"{{"format":"shift-ai-v1","entries":[{}]}}"#, vec![entry; 10_000].join(","));
        assert!(payload.len() < MAX_REPO_BODY_BYTES);
        let mut file = signed_with(&key(), payload.as_bytes());
        assert_eq!(verified_body(&file, &key().verifying_key(), MAX_REPO_BODY_BYTES), Ok(payload.as_bytes()));
        let last = file.len() - 2;
        file[last] ^= 1;
        assert_eq!(verified_body(&file, &key().verifying_key(), MAX_REPO_BODY_BYTES), Err(Reject::BadSignature));
    }

    fn none() -> Baseline {
        Baseline { sequence: 0, body_sha256: None }
    }

    fn verify_ok(file: &[u8]) -> Catalog {
        verify(file, &key().verifying_key(), &none()).unwrap()
    }

    fn rejected(file: &[u8], baseline: &Baseline) -> Reject {
        verify(file, &key().verifying_key(), baseline).unwrap_err()
    }

    #[test]
    fn a_valid_file_is_read_and_unknown_fields_are_ignored() {
        let catalog = verify_ok(&signed(&body(5, r#","future_field":{"x":1}"#)));
        assert_eq!((catalog.sequence, catalog.date.as_str()), (5, "2026-12-04"));
        assert_eq!(catalog.verified["linux"]["x64"].len(), 2);
    }

    #[test]
    fn wrong_key_changed_byte_empty_or_missing_signature_are_rejected() {
        let file = signed(&body(5, ""));
        let other = SigningKey::from_bytes(&[3; 32]);
        assert_eq!(verify(&file, &other.verifying_key(), &none()), Err(Reject::BadSignature));
        let mut changed = file.clone();
        *changed.last_mut().unwrap() = b' ';
        assert_eq!(rejected(&changed, &none()), Reject::BadSignature);
        let (_, text) = split(&file).unwrap();
        assert_eq!(rejected(text, &none()), Reject::MissingSignature);
        let mut empty = b"\n".to_vec();
        empty.extend_from_slice(text);
        assert_eq!(rejected(&empty, &none()), Reject::BadSignature);
        let mut not_base64 = b"not-base64!\n".to_vec();
        not_base64.extend_from_slice(text);
        assert_eq!(rejected(&not_base64, &none()), Reject::BadSignature);
    }

    #[test]
    fn a_truncated_file_is_rejected() {
        let file = signed(&body(5, ""));
        for cut in [1, 10, file.len() / 2] {
            assert!(verify(&file[..file.len() - cut], &key().verifying_key(), &none()).is_err(), "cut {cut}");
        }
    }

    #[test]
    fn a_file_over_the_cap_is_rejected_before_anything_else() {
        let big = vec![b'a'; MAX_BODY_BYTES + MAX_SIGNATURE_BYTES + 2];
        assert_eq!(rejected(&big, &none()), Reject::TooLarge);
        let mut text = body(5, "").into_bytes();
        text.resize(MAX_BODY_BYTES + 1, b' ');
        assert_eq!(rejected(&signed_with(&key(), &text), &none()), Reject::TooLarge);
    }

    #[test]
    fn an_older_sequence_is_rejected_and_the_same_one_only_with_the_same_bytes() {
        let current = verify_ok(&signed(&body(7, "")));
        assert_eq!(rejected(&signed(&body(6, "")), &current.baseline()), Reject::Older);
        assert_eq!(verify(&signed(&body(7, "")), &key().verifying_key(), &current.baseline()), Ok(current.clone()));
        assert_eq!(rejected(&signed(&body(7, r#","note":"other""#)), &current.baseline()), Reject::SameSequenceDifferentBytes);
        assert!(verify(&signed(&body(8, "")), &key().verifying_key(), &current.baseline()).is_ok());
    }

    #[test]
    fn counts_format_and_date_are_checked() {
        let wrong = body(5, "").replace(r#""x64":2"#, r#""x64":3"#);
        assert_eq!(rejected(&signed(&wrong), &none()), Reject::CountMismatch);
        let future = body(5, "").replace(r#""format":1"#, r#""format":2"#);
        assert_eq!(rejected(&signed(&future), &none()), Reject::UnsupportedFormat);
        for date in ["2026-13-01", "26-12-04", "2026-12-4", "not a date"] {
            let text = body(5, "").replace("2026-12-04", date);
            assert_eq!(rejected(&signed(&text), &none()), Reject::InvalidDate, "{date}");
        }
        assert_eq!(rejected(&signed("not json"), &none()), Reject::Malformed);
    }

    #[test]
    fn caps_on_ids_systems_and_names_are_enforced() {
        let ids: Vec<_> = (0..=MAX_IDS_PER_PLATFORM).map(|n| format!("\"a{n}\"")).collect();
        let many = format!(
            r#"{{"format":1,"sequence":5,"date":"2026-12-04","verified_platforms":{{"linux":{{"x64":[{}]}}}},"counts":{{"linux":{{"x64":{}}}}}}}"#,
            ids.join(","),
            ids.len()
        );
        assert_eq!(rejected(&signed(&many), &none()), Reject::TooManyEntries);
        let long = body(5, "").replace("beta", &"b".repeat(MAX_ID_BYTES + 1));
        assert_eq!(rejected(&signed(&long), &none()), Reject::InvalidId);
        for bad in ["Beta", "be ta", "../x", ""] {
            assert_eq!(rejected(&signed(&body(5, "").replace("beta", bad)), &none()), Reject::InvalidId, "{bad:?}");
        }
        let twice = body(5, "").replace("beta", "alpha");
        assert_eq!(rejected(&signed(&twice), &none()), Reject::Malformed);
        let systems: Vec<_> = (0..=MAX_SYSTEMS).map(|n| format!("\"s{n}\":{{}}")).collect();
        let text = format!(r#"{{"format":1,"sequence":5,"date":"2026-12-04","verified_platforms":{{{0}}},"counts":{{{0}}}}}"#, systems.join(","));
        assert_eq!(rejected(&signed(&text), &none()), Reject::TooManyEntries);
    }

    #[test]
    fn only_ids_with_a_recipe_are_usable_and_the_rest_is_counted() {
        let catalog = verify_ok(&signed(&body(5, "")));
        let today = jiff::civil::date(2026, 12, 20);
        let active = Active::new(&catalog, Source::Remote, None, Some(("linux", "x64")), Some(today), |id| id == "alpha");
        assert_eq!(active.ids("linux", "x64").unwrap().iter().collect::<Vec<_>>(), ["alpha"]);
        assert_eq!(active.info.platform_count, Some(1));
        assert_eq!(active.info.needs_update, 1);
        assert_eq!((active.info.age_days, active.info.stale), (Some(16), false));
        let old = Active::new(&catalog, Source::Cache, Some(Reject::Network), None, Some(jiff::civil::date(2027, 2, 1)), |_| true);
        assert!(old.info.stale);
        assert_eq!((old.info.platform_count, old.info.reason), (None, Some(Reject::Network)));
    }

    /// The automatic checks of a run (#208) are fresh and have a recipe, like the verified ids. The status
    /// bar counts the apps offered «Installa» (#468): the proven ones plus the fresh checks, one number.
    #[test]
    fn only_fresh_automatic_checks_with_a_recipe_are_usable() {
        let entry = |date: &str| serde_json::json!({"date": date, "tag": "v1", "asset": "b-1-linux-x86_64.AppImage", "kind": "AppImage", "sha256": "a".repeat(64), "source": "digest", "sample": false});
        let mut document: serde_json::Value = serde_json::from_str(&body_v2(2026120401, "2026-12-04", "[]", 0)).unwrap();
        document["auto_checked"] =
            serde_json::json!({"linux": {"x64": {"alpha": entry("2026-12-04"), "beta": entry("2026-12-04"), "gamma": entry("2026-11-04")}}});
        let catalog = v2(&signed(&document.to_string()), &none()).unwrap();
        let active = Active::new(&catalog, Source::Remote, None, Some(("linux", "x64")), today(), |id| id != "gamma");
        assert_eq!(active.auto_ids("linux", "x64"), ["beta".to_string()].into_iter().collect(), "alpha is proven: it needs no check");
        assert!(active.recipes["linux"]["x64"].contains_key("beta"), "the recipes follow the same rule");
        assert_eq!(
            active.info.platform_count,
            Some(2),
            "the bar counts what has «Installa»: alpha (proven) and beta (fresh check), not gamma (stale)"
        );
        assert_eq!(active.offered_ids("linux", "x64").len(), 2);
        let later = Active::new(&catalog, Source::Cache, None, None, Some(jiff::civil::date(2027, 1, 10)), |_| true);
        assert!(later.auto.is_empty(), "every entry is stale a month later");
        assert!(later.recipes["linux"]["x64"].values().all(|entry| entry.expired), "but each still binds its app, as expired");
        assert!(crate::auto_check::ids(&later.recipes, "linux", "x64").is_empty(), "and offers nothing");
        assert!(Active::new(&catalog, Source::Cache, None, None, None, |_| true).auto.is_empty(), "no clock, no automatic check");
    }

    #[test]
    fn a_fresh_signed_check_cannot_offer_clipy_on_macos() {
        let entry = serde_json::json!({
            "date": "2026-12-04", "tag": "1.4.2", "asset": "Clipy_1.4.2.dmg", "kind": "Dmg",
            "sha256": "a".repeat(64), "size": 10, "source": "digest", "sample": false,
            "mac": {"bundle_id": "com.clipy-app.Clipy", "bundle_name": "Clipy", "team": "BBCHAJ584H"}
        });
        let mut document: serde_json::Value = serde_json::from_str(&body_v2(2026120401, "2026-12-04", "[]", 0)).unwrap();
        document["auto_checked"] = serde_json::json!({"macos": {"arm64": {"clipy": entry}}});
        let catalog = v2(&signed(&document.to_string()), &none()).unwrap();
        let day = jiff::civil::date(2026, 12, 4);
        let active = Active::new(&catalog, Source::Cache, None, Some(("macos", "arm64")), Some(day), |_| true);
        assert!(!active.offered_ids("macos", "arm64").contains("clipy"));
        assert!(!active.auto_ids("macos", "arm64").contains("clipy"));
        let platform = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        assert!(crate::auto_check::checked(&active.recipes, &["clipy"], platform));
        assert!(!crate::auto_check::current(&active.recipes, &["clipy"], platform));
    }

    #[test]
    fn the_bundled_v2_list_reads_checks_newer_than_its_edition() {
        let edition = r#"{"sequence":3,"date":"2026-11-29","content_sha256":"x","file_sha256":"abc","v2":{"sequence":2026113001,"date":"2026-11-30","content_sha256":"y"}}"#;
        let entry = |date: &str| {
            format!(
                r#"{{"linux":{{"x64":{{"alpha":{{"date":"{date}","tag":"v1","asset":"a-1-linux-x86_64.AppImage","kind":"AppImage","sha256":"{}","source":"digest","sample":false}}}}}}}}"#,
                "a".repeat(64)
            )
        };
        let verified = r#"{"linux":{"x64":["alpha"]}}"#;
        let today = Some(jiff::civil::date(2026, 12, 1));
        let catalog = Catalog::bundled_v2_with(verified, edition, Some(&entry("2026-12-01")), today).unwrap();
        let baseline = Catalog::bundled_v2(verified, edition).unwrap();
        assert_eq!(catalog.baseline(), baseline.baseline());
        assert_eq!(catalog.date, baseline.date);
        assert_eq!(catalog.auto_checked["linux"]["x64"]["alpha"].date, "2026-12-01");
        assert!(baseline.auto_checked.is_empty());
        let future = Catalog::bundled_v2_with(verified, edition, Some(&entry("2026-12-02")), today).unwrap();
        assert!(
            future.auto_checked.is_empty() && future.verified["linux"]["x64"].contains("alpha"),
            "a check dated after today is dropped, the list stands"
        );
        let no_clock = Catalog::bundled_v2_with(verified, edition, Some(&entry("2026-11-30")), None).unwrap();
        assert!(no_clock.auto_checked["linux"]["x64"].contains_key("alpha"), "without a clock, keep checks through the edition date");
        let broken = Catalog::bundled_v2_with(verified, edition, Some("{not json"), today).unwrap();
        assert!(broken.auto_checked.is_empty() && broken.verified["linux"]["x64"].contains("alpha"), "a malformed list loses only itself");
        assert!(Catalog::bundled_v2_with(verified, edition, Some("{}"), today).unwrap().auto_checked.is_empty());
    }

    #[test]
    fn the_bundled_list_is_read_from_the_two_embedded_files() {
        let edition = r#"{"sequence":3,"date":"2026-11-29","content_sha256":"x","file_sha256":"abc"}"#;
        let catalog = Catalog::bundled(r#"{"linux":{"x64":["alpha"]}}"#, edition).unwrap();
        assert_eq!((catalog.sequence, catalog.body_sha256.as_str()), (3, "abc"));
        assert!(Catalog::bundled(r#"{"linux":{"x64":["Bad id"]}}"#, edition).is_err());
        assert!(Catalog::bundled("{}", r#"{"sequence":3,"date":"yesterday","file_sha256":"abc"}"#).is_err());
    }

    /// The file the Python tool signs must be the file the Rust verifier accepts: the two sides share no code.
    /// Fixtures made by `tools/catalogo_prova_locale.py` with a throwaway key whose private half was never saved.
    #[test]
    fn a_file_signed_by_the_python_tool_is_accepted_and_a_wrong_key_is_not() {
        let key = key_from_pem(include_str!("../tests/fixtures/shift-catalog-test-public-key.pem")).unwrap();
        let good = include_bytes!("../tests/fixtures/shift-catalog-v1.python-signed");
        let catalog = verify(good, &key, &none()).unwrap();
        assert_eq!((catalog.sequence, catalog.date.as_str()), (2, "2026-11-29"));
        assert_eq!(catalog.verified["linux"]["x64"].len(), 272);
        assert_eq!(verify(include_bytes!("../tests/fixtures/shift-catalog-v1.python-wrong-key"), &key, &none()), Err(Reject::BadSignature));
        // CRLF line endings would change the signed bytes: the signature must fail, never be forgiven.
        let crlf = String::from_utf8(good.to_vec()).unwrap().replace('\n', "\r\n");
        assert!(verify(crlf.as_bytes(), &key, &none()).is_err());
    }

    /// The v2 file the Python tool writes is the file the Rust reader accepts, and its cards go through the merge:
    /// one changed (Handy), one dropped for a changed name (LocalSend), one new. The throwaway private key was never saved.
    #[test]
    fn a_v2_file_signed_by_the_python_tool_is_accepted_and_its_cards_are_merged() {
        let key = key_from_pem(include_str!("../tests/fixtures/shift-catalog-test-public-key-v2.pem")).unwrap();
        let good = include_bytes!("../tests/fixtures/shift-catalog-v2.python-signed");
        let catalog = verify_v2(good, &key, &none(), Some(jiff::civil::date(2026, 11, 30))).unwrap();
        assert_eq!((catalog.sequence, catalog.date.as_str(), catalog.cards.len()), (2026112950, "2026-11-29", 3));
        let merged = crate::shift_cards::merge(&crate::curated::bundled_values(), &catalog.cards, &crate::shift_cards::Context::runtime(None));
        assert_eq!((merged.changed.len(), merged.new.len()), (1, 1));
        assert_eq!(
            merged.discarded.iter().map(|d| (d.id.as_str(), d.code, d.field.as_str())).collect::<Vec<_>>(),
            [("localsend", "locked_field", "name")]
        );
        assert_eq!(merged.changed[0]["stars"]["count"], 99999);
        assert_eq!(verify_v2(include_bytes!("../tests/fixtures/shift-catalog-v2.python-wrong-key"), &key, &none(), None), Err(Reject::BadSignature));
        assert_eq!(verify(good, &key, &none()), Err(Reject::UnsupportedFormat), "0.22.0 reads the v1 reader only and refuses this file");
    }

    #[test]
    fn too_many_architectures_in_one_system_are_rejected() {
        let archs: Vec<_> = (0..=MAX_ARCHITECTURES).map(|n| format!("\"a{n}\":[]")).collect();
        let counts: Vec<_> = (0..=MAX_ARCHITECTURES).map(|n| format!("\"a{n}\":0")).collect();
        let text = format!(
            r#"{{"format":1,"sequence":5,"date":"2026-12-04","verified_platforms":{{"linux":{{{}}}}},"counts":{{"linux":{{{}}}}}}}"#,
            archs.join(","),
            counts.join(",")
        );
        assert_eq!(rejected(&signed(&text), &none()), Reject::TooManyEntries);
    }

    /// The edition built into the app carries the hash of the list it stands for. If the list is
    /// edited without `python3 tools/catalogo_remoto.py release`, an older online file with the same
    /// sequence number would be taken for the same bytes and could bring back a removed app.
    /// The edition is made only at release (#344): a data PR does not touch it, so in a PR the edition may
    /// be older than the list and this only checks that it is well formed; the release sets
    /// `SHIFT_CATALOG_RELEASE=1` and then it must be exactly the list's.
    #[test]
    fn the_embedded_edition_matches_the_embedded_verified_list() {
        #[derive(Deserialize)]
        struct Edition {
            sequence: u64,
            date: String,
            content_sha256: String,
            file_sha256: String,
            v2: EditionV2,
        }
        #[derive(Deserialize)]
        struct EditionV2 {
            sequence: u64,
            date: String,
            content_sha256: String,
        }
        let list = include_str!("../../../apps/shiftanything-tauri-proof/verified-platforms.json");
        let edition = include_str!("../../../apps/shiftanything-tauri-proof/catalog-edition.json");
        let edition: Edition = serde_json::from_str(edition).unwrap();
        let parsed: BTreeMap<String, BTreeMap<String, Vec<String>>> = serde_json::from_str(list).unwrap();
        assert!(edition.sequence >= 1);
        assert!(edition.content_sha256.len() == 64 && edition.file_sha256.len() == 64, "the edition's hashes are sha256");
        assert!(parse_date(&edition.date).is_ok(), "the edition has a valid date");
        assert!(edition.v2.content_sha256.len() == 64 && parse_date(&edition.v2.date).is_ok(), "the v2 block is well formed");
        let digits = edition.v2.sequence.to_string();
        assert_eq!(format!("{}-{}-{}", &digits[..4], &digits[4..6], &digits[6..8]), edition.v2.date, "the v2 sequence says its date");
        if std::env::var("SHIFT_CATALOG_RELEASE").as_deref() != Ok("1") {
            return;
        }
        // Compact JSON with sorted object keys and the ids in file order: what the script hashes.
        let canonical = serde_json::to_string(&parsed).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(canonical.as_bytes())),
            edition.content_sha256,
            "the edition is older than the list: run `python3 tools/catalogo_remoto.py release --out DIR` and commit catalog-edition.json"
        );
        // The exact bytes of the edition's file (the app compares an online file of the same
        // sequence with this hash): the script writes the same compact JSON with sorted keys, then `\n`.
        let counts: BTreeMap<_, BTreeMap<_, _>> = parsed.iter().map(|(s, a)| (s, a.iter().map(|(arch, ids)| (arch, ids.len())).collect())).collect();
        let document =
            serde_json::json!({"format": 1, "sequence": edition.sequence, "date": edition.date, "verified_platforms": parsed, "counts": counts});
        let file = format!("{document}\n");
        assert_eq!(
            format!("{:x}", Sha256::digest(file.as_bytes())),
            edition.file_sha256,
            "the edition is older than the list: run `python3 tools/catalogo_remoto.py release --out DIR` and commit catalog-edition.json"
        );
    }

    fn body_v2(sequence: u64, date: &str, cards: &str, card_count: usize) -> String {
        format!(
            r#"{{"format":2,"sequence":{sequence},"date":"{date}","verified_platforms":{{"linux":{{"x64":["alpha"]}}}},"counts":{{"linux":{{"x64":1}}}},"cards":{cards},"card_count":{card_count}}}"#
        )
    }

    fn today() -> Option<Date> {
        Some(jiff::civil::date(2026, 12, 4))
    }

    fn v2(file: &[u8], baseline: &Baseline) -> Result<Catalog, Reject> {
        verify_v2(file, &key().verifying_key(), baseline, today())
    }

    #[test]
    fn a_v2_file_carries_its_cards_and_the_v1_reader_refuses_it() {
        let file = signed(&body_v2(2026120401, "2026-12-04", r#"[{"id":"a"},{"id":"b"}]"#, 2));
        let catalog = v2(&file, &none()).unwrap();
        assert_eq!((catalog.sequence, catalog.cards.len(), catalog.verified["linux"]["x64"].len()), (2026120401, 2, 1));
        assert_eq!(verify(&file, &key().verifying_key(), &none()), Err(Reject::UnsupportedFormat), "0.22.0 does not read a v2 file");
        assert_eq!(v2(&signed(&body(5, "")), &none()), Err(Reject::UnsupportedFormat), "a v1 file is not a v2 file");
    }

    #[test]
    fn a_v2_file_carries_automatic_checks_and_a_v1_file_never_does() {
        let hash = "a".repeat(64);
        let entry = |date: &str| serde_json::json!({"date": date, "tag": "v1.0", "asset": "alpha-1.0-linux-x86_64.AppImage", "kind": "AppImage", "sha256": hash, "source": "digest", "sample": false});
        let mut document: serde_json::Value = serde_json::from_str(&body_v2(2026120401, "2026-12-04", "[]", 0)).unwrap();
        document["auto_checked"] = serde_json::json!({"linux": {"x64": {"alpha": entry("2026-12-04")}}});
        let text = document.to_string();
        let catalog = v2(&signed(&text), &none()).unwrap();
        assert_eq!(catalog.auto_checked["linux"]["x64"]["alpha"].tag, "v1.0");
        let with_auto_v1 = format!(
            r#"{{"format":1,"sequence":5,"date":"2026-12-04","verified_platforms":{{"linux":{{"x64":["alpha"]}}}},"counts":{{"linux":{{"x64":1}}}},"auto_checked":{}}}"#,
            document["auto_checked"]
        );
        assert!(verify_ok(&signed(&with_auto_v1)).auto_checked.is_empty(), "a v1 file never brings automatic checks");
        // A file without the field (an older publisher) still reads.
        assert!(v2(&signed(&body_v2(2026120401, "2026-12-04", "[]", 0)), &none()).unwrap().auto_checked.is_empty());
    }

    #[test]
    fn automatic_checks_drop_unknown_entries_and_keep_the_list() {
        let hash = "a".repeat(64);
        let file = |entry: serde_json::Value, system: &str, arch: &str| {
            let mut document: serde_json::Value = serde_json::from_str(&body_v2(2026120401, "2026-12-04", "[]", 0)).unwrap();
            document["auto_checked"] = serde_json::json!({system: {arch: {"alpha": entry}}});
            v2(&signed(&document.to_string()), &none())
        };
        let good = serde_json::json!({"date": "2026-12-04", "tag": "v1.0", "asset": "alpha-1.0-linux-x86_64.AppImage", "kind": "AppImage", "sha256": hash, "source": "digest", "sample": false});
        assert_eq!(file(good.clone(), "linux", "x64").unwrap().auto_checked["linux"]["x64"].len(), 1);
        for (field, value, why) in [
            ("kind", serde_json::json!("Deb"), "a format with no proven recipe there"),
            ("sha256", serde_json::json!("A".repeat(64)), "an uppercase hash"),
            ("sha256", serde_json::json!("corto"), "a short hash"),
            ("date", serde_json::json!("2026-12-05"), "a check dated after the file"),
            ("date", serde_json::json!("domani"), "not a date"),
            ("tag", serde_json::json!("../x"), "a tag the launcher would not put in a URL"),
            ("asset", serde_json::json!("CON"), "a file name Windows reserves"),
            ("source", serde_json::json!("download"), "a hash nobody published"),
        ] {
            let mut entry = good.clone();
            entry[field] = value;
            let catalog = file(entry, "linux", "x64").unwrap();
            assert!(catalog.auto_checked.is_empty(), "{why}: the entry is dropped");
            assert!(catalog.verified["linux"]["x64"].contains("alpha"), "{why}: the proven list stands");
        }
        assert!(file(good.clone(), "linux", "arm64").unwrap().auto_checked.is_empty(), "no format is proven on Linux arm64");
        // Windows x64 takes a setup program, a portable ZIP and a Windows Installer package, and nothing else (not a disk image, an MSIX)
        let windows = |kind: &str, asset: &str| serde_json::json!({"date": "2026-12-04", "tag": "v1.0", "asset": asset, "kind": kind, "sha256": "a".repeat(64), "size": 5, "source": "digest", "sample": false});
        for (kind, asset) in [("SetupExe", "alpha-1.0-setup.exe"), ("PortableZip", "alpha-1.0-win-x64.zip"), ("Msi", "alpha-1.0-x64.msi")] {
            assert_eq!(file(windows(kind, asset), "windows", "x64").unwrap().auto_checked["windows"]["x64"].len(), 1, "{kind}");
        }
        for kind in ["Dmg", "MacZip", "AppImage", "Deb"] {
            assert!(file(windows(kind, "alpha-1.0.dmg"), "windows", "x64").unwrap().auto_checked.is_empty(), "{kind} is not offered on Windows");
        }
        let mut machine_msi = windows("Msi", "alpha-1.0-win-x64.msi");
        machine_msi["scope"] = "machine".into();
        let catalog = file(machine_msi, "windows", "x64").unwrap();
        assert!(crate::auto_check::machine_scope(&catalog.auto_checked["windows"]["x64"]["alpha"]));
        assert!(
            file(windows("SetupExe", "alpha-1.0-setup.exe"), "windows", "arm64").unwrap().auto_checked.is_empty(),
            "nothing is proven on Windows arm64"
        );
        assert!(file(good, "android", "x64").unwrap().auto_checked.is_empty(), "an unknown system is dropped");
    }

    #[test]
    fn a_good_and_a_bad_entry_on_the_same_platform_keep_only_the_good_one() {
        let hash = "a".repeat(64);
        let good = serde_json::json!({"date": "2026-12-04", "tag": "v1.0", "asset": "alpha-1.0-linux-x86_64.AppImage", "kind": "AppImage", "sha256": hash, "source": "digest", "sample": false});
        let bad = serde_json::json!({"date": "2026-12-04", "tag": "v1.0", "asset": "beta-1.0-linux-x86_64.AppImage", "kind": "FutureFormat", "sha256": hash, "source": "digest", "sample": false});
        let mut document: serde_json::Value = serde_json::from_str(&body_v2(2026120401, "2026-12-04", "[]", 0)).unwrap();
        document["auto_checked"] = serde_json::json!({"linux": {"x64": {"alpha": good, "beta": bad}}});
        let catalog = v2(&signed(&document.to_string()), &none()).unwrap();
        assert!(catalog.auto_checked["linux"]["x64"].contains_key("alpha"), "the good entry stays");
        assert!(!catalog.auto_checked["linux"]["x64"].contains_key("beta"), "the unknown format is dropped alone");
        assert!(catalog.verified["linux"]["x64"].contains("alpha"), "the proven list stands");
    }

    #[test]
    fn a_v1_file_never_brings_cards() {
        let with_cards = body(5, r#","cards":[{"id":"a"}],"card_count":1"#);
        assert!(verify_ok(&signed(&with_cards)).cards.is_empty());
    }

    #[test]
    fn a_v2_sequence_must_say_the_day_and_the_day_cannot_be_after_tomorrow() {
        for (sequence, date, why) in [
            (2026120401, "2026-12-03", Reject::SequenceDateMismatch),
            (5, "2026-12-04", Reject::SequenceDateMismatch),
            (u64::MAX, "2026-12-04", Reject::SequenceDateMismatch),
            (2026120601, "2026-12-06", Reject::FutureDate),
        ] {
            let file = signed(&body_v2(sequence, date, "[]", 0));
            assert_eq!(v2(&file, &none()), Err(why), "{sequence} {date}");
        }
        assert!(v2(&signed(&body_v2(2026120501, "2026-12-05", "[]", 0)), &none()).is_ok(), "tomorrow is allowed");
        assert!(verify_v2(&signed(&body_v2(2026120601, "2026-12-06", "[]", 0)), &key().verifying_key(), &none(), None).is_ok(), "no clock, no check");
    }

    #[test]
    fn the_cards_are_counted_capped_and_signed() {
        assert_eq!(v2(&signed(&body_v2(2026120401, "2026-12-04", "[{}]", 2)), &none()), Err(Reject::CountMismatch));
        let missing = body_v2(2026120401, "2026-12-04", "[]", 0).replace(r#","card_count":0"#, "");
        assert_eq!(v2(&signed(&missing), &none()), Err(Reject::CountMismatch));
        let many = vec!["{}"; MAX_CARDS + 1].join(",");
        assert_eq!(v2(&signed(&body_v2(2026120401, "2026-12-04", &format!("[{many}]"), MAX_CARDS + 1)), &none()), Err(Reject::TooManyEntries));
        let mut file = signed(&body_v2(2026120401, "2026-12-04", r#"[{"id":"a"}]"#, 1));
        let at = file.iter().position(|b| *b == b'a').unwrap();
        let last_a = file.len() - 1 - file.iter().rev().position(|b| *b == b'a').unwrap();
        assert!(at <= last_a);
        file[last_a] = b'z';
        assert_eq!(v2(&file, &none()), Err(Reject::BadSignature), "a card changed after signing");
    }

    #[test]
    fn the_built_in_v2_list_has_no_known_bytes_so_the_same_sequence_is_taken_as_it_comes() {
        let edition = r#"{"sequence":3,"date":"2026-11-29","file_sha256":"abc","v2":{"sequence":2026112901,"date":"2026-11-29"}}"#;
        let built_in = Catalog::bundled_v2(r#"{"linux":{"x64":["alpha"]}}"#, edition).unwrap();
        assert_eq!((built_in.sequence, built_in.baseline().body_sha256), (2026112901, None));
        let same = signed(&body_v2(2026112901, "2026-11-29", "[]", 0));
        assert!(v2(&same, &built_in.baseline()).is_ok());
        let older = signed(&body_v2(2026112801, "2026-11-28", "[]", 0));
        assert_eq!(v2(&older, &built_in.baseline()), Err(Reject::Older));
        assert!(Catalog::bundled_v2(r#"{}"#, r#"{"sequence":3,"date":"2026-11-29","file_sha256":"abc"}"#).is_err(), "no v2 block, no v2 list");
    }

    #[test]
    fn the_compiled_key_is_a_real_key_or_clearly_missing() {
        match pinned_key() {
            Ok(_) => {
                assert!(PUBLIC_KEY_PEM.trim_start().starts_with("-----BEGIN PUBLIC KEY-----"), "a key is accepted from text that is not a PEM block")
            }
            Err(why) => {
                assert_eq!(why, Reject::KeyNotConfigured);
                assert!(!PUBLIC_KEY_PEM.contains("-----BEGIN PUBLIC KEY-----\nM"), "a key is present but unreadable");
            }
        }
    }
}
