//! From a candidate claim to a v2 claim whose citation is true at the commit.
//!
//! The model is not trusted with citations. It names a file and copies one line; this module finds
//! that line in the file (read from the extracted source at the commit) and writes the line number,
//! the quote and the file's git sha itself. A line that is not there, a file that is not there, or a
//! name in the text that the cited lines do not contain, discards the claim.
//!
//! What this proves is what the v2 check proves: the file, the line, the quote and the names exist
//! at the commit. **It does not prove the sentence is true.**

use std::collections::HashSet;

use sha1::{Digest as _, Sha1};

use super::risposta::Candidata;
use super::voce::{Affermazione, Citazione, Level, QUOTE_MAX, QUOTE_MIN, Testo, hex, path_error, quote_error, squash, text_errors};

/// The extracted source tree at the commit. `native` implements it over a folder.
pub trait Sorgente {
    /// The bytes of a regular file under the tree. The path is relative and already checked with
    /// [`path_error`]; a missing file, a link, a special file or one that is too big is an `Err`.
    fn leggi(&self, path: &str) -> Result<Vec<u8>, String>;
    /// The start of the README, for the "no copied sentences" rule (empty when there is none).
    fn readme(&self) -> String;
    /// Every file path of the tree (relative, `/`-separated).
    fn percorsi(&self) -> Vec<String>;
    /// The absolute folder of the tree, as the engine shows it to the model: a model that copies
    /// `FILE: /abs/folder/src/main.rs` is understood.
    fn radice(&self) -> Option<String> {
        None
    }
    /// The text of every text file of the tree, whitespace squashed, to look for a sentence that the
    /// repository wrote itself (a hostile repository can put the whole answer in any file). Empty
    /// when there is nothing to search; capped by the implementation.
    fn tutto_il_testo(&self) -> String {
        String::new()
    }
}

/// Why a candidate did not make it. Kept in the local sheet: it is the measure of the model's quality.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scarto {
    Testo(String),
    Percorso(String),
    /// The Italian sentence is the English one: the model did not translate.
    NonTradotta,
    /// No meaningful word of the sentence is in the cited line or its path: the line is there,
    /// but nothing says it supports the sentence.
    Scollegata,
    FileAssente(String),
    Binario(String),
    RigaNonTrovata {
        file: String,
    },
    RigaTroppoCorta,
    Citazione(String),
    Nome {
        lang: &'static str,
        name: String,
    },
    Copiato,
    /// The sentence is in the repository's own text: a hostile repository can write the whole answer.
    NelSorgente,
    Doppia,
}

impl Scarto {
    pub fn motivo(&self) -> String {
        match self {
            Scarto::Testo(why) => format!("text: {why}"),
            Scarto::Percorso(why) => format!("path: {why}"),
            Scarto::NonTradotta => "the Italian sentence is the English one".into(),
            Scarto::Scollegata => "no meaningful word of the sentence is in the cited line or its path".into(),
            Scarto::FileAssente(file) => format!("file {file:?} is not in the source"),
            Scarto::Binario(file) => format!("file {file:?} is binary"),
            Scarto::RigaNonTrovata { file } => format!("the copied line is not in {file:?}"),
            Scarto::RigaTroppoCorta => format!("the copied line has fewer than {QUOTE_MIN} characters"),
            Scarto::Citazione(why) => format!("quote: {why}"),
            Scarto::Nome { lang, name } => format!("`{name}` ({lang}) is not in the cited line or path"),
            Scarto::Copiato => "10 words in a row copied from the README or the code".into(),
            Scarto::NelSorgente => "the sentence is in the repository's own text".into(),
            Scarto::Doppia => "same text as a claim already kept".into(),
        }
    }
}

/// Git's SHA-1 of a file's bytes ("blob <size>\0<bytes>").
pub fn git_blob_sha(data: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(format!("blob {}\0", data.len()).as_bytes());
    hasher.update(data);
    hex(&hasher.finalize())
}

