//! The automatic check that can offer «Installa» without a full proof (#208).
//!
//! Internal data only: the interface shows just «Installa», never a label.
//! An app is offered on a system when it is proven (a receipt, the verified
//! list) OR when this check passed: the release package exists, the
//! publisher (or GitHub) published its hash, and its format is one the
//! launcher's own selection takes on that system, in a format already proven
//! there. With neither, nothing is offered (rule 15). An entry binds one
//! release tag, one file and its hash: the launcher offers exactly that
//! package, and a newer release needs a new check. It goes stale after 30 days.
//!
//! The check itself is `tools/controllo_automatico.py`, which asks this
//! crate's `select_asset` which package the launcher would take.

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::platform::{Arch, Os, PackageKind, Platform};
use crate::release::Release;

/// Days an automatic check stays valid: the catalog's own stale threshold.
pub const STALE_AFTER_DAYS: i64 = 30;

/// Where the hash of a checked package was published: GitHub's digest of the
/// stored file, from the release API, or the winget manifest / Homebrew cask
/// file that names the publisher's own download with its SHA-256 — the hash
/// the launcher reads again at install time. A `SHA256SUMS.txt`-only entry
/// would never be accepted.
/// `Flathub` is the reviewed Flathub commit (OSTree) of an app whose id is verified
/// or published by its author: the launcher re-reads it from the official Flathub
/// remote and installs it only when its GPG signature verifies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Digest,
    Winget,
    Homebrew,
    Flathub,
}

/// One passed automatic check, as signed in the v2 catalog file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoCheck {
    /// Day of the check, `AAAA-MM-GG`.
    pub date: String,
    /// Tag of the release whose package passed; any other release needs a new check.
    pub tag: String,
    /// Name of the package that passed.
    pub asset: String,
    /// Its format, one [`proven_kinds`] of the system.
    pub kind: PackageKind,
    /// Lowercase hex SHA-256 published for it.
    pub sha256: String,
    /// Its length in bytes.
    #[serde(default)]
    pub size: u64,
    /// Where that hash comes from.
    pub source: Source,
    /// Third-party channels only (winget/Homebrew): the publisher's own
    /// download the manifest or cask names. Never read from a file for a
    /// digest entry; an install takes exactly this URL when it is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The declared scope of a Winget manifest or the checked machine scope of an author's MSI.
    /// The card says so before the click and Windows is asked for permission;
    /// declining it is [`crate::protocol::PERMISSION_DECLINED`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<String>,
    /// Third-party channels only: the version of the manifest or cask file,
    /// when it is behind the release the entry is bound to. The launcher
    /// installs exactly this version and offers nothing newer until the
    /// manifest or cask catches up (or the author's own file passes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_version: Option<String>,
    /// In the repeatable sample that also gets a full proof (about 1 in 10).
    pub sample: bool,
    /// macOS only: what the static reading of the package found, so the launcher can pin the
    /// publisher without a recipe compiled for this app ([`crate::standard`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mac: Option<MacIdentity>,
    /// A launcher rule this package needs and this version does not have (an explicit consent, an
    /// archive inside an archive): the entry records it and offers nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    /// Linux only: the shape of a `.tar.gz` or `.zip` app folder, read from the package without unpacking it, so the
    /// launcher can install it without a recipe compiled for this app ([`crate::standard`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive: Option<ArchiveShape>,
    /// Set by this launcher at start-up when the check is suspended or outside its freshness window;
    /// never read from a file. An expired check offers and installs nothing, but still binds its app: a copy it
    /// once installed is never updated to a package nobody checked.
    #[serde(skip)]
    pub expired: bool,
}

/// What the static reading found of a Linux archive: whether its files sit in one folder, and the program that starts the app.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveShape {
    /// Path of the program inside the app folder (the folder around the files, if any, is not part of it).
    pub program: String,
    /// The archive has no folder around its files.
    #[serde(default)]
    pub flat: bool,
    /// A `.deb`: the folder of its files (for example `opt/Everywhere`) that becomes the app folder. The package is opened
    /// without root and nothing of it is installed in the system; the app must start from that folder alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deb_root: Option<String>,
}

impl ArchiveShape {
    /// Whether the program's path is a plain relative one: names of one folder level or more, no `..`, nothing odd.
    pub fn well_formed(&self) -> bool {
        let ok = |name: &str| {
            !name.is_empty()
                && name.len() <= 150
                && !name.starts_with('.')
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._+@() -".contains(&b))
        };
        self.program.len() <= 300
            && !self.program.starts_with('/')
            && self.program.split('/').all(ok)
            && self.deb_root.as_ref().is_none_or(|root| root.len() <= 300 && root.split('/').all(ok) && self.flat)
    }
}

/// What the static reading found of a macOS package. An entry without a `rule` carries the whole
/// identity of a notarized Developer ID bundle; one with a `rule` carries what could be read, for
/// the launcher version that has that rule.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacIdentity {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_id: Option<String>,
    /// The `.app` name without the extension.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_name: Option<String>,
    /// The Developer ID team, only when Apple's checks passed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_macos: Option<String>,
    /// The disk image or archive inside the downloaded one, as a path in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inner: Option<String>,
    /// A bare program in the package, as a path in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
}

impl MacIdentity {
    /// Whether every name given is one a bundle or a package can carry, so nothing odd reaches a path
    /// or `codesign`.
    pub fn well_formed(&self) -> bool {
        let id = |id: &str| !id.is_empty() && id.len() <= 200 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b));
        let part = |name: &str| {
            !name.is_empty() && name.len() <= 150 && !name.starts_with('.') && !name.chars().any(|c| "/\\:".contains(c) || c.is_control())
        };
        let path = |path: &str| path.len() <= 300 && path.split('/').all(part);
        let team = |team: &str| team.len() == 10 && team.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
        self.bundle_id.as_deref().is_none_or(id)
            && self.bundle_name.as_deref().is_none_or(part)
            && self.team.as_deref().is_none_or(team)
            && self.inner.as_deref().is_none_or(path)
            && self.program.as_deref().is_none_or(path)
    }

    /// The identity an install without a consent needs: a bundle and the team Apple checked.
    pub fn complete(&self) -> Option<(&str, &str, &str)> {
        Some((self.bundle_id.as_deref()?, self.bundle_name.as_deref()?, self.team.as_deref()?))
    }
}

