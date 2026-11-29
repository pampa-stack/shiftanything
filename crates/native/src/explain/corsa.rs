//! One run: detect Ollama, check the source, start the engine, index, ask the nine questions, build the
//! entry, save it. Every step reports progress, and a cancel stops the engine so a blocked read ends.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use artcraft_launcher_core::explain::TEXT_MODEL;
use artcraft_launcher_core::explain::assembla::{self, Assemblata, Esito, Incompleta, Origine, Scartata, Scheda, assembla, design_like};
use artcraft_launcher_core::explain::citazioni::{Contesto, Sorgente};
use artcraft_launcher_core::explain::domande::{Domanda, Kind};
use artcraft_launcher_core::explain::risposta;
use artcraft_launcher_core::explain::voce::{self, MAX_CLAIMS, Part};

use super::motore::{Engine, EngineError, EngineLaunch};
use super::ollama::{self, OllamaError};
use super::salva::{RunLock, Salvata, salva};
use super::sorgente::Albero;

/// What to explain and how.
pub struct Request<'a> {
    pub launch: &'a EngineLaunch,
    /// The version of the engine package, for the sheet.
    pub engine_version: &'a str,
    /// The catalog id, when the repository is a catalog card.
    pub id: Option<String>,
    pub owner: &'a str,
    pub repo: &'a str,
    pub commit: &'a str,
    pub tag: Option<String>,
    pub release: Option<String>,
    /// The extracted source at `commit`, a folder named [`source_folder_name`].
    pub source_dir: &'a Path,
    /// Tries per question when the first gives nothing (at least 1).
    pub attempts: u32,
    pub index_timeout: Duration,
    pub ask_timeout: Duration,
}

/// How far a run is, for the interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Progress {
    CheckingOllama,
    CheckingSource,
    StartingEngine,
    CheckingGuard,
    Indexing,
    Asking { index: usize, total: usize, key: String, attempt: u32 },
    Saving,
}

#[derive(Debug)]
pub enum Error {
    Request(String),
    Busy,
    Ollama(OllamaError),
    OllamaModels(Vec<String>),
    Source(String),
    Engine(EngineError),
    /// Questions that produced nothing verifiable; nothing was saved. The outcomes say why.
    Incomplete {
        why: Incompleta,
        esiti: Vec<Esito>,
    },
    Save(String),
    Cancelled,
}

impl std::fmt::Display for Error {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Request(why) | Error::Source(why) | Error::Save(why) => write!(out, "{why}"),
            Error::Busy => write!(out, "another explanation is running"),
            Error::Ollama(why) => write!(out, "{why}"),
            Error::OllamaModels(problems) => write!(out, "{}", problems.join("; ")),
            Error::Engine(why) => write!(out, "{why}"),
            Error::Incomplete { why, .. } => write!(out, "no explanation was saved: {why}"),
            Error::Cancelled => write!(out, "cancelled"),
        }
    }
}

impl std::error::Error for Error {}

impl From<EngineError> for Error {
    fn from(why: EngineError) -> Self {
        if why == EngineError::Cancelled { Error::Cancelled } else { Error::Engine(why) }
    }
}

#[derive(Debug)]
pub struct Report {
    pub saved: Salvata,
    pub assemblata: Assemblata,
    pub scheda: Scheda,
    pub esiti: Vec<Esito>,
}

impl Report {
    /// False when a frequently asked question has no verified answer: the entry is valid and has no
    /// `faq`; it must not be presented as the whole explanation.
    pub fn complete(&self) -> bool {
        self.scheda.complete
    }
}

/// The folder the engine indexes by name: `<id>-<commit, 12 characters>`. Two commits, or two
/// owners with a repository of the same name, never share an index.
pub fn source_folder_name(id: &str, commit: &str) -> String {
    format!("{id}-{}", commit.chars().take(12).collect::<String>())
}

fn today() -> String {
    let (year, month, day) = artcraft_launcher_core::time::civil_from_unix(crate::now());
    format!("{year:04}-{month:02}-{day:02}")
}