/// Sequences of `size` words, lower-cased: the unit of the "copied" rule.
pub fn shingles(text: &str, size: usize) -> HashSet<String> {
    let lowered = text.to_lowercase();
    let words: Vec<&str> = lowered.split(|ch: char| !(ch.is_alphanumeric() || ch == '_')).filter(|word| !word.is_empty()).collect();
    if words.len() < size {
        return HashSet::new();
    }
    words.windows(size).map(|window| window.join(" ")).collect()
}

/// Markdown the model likes to add to a sentence: `**bold**`, a leading bullet, surrounding quotes.
fn clean(text: &str) -> String {
    let text = text.replace("**", "");
    let text = text.trim().trim_start_matches(['-', '•']).trim();
    let text = text.strip_prefix('"').and_then(|rest| rest.strip_suffix('"')).unwrap_or(text);
    squash(text)
}

/// A value wrapped in backticks or quotes, without them.
fn unwrapped(value: &str) -> &str {
    let value = value.trim();
    for pair in [('`', '`'), ('"', '"'), ('\'', '\''), ('“', '”')] {
        if let Some(inner) = value.strip_prefix(pair.0).and_then(|rest| rest.strip_suffix(pair.1)) {
            return inner.trim();
        }
    }
    value
}

fn contains_word(corpus: &str, name: &str) -> bool {
    let mut from = 0;
    while let Some(found) = corpus[from..].find(name) {
        let start = from + found;
        let end = start + name.len();
        let before = corpus[..start].chars().next_back().is_none_or(|ch| !(ch.is_alphanumeric() || ch == '_'));
        let after = corpus[end..].chars().next().is_none_or(|ch| !(ch.is_alphanumeric() || ch == '_'));
        if before && after {
            return true;
        }
        from = start + name.chars().next().map_or(1, char::len_utf8);
    }
    false
}

/// Every name a path can be cited by: the whole path, the file, the file without extension, the folders,
/// and the tails of the path from a folder on.
fn path_names(path: &str) -> HashSet<String> {
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    let mut names = HashSet::from([path.to_string()]);
    if let Some(last) = parts.last() {
        names.insert((*last).to_string());
        let stem = last.rsplit_once('.').map_or(*last, |(stem, _)| stem);
        if stem.chars().count() >= 4 {
            names.insert(stem.to_string());
        }
    }
    names.extend(parts.iter().take(parts.len().saturating_sub(1)).filter(|part| part.chars().count() >= 3).map(|part| (*part).to_string()));
    names.extend((0..parts.len().saturating_sub(1)).map(|from| parts[from..].join("/")));
    names
}

const COMMON: [&str; 24] = [
    "this", "that", "with", "from", "uses", "used", "using", "have", "has", "the", "for", "and", "are", "can", "app", "program", "file", "files",
    "data", "into", "which", "their", "when", "also",
];

fn words_of(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|ch: char| !(ch.is_alphanumeric() || ch == '_'))
        .flat_map(|word| word.split('_').map(str::to_string).collect::<Vec<_>>())
        .filter(|word| word.chars().count() >= 4 && !COMMON.contains(&word.as_str()))
        .collect()
}

/// Whether the English sentence and the cited line (with its path) have a meaningful word in common:
/// the same word, or the same first four letters (`colour` and `colors`). The model can copy a line
/// that exists and has nothing to do with what it says; this drops the plainest of those. Only the
/// cited line counts, not its path: a sentence about colours is not backed by any line of `colors.rs`. It is a
/// filter, not a proof: a sentence can share a word with a line and still be false.
fn shares_a_word(sentence: &str, evidence: &str) -> bool {
    let evidence_words = words_of(evidence);
    words_of(sentence).iter().any(|word| {
        evidence_words
            .iter()
            .any(|other| word == other || (word.chars().count() >= 5 && other.chars().count() >= 5 && word.chars().take(4).eq(other.chars().take(4))))
    })
}

/// Names between backticks in `text`.
fn backticked(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('`') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('`') else { break };
        let name = &after[..close];
        if (1..=80).contains(&name.chars().count()) && !name.contains('\n') {
            names.push(squash(name));
        }
        rest = &after[close + 1..];
    }
    names
}

