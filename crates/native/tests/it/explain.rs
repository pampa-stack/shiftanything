//! The contract of the Explain module with Ollama and with the explanation engine, against a fake Ollama
//! (a thread that answers the recorded `/api/tags` and `/api/show`) and a fake engine (a real
//! process, `examples/explain_fake_engine.rs`). No model, no network beyond 127.0.0.1.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use artcraft_launcher_core::explain::domande::{Domanda, Kind};
use artcraft_launcher_core::explain::voce::{self, Part, Scope};
use artcraft_launcher_native::explain::motore::{Engine, EngineError, EngineLaunch};
use artcraft_launcher_native::explain::ollama::{self, OllamaError};
use artcraft_launcher_native::explain::salva::{RunLock, forget, leggi_voce};
use artcraft_launcher_native::explain::{Error, Progress, Request, explain, source_folder_name};

const TAGS: &str = include_str!("../fixtures/explain/ollama-tags.json");
const SHOW: &str = include_str!("../fixtures/explain/ollama-show-qwen3.json");
const COMMIT: &str = "6ecc29b9c8c84d08a7e860f7f69c22b113b480ea";

// ───────────────────────── a fake Ollama ─────────────────────────

struct FakeOllama {
    base: String,
    stop: Arc<AtomicBool>,
}

impl Drop for FakeOllama {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

fn read_head(stream: &mut TcpStream) -> Option<(String, usize)> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let path = line.split_whitespace().nth(1)?.to_string();
    let mut length = 0usize;
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).ok()?;
        if header.trim().is_empty() {
            break;
        }
        if let Some(value) = header.to_ascii_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body).ok()?;
    Some((path, length))
}

fn fake_ollama(tags: String, show: String) -> FakeOllama {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    std::thread::spawn(move || {
        while !flag.load(Ordering::SeqCst) {
            let Ok((mut stream, _)) = listener.accept() else {
                std::thread::sleep(Duration::from_millis(10));
                continue;
            };
            stream.set_nonblocking(false).unwrap();
            let (tags, show) = (tags.clone(), show.clone());
            std::thread::spawn(move || {
                let Some((path, _)) = read_head(&mut stream) else { return };
                let (status, body) = match path.as_str() {
                    "/api/tags" => (200, tags),
                    "/api/show" => (200, show),
                    _ => (404, "{}".to_string()),
                };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            });
        }
    });
    FakeOllama { base, stop }
}

fn with_cloud_text_model() -> String {
    let mut tags: serde_json::Value = serde_json::from_str(TAGS).unwrap();
    tags["models"][0]["remote_host"] = serde_json::json!("https://ollama.com:443");
    tags.to_string()
}

#[test]
fn ollama_with_both_models_in_the_tested_build_is_ready() {
    let ollama = fake_ollama(TAGS.into(), SHOW.into());
    let report = ollama::detect(&ollama.base).unwrap();
    assert!(report.all_ok(), "{:?}", report.problems());
    assert_eq!(report.base, ollama.base);
}

