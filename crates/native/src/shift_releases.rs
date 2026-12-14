//! The signed file of GitHub releases (#661), kept on disk and asked before the GitHub API.
//!
//! [`ReleaseFeed`] downloads `shift-releases-v1.signed` the way the verified-apps list is
//! (`crate::shift_catalog`): checked against the pinned key, saved, and renewed once it is more than
//! [`REFRESH_AFTER`] old. [`FeedSource`] puts it in front of another [`ReleaseSource`]: an app the
//! file holds is answered from it, anything else (or any trouble with the file) goes to the source
//! behind, which asks GitHub as before. The checks live in `artcraft_launcher_core::shift_releases`;
//! Every [`REFRESH_AFTER`] only the small index (`shift-releases-v1.indice.json`) is downloaded: with the sequence the saved
//! file already has, nothing else is; with a higher one the gzip is downloaded, unpacked under a cap and checked against the
//! index's sha256 and size, then verified like any file. The index is not signed, only a hint: any trouble with it or the gzip
//! leads to the `.signed` file itself, as before. Receipts, digests and the choice of package are untouched, because the file is read by the same
//! parsers as the API's answer.

use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use artcraft_launcher_core::protocol::{LatestRelease, Source, VersionTrack};
use artcraft_launcher_core::release::{self, Release, ReleaseQuery};
use artcraft_launcher_core::shift_catalog::{RELEASE_ASSET_PREFIX, VerifyingKey, pinned_key};
use artcraft_launcher_core::shift_releases::{ASSET_URL, Feed, GZIP_URL, INDEX_URL, MAX_BODY_BYTES, MAX_FILE_BYTES, verify};

use crate::hosted_catalog::read_capped;
use crate::http::Http;
use crate::paths::{Paths, write_atomic};
use crate::source::{Answer, ReleaseSource, has_named_channel, has_own_route};

/// A saved file older than this is downloaded again.
pub const REFRESH_AFTER: i64 = 6 * 60 * 60;
/// After a download that gave nothing usable, the next try waits this long.
const RETRY_AFTER: i64 = 10 * 60;
/// The download is not worth a long wait: GitHub's API is the way out.
const DOWNLOAD_BUDGET: Duration = Duration::from_secs(10);

/// What the index is allowed to weigh.
const MAX_INDEX_BYTES: usize = 4096;
const INDEX_SCHEMA: &str = "shift-releases-indice-v1";

/// The three files beside each other in the `catalogo` release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Index,
    Gzip,
    Signed,
}

type Download = Box<dyn Fn(Part) -> Result<Option<Vec<u8>>, String> + Send + Sync>;

/// What the index says about the `.signed` file. It is only a hint.
#[derive(serde::Deserialize)]
struct Index {
    schema: String,
    sequence: u64,
    sha256: String,
    bytes: u64,
}

impl Index {
    fn parse(bytes: &[u8]) -> Option<Self> {
        let index: Self = serde_json::from_slice(bytes).ok()?;
        let hex = index.sha256.len() == 64 && index.sha256.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        (index.schema == INDEX_SCHEMA && hex && index.bytes <= MAX_BODY_BYTES as u64).then_some(index)
    }
}

/// The bytes inside `gzip`, refused when they are more than `max` (a bomb) or are not what the index says.
fn unpack(gzip: &[u8], index: &Index, max: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(gzip).take(max as u64 + 1).read_to_end(&mut bytes).map_err(|why| format!("not a gzip ({why})"))?;
    if bytes.len() > max {
        return Err(format!("unpacks to more than {max} bytes"));
    }
    if bytes.len() as u64 != index.bytes || format!("{:x}", Sha256::digest(&bytes)) != index.sha256 {
        return Err("is not what the index says".into());
    }
    Ok(bytes)
}

struct Loaded {
    feed: Arc<Feed>,
    /// When the file was downloaded (Unix seconds), from its modification time once saved.
    fetched_at: i64,
}

#[derive(Default)]
struct State {
    loaded: Option<Loaded>,
    disk_read: bool,
    last_try: Option<i64>,
}

