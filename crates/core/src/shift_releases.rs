//! The signed file of GitHub releases, `shift-releases-v1.signed` (#661).
//!
//! One download answers what would otherwise be one `api.github.com` request per app. Pure checks,
//! no network and no disk (`crates/native/src/shift_releases.rs` downloads and keeps the file).
//!
//! File: as the signed catalog, one line with the base64 Ed25519 signature (the same pinned key),
//! then the exact signed JSON bytes. The JSON names each release and asset as GitHub's
//! `/repos/<repo>/releases` does, so the parsers in [`crate::release`] read it unchanged and every
//! rule about which package is chosen, receipts and checksums stays where it is.
//!
//! ```text
//! {"schema":"shift-releases-v1","sequence":1,"generated":"…Z","expires":"…Z",
//!  "releases":{"owner/repo":[{"tag_name":"v1","assets":[{"browser_download_url":"…"}]}]}}
//! ```

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use crate::hosted_catalog::MAX_SIGNATURE_BYTES;
use crate::shift_catalog::{Reject, VerifyingKey, verified_body};

pub const SCHEMA: &str = "shift-releases-v1";
/// Asset of the project's `catalogo` release, beside the catalogs.
pub const ASSET_URL: &str = "https://github.com/pampa-stack/shiftanything/releases/download/catalogo/shift-releases-v1.signed";
/// Its gzip, and the small index that says which sequence the file is (neither is signed: the index is a hint, the trust is
/// the signature of the file itself).
pub const GZIP_URL: &str = "https://github.com/pampa-stack/shiftanything/releases/download/catalogo/shift-releases-v1.signed.gz";
pub const INDEX_URL: &str = "https://github.com/pampa-stack/shiftanything/releases/download/catalogo/shift-releases-v1.indice.json";
/// Its own cap: this file holds every asset of many releases, far more than the 4 MiB catalog.
pub const MAX_BODY_BYTES: usize = 24 << 20;
pub const MAX_FILE_BYTES: usize = MAX_BODY_BYTES + MAX_SIGNATURE_BYTES + 1;

/// Why the file was not used. Whatever the reason, the caller asks the GitHub API as before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedReject {
    KeyNotConfigured,
    TooLarge,
    MissingSignature,
    BadSignature,
    Malformed,
    UnsupportedSchema,
    InvalidDate,
    /// `expires` has passed: the file no longer says what is current.
    Expired,
    /// Its `sequence` is lower than the last one accepted.
    Older,
    /// A repo name that is not `owner/name`.
    InvalidRepo,
    /// An asset whose download is not under `https://github.com/<repo>/releases/download/`.
    ForeignUrl,
}

/// A checked file: the releases of each repo as the JSON array GitHub's API would answer.
#[derive(Debug, Clone)]
pub struct Feed {
    pub sequence: u64,
    /// Unix seconds.
    pub generated: i64,
    /// Unix seconds.
    pub expires: i64,
    releases: BTreeMap<String, String>,
    /// Per repo, the tag GitHub answers `releases/latest` with. A repo without one is for the API.
    latest: BTreeMap<String, String>,
}

impl Feed {
    /// The array of `repo`'s releases, to hand to the parsers of [`crate::release`], or `None` when
    /// the file has no release for it (the caller then asks GitHub).
    pub fn list(&self, repo: &str) -> Option<&str> {
        self.releases.get(repo).map(String::as_str).filter(|list| *list != "[]")
    }

    /// What `GET /repos/<repo>/releases/latest` answers: the release of the list that carries the
    /// tag the file names under `latest`. `None` when the file names none for `repo` (an older
    /// file, or a repo GitHub has no latest for): the caller then asks GitHub. The first stable
    /// release of the list is not a stand-in, as monorepos publish other packages' tags first.
    pub fn latest(&self, repo: &str) -> Option<String> {
        let tag = self.latest.get(repo)?;
        let all: Vec<Value> = serde_json::from_str(self.list(repo)?).ok()?;
        all.into_iter().find(|release| release["tag_name"].as_str() == Some(tag)).map(|release| release.to_string())
    }

    pub fn repos(&self) -> impl Iterator<Item = &str> {
        self.releases.keys().map(String::as_str)
    }

    pub fn expired(&self, now: i64) -> bool {
        now >= self.expires
    }
}