#[test]
fn a_missing_model_a_different_build_and_a_cloud_model_each_block_with_their_cause() {
    let mut tags: serde_json::Value = serde_json::from_str(TAGS).unwrap();
    let missing = {
        tags["models"].as_array_mut().unwrap().remove(0);
        tags.to_string()
    };
    let report = ollama::detect(&fake_ollama(missing, SHOW.into()).base).unwrap();
    assert!(!report.all_ok());
    assert!(report.problems()[0].contains("ollama pull qwen3:1.7b"), "{:?}", report.problems());

    let other_build = TAGS.replace("8f68893c685c3ddff2aa3fffce2aa60a30bb2da65ca488b61fff134a4d1730e7", &"0".repeat(64));
    let report = ollama::detect(&fake_ollama(other_build, SHOW.into()).base).unwrap();
    assert!(report.problems()[0].contains("different build"), "{:?}", report.problems());

    let report = ollama::detect(&fake_ollama(with_cloud_text_model(), SHOW.into()).base).unwrap();
    assert!(report.problems()[0].contains("ollama.com"), "{:?}", report.problems());
    let from_show = ollama::detect(&fake_ollama(TAGS.into(), r#"{"remote_host":"https://ollama.com:443"}"#.into()).base).unwrap();
    assert!(!from_show.all_ok(), "a cloud model is told by /api/show too");
}

#[test]
fn an_ollama_that_is_off_or_not_on_this_computer_is_told_apart() {
    let closed = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", closed.local_addr().unwrap().port());
    drop(closed);
    assert!(matches!(ollama::detect(&base), Err(OllamaError::NotRunning(_))));
    for elsewhere in ["http://192.0.2.1:11434", "https://127.0.0.1:11434", "http://example.org:11434"] {
        assert!(matches!(ollama::detect(elsewhere), Err(OllamaError::NotLocal(_))), "{elsewhere}");
    }
}

// ───────────────────────── the fake engine ─────────────────────────

fn fake_engine_path() -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    let name = format!("explain_fake_engine{}", std::env::consts::EXE_SUFFIX);
    // The test binary sits in `target/<profile>/deps` or deeper (a build script's out folder), the
    // example in `target/<profile>/examples`: look up from the test binary.
    let found = exe.ancestors().skip(1).map(|dir| dir.join("examples").join(&name)).find(|path| path.exists());
    found.unwrap_or_else(|| panic!("build the fake engine first (cargo test builds the examples): {name} not found above {}", exe.display()))
}

struct Setup {
    _dir: tempfile::TempDir,
    data: PathBuf,
    sources: PathBuf,
    launch: EngineLaunch,
    ollama: FakeOllama,
}

fn setup(behavior: &str, answers: &[(String, String)]) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let sources = dir.path().join("sources");
    std::fs::create_dir_all(&sources).unwrap();
    let answers_file = dir.path().join("answers.json");
    let entries: Vec<_> = answers.iter().map(|(contains, answer)| serde_json::json!({ "contains": contains, "answer": answer })).collect();
    std::fs::write(&answers_file, serde_json::to_string(&entries).unwrap()).unwrap();
    let ollama = fake_ollama(TAGS.into(), SHOW.into());
    let launch = EngineLaunch {
        program: fake_engine_path(),
        fixed_args: vec![
            "--behavior".into(),
            behavior.into(),
            "--answers".into(),
            answers_file.into(),
            "--pidfile".into(),
            dir.path().join("pid").into(),
        ],
        data_dir: data.clone(),
        sources_root: sources.clone(),
        ollama_base: ollama.base.clone(),
        models: vec!["qwen3:1.7b".into(), "nomic-embed-text:latest".into()],
        ready_timeout: Duration::from_secs(20),
    };
    Setup { _dir: dir, data, sources, launch, ollama }
}

fn no_cancel() -> AtomicBool {
    AtomicBool::new(false)
}

fn looks_like_a_key(text: &str) -> bool {
    text.split(|ch: char| !ch.is_ascii_hexdigit()).any(|word| word.len() >= 64)
}

#[test]
fn the_engine_starts_with_an_environment_built_from_nothing_and_no_key_on_its_command_line() {
    let setup = setup("ok", &[]);
    let engine = Engine::start(&setup.launch, &no_cancel()).unwrap();
    let health: serde_json::Value = serde_json::from_str(&engine.health().unwrap()).unwrap();
    let env: Vec<&str> = health["env"].as_array().unwrap().iter().filter_map(|name| name.as_str()).collect();
    // The test process has a lot more (CARGO_*, HOME, PATH of the user, ...): only these may reach the engine.
    let allowed =
        ["PATH", "LOG_FILE_PATH", "NODE_ENV", "HOME", "TMPDIR", "APPDATA", "USERPROFILE", "LOCALAPPDATA", "SYSTEMROOT", "SYSTEMDRIVE", "TEMP", "TMP"];
    assert!(env.iter().all(|name| allowed.contains(name)), "{env:?}");
    assert!(env.contains(&"NODE_ENV") && env.contains(&"LOG_FILE_PATH"), "{env:?}");
    let args = health["args"].to_string();
    assert!(!looks_like_a_key(&args), "a key in the arguments: {args}");
    assert!(args.contains("--read-root") && args.contains("--allow-model") && args.contains("--ollama-host"), "{args}");
    assert!(args.contains(&setup.ollama.base), "{args}");
    assert!(!looks_like_a_key(&format!("{engine:?}")), "the Debug of an engine does not show its key");
}

#[test]
fn an_engine_that_dies_before_it_is_ready_is_reported_with_its_last_words_but_never_its_key() {
    let setup = setup("die", &[]);
    let error = Engine::start(&setup.launch, &no_cancel()).unwrap_err();
    let text = error.to_string();
    assert!(matches!(error, EngineError::Died { .. }), "{error:?}");
    assert!(text.contains("cannot start with key [key]: no such file"), "{text}");
    assert!(!looks_like_a_key(&text), "{text}");
}

