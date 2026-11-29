//! What Ollama's `/api/tags` and `/api/show` say about a model we need, judged without any I/O.

use serde_json::Value;

use super::ExpectedModel;

/// The state of one model on the user's Ollama. Anything but `Ok` blocks the work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelState {
    Ok,
    /// Not in the list: `ollama pull <name>`.
    Missing,
    /// There under that name but not the build we tested.
    WrongDigest {
        found: String,
    },
    /// A cloud model: its prompt would go to another server.
    Remote {
        host: String,
    },
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str).filter(|text| !text.is_empty())
}

fn bare_digest(digest: &str) -> String {
    digest.strip_prefix("sha256:").unwrap_or(digest).to_ascii_lowercase()
}

fn remote_of(value: &Value) -> Option<String> {
    text(value, "remote_host").or_else(|| text(value, "remote_model")).map(str::to_string)
}

/// The names on the list, for a message that says what the user does have.
pub fn model_names(tags: &str) -> Result<Vec<String>, String> {
    let tags: Value = serde_json::from_str(tags).map_err(|why| format!("Ollama's list is not JSON: {why}"))?;
    let models = tags.get("models").and_then(Value::as_array).ok_or("Ollama's list has no `models`")?;
    Ok(models.iter().flat_map(|model| [text(model, "name"), text(model, "model")]).flatten().map(str::to_string).collect())
}

/// Judges one model from `/api/tags` and, when the model is there, `/api/show` (its `remote_host`).
pub fn judge(expected: &ExpectedModel, tags: &str, show: Option<&str>) -> Result<ModelState, String> {
    let tags: Value = serde_json::from_str(tags).map_err(|why| format!("Ollama's list is not JSON: {why}"))?;
    let models = tags.get("models").and_then(Value::as_array).ok_or("Ollama's list has no `models`")?;
    let Some(entry) = models.iter().find(|model| text(model, "name") == Some(expected.name) || text(model, "model") == Some(expected.name)) else {
        return Ok(ModelState::Missing);
    };
    if let Some(host) = remote_of(entry) {
        return Ok(ModelState::Remote { host });
    }
    if let Some(show) = show {
        let show: Value = serde_json::from_str(show).map_err(|why| format!("Ollama's /api/show is not JSON: {why}"))?;
        if let Some(host) = remote_of(&show) {
            return Ok(ModelState::Remote { host });
        }
    }
    let found = text(entry, "digest").map(bare_digest).unwrap_or_default();
    if found == bare_digest(expected.digest) { Ok(ModelState::Ok) } else { Ok(ModelState::WrongDigest { found }) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WANT: ExpectedModel = ExpectedModel { name: "m:1", digest: "abc123" };

    fn tags(entry: &str) -> String {
        format!(r#"{{"models":[{entry}]}}"#)
    }

    #[test]
    fn a_model_with_the_expected_digest_is_ok_whatever_the_prefix_or_case() {
        assert_eq!(judge(&WANT, &tags(r#"{"name":"m:1","digest":"ABC123"}"#), Some("{}")), Ok(ModelState::Ok));
        assert_eq!(judge(&WANT, &tags(r#"{"name":"m:1","digest":"sha256:abc123"}"#), None), Ok(ModelState::Ok));
    }

    #[test]
    fn another_tag_of_the_same_family_is_missing_not_ok() {
        assert_eq!(judge(&WANT, &tags(r#"{"name":"m:2","digest":"abc123"}"#), None), Ok(ModelState::Missing));
        assert_eq!(judge(&WANT, &tags(""), None), Ok(ModelState::Missing));
    }

    #[test]
    fn a_different_build_under_the_same_name_is_refused_with_what_was_found() {
        assert_eq!(judge(&WANT, &tags(r#"{"name":"m:1","digest":"ffff"}"#), None), Ok(ModelState::WrongDigest { found: "ffff".into() }));
        assert_eq!(judge(&WANT, &tags(r#"{"name":"m:1"}"#), None), Ok(ModelState::WrongDigest { found: String::new() }));
    }

    #[test]
    fn a_cloud_model_is_refused_from_either_answer_even_with_the_right_digest() {
        let listed = tags(r#"{"name":"m:1","digest":"abc123","remote_host":"https://ollama.com:443"}"#);
        assert_eq!(judge(&WANT, &listed, None), Ok(ModelState::Remote { host: "https://ollama.com:443".into() }));
        let plain = tags(r#"{"name":"m:1","digest":"abc123"}"#);
        assert_eq!(
            judge(&WANT, &plain, Some(r#"{"remote_host":"https://ollama.com:443"}"#)),
            Ok(ModelState::Remote { host: "https://ollama.com:443".into() })
        );
        assert!(matches!(judge(&WANT, &plain, Some(r#"{"remote_model":"x"}"#)), Ok(ModelState::Remote { .. })));
    }

    #[test]
    fn answers_that_are_not_ollamas_are_errors_not_a_missing_model() {
        assert!(judge(&WANT, "not json", None).is_err());
        assert!(judge(&WANT, r#"{"error":"x"}"#, None).is_err());
        assert!(model_names("[]").is_err());
    }
}
