//! The quality trial of Explain's questions against an engine somebody already runs (the prototype of
//! `specs/explaincraft/prova/`), using the real module: the real prompts, the real reading of the
//! answers, the real check of every citation against the source folder.
//!
//! cargo run --example explain_try -- --port 18001 --key-file KEY --source DIR --owner O --repo R \
//!     --commit SHA --data DIR [--only logic.base,code.advanced] [--attempts 2]
//!
//! With `--only` it asks just those questions and prints what each gave; without, it runs all nine
//! and prints the entry when it is complete (nothing is saved: Ollama is not checked here). The prototype's guard allows
//! `qwen3-2t` too: the module asks for `qwen3:1.7b`, so the guard must be started with that name.

use std::sync::atomic::AtomicBool;
use std::time::Duration;

use artcraft_launcher_core::explain::citazioni::Contesto;
use artcraft_launcher_core::explain::domande::Domanda;
use artcraft_launcher_native::explain::motore::{Engine, EngineLaunch};
use artcraft_launcher_native::explain::sorgente::Albero;
use artcraft_launcher_native::explain::{Error, Progress, Request, ask_question, explain_attached};

fn arg(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|arg| arg == name).and_then(|at| args.get(at + 1)).cloned()
}

fn main() -> Result<(), String> {
    let need = |name: &str| arg(name).ok_or_else(|| format!("missing {name}"));
    let key = std::fs::read_to_string(need("--key-file")?).map_err(|why| why.to_string())?;
    let port: u16 = need("--port")?.parse().map_err(|_| "bad --port")?;
    let source = std::path::PathBuf::from(need("--source")?);
    let (owner, repo, commit) = (need("--owner")?, need("--repo")?, need("--commit")?);
    let launch = EngineLaunch {
        program: "attached".into(),
        fixed_args: Vec::new(),
        data_dir: need("--data")?.into(),
        sources_root: source.parent().map(Into::into).unwrap_or_default(),
        ollama_base: "http://127.0.0.1:11434".into(),
        models: Vec::new(),
        ready_timeout: Duration::from_secs(1),
    };
    let request = Request {
        launch: &launch,
        engine_version: "prototype",
        id: None,
        owner: &owner,
        repo: &repo,
        commit: &commit,
        tag: None,
        release: None,
        source_dir: &source,
        attempts: arg("--attempts").and_then(|value| value.parse().ok()).unwrap_or(2),
        index_timeout: Duration::from_secs(3600),
        ask_timeout: Duration::from_secs(3600),
    };
    let cancel = AtomicBool::new(false);
    let started = std::time::Instant::now();
    let say = |text: String| eprintln!("[{:>6.0}s] {text}", started.elapsed().as_secs_f64());
    if let Some(only) = arg("--only") {
        let tree = Albero::apri(&source)?;
        let contesto = Contesto::new(&tree);
        let engine = Engine::attach(port, key.trim());
        say("indexing (a no-op when the engine already has the index)".into());
        engine.prepare(&source, "qwen3:1.7b", Duration::from_secs(3600), &cancel).map_err(|why| why.to_string())?;
        for wanted in only.split(',') {
            let Some(question) = Domanda::all().into_iter().find(|question| question.key() == wanted) else {
                return Err(format!("no question {wanted}"));
            };
            let esito = ask_question(&engine, &contesto, &source, question, &request, &cancel, |attempt| say(format!("{wanted}: attempt {attempt}")))
                .map_err(|why| why.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "question": wanted, "seconds": esito.secondi, "attempts": esito.tentativi, "none": esito.none,
                    "kept": esito.tenute, "discarded": esito.scartate,
                }))
                .map_err(|why| why.to_string())?
            );
        }
        return Ok(());
    }
    match explain_attached(&request, port, key.trim(), |step: Progress| say(format!("{step:?}")), &cancel) {
        Ok((assemblata, esiti)) => {
            say(format!("COMPLETE, faq {}", if assemblata.faq_senza_risposta.is_empty() { "all answered" } else { "with answers missing" }));
            println!("{}", String::from_utf8_lossy(&artcraft_launcher_core::explain::voce::render(&assemblata.voce)?));
            say(format!("{} questions asked", esiti.len()));
            Ok(())
        }
        Err(Error::Incomplete { why, esiti }) => {
            say(format!("INCOMPLETE: {why}"));
            for esito in &esiti {
                println!(
                    "{}",
                    serde_json::json!({ "question": esito.domanda.key(), "seconds": esito.secondi, "attempts": esito.tentativi, "kept": esito.tenute.len(), "none": esito.none, "discarded": esito.scartate })
                );
            }
            Ok(())
        }
        Err(other) => Err(other.to_string()),
    }
}