/// Automatic checks by system and architecture: `{os: {arch: {id: entry}}}`.
pub type AutoChecked = BTreeMap<String, BTreeMap<String, BTreeMap<String, AutoCheck>>>;

/// The package formats an automatic check may install, per system: the ones the launcher can take
/// without anything written for that app. Linux x64: an AppImage. macOS arm64: a disk image, a zip,
/// a gzip-compressed tar archive or a package holding one notarized Developer ID app, whose identity
/// travels in the entry. Windows x64: a setup program, a portable ZIP or a Windows Installer package.
/// A checked package with machine scope asks for administrator permission.
pub fn proven_kinds(platform: Platform) -> &'static [PackageKind] {
    match (platform.os, platform.arch) {
        (Os::Linux, Arch::X64) => &[PackageKind::AppImage, PackageKind::TarGzFolder, PackageKind::Flatpak],
        (Os::MacOs, Arch::Arm64) => &[PackageKind::Dmg, PackageKind::MacZip, PackageKind::MacTarGz, PackageKind::MacPkg],
        (Os::Windows, Arch::X64) => &[PackageKind::PortableZip, PackageKind::SetupExe, PackageKind::Msi],
        _ => &[],
    }
}

/// Whether a checked entry's source can vouch for its kind: a Flatpak install is only
/// ever verified through the Flathub signature, never through a file digest, and a
/// Flathub signature never vouches for a plain file.
#[must_use]
pub fn source_carries_kind(source: Source, kind: PackageKind) -> bool {
    match source {
        Source::Digest | Source::Winget | Source::Homebrew => kind != PackageKind::Flatpak,
        Source::Flathub => kind == PackageKind::Flatpak,
    }
}

/// The system and architecture names of `platform` in the catalog files.
pub fn names(platform: Platform) -> Option<(&'static str, &'static str)> {
    let arch = match platform.arch {
        Arch::X64 => "x64",
        Arch::Arm64 => "arm64",
        _ => return None,
    };
    let system = match platform.os {
        Os::MacOs => "macos",
        Os::Linux => "linux",
        Os::Windows => "windows",
        Os::FreeBsd => "freebsd",
    };
    Some((system, arch))
}

/// The platform the catalog files name `system`/`architecture`, when it is one of theirs.
pub fn platform_of(system: &str, architecture: &str) -> Option<Platform> {
    use crate::platform::{Os, Platform};
    let os = match system {
        "macos" => Os::MacOs,
        "linux" => Os::Linux,
        "windows" => Os::Windows,
        "freebsd" => Os::FreeBsd,
        _ => return None,
    };
    let arch = match architecture {
        "x64" => Arch::X64,
        "arm64" => Arch::Arm64,
        _ => return None,
    };
    Some(Platform { os, arch })
}

/// Whether the entry is still valid on `today`: neither stale nor from the future.
pub fn fresh(entry: &AutoCheck, today: Date) -> bool {
    entry
        .date
        .parse::<Date>()
        .is_ok_and(|checked| today.since(checked).is_ok_and(|span| (0..=STALE_AFTER_DAYS).contains(&i64::from(span.get_days()))))
}

/// The entries worth using in this run: enabled, fresh on `today` (none when the day is unknown)
/// and with a recipe compiled into this version of the app.
pub fn usable(auto: &AutoChecked, today: Option<Date>, known: impl Fn(&str) -> bool) -> AutoChecked {
    let mut kept = AutoChecked::new();
    let Some(today) = today else { return kept };
    for (system, architectures) in auto {
        for (architecture, entries) in architectures {
            let fresh: BTreeMap<_, _> = entries
                .iter()
                .filter(|(id, entry)| !entry.expired && known(id) && fresh(entry, today))
                .map(|(id, entry)| (id.clone(), entry.clone()))
                .collect();
            if !fresh.is_empty() {
                kept.entry(system.clone()).or_default().insert(architecture.clone(), fresh);
            }
        }
    }
    kept
}

/// Marks the entries that are no longer fresh on `today` (all of them when the day is unknown).
pub fn mark_expired(auto: &mut AutoChecked, today: Option<Date>) {
    for entry in auto.values_mut().flat_map(BTreeMap::values_mut).flat_map(BTreeMap::values_mut) {
        entry.expired = !today.is_some_and(|today| fresh(entry, today));
    }
}

/// The entries of one of `stems` on `platform` that install something with this version of the launcher.
fn entries_of<'a>(auto: &'a AutoChecked, stems: &'a [&str], platform: Platform) -> impl Iterator<Item = &'a AutoCheck> {
    let entries = names(platform).and_then(|(system, architecture)| auto.get(system).and_then(|architectures| architectures.get(architecture)));
    stems.iter().filter_map(move |id| entries.and_then(|entries| entries.get(*id))).filter(move |entry| crate::standard::installable(entry, platform))
}

/// The app's entry here, of any tag, expired or not: what an update of an installed copy carries over
/// ([`crate::live_update`]).
pub fn entry_of<'a>(auto: &'a AutoChecked, stems: &'a [&str], platform: Platform) -> Option<&'a AutoCheck> {
    entries_of(auto, stems, platform).next()
}

/// Whether the app goes by an automatic check here, expired or not: then only the checked package is
/// ever taken.
pub fn checked(auto: &AutoChecked, stems: &[&str], platform: Platform) -> bool {
    entries_of(auto, stems, platform).next().is_some()
}

/// The release tag the app's automatic check here is bound to, when it has one (expired or not).
pub fn checked_tag<'a>(auto: &'a AutoChecked, stems: &'a [&str], platform: Platform) -> Option<&'a str> {
    entries_of(auto, stems, platform).next().map(|entry| entry.tag.as_str())
}