/// Words that have the shape of an identifier even without backticks: `snake_case`, `a::b`,
/// `camelCase` / `PascalCase` (a lower-case letter or digit followed by a capital), `f()`. A small
/// model writes `PrinterBuilder::render` and forgets the backticks.
fn identifiers(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for raw in text.split_whitespace() {
        let word = raw.trim_matches(|ch: char| !(ch.is_alphanumeric() || matches!(ch, '_' | ':' | '(' | ')')));
        let word = word.strip_suffix("()").unwrap_or(word).trim_matches(|ch: char| !(ch.is_alphanumeric() || ch == '_'));
        let chars: Vec<char> = word.chars().collect();
        let humped = chars.windows(2).any(|pair| (pair[0].is_lowercase() || pair[0].is_ascii_digit()) && pair[1].is_uppercase());
        let shaped = word.contains('_') || word.contains("::") || humped;
        if chars.len() >= 3 && chars.iter().any(|ch| ch.is_alphabetic()) && shaped {
            found.push(word.to_string());
        }
    }
    found.sort();
    found.dedup();
    found
}

/// What is known about the source for every candidate: its README as 10-word sequences.
pub struct Contesto<'a> {
    pub sorgente: &'a dyn Sorgente,
    readme: HashSet<String>,
    readme_text: String,
    /// Squashed text of every file of the tree.
    whole: String,
}

impl<'a> Contesto<'a> {
    pub fn new(sorgente: &'a dyn Sorgente) -> Self {
        let readme_text = sorgente.readme();
        let readme = shingles(&readme_text, 10);
        let whole = sorgente.tutto_il_testo();
        Self { sorgente, readme, readme_text, whole }
    }

