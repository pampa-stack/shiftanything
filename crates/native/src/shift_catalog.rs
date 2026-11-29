//! Startup choice of the verified-apps list (#10): the signed file online, the verified copy on
//! disk, or the list built into the app. The checks live in `artcraft_launcher_core::shift_catalog`.
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use artcraft_launcher_core::hosted_catalog::MAX_SIGNATURE_BYTES;
use artcraft_launcher_core::shift_catalog::{
    ASSET_URL, Active, Catalog, Date, MAX_BODY_BYTES, RELEASE_ASSET_PREFIX, Reject, Source, VerifyingKey, pinned_key, verify,
};

use crate::hosted_catalog::read_capped;
use crate::http::Http;
use crate::paths::{Paths, write_atomic};

/// The whole startup wait: download and checks together. Past it the app starts with what it has.
pub const STARTUP_BUDGET: Duration = Duration::from_secs(3);

/// What the download step returns: the file, `None` when it is not published, or an error.
pub type Fetch = Box<dyn FnOnce() -> Result<Option<Vec<u8>>, String> + Send>;

pub fn cache_path(paths: &Paths) -> std::path::PathBuf {
    paths.feed_cache().with_file_name("shift-catalog-v1.signed")
}

/// Today's civil date (UTC), for the «list is N days old» notice.
pub fn today() -> Option<Date> {
    let (year, month, day) = artcraft_launcher_core::time::civil_from_unix(crate::now());
    Date::new(i16::try_from(year).ok()?, i8::try_from(month).ok()?, i8::try_from(day).ok()?).ok()
}

/// The real download: the project's `catalogo` release, within `budget`.
pub fn release_fetch(budget: Duration) -> Fetch {
    Box::new(move || {
        let http = Http::new()?;
        http.get_release_asset(ASSET_URL, RELEASE_ASSET_PREFIX, MAX_BODY_BYTES + MAX_SIGNATURE_BYTES + 1, budget)
    })
}

/// The list this run uses. Order: newest valid of (online file, verified cache), else `bundled`.
/// The online file must beat the best list already seen, so nothing goes back in time.
pub fn choose(
    cache: &Path,
    bundled: &Catalog,
    key: Result<VerifyingKey, Reject>,
    fetch: Option<Fetch>,
    budget: Duration,
) -> (Catalog, Source, Option<Reject>) {
    let key = match key {
        Ok(key) => key,
        Err(why) => return (bundled.clone(), Source::Bundled, Some(why)),
    };
    let saved = read_capped(cache, MAX_BODY_BYTES + MAX_SIGNATURE_BYTES + 1)
        .and_then(|bytes| verify(&bytes, &key, &bundled.baseline()).ok().map(|catalog| (catalog, bytes)));
    let baseline = saved.as_ref().map_or_else(|| bundled.baseline(), |(catalog, _)| catalog.baseline());
    let mut reason = None;
    let mut online = None;
    match fetch {
        None => reason = Some(Reject::Network),
        Some(fetch) => {
            let (sender, receiver) = mpsc::channel();
            // The thread is detached on purpose: past the budget the app starts without it.
            std::thread::spawn(move || {
                let _ = sender.send(fetch());
            });
            match receiver.recv_timeout(budget) {
                Ok(Ok(Some(bytes))) => match verify(&bytes, &key, &baseline) {
                    Ok(catalog) => online = Some((catalog, bytes)),
                    Err(why) => {
                        log::warn!("verified-apps list refused: {why:?}");
                        reason = Some(why);
                    }
                },
                Ok(Ok(None)) => reason = Some(Reject::NotPublished),
                Ok(Err(why)) => {
                    log::warn!("verified-apps list not downloaded: {why}");
                    reason = Some(Reject::Network);
                }
                Err(_) => reason = Some(Reject::Network),
            }
        }
    }
    if let Some((catalog, bytes)) = online {
        // Read the saved copy again just before writing: another run may have saved a newer one meanwhile.
        let current = read_capped(cache, MAX_BODY_BYTES + MAX_SIGNATURE_BYTES + 1).and_then(|bytes| verify(&bytes, &key, &bundled.baseline()).ok());
        if current.is_none_or(|current| current.sequence < catalog.sequence)
            && let Err(why) = write_atomic(cache, &bytes)
        {
            log::warn!("could not save the verified-apps list: {why}");
        }
        return (catalog, Source::Remote, None);
    }
    match saved {
        Some((catalog, _)) => (catalog, Source::Cache, reason),
        None => (bundled.clone(), Source::Bundled, reason),
    }
}

