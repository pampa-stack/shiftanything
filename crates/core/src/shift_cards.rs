//! Cards that come in the signed catalog file (#81): which fields a file may change on a card the
//! app already has, and what a new card must look like. Pure data and checks: no network, no disk,
//! no global state. See `docs/catalogo-remoto.md` and `specs/schede-dai-dati/spec.md`.
//!
//! A card the app has is never replaced: the embedded card stays, and only the fields in
//! [`EDITABLE`] are overwritten. A new card can be seen and its links opened, never installed:
//! the file carries no recipe, and the ids of every recipe are refused.

use std::collections::BTreeSet;

use jiff::civil::Date;
use serde::Serialize;
use serde_json::{Map, Value};
use unicode_normalization::UnicodeNormalization;

use crate::agent_control::{self, AgentEntry};
use crate::shift_catalog::id_ok;

/// The fields a file may change on a card the app already has. Nothing else is read from the file.
pub const EDITABLE: &[&str] = &[
    "description.it",
    "description.en",
    "alternatives",
    "stars.count",
    "stars.date",
    "release.version",
    "release.date",
    "release.packages",
    "release.source",
    "popularity.count",
    "popularity.date",
];
/// A card the app already has is dropped from the file's update, with the reason, when one of these differs.
pub const IDENTITY: &[&str] = &["id", "name", "repo", "distribution", "delivery"];
pub const MAX_LINK_BYTES: usize = 300;
const MAX_DESCRIPTION: usize = 400;
const MAX_ALTERNATIVES: usize = 6;
const MAX_ALTERNATIVE: usize = 60;
const MAX_NAME: usize = 60;
const MAX_AUTHOR: usize = 80;
const MAX_LICENSE: usize = 40;
const MAX_SCREENSHOTS: usize = 8;
const MAX_DISTRIBUTION: usize = 6;
const MAX_PLATFORM_SUPPORT: usize = 6;
const MAX_REVIEW_SOURCES: usize = 8;
const MAX_PACKAGES: usize = 6;
const MAX_VERSION: usize = 40;
const MAX_CREDITS: usize = 8;
const MAX_CREDIT: usize = 100;
const MAX_COUNT: u64 = 10_000_000_000;
const MAX_SIZE: u64 = 1 << 40;
const PLATFORMS: &[&str] = &["macos", "windows", "linux", "freebsd"];
const NEW_DELIVERIES: &[&str] = &["desktop", "self-hosted", "repo"];
const PROTOTYPE_NAMES: &[&str] = &["__proto__", "constructor", "prototype", "tostring", "valueof", "hasownproperty"];

/// Why a card of the file was not used: a short code, and the field it is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Discard {
    pub id: String,
    pub code: &'static str,
    pub field: String,
}

fn why(code: &'static str, field: &str) -> (&'static str, String) {
    (code, field.to_string())
}
type Verdict<T> = Result<T, (&'static str, String)>;

/// What the app knows that a file cannot say: ids that already mean an install recipe, the day, and
/// the closed sets a new card must pick from.
pub struct Context {
    pub today: Option<Date>,
    pub reserved_ids: BTreeSet<String>,
    /// Names (as `name_key` writes them) and repositories (lowercase `https://github.com/…`) of the recipes: a card
    /// with no id of a recipe still cannot pose as one.
    pub reserved_names: BTreeSet<String>,
    pub reserved_repos: BTreeSet<String>,
}

impl Context {
    /// Every id a recipe of this app version answers to: native recipes (and their former ids), Flathub
    /// recipes and the hosted catalog. A new card can never take one of them.
    pub fn runtime(today: Option<Date>) -> Self {
        let mut reserved_ids: BTreeSet<String> = crate::curated::NATIVE_APPS.iter().flat_map(|app| app.stems()).map(str::to_string).collect();
        reserved_ids.extend(crate::flathub::IDS.iter().map(|id| id.to_string()));
        reserved_ids.extend(crate::hosted_catalog::apps().iter().map(|app| app.id.to_string()));
        reserved_ids.insert(crate::catalog::LAUNCHER_ID.to_string());
        let reserved_names = crate::curated::NATIVE_APPS.iter().flat_map(|app| app.names()).map(name_key).collect();
        let reserved_repos = crate::curated::NATIVE_APPS.iter().map(|app| format!("https://github.com/{}", app.repo).to_ascii_lowercase()).collect();
        Self { today, reserved_ids, reserved_names, reserved_repos }
    }
}

/// The outcome of reading the cards of a file against the cards the app has.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Merged {
    /// A card the app has, with the file's editable fields applied (the whole card).
    pub changed: Vec<Value>,
    /// What the page patches in place for each of them: `{id, description?, alternatives?, stars?, release?, popularity?}`.
    pub patches: Vec<Value>,
    /// Cards the app did not have (the whole card, `"remote": true`), in file order.
    pub new: Vec<Value>,
    pub discarded: Vec<Discard>,
}

