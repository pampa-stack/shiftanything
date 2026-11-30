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
const LEVELS: [&str; 2] = ["base", "avanz"];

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
    /// `base` or `avanz`: who the entry suits (the same meaning as for the apps).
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
        if entry.compatible != compatible_with(&entry.kind, programs) {
            return no("E_PROGRAMMA", format!("{id}: i programmi non sono quelli della documentazione ufficiale per «{}»", entry.kind));
        }
        if entry.compatible.iter().any(|program| !program_ids.contains(program.program.as_str())) {
            return no("E_PROGRAMMA", format!("{id}: programma sconosciuto"));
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

    #[test]
    fn the_real_file_follows_every_rule_and_stays_within_the_cap() {
        let catalog = catalog().expect("ai.json");
        assert!((100..=CAP).contains(&catalog.entries.len()), "{} entries", catalog.entries.len());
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