/// `choose` with the compiled-in key and the real download, shaped for the interface.
pub fn load_at_startup(
    paths: &Paths,
    bundled: &Catalog,
    platform: Option<(&str, &str)>,
    today: Option<Date>,
    known: impl Fn(&str) -> bool,
) -> Active {
    let key = pinned_key();
    let fetch = key.is_ok().then(|| release_fetch(STARTUP_BUDGET));
    let (catalog, source, reason) = choose(&cache_path(paths), bundled, key, fetch, STARTUP_BUDGET);
    Active::new(&catalog, source, reason, platform, today, known)
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use base64::{Engine, engine::general_purpose::STANDARD};
    use ed25519_dalek::{Signer, SigningKey};

    use super::*;

    // Test-only keys, made inside the test run.
    fn key() -> SigningKey {
        SigningKey::from_bytes(&[9; 32])
    }

    fn file_with(key: &SigningKey, sequence: u64, ids: &[&str]) -> Vec<u8> {
        let list = ids.iter().map(|id| format!("\"{id}\"")).collect::<Vec<_>>().join(",");
        let body = format!(
            r#"{{"format":1,"sequence":{sequence},"date":"2026-12-04","verified_platforms":{{"linux":{{"x64":[{list}]}}}},"counts":{{"linux":{{"x64":{}}}}}}}"#,
            ids.len()
        );
        let mut file = STANDARD.encode(key.sign(body.as_bytes()).to_bytes()).into_bytes();
        file.push(b'\n');
        file.extend_from_slice(body.as_bytes());
        file
    }

    fn signed(sequence: u64, ids: &[&str]) -> Vec<u8> {
        file_with(&key(), sequence, ids)
    }

    fn bundled(sequence: u64) -> Catalog {
        let edition = format!(r#"{{"sequence":{sequence},"date":"2026-11-29","file_sha256":"embedded"}}"#);
        Catalog::bundled(r#"{"linux":{"x64":["old"]}}"#, &edition).unwrap()
    }

    fn pick(
        cache: &Path,
        bundled: &Catalog,
        key: Result<VerifyingKey, Reject>,
        file: Result<Option<Vec<u8>>, String>,
    ) -> (Catalog, Source, Option<Reject>) {
        choose(cache, bundled, key, Some(Box::new(move || file)), Duration::from_secs(2))
    }

    fn ids(catalog: &Catalog) -> Vec<&str> {
        catalog.verified["linux"]["x64"].iter().map(String::as_str).collect()
    }

    #[test]
    fn a_newer_valid_file_wins_and_is_saved_for_the_next_run() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("list");
        let ok = key().verifying_key();
        let (catalog, source, reason) = pick(&cache, &bundled(1), Ok(ok), Ok(Some(signed(5, &["new"]))));
        assert_eq!((source, reason, ids(&catalog)), (Source::Remote, None, vec!["new"]));
        // Offline next time: the saved copy is checked again and used.
        let (catalog, source, reason) = pick(&cache, &bundled(1), Ok(ok), Err("offline".into()));
        assert_eq!((source, reason, ids(&catalog)), (Source::Cache, Some(Reject::Network), vec!["new"]));
    }

    #[test]
    fn a_broken_or_foreign_signature_keeps_the_saved_copy_then_the_bundled_list() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("list");
        let ok = key().verifying_key();
        let foreign = file_with(&SigningKey::from_bytes(&[3; 32]), 9, &["evil"]);
        let (catalog, source, reason) = pick(&cache, &bundled(1), Ok(ok), Ok(Some(foreign.clone())));
        assert_eq!((source, reason, ids(&catalog)), (Source::Bundled, Some(Reject::BadSignature), vec!["old"]));
        assert!(!cache.exists(), "a refused file is never saved");
        pick(&cache, &bundled(1), Ok(ok), Ok(Some(signed(5, &["good"]))));
        let (catalog, source, reason) = pick(&cache, &bundled(1), Ok(ok), Ok(Some(foreign)));
        assert_eq!((source, reason, ids(&catalog)), (Source::Cache, Some(Reject::BadSignature), vec!["good"]));
        let mut truncated = signed(9, &["cut"]);
        truncated.truncate(truncated.len() - 12);
        let (catalog, source, _) = pick(&cache, &bundled(1), Ok(ok), Ok(Some(truncated)));
        assert_eq!((source, ids(&catalog)), (Source::Cache, vec!["good"]));
    }

    #[test]
    fn nothing_goes_back_in_time_not_even_below_the_bundled_list() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("list");
        let ok = key().verifying_key();
        pick(&cache, &bundled(1), Ok(ok), Ok(Some(signed(7, &["seven"]))));
        let before = std::fs::read(&cache).unwrap();
        let (catalog, source, reason) = pick(&cache, &bundled(1), Ok(ok), Ok(Some(signed(6, &["six"]))));
        assert_eq!((source, reason, ids(&catalog)), (Source::Cache, Some(Reject::Older), vec!["seven"]));
        assert_eq!(std::fs::read(&cache).unwrap(), before, "the saved copy is untouched");
        // The app itself carries a newer list than the file online (and than an older saved copy).
        let (catalog, source, reason) = pick(&cache, &bundled(8), Ok(ok), Ok(Some(signed(6, &["six"]))));
        assert_eq!((source, reason, ids(&catalog)), (Source::Bundled, Some(Reject::Older), vec!["old"]));
        // Same number, other bytes: refused. Same number, same bytes: fine.
        let (_, _, reason) = pick(&cache, &bundled(1), Ok(ok), Ok(Some(signed(7, &["other"]))));
        assert_eq!(reason, Some(Reject::SameSequenceDifferentBytes));
        let (_, source, reason) = pick(&cache, &bundled(1), Ok(ok), Ok(Some(signed(7, &["seven"]))));
        assert_eq!((source, reason), (Source::Remote, None));
    }

    #[test]
    fn a_slower_run_does_not_overwrite_a_newer_saved_copy() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("list");
        let ok = key().verifying_key();
        let newer = signed(7, &["seven"]);
        let cache_path = cache.clone();
        let newer_for_race = newer.clone();
        // This run found sequence 5 online; while it works, another run saves sequence 7.
        let fetch: Fetch = Box::new(move || {
            std::fs::write(&cache_path, &newer_for_race).unwrap();
            Ok(Some(signed(5, &["five"])))
        });
        let (catalog, source, _) = choose(&cache, &bundled(1), Ok(ok), Some(fetch), Duration::from_secs(2));
        assert_eq!((source, ids(&catalog)), (Source::Remote, vec!["five"]));
        assert_eq!(std::fs::read(&cache).unwrap(), newer, "the newer saved copy stays");
    }

    #[test]
    fn a_tampered_or_oversized_saved_copy_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("list");
        let ok = key().verifying_key();
        let mut file = signed(5, &["new"]);
        let last = file.len() - 3;
        file[last] ^= 1;
        std::fs::write(&cache, &file).unwrap();
        let (catalog, source, _) = pick(&cache, &bundled(1), Ok(ok), Err("offline".into()));
        assert_eq!((source, ids(&catalog)), (Source::Bundled, vec!["old"]));
        std::fs::write(&cache, vec![b'a'; MAX_BODY_BYTES + MAX_SIGNATURE_BYTES + 2]).unwrap();
        let (catalog, source, _) = pick(&cache, &bundled(1), Ok(ok), Err("offline".into()));
        assert_eq!((source, ids(&catalog)), (Source::Bundled, vec!["old"]));
        std::fs::write(&cache, b"not a list").unwrap();
        let (catalog, source, reason) = pick(&cache, &bundled(1), Ok(ok), Ok(None));
        assert_eq!((source, reason, ids(&catalog)), (Source::Bundled, Some(Reject::NotPublished), vec!["old"]));
    }

    #[test]
    fn without_a_configured_key_nothing_is_downloaded() {
        let dir = tempfile::tempdir().unwrap();
        let called = Arc::new(AtomicBool::new(false));
        let seen = called.clone();
        let fetch: Fetch = Box::new(move || {
            seen.store(true, Ordering::SeqCst);
            Ok(None)
        });
        let (catalog, source, reason) =
            choose(&dir.path().join("list"), &bundled(1), Err(Reject::KeyNotConfigured), Some(fetch), Duration::from_secs(1));
        assert_eq!((source, reason, ids(&catalog)), (Source::Bundled, Some(Reject::KeyNotConfigured), vec!["old"]));
        assert!(!called.load(Ordering::SeqCst));
    }

    #[test]
    fn a_stalled_network_costs_at_most_the_budget() {
        let dir = tempfile::tempdir().unwrap();
        let fetch: Fetch = Box::new(|| {
            std::thread::sleep(Duration::from_secs(5));
            Ok(None)
        });
        let started = std::time::Instant::now();
        let (_, source, reason) = choose(&dir.path().join("list"), &bundled(1), Ok(key().verifying_key()), Some(fetch), Duration::from_millis(300));
        assert!(started.elapsed() < Duration::from_secs(2), "start-up did not wait for the stalled download");
        assert_eq!((source, reason), (Source::Bundled, Some(Reject::Network)));
    }

    /// A one-shot HTTP server on loopback: answers the next request with `answer`, a closure of the request line.
    fn serve(answers: Vec<String>) -> (String, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            for answer in answers {
                let Ok((mut stream, _)) = listener.accept() else { return };
                let mut buffer = [0; 2048];
                let _ = stream.read(&mut buffer);
                let _ = stream.write_all(answer.as_bytes());
            }
        });
        (base, handle)
    }

    fn ok_body(body: &str) -> String {
        format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
    }

    #[test]
    fn the_release_download_is_pinned_bounded_and_follows_one_redirect_to_the_cdn_only() {
        let http = Http::new().unwrap();
        let budget = Duration::from_secs(2);
        let (base, server) = serve(vec![ok_body("hello")]);
        let url = format!("{base}shift-catalog-v1.signed");
        assert_eq!(http.get_release_asset(&url, &base, 64, budget).unwrap().as_deref(), Some(b"hello".as_slice()));
        server.join().unwrap();
        // Over the cap: refused from the announced length.
        let (base, server) = serve(vec![ok_body("hello")]);
        assert!(http.get_release_asset(&format!("{base}f.signed"), &base, 4, budget).is_err());
        server.join().unwrap();
        // Not published.
        let (base, server) = serve(vec!["HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into()]);
        assert_eq!(http.get_release_asset(&format!("{base}f.signed"), &base, 64, budget).unwrap(), None);
        server.join().unwrap();
        // A redirect to another host is refused; to a loopback fixture it is followed once.
        let (base, server) =
            serve(vec!["HTTP/1.1 302 Found\r\nLocation: https://evil.example/x\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into()]);
        assert!(http.get_release_asset(&format!("{base}f.signed"), &base, 64, budget).unwrap_err().contains("outside"));
        server.join().unwrap();
        let (target, second) = serve(vec![ok_body("moved")]);
        let (base, first) = serve(vec![format!("HTTP/1.1 302 Found\r\nLocation: {target}blob\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")]);
        assert_eq!(http.get_release_asset(&format!("{base}f.signed"), &base, 64, budget).unwrap().as_deref(), Some(b"moved".as_slice()));
        first.join().unwrap();
        second.join().unwrap();
        // Only the fixed prefix and a plain file name are accepted.
        for url in
            ["https://example.org/f.signed", "http://127.0.0.1:1/a/b", "http://127.0.0.1:1/../f", "http://127.0.0.1:1/f?x=1", "http://127.0.0.1:1/"]
        {
            assert!(http.get_release_asset(url, "http://127.0.0.1:1/", 64, budget).is_err(), "{url}");
        }
        assert!(http.get_release_asset("http://127.0.0.1:1/f.signed", RELEASE_ASSET_PREFIX, 64, budget).is_err());
    }
}
