//! Startup choice of the verified-apps list (#10) and of its cards (#81): the signed file online, the
//! verified copy on disk, or the list built into the app. The checks live in `artcraft_launcher_core::shift_catalog`.
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use artcraft_launcher_core::hosted_catalog::MAX_SIGNATURE_BYTES;
use artcraft_launcher_core::shift_catalog::{
    Active, Baseline, Catalog, Date, Format, MAX_BODY_BYTES, RELEASE_ASSET_PREFIX, Reject, Source, VerifyingKey, pinned_key, verify_as,
};

use crate::hosted_catalog::read_capped;
use crate::http::Http;
use crate::paths::{Paths, write_atomic};

/// How long the start-up waits for the download and the checks together. Past it the app starts with what it has.
pub const STARTUP_BUDGET: Duration = Duration::from_secs(3);
/// How long the download itself may take, in its own thread. A file that arrives after the start-up wait is
/// still checked and saved, for the next start: a slow line would otherwise never get a file of about 1 MB.
pub const DOWNLOAD_BUDGET: Duration = Duration::from_secs(20);
const MAX_FILE_BYTES: usize = MAX_BODY_BYTES + MAX_SIGNATURE_BYTES + 1;

/// What the download step returns: the file, `None` when it is not published, or an error.
pub type Fetch = Box<dyn FnOnce() -> Result<Option<Vec<u8>>, String> + Send>;
type Fetched = Result<Option<Vec<u8>>, String>;

pub fn cache_path_for(paths: &Paths, format: Format) -> PathBuf {
    paths.feed_cache().with_file_name(format.file_name())
}

pub fn cache_path(paths: &Paths) -> PathBuf {
    cache_path_for(paths, Format::V1)
}

/// Today's civil date (UTC), for the «list is N days old» notice.
pub fn today() -> Option<Date> {
    let (year, month, day) = artcraft_launcher_core::time::civil_from_unix(crate::now());
    Date::new(i16::try_from(year).ok()?, i8::try_from(month).ok()?, i8::try_from(day).ok()?).ok()
}

/// The real download: the project's `catalogo` release, within `budget`.
pub fn release_fetch(format: Format, budget: Duration) -> Fetch {
    Box::new(move || {
        let http = Http::new()?;
        http.get_release_asset(format.url(), RELEASE_ASSET_PREFIX, MAX_FILE_BYTES, budget)
    })
}

/// What a run needs to check and save a file: the same for the start-up and for a file that comes late.
#[derive(Clone)]
struct Keeper {
    format: Format,
    cache: PathBuf,
    key: VerifyingKey,
    bundled: Baseline,
    today: Option<Date>,
}

impl Keeper {
    fn saved(&self) -> Option<(Catalog, Vec<u8>)> {
        let bytes = read_capped(&self.cache, MAX_FILE_BYTES)?;
        verify_as(self.format, &bytes, &self.key, &self.bundled, self.today).ok().map(|catalog| (catalog, bytes))
    }

    /// Writes the file unless a run that was quicker already saved a newer one (the copy is read again just before).
    /// Only one run writes at a time: a run that finds another one writing does not wait and does not write (the other
    /// run saves its own file, and the next start downloads again), so two starts together cannot put an older file
    /// over a newer one between the read and the write.
    fn save(&self, bytes: &[u8], sequence: u64) {
        if let Some(folder) = self.cache.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        let Some(_writing) = WriteLock::take(&self.cache.with_extension("lock")) else {
            log::info!("another run is saving the verified-apps list: not saving it twice");
            return;
        };
        if self.saved().is_none_or(|(current, _)| current.sequence < sequence)
            && let Err(why) = write_atomic(&self.cache, bytes)
        {
            log::warn!("could not save the verified-apps list: {why}");
        }
    }

    /// A file that arrived after the start-up stopped waiting: it is held to the same rules, then saved for the next start.
    fn late(&self, fetched: Fetched) {
        let Ok(Some(bytes)) = fetched else { return };
        let baseline = self.saved().map_or_else(|| self.bundled.clone(), |(catalog, _)| catalog.baseline());
        if let Ok(catalog) = verify_as(self.format, &bytes, &self.key, &baseline, self.today) {
            self.save(&bytes, catalog.sequence);
        }
    }
}

/// A file created with `create_new`, removed when dropped. One left behind by a run that was killed is taken over after a minute.
struct WriteLock(PathBuf);

impl WriteLock {
    const STALE_AFTER: Duration = Duration::from_secs(60);

    fn take(path: &Path) -> Option<Self> {
        for _ in 0..2 {
            match std::fs::OpenOptions::new().write(true).create_new(true).open(path) {
                Ok(_) => return Some(Self(path.to_path_buf())),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    let age = std::fs::metadata(path).and_then(|found| found.modified()).ok().and_then(|at| at.elapsed().ok());
                    if age.is_none_or(|age| age < Self::STALE_AFTER) {
                        return None;
                    }
                    let _ = std::fs::remove_file(path);
                }
                Err(_) => return None,
            }
        }
        None
    }
}

