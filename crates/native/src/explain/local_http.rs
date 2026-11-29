//! HTTP to this computer only: no proxy, no redirects, a host that is checked before a socket opens.

use std::io::Read;
use std::time::Duration;

use crate::http::is_loopback;

/// What came back.
#[derive(Debug)]
pub(super) struct Reply {
    pub status: u16,
    pub body: String,
}

/// `http://localhost:1` becomes `http://127.0.0.1:1` (a name is never resolved); anything that is not
/// a loopback address is refused. The answer has no trailing slash.
pub(super) fn loopback_base(url: &str) -> Result<String, String> {
    let url = url.trim().trim_end_matches('/');
    if !is_loopback(url) || url.contains(['?', '#', '@', '\\', ' ']) || url.matches('/').count() > 2 {
        return Err(format!("{url:?} is not an address of this computer (http://127.0.0.1:<port>)"));
    }
    Ok(url.replacen("//localhost:", "//127.0.0.1:", 1))
}

pub(super) fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .proxy(None)
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_global(Some(timeout))
        .max_redirects(0)
        .max_redirects_will_error(false)
        .http_status_as_error(false)
        .user_agent(crate::http::USER_AGENT)
        .build()
        .new_agent()
}

fn read_capped(body: &mut ureq::Body, max: u64) -> Result<String, String> {
    let mut text = String::new();
    body.with_config().limit(max).reader().take(max).read_to_string(&mut text).map_err(|why| format!("unreadable answer ({why})"))?;
    Ok(text)
}

/// The first `max` bytes of a body, however long it is (a model that does not stop is not an error of
/// the engine). A cut in the middle of a character is repaired, not refused.
fn read_truncated(body: &mut ureq::Body, max: u64) -> Result<String, String> {
    let mut bytes = Vec::new();
    body.as_reader().take(max).read_to_end(&mut bytes).map_err(|why| format!("unreadable answer ({why})"))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub(super) fn get(agent: &ureq::Agent, url: &str, headers: &[(&str, &str)], max: u64) -> Result<Reply, String> {
    let mut request = agent.get(url);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let mut response = request.call().map_err(|why| format!("couldn't reach {url} ({why})"))?;
    let status = response.status().as_u16();
    Ok(Reply { status, body: read_capped(response.body_mut(), max)? })
}

pub(super) fn post(agent: &ureq::Agent, url: &str, headers: &[(&str, &str)], body: &str, max: u64) -> Result<Reply, String> {
    post_with(agent, url, headers, body, max, false)
}

/// Like [`post`], but an answer over `max` bytes is cut there instead of refused.
pub(super) fn post_truncated(agent: &ureq::Agent, url: &str, headers: &[(&str, &str)], body: &str, max: u64) -> Result<Reply, String> {
    post_with(agent, url, headers, body, max, true)
}

fn post_with(agent: &ureq::Agent, url: &str, headers: &[(&str, &str)], body: &str, max: u64, truncate: bool) -> Result<Reply, String> {
    let mut request = agent.post(url).header("Content-Type", "application/json");
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let mut response = request.send(body.as_bytes()).map_err(|why| format!("couldn't reach {url} ({why})"))?;
    let status = response.status().as_u16();
    let body = if truncate { read_truncated(response.body_mut(), max)? } else { read_capped(response.body_mut(), max)? };
    Ok(Reply { status, body })
}

/// A short, single-line piece of what a server said, for an error message.
pub(super) fn excerpt(text: &str) -> String {
    let line: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut short: String = line.chars().take(240).collect();
    if line.chars().count() > 240 {
        short.push('…');
    }
    short
}

/// The message of an error body: `{"error": …}`, `{"detail": …}`, or the text itself.
pub(super) fn error_text(body: &str) -> String {
    let value: Option<serde_json::Value> = serde_json::from_str(body).ok();
    let found = value.as_ref().and_then(|value| {
        ["error", "detail"].iter().find_map(|key| value.get(*key)).map(|inner| inner.as_str().map_or_else(|| inner.to_string(), str::to_string))
    });
    excerpt(&found.unwrap_or_else(|| body.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_addresses_of_this_computer_are_accepted_and_a_name_is_rewritten() {
        assert_eq!(loopback_base("http://127.0.0.1:11434/"), Ok("http://127.0.0.1:11434".into()));
        assert_eq!(loopback_base("http://localhost:11434"), Ok("http://127.0.0.1:11434".into()));
        for bad in [
            "http://192.0.2.1:11434",
            "https://127.0.0.1:11434",
            "http://127.0.0.1",
            "http://evil@127.0.0.1:1",
            "http://127.0.0.1:1/x/y",
            "http://127.0.0.1.evil.test:1",
            "http://[::1]:1?x=1",
        ] {
            assert!(loopback_base(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn an_error_body_is_shown_short_and_on_one_line() {
        assert_eq!(error_text(r#"{"detail":"No valid\ndocuments"}"#), "No valid documents");
        assert_eq!(error_text(r#"{"error":"nope"}"#), "nope");
        assert!(error_text(&"x".repeat(1000)).chars().count() <= 241);
    }
}
