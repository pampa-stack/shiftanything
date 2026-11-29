//! From the outcome of every question to a v2 entry, or to the reason there is none.
//!
//! Nothing partial is presented as complete: when a part and level of the v2 entry end with no
//! verified claim, there is no entry. The three frequently asked questions are not in the v2 format;
//! they go to the local sheet, and a missing answer is reported, not hidden.

use serde::{Deserialize, Serialize};
use sha2::Digest as _;

use super::citazioni::Scarto;
use super::domande::{Domanda, Kind};
use super::voce::{self, Affermazione, FAQ_COUNT, Level, MAX_CLAIMS, Part, Testo, Voce};
use super::{ENGINE_ID, ExpectedModel, PROMPT_VERSION};

/// What one question produced, over all its attempts.
#[derive(Debug, Clone, PartialEq)]
pub struct Esito {
    pub domanda: Domanda,
    pub tenute: Vec<Affermazione>,
    /// Candidates and blocks that did not make it, with the reason.
    pub scartate: Vec<Scartata>,
    /// The model said there is nothing to explain.
    pub none: Option<String>,
    pub tentativi: u32,
    pub secondi: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scartata {
    /// The Italian sentence, or the block's fault when there is no sentence.
    pub text: String,
    pub reason: String,
}

impl Scartata {
    /// A sentence the text rules refused is not kept: it may be what looked like a secret or a path.
    pub fn new(text: &str, scarto: &Scarto) -> Self {
        let shown = if matches!(scarto, Scarto::Testo(_)) { "(not kept)".to_string() } else { text.chars().take(120).collect() };
        Self { text: shown, reason: scarto.motivo() }
    }

    /// A block the reader could not use: only what was missing, never the block's text.
    pub fn blocco(reason: &str) -> Self {
        Self { text: String::new(), reason: reason.to_string() }
    }
}

/// Where the entry comes from: what the caller knows about the repository and the run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origine {
    /// The catalog id when the repository is a catalog card; otherwise [`id_per`] is used.
    pub id: Option<String>,
    pub owner: String,
    pub repo: String,
    pub commit: String,
    pub tag: Option<String>,
    pub release: Option<String>,
    /// `YYYY-MM-DD`.
    pub data: String,
    pub modello: &'static ExpectedModel,
}

/// Why there is no entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Incompleta {
    /// `part.level` of each question that produced no verified claim.
    pub vuote: Vec<String>,
    /// Rules of the format the assembled entry broke (a bug of ours when not empty).
    pub regole: Vec<String>,
}

impl std::fmt::Display for Incompleta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if !self.vuote.is_empty() {
            write!(out, "no verified claim for: {}", self.vuote.join(", "))?;
        }
        if !self.regole.is_empty() {
            write!(out, "{}the entry breaks the format: {}", if self.vuote.is_empty() { "" } else { "; " }, self.regole.join("; "))?;
        }
        Ok(())
    }
}

/// The id of an entry for a repository that is not in the catalog.
pub fn id_per(owner: &str, repo: &str) -> String {
    let slug = |text: &str| {
        text.to_ascii_lowercase()
            .chars()
            .map(|ch| if ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '.' | '-') { ch } else { '-' })
            .collect::<String>()
    };
    let mut full = format!("{}--{}", slug(owner), slug(repo));
    while full.contains("..") {
        full = full.replace("..", "-.");
    }
    if full.len() <= 80 {
        return full;
    }
    // Cut, with a hash of the whole name so two long names do not collide.
    let hash = voce::hex(&sha2::Sha256::digest(format!("{owner}/{repo}").as_bytes()));
    format!("{}-{}", full.chars().take(70).collect::<String>().trim_end_matches(['.', '-']), &hash[..8])
}

/// A path that looks like a design file (the same list as the Explain tool's `DESIGN_FILES`).
pub fn design_like(path: &str) -> bool {
    let lower = path.to_lowercase();
    ["tailwind.config", "theme", "token", "design", "color", "colour", "palette", "components/ui/"].iter().any(|word| lower.contains(word))
        || lower.ends_with(".css")
        || lower.ends_with(".scss")
}