impl Merged {
    /// What the interface says about these cards. `applied`: they were installed in time to be used.
    pub fn info(&self, applied: bool) -> crate::shift_catalog::CardsInfo {
        crate::shift_catalog::CardsInfo {
            new: self.new.len(),
            changed: self.changed.len(),
            discarded_total: self.discarded.len(),
            discarded: self.discarded.iter().take(20).cloned().collect(),
            applied,
        }
    }
}

// ---- links and text ------------------------------------------------------------------------------

/// A link that passed the shape rules: `https`, short, a plain host, no `.`/`..` segment, no escape of `/` or `.`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// Lowercase host.
    pub host: String,
    /// Path, query and fragment, as written.
    pub rest: String,
}

pub fn link(url: &str) -> Option<Link> {
    let rest = url.strip_prefix("https://")?;
    let plain = |b: &u8| b.is_ascii_alphanumeric() || b"-._~:/?#=&+%".contains(b);
    if url.len() > MAX_LINK_BYTES || !url.bytes().all(|b| plain(&b)) {
        return None;
    }
    let lower = url.to_ascii_lowercase();
    if ["%2e", "%2f", "%5c"].iter().any(|escape| lower.contains(escape)) || !percent_ok(url) {
        return None;
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, tail) = rest.split_at(end);
    if !host_ok(host) {
        return None;
    }
    let path = tail.split(['?', '#']).next().unwrap_or("");
    if path.split('/').any(|segment| segment == "." || segment == "..") {
        return None;
    }
    Some(Link { host: host.to_ascii_lowercase(), rest: tail.to_string() })
}

fn percent_ok(url: &str) -> bool {
    let bytes = url.as_bytes();
    bytes
        .iter()
        .enumerate()
        .filter(|(_, b)| **b == b'%')
        .all(|(at, _)| bytes.get(at + 1..at + 3).is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit)))
}

fn host_ok(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    labels.len() >= 2
        && labels.iter().all(|label| {
            !label.is_empty() && !label.starts_with('-') && !label.ends_with('-') && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        // The URL parser reads a host whose last label is a number (`127.1`, `0x7f.1`, `1.0x2`) as an IP address: a real
        // domain ends in a label that starts with a letter.
        && labels.last().is_some_and(|last| last.bytes().next().is_some_and(|first| first.is_ascii_alphabetic()))
}

/// Letters, digits and common punctuation of Latin scripts only: a name that cannot hide as another one.
fn latin(c: char) -> bool {
    (' '..='~').contains(&c)
        || (('\u{00C0}'..='\u{024F}').contains(&c) && c != '\u{00D7}' && c != '\u{00F7}')
        || matches!(c, '’' | '‘' | '–' | '—' | '·' | '…' | '®' | '™' | '©')
}

fn spoof(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}' | '\u{00AD}' | '\u{061C}' | '\u{FFFC}')
}

/// A text of `1..=max` bytes with no control or direction-changing character, no space at either end.
pub fn text_ok(text: &str, max: usize) -> bool {
    (1..=max).contains(&text.len()) && !text.chars().any(spoof) && text.trim() == text
}

fn latin_ok(text: &str, max: usize) -> bool {
    text_ok(text, max) && text.chars().all(latin)
}

/// What a name looks like once the tricks are folded away: compatibility forms, accents, letters that look alike
/// (`ı`, `ø`, `ł`), and digits and capital i that stand for letters. Two names with the same key are the same name.
fn name_key(name: &str) -> String {
    name.nfkd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c) && c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .flat_map(|c| match c {
            'ı' | 'i' | '1' | 'l' | 'ł' => vec!['l'],
            '0' | 'ø' => vec!['o'],
            'đ' => vec!['d'],
            'ß' => vec!['s', 's'],
            'æ' => vec!['a', 'e'],
            'œ' => vec!['o', 'e'],
            other => vec![other],
        })
        .collect()
}