#[test]
fn an_engine_that_does_not_refuse_what_its_guard_refuses_is_not_used() {
    let bare = setup("no-guard", &[]);
    let engine = Engine::start(&bare.launch, &no_cancel()).unwrap();
    assert!(matches!(engine.self_check(), Err(EngineError::Guard(_))));
    let guarded = setup("ok", &[]);
    Engine::start(&guarded.launch, &no_cancel()).unwrap().self_check().unwrap();
}

fn write_source(sources: &Path, id: &str) -> PathBuf {
    let dir = sources.join(source_folder_name(id, COMMIT));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("README.md"), "# hexy\nA hex viewer for the terminal.\n").unwrap();
    std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"hexy\"\nversion = \"0.1.0\"\n[dependencies]\nterminal_size = \"0.3\"\n").unwrap();
    std::fs::write(dir.join("src/main.rs"), "use std::io::Read;\n\nfn main() -> std::io::Result<()> {\n    let printer = PrinterBuilder::new().show_color(true).build();\n    printer.print_all(std::io::stdin());\n}\n").unwrap();
    std::fs::write(
        dir.join("src/colors.rs"),
        "pub const COLOR_NULL: &str = \"\\x1b[90m\";\npub const COLOR_ASCII_PRINTABLE: &str = \"\\x1b[36m\";\n",
    )
    .unwrap();
    dir
}

/// One valid block for every question, citing lines of `write_source`.
fn answers_for_all() -> Vec<(String, String)> {
    Domanda::all()
        .into_iter()
        .map(|question| {
            let (it, en, file, line) = match question.kind {
                Kind::Section(Part::Design, _) => (
                    "Definisce i colori del terminale.",
                    "It defines the colours of the terminal.",
                    "src/colors.rs",
                    "pub const COLOR_NULL: &str = \"\\x1b[90m\";",
                ),
                Kind::Section(Part::Code, _) => (
                    "La funzione principale restituisce un risultato.",
                    "The main function returns a result.",
                    "src/main.rs",
                    "fn main() -> std::io::Result<()> {",
                ),
                Kind::Section(Part::Logic, _) => (
                    "Costruisce un oggetto per stampare i byte.",
                    "It builds an object that prints bytes.",
                    "src/main.rs",
                    "let printer = PrinterBuilder::new().show_color(true).build();",
                ),
                Kind::Faq(_) => ("Mostra i byte in un terminale.", "It shows bytes in a terminal.", "Cargo.toml", "terminal_size = \"0.3\""),
            };
            let answer = format!("IT: {it}\nEN: {en}\nFILE: {file}\nLINE: {line}\n");
            let first_line = question.prompt().lines().next().unwrap().to_string();
            (first_line, answer)
        })
        .collect()
}

fn advanced_answers() -> Vec<(String, String)> {
    // The advanced questions name the thing between backticks; the cited line must have the name.
    let mut answers = answers_for_all();
    for (question, (_, answer)) in Domanda::all().iter().zip(answers.iter_mut()) {
        if question.level() == voce::Level::Advanced && matches!(question.kind, Kind::Section(Part::Logic, _)) {
            *answer = "IT: `PrinterBuilder` costruisce il printer.\nEN: `PrinterBuilder` builds the printer.\nFILE: src/main.rs\nLINE: let printer = PrinterBuilder::new().show_color(true).build();\n".into();
        }
    }
    answers
}

fn request<'a>(setup: &'a Setup, source: &'a Path) -> Request<'a> {
    Request {
        launch: &setup.launch,
        engine_version: "0.0.0-test",
        id: None,
        owner: "sharkdp",
        repo: "hexyl",
        commit: COMMIT,
        tag: None,
        release: None,
        source_dir: source,
        attempts: 2,
        index_timeout: Duration::from_secs(30),
        ask_timeout: Duration::from_secs(30),
    }
}