pub struct ReleaseFeed {
    cache: PathBuf,
    /// The highest `sequence` accepted so far, kept apart from the file so deleting the file
    /// does not let an older one in.
    sequence: PathBuf,
    key: VerifyingKey,
    download: Download,
    now: fn() -> i64,
    state: Mutex<State>,
    /// One download at a time; the others wait for its result instead of asking GitHub.
    turn: Mutex<()>,
}

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ReleaseFeed {
    /// The real one: the project's `catalogo` release and the compiled-in key. `None` when the key
    /// is not usable, so the app asks GitHub only.
    pub fn new(paths: &Paths, http: Http) -> Option<Self> {
        let key = pinned_key().ok()?;
        let cache = paths.feed_cache().with_file_name("shift-releases-v1.signed");
        let download: Download = Box::new(move |part| {
            let (url, max) = match part {
                Part::Index => (INDEX_URL, MAX_INDEX_BYTES),
                Part::Gzip => (GZIP_URL, MAX_BODY_BYTES),
                Part::Signed => (ASSET_URL, MAX_FILE_BYTES),
            };
            http.get_release_asset(url, RELEASE_ASSET_PREFIX, max, DOWNLOAD_BUDGET)
        });
        Some(Self::with(cache, key, download, crate::now))
    }

    fn with(cache: PathBuf, key: VerifyingKey, download: Download, now: fn() -> i64) -> Self {
        let sequence = cache.with_extension("sequence");
        Self { cache, sequence, key, download, now, state: Mutex::new(State::default()), turn: Mutex::new(()) }
    }

    fn last_sequence(&self) -> u64 {
        std::fs::read_to_string(&self.sequence).ok().and_then(|text| text.trim().parse().ok()).unwrap_or(0)
    }

    /// The saved file, if it still passes every check. Its age is that of the file on disk, which
    /// is stamped with the same clock that decides ([`Self::renew`]); a date in the future (the
    /// clock went back) counts as old, so the file is downloaded again.
    fn read_disk(&self, now: i64) -> Option<Loaded> {
        let bytes = read_capped(&self.cache, MAX_FILE_BYTES)?;
        let feed = verify(&bytes, &self.key, self.last_sequence(), now).ok()?;
        let saved = std::fs::metadata(&self.cache).and_then(|m| m.modified()).ok()?;
        let fetched_at = saved.duration_since(std::time::UNIX_EPOCH).ok().and_then(|d| i64::try_from(d.as_secs()).ok())?;
        let fetched_at = if fetched_at > now { 0 } else { fetched_at };
        Some(Loaded { feed: Arc::new(feed), fetched_at })
    }

    fn with_disk<'a>(&self, state: &'a mut State, now: i64) -> &'a mut State {
        if !state.disk_read {
            state.disk_read = true;
            state.loaded = self.read_disk(now);
        }
        state
    }

    /// The file in memory when it is younger than [`REFRESH_AFTER`] and not expired.
    fn fresh(&self, now: i64) -> Option<Arc<Feed>> {
        let mut state = locked(&self.state);
        let loaded = self.with_disk(&mut state, now).loaded.as_ref()?;
        (now - loaded.fetched_at < REFRESH_AFTER && !loaded.feed.expired(now)).then(|| loaded.feed.clone())
    }

    /// What is saved, however old (but not expired), without any request and without waiting for
    /// one in progress: for a first paint.
    pub fn saved(&self) -> Option<Arc<Feed>> {
        let now = (self.now)();
        let mut state = self.state.try_lock().ok()?;
        let loaded = self.with_disk(&mut state, now).loaded.as_ref()?;
        (!loaded.feed.expired(now)).then(|| loaded.feed.clone())
    }

    /// The file to answer from: the saved one while it is young, otherwise a new download (one at
    /// a time, and not again for [`RETRY_AFTER`] after one that failed), otherwise the saved one
    /// while it has not expired. `None`: ask GitHub.
    pub fn current(&self) -> Option<Arc<Feed>> {
        if let Some(feed) = self.fresh((self.now)()) {
            return Some(feed);
        }
        let _turn = locked(&self.turn);
        let now = (self.now)();
        if let Some(feed) = self.fresh(now) {
            return Some(feed);
        }
        let due = locked(&self.state).last_try.is_none_or(|at| now - at >= RETRY_AFTER || at > now);
        if due {
            locked(&self.state).last_try = Some(now);
            if let Some(loaded) = self.refresh(now) {
                locked(&self.state).loaded = Some(loaded);
            }
        }
        let state = locked(&self.state);
        state.loaded.as_ref().filter(|loaded| !loaded.feed.expired(now)).map(|loaded| loaded.feed.clone())
    }

    /// A newer file, or the saved one with its hour renewed: first through the index, otherwise the `.signed` file.
    fn refresh(&self, now: i64) -> Option<Loaded> {
        let held = locked(&self.state).loaded.as_ref().filter(|loaded| !loaded.feed.expired(now)).map(|loaded| loaded.feed.clone());
        let last = self.last_sequence();
        let index = match (self.download)(Part::Index) {
            Ok(Some(bytes)) => Index::parse(&bytes),
            Ok(None) => None,
            Err(why) => {
                log::info!("the index of the signed file of releases was not downloaded: {why}");
                None
            }
        };
        if let Some(index) = index {
            if let Some(feed) = held.filter(|feed| feed.sequence == index.sequence) {
                self.renew(now);
                return Some(Loaded { feed, fetched_at: now });
            }
            if index.sequence > last {
                match self.packed(&index) {
                    Ok(bytes) => {
                        if let Some(loaded) = self.accept(&bytes, now) {
                            return Some(loaded);
                        }
                    }
                    Err(why) => log::info!("the gzip of the signed file of releases was not used: {why}"),
                }
            }
        }
        self.download_once(now)
    }

    fn packed(&self, index: &Index) -> Result<Vec<u8>, String> {
        let gzip = (self.download)(Part::Gzip)?.ok_or("it is not published")?;
        unpack(&gzip, index, MAX_BODY_BYTES)
    }

    /// The saved file is as young as the check (the time of the clock that decides): a restart must not ask again before its time.
    fn renew(&self, now: i64) {
        let when = UNIX_EPOCH + Duration::from_secs(u64::try_from(now).unwrap_or_default());
        let done = std::fs::OpenOptions::new().write(true).open(&self.cache).and_then(|file| file.set_modified(when));
        if let Err(why) = done {
            log::info!("could not renew the time of the saved file of releases: {why}");
        }
    }

    fn download_once(&self, now: i64) -> Option<Loaded> {
        let bytes = match (self.download)(Part::Signed) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                log::info!("the signed file of releases is not published");
                return None;
            }
            Err(why) => {
                log::info!("the signed file of releases was not downloaded: {why}");
                return None;
            }
        };
        self.accept(&bytes, now)
    }

    /// The checks of the signature, then the saving: the same for either way the bytes came.
    fn accept(&self, bytes: &[u8], now: i64) -> Option<Loaded> {
        let last = self.last_sequence();
        let feed = match verify(bytes, &self.key, last, now) {
            Ok(feed) => feed,
            Err(why) => {
                log::warn!("the signed file of releases was refused: {why:?}");
                return None;
            }
        };
        // The sequence first: if the file cannot be saved, nothing older gets in either.
        if feed.sequence > last
            && let Err(why) = write_atomic(&self.sequence, feed.sequence.to_string().as_bytes())
        {
            log::warn!("could not save the sequence of the signed file of releases: {why}");
        }
        if let Err(why) = write_atomic(&self.cache, bytes) {
            log::warn!("could not save the signed file of releases: {why}");
        } else {
            self.renew(now);
        }
        Some(Loaded { feed: Arc::new(feed), fetched_at: now })
    }
}