/// The reason written in `design_none` when the model finds no design system. The model's own words
/// stay in the local sheet: they are a claim nobody checked.
fn design_none() -> Testo {
    Testo {
        it: "Il modello non ha trovato un design system nel codice di questo repository.".into(),
        en: "The model found no design system in this repository's code.".into(),
    }
}

fn level_name(level: Level) -> &'static str {
    if level == Level::Base { "base" } else { "advanced" }
}

fn part_name(part: Part) -> &'static str {
    match part {
        Part::Logic => "logic",
        Part::Code => "code",
        Part::Design => "design",
    }
}

fn dedupe(mut claims: Vec<Affermazione>) -> Vec<Affermazione> {
    let mut seen = std::collections::HashSet::new();
    claims.retain(|claim| seen.insert(claim.text.en.to_lowercase()));
    claims.truncate(MAX_CLAIMS);
    claims
}

/// The entry, the frequently asked questions, and what was left out.
#[derive(Debug, Clone, PartialEq)]
pub struct Assemblata {
    pub voce: Voce,
    /// The answered questions, whether or not the entry could carry them (it needs all three).
    pub faq: Vec<voce::Faq>,
    /// FAQ questions with no verified answer (their text, in English).
    pub faq_senza_risposta: Vec<String>,
}

/// `has_design_files`: some path of the source looks like a design file (see [`design_like`]); a model
/// that says "there is none" does not count against that.
pub fn assembla(origine: &Origine, esiti: &[Esito], has_design_files: bool) -> Result<Assemblata, Incompleta> {
    let mut voce = Voce {
        id: origine.id.clone().unwrap_or_else(|| id_per(&origine.owner, &origine.repo)),
        repo: format!("https://github.com/{}/{}", origine.owner, origine.repo),
        release: origine.release.clone().unwrap_or_else(|| origine.commit.chars().take(12).collect()),
        tag: origine.tag.clone().unwrap_or_else(|| origine.commit.chars().take(12).collect()),
        commit: origine.commit.clone(),
        generated_at: origine.data.clone(),
        model: origine.modello.name.to_string(),
        mode: Some(voce::LOCAL_MODE.to_string()),
        sections: voce::Sezioni::default(),
        checked: None,
        design_none: None,
        faq: None,
    };
    let mut vuote = Vec::new();
    let design_answers: Vec<&Esito> = esiti.iter().filter(|esito| matches!(esito.domanda.kind, Kind::Section(Part::Design, _))).collect();
    // Only when both design questions say there is nothing, and no file of the source looks like one.
    let design_nothing =
        !has_design_files && design_answers.len() == 2 && design_answers.iter().all(|esito| esito.none.is_some() && esito.tenute.is_empty());
    let mut faq: Vec<voce::Faq> = Vec::new();
    let mut faq_senza_risposta = Vec::new();
    for esito in esiti {
        match esito.domanda.kind {
            Kind::Section(part, level) => {
                voce.sections.part_mut(part).level_mut(level).extend(esito.tenute.iter().cloned());
            }
            Kind::Faq(_) => {
                let question = esito.domanda.faq_question();
                match esito.tenute.first() {
                    Some(answer) => faq.push(voce::Faq { question, answer: answer.text.clone(), cites: answer.cites.clone() }),
                    None => faq_senza_risposta.push(question.en),
                }
            }
        }
    }
    for part in Part::ALL {
        for level in Level::ALL {
            let claims = voce.sections.part_mut(part).level_mut(level);
            *claims = dedupe(std::mem::take(claims));
        }
    }
    let design = &voce.sections.design;
    if design.base.is_empty() && design.advanced.is_empty() && design_nothing {
        voce.design_none = Some(design_none());
    }
    for part in Part::ALL {
        if part == Part::Design && voce.design_none.is_some() {
            continue;
        }
        for level in Level::ALL {
            if voce.sections.part(part).level(level).is_empty() {
                vuote.push(format!("{}.{}", part_name(part), level_name(level)));
            }
        }
    }
    if !vuote.is_empty() {
        return Err(Incompleta { vuote, regole: Vec::new() });
    }
    // The v2 wants exactly three, each with a true citation: with fewer there is no `faq` at all, and
    // the sheet says so (the entry is not complete).
    if faq.len() == FAQ_COUNT {
        voce.faq = Some(faq.clone());
    }
    let sealed = voce::seal(&mut voce);
    let mut regole = voce::validate(&voce, voce::Scope::Local);
    regole.extend(sealed.err());
    if !regole.is_empty() {
        return Err(Incompleta { vuote: Vec::new(), regole });
    }
    Ok(Assemblata { voce, faq, faq_senza_risposta })
}