/// Asks one question, up to `attempts` times while nothing verified comes out.
pub fn ask_question(
    engine: &Engine,
    contesto: &Contesto,
    dir: &Path,
    domanda: Domanda,
    request: &Request,
    cancel: &AtomicBool,
    mut report: impl FnMut(u32),
) -> Result<Esito, Error> {
    let started = Instant::now();
    let mut esito = Esito { domanda, tenute: Vec::new(), scartate: Vec::new(), none: None, tentativi: 0, secondi: 0.0 };
    for attempt in 1..=request.attempts.max(1) {
        if cancel.load(Ordering::SeqCst) {
            return Err(Error::Cancelled);
        }
        report(attempt);
        esito.tentativi = attempt;
        // An answer the engine could not give is one attempt lost, not the end of the nine questions; a
        // dead engine or a cancel is the end.
        let text = match engine.ask(dir, TEXT_MODEL.name, &domanda.prompt(), request.ask_timeout) {
            Ok(text) => text,
            Err(EngineError::Request(why)) => {
                esito.scartate.push(Scartata::blocco(&format!("the engine could not answer: {why}")));
                continue;
            }
            Err(other) => return Err(other.into()),
        };
        let read = risposta::leggi(&text);
        esito.scartate.extend(read.scartate.iter().map(|why| Scartata::blocco(why)));
        if esito.none.is_none() {
            esito.none = read.none;
        }
        if read.candidate.is_empty() && esito.none.is_none() && read.scartate.is_empty() {
            esito.scartate.push(Scartata::blocco("no IT/EN/FILE/LINE block in the answer"));
        }
        for candidate in &read.candidate {
            match contesto.ancora(candidate, domanda.level()) {
                Ok(claim) if esito.tenute.iter().any(|kept| kept.text.en.eq_ignore_ascii_case(&claim.text.en)) => {
                    esito.scartate.push(Scartata::blocco("same text as a claim already kept"))
                }
                Ok(_) if esito.tenute.len() >= MAX_CLAIMS => esito.scartate.push(Scartata::blocco("more than 8 claims for this question")),
                Ok(claim) => esito.tenute.push(claim),
                Err(scarto) => esito.scartate.push(Scartata::new(&candidate.it, &scarto)),
            }
        }
        // Enough: something verified, or the model says there is nothing (and gave nothing).
        if !esito.tenute.is_empty() || (esito.none.is_some() && matches!(domanda.kind, Kind::Section(Part::Design, _))) {
            break;
        }
    }
    esito.secondi = started.elapsed().as_secs_f64();
    Ok(esito)
}

/// Explains a source folder and saves the explanation. Blocks until done: call it from a worker thread.
pub fn explain(request: &Request, mut progress: impl FnMut(Progress), cancel: &AtomicBool) -> Result<Report, Error> {
    let data_dir = &request.launch.data_dir;
    if !voce::is_sha(request.commit) {
        return Err(Error::Request("the commit must be 40 hexadecimal characters".into()));
    }
    let url = format!("https://github.com/{}/{}", request.owner, request.repo);
    if voce::repo_parts(&url).is_none() {
        return Err(Error::Request(format!("{url}: only https://github.com/<owner>/<name> is accepted")));
    }
    let id = request.id.clone().unwrap_or_else(|| assembla::id_per(request.owner, request.repo));
    if !voce::is_id(&id)
        || request.tag.as_deref().is_some_and(|tag| !voce::is_tag(tag))
        || request.release.as_deref().is_some_and(|release| release.is_empty() || release.chars().count() > 100)
    {
        return Err(Error::Request("the id, the tag or the release is not one the explanation format accepts".into()));
    }
    let wanted = source_folder_name(&id, request.commit);
    let source_dir: PathBuf = request.source_dir.to_path_buf();
    let _lock = RunLock::acquire(data_dir).map_err(|_| Error::Busy)?;
    progress(Progress::CheckingOllama);
    let detected = ollama::detect(&request.launch.ollama_base).map_err(Error::Ollama)?;
    if !detected.all_ok() {
        return Err(Error::OllamaModels(detected.problems()));
    }
    progress(Progress::CheckingSource);
    let tree = Albero::apri(&source_dir).map_err(Error::Source)?;
    if tree.name() != Some(wanted.as_str()) {
        return Err(Error::Source(format!("the source folder must be named {wanted:?}: the engine keeps one index per folder name")));
    }
    let inside = std::fs::canonicalize(&request.launch.sources_root)
        .is_ok_and(|root| std::fs::canonicalize(&source_dir).is_ok_and(|dir| dir.starts_with(root)));
    if !inside {
        return Err(Error::Source("the source folder is not under the engine's read root".into()));
    }
    let has_design_files = tree.percorsi().iter().any(|path| design_like(path));
    let contesto = Contesto::new(&tree);
    progress(Progress::StartingEngine);
    let engine = Engine::start(request.launch, cancel)?;
    let result = run_questions(&engine, &contesto, &source_dir, request, &mut progress, cancel);
    drop(engine);
    if cancel.load(Ordering::SeqCst) {
        return Err(Error::Cancelled);
    }
    let esiti = result?;
    let date = today();
    let origine = Origine {
        id: request.id.clone(),
        owner: request.owner.into(),
        repo: request.repo.into(),
        commit: request.commit.into(),
        tag: request.tag.clone(),
        release: request.release.clone(),
        data: date,
        modello: &TEXT_MODEL,
    };
    let assemblata = match assembla(&origine, &esiti, has_design_files) {
        Ok(assemblata) => assemblata,
        Err(why) => return Err(Error::Incomplete { why, esiti }),
    };
    progress(Progress::Saving);
    let scheda = Scheda::nuova(request.engine_version, &detected.base, &esiti, &assemblata);
    let saved = salva(data_dir, &assemblata, &scheda).map_err(Error::Save)?;
    Ok(Report { saved, assemblata, scheda, esiti })
}