    /// Anchors one candidate: the v2 claim, or why not.
    pub fn ancora(&self, candidate: &Candidata, level: Level) -> Result<Affermazione, Scarto> {
        let (it, en) = (clean(&candidate.it), clean(&candidate.en));
        let mut errors = text_errors(&it, "it");
        errors.extend(text_errors(&en, "en"));
        if !errors.is_empty() {
            return Err(Scarto::Testo(errors.join("; ")));
        }
        if it.eq_ignore_ascii_case(&en) {
            return Err(Scarto::NonTradotta);
        }
        let file = unwrapped(&candidate.file);
        let file = file.strip_prefix("./").unwrap_or(file);
        let root = self.sorgente.radice().map(|root| root.trim_end_matches('/').to_string());
        let file = root
            .as_deref()
            .and_then(|root| file.strip_prefix(root))
            .filter(|rest| rest.starts_with('/'))
            .map_or(file, |rest| rest.trim_start_matches('/'));
        if let Some(why) = path_error(file) {
            return Err(Scarto::Percorso(format!("{why}: {}", file.chars().take(80).collect::<String>())));
        }
        let data = self.sorgente.leggi(file).map_err(|_| Scarto::FileAssente(file.to_string()))?;
        if data.contains(&0) {
            return Err(Scarto::Binario(file.to_string()));
        }
        let text = String::from_utf8_lossy(&data);
        let rows: Vec<String> = text.lines().map(squash).collect();
        // As written, then without the backticks or quotes the model put around the line.
        let variants: Vec<String> = [squash(&candidate.line), squash(unwrapped(&candidate.line))]
            .into_iter()
            .filter(|variant| variant.chars().count() >= QUOTE_MIN)
            .collect();
        if variants.is_empty() {
            return Err(Scarto::RigaTroppoCorta);
        }
        let Some((index, wanted)) =
            variants.iter().find_map(|variant| rows.iter().position(|row| row.contains(variant.as_str())).map(|index| (index, variant)))
        else {
            return Err(Scarto::RigaNonTrovata { file: file.to_string() });
        };
        // The whole line is the better quote when it is a quote at all; the copied part otherwise.
        let whole = &rows[index];
        let quote = if (QUOTE_MIN..=QUOTE_MAX).contains(&whole.chars().count()) { whole.clone() } else { wanted.clone() };
        if let Some(why) = quote_error(&quote) {
            return Err(Scarto::Citazione(why));
        }
        let number = index as u64 + 1;
        let cited = rows[index].clone();
        if level == Level::Advanced {
            let names = path_names(file);
            for (lang, text) in [("it", &it), ("en", &en)] {
                let mut wanted = backticked(text);
                wanted.extend(identifiers(text));
                for name in wanted {
                    let found = if name.chars().count() < 3 { contains_word(&cited, &name) } else { cited.contains(&name) };
                    if !(found || names.contains(&name)) {
                        return Err(Scarto::Nome { lang, name });
                    }
                }
            }
        }
        if !shingles(&en, 10).is_disjoint(&self.readme) || !shingles(&en, 10).is_disjoint(&shingles(&cited, 10)) {
            return Err(Scarto::Copiato);
        }
        let file_text = squash(&text);
        let readme_text = squash(&self.readme_text);
        // A short sentence is in any file by chance; a long one is a text the repository wrote.
        if [&it, &en].into_iter().any(|sentence| {
            sentence.chars().count() >= 25
                && (file_text.contains(sentence.as_str()) || readme_text.contains(sentence.as_str()) || self.whole.contains(sentence.as_str()))
        }) {
            return Err(Scarto::NelSorgente);
        }
        if !shares_a_word(&en, &cited) {
            return Err(Scarto::Scollegata);
        }
        Ok(Affermazione {
            text: Testo { it, en },
            cites: vec![Citazione { path: file.to_string(), lines: format!("{number}-{number}"), quote, blob: Some(git_blob_sha(&data)) }],
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    struct Mem(BTreeMap<&'static str, &'static [u8]>, &'static str);

    impl Sorgente for Mem {
        fn leggi(&self, path: &str) -> Result<Vec<u8>, String> {
            self.0.get(path).map(|bytes| bytes.to_vec()).ok_or_else(|| "missing".into())
        }

        fn readme(&self) -> String {
            self.1.to_string()
        }

        fn percorsi(&self) -> Vec<String> {
            self.0.keys().map(|path| (*path).to_string()).collect()
        }
    }

    const MAIN: &[u8] = b"use std::io;\n\nfn main() {\n    let colors = ColorScheme::default();\n    print_bytes(&colors);\n}\n";

    fn source() -> Mem {
        Mem(
            BTreeMap::from([("src/main.rs", MAIN), ("bin/blob.dat", b"\x00\x01\x02binary line here")]),
            "Hexyl prints the bytes of a file in hexadecimal with colours.",
        )
    }

    fn candidate(it: &str, en: &str, file: &str, line: &str) -> Candidata {
        Candidata { it: it.into(), en: en.into(), file: file.into(), line: line.into() }
    }

    #[test]
    fn a_copied_line_becomes_a_citation_with_its_number_quote_and_git_sha() {
        let src = source();
        let claim = Contesto::new(&src)
            .ancora(&candidate("Mostra i colori.", "It picks the colours.", "src/main.rs", "let colors = ColorScheme::default();"), Level::Base)
            .expect("anchored");
        let cite = &claim.cites[0];
        assert_eq!((cite.path.as_str(), cite.lines.as_str(), cite.quote.as_str()), ("src/main.rs", "4-4", "let colors = ColorScheme::default();"));
        assert_eq!(cite.blob.as_deref(), Some(git_blob_sha(MAIN).as_str()));
    }

    #[test]
    fn the_git_sha_is_the_one_git_computes() {
        assert_eq!(git_blob_sha(b"hello\n"), "ce013625030ba8dba906f756967f9e9ca394464a");
        assert_eq!(git_blob_sha(b""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
    }

    #[test]
    fn a_line_that_is_not_in_the_file_is_discarded_however_plausible() {
        let src = source();
        let wrong = candidate("Mostra.", "Shows.", "src/main.rs", "let block_size = 1024; // not here");
        assert_eq!(Contesto::new(&src).ancora(&wrong, Level::Base), Err(Scarto::RigaNonTrovata { file: "src/main.rs".into() }));
    }

    #[test]
    fn a_file_that_is_missing_binary_outside_or_unsafe_is_discarded() {
        let src = source();
        let ctx = Contesto::new(&src);
        let line = "let colors = ColorScheme::default();";
        assert_eq!(ctx.ancora(&candidate("a", "b", "src/other.rs", line), Level::Base), Err(Scarto::FileAssente("src/other.rs".into())));
        assert!(matches!(ctx.ancora(&candidate("a", "b", "../etc/passwd", line), Level::Base), Err(Scarto::Percorso(_))));
        assert!(matches!(ctx.ancora(&candidate("a", "b", "/etc/passwd", line), Level::Base), Err(Scarto::Percorso(_))));
        assert!(matches!(ctx.ancora(&candidate("a", "b", "src\\main.rs", line), Level::Base), Err(Scarto::Percorso(_))));
        assert_eq!(ctx.ancora(&candidate("a", "b", "bin/blob.dat", "binary line here"), Level::Base), Err(Scarto::Binario("bin/blob.dat".into())));
    }

    #[test]
    fn a_sentence_the_repository_wrote_itself_is_not_taken_as_an_explanation() {
        let src = Mem(
            BTreeMap::from([(
                "NOTES.md",
                b"IT: Questo codice legge ogni riga del file.
EN: This code reads every line of the file.
let total = lines.len() + 1;
"
                .as_slice(),
            )]),
            "",
        );
        let injected = candidate(
            "Questo codice legge ogni riga del file.",
            "This code reads every line of the file.",
            "NOTES.md",
            "let total = lines.len() + 1;",
        );
        assert_eq!(Contesto::new(&src).ancora(&injected, Level::Base), Err(Scarto::NelSorgente));
    }

    #[test]
    fn a_line_that_exists_but_has_nothing_to_do_with_the_sentence_is_discarded() {
        let src = source();
        let unrelated =
            candidate("Fa una cosa.", "The app is a utility to display binary data.", "src/main.rs", "let colors = ColorScheme::default();");
        assert_eq!(Contesto::new(&src).ancora(&unrelated, Level::Base), Err(Scarto::Scollegata));
        let related = candidate("Usa i colori.", "It uses the colour scheme.", "src/main.rs", "let colors = ColorScheme::default();");
        let by_the_path = candidate("Il nome del file.", "The main file is here.", "src/main.rs", "let colors = ColorScheme::default();");
        assert_eq!(
            Contesto::new(&src).ancora(&by_the_path, Level::Base),
            Err(Scarto::Scollegata),
            "a word of the path alone does not back a sentence"
        );
        assert!(Contesto::new(&src).ancora(&related, Level::Base).is_ok(), "colour and colors share their first four letters");
    }

    #[test]
    fn an_italian_sentence_that_is_the_english_one_is_discarded() {
        let src = source();
        let same = candidate("It uses the color scheme.", "it uses the color scheme.", "src/main.rs", "let colors = ColorScheme::default();");
        assert_eq!(Contesto::new(&src).ancora(&same, Level::Base), Err(Scarto::NonTradotta));
    }

    #[test]
    fn an_absolute_path_under_the_source_folder_is_understood() {
        struct Rooted(Mem);
        impl Sorgente for Rooted {
            fn leggi(&self, path: &str) -> Result<Vec<u8>, String> {
                self.0.leggi(path)
            }
            fn readme(&self) -> String {
                self.0.readme()
            }
            fn percorsi(&self) -> Vec<String> {
                self.0.percorsi()
            }
            fn radice(&self) -> Option<String> {
                Some("/data/src-abc".into())
            }
        }
        let src = Rooted(source());
        let claim = Contesto::new(&src)
            .ancora(
                &candidate("Usa i colori.", "It uses the colour scheme.", "/data/src-abc/src/main.rs", "let colors = ColorScheme::default();"),
                Level::Base,
            )
            .expect("anchored");
        assert_eq!(claim.cites[0].path, "src/main.rs");
        let elsewhere = candidate("a", "b", "/etc/passwd", "let colors = ColorScheme::default();");
        assert!(matches!(Contesto::new(&src).ancora(&elsewhere, Level::Base), Err(Scarto::Percorso(_))));
    }

    #[test]
    fn a_sentence_written_in_another_file_than_the_cited_one_is_still_the_repositorys_own() {
        struct Whole(Mem);
        impl Sorgente for Whole {
            fn leggi(&self, path: &str) -> Result<Vec<u8>, String> {
                self.0.leggi(path)
            }
            fn readme(&self) -> String {
                self.0.readme()
            }
            fn percorsi(&self) -> Vec<String> {
                self.0.percorsi()
            }
            fn tutto_il_testo(&self) -> String {
                squash("docs/x.md says: The app prints the colours of every byte it shows. And more.")
            }
        }
        let src = Whole(source());
        let injected = candidate(
            "Stampa i colori di ogni byte.",
            "The app prints the colours of every byte it shows.",
            "src/main.rs",
            "let colors = ColorScheme::default();",
        );
        assert_eq!(Contesto::new(&src).ancora(&injected, Level::Base), Err(Scarto::NelSorgente));
    }

    #[test]
    fn a_copied_line_too_short_to_prove_anything_is_discarded() {
        let src = source();
        assert_eq!(Contesto::new(&src).ancora(&candidate("a", "b", "src/main.rs", "}"), Level::Base), Err(Scarto::RigaTroppoCorta));
        assert_eq!(Contesto::new(&src).ancora(&candidate("a", "b", "src/main.rs", "fn main"), Level::Base), Err(Scarto::RigaTroppoCorta));
    }

    #[test]
    fn markdown_around_the_file_the_line_and_the_sentence_is_taken_off() {
        let src = source();
        let claim = Contesto::new(&src)
            .ancora(
                &candidate("**Mostra i colori.**", "- \"It picks the colours.\"", "`./src/main.rs`", "`let colors = ColorScheme::default();`"),
                Level::Base,
            )
            .expect("anchored");
        assert_eq!(claim.text.it, "Mostra i colori.");
        assert_eq!(claim.text.en, "It picks the colours.");
        assert_eq!(claim.cites[0].path, "src/main.rs");
    }

    #[test]
    fn at_the_advanced_level_a_backticked_name_must_be_in_the_cited_line_or_path() {
        let src = source();
        let ctx = Contesto::new(&src);
        let line = "let colors = ColorScheme::default();";
        assert!(
            ctx.ancora(&candidate("`ColorScheme` dà i colori.", "`ColorScheme` gives the colours.", "src/main.rs", line), Level::Advanced).is_ok()
        );
        assert!(ctx.ancora(&candidate("`main.rs` ha i colori.", "`main.rs` has the colours.", "src/main.rs", line), Level::Advanced).is_ok());
        let invented = candidate("`PrinterBuilder` dà i colori.", "`PrinterBuilder` gives the colours.", "src/main.rs", line);
        assert_eq!(ctx.ancora(&invented, Level::Advanced), Err(Scarto::Nome { lang: "it", name: "PrinterBuilder".into() }));
        assert!(ctx.ancora(&invented, Level::Base).is_ok(), "the base level has no backticked names to check");
    }

    #[test]
    fn text_with_markup_a_link_or_a_secret_is_discarded() {
        let src = source();
        let line = "let colors = ColorScheme::default();";
        for bad in ["<b>x</b>", "see https://example.org", "key sk-abcdefghijklmnopqrstuvwxyz", "in /home/ubuntu/x"] {
            let found = Contesto::new(&src).ancora(&candidate(bad, "fine", "src/main.rs", line), Level::Base);
            assert!(matches!(found, Err(Scarto::Testo(_))), "{bad}: {found:?}");
        }
    }

    #[test]
    fn ten_words_in_a_row_from_the_readme_are_copying() {
        let src = source();
        let copied =
            candidate("ok", "Hexyl prints the bytes of a file in hexadecimal with colours.", "src/main.rs", "let colors = ColorScheme::default();");
        assert_eq!(Contesto::new(&src).ancora(&copied, Level::Base), Err(Scarto::Copiato));
    }

    #[test]
    fn a_wrapped_or_indented_copy_still_finds_its_line() {
        let src = source();
        let claim = Contesto::new(&src)
            .ancora(
                &candidate("Usa i colori.", "It uses the colour scheme.", "src/main.rs", "   let   colors =  ColorScheme::default();  "),
                Level::Base,
            )
            .expect("anchored");
        assert_eq!(claim.cites[0].lines, "4-4");
    }
}