fn date_ok(date: &str, today: Option<Date>) -> bool {
    let Ok(parsed) = date.parse::<Date>() else { return false };
    date.len() == 10 && today.is_none_or(|today| today.tomorrow().is_ok_and(|limit| parsed <= limit))
}

// ---- value helpers -------------------------------------------------------------------------------

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn present<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.get(key).filter(|found| !found.is_null())
}

fn pick(object: &Map<String, Value>, keys: &[&str]) -> Map<String, Value> {
    keys.iter().filter_map(|key| object.get(*key).filter(|v| !v.is_null()).map(|v| ((*key).to_string(), v.clone()))).collect()
}

fn strings(value: &Value, max_items: usize, max_len: usize) -> Option<Vec<&str>> {
    let items = value.as_array()?;
    let all: Option<Vec<&str>> = items.iter().map(Value::as_str).collect();
    all.filter(|all| all.len() <= max_items && all.iter().all(|item| text_ok(item, max_len)))
}

fn count_ok(value: Option<&Value>) -> bool {
    value.and_then(Value::as_u64).is_some_and(|count| count <= MAX_COUNT)
}

/// A version as the project writes it (`5.17+ (Flathub 5.17)`, `twenty/v2.63.0`): shown as text, never used as a link.
fn version_ok(version: &str) -> bool {
    latin_ok(version, MAX_VERSION)
}

fn packages_ok(packages: &Value) -> bool {
    let Some(items) = packages.as_array() else { return false };
    items.len() <= MAX_PACKAGES
        && items.iter().all(|package| {
            text(package, "platform").is_some_and(|platform| PLATFORMS.contains(&platform))
                && ["size_min", "size_max"]
                    .iter()
                    .all(|key| present(package, key).is_none_or(|size| size.as_u64().is_some_and(|size| size <= MAX_SIZE)))
        })
}

// ---- a card the app already has ------------------------------------------------------------------

fn get_path<'a>(value: &'a Value, path: &str) -> &'a Value {
    path.split('.').try_fold(value, |at, key| at.get(key)).unwrap_or(&Value::Null)
}

/// The editable groups, with the keys of each one.
const GROUPS: &[(&str, &[&str])] = &[
    ("description", &["it", "en"]),
    ("alternatives", &[]),
    ("stars", &["count", "date"]),
    ("release", &["version", "date", "packages", "source"]),
    ("popularity", &["count", "date"]),
];

fn repo_link(card: &Value) -> Option<Link> {
    link(text(card, "repo")?)
}

/// `…/releases` or `…/releases/tag/<x>` in the card's own repository, nothing more.
fn release_page_ok(source: &str, repo: &Link) -> bool {
    let Some(found) = link(source) else { return false };
    let base = repo.rest.trim_end_matches('/').to_ascii_lowercase();
    let own = found.host == repo.host && found.rest.to_ascii_lowercase().strip_prefix(&base).is_some();
    let tail = found.rest.get(base.len()..).unwrap_or("");
    let tag = tail.strip_prefix("/releases/tag/").is_some_and(|name| !name.is_empty() && !name.contains(['/', '?', '#']));
    own && (tail == "/releases" || tail == "/releases/" || tag)
}

fn group_new(base: &Value, remote: &Value, name: &str, keys: &[&str]) -> Option<Value> {
    let (old, new) = (present(base, name)?, present(remote, name)?);
    // A dated figure older than the one the app has never replaces it: the date decides, not the count. A figure that
    // comes without its date does not replace one that has it.
    match (text(new, "date"), text(old, "date")) {
        (Some(new), Some(old)) if new < old => return None,
        (None, Some(_)) => return None,
        _ => {}
    }
    let mut merged = old.clone();
    for key in keys {
        if let (Some(found), Some(target)) = (present(new, key), merged.as_object_mut()) {
            target.insert((*key).to_string(), found.clone());
        }
    }
    Some(merged)
}

