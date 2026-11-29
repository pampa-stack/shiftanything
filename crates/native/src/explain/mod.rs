//! Explain's local explanations on the desktop: find Ollama and the engine, start the engine, ask it
//! the questions of Explain about a source folder, and save what it says in the v2 explanation format.
//!
//! The rules and the format live in `artcraft_launcher_core::explain` (pure). Here is what touches
//! the machine: HTTP to `127.0.0.1`, a child process with a clean environment and a key on its
//! standard input, and the files. The engine package does not exist yet; its contract is in
//! `specs/explaincraft-modulo-ee/spec.md` and `docs/explain-module.md`.

mod local_http;
pub mod motore;
pub mod ollama;
pub mod salva;
pub mod sorgente;

mod corsa;

pub use corsa::{Error, Progress, Report, Request, ask_question, explain, explain_attached, source_folder_name};