/// Answers from the signed file of releases first, and from `inner` (the GitHub API) otherwise.
pub struct FeedSource<S> {
    inner: S,
    feed: Option<ReleaseFeed>,
}

impl<S: ReleaseSource> FeedSource<S> {
    pub fn new(inner: S, feed: Option<ReleaseFeed>) -> Self {
        Self { inner, feed }
    }
}

/// The newest release of `query`'s repo as the signed file holds it: what [`FeedSource`] answers a latest check with,
/// and what the command that lists the installable apps (`examples/installabili.rs`) asks to get the very same one.
pub fn latest_in(feed: &Feed, query: &ReleaseQuery, prereleases: bool) -> Option<Release> {
    let repo = query.repo.as_str();
    if has_own_route(repo) {
        return None;
    }
    // The same reading of the answer as the API's: `releases/latest` for most apps, the list
    // for the ones with a channel of their own or when pre-releases are wanted.
    let release = if prereleases || has_named_channel(repo) {
        release::parse_github_release_list(feed.list(repo)?, repo, prereleases).ok()??
    } else {
        release::parse_github_release(&feed.latest(repo)?, repo).ok()?
    };
    // A page full of Nightlies says nothing about the newest ordinary release: GitHub is asked.
    release::ordinary_release_allowed(&release).then_some(release)
}