#[test]
fn a_run_asks_nine_questions_and_saves_a_local_entry_in_the_v2_format_with_its_provenance() {
    let setup = setup("ok", &advanced_answers());
    let source = write_source(&setup.sources, &artcraft_launcher_core::explain::assembla::id_per("sharkdp", "hexyl"));
    let mut steps = Vec::new();
    let report = explain(&request(&setup, &source), |step| steps.push(step), &no_cancel()).unwrap();
    assert_eq!(steps.iter().filter(|step| matches!(step, Progress::Asking { .. })).count(), 9);
    assert_eq!(steps.first(), Some(&Progress::CheckingOllama));
    assert_eq!(steps.last(), Some(&Progress::Saving));

    let entry = leggi_voce(&report.saved.voce_path).unwrap();
    assert_eq!((entry.repo.as_str(), entry.commit.as_str(), entry.model.as_str()), ("https://github.com/sharkdp/hexyl", COMMIT, "qwen3:1.7b"));
    assert!(voce::is_sha(&entry.commit) && entry.generated_at.len() == 10);
    for part in Part::ALL {
        for level in voce::Level::ALL {
            assert!(!entry.sections.part(part).level(level).is_empty(), "{part:?} {level:?}");
        }
    }
    // Same bytes the Explain tool renders, so the index could pin them: read back and render again.
    assert_eq!(std::fs::read(&report.saved.voce_path).unwrap(), voce::render(&entry).unwrap());
    let sheet: serde_json::Value = serde_json::from_slice(&std::fs::read(&report.saved.scheda_path).unwrap()).unwrap();
    assert_eq!(sheet["engine"], "explain-engine");
    assert_eq!(sheet["text_model"]["digest"], "8f68893c685c3ddff2aa3fffce2aa60a30bb2da65ca488b61fff134a4d1730e7");
    assert_eq!(entry.faq.as_ref().map(Vec::len), Some(3), "the three frequently asked questions are in the entry itself");
    assert!(sheet.get("faq").is_none(), "the sheet no longer carries them");
    assert_eq!(sheet["entry_sha256"], entry.checked.as_ref().unwrap().content_sha256.as_str());
    assert_eq!(sheet["complete"], true);
    assert!(sheet["cited_files"].as_array().unwrap().iter().any(|file| file["path"] == "src/colors.rs"));
}

#[test]
fn a_local_explanation_is_refused_by_the_rules_of_the_signed_catalog() {
    let setup = setup("ok", &advanced_answers());
    let source = write_source(&setup.sources, &artcraft_launcher_core::explain::assembla::id_per("sharkdp", "hexyl"));
    let report = explain(&request(&setup, &source), |_| {}, &no_cancel()).unwrap();
    let entry = leggi_voce(&report.saved.voce_path).unwrap();
    assert_eq!(entry.mode.as_deref(), Some("local"));
    let refused = voce::validate(&entry, Scope::Catalog);
    assert!(refused.iter().any(|why| why.contains("mode")), "{refused:?}");
    // Nothing is written where the catalog's explanations are built from.
    assert!(report.saved.voce_path.starts_with(&setup.data));
    assert!(!report.saved.voce_path.components().any(|part| part.as_os_str() == "ee"));
}

#[test]
fn a_question_with_nothing_verifiable_saves_nothing_and_says_which_and_why() {
    let mut answers = advanced_answers();
    // The question about the code gets a line that is not in the file.
    for (question, (_, answer)) in Domanda::all().iter().zip(answers.iter_mut()) {
        if matches!(question.kind, Kind::Section(Part::Code, voce::Level::Base)) {
            *answer =
                "IT: Usa una dimensione di blocco.\nEN: It uses a block size.\nFILE: src/main.rs\nLINE: let block_size = 1024; // invented\n".into();
        }
    }
    let setup = setup("ok", &answers);
    let source = write_source(&setup.sources, &artcraft_launcher_core::explain::assembla::id_per("sharkdp", "hexyl"));
    let error = explain(&request(&setup, &source), |_| {}, &no_cancel()).unwrap_err();
    let Error::Incomplete { why, esiti } = error else { panic!("{error:?}") };
    assert_eq!(why.vuote, vec!["code.base".to_string()]);
    let code_base = esiti.iter().find(|esito| esito.domanda.key() == "code.base").unwrap();
    assert_eq!(code_base.tentativi, 2, "asked twice before giving up");
    assert!(code_base.scartate.iter().any(|gone| gone.reason.contains("not in")), "{:?}", code_base.scartate);
    assert!(!setup.data.join("explanations").exists(), "nothing is saved for a partial explanation");
}

#[test]
fn the_source_folder_must_carry_the_commit_in_its_name_and_hold_no_link() {
    let setup = setup("ok", &advanced_answers());
    let id = artcraft_launcher_core::explain::assembla::id_per("sharkdp", "hexyl");
    let source = write_source(&setup.sources, &id);
    let renamed = setup.sources.join("hexyl");
    std::fs::rename(&source, &renamed).unwrap();
    assert!(matches!(explain(&request(&setup, &renamed), |_| {}, &no_cancel()), Err(Error::Source(why)) if why.contains("must be named")));
    std::fs::rename(&renamed, &source).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/etc/hostname", source.join("docs-link.md")).unwrap();
        assert!(matches!(explain(&request(&setup, &source), |_| {}, &no_cancel()), Err(Error::Source(why)) if why.contains("link")));
    }
}