/// Whether the app has a check here that can still install something.
pub fn current(auto: &AutoChecked, stems: &[&str], platform: Platform) -> bool {
    entries_of(auto, stems, platform).any(|entry| !entry.expired)
}

/// Whether the automatic checks in `auto` let `app` take `(asset, kind)` of `release` on `platform`:
/// an entry of one of its ids, on a proven format, for this very tag, file and hash — and, for a
/// third-party channel, this very publisher URL. The launcher reads the hash from the publisher
/// again at install time, so a replaced file is never taken.
pub fn passed(auto: &AutoChecked, stems: &[&str], platform: Platform, release: &Release, asset: &crate::release::Asset, kind: PackageKind) -> bool {
    entries_of(auto, stems, platform).any(|entry| {
        !entry.expired
            && entry.kind == kind
            && entry.tag == release.tag
            && entry.asset == asset.name
            && asset.sha256.as_deref() == Some(entry.sha256.as_str())
            && entry.url.as_deref().is_none_or(|url| url == asset.url)
    })
}

/// The entry that lets `app` take `asset` (of `kind`) of `release` on `platform`, if there is one: the data an install of a
/// checked package runs on (its tag, file, hash and size, and the format it was checked as).
pub fn passed_entry<'a>(
    auto: &'a AutoChecked,
    stems: &'a [&str],
    platform: Platform,
    release: &Release,
    asset: &crate::release::Asset,
    kind: PackageKind,
) -> Option<&'a AutoCheck> {
    entries_of(auto, stems, platform).find(|entry| {
        !entry.expired
            && entry.kind == kind
            && entry.tag == release.tag
            && entry.asset == asset.name
            && asset.sha256.as_deref() == Some(entry.sha256.as_str())
            && entry.url.as_deref().is_none_or(|url| url == asset.url)
    })
}

/// The checked package of `release`, in one of `kinds`, if this release is the checked one.
pub fn passed_asset<'a>(
    auto: &AutoChecked,
    stems: &[&str],
    platform: Platform,
    release: &'a Release,
    kinds: &[PackageKind],
) -> Option<(&'a crate::release::Asset, PackageKind)> {
    kinds.iter().find_map(|kind| release.assets.iter().find(|asset| passed(auto, stems, platform, release, asset, *kind)).map(|asset| (asset, *kind)))
}

/// Puts the checked files of `repo`'s release `tag` on this system into `assets`. A release read from
/// github.com's pages (the API's quota spent, or the API blocked) lists only what its checksum
/// manifest names, so without this a checked app would have nothing to install; the signed entry says
/// the file and its hash, and the download must match it. A hash the publisher's answer already
/// gives is left as it is, so a replaced file still fails [`passed`].
pub fn add_checked_assets(repo: &str, tag: &str, assets: &mut Vec<crate::release::Asset>) {
    let Some(platform) = Platform::current() else { return };
    add_from(&active(), crate::standard::apps(), platform, repo, tag, assets);
}

/// `www.` iniziale tolto: solo l'alias convenzionale dello stesso sito.
fn bare_host(host: &str) -> &str {
    host.strip_prefix("www.").unwrap_or(host)
}

/// The decoded path, or `None` when it plays tricks: encoded separators
/// (`%2f`, `%5c`), leftover escapes, or `.`/`..` segments after decoding, so
/// `/%2e%2e/` never climbs out of the repository it names.
fn normalized_path(raw: &str) -> Option<String> {
    if raw.bytes().any(|b| b == b'\\') {
        return None;
    }
    let mut path = String::with_capacity(raw.len());
    let mut bytes = raw.bytes();
    while let Some(b) = bytes.next() {
        if b == b'%' {
            let (hi, lo) = (bytes.next()?, bytes.next()?);
            let byte = u8::from_str_radix(&String::from_utf8_lossy(&[hi, lo]), 16).ok()?;
            if matches!(byte, b'/' | b'\\') {
                return None;
            }
            path.push(byte as char);
        } else {
            path.push(b as char);
        }
    }
    if path.contains('%') {
        return None;
    }
    let mut clean = String::with_capacity(path.len());
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            return None;
        }
        clean.push('/');
        clean.push_str(segment);
    }
    Some(if clean.is_empty() { "/".to_string() } else { clean })
}

/// Whether a third-party download URL stays inside the app author's own exact
/// repository or domain: `https://github.com/<repo>/releases/download/…`, the
/// project path on a shared host (`gitlab.com/<gruppo>/<app>/…`,
/// `sourceforge.net/projects/<app>/…`), or the card's own website host
/// exactly (`www.` aside) — never any other subdomain, and never a
/// third-party packager. Anything else is refused, even with a hash, and "by
/// name" entries without a URL never reach an install.
pub fn third_party_url_ok(app: &crate::CraftApp, url: &str) -> bool {
    let Some(host) = https_host(url) else { return false };
    let Some(path) = normalized_path(url_path(url)) else { return false };
    if let Some(repo) = app_repo(app)
        && host == "github.com"
    {
        // `owner/repo` non distingue maiuscole su GitHub; il resto del percorso sì.
        return path.to_ascii_lowercase().starts_with(&format!("/{repo}/releases/download/"));
    }
    let Some((site, site_path)) = site_parts(app) else { return false };
    if host == "github.com" {
        return false;
    }
    if is_shared_host(&site) {
        return site_path != "/" && host == site && (path == site_path || path.starts_with(&format!("{site_path}/")));
    }
    bare_host(&host) == bare_host(&site)
}

/// Whether the checked package asks Windows for permission for a machine installation.
#[must_use]
pub fn machine_scope(entry: &AutoCheck) -> bool {
    entry.scope.as_deref() == Some("machine")
        && (entry.source == Source::Winget || (entry.source == Source::Digest && entry.kind == PackageKind::Msi))
}

