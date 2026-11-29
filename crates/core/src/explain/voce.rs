//! The v2 explanation entry of the Explain explanations work, ported to Rust.
//!
//! The reference is `tools/ee_spiegazioni.py` (branch `f/ee-spiegazioni-120`, commit `d9c303e7`). This file ports the
//! rules that need no clone of the repository: exact keys, field forms, text rules, counts, and the
//! `checked` seal. Whether a citation is true at the commit is checked by
//! [`super::citazioni`] against the extracted source.
//!
//! Only the `code` mode is read: a `docs` entry (citations by URL) is refused as unsupported here.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use unicode_normalization::is_nfc;

pub const MAX_CLAIMS: usize = 8;
pub const MAX_CITES: usize = 4;
pub const MAX_TEXT: usize = 600;
pub const MAX_PATH: usize = 300;
pub const MAX_RANGE: u64 = 200;
pub const MAX_ENTRY_BYTES: usize = 32 << 10;
pub const QUOTE_MIN: usize = 12;
pub const QUOTE_MAX: usize = 160;

/// The `mode` of an explanation made on this computer. The v2 only knows `code` and `docs`, so the
/// signing tool of the Explain work **refuses** an entry with this one: a local explanation never enters
/// a signed file (decision of 2026-11-29).
pub const LOCAL_MODE: &str = "local";

/// Which rules an entry is checked against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// An entry of the signed catalog explanations: `mode` is `code` (or missing).
    Catalog,
    /// An entry made on this computer: `mode` is [`LOCAL_MODE`].
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Logic,
    Code,
    Design,
}

impl Part {
    pub const ALL: [Part; 3] = [Part::Logic, Part::Code, Part::Design];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Base,
    Advanced,
}

impl Level {
    pub const ALL: [Level; 2] = [Level::Base, Level::Advanced];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Testo {
    pub it: String,
    pub en: String,
}

/// One citation in `code` mode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Citazione {
    pub path: String,
    pub lines: String,
    pub quote: String,
    /// Git's SHA-1 of the file at the commit (optional in the format, always written here).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blob: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Affermazione {
    pub text: Testo,
    pub cites: Vec<Citazione>,
}

/// A frequently asked question: exactly three per entry, the answer checked like a base-level claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Faq {
    pub question: Testo,
    pub answer: Testo,
    pub cites: Vec<Citazione>,
}

pub const FAQ_COUNT: usize = 3;
pub const MAX_QUESTION: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Livelli {
    pub base: Vec<Affermazione>,
    pub advanced: Vec<Affermazione>,
}

impl Livelli {
    pub fn level(&self, level: Level) -> &Vec<Affermazione> {
        match level {
            Level::Base => &self.base,
            Level::Advanced => &self.advanced,
        }
    }