#[test]
fn a_model_that_is_not_the_tested_build_stops_the_run_before_the_engine_starts() {
    let mut setup = setup("ok", &[]);
    setup.ollama = fake_ollama(TAGS.replace("8f68893c685c3ddff2aa3fffce2aa60a30bb2da65ca488b61fff134a4d1730e7", &"1".repeat(64)), SHOW.into());
    setup.launch.ollama_base = setup.ollama.base.clone();
    let source = write_source(&setup.sources, &artcraft_launcher_core::explain::assembla::id_per("sharkdp", "hexyl"));
    assert!(matches!(explain(&request(&setup, &source), |_| {}, &no_cancel()), Err(Error::OllamaModels(_))));
    assert!(!setup.data.join("home").exists(), "the engine was never started");
}

#[test]
fn an_engine_that_cannot_index_says_why_and_one_that_forgot_the_index_says_so() {
    let failing = setup("prepare-error", &[]);
    let source = write_source(&failing.sources, "any");
    let engine = Engine::start(&failing.launch, &no_cancel()).unwrap();
    let error = engine.prepare(&source, "qwen3:1.7b", Duration::from_secs(10), &no_cancel()).unwrap_err();
    assert!(error.to_string().contains("No valid documents with embeddings found"), "{error}");
    let forgetful = setup("never-indexed", &[]);
    let source = write_source(&forgetful.sources, "any");
    let engine = Engine::start(&forgetful.launch, &no_cancel()).unwrap();
    engine.prepare(&source, "qwen3:1.7b", Duration::from_secs(10), &no_cancel()).unwrap();
    assert!(engine.ask(&source, "qwen3:1.7b", "q", Duration::from_secs(10)).unwrap_err().to_string().contains("not indexed"));
}

#[test]
fn stopping_the_engine_takes_its_helpers_with_it() {
    let setup = setup("grandchild", &[]);
    let engine = Engine::start(&setup.launch, &no_cancel()).unwrap();
    let pid: u32 = std::fs::read_to_string(setup.launch.fixed_args[5].clone().into_string().unwrap()).unwrap().trim().parse().unwrap();
    let alive = |pid: u32| {
        Path::new(&format!("/proc/{pid}")).exists() && !std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default().contains(" Z ")
    };
    if cfg!(target_os = "linux") {
        assert!(alive(pid), "the helper should be running while the engine is");
    }
    drop(engine);
    if cfg!(target_os = "linux") {
        let deadline = Instant::now() + Duration::from_secs(10);
        while alive(pid) && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(!alive(pid), "the helper outlived the engine");
    }
}

#[test]
fn an_engine_that_writes_a_lot_to_its_standard_output_is_not_blocked_by_a_full_pipe() {
    let answers = advanced_answers();
    let setup = setup("noisy", &answers);
    let source = write_source(&setup.sources, "any");
    let engine = Engine::start(&setup.launch, &no_cancel()).unwrap();
    engine.prepare(&source, "qwen3:1.7b", Duration::from_secs(30), &no_cancel()).unwrap();
    let answer = engine.ask(&source, "qwen3:1.7b", &Domanda::all()[0].prompt(), Duration::from_secs(30)).unwrap();
    assert!(answer.contains("IT:"));
}

#[test]
fn a_cancel_ends_a_question_that_is_still_waiting() {
    let setup = setup("sleeper", &advanced_answers());
    let source = write_source(&setup.sources, &artcraft_launcher_core::explain::assembla::id_per("sharkdp", "hexyl"));
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    let canceller = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(1500));
        flag.store(true, Ordering::SeqCst);
    });
    let started = Instant::now();
    let result = explain(&request(&setup, &source), |_| {}, &cancel);
    canceller.join().unwrap();
    assert!(matches!(result, Err(Error::Cancelled)), "{result:?}");
    assert!(started.elapsed() < Duration::from_secs(50), "the question sleeps 60 s: the cancel must not wait for it");
}