/// Checks a whole downloaded or saved file. Order: size → signature → parse → schema → dates →
/// sequence → expiry → repos and download URLs. Nothing is parsed before the signature is checked.
/// `last_sequence` is the highest one accepted so far (0: none), `now` is Unix seconds.
pub fn verify(file: &[u8], key: &VerifyingKey, last_sequence: u64, now: i64) -> Result<Feed, FeedReject> {
    let body = verified_body(file, key, MAX_BODY_BYTES).map_err(|why| match why {
        Reject::TooLarge => FeedReject::TooLarge,
        Reject::MissingSignature => FeedReject::MissingSignature,
        Reject::BadSignature => FeedReject::BadSignature,
        Reject::KeyNotConfigured => FeedReject::KeyNotConfigured,
        _ => FeedReject::Malformed,
    })?;
    read(body, last_sequence, now)
}

/// The checks that follow the signature, for a body already authenticated, or one read from a file of our own
/// (the generator's `shift-releases-v1.json`, which `cargo run --example installabili` reads before it is signed).
pub fn read(body: &[u8], last_sequence: u64, now: i64) -> Result<Feed, FeedReject> {
    #[derive(Deserialize)]
    struct Document {
        schema: String,
        sequence: u64,
        generated: String,
        expires: String,
        releases: BTreeMap<String, Vec<Value>>,
        /// Absent in files written before the field existed: they stay valid.
        #[serde(default)]
        latest: BTreeMap<String, String>,
    }
    let document: Document = serde_json::from_slice(body).map_err(|_| FeedReject::Malformed)?;
    if document.schema != SCHEMA {
        return Err(FeedReject::UnsupportedSchema);
    }
    let date = |text: &str| crate::time::parse_rfc3339(text).ok_or(FeedReject::InvalidDate);
    let (generated, expires) = (date(&document.generated)?, date(&document.expires)?);
    if expires <= generated {
        return Err(FeedReject::InvalidDate);
    }
    if document.sequence < last_sequence {
        return Err(FeedReject::Older);
    }
    if now >= expires {
        return Err(FeedReject::Expired);
    }
    let mut releases = BTreeMap::new();
    for (repo, list) in document.releases {
        if !repo_ok(&repo) {
            return Err(FeedReject::InvalidRepo);
        }
        let prefix = crate::release::download_prefix(&repo);
        for release in &list {
            let assets = release["assets"].as_array().map_or([].as_slice(), Vec::as_slice);
            if !assets.iter().all(|asset| asset["browser_download_url"].as_str().is_some_and(|url| url_ok(url, &prefix))) {
                return Err(FeedReject::ForeignUrl);
            }
        }
        releases.insert(repo, serde_json::to_string(&list).map_err(|_| FeedReject::Malformed)?);
    }
    let mut latest = BTreeMap::new();
    for (repo, tag) in document.latest {
        if !repo_ok(&repo) {
            return Err(FeedReject::InvalidRepo);
        }
        // A tag the list does not hold cannot be trusted: that repo is refused, so the caller asks
        // GitHub for it, and the other repos of the file stay in use.
        if releases.get(&repo).is_some_and(|list| holds_tag(list, &tag)) {
            latest.insert(repo, tag);
        } else {
            releases.remove(&repo);
        }
    }
    Ok(Feed { sequence: document.sequence, generated, expires, releases, latest })
}

fn holds_tag(list: &str, tag: &str) -> bool {
    serde_json::from_str::<Vec<Value>>(list).is_ok_and(|all| all.iter().any(|release| release["tag_name"].as_str() == Some(tag)))
}

/// `owner/name`, as GitHub spells them.
fn repo_ok(repo: &str) -> bool {
    let part = |text: &str| {
        !text.is_empty()
            && text.len() <= 100
            && text != "."
            && text != ".."
            && text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    };
    repo.split_once('/').is_some_and(|(owner, name)| part(owner) && part(name))
}

/// Under the repo's own release downloads, and not a way out of them. The parsers check each
/// asset's shape again.
fn url_ok(url: &str, prefix: &str) -> bool {
    url.strip_prefix(prefix).is_some_and(|rest| {
        !rest.is_empty()
            && !rest.contains(['?', '#', '\\'])
            && !rest.split('/').any(|part| part == "." || part == "..")
            && !url.bytes().any(|b| b.is_ascii_control())
    })
}

#[cfg(test)]
mod tests {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use ed25519_dalek::{Signer, SigningKey};

    use super::*;

    /// The suffixes the generator leaves out of the feed (#671): `DROPPED_SUFFIXES` in `tools/feed_rilasci.py`. Read from there, so the list
    /// is proven against the core below and never copied by hand.
    fn dropped_suffixes() -> Vec<String> {
        let generator = include_str!("../../../tools/feed_rilasci.py");
        let line = generator.lines().find(|line| line.starts_with("DROPPED_SUFFIXES = (")).expect("the generator names its dropped suffixes");
        let list: Vec<String> = line.split('"').skip(1).step_by(2).map(str::to_ascii_lowercase).collect();
        assert!(!list.is_empty(), "no suffix read from: {line}");
        list
    }