fn check_release(base: &Value, release: &Value, repo: Option<&Link>, today: Option<Date>) -> Verdict<()> {
    let fine = text(release, "version").is_some_and(version_ok)
        && text(release, "date").is_some_and(|date| date_ok(date, today))
        && release.get("packages").is_none_or(packages_ok);
    if !fine {
        return Err(why("bad_value", "release"));
    }
    // The page of the release may move inside the card's own repository; anything else stays as embedded.
    let (source, embedded) = (text(release, "source"), text(get_path(base, "release"), "source"));
    if source != embedded && !source.zip(repo).is_some_and(|(source, repo)| release_page_ok(source, repo)) {
        return Err(why("bad_link", "release.source"));
    }
    Ok(())
}

fn check_groups(base: &Value, card: &Value, repo: Option<&Link>, today: Option<Date>) -> Verdict<()> {
    let description = get_path(card, "description");
    for language in ["it", "en"] {
        if !text(description, language).is_some_and(|found| text_ok(found, MAX_DESCRIPTION)) {
            return Err(why("bad_text", &format!("description.{language}")));
        }
    }
    let alternatives = strings(&card["alternatives"], MAX_ALTERNATIVES, MAX_ALTERNATIVE).ok_or_else(|| why("bad_text", "alternatives"))?;
    if alternatives.iter().collect::<BTreeSet<_>>().len() != alternatives.len() {
        return Err(why("bad_text", "alternatives"));
    }
    for group in ["stars", "popularity"] {
        if let Some(found) = present(card, group)
            && !(count_ok(found.get("count")) && text(found, "date").is_some_and(|date| date_ok(date, today)))
        {
            return Err(why("bad_number", group));
        }
    }
    present(card, "release").map_or(Ok(()), |release| check_release(base, release, repo, today))
}

fn existing(base: &Value, remote: &Value, today: Option<Date>) -> Verdict<Value> {
    for key in IDENTITY {
        if present(base, key) != present(remote, key) {
            return Err(why("locked_field", key));
        }
    }
    let mut merged = base.clone();
    for (name, keys) in GROUPS {
        let changed =
            if *name == "alternatives" { present(base, name).and(present(remote, name)).cloned() } else { group_new(base, remote, name, keys) };
        if let (Some(value), Some(target)) = (changed, merged.as_object_mut()) {
            target.insert((*name).to_string(), value);
        }
    }
    check_groups(base, &merged, repo_link(base).as_ref(), today)?;
    // The card must still read as a card: one that did not would vanish from `apps()` and stay in the snapshot.
    serde_json::from_value::<crate::curated::App>(merged.clone()).map_err(|_| why("bad_value", "card"))?;
    Ok(merged)
}

fn patch_of(base: &Value, merged: &Value) -> Value {
    let mut patch = Map::new();
    patch.insert("id".into(), base["id"].clone());
    for (name, _) in GROUPS {
        if base.get(*name) != merged.get(*name)
            && let Some(value) = merged.get(*name)
        {
            patch.insert((*name).to_string(), value.clone());
        }
    }
    if patch.contains_key("description") || patch.contains_key("alternatives") {
        // The text the page searches in: name, author, alternatives and both descriptions, as the page generator wrote it.
        let parts = [text(merged, "name"), text(merged, "author")].into_iter().flatten().map(str::to_string);
        let alternatives = merged["alternatives"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string);
        let descriptions = ["it", "en"].into_iter().filter_map(|language| text(get_path(merged, "description"), language)).map(str::to_string);
        let search: Vec<String> = parts.chain(alternatives).chain(descriptions).collect();
        patch.insert("search".into(), Value::String(search.join(" ")));
    }
    Value::Object(patch)
}

// ---- a new card ----------------------------------------------------------------------------------

/// What the cards of one file must not clash with.
struct Taken {
    ids: BTreeSet<String>,
    names: BTreeSet<String>,
    repos: BTreeSet<String>,
    categories: BTreeSet<String>,
    levels: BTreeSet<String>,
}

impl Taken {
    fn from(embedded: &[Value], context: &Context) -> Self {
        let collect = |key: &str, f: &dyn Fn(&str) -> String| embedded.iter().filter_map(|card| text(card, key)).map(f).collect::<BTreeSet<_>>();
        let mut ids = collect("id", &str::to_string);
        ids.extend(context.reserved_ids.iter().cloned());
        Self {
            ids,
            names: collect("name", &name_key).into_iter().chain(context.reserved_names.iter().cloned()).collect(),
            repos: collect("repo", &str::to_ascii_lowercase).into_iter().chain(context.reserved_repos.iter().cloned()).collect(),
            categories: collect("category", &str::to_string),
            levels: collect("level", &str::to_string),
        }
    }
}