/// What a question cost and gave, for the sheet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DomandaRegistrata {
    pub key: String,
    pub attempts: u32,
    pub seconds: f64,
    pub kept: usize,
    pub discarded: Vec<Scartata>,
    pub none: Option<String>,
}

/// The local sheet (`<commit>.local.json`, format `ee-local-1`): what the v2 entry has no room for.
/// It stays on this computer, is never signed and never goes into an index.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scheda {
    pub format: String,
    pub engine: String,
    pub engine_version: String,
    pub prompt_version: u32,
    pub mode: String,
    pub ollama_base: String,
    pub text_model: ModelloRegistrato,
    pub embed_model: ModelloRegistrato,
    pub questions: Vec<DomandaRegistrata>,
    pub faq_without_answer: Vec<String>,
    /// False when a frequently asked question has no verified answer.
    pub complete: bool,
    /// The SHA-256 of the entry this sheet belongs to (`checked.content_sha256`).
    pub entry_sha256: String,
    /// The files the entry cites, as found in the extracted folder: the entry's `blob` comes from
    /// these bytes, which `export-subst` or an `eol` attribute can make differ from the commit's.
    pub cited_files: Vec<FileCitato>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileCitato {
    pub path: String,
    pub git_blob: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelloRegistrato {
    pub name: String,
    pub digest: String,
}

impl From<&ExpectedModel> for ModelloRegistrato {
    fn from(model: &ExpectedModel) -> Self {
        Self { name: model.name.into(), digest: model.digest.into() }
    }
}

impl Scheda {
    /// `local` is the only mode today; a run with the user's own key will say so here.
    pub fn nuova(engine_version: &str, ollama_base: &str, esiti: &[Esito], assemblata: &Assemblata) -> Self {
        Self {
            format: "explain-local-1".into(),
            engine: ENGINE_ID.into(),
            engine_version: engine_version.into(),
            prompt_version: PROMPT_VERSION,
            mode: "local".into(),
            ollama_base: ollama_base.into(),
            text_model: (&super::TEXT_MODEL).into(),
            embed_model: (&super::EMBED_MODEL).into(),
            questions: esiti
                .iter()
                .map(|esito| DomandaRegistrata {
                    key: esito.domanda.key(),
                    attempts: esito.tentativi,
                    seconds: (esito.secondi * 10.0).round() / 10.0,
                    kept: esito.tenute.len(),
                    discarded: esito.scartate.clone(),
                    none: esito.none.clone(),
                })
                .collect(),
            faq_without_answer: assemblata.faq_senza_risposta.clone(),
            complete: assemblata.faq_senza_risposta.is_empty(),
            entry_sha256: assemblata.voce.checked.as_ref().map(|checked| checked.content_sha256.clone()).unwrap_or_default(),
            cited_files: cited_files(&assemblata.voce),
        }
    }
}

fn cited_files(voce: &Voce) -> Vec<FileCitato> {
    let mut files: Vec<FileCitato> = Part::ALL
        .iter()
        .flat_map(|part| Level::ALL.iter().flat_map(move |level| voce.sections.part(*part).level(*level).iter()))
        .flat_map(|claim| claim.cites.iter())
        .chain(voce.faq.iter().flatten().flat_map(|item| item.cites.iter()))
        .map(|cite| FileCitato { path: cite.path.clone(), git_blob: cite.blob.clone().unwrap_or_default() })
        .collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    files.dedup();
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::explain::TEXT_MODEL;
    use crate::explain::voce::Citazione;

    fn claim(tag: &str) -> Affermazione {
        Affermazione {
            text: Testo { it: format!("Frase {tag} in italiano."), en: format!("Sentence {tag} in English.") },
            cites: vec![Citazione {
                path: "src/main.rs".into(),
                lines: "1-1".into(),
                quote: "let colors = ColorScheme::default();".into(),
                blob: Some("0".repeat(40)),
            }],
        }
    }

    fn esito(domanda: Domanda, claims: usize, none: bool) -> Esito {
        Esito {
            domanda,
            tenute: (0..claims).map(|n| claim(&format!("{}-{n}", domanda.key()))).collect(),
            scartate: Vec::new(),
            none: none.then(|| "no".into()),
            tentativi: 1,
            secondi: 1.0,
        }
    }

    fn origine() -> Origine {
        Origine {
            id: None,
            owner: "sharkdp".into(),
            repo: "hexyl".into(),
            commit: "6".repeat(40),
            tag: None,
            release: None,
            data: "2026-11-30".into(),
            modello: &TEXT_MODEL,
        }
    }

    /// Every question answered, except what `change` says.
    fn run(change: impl Fn(&Domanda) -> (usize, bool), has_design_files: bool) -> Result<Assemblata, Incompleta> {
        let esiti: Vec<Esito> = Domanda::all()
            .into_iter()
            .map(|domanda| {
                let (claims, none) = change(&domanda);
                esito(domanda, claims, none)
            })
            .collect();
        assembla(&origine(), &esiti, has_design_files)
    }

    #[test]
    fn nine_answered_questions_give_a_valid_local_entry_with_its_three_faq() {
        let done = run(|_| (1, false), true).expect("complete");
        assert_eq!(done.voce.faq.as_ref().map(Vec::len), Some(3));
        assert_eq!(done.voce.mode.as_deref(), Some("local"));
        assert!(voce::validate(&done.voce, voce::Scope::Local).is_empty());
        assert!(done.faq_senza_risposta.is_empty());
    }

    #[test]
    fn a_missing_faq_answer_leaves_the_entry_without_faq_and_says_it_is_not_complete() {
        let done = run(|domanda| (usize::from(domanda.key() != "faq.2"), false), true).expect("the six sections are there");
        assert_eq!(done.voce.faq, None, "the v2 wants all three or none");
        assert_eq!(done.faq_senza_risposta.len(), 1);
        let sheet = Scheda::nuova("0", "http://127.0.0.1:1", &[], &done);
        assert!(!sheet.complete);
        assert_eq!(sheet.faq_without_answer, done.faq_senza_risposta);
    }

    #[test]
    fn a_part_and_level_without_a_verified_claim_gives_no_entry_and_names_it() {
        let failed = run(|domanda| (usize::from(domanda.key() != "code.base"), false), true).unwrap_err();
        assert_eq!(failed.vuote, vec!["code.base".to_string()]);
    }

    #[test]
    fn no_design_system_is_declared_only_if_both_questions_say_so_and_no_file_looks_like_one() {
        let nothing = |domanda: &Domanda| if matches!(domanda.kind, Kind::Section(Part::Design, _)) { (0, true) } else { (1, false) };
        let declared = run(nothing, false).expect("design_none");
        assert!(declared.voce.design_none.is_some() && declared.voce.sections.design.base.is_empty());
        assert!(voce::validate(&declared.voce, voce::Scope::Local).is_empty());
        let with_files = run(nothing, true).unwrap_err();
        assert_eq!(
            with_files.vuote,
            vec!["design.base".to_string(), "design.advanced".to_string()],
            "a file that looks like design: the model's word is not enough"
        );
        let one_only = run(
            |domanda| {
                if domanda.key() == "design.base" {
                    (0, true)
                } else if domanda.key() == "design.advanced" {
                    (0, false)
                } else {
                    (1, false)
                }
            },
            false,
        )
        .unwrap_err();
        assert!(!one_only.vuote.is_empty());
    }

    #[test]
    fn long_names_get_a_hash_and_odd_ones_a_valid_id() {
        let long = id_per("someone", &"x".repeat(120));
        assert!(long.len() <= 80 && voce::is_id(&long), "{long}");
        assert_ne!(long, id_per("someone", &format!("{}y", "x".repeat(119))));
        for odd in [("A_b", "c...d"), ("o", ".."), ("o", "r__x")] {
            assert!(voce::is_id(&id_per(odd.0, odd.1)), "{odd:?} -> {}", id_per(odd.0, odd.1));
        }
    }
}