impl Drop for WriteLock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

enum Slot {
    Waiting,
    Done(Fetched),
    Abandoned,
}

/// Runs the download in its own thread and waits for it at most `wait`. A result that comes later is handed to `late`.
fn run(fetch: Fetch, wait: Duration, late: Keeper) -> Option<Fetched> {
    let shared = Arc::new((Mutex::new(Slot::Waiting), Condvar::new()));
    let theirs = shared.clone();
    // The thread is detached on purpose: past the wait the app starts without it.
    std::thread::spawn(move || {
        let fetched = fetch();
        let (slot, ready) = &*theirs;
        let Ok(mut slot) = slot.lock() else { return };
        if matches!(*slot, Slot::Abandoned) {
            drop(slot);
            late.late(fetched);
        } else {
            *slot = Slot::Done(fetched);
            ready.notify_one();
        }
    });
    let (slot, ready) = &*shared;
    let Ok(guard) = slot.lock() else { return None };
    let Ok((mut guard, _)) = ready.wait_timeout_while(guard, wait, |slot| matches!(slot, Slot::Waiting)) else { return None };
    match std::mem::replace(&mut *guard, Slot::Abandoned) {
        Slot::Done(fetched) => Some(fetched),
        _ => None,
    }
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
    choose_as(Format::V1, cache, bundled, key, fetch, budget, None)
}

pub fn choose_as(
    format: Format,
    cache: &Path,
    bundled: &Catalog,
    key: Result<VerifyingKey, Reject>,
    fetch: Option<Fetch>,
    wait: Duration,
    today: Option<Date>,
) -> (Catalog, Source, Option<Reject>) {
    let key = match key {
        Ok(key) => key,
        Err(why) => return (bundled.clone(), Source::Bundled, Some(why)),
    };
    let keeper = Keeper { format, cache: cache.to_path_buf(), key, bundled: bundled.baseline(), today };
    let saved = keeper.saved();
    let baseline = saved.as_ref().map_or_else(|| bundled.baseline(), |(catalog, _)| catalog.baseline());
    let mut reason = None;
    let mut online = None;
    match fetch {
        None => reason = Some(Reject::Network),
        Some(fetch) => match run(fetch, wait, keeper.clone()) {
            Some(Ok(Some(bytes))) => match verify_as(format, &bytes, &keeper.key, &baseline, today) {
                Ok(catalog) => online = Some((catalog, bytes)),
                Err(why) => {
                    log::warn!("verified-apps list refused: {why:?}");
                    reason = Some(why);
                }
            },
            Some(Ok(None)) => reason = Some(Reject::NotPublished),
            Some(Err(why)) => {
                log::warn!("verified-apps list not downloaded: {why}");
                reason = Some(Reject::Network);
            }
            None => reason = Some(Reject::Network),
        },
    }
    if let Some((catalog, bytes)) = online {
        keeper.save(&bytes, catalog.sequence);
        return (catalog, Source::Remote, None);
    }
    match saved {
        Some((catalog, _)) => (catalog, Source::Cache, reason),
        None => (bundled.clone(), Source::Bundled, reason),
    }
}