/// Whether `installed` already has the third-party file's own version: with a
/// manifest or cask behind the release, the copy is current once it reports
/// the file's version, and no newer package is offered until the manifest or
/// cask catches up (or the author's own file passes, as a digest entry).
#[must_use]
pub fn file_version_is_current(entry: &AutoCheck, release_version: Option<&crate::version::Version>, installed: &crate::version::Version) -> bool {
    if !matches!(entry.source, Source::Winget | Source::Homebrew) {
        return false;
    }
    let (Some(wanted), Some(tagged)) = (entry.file_version.as_deref().and_then(crate::version::parse_package), release_version) else {
        return false;
    };
    // Behind means the file's version reads older than the release: current
    // is the installed copy reporting the file's version (or newer).
    crate::version::is_newer(tagged, &wanted) && crate::version::compare(installed, &wanted) != std::cmp::Ordering::Less
}

/// The `owner/name` release repository when the card names one on GitHub.
fn app_repo(app: &crate::CraftApp) -> Option<String> {
    let repo = app.release_repository();
    let (owner, name) = repo.split_once('/')?;
    if owner.is_empty() || name.is_empty() || name.contains('/') {
        return None;
    }
    if !repo.bytes().all(|b| b.is_ascii_alphanumeric() || b"./-_".contains(&b)) {
        return None;
    }
    Some(repo.to_ascii_lowercase())
}

/// The website's host and normalized path.
fn site_parts(app: &crate::CraftApp) -> Option<(String, String)> {
    let site = app.website();
    let site = site.strip_prefix("https://").or_else(|| site.strip_prefix("http://")).unwrap_or(&site);
    let (host, rest) = match site.split_once('/') {
        Some((host, rest)) => (host, format!("/{rest}")),
        None => (site, "/".to_string()),
    };
    if host.is_empty() || host.contains(['@', ':', ' ', '\\', '%']) {
        return None;
    }
    Some((host.to_ascii_lowercase(), normalized_path(&rest)?))
}

/// Hosts shared between unrelated projects — the site itself and its
/// subdomains: only the exact site host plus the card's own project path on
/// it ever count.
fn is_shared_host(site: &str) -> bool {
    let site = bare_host(site);
    ["github.io", "gitlab.io", "sourceforge.net", "sourceforge.io", "gitlab.com", "github.com"]
        .iter()
        .any(|shared| site == *shared || site.ends_with(&format!(".{shared}")))
}

/// The path (with query and fragment) of an `https://` URL.
fn url_path(url: &str) -> &str {
    let rest = url.strip_prefix("https://").unwrap_or(url);
    match rest.split_once('/') {
        Some((_, path)) => &rest[rest.len() - path.len() - 1..],
        None => "/",
    }
}

/// The host of an `https://` URL without user, port, query or fragment tricks.
fn https_host(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    if url.contains([' ', '\\', '?', '#']) {
        return None;
    }
    let authority = rest.split('/').next()?;
    if authority.is_empty() || authority.contains(['@', ':', '%']) {
        return None;
    }
    Some(authority.to_ascii_lowercase())
}

fn add_from(auto: &AutoChecked, apps: &[crate::CraftApp], platform: Platform, repo: &str, tag: &str, assets: &mut Vec<crate::release::Asset>) {
    for app in apps.iter().filter(|app| app.release_repository() == repo) {
        let stems: Vec<&str> = app.stems().collect();
        for entry in entries_of(auto, &stems, platform).filter(|entry| entry.tag == tag && entry.size > 0) {
            if entry.url.as_deref().is_some_and(|url| !third_party_url_ok(app, url)) {
                continue;
            }
            let url = entry.url.clone().unwrap_or_else(|| format!("{}{tag}/{}", crate::release::download_prefix(repo), entry.asset));
            match assets.iter_mut().find(|asset| asset.name == entry.asset) {
                Some(asset) => {
                    asset.sha256.get_or_insert_with(|| entry.sha256.clone());
                    if asset.size == 0 {
                        asset.size = entry.size;
                    }
                    if asset.url != url && entry.url.is_some() {
                        asset.url = url.clone();
                    }
                }
                None => assets.push(crate::release::Asset { name: entry.asset.clone(), size: entry.size, url, sha256: Some(entry.sha256.clone()) }),
            }
        }
    }
}

static RUN: std::sync::RwLock<Option<AutoChecked>> = std::sync::RwLock::new(None);

thread_local! {
    /// What a test chose for itself. Tests run on their own threads, so each one sees only its own state and the
    /// others cannot change it half-way. Nothing sets it outside tests, so a run reads `RUN`.
    static TEST_RUN: std::cell::RefCell<Option<AutoChecked>> = const { std::cell::RefCell::new(None) };
}

/// Reads the checks of this run: the test's own state on a thread that chose one, otherwise the run's.
fn with_run<R>(read: impl FnOnce(Option<&AutoChecked>) -> R) -> R {
    TEST_RUN.with(|own| match own.borrow().as_ref() {
        Some(auto) => read(Some(auto)),
        None => read(RUN.read().unwrap_or_else(|poisoned| poisoned.into_inner()).as_ref()),
    })
}

/// The automatic checks of this run, chosen once at start-up from the signed list. `false` when
/// they were already chosen: the first choice stands.
pub fn install(auto: AutoChecked) -> bool {
    if TEST_RUN.with(|own| own.borrow().is_some()) {
        return false;
    }
    install_in(&RUN, auto)
}

/// The rule of `install` on a given slot: the first choice stands.
fn install_in(slot: &std::sync::RwLock<Option<AutoChecked>>, auto: AutoChecked) -> bool {
    let mut run = slot.write().unwrap_or_else(|poisoned| poisoned.into_inner());
    if run.is_some() {
        return false;
    }
    *run = Some(auto);
    true
}

/// Replaces the checks this thread sees, whatever they were: for tests, so each one sets the exact state it
/// needs, on its own thread, and none depends on the order or the company of the others.
pub fn reset_for_test(auto: AutoChecked) {
    TEST_RUN.with(|own| *own.borrow_mut() = Some(auto));
}

/// The automatic checks of this run; empty when none were installed (tests, the egui shell).
pub fn active() -> AutoChecked {
    with_run(|auto| auto.cloned().unwrap_or_default())
}