    fn dropped(name: &str) -> bool {
        let lower = name.to_ascii_lowercase();
        dropped_suffixes().iter().any(|suffix| lower.ends_with(suffix.as_str()))
    }

    #[test]
    fn the_assets_the_feed_drops_are_never_picked_or_read() {
        // What the core reads besides the package: the checksum manifests, a nightly's descriptor and its detached `.asc`.
        let mut read = vec!["SHA256SUMS.txt".to_string(), crate::nightly::MANIFEST_NAME.to_string(), "app-1.0.0-linux-x64.tar.gz.asc".to_string()];
        read.extend(
            [
                crate::curated::KOPIA.repo,
                crate::curated::TERMIX.repo,
                crate::curated::OPENCODE.repo,
                crate::curated::OPEN_PENCIL.repo,
                crate::curated::MAGPIE.repo,
            ]
            .map(|repo| crate::release::checksum_manifest_name(repo).to_string()),
        );
        for name in &read {
            assert!(!dropped(name), "the core reads {name}: the feed cannot drop it");
        }
        // What the core picks: every reviewed package and every file name a package kind knows.
        for (repo, tags) in crate::release::receipt_tags() {
            for tag in tags {
                for asset in crate::release::reviewed_assets_of(&repo, &tag) {
                    assert!(!dropped(&asset.name), "{repo} {tag}: the core picks {}", asset.name);
                }
            }
        }
        let suffixes = [
            ".msi",
            "-portable.zip",
            "-setup.exe",
            ".dmg",
            ".zip",
            ".pkg",
            ".AppImage",
            ".deb",
            ".rpm",
            ".pkg.tar.zst",
            ".flatpak",
            ".tar.gz",
            ".tgz",
            ".tar.xz",
            ".txz",
        ];
        for package in suffixes {
            assert!(!dropped(&format!("app-1.0.0-linux-x64{package}")), "{package} is a package");
            for extra in dropped_suffixes() {
                let name = format!("app-1.0.0-linux-x64{package}{extra}");
                assert!(crate::platform::parse_asset_name(&name, &["app"]).is_none(), "{name} would be taken for a package");
            }
        }
    }

    // A key made inside the test run, never the real one.
    fn key() -> SigningKey {
        SigningKey::from_bytes(&[7; 32])
    }

    const GENERATED: &str = "2026-12-13T20:00:00Z";
    const EXPIRES: &str = "2026-12-20T20:00:00Z";
    /// Between the two.
    const NOW: i64 = 1_797_000_000;

    fn asset(repo: &str) -> String {
        format!(
            r#"{{"name":"app-1.2.3-x86_64.AppImage","browser_download_url":"https://github.com/{repo}/releases/download/v1.2.3/app-1.2.3-x86_64.AppImage","size":123,"digest":"sha256:{}"}}"#,
            "ab".repeat(32)
        )
    }

    fn body(sequence: u64, expires: &str, repo: &str, url_repo: &str) -> String {
        format!(
            r#"{{"schema":"shift-releases-v1","sequence":{sequence},"generated":"{GENERATED}","expires":"{expires}","latest":{{"{repo}":"v1.2.3"}},"releases":{{"{repo}":[{{"tag_name":"v1.2.3","name":"1.2.3","draft":false,"prerelease":false,"published_at":"2026-12-01T10:00:00Z","assets":[{}]}}]}}}}"#,
            asset(url_repo)
        )
    }

    pub(crate) fn signed_with(key: &SigningKey, body: &str) -> Vec<u8> {
        let mut file = STANDARD.encode(key.sign(body.as_bytes()).to_bytes()).into_bytes();
        file.push(b'\n');
        file.extend_from_slice(body.as_bytes());
        file
    }

    fn good(sequence: u64) -> Vec<u8> {
        signed_with(&key(), &body(sequence, EXPIRES, "owner/app", "owner/app"))
    }

    #[test]
    fn a_good_file_gives_the_releases_the_parsers_read() {
        let feed = verify(&good(3), &key().verifying_key(), 3, NOW).unwrap();
        assert_eq!(feed.sequence, 3);
        let found = crate::release::parse_github_release(&feed.latest("owner/app").unwrap(), "owner/app").unwrap();
        assert_eq!((found.tag.as_str(), found.assets.len()), ("v1.2.3", 1));
        assert!(found.assets[0].sha256.is_some(), "the digest travels as GitHub's API gives it");
        assert!(feed.list("owner/other").is_none(), "a repo the file does not hold is for the API");
    }