/// `choose_as` with the compiled-in key and the real download, shaped for the interface.
pub fn load_at_startup(
    format: Format,
    paths: &Paths,
    bundled: &Catalog,
    platform: Option<(&str, &str)>,
    today: Option<Date>,
    known: impl Fn(&str) -> bool,
) -> (Active, Catalog) {
    let key = pinned_key();
    let fetch = key.is_ok().then(|| release_fetch(format, DOWNLOAD_BUDGET));
    let (catalog, source, reason) = choose_as(format, &cache_path_for(paths, format), bundled, key, fetch, STARTUP_BUDGET, today);
    (Active::new(&catalog, source, reason, platform, today, known), catalog)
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

    fn signed_v2(sequence: u64, date: &str, ids: &[&str]) -> Vec<u8> {
        let list = ids.iter().map(|id| format!("\"{id}\"")).collect::<Vec<_>>().join(",");
        let body = format!(
            r#"{{"format":2,"sequence":{sequence},"date":"{date}","verified_platforms":{{"linux":{{"x64":[{list}]}}}},"counts":{{"linux":{{"x64":{}}}}},"cards":[{{"id":"card-a"}}],"card_count":1}}"#,
            ids.len()
        );
        let mut file = STANDARD.encode(key().sign(body.as_bytes()).to_bytes()).into_bytes();
        file.push(b'\n');
        file.extend_from_slice(body.as_bytes());
        file
    }

    fn bundled_v2(sequence: u64) -> Catalog {
        let edition = format!(r#"{{"sequence":1,"date":"2026-11-29","file_sha256":"embedded","v2":{{"sequence":{sequence},"date":"2026-11-29"}}}}"#);
        Catalog::bundled_v2(r#"{"linux":{"x64":["old"]}}"#, &edition).unwrap()
    }

    fn pick_v2(cache: &Path, bundled: &Catalog, file: Fetched) -> (Catalog, Source, Option<Reject>) {
        let today = Date::new(2026, 12, 4).ok();
        choose_as(Format::V2, cache, bundled, Ok(key().verifying_key()), Some(Box::new(move || file)), Duration::from_secs(2), today)
    }

    #[test]
    fn a_v2_file_brings_its_cards_and_is_saved_under_its_own_name() {
        let dir = tempfile::tempdir().unwrap();
        let cache = cache_path_for(&Paths::under(dir.path()), Format::V2);
        assert!(cache.ends_with("shift-catalog-v2.signed") && !cache.ends_with("shift-catalog-v1.signed"));
        let (catalog, source, reason) = pick_v2(&cache, &bundled_v2(2026112901), Ok(Some(signed_v2(2026120401, "2026-12-04", &["new"]))));
        assert_eq!((source, reason, catalog.cards.len()), (Source::Remote, None, 1));
        let (catalog, source, reason) = pick_v2(&cache, &bundled_v2(2026112901), Err("offline".into()));
        assert_eq!((source, reason, catalog.cards.len()), (Source::Cache, Some(Reject::Network), 1), "the saved copy keeps its cards");
        let (_, source, reason) = pick_v2(&cache, &bundled_v2(2026112901), Ok(Some(signed_v2(2026120400, "2026-12-04", &["older"]))));
        assert_eq!((source, reason), (Source::Cache, Some(Reject::Older)));
        let (_, source, reason) = pick_v2(&cache, &bundled_v2(2026112901), Ok(Some(signed(5, &["v1-file"]))));
        assert_eq!((source, reason), (Source::Cache, Some(Reject::UnsupportedFormat)), "a v1 file is not taken for a v2 file");
    }

    #[test]
    fn a_file_that_arrives_after_the_wait_is_saved_for_the_next_start() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("list");
        let late = signed(5, &["late"]);
        let fetch: Fetch = Box::new(move || {
            std::thread::sleep(Duration::from_millis(500));
            Ok(Some(late))
        });
        let (catalog, source, reason) = choose(&cache, &bundled(1), Ok(key().verifying_key()), Some(fetch), Duration::from_millis(100));
        assert_eq!((source, reason, ids(&catalog)), (Source::Bundled, Some(Reject::Network), vec!["old"]), "this start did not wait for it");
        let started = std::time::Instant::now();
        while !cache.exists() && started.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(50));
        }
        let (catalog, source, _) = pick(&cache, &bundled(1), Ok(key().verifying_key()), Err("offline".into()));
        assert_eq!((source, ids(&catalog)), (Source::Cache, vec!["late"]), "the next start finds it");
    }

    #[test]
    fn a_late_file_is_held_to_the_same_rules() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("list");
        pick(&cache, &bundled(1), Ok(key().verifying_key()), Ok(Some(signed(7, &["seven"]))));
        let before = std::fs::read(&cache).unwrap();
        for late in [signed(6, &["older"]), signed(7, &["same-number-other-bytes"]), file_with(&SigningKey::from_bytes(&[3; 32]), 9, &["foreign"])] {
            let fetch: Fetch = Box::new(move || {
                std::thread::sleep(Duration::from_millis(300));
                Ok(Some(late))
            });
            choose(&cache, &bundled(1), Ok(key().verifying_key()), Some(fetch), Duration::from_millis(50));
            std::thread::sleep(Duration::from_millis(600));
            assert_eq!(std::fs::read(&cache).unwrap(), before, "a late file that does not pass changes nothing");
        }
    }

    #[test]
    fn two_starts_together_do_not_write_over_each_other_and_a_stale_lock_is_taken_over() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("list.signed");
        let lock = cache.with_extension("lock");
        let key = key().verifying_key();
        let keeper = Keeper { format: Format::V1, cache: cache.clone(), key, bundled: bundled(1).baseline(), today: None };
        // Another run is writing: this one does not write and does not wait.
        std::fs::write(&lock, b"").unwrap();
        keeper.save(&signed(5, &["five"]), 5);
        assert!(!cache.exists(), "a run that finds the lock taken leaves the writing to the other one");
        assert!(lock.exists(), "and does not remove the other run's lock");
        // A lock left by a run that was killed is taken over after a minute.
        let old = std::time::SystemTime::now() - Duration::from_secs(120);
        std::fs::OpenOptions::new().write(true).open(&lock).unwrap().set_modified(old).unwrap();
        keeper.save(&signed(5, &["five"]), 5);
        assert!(cache.exists() && !lock.exists(), "the stale lock is replaced, used and removed");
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
