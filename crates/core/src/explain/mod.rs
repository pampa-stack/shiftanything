//! Explain's local explanations: asking the explanation engine about a repository and turning its
//! answers into the v2 explanation format (`docs/spiegazioni-ee.md` on the Explain explanations work).
//!
//! Pure and wasm-safe: no I/O. The engine, Ollama and the files live in `artcraft-launcher-native`
//! (`explain` there); the source tree is read through the [`citazioni::Sorgente`] trait.

pub mod assembla;
pub mod citazioni;
pub mod domande;
pub mod ollama;
pub mod risposta;
pub mod voce;

/// The visible name of the feature, in this one place. Texts use `{name}`; nothing else in this
/// module spells it out. A trademark check is still open (`specs/sezioni-nuove/DESIGN.md`), so it
/// must stay easy to change.
pub const NAME: &str = "ExplainCraft";

/// The internal id: the catalog id, the folder under the data folder. It does not follow `NAME`.
pub const ENGINE_ID: &str = "explain-engine";

/// Bumped whenever a question or the answer format changes: it is recorded next to every explanation.
pub const PROMPT_VERSION: u32 = 1;

/// A model the engine may use, and the digest the user's Ollama must report for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExpectedModel {
    pub name: &'static str,
    pub digest: &'static str,
}

/// The text model, read with `ollama pull qwen3:1.7b` on 2026-11-29. If Ollama's library moves
/// the tag, the module refuses until this is changed on purpose: a different model gives
/// different explanations.
pub const TEXT_MODEL: ExpectedModel = ExpectedModel {
    name: "qwen3:1.7b",
    digest: "8f68893c685c3ddff2aa3fffce2aa60a30bb2da65ca488b61fff134a4d1730e7",
};

/// The embedding model (the engine indexes the source with it).
pub const EMBED_MODEL: ExpectedModel = ExpectedModel {
    name: "nomic-embed-text:latest",
    digest: "0a109f422b47e3a30ba2b10eca18548e944e8a23073ee3f3e947efcf3c45e59f",
};

/// Both models, in the order they are checked.
pub const MODELS: [ExpectedModel; 2] = [EMBED_MODEL, TEXT_MODEL];