fn new_id_ok(id: &str) -> bool {
    let bytes = id.as_bytes();
    id_ok(id)
        && (2..=64).contains(&bytes.len())
        && bytes.first().is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        && bytes.iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
        && !PROTOTYPE_NAMES.contains(&id)
}

fn github_repo(url: &str) -> Option<Link> {
    let found = link(url)?;
    let mut parts = found.rest.strip_prefix('/')?.split('/');
    let (owner, name, more) = (parts.next()?, parts.next()?, parts.next());
    let owner_ok = (1..=39).contains(&owner.len()) && owner.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let name_ok = (1..=100).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b));
    (found.host == "github.com" && owner_ok && name_ok && more.is_none() && !found.rest.contains(['?', '#'])).then_some(found)
}

/// Whether a link names a GitHub repository at its HTTPS root.
pub fn is_github_repository(url: &str) -> bool {
    github_repo(url).is_some()
}

/// Where a link of a new card may point.
#[derive(Clone, Copy)]
struct Allow(u8);
const REPO: u8 = 1;
const RAW: u8 = 2;
const API: u8 = 4;
const FLATHUB: u8 = 8;
const BREW: u8 = 16;
const GITHUB: u8 = 32;

fn under(rest: &str, base: &str) -> bool {
    let (rest, base) = (rest.to_ascii_lowercase(), base.to_ascii_lowercase());
    rest.strip_prefix(&base).is_some_and(|tail| tail.is_empty() || tail.starts_with(['/', '?', '#']))
}

fn allowed(url: &str, repo: &Link, allow: Allow) -> bool {
    let Some(found) = link(url) else { return false };
    let at = |flag: u8| allow.0 & flag != 0;
    (at(REPO) && found.host == "github.com" && under(&found.rest, &repo.rest))
        || (at(RAW) && found.host == "raw.githubusercontent.com" && under(&found.rest, &repo.rest))
        || (at(API) && found.host == "api.github.com" && under(&found.rest, &format!("/repos{}", repo.rest)))
        || (at(FLATHUB) && found.host == "flathub.org")
        || (at(BREW) && found.host == "formulae.brew.sh")
        || (at(GITHUB) && found.host == "github.com")
}

fn link_in(card: &Map<String, Value>, field: &str, repo: &Link, allow: u8) -> Verdict<()> {
    let ok = card.get(field).and_then(Value::as_str).is_some_and(|url| allowed(url, repo, Allow(allow)));
    if ok { Ok(()) } else { Err(why("bad_link", field)) }
}

fn string_links(value: Option<&Value>, max: usize, field: &str, repo: &Link, allow: u8) -> Verdict<()> {
    let items = value.and_then(Value::as_array).ok_or_else(|| why("bad_link", field))?;
    if items.len() > max || !items.iter().all(|item| item.as_str().is_some_and(|url| allowed(url, repo, Allow(allow)))) {
        return Err(why("bad_link", field));
    }
    Ok(())
}

fn fresh_identity(object: &Map<String, Value>, taken: &Taken) -> Verdict<Link> {
    let id = object.get("id").and_then(Value::as_str).unwrap_or("");
    if !new_id_ok(id) {
        return Err(why("bad_id", "id"));
    }
    if taken.ids.contains(id) {
        return Err(why("taken_id", "id"));
    }
    let name = object.get("name").and_then(Value::as_str).unwrap_or("");
    if !latin_ok(name, MAX_NAME) || name_key(name).is_empty() {
        return Err(why("bad_text", "name"));
    }
    if taken.names.contains(&name_key(name)) {
        return Err(why("taken_name", "name"));
    }
    let repo = github_repo(object.get("repo").and_then(Value::as_str).unwrap_or("")).ok_or_else(|| why("bad_link", "repo"))?;
    if taken.repos.contains(&format!("https://github.com{}", repo.rest).to_ascii_lowercase()) {
        return Err(why("taken_repo", "repo"));
    }
    Ok(repo)
}

