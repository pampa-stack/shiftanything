//! The AI section's entries (#115): repos, MCP servers and skills with over 1,000 stars and a commit in the last six
//! months. Editorial metadata only: presence here never grants an installation capability (step 2 of #114).
//!
//! `ai.json` is made by `tools/ai_catalogo.py`; the same rules are checked there and here, each with a code (`E_STELLE`, ...)
//! and the same fixture files (`tests/fixtures/ai-cattivi/`) are read by both test suites. The file is separate from
//! `curated.json` on purpose: every generator of the app catalog (features, SH*FTER, Find apps, recipes) counts its 591 cards one
//! by one.
use crate::shifter::Text;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, sync::OnceLock};

/// «Over»: exactly 1,000 stars is not enough.
pub const MIN_STARS_EXCLUSIVE: u64 = 1000;
pub const MAX_AGE_MONTHS: i32 = 6;
pub const CAP: usize = 500;
/// A card shows two lines of text (about 45 characters each): longer is cut with an ellipsis.
pub const MAX_BEGINNER: usize = 90;
/// #207: the intermediate level sits between the card text and the expert text.
pub const MAX_INTERMEDIATE: usize = 200;
pub const MAX_EXPERT: usize = 420;
const KINDS: [&str; 3] = ["repo", "mcp", "skill"];
const LEVELS: [&str; 3] = ["base", "intermedio", "avanz"];