/// The questions, on an engine that is running. A cancel ends the engine, which ends the read that
/// waits for an answer.
fn run_questions(
    engine: &Engine,
    contesto: &Contesto,
    source_dir: &Path,
    request: &Request,
    progress: &mut impl FnMut(Progress),
    cancel: &AtomicBool,
) -> Result<Vec<Esito>, Error> {
    let stopper = engine.stopper();
    let finished = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !finished.load(Ordering::SeqCst) {
                if cancel.load(Ordering::SeqCst) {
                    stopper.stop();
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        let run = (|| -> Result<Vec<Esito>, Error> {
            progress(Progress::CheckingGuard);
            engine.self_check()?;
            progress(Progress::Indexing);
            engine.prepare(source_dir, TEXT_MODEL.name, request.index_timeout, cancel)?;
            let all = Domanda::all();
            let total = all.len();
            let mut esiti = Vec::with_capacity(total);
            for (index, domanda) in all.into_iter().enumerate() {
                let key = domanda.key();
                esiti.push(ask_question(engine, contesto, source_dir, domanda, request, cancel, |attempt| {
                    progress(Progress::Asking { index: index + 1, total, key: key.clone(), attempt })
                })?);
            }
            Ok(esiti)
        })();
        finished.store(true, Ordering::SeqCst);
        run
    })
}

/// The questions and the entry on an engine somebody else runs (port and key): the quality trial
/// against the prototype. Nothing is saved and no sheet is made: Ollama and the models were not
/// checked here, and a sheet would say they were.
pub fn explain_attached(
    request: &Request,
    port: u16,
    key: &str,
    mut progress: impl FnMut(Progress),
    cancel: &AtomicBool,
) -> Result<(Assemblata, Vec<Esito>), Error> {
    let tree = Albero::apri(request.source_dir).map_err(Error::Source)?;
    let has_design_files = tree.percorsi().iter().any(|path| design_like(path));
    let contesto = Contesto::new(&tree);
    let engine = Engine::attach(port, key);
    let esiti = run_questions(&engine, &contesto, request.source_dir, request, &mut progress, cancel)?;
    let origine = Origine {
        id: request.id.clone(),
        owner: request.owner.into(),
        repo: request.repo.into(),
        commit: request.commit.into(),
        tag: request.tag.clone(),
        release: request.release.clone(),
        data: today(),
        modello: &TEXT_MODEL,
    };
    match assembla(&origine, &esiti, has_design_files) {
        Ok(assemblata) => Ok((assemblata, esiti)),
        Err(why) => Err(Error::Incomplete { why, esiti }),
    }
}