/// The releases of `query`'s repo as the signed file holds them (the list a stand-in release is searched in).
pub fn versions_in(feed: &Feed, query: &ReleaseQuery) -> Option<Vec<Release>> {
    let repo = query.repo.as_str();
    if has_own_route(repo) {
        return None;
    }
    let list = release::parse_github_versions(feed.list(repo)?, repo).ok()?;
    // As with the API's pages: a list with no ordinary release may hide them behind more pages.
    list.iter().any(release::ordinary_release_allowed).then_some(list)
}

impl<S: ReleaseSource> ReleaseSource for FeedSource<S> {
    fn latest(&self, query: &ReleaseQuery, prereleases: bool) -> Answer {
        if let Some(feed) = self.feed.as_ref().and_then(ReleaseFeed::current)
            && let Some(release) = latest_in(&feed, query, prereleases)
        {
            return Answer { latest: LatestRelease::Found(release), source: Source::GitHubApi };
        }
        self.inner.latest(query, prereleases)
    }

    fn versions(&self, query: &ReleaseQuery) -> Result<Vec<Release>, String> {
        self.versions_within(query, crate::source::VERSIONS_FRESH)
    }

    /// A pressed check (`max_age` 0) asks GitHub now, as it always did.
    fn versions_within(&self, query: &ReleaseQuery, max_age: i64) -> Result<Vec<Release>, String> {
        if max_age > 0
            && let Some(feed) = self.feed.as_ref().and_then(ReleaseFeed::current)
            && let Some(list) = versions_in(&feed, query)
        {
            return Ok(list);
        }
        self.inner.versions_within(query, max_age)
    }

    fn saved_versions(&self, query: &ReleaseQuery) -> Option<Vec<Release>> {
        self.inner.saved_versions(query)
    }

    fn saved_choice(&self, query: &ReleaseQuery, track: &VersionTrack) -> Option<LatestRelease> {
        self.inner.saved_choice(query, track)
    }

    fn cached(&self, query: &ReleaseQuery, prereleases: bool) -> Option<LatestRelease> {
        self.feed
            .as_ref()
            .and_then(ReleaseFeed::saved)
            .and_then(|feed| latest_in(&feed, query, prereleases))
            .map(LatestRelease::Found)
            .or_else(|| self.inner.cached(query, prereleases))
    }

    fn newest_tag(&self, repo: &str) -> Option<String> {
        self.inner.newest_tag(repo)
    }

    fn rate_limited_until(&self) -> Option<i64> {
        self.inner.rate_limited_until()
    }