    pub fn level_mut(&mut self, level: Level) -> &mut Vec<Affermazione> {
        match level {
            Level::Base => &mut self.base,
            Level::Advanced => &mut self.advanced,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sezioni {
    pub logic: Livelli,
    pub code: Livelli,
    pub design: Livelli,
}

impl Sezioni {
    pub fn part(&self, part: Part) -> &Livelli {
        match part {
            Part::Logic => &self.logic,
            Part::Code => &self.code,
            Part::Design => &self.design,
        }
    }

    pub fn part_mut(&mut self, part: Part) -> &mut Livelli {
        match part {
            Part::Logic => &mut self.logic,
            Part::Code => &mut self.code,
            Part::Design => &mut self.design,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checked {
    pub commit: String,
    pub content_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Voce {
    pub id: String,
    pub repo: String,
    pub release: String,
    pub tag: String,
    pub commit: String,
    pub generated_at: String,
    pub model: String,
    /// `code` when missing (that is how the catalog entries are written).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    pub sections: Sezioni,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<Checked>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design_none: Option<Testo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub faq: Option<Vec<Faq>>,
}

/// Reads an entry's bytes. Unknown keys, a missing key, or a `docs` entry is an error.
pub fn parse(bytes: &[u8]) -> Result<Voce, String> {
    serde_json::from_slice(bytes).map_err(|why| format!("not a v2 explanation entry: {why}"))
}

/// The bytes of the entry's file, as `render_entry` of the tool writes them: compact, keys sorted,
/// UTF-8 as is, one trailing newline. The signed index pins the SHA-256 of exactly these bytes.
pub fn render(voce: &Voce) -> Result<Vec<u8>, String> {
    let value = sorted(serde_json::to_value(voce).map_err(|why| why.to_string())?);
    let mut text = serde_json::to_string(&value).map_err(|why| why.to_string())?;
    text.push('\n');
    Ok(text.into_bytes())
}

/// SHA-256 of the entry without `checked`: compact JSON with sorted keys, as the tool computes it.
pub fn content_sha256(voce: &Voce) -> Result<String, String> {
    let mut body = voce.clone();
    body.checked = None;
    let value = sorted(serde_json::to_value(&body).map_err(|why| why.to_string())?);
    let text = serde_json::to_string(&value).map_err(|why| why.to_string())?;
    Ok(hex(&Sha256::digest(text.as_bytes())))
}

/// Every object with its keys in order, whatever `serde_json` is built with (`preserve_order` would
/// keep the order of the fields of the Rust types, and the seal would no longer be the tool's).
fn sorted(value: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match value {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map.into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(entries.into_iter().map(|(key, inner)| (key, sorted(inner))).collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sorted).collect()),
        other => other,
    }
}

/// Writes `checked`: "this entry passed the citation check". An integrity seal, not a proof.
pub fn seal(voce: &mut Voce) -> Result<(), String> {
    voce.checked = None;
    let content_sha256 = content_sha256(voce)?;
    voce.checked = Some(Checked { commit: voce.commit.clone(), content_sha256 });
    Ok(())
}

pub fn seal_error(voce: &Voce) -> Option<String> {
    match &voce.checked {
        None => Some("the entry has no `checked` seal".into()),
        Some(checked) if checked.commit != voce.commit => Some("`checked` is for another commit".into()),
        Some(checked) => match content_sha256(voce) {
            Ok(sha) if sha == checked.content_sha256 => None,
            Ok(_) => Some("the entry changed after its seal".into()),
            Err(why) => Some(why),
        },
    }
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

// ───────────────────────── rules ─────────────────────────

/// Whitespace runs reduced to one space, ends trimmed.
pub fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Unicode general category Cf (format) of Unicode 15.0, as `unicodedata` in Python 3.12 lists it.
const FORMAT_CHARS: [(u32, u32); 21] = [
    (0xAD, 0xAD),
    (0x600, 0x605),
    (0x61C, 0x61C),
    (0x6DD, 0x6DD),
    (0x70F, 0x70F),
    (0x890, 0x891),
    (0x8E2, 0x8E2),
    (0x180E, 0x180E),
    (0x200B, 0x200F),
    (0x202A, 0x202E),
    (0x2060, 0x2064),
    (0x2066, 0x206F),
    (0xFEFF, 0xFEFF),
    (0xFFF9, 0xFFFB),
    (0x110BD, 0x110BD),
    (0x110CD, 0x110CD),
    (0x13430, 0x1343F),
    (0x1BCA0, 0x1BCA3),
    (0x1D173, 0x1D17A),
    (0xE0001, 0xE0001),
    (0xE0020, 0xE007F),
];

/// Cc, Cf or Co (Cs cannot exist in a Rust string).
fn is_hidden(ch: char) -> bool {
    let cp = ch as u32;
    ch.is_control()
        || FORMAT_CHARS.iter().any(|(a, b)| (*a..=*b).contains(&cp))
        || (0xE000..=0xF8FF).contains(&cp)
        || (0xF0000..=0xFFFFD).contains(&cp)
        || (0x100000..=0x10FFFD).contains(&cp)
}

fn is_word(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

/// A token that starts at a word boundary with `prefix` and continues with at least `min` characters
/// of `class`: `\bsk-[A-Za-z0-9]{16,}`.
fn prefixed_token(text: &str, prefix: &str, min: usize, class: fn(char) -> bool) -> bool {
    text.match_indices(prefix).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        before.is_none_or(|ch| !is_word(ch)) && text[at + prefix.len()..].chars().take_while(|ch| class(*ch)).count() >= min
    })
}

fn secret_like(text: &str) -> bool {
    text.contains("-----BEGIN")
        || prefixed_token(text, "sk-", 16, |ch| ch.is_ascii_alphanumeric())
        || prefixed_token(text, "ghp_", 20, |ch| ch.is_ascii_alphanumeric())
        || prefixed_token(text, "AKIA", 16, |ch| ch.is_ascii_uppercase() || ch.is_ascii_digit())
        || text.contains("/home/")
        || text.contains("/Users/")
        || prefixed_token(text, "ssh-rsa", 0, |_| false)
        || prefixed_token(text, "ssh-ed25519", 0, |_| false)
}

fn long_token(text: &str) -> bool {
    let mut run = 0usize;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '_' | '=' | '-') {
            run += 1;
            if run >= 40 {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

fn link_like(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("http://") || lower.contains("https://") || lower.contains("www.") || lower.contains("javascript:") || lower.contains("data:text")
}

/// The rules for a text of a claim: 1..=600 characters, no control, invisible or bidi characters, no
/// `<` or `>`, no link, nothing that looks like a secret or a path of the computer.
pub fn text_errors(text: &str, whom: &str) -> Vec<String> {
    let length = text.chars().count();
    if !(1..=MAX_TEXT).contains(&length) {
        return vec![format!("{whom}: text missing or over {MAX_TEXT} characters")];
    }
    let mut errors = Vec::new();
    if text.chars().any(is_hidden) {
        errors.push(format!("{whom}: control, invisible or bidi characters"));
    }
    if text.contains('<') || text.contains('>') {
        errors.push(format!("{whom}: contains < or >"));
    }
    if link_like(text) {
        errors.push(format!("{whom}: contains a link (links are built from the citations)"));
    }
    if secret_like(text) || long_token(text) {
        errors.push(format!("{whom}: looks like a secret, a key or a path of the computer"));
    }
    errors
}

pub fn quote_error(quote: &str) -> Option<String> {
    let squashed = squash(quote).chars().count();
    let secret = quote.contains("-----BEGIN")
        || prefixed_token(quote, "sk-", 16, |ch| ch.is_ascii_alphanumeric())
        || prefixed_token(quote, "ghp_", 20, |ch| ch.is_ascii_alphanumeric())
        || prefixed_token(quote, "AKIA", 16, |ch| ch.is_ascii_uppercase() || ch.is_ascii_digit());
    if quote.chars().count() > QUOTE_MAX || squashed < QUOTE_MIN || secret {
        return Some(format!("the literal quote must have {QUOTE_MIN} to {QUOTE_MAX} characters (and no secret)"));
    }
    None
}

pub fn path_error(path: &str) -> Option<&'static str> {
    if path.is_empty() || path.chars().count() > MAX_PATH {
        return Some("path missing or too long");
    }
    if !is_nfc(path) || path.contains('\\') || path.contains('\0') || path.starts_with('/') {
        return Some("path not normalised");
    }
    if path.split('/').any(|part| matches!(part, "" | "." | "..") || part.eq_ignore_ascii_case(".git")) {
        return Some("path with a segment that is not allowed");
    }
    None
}

/// `N` or `N-M`, 1 to 7 digits each.
pub fn parse_lines(lines: &str) -> Option<(u64, u64)> {
    let number =
        |part: &str| (!part.is_empty() && part.len() <= 7 && part.bytes().all(|b| b.is_ascii_digit())).then(|| part.parse::<u64>().ok()).flatten();
    match lines.split_once('-') {
        None => number(lines).map(|n| (n, n)),
        Some((first, last)) => Some((number(first)?, number(last)?)),
    }
}

pub fn is_id(id: &str) -> bool {
    let mut chars = id.chars();
    let first_ok = chars.next().is_some_and(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit());
    first_ok
        && id.len() <= 80
        && chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '.' | '_' | '-'))
        && !id.contains("..")
}

fn is_model(model: &str) -> bool {
    let mut chars = model.chars();
    chars.next().is_some_and(|ch| ch.is_ascii_alphanumeric())
        && model.len() <= 64
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | ':' | '/' | '-'))
}

pub fn is_tag(tag: &str) -> bool {
    let mut chars = tag.chars();
    chars.next().is_some_and(|ch| ch.is_ascii_alphanumeric())
        && tag.len() <= 100
        && chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '/' | '+' | '@' | '-'))
}

pub fn is_sha(sha: &str) -> bool {
    sha.len() == 40 && sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `https://github.com/<owner>/<name>` → (owner, name).
pub fn repo_parts(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://github.com/")?;
    let (owner, name) = rest.split_once('/')?;
    let owner_ok = owner.len() <= 39
        && owner.chars().next().is_some_and(|ch| ch.is_ascii_alphanumeric())
        && owner.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'));
    let name_ok = (1..=100).contains(&name.len()) && name.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'));
    (owner_ok && name_ok && !matches!(owner, "." | "..") && !matches!(name, "." | "..")).then_some((owner, name))
}

fn is_date(date: &str) -> bool {
    let parts: Vec<&str> = date.split('-').collect();
    let [year, month, day] = parts.as_slice() else { return false };
    let numeric = |part: &&str, len: usize| part.len() == len && part.bytes().all(|b| b.is_ascii_digit());
    if !(numeric(year, 4) && numeric(month, 2) && numeric(day, 2)) {
        return false;
    }
    let (year, month, day) = (year.parse::<i16>().unwrap_or(0), month.parse::<i8>().unwrap_or(0), day.parse::<i8>().unwrap_or(0));
    jiff::civil::Date::new(year, month, day).is_ok()
}

fn claim_errors(claim: &Affermazione, whom: &str) -> Vec<String> {
    let mut errors = text_errors(&claim.text.it, &format!("{whom}.it"));
    errors.extend(text_errors(&claim.text.en, &format!("{whom}.en")));
    if !(1..=MAX_CITES).contains(&claim.cites.len()) {
        errors.push(format!("{whom}: needs 1 to {MAX_CITES} citations"));
    }
    for (number, cite) in claim.cites.iter().enumerate() {
        let at = format!("{whom} citation {}", number + 1);
        if let Some(why) = path_error(&cite.path) {
            errors.push(format!("{at}: {why}"));
        }
        match parse_lines(&cite.lines) {
            Some((first, last)) if first >= 1 && last >= first && last - first < MAX_RANGE => {}
            _ => errors.push(format!("{at}: lines {:?} not valid (N or N-M, at most {MAX_RANGE})", cite.lines)),
        }
        errors.extend(quote_error(&cite.quote).map(|why| format!("{at}: {why}")));
        if !cite.blob.as_deref().is_some_and(is_sha) {
            errors.push(format!("{at}: the file's git sha is missing"));
        }
    }
    errors
}

/// All the rules of an entry that need no clone. Empty means valid. Like the tool with `stored`, the
/// seal and the files' git shas are required.
pub fn validate(voce: &Voce, scope: Scope) -> Vec<String> {
    let mut errors = Vec::new();
    if !is_id(&voce.id) {
        errors.push(format!("invalid id {:?}", voce.id));
    }
    if repo_parts(&voce.repo).is_none() {
        errors.push(format!("repo not allowed (only https://github.com/<owner>/<name>): {:?}", voce.repo));
    }
    if !is_model(&voce.model) {
        errors.push(format!("invalid model name {:?}", voce.model));
    }
    if !is_date(&voce.generated_at) {
        errors.push("generated_at is not a date (YYYY-MM-DD)".into());
    }
    if !(1..=100).contains(&voce.release.chars().count()) {
        errors.push("invalid release".into());
    }
    if !is_tag(&voce.tag) {
        errors.push("invalid tag".into());
    }
    if !is_sha(&voce.commit) {
        errors.push("invalid commit".into());
    }
    match (scope, voce.mode.as_deref()) {
        (Scope::Catalog, None | Some("code")) | (Scope::Local, Some(LOCAL_MODE)) => {}
        (Scope::Catalog, Some(other)) => errors.push(format!("mode {other:?}: only `code` is supported in the catalog")),
        (Scope::Local, other) => errors.push(format!("mode {other:?}: a local explanation has mode {LOCAL_MODE:?}")),
    }
    match render(voce) {
        Ok(bytes) if bytes.len() - 1 > MAX_ENTRY_BYTES => errors.push(format!("the entry is over {MAX_ENTRY_BYTES} bytes")),
        Ok(_) => {}
        Err(why) => errors.push(why),
    }
    let mut design_empty = false;
    for part in Part::ALL {
        let name = match part {
            Part::Logic => "logic",
            Part::Code => "code",
            Part::Design => "design",
        };
        let levels = voce.sections.part(part);
        if part == Part::Design && levels.base.is_empty() && levels.advanced.is_empty() {
            design_empty = true;
            continue;
        }
        for level in Level::ALL {
            let claims = levels.level(level);
            let level_name = if level == Level::Base { "base" } else { "advanced" };
            if !(1..=MAX_CLAIMS).contains(&claims.len()) {
                errors.push(format!("{name}.{level_name}: 1 to {MAX_CLAIMS} claims (there are {})", claims.len()));
                continue;
            }
            for (number, claim) in claims.iter().enumerate() {
                errors.extend(claim_errors(claim, &format!("{name}.{level_name}[{}]", number + 1)));
            }
        }
    }
    match (&voce.design_none, design_empty) {
        (None, true) => errors.push("design is empty: design_none with the reason is needed".into()),
        (Some(none), true) => {
            errors.extend(text_errors(&none.it, "design_none.it"));
            errors.extend(text_errors(&none.en, "design_none.en"));
        }
        (Some(_), false) => errors.push("design_none only when the design section is empty".into()),
        (None, false) => {}
    }
    if let Some(faq) = &voce.faq {
        if faq.len() != FAQ_COUNT {
            errors.push(format!("faq: exactly {FAQ_COUNT} questions are needed"));
        }
        for (number, item) in faq.iter().enumerate() {
            let whom = format!("faq[{}]", number + 1);
            for (lang, text) in [("it", &item.question.it), ("en", &item.question.en)] {
                errors.extend(text_errors(text, &format!("{whom}.question.{lang}")));
                if text.chars().count() > MAX_QUESTION {
                    errors.push(format!("{whom}.question.{lang}: over {MAX_QUESTION} characters"));
                }
            }
            let answer = Affermazione { text: item.answer.clone(), cites: item.cites.clone() };
            errors.extend(claim_errors(&answer, &whom));
        }
    }
    errors.extend(seal_error(voce));
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Real entries of the Explain explanations work (`ee/spiegazioni/*.json` at `d9c303e7`): see
    /// `tests/fixtures/ee-v2/PROVENANCE.md`. Every file of the folder is checked.
    fn fixtures() -> Vec<(String, Vec<u8>)> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ee-v2");
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
            .collect();
        files.sort_by_key(std::fs::DirEntry::file_name);
        files.into_iter().map(|entry| (entry.file_name().to_string_lossy().into_owned(), std::fs::read(entry.path()).unwrap())).collect()
    }

    #[test]
    fn real_entries_are_read_pass_the_catalog_rules_and_reproduce_their_seal() {
        let files = fixtures();
        assert!(files.len() >= 2);
        for (name, bytes) in files {
            let entry = parse(&bytes).unwrap_or_else(|why| panic!("{name}: {why}"));
            let errors = validate(&entry, Scope::Catalog);
            assert!(errors.is_empty(), "{name}: {errors:?}");
            let sealed = entry.checked.clone().unwrap();
            assert_eq!(content_sha256(&entry).unwrap(), sealed.content_sha256, "{name}: the seal is the Python tool's");
        }
    }

    #[test]
    fn the_rendered_bytes_read_back_to_the_same_entry_and_keep_the_seal() {
        for (name, bytes) in fixtures() {
            let entry = parse(&bytes).unwrap();
            let again = parse(&render(&entry).unwrap()).unwrap();
            assert_eq!(entry, again, "{name}");
            assert_eq!(seal_error(&again), None, "{name}");
        }
    }

    #[test]
    fn a_catalog_entry_is_not_a_local_one_and_the_other_way_round() {
        let (_, bytes) = fixtures().remove(0);
        let mut entry = parse(&bytes).unwrap();
        assert!(validate(&entry, Scope::Local).iter().any(|why| why.contains("mode")));
        entry.mode = Some(LOCAL_MODE.into());
        seal(&mut entry).unwrap();
        assert!(validate(&entry, Scope::Catalog).iter().any(|why| why.contains("mode")), "the signing rules refuse a local entry");
        assert!(validate(&entry, Scope::Local).is_empty());
    }

    #[test]
    fn a_changed_entry_a_key_too_many_or_a_docs_entry_is_refused() {
        let (_, bytes) = fixtures().remove(0);
        let mut entry = parse(&bytes).unwrap();
        entry.sections.logic.base[0].text.en.push('!');
        assert!(validate(&entry, Scope::Catalog).iter().any(|why| why.contains("changed after")));
        let mut value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        value["extra"] = serde_json::json!(1);
        assert!(parse(value.to_string().as_bytes()).is_err());
        let mut docs: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        docs["sections"]["logic"]["base"][0]["cites"][0] = serde_json::json!({ "url": "https://example.org/a", "quote": "x", "sha256": "0" });
        assert!(parse(docs.to_string().as_bytes()).is_err(), "citations by URL (docs mode) are not read here");
    }

    #[test]
    fn the_text_rules_refuse_what_the_tool_refuses() {
        for bad in [
            "a <b> c",
            "see https://x.org",
            "www.x.org",
            "key sk-abcdefghijklmnopqrstuvwxyz",
            "in /home/ubuntu",
            "ab\u{200b}cd",
            "x\u{202e}y",
            "ssh-rsa AAAA",
            "AKIAABCDEFGHIJKLMNOP",
            &"A".repeat(41),
            &"é".repeat(601),
            "",
        ] {
            assert!(!text_errors(bad, "t").is_empty(), "{bad:?}");
        }
        for good in ["It reads a file, then shows its bytes (in colour).", "Il file `main.rs` è letto.", &"é".repeat(600)] {
            assert!(text_errors(good, "t").is_empty(), "{good:?}");
        }
    }

    #[test]
    fn paths_lines_and_quotes_follow_the_tools_rules() {
        for bad in ["", "/etc/passwd", "a/../b", "a//b", "./a", "a\\b", ".git/config", "a/.GIT/x"] {
            assert!(path_error(bad).is_some(), "{bad:?}");
        }
        assert!(path_error("src/main.rs").is_none());
        assert_eq!(parse_lines("7"), Some((7, 7)));
        assert_eq!(parse_lines("10-40"), Some((10, 40)));
        for bad in ["", "-3", "3-", "a", "1-2-3", "12345678", "1.5"] {
            assert_eq!(parse_lines(bad), None, "{bad:?}");
        }
        assert!(quote_error("short").is_some());
        assert!(quote_error(&"x ".repeat(100)).is_some());
        assert!(quote_error("let colors = ColorScheme::default();").is_none());
    }
}