#[derive(Debug, Deserialize, Serialize)]
pub struct Catalog {
    pub format: u32,
    pub checked_on: String,
    pub sources: Vec<String>,
    pub entries: Vec<Entry>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub author: String,
    pub repo: String,
    /// `repo`, `mcp` or `skill`.
    pub kind: String,
    pub category: String,
    /// `base`, `intermedio` or `avanz`: who the entry suits, independently of the explanation text.
    pub level: String,
    pub lists: Vec<String>,
    pub stars: Stars,
    pub last_commit: String,
    pub license: License,
    /// GPL, LGPL or AGPL.
    pub copyleft: bool,
    /// Programs whose official documentation says they support this kind of entry. Not «tested with this entry».
    pub compatible: Vec<Compatible>,
    pub text: Texts,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Stars {
    pub count: u64,
    pub date: String,
    pub source: String,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct License {
    /// `None` when the repo declares no licence: shown as «no licence declared», never as free.
    pub spdx: Option<String>,
    pub declared: bool,
}
#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub struct Compatible {
    pub program: String,
    pub feature: String,
    pub source: String,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Texts {
    pub beginner: Text,
    pub intermediate: Text,
    pub expert: Text,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Programs {
    pub verified_on: String,
    pub programs: Vec<Program>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Program {
    pub id: String,
    pub name: String,
    pub mcp: Option<String>,
    pub skill: Option<String>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Categories {
    pub categories: Vec<Category>,
}
#[derive(Debug, Deserialize, Serialize)]
pub struct Category {
    pub id: String,
    pub name: Text,
}

impl Entry {
    /// The links of an entry's card that may be opened: its repo, its stars page and the official pages of the programs it
    /// is shown as compatible with. Nothing else, in particular nothing that came from a third-party list.
    pub fn allows_link(&self, target: &str) -> bool {
        target == self.repo || target == self.stars.source || self.compatible.iter().any(|program| program.source == target)
    }
}

impl Catalog {
    pub fn entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }
}

pub fn programs() -> Result<&'static Programs, &'static str> {
    static DATA: OnceLock<Result<Programs, String>> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../ai-programmi.json")).map_err(|error| error.to_string()))
        .as_ref()
        .map_err(String::as_str)
}

pub fn categories() -> Result<&'static Categories, &'static str> {
    static DATA: OnceLock<Result<Categories, String>> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../ai-categorie.json")).map_err(|error| error.to_string()))
        .as_ref()
        .map_err(String::as_str)
}

/// The entries, after every rule has passed. A broken file is an error the caller shows, never an empty section.
pub fn catalog() -> Result<&'static Catalog, &'static str> {
    static DATA: OnceLock<Result<Catalog, String>> = OnceLock::new();
    DATA.get_or_init(|| {
        let catalog: Catalog = serde_json::from_str(include_str!("../ai.json")).map_err(|error| format!("E_FORMATO: {error}"))?;
        let apps: Vec<(String, String)> = crate::curated::apps().iter().map(|app| (app.id.clone(), app.repo.clone())).collect();
        check(&catalog, programs()?, categories()?, &apps)?;
        Ok(catalog)
    })
    .as_ref()
    .map_err(String::as_str)
}

pub fn entry(id: &str) -> Option<&'static Entry> {
    catalog().ok().and_then(|catalog| catalog.entry(id))
}

/// `ai-<owner>--<repo>` in `[a-z0-9-]`, at most 64 characters (what the nightly watcher accepts as an id).
pub fn entry_id(full_name: &str) -> String {
    let lower = full_name.to_lowercase();
    let (owner, repo) = lower.split_once('/').unwrap_or((lower.as_str(), ""));
    let base = format!("ai-{}--{}", normalize(owner), normalize(repo));
    if base.len() <= 64 {
        return base;
    }
    let digest = Sha256::digest(lower.as_bytes());
    let hash: String = digest.iter().take(4).map(|byte| format!("{byte:02x}")).collect();
    format!("{}-{hash}", base.chars().take(55).collect::<String>().trim_end_matches('-'))
}

fn normalize(part: &str) -> String {
    let mut out = String::new();
    let mut separator = false;
    for character in part.chars() {
        if character.is_ascii_alphanumeric() {
            if separator && !out.is_empty() {
                out.push('-');
            }
            separator = false;
            out.push(character);
        } else {
            separator = true;
        }
    }
    if out.is_empty() { "x".into() } else { out }
}

fn valid_id(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("ai-") else { return false };
    !rest.is_empty()
        && rest.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && rest.ends_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
        && rest.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn valid_repo(repo: &str) -> bool {
    let Some(rest) = repo.strip_prefix("https://github.com/") else { return false };
    let Some((owner, name)) = rest.split_once('/') else { return false };
    !owner.is_empty()
        && !name.is_empty()
        && owner.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        && !matches!(name, "." | "..")
        && !name.to_ascii_lowercase().ends_with(".git")
}

pub fn is_copyleft(spdx: &str) -> bool {
    let lower = spdx.to_ascii_lowercase();
    ["gpl-", "agpl-", "lgpl-"].iter().any(|prefix| lower.starts_with(prefix))
}

pub fn is_declared(spdx: Option<&str>) -> bool {
    !matches!(spdx.unwrap_or("").to_ascii_uppercase().as_str(), "" | "NOASSERTION" | "NONE" | "OTHER")
}

/// #209 exit criteria: words that always want an accent in Italian (without one, they are a mistake).
/// «e» as a conjunction is correct and cannot be banned wholesale: the stampo «e» for «è» is caught by the
/// other words in the same sentence (e.g. «puo») and by the rewrite; here only unambiguous forms.
const ACCENTI_VIETATI: [&str; 29] = [
    "puo",
    "gia",
    "perche",
    "cioe",
    "cosi",
    "piu",
    "sara",
    "avra",
    "cio",
    "pero",
    "affinche",
    "poiche",
    "giu",
    "dovra",
    "potra",
    "fara",
    "vorra",
    "sapra",
    "dara",
    "stara",
    "andra",
    "finche",
    "percio",
    "giacche",
    "oltreche",
    "qualita",
    "capacita",
    "vulnerabilita",
    "societa",
];
/// Stampo sentence describing any entry as a standalone installable tool: it betrays the kind (a guide is not installed).
const STAMPO_INSTALLABILE: [&str; 8] = [
    "si installa e si usa come strumento a parte",
    "installed and used as a tool of its own",
    "si installa o si usa come strumento a parte",
    "si collega all'assistente come server mcp",
    "si attiva come skill quando il compito lo richiede",
    "is installed or used as a tool of its own",
    "connects to the assistant as an mcp server",
    "activates as a skill when the task calls for it",
];

/// Known-good words (lowercase, one per line, sorted): the E_TRONCATO vocabulary, read from the same file as Python.
fn vocabolario() -> &'static Vec<String> {
    static DATA: OnceLock<Vec<String>> = OnceLock::new();
    DATA.get_or_init(|| include_str!("../ai-vocabolario.txt").split_whitespace().map(String::from).collect())
}

fn minuscola(c: char) -> bool {
    matches!(c, 'a'..='z' | 'à' | 'è' | 'é' | 'ì' | 'ò' | 'ù')
}

/// The first cut-off word, if any: lowercase, at least 3 letters, before «,» or end of sentence,
/// missing from the vocabulary but a prefix of one of its words. Mirrors `parola_tronca` in `tools/ai_catalogo.py`.
fn parola_tronca(testo: &str) -> Option<String> {
    let cars: Vec<char> = testo.chars().collect();
    let vocab = vocabolario();
    let mut i = 0;
    while i < cars.len() {
        if lettera(cars[i]) {
            let mut fine = i;
            while fine < cars.len() && lettera(cars[fine]) {
                fine += 1;
            }
            let termine: String = cars[i..fine].iter().collect();
            if minuscola(cars[i]) && termine.chars().count() >= 3 {
                let dopo = cars.get(fine);
                let dopo_dopo = cars.get(fine + 1);
                let posizione = match dopo {
                    None => true,
                    Some(',') => true,
                    Some('.') | Some('!') | Some('?') => dopo_dopo.is_none_or(|c| matches!(c, ' ' | '\t' | '\n')),
                    _ => false,
                };
                if posizione {
                    let bassa = termine.to_lowercase();
                    if vocab.binary_search(&bassa).is_err() {
                        let punto = vocab.partition_point(|v| v.as_str() < bassa.as_str());
                        if vocab.get(punto).is_some_and(|v| v.len() > bassa.len() && v.starts_with(&bassa)) {
                            return Some(termine);
                        }
                    }
                }
            }
            i = fine;
        } else {
            i += 1;
        }
    }
    None
}

/// The sentences of a text: split on . ! ? followed by whitespace or end. A dot inside «AGPL-3.0» does not split.
fn frasi(testo: &str) -> Vec<String> {
    let chars: Vec<char> = testo.chars().collect();
    let mut out = Vec::new();
    let mut corrente = String::new();
    for indice in 0..chars.len() {
        let carattere = chars[indice];
        corrente.push(carattere);
        if matches!(carattere, '.' | '!' | '?') && chars.get(indice + 1).is_none_or(|c| c.is_whitespace()) {
            let pezzo = corrente.trim().trim_end_matches(['.', '!', '?']).trim().to_string();
            if !pezzo.is_empty() {
                out.push(pezzo);
            }
            corrente.clear();
        }
    }
    let pezzo = corrente.trim().trim_end_matches(['.', '!', '?']).trim().to_string();
    if !pezzo.is_empty() {
        out.push(pezzo);
    }
    out
}

fn frase_normale(testo: &str) -> String {
    testo.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// SPDX ids treated as data words by the skeleton detector, like `LICENZE_SPDX` in `tools/ai_catalogo.py`.
const LICENZE_SPDX: [&str; 19] = [
    "mit",
    "apache-2.0",
    "gpl-2.0",
    "gpl-3.0",
    "agpl-3.0",
    "lgpl-2.1",
    "lgpl-3.0",
    "bsd-3-clause",
    "bsd-2-clause",
    "cc-by-sa-4.0",
    "cc-by-4.0",
    "cc0-1.0",
    "mpl-2.0",
    "epl-2.0",
    "epl-1.0",
    "unlicense",
    "isc",
    "zlib",
    "artistic-2.0",
];
const PAROLE_MINIME_OSSATURA: usize = 4;

/// The sentence without the entry name and without data words (licences, numbers): two templates with
/// different data collapse here. Mirrors `ossatura` in `tools/ai_catalogo.py`.
fn ossatura(frase: &str, nome: &str) -> String {
    let mut testo = frase.to_lowercase();
    let basso = nome.to_lowercase();
    if !basso.is_empty() {
        testo = testo.replace(&basso, " ");
        testo = testo.replace(&basso.replace(['-', '_'], " "), " ");
    }
    let tenute: Vec<&str> = testo
        .split_whitespace()
        .filter_map(|parola| {
            let pulita = parola.trim_matches(['.', ',', ';', ':', '!', '?', '(', ')', '[', ']', '«', '»', '"', '\'', '’', '`']);
            if pulita.is_empty() || LICENZE_SPDX.contains(&pulita) || pulita.chars().next().is_some_and(|c| c.is_numeric()) {
                None
            } else {
                Some(pulita)
            }
        })
        .collect();
    if tenute.len() < PAROLE_MINIME_OSSATURA { String::new() } else { tenute.join(" ") }
}

/// Words opening sentences in our texts (systematic defect 2026-12-01, verified with no false positives):
/// lowercase/digit + space + one of these without a period before means two glued sentences.
/// Mirrors `APERTURE` in `tools/ai_catalogo.py`.
const APERTURE: [&str; 237] = [
    "Above",
    "Across",
    "After",
    "Against",
    "Agents",
    "Aggiorna",
    "Ai",
    "Aiuta",
    "Al",
    "Along",
    "Although",
    "Altra",
    "Altre",
    "Altri",
    "Altro",
    "Among",
    "Amongst",
    "Anche",
    "Around",
    "Attiva",
    "Automatizza",
    "Bastano",
    "Because",
    "Before",
    "Behind",
    "Below",
    "Between",
    "Beyond",
    "Blocca",
    "Built",
    "Cataloga",
    "Cattura",
    "Cerca",
    "Chains",
    "Che",
    "Chi",
    "Col",
    "Collega",
    "Compone",
    "Condivide",
    "Confronta",
    "Contro",
    "Controlla",
    "Converte",
    "Coordina",
    "Copre",
    "Coprono",
    "Costruisce",
    "Così",
    "Crea",
    "Cresce",
    "Cui",
    "Dal",
    "Decompila",
    "Definisce",
    "Dei",
    "Del",
    "Delega",
    "Della",
    "Dentro",
    "Dialogue",
    "Disegna",
    "Dispone",
    "Dopo",
    "Dove",
    "Dunque",
    "Durante",
    "Dà",
    "Each",
    "Elabora",
    "Elenca",
    "Esegue",
    "Espone",
    "Estrae",
    "Every",
    "Everything",
    "Evidenzia",
    "Except",
    "Fino",
    "Funziona",
    "Genera",
    "Gestisce",
    "Gira",
    "Gli",
    "Graphs",
    "Guarda",
    "Guida",
    "He",
    "I",
    "Il",
    "Impacchetta",
    "Impara",
    "Include",
    "Indicizza",
    "Infatti",
    "Ingerisce",
    "Inoltre",
    "Insegna",
    "Instead",
    "Interroga",
    "Isola",
    "It",
    "Its",
    "La",
    "Lavora",
    "Le",
    "Legge",
    "Lessons",
    "Lo",
    "Mai",
    "Mappa",
    "Meant",
    "Memorizza",
    "Memory",
    "Mentre",
    "Messaggia",
    "Modella",
    "Modifica",
    "Monta",
    "Mostra",
    "Multi",
    "Multiple",
    "Muove",
    "Naviga",
    "Ne",
    "Nel",
    "Offre",
    "Ogni",
    "Oltre",
    "Opinionated",
    "Ora",
    "Orchestra",
    "Orchestration",
    "Orchestrazione",
    "Ordina",
    "Osserva",
    "Ottimizza",
    "Parla",
    "Pensato",
    "Per",
    "Però",
    "Pianifica",
    "Pilota",
    "Plus",
    "Poi",
    "Porta",
    "Prima",
    "Procede",
    "Produce",
    "Programma",
    "Proof",
    "Quale",
    "Quali",
    "Quality",
    "Qualora",
    "Quando",
    "Quanto",
    "Qui",
    "Quindi",
    "Raccoglie",
    "Raggiunge",
    "Ragiona",
    "Real",
    "Recipes",
    "Recupera",
    "Registra",
    "Regola",
    "Revisiona",
    "Richiede",
    "Riconosce",
    "Rimodella",
    "Risponde",
    "Riutilizza",
    "Roles",
    "Scansiona",
    "Sceglie",
    "Schedula",
    "Scritto",
    "Sebbene",
    "Segue",
    "Sempre",
    "Senza",
    "Serve",
    "She",
    "Si",
    "Since",
    "Sites",
    "Solo",
    "Sopra",
    "Sotto",
    "Spiega",
    "Subagents",
    "Sul",
    "Supporta",
    "Taglia",
    "Tale",
    "Tali",
    "That",
    "The",
    "Them",
    "There",
    "These",
    "They",
    "This",
    "Those",
    "Though",
    "Through",
    "Toward",
    "Towards",
    "Trova",
    "Tuttavia",
    "Tutto",
    "Una",
    "Under",
    "Unless",
    "Uno",
    "Until",
    "Upon",
    "Usa",
    "Useful",
    "Utile",
    "Valore",
    "Valuta",
    "Vede",
    "Verso",
    "Vincola",
    "Virtualizza",
    "We",
    "Weights",
    "While",
    "Whilst",
    "Within",
    "Without",
    "Worth",
    "Written",
    "You",
    "È",
];

fn minuscola_o_cifra(c: char) -> bool {
    matches!(c, 'a'..='z' | 'à' | 'è' | 'é' | 'ì' | 'ò' | 'ù' | '0'..='9')
}

fn maiuscola(c: char) -> bool {
    matches!(c, 'A'..='Z' | 'À' | 'È' | 'É' | 'Ì' | 'Ò' | 'Ù')
}

fn parola_char(c: char) -> bool {
    minuscola_o_cifra(c) || maiuscola(c) || c == '\'' || c == '-'
}

fn parola_sguardia(c: char) -> bool {
    minuscola_o_cifra(c) || maiuscola(c)
}

fn lettera(c: char) -> bool {
    matches!(c, 'a'..='z' | 'à' | 'è' | 'é' | 'ì' | 'ò' | 'ù' | 'A'..='Z' | 'À' | 'È' | 'É' | 'Ì' | 'Ò' | 'Ù')
}

/// The first «lowercase word + sentence opener» pair without a period between, if any.
/// Same match as `PUNTO` in `tools/ai_catalogo.py`: every candidate start (a lowercase/digit char
/// not preceded by a word-guard char, like the lookbehind) extends over word chars to a space and an
/// uppercase word, so «Rust-based It» matches at «based» on both sides.
fn punto_mancante(testo: &str) -> Option<String> {
    let cars: Vec<char> = testo.chars().collect();
    let mut s = 0;
    while s < cars.len() {
        if minuscola_o_cifra(cars[s]) && (s == 0 || !parola_sguardia(cars[s - 1])) {
            let mut j = s;
            while j < cars.len() && parola_char(cars[j]) {
                j += 1;
            }
            if j < cars.len() && cars[j] == ' ' && j + 1 < cars.len() && maiuscola(cars[j + 1]) {
                let mut fine = j + 1;
                while fine < cars.len() && lettera(cars[fine]) {
                    fine += 1;
                }
                let destra: String = cars[j + 1..fine].iter().collect();
                let alfabetiche: Vec<char> = destra.chars().filter(|c| c.is_alphabetic()).collect();
                let acronimo = destra.chars().count() > 1 && !alfabetiche.is_empty() && alfabetiche.iter().all(|c| c.is_uppercase());
                if !acronimo && APERTURE.contains(&destra.as_str()) {
                    let sinistra: String = cars[s..j].iter().collect();
                    let coppia = format!("{sinistra} {destra}");
                    return Some(coppia.chars().take(60).collect());
                }
            }
        }
        s += 1;
    }
    None
}

fn parole_it(testo: &str) -> Vec<String> {
    testo.to_lowercase().split(|c: char| !c.is_alphabetic()).filter(|p| !p.is_empty()).map(String::from).collect()
}

/// Programs that document support for this kind of entry, in the order of `ai-programmi.json`.
pub fn compatible_with(kind: &str, programs: &Programs) -> Vec<Compatible> {
    let feature = match kind {
        "mcp" => "mcp",
        "skill" => "skill",
        _ => return Vec::new(),
    };
    programs
        .programs
        .iter()
        .filter_map(|program| {
            let source = if feature == "mcp" { program.mcp.as_ref() } else { program.skill.as_ref() }?;
            Some(Compatible { program: program.id.clone(), feature: feature.into(), source: source.clone() })
        })
        .collect()
}

fn civil(date: &str) -> Option<jiff::civil::Date> {
    if date.len() != 10 { None } else { date.parse().ok() }
}

/// Every rule of `ai.json`, in the order the Python script checks them. The error starts with the rule's code.
pub fn check(catalog: &Catalog, programs: &Programs, categories: &Categories, apps: &[(String, String)]) -> Result<usize, String> {
    let no = |code: &str, detail: String| Err(format!("{code}: {detail}"));
    if catalog.format != 1 {
        return no("E_FORMATO", "format deve essere 1".into());
    }
    let Some(today) = civil(&catalog.checked_on) else {
        return no("E_DATA", "checked_on non è una data AAAA-MM-GG".into());
    };
    if catalog.entries.len() > CAP {
        return no("E_TETTO", format!("{} voci, al massimo {CAP}", catalog.entries.len()));
    }
    let earliest = today.checked_sub(jiff::Span::new().months(MAX_AGE_MONTHS)).map_err(|error| format!("E_DATA: {error}"))?;
    let app_ids: BTreeSet<&str> = apps.iter().map(|(id, _)| id.as_str()).collect();
    let app_repos: BTreeSet<String> = apps.iter().map(|(_, repo)| repo.trim_end_matches('/').to_lowercase()).collect();
    let category_ids: BTreeSet<&str> = categories.categories.iter().map(|category| category.id.as_str()).collect();
    let program_ids: BTreeSet<&str> = programs.programs.iter().map(|program| program.id.as_str()).collect();
    let (mut seen, mut seen_repos) = (BTreeSet::new(), BTreeSet::new());
    for entry in &catalog.entries {
        let id = entry.id.as_str();
        if !valid_id(id) || id.len() > 64 {
            return no("E_ID", format!("{id}: formato non valido"));
        }
        if !seen.insert(id) {
            return no("E_ID_DOPPIO", id.into());
        }
        if app_ids.contains(id) {
            return no("E_ID_APP", format!("{id} esiste già tra le app"));
        }
        if !valid_repo(&entry.repo) {
            return no("E_REPO", format!("{id}: indirizzo non valido"));
        }
        if !seen_repos.insert(entry.repo.to_lowercase()) {
            return no("E_REPO_DOPPIO", entry.repo.clone());
        }
        if entry_id(entry.repo.trim_start_matches("https://github.com/")) != id {
            return no("E_ID_REPO", format!("{id}: non corrisponde al repo"));
        }
        if app_repos.contains(&entry.repo.to_lowercase()) {
            return no("E_REPO_APP", format!("{id}: il repo è già una app del catalogo"));
        }
        if !KINDS.contains(&entry.kind.as_str()) {
            return no("E_TIPO", id.into());
        }
        if !LEVELS.contains(&entry.level.as_str()) {
            return no("E_LIVELLO", id.into());
        }
        if !category_ids.contains(entry.category.as_str()) {
            return no("E_CATEGORIA", id.into());
        }
        if entry.stars.count <= MIN_STARS_EXCLUSIVE {
            return no("E_STELLE", format!("{id}: {} stelle, ne servono oltre {MIN_STARS_EXCLUSIVE}", entry.stars.count));
        }
        let Some(commit) = civil(&entry.last_commit) else {
            return no("E_COMMIT", format!("{id}: data dell'ultimo commit non valida"));
        };
        if commit > today {
            return no("E_COMMIT", format!("{id}: ultimo commit dopo {today}"));
        }
        if commit < earliest {
            return no("E_COMMIT_VECCHIO", format!("{id}: ultimo commit {commit}, oltre {MAX_AGE_MONTHS} mesi prima di {today}"));
        }
        let spdx = entry.license.spdx.as_deref();
        if entry.license.declared != is_declared(spdx) {
            return no("E_LICENZA", format!("{id}: «declared» non corrisponde a {spdx:?}"));
        }
        if entry.copyleft != spdx.is_some_and(is_copyleft) {
            return no("E_COPYLEFT", format!("{id}: copyleft non segnalato giusto per {spdx:?}"));
        }
        for (level, text, max) in [
            ("beginner", &entry.text.beginner, MAX_BEGINNER),
            ("intermediate", &entry.text.intermediate, MAX_INTERMEDIATE),
            ("expert", &entry.text.expert, MAX_EXPERT),
        ] {
            for (language, value) in [("it", &text.it), ("en", &text.en)] {
                if value.trim().is_empty() || value.chars().count() > max {
                    return no("E_TESTO", format!("{id}: testo {level}/{language} mancante, vuoto o oltre {max} caratteri"));
                }
            }
        }
        for (language, intermediate, beginner, expert) in [
            ("it", &entry.text.intermediate.it, &entry.text.beginner.it, &entry.text.expert.it),
            ("en", &entry.text.intermediate.en, &entry.text.beginner.en, &entry.text.expert.en),
        ] {
            if intermediate.trim() == beginner.trim() || intermediate.trim() == expert.trim() {
                return no("E_INTERMEDIO_COPIA", format!("{id}: intermediate/{language} uguale a beginner o expert"));
            }
        }
        // #209 exit criteria: our own texts, not templates.
        let nome_basso = entry.name.to_lowercase();
        for (lingua, value) in [("it", &entry.text.beginner.it), ("en", &entry.text.beginner.en)] {
            if !nome_basso.is_empty() && value.to_lowercase().trim_start().starts_with(&format!("{nome_basso}:")) {
                return no("E_BEGINNER_STAMPO", format!("{id}: beginner/{lingua} nella forma «nome: categoria»"));
            }
        }
        for (livello, text) in [("beginner", &entry.text.beginner), ("intermediate", &entry.text.intermediate), ("expert", &entry.text.expert)] {
            let parole = parole_it(&text.it);
            let mut senza_acc: Vec<&str> = ACCENTI_VIETATI.iter().copied().filter(|v| parole.iter().any(|p| p == v)).collect();
            senza_acc.sort_unstable();
            if !senza_acc.is_empty() {
                return no("E_ACCENTI", format!("{id}: {livello}/it parole senza accento: {}", senza_acc.join(", ")));
            }
        }
        if entry.copyleft || !entry.license.declared {
            for (lingua, value) in [("it", &entry.text.expert.it), ("en", &entry.text.expert.en)] {
                if frasi(value).len() != 1 {
                    return no("E_ESPERTO_FRASI", format!("{id}: expert/{lingua} dev'essere una frase sola (copyleft o licenza assente)"));
                }
            }
        }
        let tutto = format!(
            "{} {} {} {} {} {}",
            entry.text.beginner.it,
            entry.text.beginner.en,
            entry.text.intermediate.it,
            entry.text.intermediate.en,
            entry.text.expert.it,
            entry.text.expert.en
        )
        .to_lowercase();
        if STAMPO_INSTALLABILE.iter().any(|stampo| tutto.contains(stampo)) {
            return no("E_KIND_TESTO", format!("{id}: testo stampo che descrive la voce come strumento installabile a parte"));
        }
        for (livello, text) in [("beginner", &entry.text.beginner), ("intermediate", &entry.text.intermediate), ("expert", &entry.text.expert)] {
            for (lingua, value) in [("it", &text.it), ("en", &text.en)] {
                if let Some(mancante) = punto_mancante(value) {
                    return no("E_PUNTO", format!("{id}: {livello}/{lingua} senza punto prima di «{mancante}»"));
                }
                if let Some(tronca) = parola_tronca(value) {
                    return no(
                        "E_TRONCATO",
                        format!("{id}: {livello}/{lingua} parola tronca «{tronca}» (se è legittima, rigenera ai-vocabolario.txt)"),
                    );
                }
            }
        }
        if entry.compatible != compatible_with(&entry.kind, programs) {
            return no("E_PROGRAMMA", format!("{id}: i programmi non sono quelli della documentazione ufficiale per «{}»", entry.kind));
        }
        if entry.compatible.iter().any(|program| !program_ids.contains(program.program.as_str())) {
            return no("E_PROGRAMMA", format!("{id}: programma sconosciuto"));
        }
    }
    // No sentence (or whole text) identical across more than 3 entries: the licence uses a formula with the name, so it varies.
    let mut ripetute: std::collections::BTreeMap<(&str, &str, String), BTreeSet<&str>> = std::collections::BTreeMap::new();
    for entry in &catalog.entries {
        for (livello, text) in [("beginner", &entry.text.beginner), ("intermediate", &entry.text.intermediate), ("expert", &entry.text.expert)] {
            for (lingua, value) in [("it", &text.it), ("en", &text.en)] {
                let mut chiavi = vec![frase_normale(value)];
                chiavi.extend(frasi(value).iter().map(|frase| frase_normale(frase)));
                for chiave in chiavi {
                    ripetute.entry((livello, lingua, chiave)).or_default().insert(entry.id.as_str());
                }
            }
        }
    }
    for ((livello, lingua, chiave), ids) in &ripetute {
        if ids.len() > 3 {
            let breve: String = chiave.chars().take(50).collect();
            return no("E_FRASE_DOPPIA", format!("{livello}/{lingua}: «{breve}» ripetuta su {} voci (al massimo 3)", ids.len()));
        }
    }
    // Same skeleton (no name, no data words) on more than 3 entries: the template with changed data.
    let mut ossature: std::collections::BTreeMap<(&str, &str, String), BTreeSet<&str>> = std::collections::BTreeMap::new();
    for entry in &catalog.entries {
        for (livello, text) in [("beginner", &entry.text.beginner), ("intermediate", &entry.text.intermediate), ("expert", &entry.text.expert)] {
            for (lingua, value) in [("it", &text.it), ("en", &text.en)] {
                for frase in frasi(value) {
                    let chiave = ossatura(&frase, &entry.name);
                    if !chiave.is_empty() {
                        ossature.entry((livello, lingua, chiave)).or_default().insert(entry.id.as_str());
                    }
                }
            }
        }
    }
    for ((livello, lingua, chiave), ids) in &ossature {
        if ids.len() > 3 {
            let breve: String = chiave.chars().take(60).collect();
            return no("E_OSSATURA", format!("{livello}/{lingua}: ossatura «{breve}» su {} voci (al massimo 3)", ids.len()));
        }
    }
    Ok(catalog.entries.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixtures() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ai-cattivi")
    }

    fn apps() -> Vec<(String, String)> {
        vec![("handy".into(), "https://github.com/cjpais/Handy".into()), ("photocraft".into(), "https://github.com/storytold/photocraft".into())]
    }

    fn run(file: &str) -> Result<usize, String> {
        let text = std::fs::read_to_string(fixtures().join(file)).map_err(|error| error.to_string())?;
        let catalog: Catalog = serde_json::from_str(&text).map_err(|error| format!("E_FORMATO: {error}"))?;
        check(&catalog, programs()?, categories()?, &apps())
    }

    #[test]
    fn a_repo_address_needs_a_real_repo_name() {
        assert!(valid_repo("https://github.com/example-org/server.js"));
        for bad in [
            "https://github.com/example-org/..",
            "https://github.com/example-org/.",
            "https://github.com/example-org/x.git",
            "https://github.com/example-org/X.GIT",
            "http://github.com/a/b",
        ] {
            assert!(!valid_repo(bad), "{bad}");
        }
    }

    #[test]
    fn the_valid_fixture_passes() {
        assert_eq!(run("valido.json"), Ok(3));
    }

    /// The Python tests read the same folder: each bad file must be refused by both, with the code in its name.
    #[test]
    fn every_bad_fixture_is_refused_with_its_own_rule() {
        let mut seen = 0;
        for file in std::fs::read_dir(fixtures()).unwrap() {
            let name = file.unwrap().file_name().into_string().unwrap();
            if name == "valido.json" {
                continue;
            }
            let code = name.strip_suffix(".json").unwrap();
            let error = run(&name).unwrap_err();
            assert!(error.starts_with(&format!("{code}:")), "{name}: {error}");
            seen += 1;
        }
        assert!(seen >= 15, "only {seen} bad files: the folder is not the one the Python script writes");
    }

    fn valido_value() -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(fixtures().join("valido.json")).unwrap()).unwrap()
    }

    fn check_value(value: &serde_json::Value) -> Result<usize, String> {
        let catalog: Catalog = serde_json::from_value(value.clone()).unwrap();
        check(&catalog, programs().unwrap(), categories().unwrap(), &apps())
    }

    #[test]
    fn intermediate_is_required_in_both_languages_by_the_schema() {
        for language in ["it", "en"] {
            let mut value = valido_value();
            value["entries"][0]["text"]["intermediate"].as_object_mut().unwrap().remove(language);
            assert!(serde_json::from_value::<Catalog>(value).is_err());
        }
        let mut value = valido_value();
        value["entries"][0]["text"].as_object_mut().unwrap().remove("intermediate");
        assert!(serde_json::from_value::<Catalog>(value).is_err());
    }

    #[test]
    fn intermediate_cannot_copy_either_neighbour_in_either_language() {
        for language in ["it", "en"] {
            for other in ["beginner", "expert"] {
                let mut value = valido_value();
                let copy = value["entries"][0]["text"][other][language].as_str().unwrap();
                value["entries"][0]["text"]["intermediate"][language] = format!(" {copy} ").into();
                assert!(check_value(&value).unwrap_err().starts_with("E_INTERMEDIO_COPIA:"));
            }
        }
    }

    #[test]
    fn the_entry_level_can_be_intermediate_independently_of_its_text() {
        let mut value = valido_value();
        value["entries"][0]["level"] = "intermedio".into();
        assert_eq!(check_value(&value), Ok(3));
    }

    #[test]
    fn intermediate_over_the_max_is_refused() {
        let mut value = valido_value();
        value["entries"][0]["text"]["intermediate"]["it"] = serde_json::Value::String("a".repeat(MAX_INTERMEDIATE + 1));
        assert!(check_value(&value).unwrap_err().starts_with("E_TESTO:"));
    }

    #[test]
    fn copyleft_or_undeclared_expert_must_be_one_sentence() {
        let mut value = valido_value();
        value["entries"][1]["text"]["expert"]["en"] = "One sentence. And a second one.".into();
        assert!(check_value(&value).unwrap_err().starts_with("E_ESPERTO_FRASI:"));
    }

    #[test]
    fn a_sentence_on_more_than_three_entries_is_refused() {
        let mut value = valido_value();
        let mut quarto = value["entries"][0].clone();
        quarto["id"] = "ai-example-org--quattro".into();
        quarto["repo"] = "https://github.com/example-org/quattro".into();
        quarto["name"] = "quattro".into();
        value["entries"].as_array_mut().unwrap().push(quarto);
        assert!(check_value(&value).unwrap_err().starts_with("E_FRASE_DOPPIA:"));
    }

    #[test]
    fn a_skeleton_with_changed_name_on_more_than_three_entries_is_refused() {
        let value = valido_value();
        let nomi = ["server-uno", "skill-due", "repo-tre", "quattro"];
        let parole = ["alfa", "beta", "gamma", "delta"];
        let mut voci = value["entries"].as_array().unwrap().clone();
        let mut quarto = voci[0].clone();
        quarto["id"] = "ai-example-org--quattro".into();
        quarto["repo"] = "https://github.com/example-org/quattro".into();
        quarto["name"] = "quattro".into();
        voci.push(quarto);
        for (indice, voce) in voci.iter_mut().enumerate() {
            voce["text"]["beginner"]["it"] = format!("Testo introduttivo {} per esempi.", parole[indice]).into();
            voce["text"]["beginner"]["en"] = format!("Introductory text {} for examples.", parole[indice]).into();
            voce["text"]["intermediate"]["it"] = format!("Testo medio {} per esempi.", parole[indice]).into();
            voce["text"]["intermediate"]["en"] = format!("Middle text {} for examples.", parole[indice]).into();
            voce["text"]["expert"]["it"] = format!("{} legge gli esempi ogni giorno.", nomi[indice]).into();
            voce["text"]["expert"]["en"] = format!("{} reads the examples every {}.", nomi[indice], parole[indice]).into();
        }
        let mut value = value;
        value["entries"] = voci.into();
        assert!(check_value(&value).unwrap_err().starts_with("E_OSSATURA:"));
    }

    #[test]
    fn a_missing_period_between_sentences_is_refused() {
        let mut value = valido_value();
        value["entries"][0]["text"]["expert"]["it"] = "Collega l'assistente ai tuoi esempi Si aggiorna ogni giorno.".into();
        assert!(check_value(&value).unwrap_err().starts_with("E_PUNTO:"));
    }

    #[test]
    fn punto_mancante_matches_python_edge_cases() {
        for testo in ["Collega l'assistente It runs.", "v2.0 It runs", "città È bella", "dall'AI It runs", "Rust-based It runs"] {
            assert!(punto_mancante(testo).is_some(), "{testo}");
        }
        for testo in ["Usa Python e Rust.", "usa Python e Rust", "Test 123 MCP ok", "C/C++ code", "end. It runs"] {
            assert!(punto_mancante(testo).is_none(), "{testo}");
        }
    }

    #[test]
    fn a_text_cut_before_the_tail_is_refused() {
        let mut value = valido_value();
        value["entries"][0]["text"]["intermediate"]["it"] = "Cambia solo l'aspetto del termin, e si avvia da solo.".into();
        assert!(check_value(&value).unwrap_err().starts_with("E_TRONCATO:"));
    }

    #[test]
    fn parola_tronca_matches_python_edge_cases() {
        for (testo, tronca) in [("del termin.", "termin"), ("testo agli assi, e si usa", "assi"), ("codice semant, e si installa", "semant")] {
            assert_eq!(parola_tronca(testo).as_deref(), Some(tronca), "{testo}");
        }
        for testo in ["lavoro fatto, e si integra con Slack.", "Usa Python e Rust.", "Cambia solo l'aspetto del terminale, e si avvia da solo."] {
            assert!(parola_tronca(testo).is_none(), "{testo}");
        }
    }

    #[test]
    fn template_tails_belong_to_kind_testo() {
        for coda in [
            "lavoro fatto, e si installa o si usa come strumento a parte.",
            "lavoro fatto, e si collega all'assistente come server MCP dopo una breve configurazione.",
            "lavoro fatto, e si attiva come skill quando il compito lo richiede.",
            "done work, and it is installed or used as a tool of its own.",
            "done work, and it connects to the assistant as an MCP server after a short setup.",
            "done work, and it activates as a skill when the task calls for it.",
        ] {
            let mut value = valido_value();
            let lingua = if coda.starts_with("lavoro") { "it" } else { "en" };
            value["entries"][0]["text"]["intermediate"][lingua] = coda.into();
            assert!(check_value(&value).unwrap_err().starts_with("E_KIND_TESTO:"), "{coda}");
        }
    }

    #[test]
    fn the_real_file_follows_every_rule_and_stays_within_the_cap() {
        let catalog = catalog().expect("ai.json");
        assert!((100..=CAP).contains(&catalog.entries.len()), "{} entries", catalog.entries.len());
    }

    #[test]
    fn exclusion_reasons_have_accents() {
        let text = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ai-testi.json")).unwrap();
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        for (repo, motivo) in json["esclusi"].as_object().unwrap() {
            let parole = parole_it(motivo.as_str().unwrap());
            let male: Vec<&&str> = ACCENTI_VIETATI.iter().filter(|v| parole.iter().any(|p| p.as_str() == **v)).collect();
            assert!(male.is_empty(), "{repo}: {male:?}");
        }
    }

    #[test]
    fn no_ai_id_or_repo_belongs_to_an_app() {
        let apps = crate::curated::apps();
        for entry in &catalog().unwrap().entries {
            assert!(apps.iter().all(|app| app.id != entry.id && !app.repo.eq_ignore_ascii_case(&entry.repo)), "{}", entry.id);
        }
    }

    #[test]
    fn ids_are_stable_short_and_do_not_collide() {
        assert_eq!(entry_id("Owner/Repo.Name_x"), "ai-owner--repo-name-x");
        assert_ne!(entry_id("a-b/c"), entry_id("a/b-c"));
        let long = entry_id(&format!("{}/{}", "a".repeat(39), "b".repeat(100)));
        assert!(long.len() <= 64 && valid_id(&long));
        assert_ne!(entry_id(&format!("o/{}1", "x".repeat(90))), entry_id(&format!("o/{}2", "x".repeat(90))));
    }

    #[test]
    fn copyleft_is_gpl_lgpl_and_agpl_only() {
        for spdx in ["GPL-3.0", "AGPL-3.0", "LGPL-2.1", "GPL-3.0-or-later", "agpl-3.0"] {
            assert!(is_copyleft(spdx), "{spdx}");
        }
        for spdx in ["MIT", "Apache-2.0", "MPL-2.0", "NOASSERTION", "CC-BY-SA-4.0"] {
            assert!(!is_copyleft(spdx), "{spdx}");
        }
        assert!(!is_declared(None) && !is_declared(Some("NOASSERTION")) && is_declared(Some("MIT")));
    }

    #[test]
    fn six_months_before_the_end_of_a_month_does_not_overflow() {
        let date = |text: &str| civil(text).unwrap().checked_sub(jiff::Span::new().months(MAX_AGE_MONTHS)).unwrap().to_string();
        assert_eq!(date("2026-11-29"), "2026-05-29");
        assert_eq!(date("2026-08-31"), "2026-02-28");
        assert_eq!(date("2026-01-15"), "2025-07-15");
    }

    #[test]
    fn a_card_opens_only_its_own_links() {
        let entry = &catalog().unwrap().entries[0];
        assert!(entry.allows_link(&entry.repo) && entry.allows_link(&entry.stars.source));
        assert!(!entry.allows_link("https://example.org/") && !entry.allows_link(&format!("{}/releases/download/v0/x.dmg", entry.repo)));
        for program in &entry.compatible {
            assert!(entry.allows_link(&program.source));
        }
    }

    #[test]
    fn more_than_the_cap_is_refused() {
        let catalog = catalog().unwrap();
        let template = &catalog.entries[0];
        let mut many = Catalog { format: 1, checked_on: catalog.checked_on.clone(), sources: vec![], entries: vec![] };
        for index in 0..=CAP {
            let repo = format!("https://github.com/org/r{index:03}");
            many.entries.push(Entry {
                id: entry_id(&format!("org/r{index:03}")),
                name: "x".into(),
                author: "org".into(),
                repo,
                kind: template.kind.clone(),
                category: template.category.clone(),
                level: template.level.clone(),
                lists: vec![],
                stars: Stars { count: 5000, date: template.stars.date.clone(), source: String::new() },
                last_commit: template.last_commit.clone(),
                license: License { spdx: Some("MIT".into()), declared: true },
                copyleft: false,
                compatible: template
                    .compatible
                    .iter()
                    .map(|c| Compatible { program: c.program.clone(), feature: c.feature.clone(), source: c.source.clone() })
                    .collect(),
                text: Texts {
                    beginner: Text { it: "a".into(), en: "a".into() },
                    intermediate: Text { it: "a".into(), en: "a".into() },
                    expert: Text { it: "a".into(), en: "a".into() },
                },
            });
        }
        let error = check(&many, programs().unwrap(), categories().unwrap(), &[]).unwrap_err();
        assert!(error.starts_with("E_TETTO:"), "{error}");
    }

    #[test]
    fn an_id_equal_to_an_app_is_refused() {
        let catalog = catalog().unwrap();
        let first = &catalog.entries[0];
        let error = check(catalog, programs().unwrap(), categories().unwrap(), &[(first.id.clone(), "https://github.com/x/y".into())]).unwrap_err();
        assert!(error.starts_with("E_ID_APP:"), "{error}");
    }

    #[test]
    fn programs_match_the_mcp_clients_the_app_already_documents() {
        // `apps/shiftanything-tauri-proof/src/main.rs` lists five clients with their official MCP pages: all five are here.
        let pages: BTreeSet<&str> = programs().unwrap().programs.iter().filter_map(|program| program.mcp.as_deref()).collect();
        for page in [
            "https://developers.openai.com/codex/mcp",
            "https://code.claude.com/docs/en/mcp",
            "https://cursor.com/docs/mcp",
            "https://code.visualstudio.com/docs/agent-customization/mcp-servers",
            "https://opencode.ai/docs/mcp-servers/",
        ] {
            assert!(pages.contains(page), "{page}");
        }
    }
}