#[test]
fn one_run_at_a_time_and_forget_waits_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let lock = RunLock::acquire(dir.path()).unwrap();
    assert!(RunLock::acquire(dir.path()).is_err());
    assert!(forget(dir.path()).is_err(), "forgetting while a run holds the lock");
    drop(lock);
    std::fs::create_dir_all(dir.path().join("home/.adalflow")).unwrap();
    std::fs::create_dir_all(dir.path().join("explanations/x")).unwrap();
    forget(dir.path()).unwrap();
    assert!(!dir.path().join("home").exists() && !dir.path().join("explanations").exists());
    assert!(RunLock::acquire(dir.path()).is_ok(), "the lock is released");
}

/// A process being started holds, until it has run `exec`, a copy of every descriptor the parent had open:
/// with a `flock` that kept a released run lock "taken" and the next run said "another explanation is
/// running" (#331). Here other threads start processes all the time, as the other tests of this binary do.
#[cfg(unix)]
#[test]
fn a_released_run_lock_is_free_at_once_even_while_other_threads_start_processes() {
    let dir = tempfile::tempdir().unwrap();
    let busy = Arc::new(AtomicBool::new(true));
    let spawners: Vec<_> = (0..4)
        .map(|_| {
            let busy = busy.clone();
            std::thread::spawn(move || {
                while busy.load(Ordering::SeqCst) {
                    let _ = std::process::Command::new("true").status();
                }
            })
        })
        .collect();
    let refused = (0..3000).filter(|_| RunLock::acquire(dir.path()).is_err()).count();
    busy.store(false, Ordering::SeqCst);
    for spawner in spawners {
        spawner.join().unwrap();
    }
    assert_eq!(refused, 0);
}

/// Launchers already released take the same lock with a plain `flock` on `run.lock`: one of them that is
/// still explaining must stop a newer one from running or forgetting on the same data.
#[test]
fn a_run_of_an_older_launcher_holding_the_flock_blocks_this_one() {
    let dir = tempfile::tempdir().unwrap();
    let old = std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(dir.path().join("run.lock")).unwrap();
    old.try_lock().unwrap();
    assert!(RunLock::acquire(dir.path()).is_err());
    assert!(forget(dir.path()).is_err());
    // Closing the file is not enough: a process being started in another test holds a copy of it until `exec`.
    old.unlock().unwrap();
    drop(old);
    assert!(RunLock::acquire(dir.path()).is_ok());
}

#[test]
fn a_key_the_engine_echoes_in_an_error_is_not_repeated_and_one_failed_answer_does_not_end_the_run() {
    let setup = setup("echo-error", &[]);
    let source = write_source(&setup.sources, "any");
    let engine = Engine::start(&setup.launch, &no_cancel()).unwrap();
    engine.prepare(&source, "qwen3:1.7b", Duration::from_secs(30), &no_cancel()).unwrap();
    let error = engine.ask(&source, "qwen3:1.7b", "q", Duration::from_secs(30)).unwrap_err();
    let text = error.to_string();
    assert!(text.contains("HTTP 500") && text.contains("[key]"), "{text}");
    assert!(!looks_like_a_key(&text), "{text}");
    // A run whose engine answers every question with an error ends as "nothing verifiable", after
    // trying each question twice, not as a transport failure at the first one.
    let source = write_source(&setup.sources, &artcraft_launcher_core::explain::assembla::id_per("sharkdp", "hexyl"));
    let outcome = explain(&request(&setup, &source), |_| {}, &no_cancel());
    let Err(Error::Incomplete { esiti, .. }) = outcome else { panic!("{outcome:?}") };
    assert_eq!(esiti.len(), 9);
    assert!(esiti.iter().all(|esito| esito.tentativi == 2 && esito.scartate.iter().any(|gone| gone.reason.contains("could not answer"))));
}

#[test]
fn an_entry_is_read_back_with_its_sheet_and_not_without_it() {
    let setup = setup("ok", &advanced_answers());
    let source = write_source(&setup.sources, &artcraft_launcher_core::explain::assembla::id_per("sharkdp", "hexyl"));
    let report = explain(&request(&setup, &source), |_| {}, &no_cancel()).unwrap();
    assert!(report.complete());
    let (entry, sheet) = artcraft_launcher_native::explain::salva::leggi_completa(&report.saved.voce_path).unwrap();
    assert_eq!(sheet.entry_sha256, entry.checked.unwrap().content_sha256);
    std::fs::remove_file(&report.saved.scheda_path).unwrap();
    assert!(artcraft_launcher_native::explain::salva::leggi_completa(&report.saved.voce_path).is_err());
}