/// The commit this signed catalog checked for a particular Flathub app.
pub(crate) fn catalog_flathub_commit(app: &str, flatpak_id: &str) -> Option<String> {
    with_run(|auto| {
        let entry = auto?.get("linux")?.get("x64")?.get(app)?;
        (!entry.expired && entry.source == Source::Flathub && entry.kind == PackageKind::Flatpak && entry.asset == flatpak_id)
            .then(|| entry.sha256.clone())
    })
}

/// The ids with a check that has not expired, for one system and architecture.
pub fn ids(auto: &AutoChecked, system: &str, architecture: &str) -> BTreeSet<String> {
    let entries = auto.get(system).and_then(|architectures| architectures.get(architecture));
    entries.map(|entries| entries.iter().filter(|(_, entry)| !entry.expired).map(|(id, _)| id.clone()).collect()).unwrap_or_default()
}

/// Why an app has no «Installa» on a system, read from the signed list alone: a code the page turns into a short
/// sentence. The page never guesses a reason; an app with no code here has none to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NotOffered {
    /// The launcher runs no automatic check on this system or chip.
    System,
    /// No check names this app here: nothing proves a package the launcher can take.
    Unchecked,
    /// The checked package is in a format the launcher does not install yet.
    Format,
    /// The checked package is a system installer (`.pkg`).
    InstallerPkg,
    /// The checked package holds a bare program, not an app.
    ProgramWithoutApp,
    /// The checked package is an archive inside an archive.
    NestedArchive,
    /// The checked package needs a launcher rule this version does not have.
    NeedsRule,
    /// A folder package (`.tar.gz`, `.zip`, `.deb`) whose entry does not say how the folder starts the app.
    Layout,
    /// A macOS package whose entry carries no bundle identity (id, name, team) to pin the publisher with.
    NoIdentity,
    /// The check is older than [`STALE_AFTER_DAYS`].
    Expired,
}