    fn save(&self) {
        self.inner.save();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use base64::{Engine, engine::general_purpose::STANDARD};
    use ed25519_dalek::{Signer, SigningKey};

    use super::*;

    // Test-only keys, made inside the test run.
    fn key() -> SigningKey {
        SigningKey::from_bytes(&[7; 32])
    }

    /// 2026-12-14, between `generated` and `expires` of the files below.
    const NOW: i64 = 1_797_206_400;
    const OPEN: &str = "owner/app";

    fn now() -> i64 {
        NOW
    }

    fn file_with(key: &SigningKey, sequence: u64, expires: &str, repo: &str) -> Vec<u8> {
        let body = format!(
            r#"{{"schema":"shift-releases-v1","sequence":{sequence},"generated":"2026-12-13T20:00:00Z","expires":"{expires}","latest":{{"{repo}":"v2.0.0"}},"releases":{{"{repo}":[{{"tag_name":"v2.0.0","name":"2.0.0","draft":false,"prerelease":false,"published_at":"2026-12-13T10:00:00Z","assets":[{{"name":"app-2.0.0-x86_64.AppImage","browser_download_url":"https://github.com/{repo}/releases/download/v2.0.0/app-2.0.0-x86_64.AppImage","size":10,"digest":"sha256:{}"}}]}}]}}}}"#,
            "cd".repeat(32)
        );
        let mut file = STANDARD.encode(key.sign(body.as_bytes()).to_bytes()).into_bytes();
        file.push(b'\n');
        file.extend_from_slice(body.as_bytes());
        file
    }

    fn signed(sequence: u64) -> Vec<u8> {
        file_with(&key(), sequence, "2026-12-20T20:00:00Z", OPEN)
    }

    /// What stands for GitHub's API: it only counts how often it is asked.
    #[derive(Default)]
    struct Api {
        asked: AtomicUsize,
    }

    impl ReleaseSource for Api {
        fn latest(&self, _: &ReleaseQuery, _: bool) -> Answer {
            self.asked.fetch_add(1, Ordering::SeqCst);
            Answer { latest: LatestRelease::Found(Release { tag: "from-api".into(), ..Release::default() }), source: Source::GitHubApi }
        }
        fn versions_within(&self, _: &ReleaseQuery, _: i64) -> Result<Vec<Release>, String> {
            self.asked.fetch_add(1, Ordering::SeqCst);
            Ok(Vec::new())
        }
        fn cached(&self, _: &ReleaseQuery, _: bool) -> Option<LatestRelease> {
            None
        }
        fn rate_limited_until(&self) -> Option<i64> {
            None
        }
        fn save(&self) {}
    }

    fn query(repo: &str) -> ReleaseQuery {
        ReleaseQuery { repo: repo.into(), separate_nightly: false, former_repo: None, priority: Default::default() }
    }

    fn source(dir: &std::path::Path, file: Result<Option<Vec<u8>>, String>) -> FeedSource<Api> {
        let feed = ReleaseFeed::with(
            dir.join("shift-releases-v1.signed"),
            key().verifying_key(),
            Box::new(move |part| if part == Part::Signed { file.clone() } else { Ok(None) }),
            now,
        );
        FeedSource::new(Api::default(), Some(feed))
    }

    fn tag(answer: &Answer) -> Option<&str> {
        match &answer.latest {
            LatestRelease::Found(release) => Some(release.tag.as_str()),
            _ => None,
        }
    }

    #[test]
    fn an_app_the_file_holds_is_answered_without_asking_github() {
        let dir = tempfile::tempdir().unwrap();
        let source = source(dir.path(), Ok(Some(signed(1))));
        let answer = source.latest(&query(OPEN), false);
        assert_eq!(tag(&answer), Some("v2.0.0"));
        assert_eq!(answer.latest, source.latest(&query(OPEN), false).latest);
        let versions = source.versions(&query(OPEN)).unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(source.inner.asked.load(Ordering::SeqCst), 0, "no request to api.github.com");
        // A pressed check still asks GitHub now.
        source.versions_within(&query(OPEN), 0).unwrap();
        assert_eq!(source.inner.asked.load(Ordering::SeqCst), 1);
    }

    /// `latest` is what the file names under `latest` (none: the field is left out).
    fn monorepo_file(latest: Option<&str>) -> Vec<u8> {
        let release = |tag: &str| {
            format!(
                r#"{{"tag_name":"{tag}","draft":false,"prerelease":false,"published_at":"2026-12-13T10:00:00Z","assets":[{{"name":"app-{tag}-x86_64.AppImage","browser_download_url":"https://github.com/{OPEN}/releases/download/{tag}/app-{tag}-x86_64.AppImage","size":10,"digest":"sha256:{}"}}]}}"#,
                "cd".repeat(32)
            )
        };
        let field = latest.map(|tag| format!(r#""latest":{{"{OPEN}":"{tag}"}},"#)).unwrap_or_default();
        let body = format!(
            r#"{{"schema":"shift-releases-v1","sequence":1,"generated":"2026-12-13T20:00:00Z","expires":"2026-12-20T20:00:00Z",{field}"releases":{{"{OPEN}":[{},{}]}}}}"#,
            release("plugin-v1.0.0"),
            release("v2.0.0")
        );
        let mut file = STANDARD.encode(key().sign(body.as_bytes()).to_bytes()).into_bytes();
        file.push(b'\n');
        file.extend_from_slice(body.as_bytes());
        file
    }

    #[test]
    fn a_monorepo_answers_with_the_latest_tag_not_the_first_stable_release() {
        let dir = tempfile::tempdir().unwrap();
        let source = source(dir.path(), Ok(Some(monorepo_file(Some("v2.0.0")))));
        assert_eq!(tag(&source.latest(&query(OPEN), false)), Some("v2.0.0"));
        assert_eq!(source.inner.asked.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_repo_without_latest_or_with_a_latest_missing_from_the_list_goes_to_github() {
        for latest in [None, Some("v9.9.9")] {
            let dir = tempfile::tempdir().unwrap();
            let source = source(dir.path(), Ok(Some(monorepo_file(latest))));
            assert_eq!(tag(&source.latest(&query(OPEN), false)), Some("from-api"), "{latest:?}");
            assert_eq!(source.inner.asked.load(Ordering::SeqCst), 1, "{latest:?}");
        }
    }

    #[test]
    fn an_app_the_file_does_not_hold_is_asked_of_github() {
        let dir = tempfile::tempdir().unwrap();
        let source = source(dir.path(), Ok(Some(signed(1))));
        assert_eq!(tag(&source.latest(&query("owner/other"), false)), Some("from-api"));
        assert_eq!(source.inner.asked.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_file_that_cannot_be_trusted_sends_every_app_to_github_and_is_not_kept() {
        let wrong_key = file_with(&SigningKey::from_bytes(&[1; 32]), 1, "2026-12-20T20:00:00Z", OPEN);
        let expired = file_with(&key(), 1, "2026-12-14T00:00:00Z", OPEN);
        for (what, file) in
            [("wrong key", Ok(Some(wrong_key))), ("expired", Ok(Some(expired))), ("not published", Ok(None)), ("offline", Err("offline".into()))]
        {
            let dir = tempfile::tempdir().unwrap();
            let source = source(dir.path(), file);
            assert_eq!(tag(&source.latest(&query(OPEN), false)), Some("from-api"), "{what}");
            assert_eq!(source.inner.asked.load(Ordering::SeqCst), 1, "{what}");
            assert!(!dir.path().join("shift-releases-v1.signed").exists(), "{what}: nothing is saved");
        }
    }

    #[test]
    fn a_file_with_an_older_sequence_than_the_last_accepted_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(tag(&source(dir.path(), Ok(Some(signed(5)))).latest(&query(OPEN), false)), Some("v2.0.0"));
        // The saved copy is gone; a download of an older edition must still not come back in.
        std::fs::remove_file(dir.path().join("shift-releases-v1.signed")).unwrap();
        let older = source(dir.path(), Ok(Some(signed(4))));
        assert_eq!(tag(&older.latest(&query(OPEN), false)), Some("from-api"));
        let same = source(dir.path(), Ok(Some(signed(5))));
        assert_eq!(tag(&same.latest(&query(OPEN), false)), Some("v2.0.0"));
    }

    #[test]
    fn a_saved_file_answers_offline_and_a_first_paint() {
        let dir = tempfile::tempdir().unwrap();
        source(dir.path(), Ok(Some(signed(1)))).latest(&query(OPEN), false);
        let offline = source(dir.path(), Err("offline".into()));
        assert_eq!(tag(&offline.latest(&query(OPEN), false)), Some("v2.0.0"));
        assert_eq!(offline.inner.asked.load(Ordering::SeqCst), 0);
        assert!(offline.cached(&query(OPEN), false).is_some(), "first paint from the saved file");
    }

    fn later() -> i64 {
        NOW + REFRESH_AFTER + 60
    }

    #[test]
    fn a_file_older_than_six_hours_is_downloaded_again_and_a_failure_keeps_the_old_one() {
        let dir = tempfile::tempdir().unwrap();
        source(dir.path(), Ok(Some(signed(1)))).latest(&query(OPEN), false);
        let asked = Arc::new(AtomicUsize::new(0));
        let counted = asked.clone();
        let renewing = move |file: Result<Option<Vec<u8>>, String>| {
            let counted = counted.clone();
            let feed = ReleaseFeed::with(
                dir.path().join("shift-releases-v1.signed"),
                key().verifying_key(),
                Box::new(move |part| {
                    if part != Part::Signed {
                        return Ok(None);
                    }
                    counted.fetch_add(1, Ordering::SeqCst);
                    file.clone()
                }),
                later,
            );
            FeedSource::new(Api::default(), Some(feed))
        };
        let failing = renewing(Err("offline".into()));
        assert_eq!(tag(&failing.latest(&query(OPEN), false)), Some("v2.0.0"), "the old file stands in while it has not expired");
        failing.latest(&query(OPEN), false);
        assert_eq!(asked.load(Ordering::SeqCst), 1, "a failed download is not repeated for every app");
        let renewed = renewing(Ok(Some(signed(2))));
        renewed.latest(&query(OPEN), false);
        assert_eq!(asked.load(Ordering::SeqCst), 2);
        assert_eq!(renewed.inner.asked.load(Ordering::SeqCst), 0);
    }

    /// The three files of the release, and how many times each was asked for.
    struct Host {
        index: Option<Vec<u8>>,
        gzip: Option<Vec<u8>>,
        signed: Vec<u8>,
        asked: [AtomicUsize; 3],
    }

    impl Host {
        fn asked(&self, part: Part) -> usize {
            self.asked[part as usize].load(Ordering::SeqCst)
        }
    }

    fn gzip(bytes: &[u8]) -> Vec<u8> {
        use std::io::Write;
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        encoder.write_all(bytes).unwrap();
        encoder.finish().unwrap()
    }

    fn index_of(sequence: u64, bytes: &[u8]) -> Vec<u8> {
        format!(r#"{{"schema":"shift-releases-indice-v1","sequence":{sequence},"sha256":"{:x}","bytes":{}}}"#, Sha256::digest(bytes), bytes.len())
            .into_bytes()
    }

    /// A release whose index and gzip describe `file` (with `sequence`).
    fn host(sequence: u64) -> Host {
        let file = signed(sequence);
        Host { index: Some(index_of(sequence, &file)), gzip: Some(gzip(&file)), signed: file, asked: Default::default() }
    }

    fn reading(dir: &std::path::Path, host: &Arc<Host>, at: fn() -> i64) -> FeedSource<Api> {
        let host = host.clone();
        let download: Download = Box::new(move |part| {
            host.asked[part as usize].fetch_add(1, Ordering::SeqCst);
            Ok(match part {
                Part::Index => host.index.clone(),
                Part::Gzip => host.gzip.clone(),
                Part::Signed => Some(host.signed.clone()),
            })
        });
        FeedSource::new(Api::default(), Some(ReleaseFeed::with(dir.join("shift-releases-v1.signed"), key().verifying_key(), download, at)))
    }

    fn soon_after() -> i64 {
        later() + 3600
    }

    #[test]
    fn a_newer_index_downloads_the_gzip_and_not_the_signed_file() {
        let dir = tempfile::tempdir().unwrap();
        let host = Arc::new(host(3));
        let source = reading(dir.path(), &host, now);
        assert_eq!(tag(&source.latest(&query(OPEN), false)), Some("v2.0.0"));
        assert_eq!((host.asked(Part::Index), host.asked(Part::Gzip), host.asked(Part::Signed)), (1, 1, 0));
        assert_eq!(std::fs::read(dir.path().join("shift-releases-v1.signed")).unwrap(), host.signed, "saved as the signed file, byte for byte");
    }

    #[test]
    fn the_same_sequence_downloads_no_feed_and_renews_the_hour_even_after_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let host = Arc::new(host(3));
        reading(dir.path(), &host, now).latest(&query(OPEN), false);
        let renewing = reading(dir.path(), &host, later);
        assert_eq!(tag(&renewing.latest(&query(OPEN), false)), Some("v2.0.0"));
        assert_eq!((host.asked(Part::Index), host.asked(Part::Gzip), host.asked(Part::Signed)), (2, 1, 0), "only the index was asked");
        // A new start an hour later finds the saved file young: not even the index.
        let restarted = reading(dir.path(), &host, soon_after);
        assert_eq!(tag(&restarted.latest(&query(OPEN), false)), Some("v2.0.0"));
        assert_eq!(host.asked(Part::Index), 2);
        assert_eq!(restarted.inner.asked.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_saved_file_dated_in_the_future_counts_as_old_and_is_downloaded_again() {
        let dir = tempfile::tempdir().unwrap();
        let host = Arc::new(host(3));
        reading(dir.path(), &host, now).latest(&query(OPEN), false);
        let path = dir.path().join("shift-releases-v1.signed");
        let future = UNIX_EPOCH + Duration::from_secs(u64::try_from(NOW + 24 * 3600).unwrap());
        std::fs::OpenOptions::new().write(true).open(&path).unwrap().set_modified(future).unwrap();
        let again = reading(dir.path(), &host, now);
        assert_eq!(tag(&again.latest(&query(OPEN), false)), Some("v2.0.0"));
        assert_eq!(host.asked(Part::Index), 2, "the file from the future was not trusted as young");
    }

    #[test]
    fn a_gzip_that_unpacks_over_the_cap_is_refused_and_the_signed_file_is_used() {
        let dir = tempfile::tempdir().unwrap();
        let mut host = host(3);
        host.gzip = Some(gzip(&vec![b'a'; MAX_BODY_BYTES + 1]));
        let host = Arc::new(host);
        assert_eq!(tag(&reading(dir.path(), &host, now).latest(&query(OPEN), false)), Some("v2.0.0"));
        assert_eq!((host.asked(Part::Gzip), host.asked(Part::Signed)), (1, 1));
    }

    #[test]
    fn a_gzip_that_is_not_what_the_index_says_is_refused_and_the_signed_file_is_used() {
        for other in [signed(4), b"garbage".to_vec()] {
            let dir = tempfile::tempdir().unwrap();
            let mut host = host(3);
            host.gzip = Some(gzip(&other));
            let host = Arc::new(host);
            assert_eq!(tag(&reading(dir.path(), &host, now).latest(&query(OPEN), false)), Some("v2.0.0"));
            assert_eq!((host.asked(Part::Gzip), host.asked(Part::Signed)), (1, 1));
        }
    }

    #[test]
    fn a_missing_or_unreadable_index_goes_straight_to_the_signed_file() {
        for index in [None, Some(b"{".to_vec()), Some(br#"{"schema":"other","sequence":3,"sha256":"","bytes":1}"#.to_vec())] {
            let dir = tempfile::tempdir().unwrap();
            let mut host = host(3);
            host.index = index;
            let host = Arc::new(host);
            assert_eq!(tag(&reading(dir.path(), &host, now).latest(&query(OPEN), false)), Some("v2.0.0"));
            assert_eq!((host.asked(Part::Gzip), host.asked(Part::Signed)), (0, 1));
        }
    }

    #[test]
    fn an_index_cannot_make_an_unsigned_file_pass() {
        let dir = tempfile::tempdir().unwrap();
        let forged = file_with(&SigningKey::from_bytes(&[1; 32]), 3, "2026-12-20T20:00:00Z", OPEN);
        let mut host = host(3);
        host.index = Some(index_of(3, &forged));
        host.gzip = Some(gzip(&forged));
        let host = Arc::new(host);
        let source = reading(dir.path(), &host, now);
        assert_eq!(tag(&source.latest(&query(OPEN), false)), Some("v2.0.0"), "the true signed file stands in after the forged gzip");
        assert_eq!(host.asked(Part::Signed), 1);
    }
}