    /// A monorepo: the plugin's release is first in the list, the app's is the one GitHub marks latest.
    fn monorepo(latest: &str) -> Vec<u8> {
        let release = |tag: &str| format!(r#"{{"tag_name":"{tag}","draft":false,"prerelease":false,"assets":[]}}"#);
        let text = format!(
            r#"{{"schema":"shift-releases-v1","sequence":1,"generated":"{GENERATED}","expires":"{EXPIRES}","latest":{{"o/mono":"{latest}"}},"releases":{{"o/mono":[{},{}],"o/plain":[{}]}}}}"#,
            release("plugin-1.0.0"),
            release("app-2.0.0"),
            release("v1")
        );
        signed_with(&key(), &text)
    }

    #[test]
    fn latest_is_the_tag_the_file_names_not_the_first_stable_release() {
        let feed = verify(&monorepo("app-2.0.0"), &key().verifying_key(), 0, NOW).unwrap();
        assert!(feed.latest("o/mono").unwrap().contains("app-2.0.0"));
        assert!(feed.list("o/mono").unwrap().contains("plugin-1.0.0"), "the list stays whole");
        assert!(feed.latest("o/plain").is_none(), "a repo with no `latest` is for the API");
        assert!(feed.list("o/plain").is_some());
    }

    #[test]
    fn a_latest_tag_missing_from_the_list_refuses_that_repo_only() {
        let feed = verify(&monorepo("app-9.9.9"), &key().verifying_key(), 0, NOW).unwrap();
        assert!(feed.latest("o/mono").is_none() && feed.list("o/mono").is_none());
        assert!(feed.list("o/plain").is_some());
    }

    #[test]
    fn a_file_without_latest_is_still_valid() {
        let text = body(1, EXPIRES, "owner/app", "owner/app").replace(r#""latest":{"owner/app":"v1.2.3"},"#, "");
        let feed = verify(&signed_with(&key(), &text), &key().verifying_key(), 0, NOW).unwrap();
        assert!(feed.list("owner/app").is_some() && feed.latest("owner/app").is_none());
    }

    #[test]
    fn a_signature_of_another_key_or_a_changed_byte_is_refused() {
        let ok = key().verifying_key();
        let foreign = signed_with(&SigningKey::from_bytes(&[1; 32]), &body(3, EXPIRES, "owner/app", "owner/app"));
        assert_eq!(verify(&foreign, &ok, 0, NOW).unwrap_err(), FeedReject::BadSignature);
        let mut changed = good(3);
        let last = changed.len() - 3;
        changed[last] ^= 1;
        assert_eq!(verify(&changed, &ok, 0, NOW).unwrap_err(), FeedReject::BadSignature);
    }

    #[test]
    fn an_expired_file_is_not_used() {
        let ok = key().verifying_key();
        let expires = crate::time::parse_rfc3339(EXPIRES).unwrap();
        assert_eq!(verify(&good(3), &ok, 0, expires).unwrap_err(), FeedReject::Expired);
        assert!(verify(&good(3), &ok, 0, expires - 1).is_ok());
    }

    #[test]
    fn an_older_sequence_is_refused_and_the_same_one_is_not() {
        let ok = key().verifying_key();
        assert_eq!(verify(&good(2), &ok, 3, NOW).unwrap_err(), FeedReject::Older);
        assert!(verify(&good(3), &ok, 3, NOW).is_ok());
    }

    #[test]
    fn a_download_outside_the_repo_refuses_the_whole_file() {
        let ok = key().verifying_key();
        for url_repo in ["someone/else", "owner/app-evil", "owner/app/../../someone/else"] {
            let file = signed_with(&key(), &body(3, EXPIRES, "owner/app", url_repo));
            assert_eq!(verify(&file, &ok, 0, NOW).unwrap_err(), FeedReject::ForeignUrl, "{url_repo}");
        }
        let elsewhere = body(3, EXPIRES, "owner/app", "owner/app").replace("https://github.com/", "https://evil.example/");
        assert_eq!(verify(&signed_with(&key(), &elsewhere), &ok, 0, NOW).unwrap_err(), FeedReject::ForeignUrl);
    }

    #[test]
    fn a_file_over_its_own_cap_is_refused_before_anything_is_read() {
        let big = vec![b'a'; MAX_FILE_BYTES + 1];
        assert_eq!(verify(&big, &key().verifying_key(), 0, NOW).unwrap_err(), FeedReject::TooLarge);
    }
}