/// Why `id` is not offered «Installa» on `platform`, from `recipes` (every check of the list, the expired ones marked).
/// `None` when the list gives no static reason: the app has a fresh, installable check, so only today's release can
/// still stand in the way. The caller leaves out the proven apps and the ones with a compiled consent recipe.
pub fn not_offered(recipes: &AutoChecked, id: &str, platform: Platform) -> Option<NotOffered> {
    let Some((system, architecture)) = names(platform).filter(|_| !proven_kinds(platform).is_empty()) else {
        return Some(NotOffered::System);
    };
    let Some(entry) = recipes.get(system).and_then(|architectures| architectures.get(architecture)).and_then(|entries| entries.get(id)) else {
        return Some(NotOffered::Unchecked);
    };
    if crate::standard::installable(entry, platform) {
        return entry.expired.then_some(NotOffered::Expired);
    }
    Some(match entry.rule.as_deref() {
        Some("installatore_pkg") => NotOffered::InstallerPkg,
        Some("eseguibile_senza_app") => NotOffered::ProgramWithoutApp,
        Some("archivio_nell_archivio") => NotOffered::NestedArchive,
        Some(_) => NotOffered::NeedsRule,
        None if !proven_kinds(platform).contains(&entry.kind) => NotOffered::Format,
        None if entry.kind == PackageKind::TarGzFolder => NotOffered::Layout,
        None if platform.os == Os::MacOs => NotOffered::NoIdentity,
        None => NotOffered::NeedsRule,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: &str = "2026-11-30";

    fn entry(kind: PackageKind, date: &str) -> AutoCheck {
        AutoCheck {
            date: date.into(),
            tag: "v1.0".into(),
            asset: "alpha-1.0-linux-x86_64.AppImage".into(),
            kind,
            sha256: "a".repeat(64),
            size: 1,
            source: Source::Digest,
            url: None,
            scope: None,
            file_version: None,
            sample: false,
            mac: None,
            rule: None,
            archive: None,
            expired: false,
        }
    }

    fn auto_with(kind: PackageKind, date: &str) -> AutoChecked {
        BTreeMap::from([("linux".to_string(), BTreeMap::from([("x64".to_string(), BTreeMap::from([("alpha".to_string(), entry(kind, date))]))]))])
    }

    fn release(name: &str, sha256: Option<&str>) -> Release {
        Release {
            tag: "v1.0".into(),
            assets: vec![crate::release::Asset { name: name.into(), size: 1, url: String::new(), sha256: sha256.map(str::to_string) }],
            ..Default::default()
        }
    }

    fn today() -> Date {
        DAY.parse().unwrap()
    }

    fn passed_with(auto: &AutoChecked, release: &Release, asset: &crate::release::Asset, kind: PackageKind) -> bool {
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        passed(auto, &["alpha"], linux, release, asset, kind)
    }

    #[test]
    fn a_fresh_entry_on_a_proven_format_takes_its_exact_package() {
        let auto = auto_with(PackageKind::AppImage, DAY);
        let release = release("alpha-1.0-linux-x86_64.AppImage", Some(&"a".repeat(64)));
        let asset = &release.assets[0];
        assert!(passed_with(&auto, &release, asset, PackageKind::AppImage));
    }

    #[test]
    fn another_file_hash_tag_or_format_is_never_taken() {
        let auto = auto_with(PackageKind::AppImage, DAY);
        let release = release("alpha-1.0-linux-x86_64.AppImage", Some(&"a".repeat(64)));
        let asset = &release.assets[0];
        assert!(
            !passed_with(&auto, &release, &crate::release::Asset { name: "other.AppImage".into(), ..asset.clone() }, PackageKind::AppImage),
            "another file"
        );
        assert!(
            !passed_with(&auto, &release, &crate::release::Asset { sha256: Some("b".repeat(64)), ..asset.clone() }, PackageKind::AppImage),
            "another hash"
        );
        assert!(
            !passed_with(&auto, &release, &crate::release::Asset { sha256: None, ..asset.clone() }, PackageKind::AppImage),
            "no published hash at install time"
        );
        let other_tag = Release { tag: "v1.1".into(), ..release.clone() };
        assert!(!passed_with(&auto, &other_tag, &other_tag.assets[0], PackageKind::AppImage), "another release");
        assert!(!passed_with(&auto, &release, asset, PackageKind::Deb), "another format");
        assert!(!passed_with(&AutoChecked::new(), &release, asset, PackageKind::AppImage), "no check, nothing taken");
    }

    #[test]
    fn a_system_without_a_proven_format_stays_off() {
        let asset = crate::release::Asset { name: "alpha-1.0-macos-arm64.dmg".into(), size: 1, url: String::new(), sha256: Some("a".repeat(64)) };
        let mut mac: AutoChecked = BTreeMap::new();
        mac.insert(
            "macos".to_string(),
            BTreeMap::from([(
                "arm64".to_string(),
                BTreeMap::from([("alpha".to_string(), AutoCheck { asset: "alpha-1.0-macos-arm64.dmg".to_string(), ..entry(PackageKind::Dmg, DAY) })]),
            )]),
        );
        let release = Release { tag: "v1.0".into(), assets: vec![asset.clone()], ..Default::default() };
        // macOS takes a checked image only with the identity that pins its publisher, and never one that
        // needs a rule this version does not have.
        let arm = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        assert!(!passed(&mac, &["alpha"], arm, &release, &asset, PackageKind::Dmg), "no identity");
        let identity = MacIdentity {
            bundle_id: Some("org.alpha".into()),
            bundle_name: Some("Alpha".into()),
            team: Some("ABCDE12345".into()),
            ..Default::default()
        };
        let mut complete = mac.clone();
        for entry in complete.values_mut().flat_map(|a| a.values_mut()).flat_map(|e| e.values_mut()) {
            entry.mac = Some(identity.clone());
        }
        assert!(passed(&complete, &["alpha"], arm, &release, &asset, PackageKind::Dmg));
        let ruled = |rule: &str| {
            let mut ruled = complete.clone();
            for entry in ruled.values_mut().flat_map(|a| a.values_mut()).flat_map(|e| e.values_mut()) {
                entry.rule = Some(rule.into());
            }
            ruled
        };
        assert!(!passed(&ruled("installatore_pkg"), &["alpha"], arm, &release, &asset, PackageKind::Dmg));
        // A rule this version has: the checked file is taken, and installed only behind the person's yes.
        assert!(passed(&ruled("licenza_dmg_con_consenso"), &["alpha"], arm, &release, &asset, PackageKind::Dmg));
        for system in [
            Platform { os: Os::MacOs, arch: Arch::X64 },
            Platform { os: Os::Linux, arch: Arch::Arm64 },
            Platform { os: Os::Windows, arch: Arch::Arm64 },
            Platform { os: Os::FreeBsd, arch: Arch::X64 },
        ] {
            assert!(proven_kinds(system).is_empty(), "{system:?}");
        }
        assert!(
            !passed(&mac, &["alpha"], Platform { os: Os::Linux, arch: Arch::X64 }, &release, &asset, PackageKind::Dmg),
            "the entry is for another system"
        );
    }

    /// A release read from github.com's pages names no package: the checked file comes from the entry,
    /// only for its own tag and repository, and a hash the publisher gave is never overwritten.
    #[test]
    fn a_release_without_the_checked_file_gets_it_from_the_entry() {
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let app = crate::curated::HANDY;
        let auto = BTreeMap::from([(
            "linux".to_string(),
            BTreeMap::from([("x64".to_string(), BTreeMap::from([("handy".to_string(), entry(PackageKind::AppImage, DAY))]))]),
        )]);
        let mut assets = vec![];
        add_from(&auto, &[app], linux, app.repo, "v2.0", &mut assets);
        add_from(&auto, &[app], linux, "someone/else", "v1.0", &mut assets);
        assert!(assets.is_empty());
        add_from(&auto, &[app], linux, app.repo, "v1.0", &mut assets);
        assert!(assets.iter().any(|asset| asset.url.starts_with("https://github.com/cjpais/Handy/releases/download/v1.0/") && asset.size > 0));
        let published = "b".repeat(64);
        if let Some(asset) = assets.first_mut() {
            asset.sha256 = Some(published.clone());
        }
        add_from(&auto, &[app], linux, app.repo, "v1.0", &mut assets);
        assert_eq!((assets.len(), assets.first().and_then(|asset| asset.sha256.clone())), (1, Some(published)));
    }

    /// A third-party channel takes exactly the publisher URL its manifest or
    /// cask names, only inside the author's own repository or domain — never
    /// another file, hash or address, and never without a hash.
    #[test]
    fn a_third_party_entry_takes_only_its_own_publisher_file() {
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let url = "https://github.com/cjpais/Handy/releases/download/v1.0/Handy.exe";
        let mut winget = entry(PackageKind::SetupExe, DAY);
        winget.source = Source::Winget;
        winget.url = Some(url.into());
        winget.asset = "Handy.exe".into();
        let auto = BTreeMap::from([("windows".to_string(), BTreeMap::from([("x64".to_string(), BTreeMap::from([("handy".to_string(), winget)]))]))]);
        let release = Release {
            tag: "v1.0".into(),
            assets: vec![crate::release::Asset { name: "Handy.exe".into(), size: 1, url: url.into(), sha256: Some("a".repeat(64)) }],
            ..Default::default()
        };
        let asset = &release.assets[0];
        assert!(passed(&auto, &["handy"], windows, &release, asset, PackageKind::SetupExe));
        for changed in [
            crate::release::Asset { name: "Other.exe".into(), ..asset.clone() },
            crate::release::Asset { sha256: Some("b".repeat(64)), ..asset.clone() },
            crate::release::Asset { sha256: None, ..asset.clone() },
            crate::release::Asset { url: "https://evil.example/Handy.exe".into(), ..asset.clone() },
        ] {
            assert!(!passed(&auto, &["handy"], windows, &release, &changed, PackageKind::SetupExe), "{changed:?}");
        }
        // The author's own exact host passes (www. aside), anyone else's does not —
        // even a subdomain of it.
        let app = crate::curated::HANDY;
        assert!(third_party_url_ok(&app, url));
        assert!(third_party_url_ok(&app, "https://handy.computer/Handy-1.0.exe"));
        assert!(third_party_url_ok(&app, "https://www.handy.computer/Handy-1.0.exe"));
        assert!(!third_party_url_ok(&app, "https://attacker.handy.computer/Handy-1.0.exe"));
        assert!(!third_party_url_ok(&app, "https://evil.example/Handy.exe"));
        assert!(!third_party_url_ok(&app, "http://github.com/cjpais/Handy/releases/download/v1.0/Handy.exe"));
        // Encoded dot segments never climb out of the repository.
        assert!(!third_party_url_ok(&app, "https://github.com/cjpais/Handy/releases/download/v1.0/%2e%2e/%2e%2e/x.exe"));
        assert!(!third_party_url_ok(&app, "https://github.com/cjpais/Handy/releases/download/v1.0/../x.exe"));
        // A query changes what is fetched, so it never validates.
        assert!(!third_party_url_ok(&app, "https://handy.computer/Handy-1.0.exe?file=other.exe"));
        // No subdomain of the author's domain counts, and a third-party packager never does.
        assert!(!third_party_url_ok(&crate::curated::ELEMENT, "https://packages.element.io/desktop/install/win32/x64/Element%20Setup%201.12.36.exe"));
        assert!(!third_party_url_ok(&crate::curated::ELEMENT, "https://todesktop.example/Element%20Setup%201.12.36.exe"));
        // On a shared host only the card's own project path counts.
        assert!(third_party_url_ok(&crate::curated::NORMCAP, "https://dynobo.github.io/normcap/NormCap.exe"));
        assert!(!third_party_url_ok(&crate::curated::NORMCAP, "https://other.github.io/NormCap.exe"));
        assert!(!third_party_url_ok(&crate::curated::NORMCAP, "https://dynobo.github.io/other/NormCap.exe"));
    }

    #[test]
    fn an_entry_goes_stale_after_thirty_days_and_never_comes_from_the_future() {
        assert!(fresh(&entry(PackageKind::AppImage, DAY), today()));
        assert!(fresh(&entry(PackageKind::AppImage, "2026-10-31"), today()));
        assert!(!fresh(&entry(PackageKind::AppImage, "2026-10-30"), today()));
        assert!(!fresh(&entry(PackageKind::AppImage, "2026-12-01"), today()));
        assert!(!fresh(&entry(PackageKind::AppImage, "yesterday"), today()));
    }

    #[test]
    fn the_entries_of_a_run_are_fresh_and_have_a_recipe() {
        let mut auto = auto_with(PackageKind::AppImage, "2026-10-01");
        auto.get_mut("linux")
            .unwrap()
            .get_mut("x64")
            .unwrap()
            .extend([("beta".to_string(), entry(PackageKind::AppImage, DAY)), ("gamma".to_string(), entry(PackageKind::AppImage, DAY))]);
        let known = |id: &str| id != "gamma";
        let kept = usable(&auto, Some(today()), known);
        assert_eq!(ids(&kept, "linux", "x64"), BTreeSet::from(["beta".to_string()]));
        assert!(usable(&auto, None, known).is_empty(), "an unknown day keeps nothing");
        assert_eq!(ids(&auto, "linux", "x64").len(), 3);
        assert!(ids(&auto, "macos", "arm64").is_empty());
    }

    #[test]
    fn every_proven_format_has_an_app_that_was_proven_there_with_it() {
        let list: serde_json::Value = serde_json::from_str(include_str!("../../../apps/shiftanything-tauri-proof/verified-platforms.json")).unwrap();
        for (os, system) in [(Os::MacOs, "macos"), (Os::Linux, "linux"), (Os::Windows, "windows"), (Os::FreeBsd, "freebsd")] {
            for (arch, architecture) in [(Arch::Arm64, "arm64"), (Arch::X64, "x64")] {
                let platform = Platform { os, arch };
                for kind in proven_kinds(platform) {
                    let proven = crate::curated::NATIVE_APPS.iter().filter(|app| {
                        let stems: Vec<&str> = app.stems().collect();
                        app.installs(*kind)
                            && list[system][architecture].as_array().is_some_and(|ids| stems.iter().any(|stem| ids.iter().any(|id| id == stem)))
                    });
                    let count = proven.count();
                    assert!(count > 0, "{kind:?} is not proven on {system}/{architecture}: take it out of `proven_kinds`");
                }
            }
        }
    }

    #[test]
    fn the_checks_of_a_run_are_chosen_once() {
        // The slot is the test's own, so the run's `RUN` that other tests read is never touched.
        let slot = std::sync::RwLock::new(None);
        assert!(install_in(&slot, AutoChecked::new()), "the first choice is taken");
        assert!(!install_in(&slot, auto_with(PackageKind::AppImage, DAY)), "a second choice never replaces the first");
        let kept = slot.read().unwrap().clone().unwrap();
        assert!(kept.is_empty(), "the first choice stands");
        reset_for_test(AutoChecked::new());
        assert!(active().is_empty());
        reset_for_test(auto_with(PackageKind::AppImage, DAY));
        assert_eq!(ids(&active(), "linux", "x64").len(), 1, "a test sets the exact state it needs");
        reset_for_test(AutoChecked::new());
    }

    #[test]
    fn an_entry_reads_and_writes_as_the_catalog_file_carries_it() {
        let entry = entry(PackageKind::AppImage, DAY);
        let json = serde_json::to_value(&entry).unwrap();
        assert_eq!(json["kind"], "AppImage");
        assert_eq!(json["source"], "digest");
        let back: AutoCheck = serde_json::from_value(json).unwrap();
        assert_eq!(back, entry);
        // A `sums` source no longer exists: such an entry does not even read.
        assert!(serde_json::from_value::<AutoCheck>(
            serde_json::json!({"date": DAY, "tag": "v1", "asset": "a", "kind": "Dmg", "sha256": "a".repeat(64), "source": "sums", "sample": true}),
        )
        .is_err());
        assert!(serde_json::from_value::<AutoCheck>(serde_json::json!({"date": DAY, "tag": "v1", "asset": "a", "kind": "exe", "sha256": "a".repeat(64), "source": "digest", "sample": true})).is_err());
    }
    fn checked_on(system: &str, architecture: &str, entry: AutoCheck) -> AutoChecked {
        BTreeMap::from([(system.to_string(), BTreeMap::from([(architecture.to_string(), BTreeMap::from([("alpha".to_string(), entry)]))]))])
    }

    /// Each reason the page can show is told apart by what the list says, and a fresh installable check gives none.
    #[test]
    fn an_app_without_installa_gets_the_reason_the_list_gives() {
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let ruled = |rule: &str| AutoCheck { rule: Some(rule.into()), ..entry(PackageKind::Dmg, DAY) };
        let on_mac = |entry| checked_on("macos", "arm64", entry);
        let reason = |auto: &AutoChecked, platform| not_offered(auto, "alpha", platform);
        assert_eq!(reason(&auto_with(PackageKind::AppImage, DAY), linux), None);
        assert_eq!(reason(&AutoChecked::new(), linux), Some(NotOffered::Unchecked));
        assert_eq!(reason(&AutoChecked::new(), Platform { os: Os::Linux, arch: Arch::Arm64 }), Some(NotOffered::System));
        assert_eq!(reason(&auto_with(PackageKind::Msi, DAY), linux), Some(NotOffered::Format));
        assert_eq!(
            reason(&auto_with(PackageKind::TarGzFolder, DAY), linux),
            Some(NotOffered::Layout),
            "a folder package is a proven format here, but its entry has no folder shape"
        );
        let mut expired = auto_with(PackageKind::AppImage, DAY);
        mark_expired(&mut expired, Some("2027-02-01".parse().unwrap()));
        assert_eq!(reason(&expired, linux), Some(NotOffered::Expired));
        assert_eq!(reason(&on_mac(ruled("installatore_pkg")), mac), Some(NotOffered::InstallerPkg));
        assert_eq!(reason(&on_mac(ruled("eseguibile_senza_app")), mac), Some(NotOffered::ProgramWithoutApp));
        assert_eq!(reason(&on_mac(ruled("archivio_nell_archivio")), mac), Some(NotOffered::NestedArchive));
        assert_eq!(
            reason(&on_mac(ruled("apri_senza_firma_con_consenso")), mac),
            Some(NotOffered::NeedsRule),
            "a consent rule with no readable bundle"
        );
        assert_eq!(reason(&on_mac(entry(PackageKind::Dmg, DAY)), mac), Some(NotOffered::NoIdentity));
    }

    #[test]
    fn checked_msis_and_winget_manifests_ask_windows_for_permission_at_machine_scope() {
        let winget_machine = AutoCheck { source: Source::Winget, scope: Some("machine".into()), ..entry(PackageKind::SetupExe, DAY) };
        assert!(machine_scope(&winget_machine));
        let winget_user = AutoCheck { source: Source::Winget, scope: None, ..entry(PackageKind::SetupExe, DAY) };
        assert!(!machine_scope(&winget_user));
        let winget_other = AutoCheck { source: Source::Winget, scope: Some("user".into()), ..entry(PackageKind::SetupExe, DAY) };
        assert!(!machine_scope(&winget_other));
        let digest_machine = AutoCheck { source: Source::Digest, scope: Some("machine".into()), ..entry(PackageKind::SetupExe, DAY) };
        assert!(!machine_scope(&digest_machine));
        let homebrew_machine = AutoCheck { source: Source::Homebrew, scope: Some("machine".into()), ..entry(PackageKind::Dmg, DAY) };
        assert!(!machine_scope(&homebrew_machine));
        let msi = entry(PackageKind::Msi, DAY);
        assert!(!machine_scope(&msi));
        assert!(machine_scope(&AutoCheck { scope: Some("machine".into()), ..msi }));
    }

    #[test]
    fn a_copy_reporting_the_behind_file_version_is_current_until_the_channel_catches_up() {
        let behind = AutoCheck { source: Source::Winget, scope: None, file_version: Some("1.13.1".into()), ..entry(PackageKind::SetupExe, DAY) };
        let release = crate::version::parse("1.14.0").unwrap();
        assert!(file_version_is_current(&behind, Some(&release), &crate::version::parse("1.13.1").unwrap()));
        assert!(file_version_is_current(&behind, Some(&release), &crate::version::parse("1.13.5").unwrap()));
        assert!(!file_version_is_current(&behind, Some(&release), &crate::version::parse("1.12.0").unwrap()));
        let caught_up = AutoCheck { file_version: Some("1.14.0".into()), ..behind.clone() };
        assert!(!file_version_is_current(&caught_up, Some(&release), &crate::version::parse("1.14.0").unwrap()));
        let digest = AutoCheck { source: Source::Digest, file_version: None, ..entry(PackageKind::SetupExe, DAY) };
        assert!(!file_version_is_current(&digest, Some(&release), &crate::version::parse("1.14.0").unwrap()));
        assert!(!file_version_is_current(&behind, None, &crate::version::parse("1.13.1").unwrap()));
        let two_part = AutoCheck { file_version: Some("2025.4".into()), ..behind.clone() };
        let tagged = crate::version::parse("2025.12.0").unwrap();
        assert!(file_version_is_current(&two_part, Some(&tagged), &crate::version::parse("2025.4.0").unwrap()));
    }

    #[test]
    fn a_flatpak_is_only_ever_vouched_by_flathub_and_vice_versa() {
        assert!(source_carries_kind(Source::Flathub, PackageKind::Flatpak));
        assert!(source_carries_kind(Source::Digest, PackageKind::AppImage));
        assert!(!source_carries_kind(Source::Digest, PackageKind::Flatpak));
        assert!(!source_carries_kind(Source::Flathub, PackageKind::AppImage));
        assert!(!source_carries_kind(Source::Flathub, PackageKind::Dmg));
        assert!(source_carries_kind(Source::Winget, PackageKind::SetupExe));
        assert!(source_carries_kind(Source::Homebrew, PackageKind::Dmg));
        assert!(!source_carries_kind(Source::Winget, PackageKind::Flatpak));
        assert!(!source_carries_kind(Source::Homebrew, PackageKind::Flatpak));
    }
}