fn fresh_texts(object: &Map<String, Value>, taken: &Taken) -> Verdict<()> {
    let author = object.get("author").and_then(Value::as_str).unwrap_or("");
    if !latin_ok(author, MAX_AUTHOR) {
        return Err(why("bad_text", "author"));
    }
    let in_set = |key: &str, set: &BTreeSet<String>| object.get(key).and_then(Value::as_str).is_some_and(|found| set.contains(found));
    if !in_set("category", &taken.categories) || !in_set("level", &taken.levels) {
        return Err(why("bad_value", "category"));
    }
    if !object.get("delivery").and_then(Value::as_str).is_some_and(|found| NEW_DELIVERIES.contains(&found)) {
        return Err(why("bad_value", "delivery"));
    }
    let license = object.get("license").and_then(Value::as_str).unwrap_or("");
    if !text_ok(license, MAX_LICENSE) || !license.chars().all(|c| c.is_ascii_alphanumeric() || " .+()/-".contains(c)) {
        return Err(why("bad_text", "license"));
    }
    if let Some(edition) = object.get("edition").filter(|edition| !edition.is_null())
        && !edition.as_str().is_some_and(|found| latin_ok(found, MAX_LICENSE))
    {
        return Err(why("bad_text", "edition"));
    }
    if let Some(credits) = object.get("screenshot_credits").filter(|credits| !credits.is_null())
        && strings(credits, MAX_CREDITS, MAX_CREDIT).is_none()
    {
        return Err(why("bad_text", "screenshot_credits"));
    }
    Ok(())
}

fn fresh_links(object: &Map<String, Value>, repo: &Link) -> Verdict<()> {
    let website = object.get("website").and_then(Value::as_str).and_then(link);
    if !website.is_some_and(|found| !found.host.split('.').any(|label| label.starts_with("xn--"))) {
        return Err(why("bad_link", "website"));
    }
    if object.get("logo").and_then(Value::as_str) != Some("") {
        link_in(object, "logo", repo, REPO | RAW)?;
    }
    link_in(object, "license_url", repo, REPO | FLATHUB)?;
    if let Some(found) = object.get("media_source").filter(|found| !found.is_null()) {
        let ok = found.as_str().is_some_and(|url| allowed(url, repo, Allow(REPO | RAW)));
        if !ok {
            return Err(why("bad_link", "media_source"));
        }
    }
    if let Some(found) = object.get("releases").filter(|found| !found.is_null())
        && !found.as_str().is_some_and(|url| allowed(url, repo, Allow(REPO)))
    {
        return Err(why("bad_link", "releases"));
    }
    string_links(object.get("screenshots"), MAX_SCREENSHOTS, "screenshots", repo, REPO | RAW)
}

fn fresh_description(object: &Map<String, Value>) -> Verdict<Value> {
    let description = object.get("description").ok_or_else(|| why("bad_text", "description"))?;
    for language in ["it", "en"] {
        if !text(description, language).is_some_and(|found| text_ok(found, MAX_DESCRIPTION)) {
            return Err(why("bad_text", &format!("description.{language}")));
        }
    }
    let alternatives = object.get("alternatives").ok_or_else(|| why("bad_text", "alternatives"))?;
    if strings(alternatives, MAX_ALTERNATIVES, MAX_ALTERNATIVE).is_none() {
        return Err(why("bad_text", "alternatives"));
    }
    Ok(Value::Object(pick(description.as_object().unwrap_or(&Map::new()), &["it", "en"])))
}

