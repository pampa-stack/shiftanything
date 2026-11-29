//! Finding the user's Ollama and checking the models Explain needs: `GET /api/tags`, then `POST /api/show`
//! for each model that is listed. Nothing is pulled or changed.

use std::time::Duration;

use artcraft_launcher_core::explain::MODELS;
use artcraft_launcher_core::explain::ollama::{ModelState, judge, model_names};

use super::local_http::{agent, error_text, get, loopback_base, post};

/// Ollama's usual address.
pub const DEFAULT_BASE: &str = "http://127.0.0.1:11434";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OllamaError {
    /// The address is not this computer: that would send the user's code to another machine.
    NotLocal(String),
    /// Nothing answered, or what answered is not Ollama.
    NotRunning(String),
}

impl std::fmt::Display for OllamaError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OllamaError::NotLocal(why) => write!(out, "Ollama must run on this computer: {why}"),
            OllamaError::NotRunning(why) => write!(out, "Ollama is not answering: {why}"),
        }
    }
}

/// What the user's Ollama has of what Explain needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The normalised base address (`127.0.0.1`, no trailing slash).
    pub base: String,
    pub models: Vec<(&'static str, ModelState)>,
    /// The names Ollama lists, to tell the user what they do have.
    pub listed: Vec<String>,
}

impl Report {
    pub fn all_ok(&self) -> bool {
        self.models.iter().all(|(_, state)| *state == ModelState::Ok)
    }

    /// One line per model that is not usable, with what to do.
    pub fn problems(&self) -> Vec<String> {
        self.models
            .iter()
            .filter_map(|(name, state)| match state {
                ModelState::Ok => None,
                ModelState::Missing => Some(format!("{name}: not installed (ollama pull {name})")),
                ModelState::WrongDigest { found } => Some(format!(
                    "{name}: a different build is installed ({}); this version of the module was tested with another",
                    if found.is_empty() { "no digest".to_string() } else { found.chars().take(12).collect() }
                )),
                ModelState::Remote { host } => Some(format!("{name}: a cloud model, its prompts would go to {host}")),
            })
            .collect()
    }
}

/// Asks Ollama at `base` (a loopback address) about the models of Explain.
pub fn detect(base: &str) -> Result<Report, OllamaError> {
    let base = loopback_base(base).map_err(OllamaError::NotLocal)?;
    let client = agent(Duration::from_secs(10));
    let tags = get(&client, &format!("{base}/api/tags"), &[], 4 << 20).map_err(OllamaError::NotRunning)?;
    if tags.status != 200 {
        return Err(OllamaError::NotRunning(format!("/api/tags answered HTTP {}", tags.status)));
    }
    let listed = model_names(&tags.body).map_err(OllamaError::NotRunning)?;
    let mut models = Vec::new();
    for expected in MODELS {
        // `/api/show` only for a model that is listed (it answers 404 for the others).
        let show = if listed.iter().any(|name| name == expected.name) {
            let body = serde_json::json!({ "model": expected.name }).to_string();
            let reply = post(&client, &format!("{base}/api/show"), &[], &body, 4 << 20).map_err(OllamaError::NotRunning)?;
            if reply.status != 200 {
                return Err(OllamaError::NotRunning(format!("/api/show answered HTTP {}: {}", reply.status, error_text(&reply.body))));
            }
            Some(reply.body)
        } else {
            None
        };
        let state = judge(&expected, &tags.body, show.as_deref()).map_err(OllamaError::NotRunning)?;
        models.push((expected.name, state));
    }
    Ok(Report { base, models, listed })
}