fn fresh_numbers(object: &Map<String, Value>, repo: &Link, today: Option<Date>) -> Verdict<Map<String, Value>> {
    let mut out = Map::new();
    if let Some(stars) = object.get("stars").filter(|found| !found.is_null()) {
        let fine = count_ok(stars.get("count")) && text(stars, "date").is_some_and(|date| date_ok(date, today));
        let source = text(stars, "source").is_some_and(|url| allowed(url, repo, Allow(REPO | API)));
        if !(fine && source) {
            return Err(why("bad_value", "stars"));
        }
        out.insert("stars".into(), Value::Object(pick(stars.as_object().unwrap_or(&Map::new()), &["count", "date", "source"])));
    }
    if let Some(release) = object.get("release").filter(|found| !found.is_null()) {
        let fine = text(release, "version").is_some_and(version_ok)
            && text(release, "date").is_some_and(|date| date_ok(date, today))
            && release.get("packages").is_none_or(packages_ok)
            && text(release, "source").is_some_and(|url| allowed(url, repo, Allow(REPO | FLATHUB)));
        if !fine {
            return Err(why("bad_value", "release"));
        }
        out.insert("release".into(), Value::Object(pick(release.as_object().unwrap_or(&Map::new()), &["version", "date", "source", "packages"])));
    }
    if let Some(popularity) = object.get("popularity").filter(|found| !found.is_null()) {
        let fine = count_ok(popularity.get("count")) && text(popularity, "date").is_some_and(|date| date_ok(date, today));
        let links = ["source", "page"].iter().all(|key| text(popularity, key).is_some_and(|url| allowed(url, repo, Allow(FLATHUB))));
        if !(fine && links && text(popularity, "kind").is_some_and(|kind| kind == "flathub_installs")) {
            return Err(why("bad_value", "popularity"));
        }
        out.insert(
            "popularity".into(),
            Value::Object(pick(popularity.as_object().unwrap_or(&Map::new()), &["kind", "count", "date", "source", "page"])),
        );
    }
    Ok(out)
}

fn fresh_sources(object: &Map<String, Value>, repo: &Link, today: Option<Date>) -> Verdict<Map<String, Value>> {
    let mut out = Map::new();
    if let Some(review) = object.get("review").filter(|found| !found.is_null()) {
        let source = text(review, "source").is_some_and(|url| allowed(url, repo, Allow(REPO)));
        let method = text(review, "method").is_some_and(|method| matches!(method, "fonti_ufficiali" | "appstream"));
        let sources = review.get("sources").is_none_or(|_| string_links(review.get("sources"), MAX_REVIEW_SOURCES, "review", repo, REPO).is_ok());
        let dated = text(review, "date").is_some_and(|date| date_ok(date, today));
        let edition = present(review, "edition").is_none_or(|edition| edition.as_str().is_some_and(|found| latin_ok(found, MAX_LICENSE)));
        if !(source && method && sources) {
            return Err(why("bad_link", "review"));
        }
        if !(dated && edition) {
            return Err(why("bad_value", "review"));
        }
        out.insert(
            "review".into(),
            Value::Object(pick(review.as_object().unwrap_or(&Map::new()), &["method", "date", "source", "sources", "edition"])),
        );
    }
    if let Some(support) = object.get("platform_support").filter(|found| !found.is_null()) {
        let map = support.as_object().filter(|map| map.len() <= MAX_PLATFORM_SUPPORT);
        let fine = map.is_some_and(|map| {
            map.iter().all(|(platform, url)| {
                PLATFORMS.contains(&platform.as_str()) && url.as_str().is_some_and(|url| allowed(url, repo, Allow(REPO | FLATHUB)))
            })
        });
        if !fine {
            return Err(why("bad_link", "platform_support"));
        }
        out.insert("platform_support".into(), support.clone());
    }
    Ok(out)
}

fn fresh_distribution(object: &Map<String, Value>, repo: &Link, today: Option<Date>) -> Verdict<Option<Value>> {
    let Some(found) = object.get("distribution").filter(|found| !found.is_null()) else { return Ok(None) };
    let items = found.as_array().filter(|items| items.len() <= MAX_DISTRIBUTION).ok_or_else(|| why("bad_link", "distribution"))?;
    let mut kept = Vec::new();
    for item in items {
        let allow = Allow(REPO | FLATHUB | BREW);
        let fine = text(item, "platform").is_some_and(|platform| PLATFORMS.contains(&platform))
            && text(item, "manager").is_some_and(|manager| text_ok(manager, 20))
            && text(item, "id").is_some_and(|id| text_ok(id, 100))
            && text(item, "source").is_some_and(|url| allowed(url, repo, allow))
            && present(item, "download_size_source").is_none_or(|url| url.as_str().is_some_and(|url| allowed(url, repo, allow)))
            && present(item, "download_size").is_none_or(|size| size.as_u64().is_some_and(|size| size <= MAX_SIZE))
            && present(item, "download_size_checked").is_none_or(|day| day.as_str().is_some_and(|day| date_ok(day, today)));
        if !fine {
            return Err(why("bad_link", "distribution"));
        }
        let keys = ["platform", "manager", "id", "source", "download_size", "download_size_source", "download_size_checked"];
        kept.push(Value::Object(pick(item.as_object().unwrap_or(&Map::new()), &keys)));
    }
    Ok(Some(Value::Array(kept)))
}

fn fresh_agent(object: &Map<String, Value>, today: Option<Date>) -> Verdict<Option<Value>> {
    let Some(found) = object.get("agent").filter(|found| !found.is_null()) else { return Ok(None) };
    let entries: Vec<AgentEntry> = serde_json::from_value(found.clone()).map_err(|_| why("bad_value", "agent"))?;
    agent_control::validate(&entries).map_err(|_| why("bad_value", "agent"))?;
    let github = |url: &str| link(url).is_some_and(|found| found.host == "github.com");
    let dated = entries.iter().all(|entry| date_ok(entry.verified_at(), today));
    if !dated || !entries.iter().all(|entry| github(entry.source()) && entry.repo().is_none_or(github)) {
        return Err(why("bad_link", "agent"));
    }
    Ok(Some(found.clone()))
}

fn fresh(remote: &Map<String, Value>, taken: &Taken, today: Option<Date>) -> Verdict<Value> {
    let repo = fresh_identity(remote, taken)?;
    fresh_texts(remote, taken)?;
    fresh_links(remote, &repo)?;
    let mut card = pick(remote, &["id", "name", "author", "level", "delivery", "category", "alternatives", "license", "repo", "website", "logo"]);
    card.extend(pick(
        remote,
        &["screenshots", "license_url", "media_source", "releases", "edition", "screenshot_credits", "platform_scope_complete"],
    ));
    card.insert("description".into(), fresh_description(remote)?);
    card.extend(fresh_numbers(remote, &repo, today)?);
    card.extend(fresh_sources(remote, &repo, today)?);
    if let Some(distribution) = fresh_distribution(remote, &repo, today)? {
        card.insert("distribution".into(), distribution);
    }
    if let Some(agent) = fresh_agent(remote, today)? {
        card.insert("agent".into(), agent);
    }
    card.entry("agent").or_insert_with(|| Value::Array(vec![]));
    card.entry("media_source").or_insert(Value::Null);
    card.insert("remote".into(), Value::Bool(true));
    let card = Value::Object(card);
    // The typed card must read, with its own rules (the same type the app uses).
    serde_json::from_value::<crate::curated::App>(card.clone()).map_err(|_| why("bad_value", "card"))?;
    Ok(card)
}

// ---- the whole file ------------------------------------------------------------------------------

/// Reads the cards of a signed file against the cards this version of the app has.
pub fn merge(embedded: &[Value], remote: &[Value], context: &Context) -> Merged {
    let mut out = Merged::default();
    let mut taken = Taken::from(embedded, context);
    let mut seen = BTreeSet::new();
    for card in remote {
        // An id that is not well-formed is never repeated in the report: it could be of any length or hold any character.
        let id = text(card, "id").filter(|id| id_ok(id)).map_or_else(|| "?".to_string(), str::to_string);
        let mut discard = |(code, field): (&'static str, String)| out.discarded.push(Discard { id: id.clone(), code, field });
        if !card.is_object() || (id != "?" && !seen.insert(id.clone())) {
            discard(why("not_a_card", "id"));
            continue;
        }
        if let Some(base) = embedded.iter().find(|base| text(base, "id") == Some(&id)) {
            match existing(base, card, context.today) {
                Ok(merged) if merged != *base => {
                    out.patches.push(patch_of(base, &merged));
                    out.changed.push(merged);
                }
                Ok(_) => {}
                Err(reason) => discard(reason),
            }
            continue;
        }
        let Some(object) = card.as_object() else { continue };
        match fresh(object, &taken, context.today) {
            Ok(value) => {
                taken.ids.insert(id.clone());
                taken.names.insert(name_key(text(&value, "name").unwrap_or("")));
                taken.repos.insert(text(&value, "repo").unwrap_or("").to_ascii_lowercase());
                out.new.push(value);
            }
            Err(reason) => discard(reason),
        }
    }
    out
}

#[cfg(test)]
mod tests;
