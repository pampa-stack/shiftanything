//! GitHub releases: reading the API's answer and the publisher's checksum manifest.
//!
//! Everything here is untrusted input. Sizes are bounded by the caller, download links must point
//! at the app's own release downloads, and checksums must look like checksums.

use serde::{Deserialize, Serialize};

use crate::version::{self, Version};

/// One downloadable file of a release.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asset {
    pub name: String,
    /// Bytes; 0 when unknown.
    pub size: u64,
    /// The publisher's pinned release download URL.
    pub url: String,
    /// Lowercase hex SHA-256, when GitHub or the publisher's checksum manifest reported it.
    pub sha256: Option<String>,
}

/// A published release of one app.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub tag: String,
    pub version: Option<Version>,
    /// `PhotoCraft v0.5.0`
    pub name: String,
    /// Unix seconds; `None` when only the tag is known.
    pub published_at: Option<i64>,
    pub html_url: String,
    /// Release notes (Markdown), capped.
    pub notes: String,
    pub prerelease: bool,
    pub assets: Vec<Asset>,
    /// The newer stable release this one stands in for, by its version label: that one has no
    /// package the launcher takes on this system, so this is the newest one that has (#105).
    /// Set only by the launcher's check, never by a source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newer_without_package: Option<Box<str>>,
    /// Version whose otherwise compatible package has no published SHA-256.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_without_checksum: Option<Box<str>>,
}

impl Release {
    pub fn version_label(&self) -> String {
        self.version.as_ref().map_or_else(|| self.tag.clone(), version::label)
    }

    /// Fills in checksums from a publisher manifest for assets that don't have one.
    pub fn apply_sums(&mut self, sums: &[(String, String)]) {
        for asset in &mut self.assets {
            if asset.sha256.is_none() {
                asset.sha256 = sums.iter().find(|(_, n)| *n == asset.name).map(|(h, _)| h.clone());
            }
        }
    }

    pub fn sums_asset(&self) -> Option<&Asset> {
        self.assets.iter().find(|asset| {
            asset.name == "SHA256SUMS.txt"
                || [
                    crate::curated::KOPIA.repo,
                    crate::curated::TERMIX.repo,
                    crate::curated::OPENCODE.repo,
                    crate::curated::OPEN_PENCIL.repo,
                    crate::curated::MAGPIE.repo,
                ]
                .iter()
                .any(|repo| {
                    let manifest = checksum_manifest_name(repo);
                    asset.name == manifest && asset.url == format!("{}{}/{manifest}", download_prefix(repo), self.tag)
                })
        })
    }
}

/// The checksum manifest published under a release's download path.
pub fn checksum_manifest_name(repo: &str) -> &'static str {
    if repo == crate::curated::KOPIA.repo {
        "checksums.txt"
    } else if [crate::curated::TERMIX.repo, crate::curated::OPENCODE.repo, crate::curated::OPEN_PENCIL.repo, crate::curated::MAGPIE.repo]
        .contains(&repo)
    {
        "SHA256SUMS"
    } else {
        "SHA256SUMS.txt"
    }
}

const MAX_NOTES: usize = 64 * 1024;

/// Whether `s` is a hexadecimal SHA-256 digest.
pub fn is_hex64(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub const OPENTTD_DMG_URL: &str = "https://cdn.openttd.org/openttd-releases/";
pub const CALIBRE_DMG_URL: &str = "https://download.calibre-ebook.com/";
pub const LIBREOFFICE_STABLE_URL: &str = "https://download.documentfoundation.org/libreoffice/stable/";
pub const LIBREOFFICE_DMG_MAX_SIZE: u64 = 1024 * 1024 * 1024;
pub const ZOTERO_STABLE_URL: &str = "https://www.zotero.org/download/client/dl?channel=release&platform=mac";
pub const ZOTERO_DMG_URL: &str = "https://download.zotero.org/client/release/";
pub const ZOTERO_CHANGELOG: &str = "https://www.zotero.org/support/changelog";
pub const BLENDER_DMG_URL: &str = "https://download.blender.org/release/";
pub const BLENDER_RELEASES_URL: &str = "https://www.blender.org/releases/";
pub const GIMP_DMG_URL: &str = "https://download.gimp.org/gimp/";
pub const GIMP_DOWNLOADS_URL: &str = "https://www.gimp.org/downloads/";
pub const GIMP_INDEX_URL: &str = "https://www.gimp.org/gimp_versions.json";
pub const VLC_DMG_URL: &str = "https://download.videolan.org/pub/videolan/vlc/";
pub const VLC_DOWNLOADS_URL: &str = "https://www.videolan.org/vlc/download-macosx.html";
pub const INKSCAPE_DMG_URL: &str = "https://media.inkscape.org/dl/resources/file/";
pub const INKSCAPE_DOWNLOADS_URL: &str = "https://inkscape.org/release/";
pub const KDENLIVE_DMG_URL: &str = "https://cdn.download.kde.org/stable/kdenlive/";
pub const KDENLIVE_DOWNLOADS_URL: &str = "https://kdenlive.org/en/download/";
pub const KDENLIVE_RELEASES_URL: &str = "https://apps.kde.org/kdenlive/index.xml";
pub const KRITA_DOWNLOADS_URL: &str = "https://krita.org/en/download/";
pub const KRITA_DMG_URL: &str = "https://download.kde.org/stable/krita/";
pub const SIGNAL_DOWNLOADS_URL: &str = "https://signal.org/download/";
pub const SIGNAL_DMG_URL: &str = "https://updates.signal.org/desktop/";
pub const SIGNAL_MAC_FEED: &str = "https://updates.signal.org/desktop/latest-mac.yml";
pub const ELEMENT_RELEASES_URL: &str = "https://packages.element.io/desktop/install/macos/index.html";
pub const ELEMENT_DMG_URL: &str = "https://packages.element.io/desktop/install/macos/";
pub const AIONUI_DMG_URL: &str = "https://static.aionui.com/releases/";
pub const SCUMMVM_DMG_URL: &str = "https://downloads.scummvm.org/frs/scummvm/";

pub fn element_mac_release(tag: &str) -> Option<Release> {
    let version = version::parse(tag)?;
    if !version.pre.is_empty() || !version.build.is_empty() || tag != version.to_string() {
        return None;
    }
    Some(Release {
        assets: reviewed_assets(crate::curated::ELEMENT.repo, tag).collect(),
        name: format!("Element {tag}"),
        html_url: ELEMENT_RELEASES_URL.to_string(),
        version: Some(version),
        tag: tag.to_string(),
        ..Release::default()
    })
}

pub const FIREFOX_RELEASES_URL: &str = "https://www.firefox.com/en-US/releases/";
pub const FIREFOX_ARCHIVE_URL: &str = "https://archive.mozilla.org/pub/firefox/releases/";
pub const FIREFOX_VERSIONS_URL: &str = "https://product-details.mozilla.org/1.0/firefox_versions.json";

pub const FIREFOX_REVIEWED_TAGS: &[&str] = &["162.0", "161.0", "160.0.1"];

pub fn firefox_mac_release(tag: &str) -> Option<Release> {
    let version = version::parse(tag)?;
    let two_components = version.patch == 0 && tag == format!("{}.{}", version.major, version.minor);
    if !version.pre.is_empty() || !version.build.is_empty() || (!two_components && tag != version.to_string()) {
        return None;
    }
    Some(Release {
        assets: reviewed_assets(crate::curated::FIREFOX.repo, tag).collect(),
        name: format!("Firefox {tag}"),
        html_url: FIREFOX_RELEASES_URL.to_string(),
        version: Some(version),
        tag: tag.to_string(),
        ..Release::default()
    })
}

pub const ITERM2_DOWNLOADS_URL: &str = "https://iterm2.com/downloads.html";
pub const ITERM2_APPCAST_URL: &str = "https://iterm2.com/appcasts/final_modern.xml";
pub const ITERM2_ZIP_URL: &str = "https://iterm2.com/downloads/stable/";
pub const ITSYCAL_RELEASES_URL: &str = "https://www.mowglii.com/itsycal/versionhistory";
pub const ITSYCAL_APPCAST_URL: &str = "https://s3.amazonaws.com/itsycal/itsycal.xml";
pub const ITSYCAL_APPCAST_DOWNLOADS: &str = "https://s3.amazonaws.com/itsycal/";
pub const ITSYCAL_ZIP_URL: &str = "https://itsycal.s3.amazonaws.com/";
pub const NETNEWSWIRE_STABLE_MAC_URL: &str = "https://netnewswire.com/NetNewsWire.zip";
type DigestReceipt = (&'static str, u64, &'static str);
const ZOTERO_DMG_RECEIPTS: &[(&str, DigestReceipt)] = &[
    ("10.0.9", ("Zotero-10.0.9.dmg", 192_346_587, "fa42a04c33028ee020ccf47e64b3e135ce2fc57ba9a099e9f467f280ea56a387")),
    ("10.0.8", ("Zotero-10.0.8.dmg", 192_345_844, "bf6192a0745ae67efbb7ff4e7f1953d8b78f5eed7083f4eefa12b762ecddcabe")),
];

pub fn zotero_stable_version(location: &str) -> Option<Version> {
    let (tag, name) = location.strip_prefix(ZOTERO_DMG_URL)?.split_once('/')?;
    let version = version::parse(tag)?;
    (version.to_string() == tag && version.pre.is_empty() && version.build.is_empty() && name == format!("Zotero-{tag}.dmg")).then_some(version)
}

pub fn zotero_release(version: Version) -> Release {
    let tag = version.to_string();
    Release {
        assets: reviewed_assets(crate::curated::ZOTERO.repo, &tag).collect(),
        name: format!("Zotero {tag}"),
        html_url: ZOTERO_CHANGELOG.to_string(),
        version: Some(version),
        tag,
        ..Release::default()
    }
}

/// The official latest version, followed by previously qualified versions still in the archive.
pub fn zotero_release_history(latest: Release) -> Vec<Release> {
    let latest_version = latest.version.clone();
    let older = ZOTERO_DMG_RECEIPTS
        .iter()
        .filter_map(|&(tag, _)| version::parse(tag))
        .filter(|version| Some(version) < latest_version.as_ref())
        .map(zotero_release);
    std::iter::once(latest).chain(older).collect()
}

pub fn blender_release(version: Version) -> Release {
    let tag = version.to_string();
    Release {
        assets: reviewed_assets(crate::curated::BLENDER.repo, &tag).collect(),
        name: format!("Blender {tag}"),
        html_url: BLENDER_RELEASES_URL.to_string(),
        version: Some(version),
        tag,
        ..Release::default()
    }
}

pub fn gimp_release(version: Version) -> Release {
    let tag = version.to_string();
    Release {
        assets: reviewed_assets(crate::curated::GIMP.repo, &tag).collect(),
        name: format!("GIMP {tag}"),
        html_url: format!("https://www.gimp.org/release/{tag}/"),
        version: Some(version),
        tag,
        ..Release::default()
    }
}

pub fn vlc_mac_release(tag: &str) -> Option<Release> {
    let version = Version::parse(tag).ok()?;
    if !version.pre.is_empty() || !version.build.is_empty() || version.to_string() != tag {
        return None;
    }
    Some(Release {
        assets: reviewed_assets(crate::curated::VLC.repo, tag).collect(),
        name: format!("VLC {tag}"),
        html_url: VLC_DOWNLOADS_URL.to_string(),
        version: Some(version),
        tag: tag.to_string(),
        ..Release::default()
    })
}

/// The modern stable feed can show a newer version before its bytes have been verified.
pub fn iterm2_mac_release(tag: &str) -> Option<Release> {
    let version = Version::parse(tag).ok()?;
    if !version.pre.is_empty() || !version.build.is_empty() || version.to_string() != tag || version < Version::new(3, 7, 9) {
        return None;
    }
    let assets = match tag {
        "3.7.9" => vec![Asset {
            name: "iTerm2-3_7_9.zip".into(),
            size: 78_118_306,
            url: format!("{ITERM2_ZIP_URL}iTerm2-3_7_9.zip"),
            sha256: Some("beb96a1089b061c80e030101947aee13d54ba5e4058ad00b82e79633be29d3d2".into()),
        }],
        _ => Vec::new(),
    };
    Some(Release {
        assets,
        name: format!("iTerm2 {tag}"),
        html_url: ITERM2_DOWNLOADS_URL.to_string(),
        version: Some(version),
        tag: tag.to_string(),
        ..Release::default()
    })
}

pub fn iterm2_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && iterm2_mac_release(&release.tag).is_some_and(|verified| verified.version == release.version && verified.assets.contains(asset))
}

/// Report stable Itsycal releases, with install assets only for qualified ZIPs.
pub fn itsycal_mac_release(tag: &str) -> Option<Release> {
    let version = Version::parse(tag).ok()?;
    if version.to_string() != tag || !version.pre.is_empty() || !version.build.is_empty() || version < Version::new(0, 15, 14) {
        return None;
    }
    let reviewed = match tag {
        "0.15.14" => Some((1_068_566, "c66dc8a76dfb9d13396fc7bc3f5b18a41d8710840fb091aa849af747439bc949")),
        "0.15.15" => Some((1_074_708, "35116fb8a6afe79ca6177554774be9a4c961f1bf47371c7a8f0f39a8b0c7d331")),
        _ => None,
    };
    let assets = reviewed
        .into_iter()
        .map(|(size, digest)| {
            let name = format!("Itsycal-{tag}.zip");
            Asset { url: format!("{ITSYCAL_ZIP_URL}{name}"), name, size, sha256: Some(digest.into()) }
        })
        .collect();
    Some(Release {
        assets,
        name: format!("Itsycal {tag}"),
        html_url: ITSYCAL_RELEASES_URL.to_string(),
        version: Some(version),
        tag: tag.to_string(),
        ..Release::default()
    })
}

pub fn itsycal_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.html_url == ITSYCAL_RELEASES_URL
        && itsycal_mac_release(&release.tag).is_some_and(|verified| verified.version == release.version && verified.assets.contains(asset))
}

/// A stable release may be listed before its exact package has passed qualification.
pub fn signal_mac_release(tag: &str) -> Option<Release> {
    let version = Version::parse(tag).ok()?;
    if version.to_string() != tag || !version.pre.is_empty() || !version.build.is_empty() || version < Version::new(8, 35, 0) {
        return None;
    }
    let name = format!("signal-desktop-mac-universal-{tag}.dmg");
    let reviewed = match tag {
        "8.35.0" => Some((271_241_278, "2745ae6a735bb39cb35a5761b98faaea011ace66cf28bbe5f9cbbb2a73cc6804")),
        "8.36.0" => Some((269_303_849, "452c1c39ca0bada168e738e8022e682cafbbfd5be3cdf56f6c9d4bce4aef249c")),
        _ => None,
    };
    let assets = reviewed
        .map(|(size, digest)| Asset { url: format!("{SIGNAL_DMG_URL}{name}"), name, size, sha256: Some(digest.into()) })
        .into_iter()
        .collect();
    Some(Release {
        assets,
        name: format!("Signal Desktop {tag}"),
        html_url: SIGNAL_DOWNLOADS_URL.to_string(),
        version: Some(version),
        tag: tag.to_string(),
        ..Release::default()
    })
}

pub fn signal_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.html_url == SIGNAL_DOWNLOADS_URL
        && signal_mac_release(&release.tag).is_some_and(|verified| verified.version == release.version && verified.assets.contains(asset))
}

pub fn inkscape_mac_release(tag: &str) -> Option<Release> {
    let version = Version::parse(tag).ok()?;
    if !version.pre.is_empty() || !version.build.is_empty() || version.to_string() != tag {
        return None;
    }
    Some(Release {
        assets: reviewed_assets(crate::curated::INKSCAPE.repo, tag).collect(),
        name: format!("Inkscape {tag}"),
        html_url: INKSCAPE_DOWNLOADS_URL.to_string(),
        version: Some(version),
        tag: tag.to_string(),
        ..Release::default()
    })
}

/// KDE’s macOS bundle and release feed use YY.MM.PATCH with a zero-padded month.
pub fn kdenlive_mac_version(tag: &str) -> Option<Version> {
    let (year, remainder) = tag.split_once('.')?;
    let (month, patch) = remainder.split_once('.')?;
    let version = Version::new(year.parse().ok()?, month.parse().ok()?, patch.parse().ok()?);
    ((1..=12).contains(&version.minor) && format!("{}.{:02}.{}", version.major, version.minor, version.patch) == tag).then_some(version)
}

pub fn kdenlive_mac_release(tag: &str) -> Option<Release> {
    Some(Release {
        assets: reviewed_assets(crate::curated::KDENLIVE.repo, tag).collect(),
        name: format!("Kdenlive {tag}"),
        html_url: KDENLIVE_DOWNLOADS_URL.to_string(),
        version: Some(kdenlive_mac_version(tag)?),
        tag: tag.to_string(),
        ..Release::default()
    })
}

fn krita_mac_version(tag: &str) -> Option<Version> {
    // KDE labels the hotfix 5.3.4.1, but the signed Mac bundle identifies itself as 5.3.4.
    let label = if tag == "5.3.4.1" { "5.3.4" } else { tag };
    let version = Version::parse(label).ok()?;
    (version.to_string() == label && version.pre.is_empty() && version.build.is_empty()).then_some(version)
}

pub fn krita_mac_release(tag: &str) -> Option<Release> {
    Some(Release {
        assets: reviewed_assets(crate::curated::KRITA.repo, tag).collect(),
        name: format!("Krita {tag}"),
        html_url: KRITA_DOWNLOADS_URL.to_string(),
        version: Some(krita_mac_version(tag)?),
        tag: tag.to_string(),
        ..Release::default()
    })
}

pub fn krita_mac_release_from_download(address: &str) -> Option<Release> {
    let (tag, name) = address.strip_prefix(KRITA_DMG_URL)?.split_once('/')?;
    (name == format!("krita-{tag}-signed.dmg")).then(|| krita_mac_release(tag))?
}

fn netnewswire_mac_version(tag: &str) -> Option<Version> {
    let raw = tag.strip_prefix("mac-")?;
    let version = version::parse(raw)?;
    (version.to_string() == raw || (version.patch == 0 && raw == format!("{}.{}", version.major, version.minor)))
        .then_some(version)
        .filter(|version| version.pre.is_empty() && version.build.is_empty())
}

fn netnewswire_release(tag: &str, version: Version) -> Release {
    let repo = crate::curated::NETNEWSWIRE.repo;
    Release {
        assets: reviewed_assets(repo, tag).collect(),
        name: format!("NetNewsWire {}", tag.trim_start_matches("mac-")),
        html_url: format!("https://github.com/{repo}/releases/tag/{tag}"),
        version: Some(version),
        tag: tag.to_string(),
        ..Release::default()
    }
}

/// The publisher's Mac download link is separate from the shared GitHub latest release.
pub fn netnewswire_mac_release_from_download(location: &str) -> Option<Release> {
    let prefix = download_prefix(crate::curated::NETNEWSWIRE.repo);
    let (tag, file) = location.strip_prefix(&prefix)?.split_once('/')?;
    let version = netnewswire_mac_version(tag)?;
    (file == format!("NetNewsWire{}.zip", tag.strip_prefix("mac-")?)).then(|| netnewswire_release(tag, version))
}

pub fn netnewswire_mac_release_history(latest: Release) -> Vec<Release> {
    let latest_version = latest.version.clone();
    let older = ["mac-7.3.1", "mac-7.3"]
        .into_iter()
        .filter_map(|tag| Some((tag, netnewswire_mac_version(tag)?)))
        .filter(|(_, version)| Some(version) < latest_version.as_ref())
        .map(|(tag, version)| netnewswire_release(tag, version));
    std::iter::once(latest).chain(older).collect()
}

pub fn libreoffice_stable_version(tag: &str) -> Option<Version> {
    let version = version::parse(tag)?;
    (version.pre.is_empty() && version.build.is_empty() && version.to_string() == tag).then_some(version)
}

pub fn libreoffice_arm64_dmg(version: &Version) -> (String, String) {
    let name = format!("LibreOffice_{version}_MacOS_aarch64.dmg");
    let url = format!("{LIBREOFFICE_STABLE_URL}{version}/mac/aarch64/{name}");
    (name, url)
}

pub fn libreoffice_arm64_asset(release: &Release, asset: &Asset) -> bool {
    let Some(version) = libreoffice_stable_version(&release.tag) else { return false };
    let (name, url) = libreoffice_arm64_dmg(&version);
    !release.prerelease
        && release.version.as_ref() == Some(&version)
        && asset.name == name
        && asset.url == url
        && (1..=LIBREOFFICE_DMG_MAX_SIZE).contains(&asset.size)
        && asset.sha256.as_deref().is_some_and(is_hex64)
}

/// Windows Installer packages reviewed on the official TDF stable channel, limited to x64.
pub fn libreoffice_windows_msi(version: &Version) -> Option<Asset> {
    let (size, sha256) = match version.to_string().as_str() {
        "26.8.2" => (375_934_976, "ff4b911403b67ee9e6249f820f9782c44bb32c94fdaa45b0da53a8e419e5307a"),
        "26.8.3" => (376_311_808, "0e6918c273eabbdbbd800ee0dacbbf130a14c13c2e4cec861b06dd59e015bf94"),
        _ => return None,
    };
    let name = format!("LibreOffice_{version}_Win_x86-64.msi");
    let url = format!("{LIBREOFFICE_STABLE_URL}{version}/win/x86_64/{name}");
    Some(Asset { name, url, size, sha256: Some(sha256.to_string()) })
}

/// Whether `url` is safe to hand to the system browser from untrusted text (release notes):
/// `https` only, a host, no user-info, no spaces or control characters, and no shell metacharacters.
///
/// The system opener is not always a direct `open`: the pinned `webbrowser` crate's WSL fallback
/// passes the URL to `cmd.exe /c start` while escaping only `^` and `&`, so a character like `|`
/// in an otherwise valid URL becomes a command separator (CWE-78). Because a legitimate
/// `https://` web link never needs these characters unescaped, we refuse any URL that contains a
/// shell/cmd metacharacter rather than rely on the opener to neutralise it.
pub fn safe_web_link(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    url.len() <= 2000
        && !authority.is_empty()
        && !authority.contains(['@', '\\'])
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
        && !url.chars().any(is_shell_meta)
}

/// Characters a command interpreter (POSIX shells or `cmd.exe`) may treat specially. A real
/// `https` URL never needs any of them unescaped in a browser-opened link. `%` matters because
/// `cmd.exe` expands `%NAME%` references, and an expanded value could itself carry metacharacters.
pub fn is_shell_meta(c: char) -> bool {
    matches!(c, '|' | '&' | ';' | '<' | '>' | '(' | ')' | '$' | '`' | '"' | '\'' | '^' | '!' | '*' | '%' | '{' | '}' | '[' | ']')
}

/// Whether `url` is a valid release page URL strictly for `repo` on GitHub:
/// starts with `https://github.com/<repo>/releases`, contains no dot-segments (`.` or `..`),
/// no percent-encoded path separators (`%2f`, `%5c`), no query/fragment/backslash, and
/// satisfies [`safe_web_link`] (no shell metacharacters or control bytes, CWE-78).
pub fn safe_release_html_url(repo: &str, url: &str) -> Option<String> {
    if !safe_web_link(url) {
        return None;
    }
    let releases = format!("https://github.com/{repo}/releases");
    if url == releases {
        return Some(url.to_string());
    }
    let rest = url.strip_prefix(&releases)?;
    let path = rest.strip_prefix('/')?;
    if path.is_empty() || path.contains(['?', '#', '\\']) {
        return None;
    }
    for seg in path.split('/') {
        if seg.is_empty() || seg == "." || seg == ".." || seg.contains("%2f") || seg.contains("%2F") || seg.contains("%5c") || seg.contains("%5C") {
            return None;
        }
    }
    Some(url.to_string())
}

/// The prefix every download of `repo` must start with.
pub fn download_prefix(repo: &str) -> String {
    format!("https://github.com/{repo}/releases/download/")
}

/// Whether `url` is a download that truly belongs to `repo`.
///
/// A raw `starts_with(prefix)` check is not enough: a value such as
/// `https://github.com/storytold/craft-launcher/releases/download/../../../ATTACKER/REPO/releases/download/v1/x`
/// shares the prefix textually, yet its interpreted path escapes the repository. The link is
/// accepted only when the text after the prefix is exactly `<tag>/<name>` — two non-empty path
/// segments with no traversal (`.`/`..`), no additional slashes, no query or fragment, and no
/// backslash or percent-encoded separators that a client could later re-interpret.
pub fn download_url_under(url: &str, prefix: &str) -> bool {
    let Some(rest) = url.strip_prefix(prefix) else {
        return false;
    };
    download_suffix_ok(rest)
}

/// Whether `url` sits under a developer mirror `base` (ending in `/`) without escaping it.
pub fn download_url_under_mirror(url: &str, base: &str) -> bool {
    let Some(rest) = url.strip_prefix(base) else {
        return false;
    };
    // A mirror serves `<tag>/<name>` just like GitHub, but we only require that it can't climb out
    // of its own folder; its layout is otherwise the developer's business.
    !rest.is_empty() && !url.contains(['?', '#', '\\']) && !contains_traversal(rest) && !contains_encoded_separator(rest)
}

/// `<tag>/<name>`: exactly two non-empty segments, no traversal, no re-interpretable separators.
fn download_suffix_ok(rest: &str) -> bool {
    if rest.contains(['?', '#', '\\']) || contains_encoded_separator(rest) {
        return false;
    }
    let mut parts = rest.split('/');
    let (Some(tag), Some(name), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    valid_tag(tag) && valid_file_name(&name.replace("%20", " "))
}

/// Any `.` or `..` path segment that could climb out of the repository.
fn contains_traversal(rest: &str) -> bool {
    rest.split('/').any(|seg| seg == "." || seg == "..")
}

/// Percent-encoded slash or backslash (`%2f`, `%5c`): a client could decode these back into
/// separators after the check, so a confined URL must not contain them.
fn contains_encoded_separator(rest: &str) -> bool {
    let bytes = rest.as_bytes();
    bytes.windows(3).any(|w| w[0] == b'%' && matches!(&w[1..].to_ascii_lowercase()[..], b"2f" | b"5c"))
}

/// Reads `GET /repos/<repo>/releases/latest` (or one element of `/releases`).
///
/// # Errors
///
/// Returns an error if the JSON is malformed or does not describe a usable release.
pub fn parse_github_release(json: &str, repo: &str) -> Result<Release, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("unreadable answer from GitHub ({e})"))?;
    release_from_value(&v, repo)
}

/// Published releases offered for manual selection, in GitHub's order.
/// Drafts and unparseable tags cannot be installed.
///
/// # Errors
///
/// Returns an error if the JSON is malformed or its top level is not an array.
pub fn parse_github_versions(json: &str, repo: &str) -> Result<Vec<Release>, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("unreadable answer from GitHub ({e})"))?;
    let list = v.as_array().ok_or("unexpected answer from GitHub")?;
    Ok(list
        .iter()
        .filter(|item| !item["draft"].as_bool().unwrap_or(false))
        .filter_map(|item| release_from_value(item, repo).ok())
        .filter(|r| r.version.is_some())
        .take(100)
        .collect())
}

/// A published, explicitly marked nightly build, not merely a beta or release candidate.
pub fn is_nightly(release: &Release) -> bool {
    release.prerelease && release.version.as_ref().is_some_and(|v| v.pre.as_str().split('.').any(|part| part.eq_ignore_ascii_case("nightly")))
}

/// Canonical parser-level Nightly eligibility, not descriptor or target validation.
///
/// Only a strict SemVer tag, optionally prefixed with lowercase `v`, qualifies. The parsed
/// version must agree with the release, including build metadata, and its first prerelease
/// component must be exactly `nightly`. Short canonical tags remain candidates for the native
/// layer to validate against their descriptors.
pub fn canonical_nightly_version(release: &Release) -> Option<Version> {
    if !release.prerelease {
        return None;
    }
    let tag = release.tag.strip_prefix('v').unwrap_or(&release.tag);
    let parsed = Version::parse(tag).ok()?;
    if parsed.to_string() != tag || release.version.as_ref() != Some(&parsed) || parsed.pre.as_str().split('.').next() != Some("nightly") {
        return None;
    }
    Some(parsed)
}

/// Whether a release has a published checksum or checksum-list asset.
pub fn has_published_checksum(r: &Release) -> bool {
    r.sums_asset().is_some() || r.assets.iter().any(|a| a.sha256.is_some())
}

/// Selects a published release. A nightly must be canonical and have a published checksum;
/// a pin never falls back. Nightlies use SemVer precedence, ignoring build metadata. Equal
/// precedence prefers the lexically smallest tag, never publication time or a separate run ordinal.
pub fn choose_version(releases: &[Release], track: &crate::protocol::VersionTrack) -> Option<Release> {
    choose_version_with_policy(releases, track, NightlySelection::Canonical)
}

/// The separate channel has canonical build ordering; ordinary legacy Nightly tracks retain
/// main's publication-time ordering. Eligibility such as checksums/targets remains caller-owned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NightlySelection {
    Canonical,
    Published,
}

/// Best candidates first, without cloning release bodies or fetching evidence.
/// Stable sorting then reversing also preserves the old last-input winner on exact ties.
/// Native discovery must reject malformed candidate identities before calling this helper and
/// must not silently prefilter missing checksum evidence; ordinary selection requires checksums.
pub fn ranked_nightly_candidates<'a>(releases: impl IntoIterator<Item = &'a Release>, policy: NightlySelection) -> std::vec::IntoIter<&'a Release> {
    let mut ordered = match policy {
        NightlySelection::Canonical => {
            let mut candidates: Vec<_> =
                releases.into_iter().filter_map(|release| canonical_nightly_version(release).map(|version| (version, release))).collect();
            candidates.sort_by(|(av, a), (bv, b)| version::compare(av, bv).then_with(|| b.tag.cmp(&a.tag)));
            candidates.into_iter().map(|(_, release)| release).collect::<Vec<_>>()
        }
        NightlySelection::Published => {
            let mut candidates: Vec<_> = releases.into_iter().filter(|release| is_nightly(release)).collect();
            candidates.sort_by_key(|release| release.published_at);
            candidates
        }
    };
    ordered.reverse();
    ordered.into_iter()
}

/// What to ask GitHub about one app's releases. `repo` may follow the feed's repo renames, so
/// whether the app's nightlies have their own channel is decided by the app, never by `repo`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseQuery {
    pub repo: String,
    pub separate_nightly: bool,
    /// The app's [`former_repo`](crate::CraftApp::former_repo), asked when `repo` has no release.
    pub former_repo: Option<String>,
    /// Who is waiting for the answer, when the GitHub budget runs short.
    pub priority: Priority,
}

/// Who a GitHub request is for, most urgent first. When the GitHub budget runs short, the less
/// urgent ones wait so something the user just asked for still gets an answer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    /// Something the user just did: Choose version, an install, a check they pressed.
    #[default]
    User,
    /// A background check of an app that is installed.
    Installed,
    /// A background check of an app that isn't installed.
    NotInstalled,
    /// A background check of an app following the nightly.
    NightlyTrack,
    /// Finding new builds for the Developer Builds page.
    Discovery,
}

impl ReleaseQuery {
    pub fn for_app(app: &crate::CraftApp, repo: impl Into<String>) -> Self {
        Self {
            repo: repo.into(),
            separate_nightly: app.has_separate_nightly_channel(),
            former_repo: app.former_repo.map(str::to_string),
            priority: Priority::User,
        }
    }

    /// The same question, asked on behalf of `priority`.
    pub fn with_priority(self, priority: Priority) -> Self {
        Self { priority, ..self }
    }

    /// The same question about the former repo, when there is one. Its answer's downloads must be
    /// under the former repo, as for any repo asked.
    pub fn former(&self) -> Option<Self> {
        self.former_repo.clone().map(|repo| Self { repo, separate_nightly: self.separate_nightly, former_repo: None, priority: self.priority })
    }
}

/// A version whose prerelease names a Nightly build, whatever the release's prerelease flag says.
fn nightly_version(version: &Version) -> bool {
    version.pre.as_str().split('.').any(|part| part.eq_ignore_ascii_case("nightly"))
}

/// A Nightly of an app with its own channel: by its flag or by its tag alone, so a build published
/// without the prerelease flag still stays out of the ordinary channel.
pub fn separate_channel_nightly(release: &Release) -> bool {
    is_nightly(release) || release.version.as_ref().is_some_and(nightly_version)
}

/// A Nightly-follow choice or a parsed exact Nightly pin, including main-supported legacy tags.
pub fn is_nightly_track(track: &crate::protocol::VersionTrack) -> bool {
    use crate::protocol::VersionTrack;
    match track {
        VersionTrack::Nightly => true,
        VersionTrack::Pinned(tag) => version::parse(tag).is_some_and(|v| nightly_version(&v)),
        VersionTrack::Stable => false,
    }
}

/// Ordinary settings for separately channelled apps cannot redirect their stable updater.
pub fn ordinary_track_allowed(app: &crate::CraftApp, track: &crate::protocol::VersionTrack) -> bool {
    !app.has_separate_nightly_channel() || !is_nightly_track(track)
}

/// The most release pages an ordinary lookup reads past one that holds no ordinary release, so a
/// page full of Nightlies cannot hide the versions behind it. Shared by every client that makes the
/// same promise: the desktop's API and version-list lookups, and the browser's pre-release lookup.
pub const ORDINARY_PAGES: usize = 5;

/// Ordinary release and cache paths never offer a Nightly, for any app: a pre-release means a
/// beta or release candidate. Nightlies have their own channel, or the explicit Nightly track.
pub fn ordinary_release_allowed(release: &Release) -> bool {
    !separate_channel_nightly(release)
}

/// The release to offer in place of `latest` when `latest` has no package the launcher takes on
/// this system (#105): the newest of `releases` that is no newer than `latest`, on the stable track
/// (a beta or RC only with `prereleases`), and for which `has_package` holds. It is marked with
/// `latest`'s label, so the window can say why an older release is offered. `None` when no
/// release in the list has a package here.
pub fn stand_in_with_package(latest: &Release, releases: &[Release], prereleases: bool, has_package: impl Fn(&Release) -> bool) -> Option<Release> {
    let newest = latest.version.as_ref()?;
    releases
        .iter()
        .filter(|release| {
            release.tag != latest.tag
                && ordinary_release_allowed(release)
                && (prereleases || (!release.prerelease && release.version.as_ref().is_some_and(version::is_stable)))
                && release.version.as_ref().is_some_and(|candidate| !version::is_newer(candidate, newest))
        })
        .filter(|release| has_package(release))
        .reduce(|best, release| match (release.version.as_ref(), best.version.as_ref()) {
            (Some(candidate), Some(kept)) if version::is_newer(candidate, kept) => release,
            _ => best,
        })
        .map(|release| Release {
            newer_without_package: Some(latest.version_label().into()),
            update_without_checksum: latest.update_without_checksum.clone(),
            ..release.clone()
        })
}

/// Ordinary source callers keep main's Nightly selection for apps without their own channel.
pub fn choose_version_for(releases: &[Release], track: &crate::protocol::VersionTrack, separate_nightly: bool) -> Option<Release> {
    let policy = if separate_nightly { NightlySelection::Canonical } else { NightlySelection::Published };
    choose_version_with_policy(releases, track, policy)
}

fn choose_version_with_policy(releases: &[Release], track: &crate::protocol::VersionTrack, policy: NightlySelection) -> Option<Release> {
    use crate::protocol::VersionTrack;
    match track {
        VersionTrack::Stable => releases
            .iter()
            .filter(|r| !r.prerelease && r.version.as_ref().is_some_and(version::is_stable))
            .max_by(|a, b| a.version.cmp(&b.version))
            .cloned(),
        VersionTrack::Nightly => ranked_nightly_candidates(releases.iter().filter(|release| has_published_checksum(release)), policy).next().cloned(),
        VersionTrack::Pinned(tag) => releases.iter().find(|r| r.tag == *tag).cloned(),
    }
}

/// Reads `GET /repos/<repo>/releases` and returns the newest stable (or any, with
/// `allow_prerelease`) published release. Nightlies are never part of it.
///
/// # Errors
///
/// Returns an error if the JSON is malformed or its top level is not an array.
pub fn parse_github_release_list(json: &str, repo: &str, allow_prerelease: bool) -> Result<Option<Release>, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| format!("unreadable answer from GitHub ({e})"))?;
    let list = v.as_array().ok_or("unexpected answer from GitHub")?;
    let mut best: Option<Release> = None;
    for item in list {
        if item["draft"].as_bool().unwrap_or(false) {
            continue;
        }
        let Ok(r) = release_from_value(item, repo) else {
            continue;
        };
        let Some(ver) = r.version.as_ref() else {
            continue;
        };
        if !ordinary_release_allowed(&r) || (!allow_prerelease && (r.prerelease || !version::is_stable(ver))) {
            continue;
        }
        let newer = best.as_ref().and_then(|b| b.version.as_ref()).is_none_or(|b| version::is_newer(ver, b));
        if newer {
            best = Some(r);
        }
    }
    Ok(best)
}

/// Gives each asset of `repo`'s release `tag` that has a reviewed archive receipt the receipt's
/// SHA-256 ([`crate::pending::reviewed_archive_digest`]), whatever GitHub said. GitHub publishes
/// no digest for these files; a release saved before the receipt existed gets it here too.
pub fn add_reviewed_digests(repo: &str, tag: &str, assets: &mut [Asset]) {
    crate::archivi_linux::add_digests(repo, tag, assets);
    for asset in assets.iter_mut() {
        if let Some(digest) = crate::pending::reviewed_archive_digest(repo, tag, &asset.name) {
            asset.sha256 = Some(digest.to_string());
        }
    }
    // The lot's packages take their digest from their receipt here too, so a release read back from the cache has it.
    crate::linux_lot::add_digests(repo, tag, assets);
}

fn release_from_value(v: &serde_json::Value, repo: &str) -> Result<Release, String> {
    if let Some(msg) = v["message"].as_str() {
        return Err(if msg == "Not Found" { "no releases yet".into() } else { format!("GitHub says: {}", truncate(msg, 200)) });
    }
    let tag = v["tag_name"].as_str().filter(|t| valid_tag(t)).ok_or("no release found")?.to_string();
    let releases = format!("https://github.com/{repo}/releases");
    let html_url = v["html_url"].as_str().and_then(|u| safe_release_html_url(repo, u)).unwrap_or_else(|| releases.clone());
    let prefix = download_prefix(repo);
    let mut assets: Vec<Asset> = v["assets"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|a| {
                    let name = a["name"].as_str().filter(|n| valid_file_name(n))?.to_string();
                    let url = a["browser_download_url"]
                        .as_str()
                        .filter(|u| {
                            download_url_under(u, &prefix)
                                && (*u == format!("{prefix}{tag}/{name}") || *u == format!("{prefix}{tag}/{}", name.replace(' ', "%20")))
                        })?
                        .to_string();
                    let sha256 = a["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).filter(|h| is_hex64(h)).map(str::to_ascii_lowercase);
                    // Reviewed package bytes, tied to this exact official repository/tag/name.
                    let sha256 = reviewed_assets(repo, &tag).find(|asset| asset.name == name).and_then(|asset| asset.sha256).or(sha256);
                    Some(Asset { name, size: a["size"].as_u64().unwrap_or(0), url, sha256 })
                })
                .collect()
        })
        .unwrap_or_default();
    // These publishers keep the reviewed macOS images in their own release archives.
    if [
        crate::curated::CALIBRE.repo,
        crate::curated::OPENTTD.repo,
        crate::curated::AIONUI.repo,
        crate::curated::SCUMMVM.repo,
        crate::curated::TIGERVNC.repo,
        crate::curated::LIBREPCB.repo,
    ]
    .contains(&repo)
    {
        for asset in reviewed_assets(repo, &tag) {
            assets.retain(|other| other.name != asset.name);
            assets.push(asset);
        }
    }
    add_reviewed_digests(repo, &tag, &mut assets);
    Ok(Release {
        version: release_tag_version(repo, &tag),
        name: v["name"].as_str().map(|n| truncate(n, 120)).filter(|n| !n.is_empty()).unwrap_or_else(|| tag.clone()),
        tag,
        published_at: v["published_at"].as_str().and_then(crate::time::parse_rfc3339),
        html_url,
        notes: v["body"].as_str().map(|b| truncate(b, MAX_NOTES)).unwrap_or_default(),
        prerelease: v["prerelease"].as_bool().unwrap_or(false),
        assets,
        newer_without_package: None,
        update_without_checksum: None,
    })
}

fn special_stable_tag_version(repo: &str, tag: &str) -> Option<Version> {
    if repo == crate::curated::FURNACE.repo {
        let number = tag.strip_prefix('v').unwrap_or(tag);
        return version::parse_furnace(number).or_else(|| {
            let parsed = Version::parse(number).ok()?;
            (parsed.pre.is_empty() && parsed.build.is_empty()).then_some(parsed)
        });
    }
    if repo == crate::curated::DOOP.repo {
        return version::parse(tag.strip_prefix("desktop-v")?);
    }
    let (number, date) = tag.strip_prefix('v')?.split_once("_stable_")?;
    let parsed = date.parse::<jiff::civil::Date>().ok()?;
    (parsed.to_string() == date).then(|| version::parse_duplicati(number)).flatten()
}

/// Reads a release tag using only the version rules of its exact publisher repository.
pub fn release_tag_version(repo: &str, tag: &str) -> Option<Version> {
    if [crate::curated::DUPLICATI.repo, crate::curated::DOOP.repo, crate::curated::FURNACE.repo].contains(&repo) {
        special_stable_tag_version(repo, tag)
    } else if repo == crate::curated::GANTTPROJECT.repo {
        version::parse(tag.strip_prefix("ganttproject-")?)
    } else if repo == crate::curated::DBEAVER_CE.repo {
        version::parse_dbeaver(tag)
    } else if repo == crate::curated::KARING.repo {
        version::parse_karing(tag.strip_prefix("v")?)
    } else if repo == crate::curated::PRUSA_SLICER.repo {
        prusa_slicer_version(tag.strip_prefix("version_")?)
    } else if repo == crate::curated::KDENLIVE.repo {
        kdenlive_mac_version(tag)
    } else if repo == crate::curated::AUDACITY.repo {
        version::parse(tag.strip_prefix("Audacity-")?)
    } else if [crate::curated::FREEPLANE.repo, crate::curated::GITHUB_DESKTOP.repo].contains(&repo) {
        version::parse(tag.strip_prefix("release-")?)
    } else if repo == crate::curated::MACVIM.repo {
        match tag {
            "release-183" => Some(Version::new(9, 2, 321)),
            "release-184" => Some(Version::new(9, 2, 1252)),
            _ => None,
        }
    } else if repo == crate::curated::ENTE_AUTH.repo {
        ente_auth_version(tag)
    } else if repo == crate::curated::TERMIX.repo {
        termix_desktop_version(tag)
    } else if repo == crate::curated::OPENCODE.repo {
        opencode_desktop_version(tag)
    } else if repo == crate::curated::KRITA.repo {
        krita_mac_version(tag)
    } else if repo == crate::curated::NETNEWSWIRE.repo {
        netnewswire_mac_version(tag)
    } else if repo == crate::curated::PICARD.repo {
        picard_version(tag)
    } else if repo == crate::curated::PDF4QT.repo {
        pdf4qt_version(tag)
    } else if repo == crate::curated::SONIC_VISUALISER.repo {
        version::parse(tag.strip_prefix("sv_")?)
    } else if repo == crate::curated::ANKI.repo {
        anki_date_version(tag).or_else(|| version::parse(tag))
    } else if repo == crate::curated::UTM.repo && tag == "v5.0.9-2" {
        // The stable retag contains UTM 5.0.9 build 132, not a prerelease.
        version::parse("5.0.9")
    } else if repo == crate::curated::MEETINGBAR.repo && tag == "v5.0.0" {
        // This exact stable DMG contains a notarized app reporting 5.0.1.
        Some(Version::new(5, 0, 1))
    } else if repo == crate::curated::SYNCTHING_MACOS.repo {
        syncthing_macos_version(tag)
    } else if repo == crate::curated::ZEN.repo {
        zen_release_version(tag)
    } else if repo == crate::curated::GODOT_RELEASES_REPO {
        godot_stable_version(tag)
    } else if repo == crate::archivi_linux::CARDINAL.repo {
        cardinal_version(tag)
    } else {
        version::parse(tag)
    }
}

/// Cardinal's tags are the year and the month, `26.02`: the month has a leading zero, which semver refuses.
/// The version is `26.2.0`; only a tag that is two digits, a dot and two digits counts.
fn cardinal_version(tag: &str) -> Option<Version> {
    let (year, month) = tag.split_once('.')?;
    let two_digits = |part: &str| part.len() == 2 && part.bytes().all(|b| b.is_ascii_digit());
    if !two_digits(year) || !two_digits(month) {
        return None;
    }
    Some(Version::new(year.parse().ok()?, month.parse().ok()?, 0))
}

/// PDF4QT tags its releases with a fourth number that is always 0 (`v1.7.1.0`).
fn pdf4qt_version(tag: &str) -> Option<Version> {
    let version = version::parse(tag.strip_prefix('v')?.strip_suffix(".0")?)?;
    (version.pre.is_empty() && version.build.is_empty() && tag == format!("v{version}.0")).then_some(version)
}

/// PrusaSlicer's stable release and bundle metadata contain the same numeric version.
pub fn prusa_slicer_version(label: &str) -> Option<Version> {
    let version = Version::parse(label).ok()?;
    (version.pre.is_empty() && version.build.is_empty() && version.to_string() == label).then_some(version)
}

/// The two reviewed Syncthing for macOS releases use a packaging suffix on stable builds.
pub fn syncthing_macos_version(label: &str) -> Option<Version> {
    match label {
        "2.1.5-1" | "v2.1.5-1" => Some(Version::new(2, 1, 5)),
        "2.1.6-1" | "v2.1.6-1" => Some(Version::new(2, 1, 6)),
        _ => version::parse(label),
    }
}

/// Zen's stable channel appends b to both the release tag and the bundle version.
pub fn zen_release_version(tag: &str) -> Option<Version> {
    let version = version::parse(tag.strip_suffix('b')?)?;
    let canonical = tag == format!("{version}b") || (version.patch == 0 && tag == format!("{}.{}b", version.major, version.minor));
    (version.pre.is_empty() && version.build.is_empty() && canonical).then_some(version)
}

// Anki's calendar tags pad the month while the macOS bundle uses ordinary SemVer.
fn anki_date_version(tag: &str) -> Option<Version> {
    let (year, rest) = tag.split_once('.')?;
    let (month, patch) = rest.split_once('.')?;
    let version = Version::new(year.parse().ok()?, month.parse().ok()?, patch.parse().ok()?);
    ((1..=12).contains(&version.minor) && tag == format!("{}.{:02}.{}", version.major, version.minor, version.patch)).then_some(version)
}

/// GitHub publishes OpenCode 2 alongside the legacy desktop updater's 1.x releases.
pub fn opencode_desktop_version(tag: &str) -> Option<Version> {
    let label = tag.strip_prefix('v')?;
    let version = Version::parse(label).ok()?;
    (version.major == 2 && version.to_string() == label).then_some(version)
}

pub const OPENCODE_DESKTOP_FEED: &str = "https://opencode.ai/update/api/latest/desktop/opencode/";

/// The publisher's current stable desktop release, mapped to the same bytes on GitHub.
pub fn opencode_desktop_release(bytes: &[u8]) -> Option<Release> {
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    if value["channel"].as_str()? != "latest"
        || value["distribution"].as_str()? != "opencode"
        || value["name"].as_str()? != "desktop"
        || !value["active"].as_bool()?
    {
        return None;
    }
    let version_label = value["version"].as_str()?;
    let tag = format!("v{version_label}");
    let version = opencode_desktop_version(&tag)?;
    if !version.pre.is_empty() || !version.build.is_empty() {
        return None;
    }
    let repo = crate::curated::OPENCODE.repo;
    let asset = |name: &str| {
        let file = &value["metadata"]["files"][name];
        let size = file["size"].as_u64().filter(|size| *size > 0)?;
        let sha256 = file["sha256"].as_str().filter(|hash| is_hex64(hash))?.to_ascii_lowercase();
        if file["url"].as_str()? != format!("https://opencode.ai/files/bin/{version_label}/{name}") {
            return None;
        }
        let url = format!("{}{tag}/{name}", download_prefix(repo));
        Some(Asset { name: name.into(), url, size, sha256: Some(sha256) })
    };
    let mut assets = vec![asset("opencode-desktop-mac-arm64.dmg")?];
    assets.extend(asset("opencode-desktop-linux-x86_64.AppImage"));
    Some(Release {
        version: Some(version),
        name: format!("OpenCode {version_label}"),
        html_url: format!("https://github.com/{repo}/releases/tag/{tag}"),
        tag,
        assets,
        ..Release::default()
    })
}

/// Desktop recipes that require an exact upstream x86_64 AppImage.
pub fn qualified_linux_appimage_recipe(stems: &[&str]) -> Option<&'static crate::CraftApp> {
    use crate::curated::{
        DESKREEN, DUST3D, DYAD, INVOKE_COMMUNITY, LOGSEQ_DB, MISTER_DOWNLOAD_MANAGER, NEOVIDE, OPEN_PENCIL, OPEN_WHISPR, OPENCHAMBER, OPENCODE,
        OPENSCREEN, OPENWORK_DESKTOP, ORCA, PASEO, RAWTHERAPEE, RECORDLY, SNIFFNET, T3_CODE, TERMIX, ULTIMAKER_CURA, VOICE_STUDIO,
    };

    const RECIPES: &[crate::CraftApp] = &[
        DESKREEN,
        DUST3D,
        DYAD,
        INVOKE_COMMUNITY,
        LOGSEQ_DB,
        MISTER_DOWNLOAD_MANAGER,
        NEOVIDE,
        OPEN_PENCIL,
        OPEN_WHISPR,
        OPENCHAMBER,
        OPENCODE,
        OPENSCREEN,
        OPENWORK_DESKTOP,
        ORCA,
        PASEO,
        RAWTHERAPEE,
        RECORDLY,
        SNIFFNET,
        T3_CODE,
        TERMIX,
        ULTIMAKER_CURA,
        VOICE_STUDIO,
    ];
    RECIPES.iter().chain(LINUX_LOT_APPIMAGES).find(|app| stems.contains(&app.id))
}

/// AppImage recipes added with the 29 November Linux lot (`docs/verification/cicli-linux-lotto-29nov`).
/// They are Linux x86_64 only: other systems keep the rules they had before the lot.
const LINUX_LOT_APPIMAGES: &[crate::CraftApp] = &[
    crate::curated::LOCALAI,
    crate::curated::KARING,
    crate::curated::WHISPERING,
    crate::curated::LOCALLY_UNCENSORED,
    crate::curated::AIDER_DESK,
    crate::curated::ATOMIC_CHAT,
    crate::curated::OPENMAUSBOT,
    crate::curated::OPENCLAW,
    crate::curated::OPENHANDS_CANVAS,
    crate::curated::BOLT_DIY,
    crate::curated::RIZZO_PII,
    crate::curated::LINUX_COMMAND_LIBRARY,
    // LOT-APPS-END
];

/// Whether one of `stems` is an app whose AppImage recipe belongs to the 29 November lot.
pub fn linux_lot_appimage(stems: &[&str]) -> bool {
    LINUX_LOT_APPIMAGES.iter().any(|app| stems.contains(&app.id))
}

pub fn qualified_linux_appimage_asset(app: &crate::CraftApp, release: &Release, asset: &Asset) -> bool {
    use crate::curated::{OPENCODE, ORCA, TERMIX};

    let Some(version) = release.version.as_ref() else {
        return false;
    };
    if qualified_linux_appimage_recipe(&[app.id]).is_none_or(|recipe| recipe.repo != app.repo)
        || release.prerelease
        || !version.pre.is_empty()
        // Karing writes its fourth number as build metadata by design (`parse_karing`).
        || (!version.build.is_empty() && app.id != crate::curated::KARING.id)
        || release_tag_version(app.repo, &release.tag).as_ref() != Some(version)
    {
        return false;
    }
    let name = match app.id {
        id if id == OPENCODE.id => "opencode-desktop-linux-x86_64.AppImage",
        id if id == ORCA.id => "orca-linux.AppImage",
        id if id == TERMIX.id => "termix_linux_x64_appimage.AppImage",
        _ => {
            return reviewed_assets(app.repo, &release.tag).any(|reviewed| reviewed.name.ends_with(".AppImage") && &reviewed == asset);
        }
    };
    release.tag == format!("v{version}")
        && asset.name == name
        && asset.url == format!("{}{}/{name}", download_prefix(app.repo), release.tag)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
}

pub(crate) fn godot_stable_version(tag: &str) -> Option<Version> {
    let label = tag.strip_suffix("-stable")?;
    let version = version::parse(label)?;
    let canonical = version.to_string() == label || (version.patch == 0 && format!("{}.{}", version.major, version.minor) == label);
    (version.pre.is_empty() && version.build.is_empty() && canonical).then_some(version)
}

/// Godot publishes binaries from a dedicated repository. Pin the stable, standard, universal editor variant.
pub fn godot_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && godot_stable_version(&release.tag).as_ref().is_some_and(|version| Some(version) == release.version.as_ref())
        && asset.name == format!("Godot_v{}_macos.universal.zip", release.tag)
        && asset.url == format!("{}{}/{}", download_prefix(crate::curated::GODOT_RELEASES_REPO), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
}

const TERMIX_MAC_DMG: &str = "termix_macos_arm64_dmg.dmg";

fn termix_desktop_version(tag: &str) -> Option<Version> {
    let label = tag.strip_prefix('v')?;
    let version = Version::parse(label).ok()?;
    (version.pre.is_empty() && version.build.is_empty() && version.to_string() == label).then_some(version)
}

pub fn termix_mac_package_url(tag: &str) -> Option<String> {
    termix_desktop_version(tag)?;
    Some(format!("{}{tag}/{TERMIX_MAC_DMG}", download_prefix(crate::curated::TERMIX.repo)))
}

/// Bind Termix's unversioned filename to the stable desktop tag and standard ARM disk image.
pub fn termix_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && termix_desktop_version(&release.tag).as_ref().is_some_and(|version| Some(version) == release.version.as_ref())
        && asset.name == TERMIX_MAC_DMG
        && termix_mac_package_url(&release.tag).as_deref() == Some(asset.url.as_str())
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
}

const NEOVIDE_MAC_DMG: &str = "Neovide-aarch64-apple-darwin.dmg";

/// The filename does not encode a version. Bind the exact Apple Silicon package to the official stable tag.
pub fn neovide_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| version.pre.is_empty() && version.build.is_empty() && version.to_string() == release.tag)
        && asset.name == NEOVIDE_MAC_DMG
        && asset.url == format!("{}{}/{NEOVIDE_MAC_DMG}", download_prefix(crate::curated::NEOVIDE.repo), release.tag)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::NEOVIDE.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

/// Match only the Apple Silicon image of the official stable release.
pub fn vorta_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| version.pre.is_empty() && version.build.is_empty() && format!("v{version}") == release.tag)
        && asset.name == format!("Vorta-{}-arm.dmg", release.tag)
        && asset.url == format!("{}{}/{}", download_prefix(crate::curated::VORTA.repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::VORTA.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

/// Match only the official stable Apple Silicon disk image, not the Intel build or updater ZIP.
pub fn openscreen_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == format!("v{version}")
                && asset.name == format!("Openscreen-macOS-Apple-Silicon-{version}.dmg")
        })
        && asset.url == format!("{}{}/{}", download_prefix(crate::curated::OPENSCREEN.repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::OPENSCREEN.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

/// Match the stable Apple Silicon installer and its publisher's digest.
pub fn vibe_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == format!("v{version}")
                && asset.name == format!("vibe_{version}_aarch64.dmg")
        })
        && asset.url == format!("{}{}/{}", download_prefix(crate::curated::VIBE.repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::VIBE.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

/// Stable releases ship a signed universal DMG. Development builds have a different filename.
pub fn dosbox_staging_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == format!("v{version}")
                && asset.name == format!("dosbox-staging-macOS-{}.dmg", release.tag)
        })
        && asset.url == format!("{}{}/{}", download_prefix(crate::curated::DOSBOX_STAGING.repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::DOSBOX_STAGING.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

/// Selects the official stable Apple Silicon package, never the Intel build or an updater archive.
pub fn blockbench_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == format!("v{version}")
                && asset.name == format!("Blockbench_arm64_{version}.dmg")
        })
        && asset.url == format!("{}{}/{}", download_prefix(crate::curated::BLOCKBENCH.repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::BLOCKBENCH.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

/// Selects the official stable Apple Silicon package, never the Intel build or an updater archive.
pub fn appflowy_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == version.to_string()
                && asset.name == format!("AppFlowy-{version}-macos-arm64.dmg")
        })
        && asset.url == format!("{}{}/{}", download_prefix(crate::curated::APPFLOWY.repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::APPFLOWY.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

/// Selects the official stable Apple Silicon package, never the Intel build or an updater archive.
pub fn actual_budget_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty() && version.build.is_empty() && release.tag == format!("v{version}") && asset.name == "Actual-mac-arm64.dmg"
        })
        && asset.url == format!("{}{}/{}", download_prefix(crate::curated::ACTUAL_BUDGET.repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::ACTUAL_BUDGET.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

const SUPER_PRODUCTIVITY_MAC_DMG: &str = "superProductivity-arm64.dmg";

/// Selects the stable Apple Silicon DMG. The identical filename across releases is
/// bound to the canonical tag and a publisher digest.
pub fn super_productivity_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release
            .version
            .as_ref()
            .is_some_and(|version| version.major >= 20 && version.pre.is_empty() && version.build.is_empty() && release.tag == format!("v{version}"))
        && asset.name == SUPER_PRODUCTIVITY_MAC_DMG
        && asset.url == format!("{}{}/{}", download_prefix(crate::curated::SUPER_PRODUCTIVITY.repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::SUPER_PRODUCTIVITY.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

const MAGPIE_MAC_DMG: &str = "magpie-darwin-arm64.dmg";
/// About twice the 47.7 MB package of v0.1.5061.
const MAGPIE_MAC_DMG_MAX_BYTES: u64 = 96 * 1024 * 1024;

/// The Apple Silicon DMG of a stable `v<version>` Magpie tag.
pub fn magpie_mac_package_url(tag: &str) -> Option<String> {
    let repo = crate::curated::MAGPIE.repo;
    let version = release_tag_version(repo, tag)?;
    (version.pre.is_empty() && version.build.is_empty() && tag == format!("v{version}"))
        .then(|| format!("{}{tag}/{MAGPIE_MAC_DMG}", download_prefix(repo)))
}

/// Magpie publishes a stable build about every 20 minutes, faster than a receipt per version.
/// The gate fixes the file, repository, tag shape and a size ceiling and needs the publisher's
/// digest. The installer still requires Magpie's Developer ID team and notarization each time.
pub fn magpie_mac_asset(release: &Release, asset: &Asset) -> bool {
    let repo = crate::curated::MAGPIE.repo;
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release_tag_version(repo, &release.tag).as_ref() == Some(version))
        && asset.name == MAGPIE_MAC_DMG
        && magpie_mac_package_url(&release.tag).as_deref() == Some(asset.url.as_str())
        && (1..=MAGPIE_MAC_DMG_MAX_BYTES).contains(&asset.size)
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

const DB_BROWSER_SQLITE_ARM64_3_12_2: &str = "DB.Browser.for.SQLite-arm64-3.12.2.dmg";

/// Older releases separate Apple Silicon from Intel. The original v3.13.0 universal
/// DMG identifies itself as 3.13.99, so it is deliberately excluded.
pub fn db_browser_sqlite_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            let package_matches = if release.tag == "v3.12.2" {
                asset.name == DB_BROWSER_SQLITE_ARM64_3_12_2
            } else {
                (version.major, version.minor, version.patch) >= (3, 13, 1) && asset.name == format!("DB.Browser.for.SQLite-v{version}.dmg")
            };
            version.pre.is_empty() && version.build.is_empty() && release.tag == format!("v{version}") && package_matches
        })
        && asset.url == format!("{}{}/{}", download_prefix(crate::curated::DB_BROWSER_SQLITE.repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::DB_BROWSER_SQLITE.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

/// Official release index and measured packages for the qualified publisher.
pub fn publisher_downloads_url(repo: &str) -> Option<&'static str> {
    match repo {
        "https://invent.kde.org/multimedia/kid3" => Some("https://sourceforge.net/projects/kid3/files/kid3/"),
        "https://invent.kde.org/education/labplot" => Some("https://download.kde.org/stable/labplot/"),
        "https://gitlab.com/wireshark/wireshark" => Some("https://www.wireshark.org/download/osx/"),
        _ => None,
    }
}

pub fn publisher_mac_release(repo: &str, tag: &str) -> Option<Release> {
    let html_url = publisher_downloads_url(repo)?;
    let bare = tag.strip_prefix('v')?;
    let version = crate::version::parse(bare)?;
    if version.to_string() != bare || !version.pre.is_empty() || !version.build.is_empty() {
        return None;
    }
    // Official ReleaseNumbers: odd minors were development before major 5.
    if repo == crate::curated::WIRESHARK.repo && version.major < 5 && version.minor % 2 != 0 {
        return None;
    }
    Some(Release {
        tag: tag.into(),
        version: Some(version),
        name: tag.into(),
        html_url: html_url.into(),
        assets: reviewed_assets(repo, tag).collect(),
        ..Release::default()
    })
}

/// Desktop bundle recipes restricted to exact packages qualified on Apple Silicon.
pub fn qualified_mac_dmg_recipe(stems: &[&str]) -> Option<&'static crate::CraftApp> {
    const RECIPES: &[crate::CraftApp] = &[
        crate::curated::FRPC_DESKTOP,
        crate::curated::KID3,
        crate::curated::LIBREPCB,
        crate::curated::FRESCOBALDI,
        crate::curated::TIGERVNC,
        crate::curated::OPENCLAW,
        crate::curated::SYNCTHING_MACOS,
        crate::curated::MEETINGBAR,
        crate::curated::KARING,
        crate::curated::PLAYCOVER,
        crate::curated::MATERIAL_MAKER,
        crate::curated::MULLVAD_BROWSER,
        crate::curated::OPENBOARD,
        crate::curated::MARKEDIT,
        crate::curated::CAPSO,
        crate::curated::VORSSAINT,
        crate::curated::ONIONSHARE,
        crate::curated::ZULIP,
        crate::curated::AIDER_DESK,
        crate::curated::RUSTDESK,
        crate::curated::OPENCODE,
        crate::curated::OLLAMA,
        crate::curated::CLASH_VERGE_REV,
        crate::curated::ORCA,
        crate::curated::VOICE_STUDIO,
        crate::curated::T3_CODE,
        crate::curated::ANYTHING_LLM,
        crate::curated::UPSCAYL,
        crate::curated::LOSSLESSCUT,
        crate::curated::SIYUAN,
        crate::curated::MAGPIE,
        crate::curated::GHOST_DOWNLOADER,
        crate::curated::KANDO,
        crate::curated::TRILIUM,
        crate::curated::RECORDLY,
        crate::curated::ZETTLR,
        crate::curated::VSCODIUM,
        crate::curated::ANKI,
        crate::curated::CALIBRE,
        crate::curated::OPENCHAMBER,
        crate::curated::OSAURUS,
        crate::curated::ZEN,
        crate::curated::HEADLAMP,
        crate::curated::KAP,
        crate::curated::SIMPLEX_CHAT,
        crate::curated::LOCALAI,
        crate::curated::BRUNO,
        crate::curated::AIONUI,
        crate::curated::SCUMMVM,
        crate::curated::JAN,
        crate::curated::DEEPTUTOR,
        crate::curated::OPENWORK_DESKTOP,
        crate::curated::PASEO,
        crate::curated::FREECAD,
        crate::curated::OPENMAUSBOT,
        crate::curated::MUSESCORE,
        crate::curated::ORCA_SLICER,
        crate::curated::DBEAVER_CE,
        crate::curated::PRUSA_SLICER,
        crate::curated::ZOTERO,
        crate::curated::DESKREEN,
        crate::curated::MOONLIGHT,
        crate::curated::OPEN_PENCIL,
        crate::curated::OPEN_WHISPR,
        crate::curated::SUNSHINE,
        crate::curated::OPENTTD,
        crate::curated::RECTANGLE,
        crate::curated::CODEEDIT,
        crate::curated::LINEAR_MOUSE,
        crate::curated::FINICKY,
        crate::curated::VIRTUALBUDDY,
        crate::curated::BLENDER,
        crate::curated::GIMP,
        crate::curated::KRITA,
        crate::curated::VLC,
        crate::curated::INKSCAPE,
        crate::curated::KDENLIVE,
        crate::curated::SUBTITLE_EDIT,
        crate::curated::DEEPCHAT,
        crate::curated::EASYDICT,
        crate::curated::UTM,
        crate::curated::RASPBERRY_PI_IMAGER,
        crate::curated::WWDC,
        crate::curated::PIKA_COLOR,
        crate::curated::LOGSEQ_DB,
        crate::curated::GEANY,
        crate::curated::FREAC,
        crate::curated::JITSI_MEET,
        crate::curated::LOCALLY_UNCENSORED,
        crate::curated::OPENMTP,
        crate::curated::INVOKE_COMMUNITY,
        crate::curated::MIST,
        crate::curated::COTEDITOR,
        crate::curated::MONITORCONTROL,
        crate::curated::GNUCASH,
        crate::curated::FLOORP,
        crate::curated::JELLYFIN_DESKTOP,
        crate::curated::MACSHOT,
        crate::curated::SIGNAL_DESKTOP,
        crate::curated::FIREFOX,
        crate::curated::ELEMENT,
        crate::curated::FREEPLANE,
        crate::curated::DOCKDOOR,
        crate::curated::MACVIM,
        crate::curated::ONLYOFFICE,
        crate::curated::KOHARU,
        crate::curated::DOOP,
        crate::curated::SOLOMD,
        crate::curated::CUTTER,
        crate::curated::DASHBEAM,
        crate::curated::WASABI_WALLET,
    ];
    RECIPES
        .iter()
        .find(|app| stems.contains(&app.id))
        .or_else(|| stems.contains(&"craft-anything").then(|| crate::CraftApp::by_id("craft-anything")).flatten())
}

pub fn qualified_mac_dmg_asset(app: &crate::CraftApp, release: &Release, asset: &Asset) -> bool {
    if app.uses_sourceforge_releases() || app.uses_labplot_releases() || app.uses_wireshark_releases() {
        return !release.prerelease
            && publisher_mac_release(app.repo, &release.tag).is_some_and(|expected| {
                expected.version == release.version && expected.html_url == release.html_url && expected.assets.contains(asset)
            });
    }
    if app.uses_signal_releases() {
        return signal_mac_asset(release, asset);
    }
    if (app.id, app.repo) == (crate::curated::MAGPIE.id, crate::curated::MAGPIE.repo) {
        return magpie_mac_asset(release, asset);
    }
    if app.uses_element_releases() {
        return !release.prerelease
            && release.html_url == ELEMENT_RELEASES_URL
            && element_mac_release(&release.tag).is_some_and(|verified| verified.version == release.version && verified.assets.contains(asset));
    }
    if app.uses_firefox_releases() {
        return !release.prerelease
            && release.html_url == FIREFOX_RELEASES_URL
            && firefox_mac_release(&release.tag).is_some_and(|verified| verified.version == release.version && verified.assets.contains(asset));
    }
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            if [crate::curated::DBEAVER_CE, crate::curated::KARING].iter().any(|recipe| (app.id, app.repo) == (recipe.id, recipe.repo)) {
                return release_tag_version(app.repo, &release.tag).as_ref() == Some(version);
            }
            let canonical_tag = if app.uses_krita_releases() {
                krita_mac_version(&release.tag).as_ref() == Some(version)
            } else if app.uses_kdenlive_releases() {
                kdenlive_mac_version(&release.tag).as_ref() == Some(version)
            } else if (app.id, app.repo) == (crate::curated::PRUSA_SLICER.id, crate::curated::PRUSA_SLICER.repo) {
                release.tag == format!("version_{version}")
            } else if (app.id, app.repo) == (crate::curated::DOOP.id, crate::curated::DOOP.repo) {
                release.tag == format!("desktop-v{version}")
            } else if (app.id, app.repo) == (crate::curated::FREEPLANE.id, crate::curated::FREEPLANE.repo) {
                release.tag == format!("release-{version}")
            } else if [crate::curated::MACVIM, crate::curated::MEETINGBAR].iter().any(|recipe| (app.id, app.repo) == (recipe.id, recipe.repo)) {
                release_tag_version(app.repo, &release.tag).as_ref() == Some(version)
            } else if [crate::curated::OPENTTD, crate::curated::GNUCASH].iter().any(|recipe| (app.id, app.repo) == (recipe.id, recipe.repo)) {
                version.patch == 0 && release.tag == format!("{}.{}", version.major, version.minor)
            } else if (app.id, app.repo) == (crate::curated::MIST.id, crate::curated::MIST.repo) {
                version.patch == 0 && release.tag == format!("v{}.{}", version.major, version.minor)
            } else if [
                crate::curated::LIBREPCB,
                crate::curated::PIKA_COLOR,
                crate::curated::KOHARU,
                crate::curated::GEANY,
                crate::curated::LOGSEQ_DB,
                crate::curated::PLAYCOVER,
                crate::curated::MULLVAD_BROWSER,
            ]
            .iter()
            .any(|recipe| (app.id, app.repo) == (recipe.id, recipe.repo))
            {
                release.tag == version.to_string()
            } else if [crate::curated::VIRTUALBUDDY, crate::curated::WWDC, crate::curated::MATERIAL_MAKER]
                .iter()
                .any(|recipe| (app.id, app.repo) == (recipe.id, recipe.repo))
            {
                release.tag == version.to_string() || (version.patch == 0 && release.tag == format!("{}.{}", version.major, version.minor))
            } else if (app.id, app.repo) == (crate::curated::UTM.id, crate::curated::UTM.repo) && release.tag == "v5.0.9-2" {
                release_tag_version(app.repo, &release.tag).as_ref() == Some(version)
            } else if (app.id, app.repo) == (crate::curated::SYNCTHING_MACOS.id, crate::curated::SYNCTHING_MACOS.repo) {
                release.tag == format!("v{version}-1")
            } else if app.id == crate::curated::ANKI.id {
                anki_date_version(&release.tag).as_ref() == Some(version)
            } else if (app.id, app.repo) == (crate::curated::ZEN.id, crate::curated::ZEN.repo) {
                zen_release_version(&release.tag).as_ref() == Some(version)
            } else if [crate::curated::RUSTDESK.id, crate::curated::VSCODIUM.id].contains(&app.id)
                || (app.id, app.repo) == (crate::curated::OSAURUS.id, crate::curated::OSAURUS.repo)
                || (app.id, app.repo) == (crate::curated::FREECAD.id, crate::curated::FREECAD.repo)
                || (app.id, app.repo) == (crate::curated::EASYDICT.id, crate::curated::EASYDICT.repo)
                || (app.id, app.repo) == (crate::curated::DOCKDOOR.id, crate::curated::DOCKDOOR.repo)
                || (app.id, app.repo) == (crate::curated::COTEDITOR.id, crate::curated::COTEDITOR.repo)
                || app.uses_zotero_releases()
                || app.uses_blender_releases()
                || app.uses_gimp_releases()
                || app.uses_vlc_releases()
                || app.uses_inkscape_releases()
            {
                release.tag == version.to_string()
            } else {
                release.tag == format!("v{version}")
            };
            version.pre.is_empty() && version.build.is_empty() && canonical_tag
        })
        && reviewed_assets(app.repo, &release.tag).any(|reviewed| {
            reviewed.name.ends_with(".dmg")
                && reviewed.name == asset.name
                && reviewed.url == asset.url
                && reviewed.size == asset.size
                && reviewed.sha256 == asset.sha256
        })
}

/// A PKG is extracted only after qualification of that exact release and layout.
pub fn naps2_mac_asset(release: &Release, asset: &Asset) -> bool {
    asset.name.ends_with(".pkg") && reviewed_naps2_asset(release, asset)
}

/// Only the publisher's reviewed x64 bundles are eligible for the Linux user installation.
pub fn naps2_linux_asset(release: &Release, asset: &Asset) -> bool {
    asset.name.ends_with("-linux-x64.flatpak") && reviewed_naps2_asset(release, asset)
}

fn reviewed_naps2_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == format!("v{version}"))
        && reviewed_assets(crate::curated::NAPS2.repo, &release.tag).any(|reviewed| {
            reviewed.name == asset.name && reviewed.url == asset.url && reviewed.size == asset.size && reviewed.sha256 == asset.sha256
        })
}

const SOLVESPACE_MAC_DMG: &str = "SolveSpace.dmg";

/// SolveSpace publishes the same DMG filename under stable tags such as v3.3.
pub fn solvespace_mac_asset(release: &Release, asset: &Asset) -> bool {
    let Some(version) = &release.version else { return false };
    let canonical_tag =
        release.tag == format!("v{version}") || (version.patch == 0 && release.tag == format!("v{}.{}", version.major, version.minor));
    !release.prerelease
        && version.pre.is_empty()
        && version.build.is_empty()
        && canonical_tag
        && asset.name == SOLVESPACE_MAC_DMG
        && asset.url == format!("{}{}/{SOLVESPACE_MAC_DMG}", download_prefix(crate::curated::SOLVESPACE.repo), release.tag)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::SOLVESPACE.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

const LAPCE_MAC_DMG: &str = "Lapce-macos.dmg";

/// The universal package is unversioned; bind it to the publisher's stable tag and digest.
pub fn lapce_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| version.pre.is_empty() && version.build.is_empty() && format!("v{version}") == release.tag)
        && asset.name == LAPCE_MAC_DMG
        && asset.url == format!("{}{}/{LAPCE_MAC_DMG}", download_prefix(crate::curated::LAPCE.repo), release.tag)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::LAPCE.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

const KEYCASTR_MAC_ZIP: &str = "KeyCastr.app.zip";

/// KeyCastr uses one unversioned ZIP name. The official stable tag and checksum identify its bytes.
pub fn keycastr_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| version.pre.is_empty() && version.build.is_empty() && format!("v{version}") == release.tag)
        && asset.name == KEYCASTR_MAC_ZIP
        && asset.url == format!("{}{}/{KEYCASTR_MAC_ZIP}", download_prefix(crate::curated::KEYCASTR.repo), release.tag)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::KEYCASTR.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

/// The official Maccy ZIP has one name across versions, so qualify each exact archive.
pub fn maccy_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| version.pre.is_empty() && version.build.is_empty() && release.tag == version.to_string())
        && reviewed_assets(crate::curated::MACCY.repo, &release.tag).any(|reviewed| {
            reviewed.name == asset.name && reviewed.url == asset.url && reviewed.size == asset.size && reviewed.sha256 == asset.sha256
        })
}

pub fn alt_tab_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == format!("v{version}"))
        && reviewed_assets(crate::curated::ALT_TAB.repo, &release.tag).any(|reviewed| reviewed == *asset)
}

pub fn amethyst_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == format!("v{version}"))
        && reviewed_assets(crate::curated::AMETHYST.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

pub fn hidden_bar_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == format!("v{version}"))
        && reviewed_assets(crate::curated::HIDDEN_BAR.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

pub fn sloth_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && version::parse(&release.tag).is_some_and(|version| release.version.as_ref() == Some(&version))
        && reviewed_assets(crate::curated::SLOTH.repo, &release.tag).any(|reviewed| reviewed == *asset)
}

pub fn swiftbar_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == format!("v{version}"))
        && reviewed_assets(crate::curated::SWIFTBAR.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

pub fn github_desktop_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == format!("release-{version}"))
        && reviewed_assets(crate::curated::GITHUB_DESKTOP.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

pub fn loop_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == version.to_string())
        && reviewed_assets(crate::curated::LOOP.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

pub fn dyad_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == format!("v{version}"))
        && asset.name.ends_with(".zip")
        && reviewed_assets(crate::curated::DYAD.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

pub fn hammerspoon_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == version.to_string())
        && reviewed_assets(crate::curated::HAMMERSPOON.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

pub fn ice_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == version.to_string())
        && reviewed_assets(crate::curated::ICE.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

pub fn netnewswire_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && netnewswire_mac_version(&release.tag).as_ref() == release.version.as_ref()
        && reviewed_assets(crate::curated::NETNEWSWIRE.repo, &release.tag).any(|reviewed| reviewed == *asset)
}

pub fn stellarium_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.patch == 0 && version.pre.is_empty() && version.build.is_empty() && release.tag == format!("v{}.{}", version.major, version.minor)
        })
        && reviewed_assets(crate::curated::STELLARIUM.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

fn picard_version(tag: &str) -> Option<Version> {
    let label = tag.strip_prefix("release-")?;
    let version = Version::parse(label).ok()?;
    (version.to_string() == label && version.pre.is_empty() && version.build.is_empty() && version.major >= 3).then_some(version)
}

/// Use the stable Apple Silicon disk image from the official Picard release.
pub fn picard_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && picard_version(&release.tag).as_ref().is_some_and(|version| {
            Some(version) == release.version.as_ref() && asset.name == format!("MusicBrainz-Picard-{version}-macOS-13.0-arm64.dmg")
        })
        && asset.url == format!("{}{}/{}", download_prefix(crate::curated::PICARD.repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(crate::curated::PICARD.repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

/// Only the official stable Handy AppImage for Linux x86_64 is managed.
pub fn handy_linux_asset(release: &Release, asset: &Asset) -> bool {
    let repo = crate::curated::HANDY.repo;
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == format!("v{version}")
                && asset.name == format!("Handy_{version}_amd64.AppImage")
        })
        && asset.url == format!("{}{}/{}", download_prefix(repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

/// Only the official stable Ghost Downloader 3 AppImage for Linux x86_64 is managed.
pub fn ghost_downloader_linux_asset(release: &Release, asset: &Asset) -> bool {
    let repo = crate::curated::GHOST_DOWNLOADER.repo;
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == format!("v{version}")
                && asset.name == format!("Ghost-Downloader-v{version}-Linux-x86_64.AppImage")
        })
        && asset.url == format!("{}{}/{}", download_prefix(repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && reviewed_assets(repo, &release.tag)
            .find(|reviewed| reviewed.name == asset.name)
            .is_none_or(|reviewed| reviewed.size == asset.size && reviewed.sha256 == asset.sha256)
}

fn ente_auth_version(tag: &str) -> Option<Version> {
    let label = tag.strip_prefix("auth-v")?;
    let version = version::parse(label)?;
    (version.pre.is_empty()
        && version.build.is_empty()
        && version.to_string() == label
        && (version.major, version.minor, version.patch) >= (4, 4, 26))
        .then_some(version)
}

/// Only the Ente Auth desktop DMG on the official GitHub release can name the stable channel.
pub fn ente_auth_tag_from_download(location: &str) -> Option<String> {
    let prefix = download_prefix(crate::curated::ENTE_AUTH.repo);
    let (tag, name) = location.strip_prefix(&prefix)?.split_once('/')?;
    let _ = ente_auth_version(tag)?;
    (name == format!("ente-{tag}.dmg")).then(|| tag.to_string())
}

/// How a reviewed official Windows x64 MSI registers itself where that differs from the app's catalog
/// identity. Empty lists keep the catalog's: its name, its publisher and `<id>.exe` in a folder
/// named after the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowsMsiRecipe {
    /// The repository whose releases carry the reviewed packages.
    pub repo: &'static str,
    /// `DisplayName` values the uninstall record may carry.
    pub display_names: &'static [&'static str],
    /// A `DisplayName` that also names the version, matched by this prefix (`VSCodium 1.143.17232 (x64)`).
    pub display_prefix: Option<&'static str>,
    /// `Publisher` values the uninstall record may carry.
    pub publishers: &'static [&'static str],
    /// Install folders below Program Files or the per-user Programs folder.
    pub folders: &'static [&'static str],
    /// Executables, relative to the install folder.
    pub exes: &'static [&'static str],
    /// The registered `DisplayVersion` adds a fourth number to the release version (`5.14.3.0`).
    pub four_part_version: bool,
}

impl WindowsMsiRecipe {
    const fn catalog(repo: &'static str) -> Self {
        Self { repo, display_names: &[], display_prefix: None, publishers: &[], folders: &[], exes: &[], four_part_version: false }
    }

    const fn publisher(repo: &'static str, publishers: &'static [&'static str]) -> Self {
        Self { publishers, ..Self::catalog(repo) }
    }
}

/// The reviewed Windows x64 MSI recipe of an app, if it has one.
pub fn windows_msi_recipe(id: &str) -> Option<WindowsMsiRecipe> {
    use crate::curated as c;
    let recipe = WindowsMsiRecipe::catalog;
    let publisher = WindowsMsiRecipe::publisher;
    Some(match id {
        "lightcraft" => recipe("storytold/lightcraft"),
        "photocraft" => recipe("storytold/photocraft"),
        "anicraft" => recipe("storytold/anicraft"),
        "soundcraft" => recipe("storytold/soundcraft"),
        "texturecraft" => recipe("storytold/texturecraft"),
        "wordcraft" => recipe("storytold/wordcraft"),
        "cadcraft" => recipe("storytold/cadcraft"),
        "craft-anything" => recipe("storytold/craft-anything"),
        "deckcraft" => recipe("storytold/deckcraft"),
        "designcraft" => recipe("storytold/designcraft"),
        "effectcraft" => recipe("storytold/effectcraft"),
        "figcraft" => recipe("storytold/figcraft"),
        "filmcraft" => recipe("storytold/filmcraft"),
        "gridcraft" => recipe("storytold/gridcraft"),
        "pdfcraft" => recipe("storytold/pdfcraft"),
        "vectorcraft" => recipe("storytold/vectorcraft"),
        "solidcraft" => recipe("tangency-labs/solidcraft"),
        "duplicati" => WindowsMsiRecipe {
            display_names: &["Duplicati"],
            folders: &["Duplicati 2"],
            exes: &["Duplicati.GUI.TrayIcon.exe"],
            ..publisher(c::DUPLICATI.repo, &["Duplicati Team"])
        },
        "normcap" => WindowsMsiRecipe {
            display_names: &["NormCap"],
            folders: &["NormCap"],
            exes: &["NormCap.exe"],
            ..publisher("dynobo/normcap", &["dynobo"])
        },
        "mailcraft" => publisher("UCSLabs/mailcraft", &["MailCraft contributors"]),
        "nextcloud-desktop" => WindowsMsiRecipe {
            display_names: &["Nextcloud"],
            folders: &["Nextcloud"],
            exes: &["nextcloud.exe"],
            four_part_version: true,
            ..publisher(c::NEXTCLOUD_DESKTOP_RELEASES_REPO, &["Nextcloud GmbH"])
        },
        "keepassxc" => recipe(c::KEEPASSXC.repo),
        "drawio" => recipe(c::DRAWIO.repo),
        "libreoffice" => recipe(c::LIBREOFFICE.repo),
        "handy" => publisher(c::HANDY.repo, &["pais"]),
        "naps2" => publisher(c::NAPS2.repo, &["NAPS2 Software"]),
        "onionshare" => publisher(c::ONIONSHARE.repo, &["Micah Lee, et al."]),
        "rapidraw" => publisher(c::RAPIDRAW.repo, &["github"]),
        "rustdesk" => WindowsMsiRecipe { four_part_version: true, ..publisher(c::RUSTDESK.repo, &["Purslane Tech Pte. Ltd."]) },
        "bruno" => WindowsMsiRecipe { four_part_version: true, ..publisher(c::BRUNO.repo, &["Anoop M D"]) },
        "zulip" => WindowsMsiRecipe { four_part_version: true, ..publisher(c::ZULIP.repo, &["Kandra Labs, Inc."]) },
        "termix" => WindowsMsiRecipe { four_part_version: true, ..publisher(c::TERMIX.repo, &["Karmaa"]) },
        "cryptomator" => WindowsMsiRecipe { four_part_version: true, ..publisher(c::CRYPTOMATOR.repo, &["Skymatic GmbH"]) },
        "onlyoffice" => WindowsMsiRecipe {
            display_names: &["ONLYOFFICE"],
            folders: &["ONLYOFFICE\\DesktopEditors"],
            exes: &["DesktopEditors.exe"],
            four_part_version: true,
            ..publisher(c::ONLYOFFICE.repo, &["Ascensio System SIA"])
        },
        "deskreen" => WindowsMsiRecipe {
            display_names: &["Deskreen CE"],
            folders: &["deskreen-ce"],
            exes: &["Deskreen CE.exe"],
            four_part_version: true,
            ..publisher(c::DESKREEN.repo, &["deskreen.com"])
        },
        "simplex-chat" => WindowsMsiRecipe {
            display_names: &["SimpleX"],
            folders: &["SimpleX"],
            exes: &["SimpleX.exe"],
            ..publisher(c::SIMPLEX_CHAT.repo, &["Unknown"])
        },
        "epicenter-whispering" => WindowsMsiRecipe { exes: &["whispering.exe"], ..publisher(c::WHISPERING.repo, &["Braden Wong"]) },
        "meetily" => WindowsMsiRecipe { display_names: &["meetily"], ..publisher(c::MEETILY.repo, &["Meetily", "meetily"]) },
        "vscodium" => WindowsMsiRecipe { display_prefix: Some("VSCodium "), exes: &["VSCodium.exe"], ..publisher(c::VSCODIUM.repo, &["VSCodium"]) },
        "anki" => publisher(c::ANKI.repo, &["Damien Elmes"]),
        "audacity" => WindowsMsiRecipe {
            display_names: &["Audacity 4.0"],
            folders: &["Audacity 4"],
            exes: &["bin\\Audacity4.exe"],
            four_part_version: true,
            ..publisher(c::AUDACITY.repo, &["Audacity"])
        },
        "musescore" => WindowsMsiRecipe {
            display_names: &["MuseScore Studio 4"],
            folders: &["MuseScore 4"],
            exes: &["bin\\MuseScore4.exe"],
            four_part_version: true,
            ..publisher(c::MUSESCORE.repo, &["MuseScore Limited"])
        },
        "pdfsam-basic" => {
            WindowsMsiRecipe { exes: &["pdfsam.exe"], four_part_version: true, ..publisher(c::PDFSAM_BASIC.repo, &["Sober Lemur S.r.l."]) }
        }
        "atomic-chat" => WindowsMsiRecipe { exes: &["Atomic-Chat.exe"], ..publisher(c::ATOMIC_CHAT.repo, &["Atomic Mail Systems"]) },
        "qownnotes" => publisher(c::QOWNNOTES.repo, &["Patrizio Bekerle"]),
        "drawpile" => publisher(c::DRAWPILE.repo, &["Drawpile contributors"]),
        "flameshot" => WindowsMsiRecipe { exes: &["bin\\flameshot.exe"], ..publisher(c::FLAMESHOT.repo, &["flameshot-org"]) },
        "nomacs" => {
            WindowsMsiRecipe { display_names: &["nomacs - Image Lounge"], exes: &["bin\\nomacs.exe"], ..publisher(c::NOMACS.repo, &["TU Wien"]) }
        }
        "qalculate" => WindowsMsiRecipe {
            display_names: &["Qalculate!"],
            folders: &["Qalculate"],
            exes: &["qalculate.exe"],
            ..publisher(c::QALCULATE.repo, &["Hanna Knutsson"])
        },
        "pdfarranger" => WindowsMsiRecipe {
            folders: &["PDF Arranger", "pdfarranger"],
            exes: &["pdfarranger.exe"],
            ..publisher(c::PDFARRANGER.repo, &["The PDF Arranger team"])
        },
        "openpencil" => publisher(c::OPEN_PENCIL.repo, &["dannote"]),
        "screentogif" => publisher(c::SCREENTOGIF.repo, &["Nicke Manarin"]),
        "locally-uncensored" => WindowsMsiRecipe { exes: &["locally-uncensored.exe"], ..publisher(c::LOCALLY_UNCENSORED.repo, &["PurpleDoubleD"]) },
        "jasp" => WindowsMsiRecipe {
            display_names: &["JASP Statistical Software"],
            exes: &["JASPDesktop.exe"],
            ..publisher(c::JASP.repo, &["JASP Services B.V."])
        },
        // The 3.13.0 package registers itself as 3.13.99, newer than 3.13.1: it has no receipt.
        "db-browser-for-sqlite" => {
            WindowsMsiRecipe { exes: &["DB Browser for SQLite.exe"], ..publisher(c::DB_BROWSER_SQLITE.repo, &["DB Browser for SQLite Team"]) }
        }
        "lapce" => publisher(c::LAPCE.repo, &["Lapce"]),
        "transmission" => WindowsMsiRecipe {
            display_prefix: Some("Transmission "),
            exes: &["transmission-qt.exe"],
            ..publisher(c::TRANSMISSION.repo, &["Transmission Project"])
        },
        "neovide" => publisher(c::NEOVIDE.repo, &["Neovide"]),
        "frescobaldi" => WindowsMsiRecipe { exes: &["Frescobaldi.exe"], ..publisher(c::FRESCOBALDI.repo, &["Wilbert Berendsen"]) },
        "ksnip" => WindowsMsiRecipe { display_names: &["ksnip"], folders: &["ksnip"], ..publisher(c::KSNIP.repo, &["ksnip"]) },
        // The x64 package installs below Program Files (x86) and registers 1.7.1.0 for v1.7.1.0.
        "pdf4qt" => WindowsMsiRecipe { exes: &["Pdf4QtEditor.exe"], four_part_version: true, ..publisher(c::PDF4QT.repo, &["Jakub Melka"]) },
        "sonic-visualiser" => WindowsMsiRecipe { exes: &["Sonic Visualiser.exe"], ..publisher(c::SONIC_VISUALISER.repo, &["sonicvisualiser.org"]) },
        // The release also carries `mumble_server-*.msi`; only the client has a receipt.
        "mumble" => WindowsMsiRecipe {
            display_names: &["Mumble (client)"],
            folders: &["Mumble"],
            exes: &["client\\mumble.exe"],
            ..publisher(c::MUMBLE.repo, &["Mumble VoIP"])
        },
        // For both, a stub `<app>.exe` in the install folder starts the real one in `app-<version>`.
        "headlamp" => WindowsMsiRecipe {
            display_names: &["Headlamp (Machine - MSI)"],
            exes: &["headlamp.exe"],
            four_part_version: true,
            ..publisher(c::HEADLAMP.repo, &["Kinvolk"])
        },
        "logseq" => WindowsMsiRecipe { exes: &["Logseq.exe"], four_part_version: true, ..publisher(c::LOGSEQ.repo, &["Logseq"]) },
        "mattermost" => WindowsMsiRecipe { four_part_version: true, ..publisher(c::MATTERMOST.repo, &["Mattermost, Inc."]) },
        "rocketchat" => {
            WindowsMsiRecipe { exes: &["Rocket.Chat.exe"], four_part_version: true, ..publisher(c::ROCKET_CHAT.repo, &["Rocket.Chat Support"]) }
        }
        "zeal" => WindowsMsiRecipe { ..publisher(c::ZEAL.repo, &["Oleg Shparber"]) },
        "yubico-authenticator" => WindowsMsiRecipe {
            folders: &["Yubico"],
            exes: &["Yubico Authenticator\\authenticator.exe"],
            ..publisher(c::YUBICO_AUTHENTICATOR.repo, &["Yubico AB"])
        },
        "blinko" => WindowsMsiRecipe { ..publisher(c::BLINKO.repo, &["blinko"]) },
        "lap" => WindowsMsiRecipe { ..publisher(c::LAP.repo, &["julyx10"]) },
        "lrcget" => WindowsMsiRecipe { ..publisher(c::LRCGET.repo, &["lrclib"]) },
        "solomd" => WindowsMsiRecipe { ..publisher(c::SOLOMD.repo, &["zhitong"]) },
        "opendeck" => WindowsMsiRecipe { ..publisher(c::OPENDECK.repo, &["Aman Khanna (nekename)"]) },
        "beekeeper-studio" => WindowsMsiRecipe {
            exes: &["Beekeeper Studio.exe"],
            four_part_version: true,
            ..publisher(c::BEEKEEPER_STUDIO.repo, &["Beekeeper Studio Team"])
        },
        "clypra" => WindowsMsiRecipe { ..publisher(c::CLYPRA.repo, &["AIEraDev"]) },
        "wasabi-wallet" => {
            WindowsMsiRecipe { folders: &["WasabiWallet"], exes: &["wassabee.exe"], ..publisher(c::WASABI_WALLET.repo, &["zkSNACKs"]) }
        }
        "dashbeam" => WindowsMsiRecipe { ..publisher(c::DASHBEAM.repo, &["dashbeam"]) },
        "capptivo" => WindowsMsiRecipe { exes: &["desktop.exe"], ..publisher(c::CAPPTIVO.repo, &["capptivo"]) },
        "game-save-manager" => WindowsMsiRecipe {
            display_names: &["RGSM"],
            folders: &["RGSM"],
            exes: &["rgsm.exe"],
            ..publisher(c::GAME_SAVE_MANAGER.repo, &["game-save-manager"])
        },
        // The package registers the jpackage default `Unknown` as its publisher; the registered name `LinuxCommandLibrary` is what tells it apart.
        "linux-command-library" => WindowsMsiRecipe {
            display_names: &["LinuxCommandLibrary"],
            folders: &["LinuxCommandLibrary"],
            exes: &["LinuxCommandLibrary.exe"],
            ..publisher(c::LINUX_COMMAND_LIBRARY.repo, &["Unknown"])
        },
        "mouzi" => WindowsMsiRecipe { ..publisher(c::MOUZI.repo, &["mouzi"]) },
        "hula" => WindowsMsiRecipe { ..publisher(c::HULA.repo, &["hula"]) },
        "markeron" => WindowsMsiRecipe { ..publisher(c::MARKERON.repo, &["markeron"]) },
        "mimi" => WindowsMsiRecipe { display_names: &["mimi"], folders: &["mimi"], ..publisher(c::MIMI.repo, &["yuxino"]) },
        "readany" => WindowsMsiRecipe { exes: &["app.exe"], ..publisher(c::READANY.repo, &["readany"]) },
        "open-dronelog" => WindowsMsiRecipe { ..publisher(c::OPEN_DRONELOG.repo, &["drone-logbook"]) },
        "koharu" => WindowsMsiRecipe { display_names: &["koharu"], folders: &["koharu"], ..publisher(c::KOHARU.repo, &["Koharu"]) },
        "ueli" => WindowsMsiRecipe {
            display_names: &["Ueli"],
            folders: &["ueli"],
            exes: &["Ueli.exe"],
            four_part_version: true,
            ..publisher(c::UELI.repo, &["Oliver Schwendener"])
        },
        "kensaku" => WindowsMsiRecipe { ..publisher(c::KENSAKU.repo, &["Yash Jangid"]) },
        "gmpublisher" => WindowsMsiRecipe { ..publisher(c::GMPUBLISHER.repo, &["William Venner"]) },
        "frpc-desktop" => {
            WindowsMsiRecipe { display_names: &["Frpc-Desktop"], folders: &["Frpc-Desktop"], ..publisher(c::FRPC_DESKTOP.repo, &["liujiawei"]) }
        }
        "nightingale" => WindowsMsiRecipe { ..publisher(c::NIGHTINGALE.repo, &["rzru"]) },
        "markflowy" => WindowsMsiRecipe { ..publisher(c::MARKFLOWY.repo, &["drl990114"]) },
        "dbx" => WindowsMsiRecipe { four_part_version: true, ..publisher(c::DBX.repo, &["dbx"]) },
        "geolibre" => WindowsMsiRecipe {
            display_names: &["GeoLibre Desktop"],
            folders: &["GeoLibre Desktop"],
            exes: &["geolibre-desktop.exe"],
            ..publisher(c::GEOLIBRE.repo, &["geolibre"])
        },
        "wealthfolio" => WindowsMsiRecipe { ..publisher(c::WEALTHFOLIO.repo, &["teymz"]) },
        "owncloud-client" => WindowsMsiRecipe {
            display_names: &["ownCloud"],
            folders: &["ownCloud"],
            exes: &["owncloud.exe"],
            four_part_version: true,
            ..publisher(c::OWNCLOUD_CLIENT.repo, &["ownCloud GmbH"])
        },
        _ => return None,
    })
}

/// A Windows x64 app that installs from a reviewed portable ZIP (receipts in [`crate::windows_zips`]): the repository whose
/// releases carry it, and whether its executable reports the version with a trailing `.0` (`4.5.4.0` for `4.5.4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowsZipRecipe {
    pub repo: &'static str,
    pub zero_revision: bool,
    /// The executable at the root of the ZIP when it is not `<id>.exe`.
    pub exe: &'static str,
}

/// The reviewed Windows x64 portable-ZIP recipe of an app, if it has one.
pub fn windows_zip_recipe(id: &str) -> Option<WindowsZipRecipe> {
    crate::windows_zips::recipe_of(id).map(|(repo, zero_revision, exe)| WindowsZipRecipe { repo, zero_revision, exe })
}

/// Repository of an app with a reviewed Windows x64 portable ZIP.
pub fn reviewed_windows_zip_repo(id: &str) -> Option<&'static str> {
    windows_zip_recipe(id).map(|recipe| recipe.repo)
}

/// Admit only the exact official ZIP whose cycle was reviewed, of a stable release whose tag names its version.
pub fn reviewed_windows_zip_asset(repo: &str, release: &Release, asset: &Asset) -> bool {
    windows_zip_admitted(repo, release, asset, &reviewed_assets(repo, &release.tag).collect::<Vec<_>>())
}

/// The rule of [`reviewed_windows_zip_asset`] against the given receipts (`reviewed`), so a test can use receipts of its own.
pub fn windows_zip_admitted(repo: &str, release: &Release, asset: &Asset, reviewed: &[Asset]) -> bool {
    !release.prerelease
        && release.version.is_some()
        && release_tag_version(repo, &release.tag) == release.version
        && asset.name.ends_with(".zip")
        && reviewed.iter().any(|receipt| receipt == asset)
}

/// Repository of an app with a reviewed Windows x64 setup program ([`crate::windows_setups`]).
pub fn reviewed_windows_setup_repo(id: &str) -> Option<&'static str> {
    crate::windows_setups::recipe_of(id).map(|setup| setup.repo)
}

/// Admit only the exact official setup program whose cycle was reviewed, of a stable release whose tag names its version.
pub fn windows_setup_admitted(repo: &str, release: &Release, asset: &Asset, reviewed: &[Asset]) -> bool {
    !release.prerelease
        && release.version.is_some()
        && release_tag_version(repo, &release.tag) == release.version
        && asset.name.ends_with(".exe")
        && reviewed.iter().any(|receipt| receipt == asset)
}

/// Repositories whose Windows installer recipe requires a reviewed x64 MSI.
pub fn reviewed_windows_msi_repo(id: &str) -> Option<&'static str> {
    #[cfg(feature = "test-support")]
    if crate::test_windows::matches(id) {
        return None;
    }
    windows_msi_recipe(id).map(|recipe| recipe.repo)
}

/// The receipted Windows installers for (`id`, `tag`): the MSI files Install takes on
/// Windows x64, by name and size. Empty when the recipe has no Windows receipt for the
/// tag; without a receipt no file is installable, so the card keeps its interval (#324,
/// review of #533). Queries the reviewed receipts directly: no second index, no copy.
pub fn reviewed_windows_msi_exact(id: &str, tag: &str) -> Vec<Asset> {
    let Some(repo) = reviewed_windows_msi_repo(id) else { return Vec::new() };
    reviewed_assets_of(repo, tag).into_iter().filter(|asset| asset.name.ends_with(".msi") && asset.size > 0).collect()
}

/// Admit only the exact official x64 MSI whose signed package was reviewed.
pub fn reviewed_windows_msi_asset(repo: &str, release: &Release, asset: &Asset) -> bool {
    if repo == crate::curated::LIBREOFFICE.repo {
        return !release.prerelease
            && libreoffice_stable_version(&release.tag).as_ref() == release.version.as_ref()
            && release.version.as_ref().and_then(libreoffice_windows_msi).as_ref() == Some(asset);
    }
    !release.prerelease
        && release.version.is_some()
        && release_tag_version(repo, &release.tag) == release.version
        && asset.name.ends_with(".msi")
        && reviewed_assets(repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// The repository of an app that, on macOS, installs only a release with a receipt for its disk
/// image (#104; the other apps' receipts are in [`crate::mac_receipts`], #123). The rule for apps
/// checked with `SHA256SUMS.txt` is in docs/install-sources.md:
/// a version counts as verified on a system only once its cycle there (install, open, update,
/// remove) has passed, and the receipt (name, size, SHA-256) is added in the change that records
/// that cycle. Until then the check offers the newest release that has one (#105).
pub fn mac_receipt_repo(id: &str) -> Option<&'static str> {
    match id {
        "gridcraft" => Some("storytold/gridcraft"),
        // Their disk images (`Handy_<v>_aarch64.dmg`, `draw.io-arm64-<v>.dmg`) carry no digest in the
        // release, and the generic `<app>-<v>-macos-*.dmg` names don't exist upstream (#164).
        "handy" => Some(crate::curated::HANDY.repo),
        "drawio" => Some(crate::curated::DRAWIO.repo),
        _ => crate::mac_receipts::repo_of(id),
    }
}

/// Admit only the exact disk image of `release` whose cycle on macOS has a receipt.
pub fn reviewed_mac_receipt_asset(repo: &str, release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.is_some()
        && release_tag_version(repo, &release.tag) == release.version
        && asset.name.ends_with(".dmg")
        && reviewed_assets(repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// The repository of an app that, on Linux x64, installs only a release with a receipt for its
/// AppImage (#123): the same rule as [`mac_receipt_repo`], with the receipts in
/// [`crate::linux_receipts`] and their cycles under `docs/verification/ricevute-altre-app-123/linux`.
pub fn linux_receipt_repo(id: &str) -> Option<&'static str> {
    crate::linux_receipts::repo_of(id)
}

/// Admit only the exact AppImage of `release` whose cycle on Linux has a receipt.
pub fn reviewed_linux_receipt_asset(repo: &str, release: &Release, asset: &Asset) -> bool {
    crate::linux_receipts::reviewed(repo, release, asset)
}

/// The official signed Ruffle archive reviewed on Apple Silicon.
pub fn ruffle_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == format!("v{version}"))
        && reviewed_assets(crate::curated::RUFFLE.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// Sigil's signed Apple Silicon archives contain bundle metadata and framework links.
pub fn sigil_mac_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == version.to_string())
        && reviewed_assets(crate::curated::SIGIL.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

// Official package receipts apply only to the original repository, tag and exact asset.
/// The Windows ZIP is limited to the exact Pencil2D releases tested here.
pub fn pencil2d_windows_asset(release: &Release, asset: &Asset) -> bool {
    let repo = crate::curated::PENCIL2D.repo;
    !release.prerelease
        && release.version.is_some()
        && release_tag_version(repo, &release.tag) == release.version
        && reviewed_assets(repo, &release.tag).any(|reviewed| reviewed == *asset && asset.name.starts_with("pencil2d-win64-"))
}

/// The Windows ZIP is limited to the exact Shotcut releases tested here.
pub fn shotcut_windows_asset(release: &Release, asset: &Asset) -> bool {
    let repo = crate::curated::SHOTCUT.repo;
    !release.prerelease
        && release.version.is_some()
        && release_tag_version(repo, &release.tag) == release.version
        && reviewed_assets(repo, &release.tag).any(|reviewed| reviewed == *asset && asset.name.starts_with("shotcut-win64-"))
}

/// The Windows ZIP is limited to the exact Pixelorama releases tested here.
pub fn pixelorama_windows_asset(release: &Release, asset: &Asset) -> bool {
    let repo = crate::curated::PIXELORAMA.repo;
    !release.prerelease
        && release.version.is_some()
        && release_tag_version(repo, &release.tag) == release.version
        && reviewed_assets(repo, &release.tag).any(|reviewed| reviewed == *asset && asset.name == "Pixelorama-Windows-64bit.zip")
}

/// The Windows ZIP is limited to the exact PeaZip releases tested here.
pub fn peazip_windows_asset(release: &Release, asset: &Asset) -> bool {
    let repo = crate::curated::PEAZIP.repo;
    !release.prerelease
        && release.version.is_some()
        && release_tag_version(repo, &release.tag) == release.version
        && reviewed_assets(repo, &release.tag).any(|reviewed| reviewed == *asset && asset.name.ends_with(".WIN64.zip"))
}

/// A fre:ac Windows ZIP is admitted only at the independently measured bytes of the proven releases.
pub fn freac_windows_asset(release: &Release, asset: &Asset) -> bool {
    let repo = crate::curated::FREAC.repo;
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == format!("v{version}")
                && asset.name == format!("freac-{version}-windows-x64.zip")
        })
        && reviewed_assets(repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// Moonlight's Windows ZIP is admitted only at the bytes of the proven releases.
pub fn moonlight_windows_asset(release: &Release, asset: &Asset) -> bool {
    let repo = crate::curated::MOONLIGHT.repo;
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == format!("v{version}")
                && asset.name == format!("MoonlightPortable-x64-{version}.zip")
        })
        && reviewed_assets(repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// LocalSend's Windows ZIP is admitted only at the independently verified bytes.
pub fn localsend_windows_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == format!("v{version}")
                && asset.name == format!("LocalSend-{version}-windows-x86-64.zip")
        })
        && reviewed_assets(crate::curated::LOCALSEND.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// Admit only the measured KopiaUI Windows packages.
pub fn kopia_windows_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && crate::version::parse(&release.tag).as_ref() == Some(version)
                && asset.name == format!("KopiaUI-{}-win.zip", release.tag.trim_start_matches('v'))
        })
        && reviewed_assets(crate::curated::KOPIA.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// Admit only the measured Cutter Windows packages.
pub fn cutter_windows_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && crate::version::parse(&release.tag).as_ref() == Some(version)
                && asset.name == format!("Cutter-{}-Windows-x86_64.zip", release.tag)
        })
        && reviewed_assets(crate::curated::CUTTER.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// Admit only the independently measured standard Godot Windows editors.
pub fn godot_windows_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && godot_stable_version(&release.tag).as_ref() == release.version.as_ref()
        && release.version.is_some()
        && asset.name == format!("Godot_v{}_win64.exe.zip", release.tag)
        && reviewed_assets(crate::curated::GODOT_RELEASES_REPO, &release.tag).any(|reviewed| &reviewed == asset)
}

/// Material Maker's Windows ZIP is admitted only at the independently verified bytes.
pub fn material_maker_windows_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && crate::version::parse(&release.tag).as_ref() == Some(version)
                && asset.name == format!("material_maker_{}_windows.zip", release.tag.replace('.', "_"))
        })
        && reviewed_assets(crate::curated::MATERIAL_MAKER.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// Logseq DB's Windows ZIP is admitted only at the independently verified database-edition bytes.
pub fn logseq_db_windows_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == version.to_string()
                && asset.name == format!("Logseq-win-x64-{version}.zip")
        })
        && reviewed_assets(crate::curated::LOGSEQ_DB.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// AppFlowy's Windows ZIP is admitted only at the independently verified bytes.
pub fn appflowy_windows_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == version.to_string()
                && asset.name == format!("AppFlowy-{version}-windows-x86_64.zip")
        })
        && reviewed_assets(crate::curated::APPFLOWY.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// Kando's Windows ZIP is admitted only at the independently verified bytes.
pub fn kando_windows_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == format!("v{version}")
                && asset.name == format!("Kando-win32-x64-{version}.zip")
        })
        && reviewed_assets(crate::curated::KANDO.repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// Furnace's Windows ZIP is admitted only at the independently measured proven bytes.
pub fn furnace_windows_asset(release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| release.tag == format!("v{}", crate::version::label(version)))
        && reviewed_assets("tildearrow/furnace", &release.tag).any(|reviewed| &reviewed == asset)
}

/// Caesium's Windows ZIP is admitted only at the independently measured proven bytes.
pub fn caesium_windows_asset(release: &Release, asset: &Asset) -> bool {
    let repo = crate::curated::CAESIUM.repo;
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| {
            version.pre.is_empty()
                && version.build.is_empty()
                && release.tag == format!("v{version}")
                && asset.name == format!("caesium-image-compressor-{version}-win-portable.zip")
        })
        && reviewed_assets(repo, &release.tag).any(|reviewed| &reviewed == asset)
}

/// The reviewed assets of a release, for the callers outside this module.
pub fn reviewed_assets_of(repo: &str, tag: &str) -> Vec<Asset> {
    reviewed_assets(repo, tag).collect()
}

/// The reviewed assets by (repository, tag): file name, size and SHA-256. The first entry of a pair wins.
/// A table, not a `match`, so [`receipt_tags`] can list every release it names.
const REVIEWED_RECEIPTS: &[(&str, &str, &[DigestReceipt])] = &[
    (
        "luckjiawei/frpc-desktop",
        "v2.1.0",
        &[("Frpc-Desktop_2.1.0_universal.dmg", 17517283, "3c76bdb5fef543b60d999b7fce6e9680b0a8978f83d4d55fd45eac5d6bb61ce2")],
    ),
    (
        "luckjiawei/frpc-desktop",
        "v2.1.1",
        &[("Frpc-Desktop_2.1.1_universal.dmg", 17517462, "7334806e3e6d0ba8c78655883172510a3e7a7b02b323b55625a1b7386774efdc")],
    ),
    (
        "https://gitlab.com/wireshark/wireshark",
        "v4.6.10",
        &[("Wireshark 4.6.10.dmg", 143_928_564, "1fa2b3cca5da747eedb83cb023f46b876edbf54dcc234b7d2a80863f417f036b")],
    ),
    (
        "https://gitlab.com/wireshark/wireshark",
        "v5.0.0",
        &[("Wireshark 5.0.0.dmg", 151_314_290, "a4545aa5d53239ffe5ade902ccb016fe178bd7f80bf917e60482b0c23168bb4a")],
    ),
    (
        "https://invent.kde.org/education/labplot",
        "v2.12.0",
        &[("labplot-2.12.0-arm64.dmg", 211_011_569, "b4ccf38806584755174c34ace9574261c96d1d6d19003296c6a9414bae046403")],
    ),
    (
        "https://invent.kde.org/education/labplot",
        "v2.12.1",
        &[("labplot-2.12.1-arm64.dmg", 211_231_456, "6f6f8675189059d08a6a6cfe33b14ff8b864ce18ea2987d412f120a31e32aa56")],
    ),
    (
        "https://invent.kde.org/multimedia/kid3",
        "v3.10.1",
        &[("kid3-3.10.1-Darwin-arm64.dmg", 32_617_885, "b8d5339c8b2e584e073a42f8f90fce8cc6865e121040d1a10d476d74d0a54950")],
    ),
    (
        "https://invent.kde.org/multimedia/kid3",
        "v3.10.2",
        &[("kid3-3.10.2-Darwin-arm64.dmg", 33_712_917, "851181d89f68f70a198153a0091fb40f6d0282a358db38268dfb00bf31279a95")],
    ),
    (
        "tildearrow/furnace",
        "v0.6.8.2",
        &[("furnace-0.6.8.2-win64.zip", 37_142_931, "fa2e3a050fb8a98d025bd3b8264a0cd10a6d6609afda7468a998bce36f6d6681")],
    ),
    (
        "tildearrow/furnace",
        "v0.6.8.3",
        &[("furnace-0.6.8.3-win64.zip", 36_138_576, "040c30cb522c9446d76bf2f17995c8ad3f21b34e4984b4cca6db8e2a9bf0fd87")],
    ),
    (
        "Lymphatus/caesium-image-compressor",
        "v2.8.4",
        &[("caesium-image-compressor-2.8.4-win-portable.zip", 30_031_756, "eea2cbd82833df2da7dc0dfc64e21e4cf92fd6c86c4250723aea5a5483c41256")],
    ),
    (
        "Lymphatus/caesium-image-compressor",
        "v2.8.5",
        &[("caesium-image-compressor-2.8.5-win-portable.zip", 30_106_368, "44417dfe07725e84ad8b173185d56e66def50a653e6c05216c47f7b6f6493839")],
    ),
    (
        "duplicati/duplicati",
        "v2.4.1.1_stable_2026-11-25",
        &[("duplicati-2.4.1.1_stable_2026-11-25-win-x64-gui.msi", 110_167_552, "11f908cb3c52e50215b97217d06eca752224aeb3010cecfe2e9ed867af1e7d6a")],
    ),
    (
        "duplicati/duplicati",
        "v2.4.1.2_stable_2026-11-30",
        &[("duplicati-2.4.1.2_stable_2026-11-30-win-x64-gui.msi", 110_197_248, "37a2d505470d21eb288e77b71a2c48187db728955c7a43074f75191e1296cbc3")],
    ),
    (
        "dynobo/normcap",
        "v0.5.9",
        &[("NormCap-0.5.9-x86_64-Windows.msi", 127_182_113, "7728d71125d2f08e2ad89ffb0a7cc13b738e26194fdb9852974e332e59778e5e")],
    ),
    (
        "dynobo/normcap",
        "v0.6.0",
        &[("NormCap-0.6.0-x86_64-Windows.msi", 118_881_634, "3dc7eed6ab1834259dba2af1ba986e10064197a51da4fa0d84c21efa09ecc34e")],
    ),
    (
        "UCSLabs/mailcraft",
        "v0.17.1",
        &[("mailcraft-0.17.1-windows-x64.msi", 38_785_024, "f2c3d1d1657ba966105e4357efe5a5bae974e2a355ae6f6abd2c341fd6e59b61")],
    ),
    (
        "UCSLabs/mailcraft",
        "v0.15.0",
        &[("mailcraft-0.15.0-windows-x64.msi", 29_908_992, "3f083ef357c02056b445f1459bd83b6fc2e02327e72d9e670508d2af6759f72c")],
    ),
    (
        "UCSLabs/mailcraft",
        "v0.16.0",
        &[("mailcraft-0.16.0-windows-x64.msi", 32_894_976, "ca6de3898ef4a8885b59fac87d0c92bd24112804a2784ac387390805a3b4a927")],
    ),
    (
        "magiksoft/aider-desk",
        "v0.92.0",
        &[
            ("aider-desk-0.92.0-macos-arm64.dmg", 339_492_455, "9472c4afd8bbe5bb3b15f730e151090b7c2559d5398c8321d9ddf7c85aae6cc6"),
            ("aider-desk-0.92.0-x86_64.AppImage", 355_730_213, "fb50e2385449c702dae571837ec50cec500e56c92af9112f8f0a8fa6c66da587"),
        ],
    ),
    (
        "magiksoft/aider-desk",
        "v0.93.0",
        &[
            ("aider-desk-0.93.0-macos-arm64.dmg", 338_687_954, "b166d37fc423172df8f38e6b2af44baa216d470f82241b0fe8cb4af6c47b25a8"),
            ("aider-desk-0.93.0-x86_64.AppImage", 346_755_649, "26f1e49b19c5d1eac8a4c8979e8ab79d140d2e34e48895c9bd58ae38829d31b7"),
        ],
    ),
    (
        "zulip/zulip-desktop",
        "v5.14.2",
        &[
            ("Zulip-5.14.2-arm64.dmg", 123_295_839, "e54a5e6bcd0150914cf2a2942ccf8ac8df58aa1102039dc66d47af79c6d28776"),
            ("Zulip-5.14.2-x64.msi", 128_851_968, "f549d0ed26954f866fab358e012191d154a397f526cd57b3f57853e206cbc435"),
        ],
    ),
    (
        "zulip/zulip-desktop",
        "v5.14.3",
        &[
            ("Zulip-5.14.3-arm64.dmg", 123_486_500, "ef1cd8427f54553f828ece1db8eca2acd4f28dc41a298e5aaf33a29db49343f4"),
            ("Zulip-5.14.3-x64.msi", 128_995_328, "975955cbee2af945e8c4875c99dadddcf9ecc3d7a0a6a3d9ccdfe8c423cffbdc"),
        ],
    ),
    (
        "onionshare/onionshare",
        "v2.7.2",
        &[
            ("OnionShare-2.7.2.dmg", 183_956_471, "1723fc3ffe50208fd6a32e59118f379183881194ebdab351ce69b5e40a1caf0e"),
            ("OnionShare-win64-2.7.2.msi", 145_768_448, "4844b23ab16e7f78954f185b3fd164aed6c53b81574e05206d6e7278f2acd54d"),
        ],
    ),
    (
        "onionshare/onionshare",
        "v2.7.3",
        &[
            ("OnionShare-2.7.3.dmg", 184_429_470, "6fa4fe394834cea3082f4e13f2972cefef3a3edb5bdf73ca2d473b61890c7f03"),
            ("OnionShare-win64-2.7.3.msi", 146_554_880, "0a0d3d60511b699ea6a091aef0698331c9d019a51fe69bd65486b46f6ef9fb6e"),
        ],
    ),
    (
        "MarkEdit-app/MarkEdit",
        "v1.38.0",
        &[("MarkEdit-1.38.0-apple-silicon.dmg", 3_557_180, "9af851af07b3bd4fd99bb54533688adce69b461c776e3b13bce3168a7f447035")],
    ),
    (
        "MarkEdit-app/MarkEdit",
        "v1.37.0",
        &[("MarkEdit-1.37.0-apple-silicon.dmg", 3_418_554, "d3d576d7066a7ee6ff83de608552d55a0d5f3d3c8c238e222aaf86d8af01cd89")],
    ),
    (
        "MarkEdit-app/MarkEdit",
        "v1.37.1",
        &[("MarkEdit-1.37.1-apple-silicon.dmg", 3_425_682, "36fb91d3451c4d239ef168dd38614d1f4b24e56a50e696b2c8ac2d608ec54626")],
    ),
    ("lzhgus/Capso", "v1.2.10", &[("Capso-1.2.10.dmg", 10_402_244, "cb69b06203b73811dfa0d48b869617eacc7808d5433e55d7e62767ec0a40344f")]),
    ("lzhgus/Capso", "v1.2.11", &[("Capso-1.2.11.dmg", 10_734_508, "78187b1d529e1fcf78fba658f8f63333ed9cf6c86a84403eddb380cfecba9c56")]),
    (
        "vorssaint/vorssaint-utils",
        "v3.4.4",
        &[("Vorssaint-3.4.4.dmg", 28_244_392, "952582444fe60d460a0453dea7392a5b6641d98c79d60e98f9f25d323bdb47d3")],
    ),
    (
        "vorssaint/vorssaint-utils",
        "v3.4.5",
        &[("Vorssaint-3.4.5.dmg", 29_041_485, "f4f1eb6ccb3d5b4e3a16f5350dfdd0d541e6130b3e5a418f1f0017ad8540eb89")],
    ),
    (
        "OpenBoard-org/OpenBoard",
        "v1.7.6",
        &[("OpenBoard-1.7.6.dmg", 463_841_224, "33c41fc8debe93dbb99fb2643470ea07418f02071900c7c9b68f44dfe59d9332")],
    ),
    (
        "OpenBoard-org/OpenBoard",
        "v1.7.7",
        &[("OpenBoard-1.7.7.dmg", 463_927_736, "23a0c2eb78a21f7edf36649c6cd99890a819a757d4f5f8b0498e13dac0353a88")],
    ),
    (
        "mullvad/mullvad-browser",
        "16.0.2",
        &[("mullvad-browser-macos-16.0.2.dmg", 162_985_935, "7076f0355c054c9cb3c5f22af298495abd23721b23fa03b7c698870ef53d7841")],
    ),
    (
        "mullvad/mullvad-browser",
        "16.0.3",
        &[("mullvad-browser-macos-16.0.3.dmg", 163_035_356, "28d7053a27eead62a8e551d2dbf460745508571c561f6226d00c867ef1e6c9b4")],
    ),
    (
        "RodZill4/material-maker",
        "1.7",
        &[
            ("material_maker_1_7.dmg", 138_206_490, "af07244151d890f2ee4863c0cb8cdc526b7ca226b8dfcfe14bb8ae6acbc98550"),
            ("material_maker_1_7_windows.zip", 109_821_136, "deb4416bc939861d48097a866a8b2bf0363c29ff64874f2e04478658ff900808"),
        ],
    ),
    (
        "RodZill4/material-maker",
        "1.8",
        &[
            ("material_maker_1_8.dmg", 137_711_855, "2549aa9c18b71550355b752e03a1afd5a199dc7f56eafb371c06b721182ef3d8"),
            ("material_maker_1_8_windows.zip", 109_622_143, "4dc604a09b8f2143f429aaba42e0829a83137c4e8b0d91b79d610c542c5ee9ff"),
        ],
    ),
    ("PlayCover/PlayCover", "3.0.0", &[("PlayCover_3.0.0.dmg", 5_564_506, "c25deeedbe4806d4c5c486e05e7696e3479c1294a7c51f0baf1715ed53371e26")]),
    ("PlayCover/PlayCover", "3.1.0", &[("PlayCover_3.1.0.dmg", 5_563_083, "5c3a291827f4802f665daf5c33a6bfe6ef0df2c6dff3f9e554db6514176196e7")]),
    (
        "KaringX/karing",
        "v1.2.26.2932",
        &[("karing_1.2.26.2932_macos_universal.dmg", 116_879_271, "3631628da559b802aebb8435431f2f0aa01da132cb2a87985abc636fcb4369fc")],
    ),
    (
        "KaringX/karing",
        "v1.2.26.2934",
        &[
            ("karing_1.2.26.2934_macos_universal.dmg", 116_908_954, "eade8421f83695ce440709fb07a477995fa64ff0608e6180d6e4cca1bf7bc79e"),
            ("karing_1.2.26.2934_linux_amd64.AppImage", 73_660_920, "f7202cbd77de6a8e9cda77ae194f158e8e8426262513581cb0cfef785ecc5f37"),
        ],
    ),
    ("leits/MeetingBar", "v4.11.6", &[("MeetingBar.dmg", 11_294_412, "4f19af496d4ff44b9b0ee02be02bc76207f3e365a7f9e77c7219a08c607838d7")]),
    ("leits/MeetingBar", "v5.0.0", &[("MeetingBar.dmg", 8_210_845, "26d4759f73f429c2aa93d225704bf85cdde8b1c035c12aadeb63d4dddbdae1e4")]),
    (
        "syncthing/syncthing-macos",
        "v2.1.5-1",
        &[("Syncthing-2.1.5-1.dmg", 28_061_360, "50903a2a6221856e1c36e3c5c5ff39e897053d29aa1f685ad576622c93069e88")],
    ),
    (
        "syncthing/syncthing-macos",
        "v2.1.6-1",
        &[("Syncthing-2.1.6-1.dmg", 28_069_114, "f81d091bb19c42b3bb7a2fda9e80f1794cdb27fadb18b094b0c99b53ef571e2d")],
    ),
    // 3.7.0 was validated only as the already-installed source of a security update.
    (
        "desktop/desktop",
        "release-3.7.1",
        &[("GitHub.Desktop-arm64.zip", 556_131_016, "3706e508bb16d96f4c23c1e760d0867ede27d35ead00545d9a9e206ee83049f5")],
    ),
    (
        "XiaoYouChR/Ghost-Downloader-3",
        "v4.5.11",
        &[
            ("Ghost-Downloader-v4.5.11-Linux-x86_64.AppImage", 94_968_312, "39177d2cde51617182be5bcd836a1722012acb0147f4f93791587effe2794956"),
            ("Ghost-Downloader-v4.5.11-macOS-arm64.dmg", 67_408_491, "36d531576819349920abb0008a6105046f5e48c3bcf7d8e478c61b03edb87ca9"),
        ],
    ),
    (
        "XiaoYouChR/Ghost-Downloader-3",
        "v4.6.1",
        &[
            ("Ghost-Downloader-v4.6.1-Linux-x86_64.AppImage", 86_133_240, "68e6615f66d10f26c127e94d6db6926064831488fb6f5d93f1189ed4d21519eb"),
            ("Ghost-Downloader-v4.6.1-macOS-arm64.dmg", 59_261_074, "85f87ae7d2100b2296bf09097cc3e56011b1dc96e05fab7e1c7af6bf29caf38c"),
        ],
    ),
    ("utmapp/UTM", "v5.0.8", &[("UTM.dmg", 304_304_581, "7b2d7b2e2a02b3de1757ef19a8f36573e6d9cceae8c8cca0abcbcaa4a852019a")]),
    ("utmapp/UTM", "v5.0.9-2", &[("UTM.dmg", 304_699_821, "1a76ddcf61ab424a5ae1d1b68a16a9b2e84b748716afce905ee77740d8e86127")]),
    ("tisfeng/Easydict", "2.25.0", &[("Easydict.dmg", 35_766_921, "a8b6893cd3366c864eaac22fd8fadd52968c5119dd40fe5d61947cad3d2bfd16")]),
    ("tisfeng/Easydict", "2.26.0", &[("Easydict.dmg", 35_761_660, "b88e29e8ffb62ecad2159964e2b2c06150c522c1de34f41c62faadd750d5715e")]),
    (
        "ganeshrvel/openmtp",
        "v3.2.25",
        &[("openmtp-3.2.25-mac-arm64.dmg", 123_800_559, "801babe2b3629d12f59431189cf45f3c5d5006bc75e8a6871a7d0c97f17ec47f")],
    ),
    (
        "ganeshrvel/openmtp",
        "v3.3.0",
        &[("openmtp-3.3.0-mac-arm64.dmg", 126_208_067, "bf6c2cbbea94c001cb781e1ed6ab2259ebcad01d8fce58120e5dcc253c228425")],
    ),
    (
        "invoke-ai/launcher",
        "v1.8.4",
        &[
            ("Invoke-Community-Edition-1.8.4-arm64.dmg", 132_977_226, "1fef3202e4ffb8e17d7fdbc6b45640afd4a8f6d570bd7b6a903ab3d0052ac2d6"),
            ("Invoke-Community-Edition-1.8.4.AppImage", 145_780_182, "071f4dabc2aebf9f302af21d438826b6d5aec80ec9c4ed6bd76ebb07b5fdf266"),
        ],
    ),
    (
        "invoke-ai/launcher",
        "v1.8.5",
        &[
            ("Invoke-Community-Edition-1.8.5-arm64.dmg", 132_949_779, "33642d5f8d23dee3891e12f3694e82ff7101c23e7806c70ff907426d592c34cc"),
            ("Invoke-Community-Edition-1.8.5.AppImage", 145_780_235, "2a1da742c26ff541b39a2b337ef4639e1a6709fdb52d54957016a886c3cb5e5f"),
        ],
    ),
    ("ninxsoft/Mist", "v0.30", &[("Mist.0.30.dmg", 14_906_897, "2773b1b70fb2155d8ca73a9ce8da8f3c947beabd03c32c09740535152bdb60a1")]),
    ("ninxsoft/Mist", "v0.40", &[("Mist.0.40.dmg", 15_997_728, "889d05e0139bf1627b4334c331c47f5747f904993f4cd919b072d84a4f2984d8")]),
    ("coteditor/CotEditor", "7.2.1", &[("CotEditor_7.2.1.dmg", 27_994_624, "6665e670faaba5c246ce603240f65d50537b45b184154bd9c640bdedf13829ae")]),
    ("coteditor/CotEditor", "7.1.3", &[("CotEditor_7.1.3.dmg", 26_757_632, "c8cbe6437434516bb23f93efe057fd058ad56ded5523ac113081a8ae68dab184")]),
    ("coteditor/CotEditor", "7.2.0", &[("CotEditor_7.2.0.dmg", 27_885_568, "7df697c2108e55c1431b6f4563128e1fcb436ee56a7156df9c2846a573d42a27")]),
    (
        "MonitorControl/MonitorControl",
        "v4.4.0",
        &[("MonitorControl.4.4.0.dmg", 20_391_423, "e058da598b92f6ca674f4398c0b6fa49b3b5567ccfddccf6c6a5b23c5c625612")],
    ),
    ("Gnucash/gnucash", "5.16", &[("Gnucash-Arm-5.16-3.dmg", 180_283_562, "26ae2e340edf2a58fdb906962cc48eb4ec1cf1a7b5862b72108f9a5401fd664b")]),
    ("Gnucash/gnucash", "5.17", &[("Gnucash-Arm-5.17-1.dmg", 180_289_229, "adbc91d6d69a297c1c599ad2849303a06c01310130d355473c0700f80dd2eb32")]),
    (
        "Floorp-Projects/Floorp",
        "v12.21.5",
        &[("floorp-macOS-universal.dmg", 270_792_484, "854ad879418d6adb5552b536317a45fec79df635e926ee9d96afa73e2866c03f")],
    ),
    (
        "Floorp-Projects/Floorp",
        "v12.21.1",
        &[("floorp-macOS-universal.dmg", 260_513_224, "e3520c1f553319ff704a821cbcc72dae49e544459843ba2e8fadaff8ce370629")],
    ),
    (
        "Floorp-Projects/Floorp",
        "v12.21.2",
        &[("floorp-macOS-universal.dmg", 262_628_533, "3a6a7b4b38d300ed1f38a38a42127a4d26502e14e4308713af31ac4af4083c7f")],
    ),
    (
        "Floorp-Projects/Floorp",
        "v12.21.3",
        &[("floorp-macOS-universal.dmg", 263_902_666, "455a419cb4d560335fa07ade6ddc6af7a34fa17bd887a73d8916aa54436a565a")],
    ),
    (
        "Stellarium/stellarium",
        "v26.2",
        &[("Stellarium-26.2-qt6-macOS.zip", 540_774_033, "960cdf1526a2989d213bc2c75f4b5747fd77f5a580345286a4913825ad192978")],
    ),
    (
        "Stellarium/stellarium",
        "v26.3",
        &[("Stellarium-26.3-qt6-macOS.zip", 552_945_699, "919579d2e5537089796e7fb925d8f2d07926dae657a147b60cb756cb391aba8b")],
    ),
    ("sw33tLie/macshot", "v4.3.0", &[("MacShot-Offline.dmg", 7_421_744, "6b2e735d3812ac136c5c6a2f130550c29aed0e37179fadf8776ed4ae2fc7c890")]),
    ("sw33tLie/macshot", "v4.4.0", &[("MacShot-Offline.dmg", 8_624_563, "fd845b5e691c9094cf012d466bd4754350d6df6e0142098172c04c1ca5d951bc")]),
    (
        "freeplane/freeplane",
        "release-1.13.3",
        &[("Freeplane-1.13.3-apple.dmg", 144_017_558, "f6c8639cbe91ca431c84b44eb64ab0b3f984454ec0203e1132e49586265a2347")],
    ),
    (
        "freeplane/freeplane",
        "release-1.13.5",
        &[("Freeplane-1.13.5-apple.dmg", 147_343_258, "14e0badf46ac98aa3919503700772c66c02b59c0bba4711c370d149838d6acfb")],
    ),
    (
        "cjpais/Handy",
        "v0.10.1",
        &[
            ("Handy_0.10.1_amd64.AppImage", 123_988_472, "f89e267b89983d069a9cbfa74b5e93aa3fa04455702b84fb55a5e6792048395f"),
            ("Handy_0.10.1_x64_en-US.msi", 32_923_648, "249f3d89fd4fbb0ce8ad9acc8d1e611bd09362f04329c0f87813945ce816eb49"),
        ],
    ),
    (
        "cjpais/Handy",
        "v0.10.2",
        &[
            ("Handy_0.10.2_aarch64.dmg", 14_979_688, "b8b893fbf9e8262abb0e363cb0ac6715cc69eac2fd6ffd8c0785278083a0e3ca"),
            ("Handy_0.10.2_amd64.AppImage", 124_029_432, "17c5f1a4a33f9c4c5c234a084cc0aaf766f3a5b62662e02d70e51161800ace17"),
            ("Handy_0.10.2_x64_en-US.msi", 32_935_936, "7f42865ed359836a185ec4eabbea339bb7a54dcb1332ce6558e3781ce9927b29"),
        ],
    ),
    (
        "localsend/localsend",
        "v1.18.2",
        &[("LocalSend-1.18.2-windows-x86-64.zip", 26_113_764, "737aab1829d901e1d798cddd1e5fdc06ba9dfcc9ea50cfe3805e047005d5e71a")],
    ),
    (
        "localsend/localsend",
        "v1.19.0",
        &[
            ("LocalSend-1.19.0-windows-x86-64.zip", 26_092_132, "1b131a225e30bb46c7b4ffee23577716b2d0605108aded27899375033ff69abc"),
            ("LocalSend-1.19.0.dmg", 52_878_051, "5645789cc976298b893267c025f0945d8673baed3bb302a201eb8b96991e43d4"),
            ("LocalSend-1.19.0-linux-x86-64.AppImage", 61_752_512, "e72ce88383a32beec9701583c22e298037f7683f9590cea7b3a281f58c2ec2b3"),
        ],
    ),
    (
        "obsproject/obs-studio",
        "33.0.3",
        &[("OBS-Studio-33.0.3-macOS-Apple.dmg", 209_590_030, "92212873b6f84c54285203cac3f846590ac00dfad76b312cf266100ff5edf0c8")],
    ),
    (
        "kopia/kopia",
        "v0.23.0",
        &[
            ("KopiaUI-0.23.0-arm64.dmg", 147_215_056, "387ca1530829fc95667b23e88b644f9f0cf9f49a2abfeffeed22e3fc261f6e29"),
            ("KopiaUI-0.23.0-win.zip", 154_549_140, "748e9135e5ac1c5b485b6078914347bab442532798adba6638495af9895bf99a"),
        ],
    ),
    (
        "kopia/kopia",
        "v0.23.1",
        &[
            ("KopiaUI-0.23.1-arm64.dmg", 149_169_871, "f2adb1869c603c66aaeabd846affd21df426c614cc8285230f5465f9389a003c"),
            ("KopiaUI-0.23.1-win.zip", 156_437_031, "66e1075a036e1b2446269c2a0d4d852e791a6ca0753d348cb85889f07ee04602"),
        ],
    ),
    (
        "transmission/transmission",
        "4.1.3",
        &[
            ("Transmission-4.1.3.dmg", 11_186_296, "d622736c19990262f2ab12183e1acaa5b0dad5777ddc7db0a187c06e035a7e1a"),
            ("transmission-4.1.3-x64.msi", 23_326_720, "c8ea492d8f46fadac26e0c05b244cabba556201d5fe348dfcf1cf036621741f8"),
        ],
    ),
    (
        "transmission/transmission",
        "4.1.4",
        &[
            ("Transmission-4.1.4.dmg", 11_545_854, "495c5d21d515c8deb859b0db6692fd5606644a1613c2cac87c1d3e7672755a59"),
            ("transmission-4.1.4-x64.msi", 23_457_792, "cf51e5772f39a3ead3c8f763b689399b9b4b8b016a4c0ca68ab5d6c634be2e1c"),
        ],
    ),
    ("iina/iina", "v1.5.0", &[("IINA.v1.5.0.dmg", 113_048_935, "8fad50479b10e09645053457cec46bd53d054ced2242cfe68f74586735a20dc7")]),
    ("iina/iina", "v1.5.1", &[("IINA.v1.5.1.dmg", 113_092_405, "f414507ec60bcfeda3a9f539f74470253e31b619d031e7a9e9a71519da1598cd")]),
    ("iina/iina", "v1.5.2", &[("IINA.v1.5.2.dmg", 112_444_318, "59f72c0ce3d70f929ced4e4343124705db55fb2aa1acf46d7c8dd1e5b7134b17")]),
    ("HandBrake/HandBrake", "1.11.1", &[("HandBrake-1.11.1.dmg", 47_719_592, "0973dcc4ccf53388498fbb35dbf7118b28276f2fe4ecbf08eca8596985f2c684")]),
    ("HandBrake/HandBrake", "1.11.2", &[("HandBrake-1.11.2.dmg", 47_978_117, "4afe27aaa77a7bbb0dcda1a335d96a5f53649f2649fb84de6982ffecc35de9d7")]),
    (
        "Zackriya-Solutions/meetily",
        "v0.4.1",
        &[
            ("meetily_0.4.1_aarch64.dmg", 47_951_342, "16f84b1769619ba3da93bc43e9c1fa3320ce2b00cc9e99225a3d21302770eaf5"),
            ("meetily_0.4.1_x64_en-US.msi", 68_653_056, "fe31ec9fb247821de411e95635c43a3399354dd8a2ce9263460412b021a4d72b"),
        ],
    ),
    (
        "Zackriya-Solutions/meetily",
        "v0.5.0",
        &[
            ("meetily_0.5.0_aarch64.dmg", 48_053_942, "c7ac63bf80c4085d95388e6c569c95f9a7bcb1b539f3fe964f4522c63eac2ef3"),
            ("meetily_0.5.0_x64_en-US.msi", 68_816_896, "34333b28a2f8f5851ee546e5f917e2612dcca36729d1d6989a7854a86ba4d7ba"),
        ],
    ),
    (
        "Rizzo-AI-Academy/rizzo-pii",
        "v2.1.0",
        &[
            ("Rizzo-PII-2.1.0-macOS-arm64.dmg", 132_561_673, "f94fd21db84e9e355b9bd873c50686ead334e38bebed39ae6daf7f54c336dfe7"),
            ("Rizzo-PII-2.1.0-Linux-x86_64.AppImage", 240_437_752, "8162bc99082c0f742022e92eb2c9bd1b494319304f165efd2b56a9b83d0ff73e"),
        ],
    ),
    (
        "Rizzo-AI-Academy/rizzo-pii",
        "v2.2.0",
        &[
            ("Rizzo-PII-2.2.0-macOS-arm64.dmg", 197_183_674, "eb732c316dc5a60c84afe5a921162c7abb52575b3fb6e0aaf0c7902642c0e808"),
            ("Rizzo-PII-2.2.0-Linux-x86_64.AppImage", 306_035_192, "13e24b5e6a221b7044e801c5558002305319bce1dff95356dbc906446cc752ed"),
        ],
    ),
    (
        "audacity/audacity",
        "Audacity-4.0.1",
        &[
            ("audacity-linux-4.0.1-x86_64.AppImage", 73_755_128, "ca2f04f172124d1f18ac608749854c5d31f04ab266a758c348190c05d9b2087c"),
            ("audacity-macOS-4.0.1-arm64.dmg", 50_034_126, "278c8647b78c77af7f07dbd5e7d9bfc950bc14168047b65738716b61d12055ec"),
            ("audacity-win-4.0.1-x86_64.msi", 49_795_072, "efb652bf04168f5d4893f28b7cefaaf5ef385d9251544540ac774e3bf54793a3"),
        ],
    ),
    (
        "audacity/audacity",
        "Audacity-4.0.2",
        &[
            ("audacity-linux-4.0.2-x86_64.AppImage", 73_726_456, "a5f8787aa13cdb500a60fc013403b986776876b960cca962bc6e7fff066172f3"),
            ("audacity-macOS-4.0.2-arm64.dmg", 50_030_766, "fd462da6204cbf9758b44c7ce1c29d5fe5cab4f31ba308d33c125f1b170401c3"),
            ("audacity-win-4.0.2-x86_64.msi", 49_823_744, "ff6cad670befee96fee563056965fa5e17bfa8c7ea3aba10c461c18799409e22"),
        ],
    ),
    (
        "keepassxreboot/keepassxc",
        "2.7.12",
        &[
            ("KeePassXC-2.7.12-arm64.dmg", 34_360_675, "65f4f63607180c0a15794b4a4068f85e99ed5391c87c1fb9312648f1b36fed40"),
            ("KeePassXC-2.7.12-Win64.msi", 35_901_440, "feee096c1d5d0d7bb7b36b18174818f7bac889be7668c550ff0e5ef9206ea9a5"),
        ],
    ),
    (
        "keepassxreboot/keepassxc",
        "2.8.0",
        &[
            ("KeePassXC-2.8.0-1-arm64.dmg", 47_786_914, "85f0e75e258ef513f0fc7f5bf470cad0943b7d7e8191b2171f9898ad32e62b9c"),
            ("KeePassXC-2.8.0-x64.msi", 69_419_008, "4f105af5ba780428718c8be5614cf95deceed5cb3b474a9bd624c5df81cec6e5"),
        ],
    ),
    (
        "laurent22/joplin",
        "v3.7.22",
        &[
            ("Joplin-3.7.22.AppImage", 207_329_204, "2b0b1ee82999f00883d21d950c2fb5dff28ccc3d2f570248b3abd40e5100dfdc"),
            ("Joplin-3.7.22-arm64.DMG", 211_992_036, "185395eba8d9dac2d8656884cbb0e5b96bcb40b41d80c67126ce5526cb5186c8"),
        ],
    ),
    (
        "laurent22/joplin",
        "v3.7.24",
        &[
            ("Joplin-3.7.24.AppImage", 207_407_075, "64d544b8c865b53d975d1cc9438300465be860dfd9b6c7d4bb6f66a9f3777584"),
            ("Joplin-3.7.24-arm64.DMG", 212_067_439, "d95c2376035c7630dfb94f6eecca2f6edb3a27531626553a344f2b2308a5830e"),
        ],
    ),
    (
        "mltframework/shotcut",
        "v26.9.27",
        &[
            ("shotcut-macos-26.9.27.dmg", 210_131_979, "629b056bfee1670c1669dd73f19f76fe48e0cdf90e184dc1aa1bdd6d09aa2548"),
            ("shotcut-win64-26.9.27.zip", 213_335_062, "1f8c50ce7b125a2f0dcb60777b358e86baf03b8515982612b6adae10a83d93a5"),
        ],
    ),
    (
        "mltframework/shotcut",
        "v26.11.15",
        &[
            ("shotcut-macos-26.11.15.dmg", 211_234_714, "664c6ea4195d58dbf3fd43f3d74ae46d59b6310f9ac628d5e70a8e2786a4f80b"),
            ("shotcut-win64-26.11.15.zip", 196_097_953, "d704c12a8ce6d1fbe1a13155578ee5cf36b749a26503500cce38d8e68f900b0d"),
        ],
    ),
    ("PintaProject/Pinta", "3.1.1", &[("Pinta-macos-arm64.dmg", 67_815_026, "84912d381d835a912a11c092e74fef7ad5c13e8563d94dedb1f5e9ad7e9b2b3a")]),
    ("PintaProject/Pinta", "3.1.2", &[("Pinta-macos-arm64.dmg", 68_171_678, "daad4b3550e7d5f27928ccb9ca99392aa46a5ef71cfd54ce72c0b7a810f4f993")]),
    ("zed-industries/zed", "v1.32.0", &[("Zed-aarch64.dmg", 90_961_234, "93c3534a5947ad3064ea676ffeb36750e98397b0724c9819c8abb07dbb7ceaae")]),
    ("zed-industries/zed", "v1.29.3", &[("Zed-aarch64.dmg", 88_779_557, "b692c9effdfcec874c47f56c3b27df069a63c6b3d23ecd070ffec9238a708bb8")]),
    ("zed-industries/zed", "v1.30.2", &[("Zed-aarch64.dmg", 88_057_394, "36ab60379627730fc3ac6ab79bc57dba7a1cf6d6df8117b8e22190d9b639fff5")]),
    ("jgraph/drawio-desktop", "v31.5.2", &[("draw.io-31.5.2.msi", 151_302_144, "08629728da5caee6c5975e9ae6142ce2f64a5608cf785da2ba993c70aabf1911")]),
    (
        "jgraph/drawio-desktop",
        "v32.6.10",
        &[
            ("drawio-x86_64-32.6.10.AppImage", 152_706_651, "94158126a43016b4e6f24bbc2c840ab8b5a51c6bf2796e1b3dadc64390b2d256"),
            ("draw.io-arm64-32.6.10.dmg", 157_367_951, "83e4027837f89bfba9dafbcc5c0e4befa76e2ac7f4e37f7a7b40c817141a6727"),
        ],
    ),
    (
        "jgraph/drawio-desktop",
        "v32.7.4",
        &[
            ("drawio-x86_64-32.7.4.AppImage", 154_092_007, "7d78c781d4ec33d86dc48251c3cadc9c18dcea6bc5d581322c0335ccb33b222c"),
            ("draw.io-arm64-32.7.4.dmg", 158_930_055, "b0ba01224cdc4817ebf218d73b2a45ff3569f8c9135ad422c5157655062900b3"),
            ("draw.io-32.7.4.msi", 150_347_776, "e2ab1ca54a249b29dd4935017c4994ab2b7732a99fdf7b5b90c50799c75c3bc9"),
        ],
    ),
    ("exelban/stats", "v3.1.0", &[("Stats.dmg", 8_257_600, "a5f16b6606c8bd1fc847439a3b4a507153837167cb333514954882c2bc31e0e7")]),
    ("exelban/stats", "v3.1.1", &[("Stats.dmg", 8_386_915, "2fbe64690251e5c92102a2091052c76f440561397fcb7e0246821c331386bdd9")]),
    (
        "EpicenterHQ/epicenter",
        "v7.9.0",
        &[
            ("Whispering_7.9.0_aarch64.dmg", 15_206_641, "6a0e45d47ecdb2ada6afa8309914dd73c03db896fd153272e0891976867851c7"),
            ("Whispering_7.9.0_x64_en-US.msi", 24_821_760, "1c3dca5caf1de50fc476aaab5b1303a971e7d99da856503ca1e86bcc673ab1ab"),
            ("Whispering_7.9.0_amd64.AppImage", 104_409_592, "75b529a56ac3ecac5a6bfe773658654dbe260dda6463a6c0414e506396aca1ef"),
        ],
    ),
    (
        "EpicenterHQ/epicenter",
        "v7.11.0",
        &[
            ("Whispering_7.11.0_aarch64.dmg", 15_606_745, "7c15883a5562e594633e2636db5abbc8197b8ae93c4714711bf802b531eaf2d0"),
            ("Whispering_7.11.0_x64_en-US.msi", 23_764_992, "e6d56e8503334b5efe8451ccbde31f90505fbe657aa53f36736367e152cc6f9c"),
        ],
    ),
    ("ente/ente", "auth-v4.4.26", &[("ente-auth-v4.4.26.dmg", 46_193_389, "f063d87dc247feed7dba0ecdae208ffc22f9b5b2de0c58506394a2cae0610ada")]),
    ("ente/ente", "auth-v4.4.27", &[("ente-auth-v4.4.27.dmg", 58_891_715, "9c05d588b612d697f50d5b54cce1677cfac3c38a9aa32910279f68cd81f6c718")]),
    (
        "cryptomator/cryptomator",
        "1.19.6",
        &[
            ("cryptomator-1.19.6-x86_64.AppImage", 59_075_064, "a6167f6ab3c5f161b31726b94bcf0abcb7f78c857b16e485adeb8e5096b74acd"),
            ("Cryptomator-1.19.6-arm64.dmg", 58_714_109, "fdfc8ef50b10baca1078b7a9edf404e330363c8a3a40fda29f86dd5d3a0a0b02"),
            ("Cryptomator-1.19.6-x64.msi", 53_243_904, "ad416a6dff6ad969c2c346a9050b650e49fe5da9ac30c948148ae6b8412ebbce"),
        ],
    ),
    (
        "cryptomator/cryptomator",
        "1.19.7",
        &[
            ("cryptomator-1.19.7-x86_64.AppImage", 59_075_064, "7f0367d8b83fcda665016e1a907683a9037e61589f2493c4206ea850d55fef4e"),
            ("Cryptomator-1.19.7-arm64.dmg", 58_716_219, "c4818d38cb3f9919bfe276c812714596cc50da4d01a82ac2f22bf2e64b441677"),
            ("Cryptomator-1.19.7-x64.msi", 53_231_616, "e8079987c521549ed32ca37db2480417f31824ef847771428590f01c9e2442f5"),
        ],
    ),
    (
        "ActivityWatch/activitywatch",
        "v0.14.2",
        &[
            ("activitywatch-v0.14.2-macos-arm64.dmg", 65_835_856, "8341d56b5b43a60ca04ea2a3cc5ffbfb5e661cdb6430145d9ceb0f49dca63d65"),
            ("activitywatch-linux-x86_64.AppImage", 109_992_440, "216575f31d47488d8865c70352f948c52711ca348e74fc2412da82e6273b3621"),
        ],
    ),
    (
        "ActivityWatch/activitywatch",
        "v0.14.3",
        &[
            ("activitywatch-v0.14.3-macos-arm64.dmg", 67_250_584, "5462f3b90f9e1c0352061888d5f041029abb2ccfbe05e42c6dc63d91ff26bd4a"),
            ("activitywatch-linux-x86_64.AppImage", 110_492_152, "875aa539e81006e26695675dc55a14496d5a14fa7730495bda6a2e08ea92e59d"),
        ],
    ),
    ("borgbase/vorta", "v0.12.1", &[("Vorta-v0.12.1-arm.dmg", 45_686_573, "b65da5b0fc3dcb1792897eaf2dad62e0b2cbc1db4a577ff39668b28c7ae2600b")]),
    ("borgbase/vorta", "v0.12.2", &[("Vorta-v0.12.2-arm.dmg", 45_694_460, "2a377fa5e04068cdc4f8c9316e34046cc1bae11acca4e8daf20e4ca7fdb8723d")]),
    (
        "getopenscreen/openscreen",
        "v2.3.0",
        &[
            ("Openscreen-macOS-Apple-Silicon-2.3.0.dmg", 141_157_755, "db2f75451ac364e19c4d56e45a85b8572056312c54461979f13c7b1053ea2d82"),
            ("Openscreen-Linux-2.3.0.AppImage", 272_069_580, "8bc894f406122a058ae4d749d009b54abe8848486f830b849fe4b247d8290841"),
        ],
    ),
    (
        "getopenscreen/openscreen",
        "v2.4.0",
        &[
            ("Openscreen-macOS-Apple-Silicon-2.4.0.dmg", 141_308_945, "177374fd4b1b9290661db535010032247e0cea42f9bdf281c918c5e418876a51"),
            ("Openscreen-Linux-2.4.0.AppImage", 272_114_534, "7e07a389378b4d7ebac5a4270bc3ea1aa03d5af920401310df3ed96d2f794da5"),
        ],
    ),
    ("thewh1teagle/vibe", "v3.3.5", &[("vibe_3.3.5_aarch64.dmg", 38_715_249, "efaf965175cf9d6b7c6782e38eb42b50800a4645c06771584fcbd46c74d75807")]),
    ("thewh1teagle/vibe", "v3.3.8", &[("vibe_3.3.8_aarch64.dmg", 38_640_733, "48dd4ffd5b4fc6a9466fc2b68ee04d398e794404758577e46f27163614138a39")]),
    (
        "dosbox-staging/dosbox-staging",
        "v0.83.0",
        &[("dosbox-staging-macOS-v0.83.0.dmg", 44_531_761, "d8a771adfb8010fa6b5f7fb5351abfba659273ad01c89f03675a92bdbdae8167")],
    ),
    (
        "dosbox-staging/dosbox-staging",
        "v0.83.1",
        &[("dosbox-staging-macOS-v0.83.1.dmg", 44_185_617, "a016f04c25b0c27cc3dfa4165cd7242feb36d647fc9b3e4990ca83257d1012ad")],
    ),
    (
        "JannisX11/blockbench",
        "v5.2.1",
        &[("Blockbench_arm64_5.2.1.dmg", 128_702_946, "20fd51a18c7a757d9cb03bb0b89c99874d2d5bdbae733817a7877b15043aa78c")],
    ),
    (
        "JannisX11/blockbench",
        "v5.2.2",
        &[("Blockbench_arm64_5.2.2.dmg", 128_721_695, "0d072bf863ee3e0bcaecbd0de67a5ffd29dfbf6ee2e8fe5eeb872a14331c5c03")],
    ),
    (
        "JannisX11/blockbench",
        "v5.2.3",
        &[("Blockbench_arm64_5.2.3.dmg", 128_731_793, "493af8e5dfdc12768756578454052542cd9960523593811c56752c5a41f99a77")],
    ),
    (
        "AppFlowy-IO/AppFlowy",
        "0.15.0",
        &[("AppFlowy-0.15.0-macos-arm64.dmg", 119_452_957, "f431bf8fb995cb9b8fb2dd7701ace55707793ef8ae9a8024e820802ad5fe8ef0")],
    ),
    (
        "AppFlowy-IO/AppFlowy",
        "0.15.1",
        &[
            ("AppFlowy-0.15.1-macos-arm64.dmg", 119_286_434, "132641eb6c28c0399137b058e93cdc748f4416a7b1e012f6a3073850a8786070"),
            ("AppFlowy-0.15.1-windows-x86_64.zip", 140_087_644, "a039f88bdb191572a3c79053fcbda9d56b5b959873b0bc009384b20fdee11f58"),
        ],
    ),
    (
        "AppFlowy-IO/AppFlowy",
        "0.15.2",
        &[("AppFlowy-0.15.2-windows-x86_64.zip", 138_611_932, "451db0f05d635972f0fef78bf44e83c69104a9da177ad38401eeb4ec9ae19309")],
    ),
    ("actualbudget/actual", "v26.10.0", &[("Actual-mac-arm64.dmg", 143_479_378, "db3df92ab6febc0c4c682df7dd2c8b74dd4f47cc7035ca154d98ff883b318cfe")]),
    ("actualbudget/actual", "v26.11.0", &[("Actual-mac-arm64.dmg", 145_818_730, "734a96923e461f5c2741c1a531b353ca249bb2f2ef9f7cb6e9d2b23ddeaf3ba8")]),
    (
        "super-productivity/super-productivity",
        "v20.0.0",
        &[(SUPER_PRODUCTIVITY_MAC_DMG, 148_678_260, "63cd4b4dcb18420b21c61e0f68d1d792653511bccb1de26b5043844ba20be1c0")],
    ),
    (
        "super-productivity/super-productivity",
        "v20.1.0",
        &[(SUPER_PRODUCTIVITY_MAC_DMG, 148_973_846, "fdfb1625603537f0935209b609ba18fba587057ab01139dfe7098968c9a9748c")],
    ),
    (
        "super-productivity/super-productivity",
        "v20.2.0",
        &[(SUPER_PRODUCTIVITY_MAC_DMG, 149_020_330, "a7903af515c1edffdaf03e1a34b7c79c5580b460a986b47fe0f7c67f2f981de3")],
    ),
    // These older release assets do not carry an API digest: https://download.sqlitebrowser.org/SHA256SUMS.txt
    (
        "sqlitebrowser/sqlitebrowser",
        "v3.12.2",
        &[
            (DB_BROWSER_SQLITE_ARM64_3_12_2, 26_445_763, "0c2076e4479cb9db5c85123cfe9750641f92566694ff9f6c99906321a2c424e8"),
            ("DB.Browser.for.SQLite-3.12.2-win64.msi", 18_038_784, "723d601f125b0d2402d9ea191e4b310345ec52f76b61e117bf49004a2ff9b8ae"),
        ],
    ),
    (
        "sqlitebrowser/sqlitebrowser",
        "v3.13.1",
        &[
            ("DB.Browser.for.SQLite-v3.13.1.dmg", 45_618_256, "a641cfbfcc2ce609f07de44a35134dab53485ecc18e6d9afa297b514d74bd75e"),
            ("DB.Browser.for.SQLite-v3.13.1-win64.msi", 19_857_408, "d023d54b3a5db10c7e896089bb3dbe6e7f4bc4eaa9bbecb34ca414be5970f688"),
        ],
    ),
    (
        "storytold/craft-anything",
        "v0.6.0",
        &[
            ("craft-anything-0.6.0-macos-universal.dmg", 133_747_537, "c88b5b128eb2e827d232a910c026c7b23bb4c7002cf0e2d32fff48fbb675d8b5"),
            ("craft-anything-0.6.0-windows-x64.msi", 57_507_840, "a650c94819e6f8f6edccb2bbd804130413a273148a746edaff07e3590c75d042"),
        ],
    ),
    (
        "storytold/craft-anything",
        "v0.6.1",
        &[
            ("craft-anything-0.6.1-macos-universal.dmg", 135_621_623, "bbb777d221a4ffe693323c1b6e625f02e71bfa04d74d32a5d50c4542655ed664"),
            ("craft-anything-0.6.1-windows-x64.msi", 58_265_600, "e0d4daf96d657f98efda7348b20d399b183f2411cde00aea0116a685e6af2cdd"),
        ],
    ),
    (
        "storytold/lightcraft",
        "v0.21.0",
        &[("lightcraft-0.21.0-windows-x64.msi", 99_975_168, "e900ac8e70b2212c71b85190e4e1f75111e48c4f776b28d93963eac5c807d7ef")],
    ),
    (
        "storytold/lightcraft",
        "v0.21.1",
        &[("lightcraft-0.21.1-windows-x64.msi", 99_999_744, "16b8f4e12c93120b2db5a5f567798d1d1f33e2f55ddee901f1c8c0f072558a25")],
    ),
    (
        "storytold/lightcraft",
        "v0.22.0",
        &[("lightcraft-0.22.0-windows-x64.msi", 108_363_776, "4b5aac051e096b1fd61951ab193b9223f3699cccc9f4d024bb8af8ee691effff")],
    ),
    (
        "storytold/photocraft",
        "v0.24.6",
        &[("photocraft-0.24.6-windows-x64.msi", 171_552_768, "9a0b652b1088ef3a6f1b3fcea9db8c91bb4d6c5fa9e8a688c9e87dcbd150653d")],
    ),
    (
        "storytold/photocraft",
        "v0.23.0",
        &[("photocraft-0.23.0-windows-x64.msi", 118_390_784, "eac24e0e5a675c3cb50d25752138d63c405f0fb9482163968f0553d04653c789")],
    ),
    (
        "storytold/photocraft",
        "v0.23.1",
        &[("photocraft-0.23.1-windows-x64.msi", 118_427_648, "de757802d8a12a41718ba24248c281d83f3bbecd64c5230f46f10c7f62070671")],
    ),
    (
        "storytold/soundcraft",
        "v0.20.0",
        &[("soundcraft-0.20.0-windows-x64.msi", 14_782_464, "c55c80cc1c9ff959a49ddc69d46a025c76355340ef6e46c65c497a74a4ae0d28")],
    ),
    (
        "storytold/soundcraft",
        "v0.20.1",
        &[("soundcraft-0.20.1-windows-x64.msi", 15_441_920, "dc2d31d05fd6ccfdd2aac8651b1dcabc12032a7eab34665d48af59d40c945dfe")],
    ),
    (
        "storytold/texturecraft",
        "v0.6.0",
        &[("texturecraft-0.6.0-windows-x64.msi", 35_454_976, "9da7b303ac4027c2972aad655b9c89b294bb70c23758962f3a31310c8e8339d0")],
    ),
    (
        "storytold/texturecraft",
        "v0.6.1",
        &[("texturecraft-0.6.1-windows-x64.msi", 35_463_168, "c06fb85f81a1568b02d50bdacea197450a18825f1d113f2d0c88d9cdd1462eed")],
    ),
    (
        "storytold/wordcraft",
        "v0.18.0",
        &[("wordcraft-0.18.0-windows-x64.msi", 95_031_296, "8a0bed4ddd40a96f6d7439a3bc7d9bebefe2507066b96ced67f4ef954174012c")],
    ),
    (
        "storytold/wordcraft",
        "v0.19.1",
        &[("wordcraft-0.19.1-windows-x64.msi", 103_383_040, "526abab4619d19ee432a834673044dc19f6ee2eac8f0f0bec6e9f6bf06cb7661")],
    ),
    (
        "openclaw/openclaw",
        "v2026.12.10",
        &[("OpenClaw-2026.12.10-amd64.AppImage", 545_679_864, "355f6a92b32cfa182ef6e1ffcaa4c8106965a2a99e921cef2c4c32ded08f0009")],
    ),
    (
        "openclaw/openclaw",
        "v2026.11.9",
        &[("OpenClaw-2026.11.9-arm64.dmg", 256_294_306, "b8583ed29e820ff9482839a73744d433c0530ba54019440c7faa6ff733f4f56f")],
    ),
    (
        "openclaw/openclaw",
        "v2026.11.10",
        &[("OpenClaw-2026.11.10-arm64.dmg", 248_813_181, "e4d6ceaae36a9198a1410f985682541dfa719229ec30c9ed1a791f824db12f1a")],
    ),
    (
        "openclaw/openclaw",
        "v2026.11.11",
        &[
            ("OpenClaw-2026.11.11-arm64.dmg", 249_192_004, "7760af3411440d4003a57a155a8596e8fdc2e4e9d0a1aa836b031972ee5c5574"),
            ("OpenClaw-2026.11.11-amd64.AppImage", 498_674_168, "8e01c145da75c3cc0e4a108380a4acbad235ab69b65c0876d58dd677683b2f2e"),
        ],
    ),
    (
        "anomalyco/opencode",
        "v2.5.1",
        &[("opencode-desktop-mac-arm64.dmg", 348_380_860, "a0c5b7981a1b026d828ba0967e16af62df78311c4cb1ce20cd5206ee8972636c")],
    ),
    (
        "anomalyco/opencode",
        "v2.4.1",
        &[
            ("opencode-desktop-mac-arm64.dmg", 345_340_005, "0d69386bec754af9a4d933148a47bc21beea85c1d414295a5b295f2e34640cea"),
            ("opencode-desktop-linux-x86_64.AppImage", 325_645_884, "0b68c8f5a6d1ad992815c026bb90a56e43d9e3db37c7fba5ea3f6094080b9a33"),
        ],
    ),
    (
        "anomalyco/opencode",
        "v2.4.2",
        &[
            ("opencode-desktop-mac-arm64.dmg", 345_253_101, "e7bd4ab50d5c870e5eec5f0d57effee94ae54e0f76ac86502f20ed41ff3e39a7"),
            ("opencode-desktop-linux-x86_64.AppImage", 325_566_590, "b42c238487bdd08ee551d08053e6a5a765bd7bec65f7ca899fec66464bd0fb2b"),
        ],
    ),
    ("ollama/ollama", "v0.40.17", &[("Ollama.dmg", 231_575_873, "cc5eb8fa68f2f15ea6dbc79a705092a1b1e666102c54ed535c91bbbeccab8c78")]),
    ("ollama/ollama", "v0.40.18", &[("Ollama.dmg", 232_758_599, "78880366c6ecc18891bf32eb6dd7d132938aaf55fa8bc9007503701ad6d7d1ed")]),
    ("ollama/ollama", "v0.40.19", &[("Ollama.dmg", 233_223_838, "c938989f515977d56e8b4000573c9643b02aa0e8961f7c76c9c82e6aa7213bbf")]),
    (
        "clash-verge-rev/clash-verge-rev",
        "v2.5.9",
        &[("Clash.Verge_2.5.9_aarch64.dmg", 80_746_554, "3c487df30546bcbee58363edda2df0c22f9900a7c04807fb8c3945a8d77d1436")],
    ),
    (
        "clash-verge-rev/clash-verge-rev",
        "v2.5.10",
        &[("Clash.Verge_2.5.10_aarch64.dmg", 80_769_307, "40d4a7da4543d75f573a5cfcc31543b0b4bf7e02caa122a9ca50654859585839")],
    ),
    ("stablyai/orca", "v1.4.306", &[("orca-macos-arm64.dmg", 266_685_293, "8367f5b215a3c49a09bfccf8e97737365d1a51e0b770bb32ed527e850257957f")]),
    (
        "stablyai/orca",
        "v1.4.279",
        &[
            ("orca-macos-arm64.dmg", 305_433_992, "fc22bd68e1da6c93df0848671dc35ed00aeb9716c28c4834cf47437fa7755bbb"),
            ("orca-linux.AppImage", 287_088_086, "72a0cd5f5cb09c69b0d998ca255dfe35aa4bf7f22145f2d218b92393cb70cd5a"),
        ],
    ),
    (
        "stablyai/orca",
        "v1.4.280",
        &[
            ("orca-macos-arm64.dmg", 306_833_918, "3e2dd7fe4c6dc6db227142b16d8f69bdfb5a66ce86746945b12c7c13ef4f9528"),
            ("orca-linux.AppImage", 285_631_432, "7fa4d975bdd151787bb12537908464f87695ecc3f1c26cf553220ee86d3c06c2"),
        ],
    ),
    (
        "stablyai/orca",
        "v1.4.281",
        &[
            ("orca-macos-arm64.dmg", 310_396_595, "9db5e4fd6520db40f7e8e20e16d9bdadda6acf069086a54caba54cc2175a9ec8"),
            ("orca-linux.AppImage", 287_697_368, "4cf748cb5b360a1f532845ad88fcf54a99045274ae994fc4d914b73a98b9d893"),
        ],
    ),
    (
        "debpalash/VoiceStudio",
        "v0.5.7",
        &[
            ("VoiceStudio-0.5.7-mac-arm64.dmg", 280_523_075, "8db7a16f35af1e4eaca25c389d376acc86b3885f30d1982f5fd6497953f888a0"),
            ("VoiceStudio-0.5.7-linux-x64.AppImage", 267_623_923, "39a3e0aae23f2a95cb2aabf4a1ca4a1b9c17931b19571179ace017981e364700"),
        ],
    ),
    (
        "debpalash/VoiceStudio",
        "v0.5.8",
        &[
            ("VoiceStudio-0.5.8-mac-arm64.dmg", 284_723_682, "378db9d7bf71a69a227b0f442d40acfe957a09d1a8ce17566059b235b8ed209e"),
            ("VoiceStudio-0.5.8-linux-x64.AppImage", 289_429_504, "90bf90e0dd057632c76e5b286a2e068f9fb9cb1e1363ebaa215a17cb2e3d430e"),
        ],
    ),
    (
        "pingdotgg/t3code",
        "v0.1.12",
        &[
            ("T3-Code-0.1.12-arm64.dmg", 237_227_036, "4613582f18d0c8ba60164e5d5d779bcebe4bb6cf7824b75fe94ecfe00a21f9bf"),
            ("T3-Code-x86_64.AppImage", 255_860_306, "66b91551571df6d29b55cb590295edf411cff96c95a8feb3f41c3ca595d722e2"),
        ],
    ),
    (
        "pingdotgg/t3code",
        "v0.1.13",
        &[
            ("T3-Code-0.1.13-arm64.dmg", 237_415_130, "dfdc4e87a7e56ac11fb5c7ec3cf608db854b3e9c4f755acc75b13f266a9478fa"),
            ("T3-Code-x86_64.AppImage", 256_003_692, "dac1bbe9e93c1a5fb0942332befa998597f6a086232a87766ef5d8235a44f56d"),
        ],
    ),
    (
        "Mintplex-Labs/anything-llm",
        "v1.19.0",
        &[("AnythingLLMDesktop-Silicon.dmg", 584_275_091, "0498b5d929aa7776a30f453d2a3a16fe172a9d63e149e67d224d2630c88e7dd5")],
    ),
    (
        "Mintplex-Labs/anything-llm",
        "v1.20.0",
        &[("AnythingLLMDesktop-Silicon.dmg", 604_481_437, "eb5d0702d86ba7452660efcb6482141e8da863e397e802498a3884f21404aade")],
    ),
    (
        "Mintplex-Labs/anything-llm",
        "v1.21.0",
        &[("AnythingLLMDesktop-Silicon.dmg", 548_575_684, "3a39688e6a0f94aba8a3192ba3ec945cf1cc84bd2adba9359feef3681c71cc7c")],
    ),
    (
        "usebruno/bruno",
        "v4.3.0",
        &[
            ("bruno_4.3.0_arm64_mac.dmg", 167_922_780, "bb4c4d8de817a6f529880627606137fd16346ddece547c6a0862e84bd1cc69bf"),
            ("bruno_4.3.0_x64_win.msi", 135_000_064, "551768b18db4232133511d2422c4a407c40f7867dac001368ed8eafb2cee1efa"),
        ],
    ),
    (
        "usebruno/bruno",
        "v4.4.0",
        &[
            ("bruno_4.4.0_arm64_mac.dmg", 183_254_552, "b9e7a4d8a371578116c67c20ae2892e840324d58be5a0407b2623701dd40f2a3"),
            ("bruno_4.4.0_x64_win.msi", 157_818_880, "c3c8e78d42913d811dbcba3c697d1b0d7df112157c1bd7be257819906fb70848"),
        ],
    ),
    (
        "iOfficeAI/AionUi",
        "v2.2.1",
        &[("AionUi-2.2.1-mac-arm64.dmg", 289_988_054, "e2fe252c8bee966099413cdb449cc7694429ab9fb48e1e32df135e41d414b648")],
    ),
    (
        "raspberrypi/rpi-imager",
        "v2.0.11",
        &[("rpi-imager-v2.0.11.dmg", 51_896_529, "7af0c2c3038c69d1bbc565daf4bfb8830bbf8413a1634ac31b89f90700a7add7")],
    ),
    (
        "raspberrypi/rpi-imager",
        "v2.0.12",
        &[("rpi-imager-v2.0.12.dmg", 36_609_779, "15b1a94c712c0032750855653c2bf129dceb401329fbce0a83d7cf05dc58a421")],
    ),
    ("insidegui/WWDC", "7.4.2", &[("WWDC_v7.4.2-1040.dmg", 18_563_919, "023abb817eb971eb514c27c53a0e1fb55913e680e7293742201ed0a69df6faa5")]),
    ("insidegui/WWDC", "7.5", &[("WWDC_v7.5-1044.dmg", 19_325_975, "539aead52153a6decde115ba75f5a60848cbbdbd7bca3472347e5fc9d449d20c")]),
    ("logseq/logseq", "2.0.1", &[("Logseq-darwin-arm64-2.0.1.dmg", 168_847_627, "b76af25384f8aaa0ba322f8b5523aea712d9750d9f3e79cac55dc783796439cd")]),
    ("logseq/logseq", "2.0.3", &[("Logseq-win-x64-2.0.3.zip", 201_292_485, "52448cfb508d8a1fe393437485744c398420cb21631782ec3599afd57936861a")]),
    ("logseq/logseq", "2.0.4", &[("Logseq-win-x64-2.0.4.zip", 201_414_794, "13fc81b1f1f298a9135d67c19ca30431b88e26b88ca8becadb1bceaafcbe39d2")]),
    (
        "logseq/logseq",
        "2.0.2",
        &[
            ("Logseq-darwin-arm64-2.0.2.dmg", 177_591_867, "b9a16b6ddef1659aa3c2301ce37a0336377644bbf1016051e3d19d1a66776314"),
            ("Logseq-linux-x86_64-2.0.2.AppImage", 175_847_888, "1335725626f6cbfbf3b00b7743a60356d2d7dad123cf00bbf974a9beef556870"),
        ],
    ),
    ("superhighfives/pika", "2.0.2", &[("Pika-2.0.2.dmg", 8_509_840, "03d1856ae0ce43659e23b60af74b1ce4c217ea03e24b2c3dbb0c569ed8ba9734")]),
    (
        "tonyantony300/dashbeam",
        "v0.7.3",
        &[("DashBeam_0.7.3_aarch64.dmg", 16_889_010, "3941b4b97ebafc05aefad4b16c905d3bf5da409f23c5e60bf8538535062f797f")],
    ),
    (
        "rizinorg/cutter",
        "v2.4.1",
        &[
            ("Cutter-v2.4.1-macOS-arm64.dmg", 132_421_093, "172d364bb4d3bdbd7cedc12f32721003b3630536a96d1e6c382d9a453f483ea9"),
            ("Cutter-v2.4.1-Windows-x86_64.zip", 142_553_852, "7156882b79870355f25fb273f36a313b71e0e76cd97e5a5765db4d163da39175"),
        ],
    ),
    (
        "rizinorg/cutter",
        "v2.5.0",
        &[
            ("Cutter-v2.5.0-macOS-arm64.dmg", 120_445_928, "ec08477489cb7f769d4121e5084b09131b02b6a801ac7a2d5896a67e87193452"),
            ("Cutter-v2.5.0-Windows-x86_64.zip", 140_530_846, "a04154a03a392dbf5886a629938582f7d23a93636fa0611c3e1c34905b197e69"),
        ],
    ),
    (
        "koharu-rs/koharu",
        "0.119.1",
        &[
            ("Koharu_0.119.1_x64_en-US.msi", 242_593_792, "ceef385d09168e9dc380124ad30b09c5959c62b5d245d376a6092ac69688288c"),
            ("Koharu_0.119.1_aarch64.dmg", 208_985_078, "ab25e1b528297b18210c878696a1672616d885ac664ee8bc63a2e9d1a3a46043"),
        ],
    ),
    (
        "koharu-rs/koharu",
        "0.116.3",
        &[("Koharu_0.116.3_aarch64.dmg", 208_934_305, "d37262d204e869fb25a6089781f5e61b2bf3e5d4c0dea1d1a98e9118e6b610ff")],
    ),
    (
        "koharu-rs/koharu",
        "0.117.0",
        &[("Koharu_0.117.0_aarch64.dmg", 208_938_776, "edcf3c8b98431a6db03835ec9ee9455a5e9cb328e9f86fd5c9a3c5a5683370c1")],
    ),
    (
        "doop-design/doop",
        "desktop-v0.15.1",
        &[("doop_0.15.1_universal.dmg", 272_215_933, "b4d0402f95b7c15dd6d133b501b487ff3697759c7872c81210f08f6967c8db80")],
    ),
    (
        "doop-design/doop",
        "desktop-v0.15.2",
        &[("doop_0.15.2_universal.dmg", 272_268_008, "1c27bb4c85392880c73b392a682b9cc7512ddfa0c25f32b64f3dd15bfe2b122e")],
    ),
    (
        "zhitongblog/solomd",
        "v5.5.6",
        &[
            ("SoloMD_5.5.6_x64_en-US.msi", 15_634_432, "e4f9056168ab1e7c338a96944a7c03441d85f898e31cbc030ad29b9001631849"),
            ("SoloMD_5.5.6_universal.dmg", 33_378_085, "2728ace8e55c3b8d4c303d0f79d12837910bf817909c42f71d6d8b753a81a4ad"),
        ],
    ),
    (
        "zhitongblog/solomd",
        "v5.5.1",
        &[("SoloMD_5.5.1_universal.dmg", 32_759_373, "53c5ca39d0a2f825ad96bf38516d9fed63434e56abcde6d64149e30115607560")],
    ),
    (
        "zhitongblog/solomd",
        "v5.5.2",
        &[("SoloMD_5.5.2_universal.dmg", 33_247_652, "dd4d09921e7ed122dccd54dd02278efb00b07d32cecd283ceb3f1cea0b2eba21")],
    ),
    ("geany/geany", "2.0.0", &[("geany-2.0_osx_arm64.dmg", 28_263_619, "1d383519d5ef7d3a2d17483a816250776158bfc26590aa4914f8634d81f112d7")]),
    ("geany/geany", "2.1.0", &[("geany-2.1_osx_arm64.dmg", 29_839_998, "13d6f0977c784193ffc1bad05e1a8b77f14f2a71f37ab158c788d33cb6203f80")]),
    (
        "enzo1982/freac",
        "v1.1.6",
        &[
            ("freac-1.1.6-macos11.dmg", 30_477_632, "634c86b1290d98f727d7b8a91e75045f381fa320ff814f8e440d83412dee2918"),
            ("freac-1.1.6-windows-x64.zip", 21_421_405, "1b9af77be45efbbefa6f97e7d38e76a46f0eab66e98754b6b49de75d28dcfd2f"),
        ],
    ),
    (
        "enzo1982/freac",
        "v1.1.7",
        &[
            ("freac-1.1.7-macos11.dmg", 30_827_211, "22e29d73bdaf6dcb851a03bfe344028e38457c85b21e7378ffac8625a8ed4f12"),
            ("freac-1.1.7-windows-x64.zip", 22_135_545, "ef45665aae6c1c0eb4c0ecd8ecc6bed24f02f3cddf6cfd72d8e5c9bc858bf110"),
        ],
    ),
    (
        "jitsi/jitsi-meet-electron",
        "v2026.8.0",
        &[("jitsi-meet.dmg", 219_563_606, "9480833adebc35c0974e75bd2c45b07c154eca7816d83295403219f682bf3452")],
    ),
    (
        "jitsi/jitsi-meet-electron",
        "v2026.10.0",
        &[("jitsi-meet.dmg", 227_227_387, "6e45229b85b82ec5461636f5720e1283bda094d1677cb5b753e1c024eba62d4f")],
    ),
    ("superhighfives/pika", "2.0.3", &[("Pika-2.0.3.dmg", 8_613_124, "0c089146dd1c89a47dbb66dcca023b8af2427bf38ccd4f40c907214c037f8b3f")]),
    (
        "Sigil-Ebook/Sigil",
        "2.8.1",
        &[("Sigil.app-2.8.1-Mac-arm64.txz", 129_467_312, "285addb9abee1d69c913d6a6b504240946b5274fd2193942ed59697536279afe")],
    ),
    (
        "Sigil-Ebook/Sigil",
        "2.8.6",
        &[("Sigil.app-2.8.6-Mac-arm64.txz", 132_137_600, "3be3be094745dfec892a02ac2f8d90934d4da2dc595ec1a95a8525f9ad27efd6")],
    ),
    (
        "peazip/PeaZip",
        "11.4.0",
        &[("peazip_portable-11.4.0.WIN64.zip", 16_490_140, "892426473d70e88738c869b336dd06534f84b7eeec3374494514e7ee32b3b833")],
    ),
    (
        "peazip/PeaZip",
        "11.5.0",
        &[("peazip_portable-11.5.0.WIN64.zip", 16_808_637, "b9e438e3c1b252a57407fce4abc08d3b398b25c4ad8825fd09867ba9967d5c20")],
    ),
    (
        "Orama-Interactive/Pixelorama",
        "v1.2.3",
        &[("Pixelorama-Windows-64bit.zip", 40_853_820, "942e38288b818ef44e0c834691a00a521f811739af523a2cfdc09aae58753646")],
    ),
    (
        "Orama-Interactive/Pixelorama",
        "v1.2.4",
        &[("Pixelorama-Windows-64bit.zip", 41_983_957, "8ce63c264338b88fd36527f8edb3b7f6bba614d92451efc406ef7ce45b41da85")],
    ),
    (
        "ruffle-rs/ruffle",
        "v0.7.1",
        &[("ruffle-0.7.1-macos-universal.tar.gz", 33_270_538, "7a86a09b0ca1d5756abcbb093108265019d77edad79e91c98689126c940bea4e")],
    ),
    (
        "ruffle-rs/ruffle",
        "v0.8.0",
        &[("ruffle-0.8.0-macos-universal.tar.gz", 33_797_959, "da1527c22e2869274be8af07b7fe04fb8fb2a13a810dfc311722f8b328039e0c")],
    ),
    (
        "iOfficeAI/AionUi",
        "v2.2.2",
        &[("AionUi-2.2.2-mac-arm64.dmg", 290_125_639, "813dae4972fdc6352567ed201702e79ad67b0332e400a281fcd4a46e36b3b253")],
    ),
    (
        "scummvm/scummvm",
        "v2026.3.0",
        &[("scummvm-2026.3.0-macosx.dmg", 163_659_840, "d483f41a67d389a3bf50832b9a1a054fbeded56fc148216e4f84a06d330d2172")],
    ),
    (
        "scummvm/scummvm",
        "v2026.4.0",
        &[("scummvm-2026.4.0-macosx.dmg", 169_280_944, "5614527fa57ffce14773c69923b96eeb7b1b135bcd96bfe74640ca341cad4598")],
    ),
    ("upscayl/upscayl", "v2.11.5", &[("upscayl-2.11.5-mac.dmg", 351_772_230, "abf7b625641560cfa180dd1b2b0864138559d29f2a3d0f9951e5034496ce8dac")]),
    ("upscayl/upscayl", "v2.15.0", &[("upscayl-2.15.0-mac.dmg", 385_264_901, "0e53c9ee8c1800cb3e2ce0f574e4e1a35a51945e19ff2b93f33928bbd7fd4c5a")]),
    ("janhq/jan", "v0.8.8", &[("Jan_0.8.8_universal.dmg", 115_908_917, "7467b2c06ab1d2e0812b36ca73aebcbe8377c2d89207edaba266a2a0e39f404b")]),
    ("wulkano/Kap", "v3.5.5", &[("Kap-3.5.5-arm64.dmg", 124_649_861, "b9a36a9fb882eee232a89077c9bbd2776517f5f858b714c14ca745b564e60420")]),
    ("wulkano/Kap", "v3.6.0", &[("Kap-3.6.0-arm64.dmg", 124_651_995, "0f4b69d5fd4ec59da7b6e153722314c93dc263db2b81c0d0191e256360473ce3")]),
    (
        "simplex-chat/simplex-chat",
        "v7.1.3",
        &[("simplex-desktop-macos-aarch64.dmg", 281_471_349, "9642c6fc18ba0ea07b83afab92f77a76fb069fd85695313ce3c35496fa0d0644")],
    ),
    (
        "simplex-chat/simplex-chat",
        "v7.1.4",
        &[
            ("simplex-desktop-macos-aarch64.dmg", 281_579_270, "d6aae0906b8adf9c18299cb795d7bd5ef79dd007d40ace37912cfb61d3617f7e"),
            ("simplex-desktop-windows-x86_64.msi", 265_969_664, "3979dda4c44f67e7bfcb5c8fd2378537b72af6e7e3c73118344935a2e5c31b0b"),
        ],
    ),
    ("mudler/LocalAI", "v5.0.0", &[("LocalAI.dmg", 120_721_974, "f7df5384af6523406ff303153d4c8058215356547ce7721de724ef4664298c62")]),
    (
        "mudler/LocalAI",
        "v5.0.1",
        &[
            ("LocalAI.dmg", 120_740_780, "bb6099e29a45fe3d9dd6c74403f8020d9fb7cd03cc1d54145d4d82e6985f8c85"),
            ("LocalAI-Launcher-x86_64.AppImage", 137_495_923, "5c6f906900ccf6e646891480447aa6273f39739259e57da07ec4aed51401af8c"),
        ],
    ),
    (
        "mudler/LocalAI",
        "v5.1.0",
        &[
            ("LocalAI.dmg", 120_789_395, "5d80bf4a9920702de714bf127c32059b4191d67e1f5060d2e044bdaf0214f6d0"),
            ("LocalAI-Launcher-x86_64.AppImage", 137_541_102, "e27af109575d6aa1333a043cc9e95b160268c6fc747d7f1de4cc5e3bc29f112e"),
        ],
    ),
    (
        "HKUDS/DeepTutor",
        "v1.7.6",
        &[("Open-DeepTutor-MacOS-Apple-Silicon-v1.7.6.dmg", 524_326_037, "6f6068be43ed72782df15bdea82c6d2ece876652c0bbce79c6041d15afa5ec51")],
    ),
    (
        "HKUDS/DeepTutor",
        "v1.7.3",
        &[("Open-DeepTutor-MacOS-Apple-Silicon-v1.7.3.dmg", 504_015_269, "cc48aa2dd80a78856233cfbf23d8934f2aebea9d1e69012a13923d59c5030699")],
    ),
    (
        "HKUDS/DeepTutor",
        "v1.7.4",
        &[("Open-DeepTutor-MacOS-Apple-Silicon-v1.7.4.dmg", 505_892_868, "afe5bb50e9b29af77dbf1a03ab1e04e4db6112dcacb61d11ef7f822b9321dd79")],
    ),
    (
        "different-ai/openwork",
        "v0.18.79",
        &[("openwork-mac-arm64-0.18.79.dmg", 388_695_493, "42f59d8400eff0931ad2a3e1a837b5cfcd65da8592b1190d7fb4253b0621e188")],
    ),
    (
        "different-ai/openwork",
        "v0.18.72",
        &[
            ("openwork-mac-arm64-0.18.72.dmg", 382_734_040, "13f1b2e4597df2d7938848629bbe9325a5c9ce6bc9399d4144048fa942e15af5"),
            ("openwork-linux-x86_64-0.18.72.AppImage", 389_084_380, "77185d1b68a5bddf7b6209723e5d65a7a75eda3892154a49aa63932c2a0e9e14"),
        ],
    ),
    (
        "different-ai/openwork",
        "v0.18.73",
        &[
            ("openwork-mac-arm64-0.18.73.dmg", 383_492_503, "6462fbe564667f37eeeabb7a7d5fc49c03d54f862364efc7f1dffa6473c5ec7b"),
            ("openwork-linux-x86_64-0.18.73.AppImage", 389_795_831, "90ab90d5c20d8b31389f3777001455316e21d91ca4ab0a7a89d46ecf2e833692"),
        ],
    ),
    (
        "FreeCAD/FreeCAD",
        "1.1.3",
        &[("FreeCAD_1.1.3-macOS-arm64-py311.dmg", 649_856_006, "f5c0ece7cd7c932466d6effadc0fc6e179b0538a9d9a6a77a6769eae3af2667c")],
    ),
    (
        "FreeCAD/FreeCAD",
        "1.1.4",
        &[("FreeCAD_1.1.4-macOS-arm64-py311.dmg", 649_760_538, "071343b4abb70492b75c973f41eaf1d2528f9b9c7ea018d22a4f46ae14d27ac0")],
    ),
    (
        "milind-soni/OpenMausBot",
        "v0.1.204",
        &[
            ("OpenMausBot-0.1.204-x86_64.AppImage", 341_462_209, "52fd0a8cbcf036102e5668cdd5aff649cf16aeafea0710c0d1745358c9422e62"),
            ("OpenMausBot-0.1.204-arm64.dmg", 335_569_847, "6632c03cac3ed6a03fb297f477f346365fbcfb772830d2656b7bfe3d9391146d"),
        ],
    ),
    (
        "milind-soni/OpenMausBot",
        "v0.1.182",
        &[("OpenMausBot-0.1.182-arm64.dmg", 329_009_773, "6bd04ed658c9e56d840106947ba5dea4af60f538ec60a9661f236c52ffce46cd")],
    ),
    (
        "milind-soni/OpenMausBot",
        "v0.1.184",
        &[("OpenMausBot-0.1.184-arm64.dmg", 329_203_649, "6382b1cb17860aae80fd71a2da1643ecff13266dad406d1aecbf61e950271a44")],
    ),
    (
        "milind-soni/OpenMausBot",
        "v0.1.186",
        &[
            ("OpenMausBot-0.1.186-arm64.dmg", 329_025_867, "e6cdee8a2116bc768e098503994e8f1bdd7ab2e1fe604c1ce8f7adfd0cf548a3"),
            ("OpenMausBot-0.1.186-x86_64.AppImage", 332_858_372, "7000e6cbec895cdea34d62b0f327f7a2b9c44d33b109fe688b4079d99852eaee"),
        ],
    ),
    ("huxingyi/dust3d", "1.1.5", &[("dust3d-1.1.5.AppImage", 36_648_128, "8575ac93f7403717cf92893471b8ea8525a1321c57cf0f5edaf134e6ff3e5844")]),
    ("huxingyi/dust3d", "1.1.6", &[("dust3d-1.1.6.AppImage", 36_680_896, "efbc1fafe9aa6cbc2679494e45a43bae6df50c7feec58e4a850e94189904fc5a")]),
    (
        "RawTherapee/RawTherapee",
        "5.12",
        &[("RawTherapee_5.12_release.AppImage", 129_234_112, "95d0db7b9c6af85209af66b10b31ac47270e39d937763ac919f826586ea49f08")],
    ),
    (
        "RawTherapee/RawTherapee",
        "5.13",
        &[("RawTherapee_5.13_x86_64_release.AppImage", 130_180_288, "746a3509a234804c3a5f66649006ac29ac67f193a8559d2297357949a890b097")],
    ),
    (
        "anefzaoui/misterdownloadmanager",
        "v0.5.0",
        &[("MisterDownloadManager-0.5.0-linux-x86_64.AppImage", 20_625_912, "d2c7c568240a938f1010610b49b5fe591a7f37db7070a593735e11ba125a3878")],
    ),
    (
        "anefzaoui/misterdownloadmanager",
        "v0.5.2",
        &[("MisterDownloadManager-0.5.2-linux-x86_64.AppImage", 20_777_464, "70bcad9677b754dfffd118cea1e9f0bcb4b7f28f8f70bd3128fbc1b3ad6a74f4")],
    ),
    (
        "OpenTTD/OpenTTD",
        "15.2",
        &[("openttd-15.2-macos-universal.dmg", 14_464_742, "fbc8048714aae1199a9e444a469a0a75f7b5dcb5c43aaedfc91df12859cabe2a")],
    ),
    (
        "OpenTTD/OpenTTD",
        "15.3",
        &[("openttd-15.3-macos-universal.dmg", 14_459_846, "7ca8c0dddd7dc4f26d66a5170af4bf094ed36440cf5641db564356c807308614")],
    ),
    ("rxhanson/Rectangle", "v2.0.4", &[("Rectangle2.0.4.dmg", 4_960_820, "9f820a2e56bd2c27cdda4fb4556de3cbcfcbac052d9eeb2179d49e2dae277abc")]),
    ("rxhanson/Rectangle", "v2.0.5", &[("Rectangle2.0.5.dmg", 4_940_143, "4dec773a2f550d64147d88e07d987ce8119bdff045f1c6993a9a5eeb9f68496c")]),
    ("CodeEditApp/CodeEdit", "v0.3.5", &[("CodeEdit.dmg", 35_095_199, "bd143db6a4d3e85b6e9cd0126dbfa8e3186f57904e893d144acc3cf2b3c065f2")]),
    ("CodeEditApp/CodeEdit", "v0.3.6", &[("CodeEdit.dmg", 35_962_501, "fa5478f80d591c15f08f5e7a93662b5baf33012718768bf0ae800b44ac4eeac9")]),
    ("p0deje/Maccy", "2.7.1", &[("Maccy.app.zip", 4_709_233, "f388aee34de09a0c7531631303785d9938bef9a92130e21ce1049c8f56aad077")]),
    ("p0deje/Maccy", "2.8.0", &[("Maccy.app.zip", 5_288_775, "e684e1ce0c60d7cffd3a2b182dc37bd7e88c29967a64a431a2c71be65b1d27e0")]),
    ("lwouis/alt-tab-macos", "v11.10.1", &[("AltTab-11.10.1.zip", 4_831_056, "aa353197537ccfd378dd4a7ff43030561ce7c62267dd0b31b385691b0e7f594c")]),
    ("lwouis/alt-tab-macos", "v11.10.2", &[("AltTab-11.10.2.zip", 4_885_500, "5a2a821a83be1092df0f63d2403359ef2f7d52ad39cec36d930e4c7554cc045b")]),
    ("ianyh/Amethyst", "v0.25.0", &[("Amethyst.zip", 7_480_074, "cbdcab38c14e5b1cb359537faf0f274b7d77aeb2d3cfef1982866e2084880437")]),
    ("ianyh/Amethyst", "v0.25.1", &[("Amethyst.zip", 7_597_173, "ab1a290a40bb4d31bf589f74246683660789a2c988110aadc6d7e2c24a7f7835")]),
    ("ejbills/DockDoor", "1.42.4", &[("DockDoor.dmg", 22_828_534, "3c48963f50e6aa854a9e6d5faf12ba38c2e082e4c6ab13a1438f76df0a7eec69")]),
    ("ejbills/DockDoor", "1.42.5", &[("DockDoor.dmg", 22_832_758, "dced8f338319ab22e49101b00d44cbac79c33ab96c16abc2414abcf1c0825021")]),
    ("macvim-dev/macvim", "release-183", &[("MacVim.dmg", 25_939_870, "c27fb8948328074dcb81f45b7d88ff4e123a86c06eaf3d5b330369bc39ffab69")]),
    ("macvim-dev/macvim", "release-184", &[("MacVim.dmg", 26_360_181, "9e980b758b3855deb8dca78b05335c85bfd3592a79d5d52ce104b3f20ed4f6e8")]),
    (
        "consolelabs/hidden",
        "v1.13.3",
        &[("Hidden-Bar-v1.13.3-macos.zip", 2_727_233, "e6168b27091fd002b4d7d47db02e40a02eb07431e4ed8037c260393434d0a73f")],
    ),
    (
        "consolelabs/hidden",
        "v1.13.4",
        &[("Hidden-Bar-v1.13.4-macos.zip", 2_757_264, "3aeacbeacdcc52b6095da6084d1c7f7c4df2e0c6d09421ff3ebbc0b4717c7d09")],
    ),
    (
        "jellyfin/jellyfin-desktop",
        "v1.11.1",
        &[("JellyfinMediaPlayer-1.11.1-AppleSilicon.dmg", 182_503_420, "6d5478a7eb457c0c842e3b4265f254d9504fe8e4c8bc5e49e59bf8c68d3cdfcd")],
    ),
    (
        "jellyfin/jellyfin-desktop",
        "v1.12.0",
        &[("JellyfinMediaPlayer-1.12.0-AppleSilicon.dmg", 186_166_526, "272412af869f5278b93c16cda2657de3cda50e595a68a1c062b8dff5e40980bc")],
    ),
    ("sveinbjornt/Sloth", "3.5", &[("sloth-3.5.zip", 1_348_310, "ef5e0e064ac5ce85d9ada7bb3ad22dace2bd4981a4920a7470f9d2673b8cdcb5")]),
    ("sveinbjornt/Sloth", "3.6", &[("sloth-3.6.zip", 1_343_658, "d3997c364c0b5f58e8676d336b78943cfcbc54e6c78cab348bd1580c29332da6")]),
    ("swiftbar/SwiftBar", "v2.1.0", &[("SwiftBar.v2.1.0.b594.zip", 2_989_039, "54b425256f449dd90f8d167993cc65c3673bcd44d206e1aaf641a09fb58bc0da")]),
    ("swiftbar/SwiftBar", "v2.1.1", &[("SwiftBar.v2.1.1.b597.zip", 2_991_349, "fcdec490782d6587046304044951c63de49ac422fc63892a6fab2dd7bc70c0cd")]),
    ("linearmouse/linearmouse", "v0.12.0", &[("LinearMouse.dmg", 5_001_442, "aff50f3c818ced5a4e22a6174c872e3223797d43263fe647d7f955f9be0fcf3c")]),
    ("linearmouse/linearmouse", "v0.13.0", &[("LinearMouse.dmg", 6_184_959, "609276d5db79874034c9469a4eb56ccde6ed6fd01c52404f41fd4b493042789b")]),
    ("mrkai77/Loop", "1.4.1", &[("Loop.zip", 33_816_818, "ed617a58b1c204257fd76eff1fd405db8305a9c2159396a052613a86544ef6e8")]),
    ("mrkai77/Loop", "1.4.2", &[("Loop.zip", 24_046_630, "514e97faab3843cdfb8b1859b91333704639a1a2ce580e4f684d75efe007d386")]),
    (
        "dyad-sh/dyad",
        "v1.23.0",
        &[
            ("dyad-darwin-arm64-1.23.0.zip", 130_606_146, "50667b4acc859d936222703bddfc51b4729a311ea281ab95f274b216b6a2fe15"),
            ("dyad_1.23.0_x86_64.AppImage", 144_538_104, "9dbea7aa51943a9ad6e9073053b260eb98b107bf02f8ad561e0ed386fe908f0a"),
        ],
    ),
    (
        "dyad-sh/dyad",
        "v1.24.0",
        &[
            ("dyad-darwin-arm64-1.24.0.zip", 130_496_464, "edd4dd227fd00d33350f5a25b8c1ca7ff7d67c2b44f637d03e8eef1e8785dbcb"),
            ("dyad_1.24.0_x86_64.AppImage", 144_435_704, "541e17691fe0bd342ac4ecf099b1d10fd0c7c9b7ebf0f26fc951882401e4c2f2"),
        ],
    ),
    (
        "GyulyVGC/sniffnet",
        "v1.5.1",
        &[("Sniffnet_LinuxAppImage_amd64.AppImage", 21_002_744, "04f209d5e45157c57a6fdf34acf82359df88be36046af247fa55693beda7722f")],
    ),
    (
        "GyulyVGC/sniffnet",
        "v1.6.0",
        &[("Sniffnet_LinuxAppImage_amd64.AppImage", 18_721_272, "0d03ede587bd60f8d1aa84b007476aa8c88e63dd65c9e437fd70ab6ebc494d65")],
    ),
    ("johnste/finicky", "v4.2.1", &[("Finicky.dmg", 28_569_559, "4b6008735a2885d0ae6135ba0eaefa3e0fc4e8d84d0b6166bd79cc732e6091cc")]),
    ("johnste/finicky", "v4.2.2", &[("Finicky.dmg", 28_569_676, "5f0020782c9075d27411d6083d7be8663891e3146c86eafad118c44acc12208f")]),
    ("Hammerspoon/hammerspoon", "1.1.0", &[("Hammerspoon-1.1.0.zip", 9_879_298, "39ef907b7984f6cd38778d5bee3772abac8be6b48aa46a1ff5d7adccd41e73b5")]),
    ("Hammerspoon/hammerspoon", "1.1.1", &[("Hammerspoon-1.1.1.zip", 9_704_557, "11bb1c90faf5427f37c7bd4fe7eab9774ae43e1d5cb020c5b3088dac32849efa")]),
    ("jordanbaird/Ice", "0.11.11", &[("Ice.zip", 3_478_127, "21ea5ffa614def29bb699bb7c6725526840d0d999216fb75e504c6757b6f49cb")]),
    ("jordanbaird/Ice", "0.11.12", &[("Ice.zip", 3_497_507, "d770e81597566dd2d2363feb350f808c7a92e363df95c51e48140eb30e452cc9")]),
    (
        "insidegui/VirtualBuddy",
        "2.2",
        &[("VirtualBuddy_v2.2-428.dmg", 22_042_242, "7e672ebca6aec1e7de3adecb6cbbdf978f68dabe5406e48f22187f5dedc98339")],
    ),
    (
        "insidegui/VirtualBuddy",
        "2.2.1",
        &[("VirtualBuddy_v2.2.1-430.dmg", 22_041_237, "16fac6dddbb012548911c0a6807a882e8df5b5b4897a218923b108aaa333fc63")],
    ),
    (
        "blender/blender",
        "5.2.5",
        &[("blender-5.2.5-macos-arm64.dmg", 346_321_744, "3703b832f5cb04c404a96bcb3da192b20e26a78d619abc46a6ac4578e76fbdf4")],
    ),
    (
        "blender/blender",
        "5.3.0",
        &[("blender-5.3.0-macos-arm64.dmg", 359_893_873, "2d802b54766741e612cead50b03ebbc8eb64dadc71eda932573d256b8a784720")],
    ),
    ("GNOME/gimp", "3.2.6", &[("gimp-3.2.6-arm64.dmg", 185_680_887, "854573aec2be6a185aa021109c3c0ca94f210379204b704231bdd191b4060294")]),
    ("GNOME/gimp", "3.2.8", &[("gimp-3.2.8-arm64.dmg", 185_827_254, "06404a375106b7613ba3a14c7d8d9a7cbe18b9b9e2b2050bb72f3162cbcfc395")]),
    ("videolan/vlc", "3.0.23", &[("vlc-3.0.23-arm64.dmg", 51_273_389, "fc6fac08d87f538517d44aca0c5e7a244b67c8c4cb589bf478363a7315fd5e0d")]),
    ("videolan/vlc", "3.0.24", &[("vlc-3.0.24-arm64.dmg", 56_960_605, "64a89d93cdd30b0e97131743e246373db82d6826ea882d265d46d74b136da2b7")]),
    ("inkscape/inkscape", "1.4.3", &[("Inkscape-1.4.3_arm64.dmg", 156_533_257, "f4aa9c9b2e06db432c6f81a494ad9aa59b87cb7d9539cd7e6f6000002cb9edff")]),
    ("inkscape/inkscape", "1.4.4", &[("Inkscape-1.4.4_arm64.dmg", 156_920_591, "eacca94ab01e59467cdd5452a2867c3734450f9a4cfb3346956cc9b07f34f3f1")]),
    ("KDE/kdenlive", "26.08.2", &[("kdenlive-26.08.2-arm64.dmg", 144_286_250, "ffcbff6d6e6651fe7a7cd2b00cb7304c8ef049da8287c389dbda146d5e8928ac")]),
    ("KDE/kdenlive", "26.08.3", &[("kdenlive-26.08.3-arm64.dmg", 141_459_245, "22b385f1e2e5bf45c5bb6954bd58a97db34cead219a9a9ae6faa499f0096d71e")]),
    ("KDE/krita", "5.3.4.1", &[("krita-5.3.4.1-signed.dmg", 392_023_759, "531e261da1fd8d5c468cfcd4eebd16e9edf6ab320e89406d2875f2e43c1148de")]),
    ("KDE/krita", "5.3.5", &[("krita-5.3.5-signed.dmg", 392_026_525, "273f61d6b6a0bfacb21084336cc6522b66c1d74b9f92a59e641b69cd66988175")]),
    (
        "Ranchero-Software/NetNewsWire",
        "mac-7.3",
        &[("NetNewsWire7.3.zip", 10_478_881, "9031210d1b7772f6171c6acfbe87f46e522804f48e9c3b9a598e77b2de508bc1")],
    ),
    (
        "Ranchero-Software/NetNewsWire",
        "mac-7.3.1",
        &[("NetNewsWire7.3.1.zip", 10_473_901, "280ffd15e2df86a39146410d362f2bafca2c559f33cab78cd538669e96245ab9")],
    ),
    (
        "SunshineStream/Sunshine",
        "v2026.906.222525",
        &[("Sunshine-macOS-arm64.dmg", 40_287_527, "b630d35a184d8eaff39c5104f3c6a0c40e91ddc447ccf7a0c5b24706465fab6a")],
    ),
    (
        "SunshineStream/Sunshine",
        "v2026.914.233613",
        &[("Sunshine-macOS-arm64.dmg", 40_375_035, "795f03a389c5726f9a7b15f501dc1ddf204b442cae565859ac83aae027a9e07c")],
    ),
    (
        "ThinkInAIXYZ/deepchat",
        "v1.1.3",
        &[("DeepChat-1.1.3-mac-arm64.dmg", 425_447_652, "1a65b868af90992b5af0268115253c25bbee0dc689607a229db9648db686056f")],
    ),
    (
        "ThinkInAIXYZ/deepchat",
        "v1.1.4",
        &[("DeepChat-1.1.4-mac-arm64.dmg", 421_016_003, "e63b0d18e7cf0a26e9d80084cc2e3b50df1aa87d82cff3494e28e001ad766055")],
    ),
    (
        "SubtitleEdit/subtitleedit",
        "v5.3.0",
        &[("SubtitleEdit-macOS-ARM64.dmg", 135_167_783, "8cf1535b1984f10557076324245f716d6abd858f71c59ef2ca2f474079fc404b")],
    ),
    (
        "SubtitleEdit/subtitleedit",
        "v5.4.0",
        &[("SubtitleEdit-macOS-ARM64.dmg", 138_297_144, "23ff6eb5afd79c4448cced84979b3c428bbab6f2de0de9c01a5f3370f91042e6")],
    ),
    (
        "moonlight-stream/moonlight-qt",
        "v6.1.0",
        &[
            ("Moonlight-6.1.0.dmg", 59_806_624, "d494740eead8ad4e620cdc8feedb56083bc29cabbbeef34cb82585fd87725fa2"),
            ("MoonlightPortable-x64-6.1.0.zip", 29_502_440, "95f4d0853a31c7fced4b6d233ddf55ee41720963f2e2620a9cb49a21d112aed1"),
        ],
    ),
    (
        "moonlight-stream/moonlight-qt",
        "v6.2.0",
        &[
            ("Moonlight-6.2.0.dmg", 78_299_984, "43617e5210d53968fcfb4a46526d1625a9056c6fe97e731673c31193dae776fc"),
            ("MoonlightPortable-x64-6.2.0.zip", 37_242_232, "6f91d268b41ed5ca8066d9d7578dc403b8db190991ff48f00b1700465f8f7ebf"),
        ],
    ),
    (
        "open-pencil/open-pencil",
        "v0.16.0",
        &[
            ("OpenPencil_0.16.0_amd64.AppImage", 96_438_776, "a7d893ac35367c8ea000b00890136ce5861a13bf2574b44760f77849cfdf77a2"),
            ("OpenPencil_0.16.0_aarch64.dmg", 16_213_804, "000976fa54233d324f38842203d87976331733f5de68480c66d7fbcf0a877d09"),
            ("OpenPencil_0.16.0_x64_en-US.msi", 16_080_896, "ae728c37173bec562affd433b797621094cbbdcc4bb0335f9a727e6863801162"),
        ],
    ),
    (
        "open-pencil/open-pencil",
        "v0.17.0",
        &[
            ("OpenPencil_0.17.0_amd64.AppImage", 99_834_360, "43da3dbd7a223a103692dd2d9193a86f8ddcb3db7577bd373949aae8455e94fc"),
            ("OpenPencil_0.17.0_aarch64.dmg", 19_490_106, "72c1332fe713ed97b52cc5f45811f55dc350ec4bd02dbdd8e8db4d54196018ba"),
            ("OpenPencil_0.17.0_x64_en-US.msi", 19_308_544, "e465f835cedff4c91e6b3a95ec017c7e1d9280703a2f96e0f6c39f46083a3ce2"),
        ],
    ),
    (
        "OpenWhispr/openwhispr",
        "v1.12.1",
        &[
            ("OpenWhispr-1.12.1-arm64.dmg", 362_841_873, "e2484ac2823707732d011fb0a5eee1c592bb1d455b744283676846024c4d2c13"),
            ("OpenWhispr-1.12.1-linux-x86_64.AppImage", 562_510_821, "718808eb5114511dcf71118917008ee64648c3266dacf301a7e6f4e66a87138e"),
        ],
    ),
    (
        "OpenWhispr/openwhispr",
        "v1.12.2",
        &[
            ("OpenWhispr-1.12.2-arm64.dmg", 362_952_454, "324f3b071dc21325701a6b25f0672b29c5829f191e850d2eb09516d8bb1179ea"),
            ("OpenWhispr-1.12.2-linux-x86_64.AppImage", 562_555_582, "9be930e031d09cec4f9d5d418235299f34e22b17172d40a7d1c251191bb991a8"),
        ],
    ),
    (
        "Ultimaker/Cura",
        "5.13.0",
        &[("UltiMaker-Cura-5.13.0-linux-X64.AppImage", 334_154_232, "100f068127b2598167f00ba4db0e0699ded45adf97bbab2d22ff171a1e1ecc40")],
    ),
    (
        "Ultimaker/Cura",
        "5.14.0",
        &[("UltiMaker-Cura-5.14.0-linux-X64.AppImage", 370_960_888, "988a2a67cce7ee7b9b9a843aad65ec4754d2ceb0a72e70eeaf884b995b75990f")],
    ),
    ("getpaseo/paseo", "v0.21.1", &[("Paseo-0.21.1-arm64.dmg", 204_650_318, "f170fb144c80a68b4d8a31dffb385be83413ffb52e2752580050a131b14230b3")]),
    ("getpaseo/paseo", "v0.17.6", &[("Paseo-0.17.6-arm64.dmg", 190_151_170, "3807556e33e6680a982138c534033b1e2101a6fc5a1c84ceb53d3614be6dfce5")]),
    (
        "getpaseo/paseo",
        "v0.18.0",
        &[
            ("Paseo-0.18.0-arm64.dmg", 190_247_198, "2fa0fe84825e3e4df60d6d8625adcd23995868f85a378206fe0e4cf8a69c1f91"),
            ("Paseo-x86_64.AppImage", 171_962_101, "3498024f3a3a7c55c7421a5dd6d85824745e638ddfb612c1909ec1058b03c24e"),
        ],
    ),
    ("getpaseo/paseo", "v0.18.1", &[("Paseo-x86_64.AppImage", 171_958_150, "a17d26d6930da647c0eacad3ebcae779bfc4bb47a824236ff790a60c199d85b6")]),
    (
        "siyuan-note/siyuan",
        "v3.9.0",
        &[("siyuan-3.9.0-mac-arm64.dmg", 293_205_322, "a3cb855432725b1cbec8a7fe74bb9c61b11fcffc62933f7f59a03154cea62817")],
    ),
    (
        "siyuan-note/siyuan",
        "v3.8.11",
        &[("siyuan-3.8.11-mac-arm64.dmg", 285_951_329, "30c3be91cac9e2b4644766f20b788725922097f18524f861cff065311b9ba4c0")],
    ),
    (
        "siyuan-note/siyuan",
        "v3.8.12",
        &[("siyuan-3.8.12-mac-arm64.dmg", 288_887_820, "ad8f00c1df985d3079c6e8425c34b6eb3fff7a41f5c36fc900bc429586ea90af")],
    ),
    ("yetone/magpie", "v0.1.4969", &[("magpie-darwin-arm64.dmg", 49_832_017, "cb894a95cc7ad5ff4e2af32b8af1964c1c3e1e3ea83a3ba5ba8fb6fae52856a0")]),
    ("yetone/magpie", "v0.1.4971", &[("magpie-darwin-arm64.dmg", 49_832_333, "bdab8e88f4e3c6b288b1144483b1fb3f633ff3f6cf39b6e8e028061fe9573c8c")]),
    ("yetone/magpie", "v0.1.5061", &[("magpie-darwin-arm64.dmg", 47_731_283, "cd8780f651dc50ad7a35517a747eeafe3263e7aa969fca7732a30c821b36e75a")]),
    (
        "TriliumNext/Trilium",
        "v0.106.1",
        &[("TriliumNotes-v0.106.1-macos-arm64.dmg", 197_580_559, "8d25e356d690152a2288d0317712cb198e270b1dca5b66df70496593f951f9a3")],
    ),
    (
        "TriliumNext/Trilium",
        "v0.107.0",
        &[("TriliumNotes-v0.107.0-macos-arm64.dmg", 196_222_346, "e3bda6547213396bd497bd680f33b0d0b12ed9dff410a10b3998cdaf72d9a231")],
    ),
    (
        "kando-menu/kando",
        "v3.0.0",
        &[
            ("Kando-3.0.0-arm64.dmg", 154_824_121, "4b6542e0e6191b742603f3577c599f137b127520b465289c522b23d1d31f71c0"),
            ("Kando-win32-x64-3.0.0.zip", 188_043_026, "8f97689ce88fb79499a23d0c39689149c4d6f68dc30dcbf736e3608b8432b6e2"),
        ],
    ),
    (
        "kando-menu/kando",
        "v3.0.1",
        &[
            ("Kando-3.0.1-arm64.dmg", 154_825_532, "da33fde36a63766e1d646c5ebfaaf62865dcb764b835c0c38873d18c45d642c2"),
            ("Kando-win32-x64-3.0.1.zip", 188_045_333, "395b46c1a06453df754041197e8fd03a8fe926d9fcfad85dcaf0b738571bea23"),
        ],
    ),
    (
        "webadderallorg/Recordly",
        "v1.3.3",
        &[
            ("Recordly-arm64.dmg", 219_898_815, "7fa8f4116e870d40fd78bb36d2ad20af364c945023b7b5ec3e72b568b6bbdee5"),
            ("Recordly-linux-x64.AppImage", 237_379_502, "45828b49bfddf6e2f746cd4a7d1f2e118195f1a45af7c0d922c2ac6bbf598f7a"),
        ],
    ),
    (
        "webadderallorg/Recordly",
        "v1.4.0",
        &[
            ("Recordly-arm64.dmg", 187_987_169, "520ee1d5570f2342e126306eda84b95e442c844b6f0e84c6e81c208445be8cc4"),
            ("Recordly-linux-x64.AppImage", 204_317_716, "37b16c416ee9970e0117a9839abe0b7e024f3f02db767f1a6122528b84704a41"),
        ],
    ),
    (
        "VSCodium/vscodium",
        "1.143.17183",
        &[
            ("VSCodium.arm64.1.143.17183.dmg", 206_695_167, "b6cb6359484dfdbc1989528ab4e7429c68bf555f3853173801e9293ce282e902"),
            ("VSCodium-x64-1.143.17183.msi", 186_109_952, "a42577b0b818663f7d525e05bbebe667c47766939a24cc1f935bafbcd4661ac6"),
        ],
    ),
    (
        "VSCodium/vscodium",
        "1.143.17232",
        &[
            ("VSCodium.arm64.1.143.17232.dmg", 206_610_884, "da2d91385ae73594b13208bc9df20cf4d905a94f84796a33bb3e09162481e475"),
            ("VSCodium-x64-1.143.17232.msi", 186_118_144, "ba4f95e173f82f09a39b96783f6006cde8b957ef631b73965fce716ae1ae0238"),
        ],
    ),
    ("kovidgoyal/calibre", "v9.20.0", &[("calibre-9.20.0.dmg", 414_933_747, "f8537b8c34f9694eecead09343683ba6f0cebee029926d376ea18c510f998faf")]),
    ("kovidgoyal/calibre", "v9.18.0", &[("calibre-9.18.0.dmg", 406_181_327, "b4b8000433b6e4d0fdfb3bd0283cd76b7525c65daf5af027ec4dc1e629ef3d0c")]),
    (
        "kovidgoyal/calibre",
        "v9.19.0",
        &[
            ("calibre-9.19.0.dmg", 408_549_188, "207c80d80ace59cb21a4c52fa1c40843a8e860de100304e590da664db3abfb3f"),
            ("calibre-64bit-9.19.0.msi", 291_713_024, "241193d5045bdcbc3e7ec000c22ede0b5da1fd2e91e83fa0b17f0e1f67174480"),
        ],
    ),
    (
        "ankitects/anki",
        "26.11",
        &[
            ("anki-26.11-win-x64.msi", 202_170_368, "198418d3356e232533d7bb80c3881fb1b82c20bffc1abe26afcadc17eb5f08d8"),
            ("anki-26.11-mac-apple.dmg", 219_744_056, "961b20790f26f1f82bd33fb8250071dd9ed4b718bbf110a45c7163a2996cdda0"),
        ],
    ),
    (
        "ankitects/anki",
        "26.09.3",
        &[
            ("anki-26.09.3-mac-apple.dmg", 226_530_103, "b36fe8f6c015a602feaf3ef38f5967c27c8964ee30a5c74ca2532225cf602345"),
            ("anki-26.09.3-win-x64.msi", 201_261_056, "8a45823d1c31017cebb7d3af4493d69b6ae3c185345fcb2390ede4af01e0a950"),
        ],
    ),
    (
        "ankitects/anki",
        "26.09.4",
        &[
            ("anki-26.09.4-mac-apple.dmg", 228_182_839, "527b968b88d54cb0308d1de7a1ee193109863546e1cb62dcd016bd93bd816684"),
            ("anki-26.09.4-win-x64.msi", 201_621_504, "c35e7b90acf2929a71d70ac755a3dd0685f9fbe1a89d2f9edabb6fe7c0d91cba"),
        ],
    ),
    (
        "openchamber/openchamber",
        "v2.8.0",
        &[
            ("OpenChamber-2.8.0-mac-arm64.dmg", 172_726_811, "336ca3514797568cd54a37343777e2d2a7ffdfb4abd18569afcd36fb45fc3ae9"),
            ("OpenChamber-2.8.0-linux-x86_64.AppImage", 180_823_904, "215ded1fdf87d610889b27e4f076bc6878f607346bda58cee5e29f548ff5a55c"),
        ],
    ),
    (
        "openchamber/openchamber",
        "v2.8.1",
        &[
            ("OpenChamber-2.8.1-mac-arm64.dmg", 173_393_080, "9cfa5aebfb8a5e643e7c4856f9685b784cd430d2d20e376aaccb79b6130a3217"),
            ("OpenChamber-2.8.1-linux-x86_64.AppImage", 181_496_363, "4d6de636a9611e673ce6eea6cc9cf5e2dce2f2e20f0304e3eb46de8b4f62955e"),
        ],
    ),
    ("osaurus-ai/osaurus", "1.0.21", &[("Osaurus-1.0.21.dmg", 136_895_788, "e361c7b72bf6f03d6ccf69bfc909e166eed78e53e27fc795a94d5305dc39f648")]),
    ("osaurus-ai/osaurus", "1.0.12", &[("Osaurus-1.0.12.dmg", 126_257_063, "181b5f527f30bcde1ffa73f08d6cda4d720c3e26284d3197ca2d7449af10dd4d")]),
    ("osaurus-ai/osaurus", "1.0.13", &[("Osaurus-1.0.13.dmg", 126_326_179, "fdb747c6cdbfdbfea97f449bfeedd39de14c00234e64238088f109a2de3923a0")]),
    ("osaurus-ai/osaurus", "1.0.14", &[("Osaurus-1.0.14.dmg", 126_512_824, "550733e953dd3dad26df3019168aab648525a01345f3709aede606fc40b3d614")]),
    (
        "kubernetes-sigs/headlamp",
        "v0.45.0",
        &[
            ("Headlamp-0.45.0-mac-arm64.dmg", 143_705_681, "4f3e7de1c048f8dbe84bfd6c18ac61d0aafd4d909278ca44648d4562c80995f3"),
            ("Headlamp-0.45.0-win-x64.msi", 171_182_085, "33dc5c69d74104dbfc0a58629750674c25a599d7f25ac354f9f2d2403b193886"),
        ],
    ),
    (
        "kubernetes-sigs/headlamp",
        "v0.46.0",
        &[
            ("Headlamp-0.46.0-mac-arm64.dmg", 145_502_945, "20294a2f1e92aa98c2a90aa0717b6b8e730ed55a0300c03db18c2f779ed7b564"),
            ("Headlamp-0.46.0-win-x64.msi", 171_320_777, "595e97a2046bd29faba0c2ffdab6679e030d6b44e1bba79f1d24120a989d8667"),
        ],
    ),
    (
        "zen-browser/desktop",
        "1.24.2b",
        &[("zen.macos-universal.dmg", 240_772_424, "04ee33c2e906b52f90f73384aa50e80a92530ae4b3414fb26a0a982e257f172c")],
    ),
    (
        "zen-browser/desktop",
        "1.24.3b",
        &[("zen.macos-universal.dmg", 240_816_809, "86f6a01e786095d7661c68357396a00cd3e169d6ae5e176245077bb701af8b65")],
    ),
    (
        "cyanfish/naps2",
        "v8.6.0",
        &[
            ("naps2-8.6.0-mac-arm64.pkg", 27_484_564, "57aeb20a9d1c0601aa5ec50f5171ac2e3ea6d88b9fafc9e13af217a8912503bc"),
            ("naps2-8.6.0-linux-x64.flatpak", 21_105_688, "2169c0a55c1cabbf8053075ab0ad47d992da1d55818489d593a33e9e638b2226"),
            ("naps2-8.6.0-win-x64.msi", 55_574_528, "37ca3798bfd414aa2d101d64f1f249a05cc6a1710a7f5b90bfe7303ef3537f26"),
        ],
    ),
    (
        "cyanfish/naps2",
        "v8.6.1",
        &[
            ("naps2-8.6.1-mac-arm64.pkg", 27_550_717, "94c53d010c674dd3bfbfecfcb8af8a2cf6b6206196954dcd5181d47446f0e601"),
            ("naps2-8.6.1-linux-x64.flatpak", 21_212_400, "f433399b062b68a87092537667ebce716564faa9967a6dee48b89d4b0d370759"),
            ("naps2-8.6.1-win-x64.msi", 53_944_320, "db9768a748cc3de5b21a4fbab468deca900eec9acf7b2b52a8d257da996e9aa2"),
        ],
    ),
    ("solvespace/solvespace", "v3.2", &[(SOLVESPACE_MAC_DMG, 13_333_565, "714ca23cc6989c1fd842b353412ef9ba24a23eb2f17446c1bc91740d79869b51")]),
    ("solvespace/solvespace", "v3.3", &[(SOLVESPACE_MAC_DMG, 13_136_637, "9a83620fb2a34dd26961e35a8054a2ee68f36e3dfeaaefb443d3308c9cfc1f11")]),
    (
        "lapce/lapce",
        "v0.4.5",
        &[
            (LAPCE_MAC_DMG, 46_084_234, "354e7e5b89e9f9eb1c08d32fa08906b9230b825c0dcc70624585c4e026fd13b8"),
            ("Lapce-windows.msi", 20_660_224, "c7ef946790da78656669433e2e99b259e42d67cbb190133f9b84b40dda02fbf0"),
        ],
    ),
    (
        "lapce/lapce",
        "v0.4.6",
        &[
            (LAPCE_MAC_DMG, 45_483_653, "d4ba42218148446c265c6a823107a969b3b0dca5e14df834563f2859927228f5"),
            ("Lapce-windows.msi", 20_393_984, "1c80a3fbeaafa6577d01b9072ea043c3e1d98d2e7bad774d399fa711de8b736b"),
        ],
    ),
    ("keycastr/keycastr", "v0.11.0", &[(KEYCASTR_MAC_ZIP, 2_628_593, "00cc656a786012bcbdb5b203b1a56604727ad2ced5e4f5c1d189296f62881033")]),
    ("keycastr/keycastr", "v0.11.1", &[(KEYCASTR_MAC_ZIP, 2_714_588, "71fb7dd90a9bb96de2990499da280ce03e13cbd559a77477515191864977a65c")]),
    (
        "metabrainz/picard",
        "release-3.0.4",
        &[("MusicBrainz-Picard-3.0.4-macOS-13.0-arm64.dmg", 59_831_923, "dc4bd3ab3da5df45baa7e82e0a6b49930f6f8dd72e76b74fde0d533f41850310")],
    ),
    (
        "metabrainz/picard",
        "release-3.0.5",
        &[("MusicBrainz-Picard-3.0.5-macOS-13.0-arm64.dmg", 59_600_174, "53b1f8c3a971c538421ddc89a14a7322bd5bc90521ade1f5aded51d10a64ddfe")],
    ),
    (
        "neovide/neovide",
        "0.17.3",
        &[
            (NEOVIDE_MAC_DMG, 12_337_549, "024f11f8e5a69b58cd9f9c01cf5d6bbe5c4813474f0c5cc1150cddb70e7cd2cc"),
            ("neovide.AppImage", 13_486_584, "eda631003273819e84d2d4b2a4d8229da02fa027e081b7d166f0d630f7811340"),
        ],
    ),
    (
        "neovide/neovide",
        "0.17.4",
        &[
            (NEOVIDE_MAC_DMG, 12_338_261, "5a4647cce0703552906552ae1d0d955e221f3153af832fa6739ffc0592774e2a"),
            ("neovide.AppImage", 13_511_160, "70e84a4cd20f8ff989e90d5ffd44f260ce305d53591eaa8fa66d1cf150da54f6"),
            ("neovide.msi", 13_053_952, "ed0f84226a911e3bd4d73613a549554b8576672f31a6e20cd83ed2545ad7735d"),
        ],
    ),
    (
        "neovide/neovide",
        "0.17.5",
        &[
            (NEOVIDE_MAC_DMG, 12_357_734, "290dc7c4a8f4c0d9acf5846b4c63ad9ab088d8619ff3cf09484156f0424710ef"),
            ("neovide.AppImage", 13_511_160, "972d14cebf7560c3473eae94c1f6ec6d01a5d7dfc4b0e5b2aa15bd70ce14eb6b"),
            ("neovide.msi", 13_066_240, "5a96379380603a3a72c9115189f84498e10356056f280b9aa5ec7eb527296533"),
        ],
    ),
    (
        "Termix-SSH/Termix",
        "v26.11.2",
        &[
            (TERMIX_MAC_DMG, 254_640_116, "c9b8eda86bf88f85ab2f2aa295e76fe1409805f65b3ab3c69a0cd7186c7cac5e"),
            ("termix_windows_x64_msi.msi", 231_743_488, "6dbf40f28ce4320a2cd9dca0bb2d79c4a1dbd85ed1c4b4e77653d43784543e76"),
        ],
    ),
    (
        "Termix-SSH/Termix",
        "v26.11.3",
        &[
            (TERMIX_MAC_DMG, 263_900_889, "a509ba2eebd74b7562f38d5adca342c137e431fab1744af34bdbd07eb9a96f3c"),
            ("termix_windows_x64_msi.msi", 237_563_904, "b90174cae24c3936a0066c7f922865e979fd921a0a6d37ffc6982341418981a5"),
        ],
    ),
    (
        crate::curated::GODOT_RELEASES_REPO,
        "4.7.1-stable",
        &[
            ("Godot_v4.7.1-stable_macos.universal.zip", 166_939_858, "897cb7f9799796c717ae75f31446aed883dc92b1d6c3b33d893cc7843fff2fa9"),
            ("Godot_v4.7.1-stable_win64.exe.zip", 84_198_557, "c7a289051eaefb460b0106b60e9cd5bee0ef55fd102dcb2bed1eb356cf3d90a1"),
        ],
    ),
    (
        crate::curated::GODOT_RELEASES_REPO,
        "4.7.2-stable",
        &[
            ("Godot_v4.7.2-stable_macos.universal.zip", 170_622_178, "c58a24e31d720be9d62f60cb5627c4e695fb72f21b0cfe1bc9ccaa9a3b3ba63e"),
            ("Godot_v4.7.2-stable_win64.exe.zip", 86_013_866, "731980f9608d61333e5baf54a2ef17210acc7a538446c0cb9969f002aca1e953"),
        ],
    ),
    (
        "pencil2d/pencil",
        "v0.7.1",
        &[
            ("pencil2d-linux-amd64-v0.7.1.AppImage", 60_471_800, "02416a6777f3b5aca826285b85d66476c1352d0d8252b55714cc7bc55ba463f6"),
            ("pencil2d-win64-v0.7.1.zip", 72_212_368, "0e4177b05c4139fd8bae432c6baae146e41cd241090c6599f44bc56f78082c60"),
        ],
    ),
    (
        "pencil2d/pencil",
        "v0.7.2",
        &[
            ("pencil2d-linux-amd64-v0.7.2.AppImage", 60_471_800, "4034b036258b6a13d4540911ebce085f31ee18a9dacf438845ac71998d42ff91"),
            ("pencil2d-win64-v0.7.2.zip", 72_220_430, "c8d3044a0ab42b39cb2ac29c84d7d83a511dfe71d96d89a45b9c3dd82910be7c"),
        ],
    ),
    (
        "OpenShot/openshot-qt",
        "v4.1.0",
        &[("OpenShot-v4.1.0-x86_64.AppImage", 258_708_672, "43af897622628b6ee092d5cfc5b555d50d6253dd32c5562060c9759b041d7e4c")],
    ),
    (
        "OpenShot/openshot-qt",
        "v4.1.1",
        &[("OpenShot-v4.1.1-x86_64.AppImage", 258_921_664, "662d0c3cec67ddc90df6a8b0c723c0aac0d3bddf0c3c467eff562e818bb8c72f")],
    ),
    (
        "musescore/MuseScore",
        "v4.7.6",
        &[
            ("MuseScore-Studio-4.7.6.261022093.dmg", 207_171_137, "dd78357e652a4df6ec074b9bd63a79e09eedb7c1c9dd6262eb7d9304508dec9c"),
            ("MuseScore-Studio-4.7.6.261022093-x86_64.AppImage", 192_616_952, "5fcbd1f292270eca5c3867d56b767c31a173a155216a415f5caee22553f8e7a6"),
            ("MuseScore-Studio-4.7.6.261022093-x86_64.msi", 135_020_544, "41c9ca34fbf0b720f229ed3b0c4ff923b5d41a8c24ad9262e1fce390cd5c34e5"),
        ],
    ),
    (
        "musescore/MuseScore",
        "v4.7.7",
        &[
            ("MuseScore-Studio-4.7.7.261109195.dmg", 206_969_738, "16a6b33bb12f4a54cd97dfe8e7bc2f21477b9897e4c503e26fa3e332e4ddf8ad"),
            ("MuseScore-Studio-4.7.7.261109195-x86_64.AppImage", 192_743_928, "8597105814359676483807ce4c4051eaf439bd723ebccaa9160632f56c05a02d"),
            ("MuseScore-Studio-4.7.7.261109195-x86_64.msi", 135_069_696, "1e54d88c63c20b348f12d23008b3533fd255e1bc88734a9496a46391c4b072a9"),
        ],
    ),
    (
        "mifi/lossless-cut",
        "v3.70.1",
        &[
            ("LosslessCut-mac-arm64.dmg", 165_847_881, "82964e13ca65beeee508fbdb27fe823121701748b8b4023800bdcf701183d2ea"),
            ("LosslessCut-linux-x86_64.AppImage", 221_418_564, "04c87c97ff3980b8ebb6a62f0394204232e73a7dff89ea86ef49be3c372b0842"),
        ],
    ),
    (
        "mifi/lossless-cut",
        "v3.70.2",
        &[
            ("LosslessCut-mac-arm64.dmg", 165_792_537, "3c0e2b3ec25fec66cf0cef343450d9a333e4bba5d64456c34cd18e891a3f5947"),
            ("LosslessCut-linux-x86_64.AppImage", 221_357_823, "e9ea00c9cf6cdda10db9d9cd13fc9ca10d61cdc046a60f5ee340db6643164a4a"),
        ],
    ),
    (
        "dbeaver/dbeaver",
        "26.2.5",
        &[("dbeaver-ce-26.2.5-macos-aarch64.dmg", 124_466_382, "2d739a95bbc3bb2f9fada4863a9f11904b94ebb34673999915809f788e849d73")],
    ),
    (
        "dbeaver/dbeaver",
        "26.2.5.2",
        &[("dbeaver-ce-26.2.5.2-macos-aarch64.dmg", 124_461_569, "84aa5edce7f78aa7c9bac8204956968cbdc6e194208a5654134ccbc6e29af60e")],
    ),
    (
        "prusa3d/PrusaSlicer",
        "version_2.9.6",
        &[("PrusaSlicer-2.9.6.dmg", 142_444_072, "94fd7b8a9f87c9631e1c71739b15b184fc5f4c0ceabd69072f1c78f229a4fe40")],
    ),
    (
        "prusa3d/PrusaSlicer",
        "version_2.9.7",
        &[("PrusaSlicer-2.9.7.dmg", 142_446_004, "f735f9d527823d159d9ac1e8f84ce1b74ea571e705e70e723bee546d070db60b")],
    ),
    (
        "OrcaSlicer/OrcaSlicer",
        "v2.5.1",
        &[
            ("OrcaSlicer_Mac_universal_V2.5.1.dmg", 364_654_009, "ddf48a7f34785a4d5b4313e4dc4d7ad01769d48bc4c8d825f809da96593e6f46"),
            ("OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.5.1.AppImage", 201_116_152, "073b8105c928356141db0ddbce88b81d52c7a9e2442f9baae0a9089c89ff04eb"),
        ],
    ),
    (
        "OrcaSlicer/OrcaSlicer",
        "v2.5.2",
        &[
            ("OrcaSlicer_Mac_universal_V2.5.2.dmg", 359_667_480, "6ea1afcdffb7e9ab011e2d6f6db665cb18463d1c4774591cd5db7ee0225479d9"),
            ("OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.5.2.AppImage", 201_034_232, "22fa88884dec3fdbd29e90cba9912fcff6fb57a60b1bdc1a6c189c61a6b0a870"),
        ],
    ),
    (
        "OrcaSlicer/OrcaSlicer",
        "v2.5.3",
        &[
            ("OrcaSlicer_Mac_universal_V2.5.3.dmg", 364_915_932, "7bc16298bf452f6c497e639c7e87d7f91725c0758ba97828fb48282a129af7bc"),
            ("OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.5.3.AppImage", 201_165_304, "9f267beb0d6264d0326c888616d2a5a81461acb847de1c44a5a3178b3049b89a"),
        ],
    ),
    (
        "Zettlr/Zettlr",
        "v4.10.0",
        &[("Zettlr-4.10.0-x86_64.AppImage", 172_628_308, "bf6f7458c2377818d5d4ed008a721c295bec2c25d570cf8f54d053f8819508fc")],
    ),
    (
        "Zettlr/Zettlr",
        "v4.11.0",
        &[
            ("Zettlr-4.11.0-x86_64.AppImage", 172_657_896, "e9b5406d62e2c9e5fef3adb092877669d849d16a217375c4e1736cf9c7aa9bd7"),
            ("Zettlr-4.11.0-arm64.dmg", 202_782_993, "68e57c3dcb8275b175ac1b67f7d94945c84e0a7c4da6e1ab6b6e8fcd64458793"),
        ],
    ),
    (
        "ONLYOFFICE/DesktopEditors",
        "v9.4.0",
        &[
            ("DesktopEditors-x86_64.AppImage", 625_961_464, "f5faf24552665262fe94486a510b997d2e5a24bde14df94c802c79bf17f9254c"),
            ("ONLYOFFICE-arm.dmg", 542_306_356, "e965be2222609add6b5a70baa2a8cdb599402491fb2925825d9039dcb154beb4"),
            ("DesktopEditors_x64.msi", 615_632_896, "1db1d01eaeea7c494aca9bc5b853d1aaa376792e05408faf2533e72a5c67eae9"),
        ],
    ),
    (
        "ONLYOFFICE/DesktopEditors",
        "v10.0.0",
        &[
            ("DesktopEditors-x86_64.AppImage", 425_810_424, "3e4668d44f6881d1d8873b38ea9c9fd81b9c77132facdb735bfebfe960edb745"),
            ("ONLYOFFICE-arm.dmg", 340_135_365, "9095cc8c46f1206237d690c7e146fada0d72dbf7f40c035cd5fd218b680c2deb"),
        ],
    ),
    (
        "nextcloud-releases/desktop",
        "v35.0.2",
        &[("Nextcloud-35.0.2-x86_64.AppImage", 63_248_888, "cd62e276ecc8172b3075043abeec789024355bba3d0cd9ad8b3c850e9ad0d7d8")],
    ),
    (
        "nextcloud-releases/desktop",
        "v35.0.3",
        &[
            ("Nextcloud-35.0.3-x86_64.AppImage", 63_248_888, "334e83b145c991ae80ec9db9483334066d2562335e2191362824ccd10aa16e54"),
            ("Nextcloud-35.0.3-x64.msi", 62_775_296, "09dbaecd4585078f33cbcd62482fc244d2146a92aeef2f3324a68478b12685d2"),
        ],
    ),
    (
        "nextcloud-releases/desktop",
        "v35.0.5",
        &[("Nextcloud-35.0.5-x64.msi", 62_865_408, "e9e5d62e902ac5f713d919c4f7d2615de6e38b9c763603427e11e5a524242879")],
    ),
    (
        "dail8859/NotepadNext",
        "v0.14",
        &[("NotepadNext-v0.14-x86_64.AppImage", 34_466_296, "a5a60f66cda70852998fd929d8ab6cb99dc77638c7903f82aac9e0e468816bd7")],
    ),
    (
        "dail8859/NotepadNext",
        "v0.15",
        &[("NotepadNext-v0.15-x86_64.AppImage", 36_092_408, "33e092fb52fb4f8bdbe57c63ac14104a5e092ce5c614040a1dd322eebc44aa87")],
    ),
    (
        "CyberTimon/RapidRAW",
        "v1.7.0",
        &[
            ("03_RapidRAW_v1.7.0_ubuntu-22.04_amd64.AppImage", 114_608_632, "1d5c359f76786f3e2a5e2ae466bf99a6cc0e5e35d63159562f79db50cee4981a"),
            ("01_RapidRAW_v1.7.0_windows_x64.msi", 45_015_040, "bd83ebaca48fd0d7f7814bf049d6614cad7003b96b03d56181db975079f4ea97"),
        ],
    ),
    (
        "CyberTimon/RapidRAW",
        "v1.7.1",
        &[("03_RapidRAW_v1.7.1_ubuntu-22.04_amd64.AppImage", 117_078_520, "398ca458f2f713eb60fc4b32ff5f178323217e71ff039f9246a8f4e7d1f63a71")],
    ),
    (
        "rustdesk/rustdesk",
        "1.5.1",
        &[
            ("rustdesk-1.5.1-x86_64.AppImage", 88_472_056, "bb8b7ccb3f50a201dccdc89b46385cff90f33e60b4730faeda9fa5504ac4dce6"),
            ("rustdesk-1.5.1-aarch64.dmg", 30_548_457, "1b94182cba2375ea29a196f2c8183f7feaa00588474ecd76c92c2303ffd70d7b"),
            ("rustdesk-1.5.1-x86_64.msi", 26_718_208, "71069183cbc6124273138684ab4032d2211e83efa035886f9c774fe1d3eba3f0"),
        ],
    ),
    (
        "rustdesk/rustdesk",
        "1.5.3",
        &[
            ("rustdesk-1.5.3-x86_64.AppImage", 88_492_536, "ff7fff208fed218fc9f895457a36cc2dd31fefbfae0461a27b54f3d391204506"),
            ("rustdesk-1.5.3-aarch64.dmg", 31_464_911, "e6d30fa1633d772c48935907c208ca4e555a856fb2038af3aaa87a327c29360b"),
            ("rustdesk-1.5.3-x86_64.msi", 26_734_592, "27f6bfb48a93d524860dd7f4a79e349be14b6dc71295746cf132a060ba4869c8"),
        ],
    ),
    (
        "pavlobu/deskreen",
        "v3.2.15",
        &[
            ("deskreen-ce-3.2.15-arm64.dmg", 148_740_787, "bfeb75823971706af9a2123a4c212a5244c0a0000f094be703a8125dbdeba3c8"),
            ("deskreen-ce-3.2.15-x86_64.AppImage", 155_298_417, "cbabe91564be48733659675a6876ce869f4fa987d96a16de0fa6a2c2b77b2720"),
            ("deskreen-ce-3.2.15-x64.msi", 130_162_688, "8a67f5bad4e21be8812e6428e7a01b60109bfc7ffc187550e92fdd74488842eb"),
        ],
    ),
    (
        "pavlobu/deskreen",
        "v3.2.16",
        &[
            ("deskreen-ce-3.2.16-arm64.dmg", 147_505_602, "09a3be94f5fa2afc13e9098b8f6ad1f3285cf41f6f7a0de64a529944398d9177"),
            ("deskreen-ce-3.2.16-x86_64.AppImage", 155_306_590, "25c54a448344587257ce977288c4b3c7e729fc1cc7061ad7471622cd09a47ab2"),
            ("deskreen-ce-3.2.16-x64.msi", 130_162_688, "9c890626f9a7db5590b9885f862f83f6a8c1526d97ad860e146e8cf7b52ddea6"),
        ],
    ),
    (
        "element-hq/element-web",
        "1.12.35",
        &[("Element-1.12.35-universal.dmg", 308_561_528, "374a19159a7108128ea6bbcaca30c4909249f41068edb01746669a05db65e276")],
    ),
    (
        "element-hq/element-web",
        "1.12.36",
        &[("Element-1.12.36-universal.dmg", 309_305_729, "01133c2196702d6bd3587a65b0c29fac166facbe10c38e2ddf4b2366487120cb")],
    ),
    ("mozilla-firefox/firefox", "162.0", &[("Firefox-162.0.dmg", 168_628_735, "5a4df3dcf430831b698bc5ba95a2bf607a05401aab25630223261e382bcdd536")]),
    (
        "mozilla-firefox/firefox",
        "160.0.1",
        &[("Firefox-160.0.1.dmg", 165_761_466, "db9a522291d82cbe9a2b2922822def4db0a79d4fa3e614979039d705b13b1c25")],
    ),
    ("mozilla-firefox/firefox", "161.0", &[("Firefox-161.0.dmg", 167_399_384, "18f398ada9ba9faa5458dc01c2a68fc7df35517283be2e7a421a0867c5f47f83")]),
    (
        "ONLYOFFICE/DesktopEditors",
        "v9.3.1",
        &[("DesktopEditors_x64.msi", 577_402_880, "46f334aa12fa997dd49d88742a272905e290254148a35c7fed9f59a92d4cba7d")],
    ),
    (
        "CyberTimon/RapidRAW",
        "v1.6.9",
        &[("01_RapidRAW_v1.6.9_windows_x64.msi", 43_773_952, "1dae2d0e16a370f9ec04095329f56569fd6e10df36588a3653dc25144dbe6220")],
    ),
    (
        "simplex-chat/simplex-chat",
        "v7.1.5",
        &[
            ("simplex-desktop-macos-aarch64.dmg", 259_033_146, "c4bd1fa156aa5c2d32a14491845734ff3b2bb633a53cca271ddbbf0e97be6e6d"),
            ("simplex-desktop-windows-x86_64.msi", 224_718_848, "8a05b66924a6eaa425a0ea3920a4e4d0d7028bb2ed29e2cb009dfd2a6308849a"),
        ],
    ),
    (
        "storytold/vectorcraft",
        "v0.24.1",
        &[("vectorcraft-0.24.1-windows-x64.msi", 130_002_944, "72756c96d8533d7bb347f013e7f24e8be7d91dfe080849bb259fdb9d5cedee62")],
    ),
    (
        "storytold/vectorcraft",
        "v0.24.0",
        &[("vectorcraft-0.24.0-windows-x64.msi", 129_368_064, "76c02477095f5b97c56927edb24b1e04bdeb780c323f3ba532c88d933e73a7ce")],
    ),
    (
        "storytold/filmcraft",
        "v0.20.1",
        &[("filmcraft-0.20.1-windows-x64.msi", 93_388_800, "165c0f333d995ced16c0b0ebc0b29cc9b7ad358bc812c705659d78e59aa25449")],
    ),
    (
        "storytold/filmcraft",
        "v0.20.0",
        &[("filmcraft-0.20.0-windows-x64.msi", 93_343_744, "10d3b7748b609e5a90d07c4f16ff4be9dc579ebc2d6e77fceeb7cf2e7b3a1dc8")],
    ),
    (
        "storytold/pdfcraft",
        "v0.22.0",
        &[("pdfcraft-0.22.0-windows-x64.msi", 107_872_256, "52303376a76c8031c7c23a2f70bbdba65285bdb115c404b2e8d7bc7003879151")],
    ),
    (
        "storytold/pdfcraft",
        "v0.21.1",
        &[("pdfcraft-0.21.1-windows-x64.msi", 99_958_784, "b28c4c8aa88910293f7a09a82e893db74759b9afc7860fc114c0cba56cf0830a")],
    ),
    (
        "storytold/effectcraft",
        "v0.25.1",
        &[("effectcraft-0.25.1-windows-x64.msi", 70_451_200, "6dc25ea09779707783c64d74c17234f4f937970ccc5193383ba90c39907becf2")],
    ),
    (
        "storytold/effectcraft",
        "v0.24.1",
        &[("effectcraft-0.24.1-windows-x64.msi", 64_159_744, "4bda68bafb4325f96e794b81819a1e6c4b2a42c012c3c82aa2ce8a668b70b295")],
    ),
    (
        "storytold/designcraft",
        "v0.21.1",
        &[("designcraft-0.21.1-windows-x64.msi", 108_253_184, "204c0fdc89fcd101f550b2bbd4bcf22b775939fffb255e0c0be0dbff76a45676")],
    ),
    (
        "storytold/designcraft",
        "v0.20.1",
        &[("designcraft-0.20.1-windows-x64.msi", 99_581_952, "358fcfb94311dec9a3fabe5c437ca732de8c46ba7b6fd27a7be3e5dfe017175a")],
    ),
    (
        "storytold/figcraft",
        "v0.18.1",
        &[("figcraft-0.18.1-windows-x64.msi", 81_408_000, "ac443eae9751cb129e030f2d5ee1bf5cc1fbd8c0da1650bbfe590a928a01971e")],
    ),
    (
        "storytold/figcraft",
        "v0.18.0",
        &[("figcraft-0.18.0-windows-x64.msi", 81_408_000, "2cace2cd43a4a0eba989525045a4dfe6077faebfa354dce235a7c0a461993053")],
    ),
    (
        "storytold/deckcraft",
        "v0.19.1",
        &[("deckcraft-0.19.1-windows-x64.msi", 84_463_616, "fdaa2672dab8f9bfa7ef31b60d0f28997f8e3c22f779b16aa2ad123ca75b6b40")],
    ),
    (
        "storytold/deckcraft",
        "v0.18.1",
        &[("deckcraft-0.18.1-windows-x64.msi", 82_989_056, "a8553fc7400c8087d55ace4e17ad00148646ba970c7a4749e718ca2f77384e13")],
    ),
    (
        "storytold/cadcraft",
        "v0.20.1",
        &[("cadcraft-0.20.1-windows-x64.msi", 59_478_016, "a2a179eba42b72f77eb0714fbf5570470a173fb913bc7443dabd536c0f08253c")],
    ),
    (
        "storytold/cadcraft",
        "v0.20.0",
        &[("cadcraft-0.20.0-windows-x64.msi", 59_482_112, "14101fe317298afda535bab21cbfbf8e4e62a73f0a75af20f5aebf29bca1b1ea")],
    ),
    // The macOS images: receipts of the cycles in docs/verification/nuovo-ciclo-89 (#104).
    (
        "storytold/gridcraft",
        "v0.20.0",
        &[
            ("gridcraft-0.20.0-windows-x64.msi", 50_204_672, "1c257edf62fad88e4bf0a737e22a635230b9181cb4452725c0aeb69c4e7e388d"),
            ("gridcraft-0.20.0-macos-universal.dmg", 104_461_070, "219bb77ca8dcd1a32d05db241c3ffef5dcfa263740c53dbdd44a235e4c59a098"),
        ],
    ),
    (
        "storytold/gridcraft",
        "v0.19.1",
        &[
            ("gridcraft-0.19.1-windows-x64.msi", 41_926_656, "a6d8532feefeb012167b5adeda39db6ade454a732e2c5b2daf4fe30ce074609c"),
            ("gridcraft-0.19.1-macos-universal.dmg", 86_664_178, "d50165e78b8e35abbe68aa7c6f36c290023dec650d8aa797ac2347a930f6c197"),
        ],
    ),
    (
        "storytold/gridcraft",
        "v0.19.0",
        &[("gridcraft-0.19.0-windows-x64.msi", 41_930_752, "cdd95bbf515c0477644038d769ecab5adc8b615d2d46307c6514c459e28fa8c9")],
    ),
    (
        "tangency-labs/solidcraft",
        "v0.62.0",
        &[("solidcraft-0.62.0-windows-x64.msi", 155_193_344, "91875a530c8cb329ecb0377ede0df16b62be884f41985dd1ad045e5253fc7a4f")],
    ),
    (
        "tangency-labs/solidcraft",
        "v0.51.2",
        &[("solidcraft-0.51.2-windows-x64.msi", 182_046_720, "ca18a50274e62f14ef0f2567d22492aea499befd66014f22bdcf3f417b8a6874")],
    ),
    (
        "tangency-labs/solidcraft",
        "v0.51.1",
        &[("solidcraft-0.51.1-windows-x64.msi", 181_358_592, "448645a9032c2f63be557f9cee1fb46b6679c88546baca5083437dbe61f8123f")],
    ),
    (
        "torakiki/pdfsam",
        "v6.0.11",
        &[("pdfsam-basic-6.0.11-windows-x64.msi", 96_948_224, "0367f3afeeeea4b61750c06ded90b9df7059d3cd85b4d457e01cf9cf14689730")],
    ),
    (
        "torakiki/pdfsam",
        "v6.0.10",
        &[("pdfsam-basic-6.0.10-windows-x64.msi", 96_768_000, "b61bc499398d892a3c849fc17e65797aeadb7615e1c624ebca663ad307e413e8")],
    ),
    (
        "AtomicBot-ai/Atomic-Chat",
        "v2.5.2",
        &[
            ("Atomic.Chat_2.5.2_x64_en-US.msi", 257_912_832, "050bad4e6cb44658a4e6470cf788b73fcf00e203cdd4690823820d33a7a87539"),
            ("Atomic.Chat_2.5.2_amd64.AppImage", 355_269_112, "8876acb234f34d112cd5b3dd706c7969a370e5a833dd6376200b1e699f016aa4"),
        ],
    ),
    (
        "AtomicBot-ai/Atomic-Chat",
        "v2.4.7",
        &[
            ("Atomic.Chat_2.4.7_x64_en-US.msi", 257_335_296, "05d102bd063236e50c397e9ce7e8b39b1a22cab32701749df17d893922222d9d"),
            ("Atomic.Chat_2.4.7_amd64.AppImage", 354_716_152, "43edcef54d129cebead5e4e530485fe8ac794ccb96cbe9d5df31a2a0979f0182"),
        ],
    ),
    (
        "pdfarranger/pdfarranger",
        "1.14.0",
        &[("pdfarranger-1.14.0-windows-installer.msi", 63_311_360, "33ba1c3028cc81eb364b8eed288389fc8a4869c015ce817b9408a3d31e0e90b0")],
    ),
    (
        "pdfarranger/pdfarranger",
        "1.13.0",
        &[("pdfarranger-1.13.0-windows-installer.msi", 62_694_912, "743ad5fc43b9eddaa4bd1c98678c06cf1d3576905751d1570d1a38ef9a9fcc0e")],
    ),
    (
        "Qalculate/qalculate-gtk",
        "v5.12.0",
        &[("qalculate-5.12.0-x64.msi", 70_448_128, "f677d8c3c63c7757e6efc7bee7d4ccded725437194dce94485fc3fb713692e25")],
    ),
    (
        "Qalculate/qalculate-gtk",
        "v5.11.0",
        &[("qalculate-5.11.0-x64.msi", 70_387_712, "419f9c0e75cad0fd08ac0314294345aadf2358287a08879c5710ce6393de593e")],
    ),
    ("pbek/QOwnNotes", "v26.11.16", &[("QOwnNotes.msi", 39_235_584, "76f0868bbe8a2ea21b42c164d0b8cff6cb9b91397d0284523c9dcb2b167dcab7")]),
    ("pbek/QOwnNotes", "v26.12.9", &[("QOwnNotes.msi", 40_341_504, "fb84ba5f6a0c48d98c223e1d24a389cd2a51316bcf0f3d1d49f9420c37a41212")]),
    ("pbek/QOwnNotes", "v26.11.15", &[("QOwnNotes.msi", 39_239_680, "377299779f558f0b197db9d7f2bacb2042e35b9fd99a6d43781b76fd279a0f1b")]),
    ("nomacs/nomacs", "3.22.5", &[("nomacs-setup-x64.msi", 48_074_752, "3ba0af4ca851de8497bc096df835b262653346db4c836c605f344f778d95ccf2")]),
    ("nomacs/nomacs", "3.22.4", &[("nomacs-setup-x64.msi", 47_542_272, "a6645a9cc94c40e2b5a612580cb3f4038c6b02bd69f6907b7cc6d52293a95504")]),
    ("drawpile/Drawpile", "2.3.1", &[("Drawpile-2.3.1-x86_64.msi", 25_268_224, "7c3744692c0d21055b752fa959839830c009f8251271560d382b525a760912eb")]),
    ("drawpile/Drawpile", "2.3.0", &[("Drawpile-2.3.0-x86_64.msi", 23_859_200, "cc3555d0af30ec2081f80af1ee6fc1dab49129cb20e750320c56e1d7a1e29639")]),
    (
        "flameshot-org/flameshot",
        "v15.0.0",
        &[("Flameshot-15.0.0-win64.msi", 19_062_784, "69b8245ab4cb060e70716f493a7b2319e0421649d3e1b194a1b81503f3199a2d")],
    ),
    (
        "flameshot-org/flameshot",
        "v14.0.0",
        &[("Flameshot-14.0.0-win64.msi", 19_030_016, "b3c38680c792410812e787d48ac1825c771fb044380d45789719b9e8373327ea")],
    ),
    (
        "NickeManarin/ScreenToGif",
        "2.43.2",
        &[("ScreenToGif.2.43.2.Setup.x64.msi", 75_137_024, "b494e929ac250d0e09cf2803cd172cc5580d9c35df179b022b451304a06df4a7")],
    ),
    (
        "NickeManarin/ScreenToGif",
        "2.43.1",
        &[("ScreenToGif.2.43.1.Setup.x64.msi", 75_161_600, "3af267374782a40dde9b9b4537e743bdc70e89dde104addcc9c15500c90abe4b")],
    ),
    (
        "storytold/anicraft",
        "v0.3.0",
        &[("anicraft-0.3.0-windows-x64.msi", 29_470_720, "b5aeef74c989811159bef331faac80fb4508307c56b74a139573bb03b1e4cbcb")],
    ),
    (
        "storytold/anicraft",
        "v0.2.1",
        &[("anicraft-0.2.1-windows-x64.msi", 15_982_592, "835ef10e964ae18169cc65bb5189953f5b4894d9725a31739cd16b2221fe8b92")],
    ),
    (
        "PurpleDoubleD/locally-uncensored",
        "v3.1.3",
        &[
            ("Locally.Uncensored_3.1.3_x64_en-US.msi", 44_494_848, "77718f720ca23129289249711d5a469b9a24df912858ce621770e053df1f71df"),
            ("Locally.Uncensored_3.1.3_amd64.AppImage", 133_315_064, "cac43d46a06ef96aab1519a2244e3b3f6902389f41020094447d438069527cdb"),
            ("LU_3.1.3_aarch64.dmg", 34_061_898, "ac011b24f685d5f7d517883df27b1beabcbd4478951ca046b6cf44e10c90a6e3"),
        ],
    ),
    (
        "PurpleDoubleD/locally-uncensored",
        "v3.1.2",
        &[
            ("Locally.Uncensored_3.1.2_x64_en-US.msi", 42_520_576, "628452287453eca1dfca74813ae3d460e940d8ad6206024cd8be87cdf38e37dd"),
            ("Locally.Uncensored_3.1.2_amd64.AppImage", 131_381_752, "16bc7d7fa67385a1104e62ad3e62e04c388baf24ec322db053ac2a2869252efd"),
            ("LU_3.1.2_aarch64.dmg", 33_050_189, "8f95bfc3875762f972fc7d48e05f3f36c1f8e043224d4831bb95efe02870bc08"),
        ],
    ),
    (
        "jasp-stats/jasp-desktop",
        "v0.99.0",
        &[("JASP-0.99.0-Community.msi", 1_281_368_064, "5c5d6d0edac993bfb759aeff4b8be7f5a3b65bcdd7b280a66786791d249d800c")],
    ),
    (
        "jasp-stats/jasp-desktop",
        "v0.98.8",
        &[("JASP-0.98.8-Community.msi", 1_368_403_968, "0eb7c1a4088cb948fa2ce87a9bafcc4ec7dbc77e7952e7ec3b4dfe12acd420bf")],
    ),
    (
        "KaringX/karing",
        "v1.2.26.2933",
        &[("karing_1.2.26.2933_linux_amd64.AppImage", 73_628_152, "7195074ce2dcc979fc07d33b685a30403f4e3b6a801680b873ff06dd65b8cca0")],
    ),
    (
        "EpicenterHQ/epicenter",
        "v7.10.0",
        &[("Whispering_7.10.0_amd64.AppImage", 107_215_352, "035c80919006a9575e25574951ca9830d665677ca2a3a39a38043e2040c46038")],
    ),
    (
        "milind-soni/OpenMausBot",
        "v0.1.187",
        &[("OpenMausBot-0.1.187-x86_64.AppImage", 333_075_149, "d6a0271dedc8ae66865c63085f9de41a58f02484c07188541300df9697f476cd")],
    ),
    (
        "openclaw/openclaw",
        "v2026.11.12",
        &[("OpenClaw-2026.11.12-amd64.AppImage", 498_907_640, "bee1c8ae889519ea55ff2dd5285f32bdfdd07aeb81b841dbe4e053533836b10e")],
    ),
    (
        "OpenHands/OpenHands",
        "v1.53.0",
        &[("OpenHands.Agent.Canvas-1.53.0.AppImage", 201_788_203, "bbe189094bf09499fbb9d1130f770a0a6e0a8dfda8b103e71a98c3e92c1a5c1b")],
    ),
    (
        "OpenHands/OpenHands",
        "v1.45.0",
        &[("OpenHands.Agent.Canvas-1.45.0.AppImage", 200_550_258, "0f546613342aaf18db213065207cb234cc1672278993e3b0e01a99c17ad3f3f6")],
    ),
    (
        "OpenHands/OpenHands",
        "v1.46.0",
        &[("OpenHands.Agent.Canvas-1.46.0.AppImage", 200_698_136, "a4ce407b5311fea6ba478f66bd0d50c826e565960e665b3c28ce7773337e3e12")],
    ),
    (
        "stackblitz-labs/bolt.diy",
        "v1.0.2",
        &[("bolt-1.0.0-linux-x86_64.AppImage", 263_971_761, "087ac6ac94accc635e49dadae9251d501153c2b45decfccd4bee45af3987f99c")],
    ),
    (
        "stackblitz-labs/bolt.diy",
        "v1.0.3",
        &[("bolt-1.0.3-linux-x86_64.AppImage", 263_971_763, "0531f7ad1a6ed2d04f2d7975a9a4ae0ee8ae9c5b2d13c2272f740c30602b03bb")],
    ),
    (
        "frescobaldi/frescobaldi",
        "v4.0.7",
        &[
            ("Frescobaldi-4.0.7.msi", 208_878_135, "600257774c74671539cd61b4388d98bd24c5e0c8b6effc520d17699ed17e9889"),
            ("Frescobaldi-4.0.7.dmg", 367117641, "fb872fae88b651f4e61cdad72c802d67f39735effbf34f5f0966ad6888b2b0eb"),
        ],
    ),
    (
        "frescobaldi/frescobaldi",
        "v4.0.5",
        &[("Frescobaldi-4.0.5.dmg", 360702708, "9ddd7e2b13484a7e40ea488c58cca29b437b458925765e885ca3f5cc4c15a771")],
    ),
    (
        "frescobaldi/frescobaldi",
        "v4.0.6",
        &[("Frescobaldi-4.0.6.msi", 208_830_656, "173cde101d801a098e16840f7cfb182102158569f17a3d1383249b1b71f47917")],
    ),
    ("ksnip/ksnip", "v1.10.1", &[("ksnip-1.10.1.msi", 15_753_216, "bc7b586f3094b5d762a92f8f36cf267f38d99be5ccf65c3a0dcc221b26cfb110")]),
    ("ksnip/ksnip", "v1.10.0", &[("ksnip-1.10.0.msi", 15_704_064, "8e23535f7fbebd3f2a63add6490524bc76d4774284938de8f83a3ed084d6aaca")]),
    (
        "JakubMelka/PDF4QT",
        "v1.7.1.0",
        &[("JakubMelka.PDF4QT_1.7.1.0.msi", 54_390_784, "8d2fe1b0fe7d8eda1023fcf1aaa8a59ba69469aaf0420557ba5ede6847364ef8")],
    ),
    (
        "JakubMelka/PDF4QT",
        "v1.7.0.0",
        &[("JakubMelka.PDF4QT_1.7.0.0.msi", 54_239_232, "30503892c8a83b0e4841488d18e697f70830f02ec33bd2d0e9e18b475b4390da")],
    ),
    (
        "sonic-visualiser/sonic-visualiser",
        "sv_v5.2.1",
        &[("sonic-visualiser-5.2.1-win64.msi", 22_614_016, "fb421363db474de2161ef5e73d5a5a1f548d2df0624d811ad0713e76bdae43b1")],
    ),
    (
        "sonic-visualiser/sonic-visualiser",
        "sv_v5.2",
        &[("sonic-visualiser-5.2-win64.msi", 22_614_016, "6bd8158a658e275abce5648050bf40ee0534734f6e698ecc828b0bd4d85b469b")],
    ),
    (
        "mumble-voip/mumble",
        "v1.5.634",
        &[("mumble_client-1.5.634.x64.msi", 24_395_776, "ad4a49d9ac08c0f281bb90f34742bc60887d969f91420cdcfab1f88c7d25ab3e")],
    ),
    (
        "mumble-voip/mumble",
        "v1.5.735",
        &[("mumble_client-1.5.735.x64.msi", 24_244_224, "2778beac1a7970814372f6b688645cb67a831f52d79e008201461769fadc20bb")],
    ),
    ("logseq/logseq", "0.10.14", &[("Logseq-win-x64-0.10.14.msi", 217_825_683, "ed92dba70fd2590dba3d8e105b9d94a274486c4dd09a76ed65f009de5bca943b")]),
    ("logseq/logseq", "0.10.15", &[("Logseq-win-x64-0.10.15.msi", 237_090_540, "a71aace5050eaba8df351b1108e0199701795a7776d6a5ca14f6a2b5c94c343a")]),
    (
        "mattermost/desktop",
        "v6.3.2",
        &[("mattermost-desktop-6.3.2-win-x64.msi", 125_181_952, "f468e53a41204dee816025772934b83416dee80077b3581daa81476d55efdad8")],
    ),
    (
        "mattermost/desktop",
        "v6.4.0",
        &[("mattermost-desktop-6.4.0-win-x64.msi", 132_722_688, "6e08729149e88091fa79bf29b41ba550f2727e89d6d4e7bc99e2ddc275d9b98b")],
    ),
    (
        "RocketChat/Rocket.Chat.Electron",
        "4.19.3",
        &[("rocketchat-4.19.3-win-x64.msi", 130_539_520, "bdf6b45087a25ee0ae84566c8e52530a976e758d4c12731ef9dd275e25a00060")],
    ),
    (
        "RocketChat/Rocket.Chat.Electron",
        "4.19.4",
        &[("rocketchat-4.19.4-win-x64.msi", 130_572_288, "b46341f68a4d01e546836e9c1e965234def5ed8334a5a0ce76b06358562b38d7")],
    ),
    ("zealdocs/zeal", "v0.9.1", &[("zeal-0.9.1-windows-x64.msi", 110_329_856, "cc6108100167637e60595c8c7372e2406ff5cb5d3954b40f130121e6d0fd20c9")]),
    ("zealdocs/zeal", "v0.9.2", &[("zeal-0.9.2-windows-x64.msi", 110_084_096, "53fe3efbe10e3119cc01727958e23519301c1d1a9ffc8294f6f70ec71a7539eb")]),
    (
        "Yubico/yubioath-flutter",
        "7.5.0",
        &[("yubico-authenticator-7.5.0-win-x64.msi", 21_700_608, "2a90a6ba3ce651baf58ffb9ca5a4e404b48daef1e0600089ae733dc58328d401")],
    ),
    (
        "Yubico/yubioath-flutter",
        "7.5.1",
        &[("yubico-authenticator-7.5.1-win-x64.msi", 21_909_504, "1412e29174f84eadfc3c5e38adbdbfc3a03c45ef7f183a0c51a8e1285c977e10")],
    ),
    (
        "blinkospace/blinko",
        "1.8.8",
        &[("Blinko_1.8.8_x64_en-US.msi", 13_520_896, "ca60ef29cf3024fa797d49536fb92e82ec79236a16c1a2459e63cd826e6105f1")],
    ),
    (
        "blinkospace/blinko",
        "1.8.9",
        &[("Blinko_1.8.9_x64_en-US.msi", 13_418_496, "68266faa344db84173fd1edbb7ed79a0154457b35dd2950ff6b268d6ecb0fe0c")],
    ),
    ("julyx10/lap", "v0.4.0", &[("Lap_0.4.0_x64_en-US.msi", 238_088_192, "e7955de955ac444d42cfa3ecc56935c9f6e7abe3cca6222937525a0a50def058")]),
    ("julyx10/lap", "v0.4.1", &[("Lap_0.4.1_x64_en-US.msi", 238_100_480, "402c6c678dea391c190746c301d342ee69648bb6ec0ccc03391648719748d30f")]),
    (
        "tranxuanthang/lrcget",
        "2.2.1",
        &[("LRCGET_2.2.1_x64_en-US.msi", 80_355_328, "14b610cca59cb16ab6e3ccaaff3278d43b89fb93b208ba2484330ab5e4c6c4c4")],
    ),
    (
        "tranxuanthang/lrcget",
        "2.2.2",
        &[("LRCGET_2.2.2_x64_en-US.msi", 80_347_136, "67dcea83ea0cecf20172839d4a1a95cab00867ad53c017870e3c95fec6292f77")],
    ),
    (
        "zhitongblog/solomd",
        "v5.4.5",
        &[("SoloMD_5.4.5_x64_en-US.msi", 15_257_600, "f6dad4003e57b7f469fa04f189b791a35419e067d69f6dbdc533bd5d7e8c5910")],
    ),
    (
        "zhitongblog/solomd",
        "v5.4.6",
        &[("SoloMD_5.4.6_x64_en-US.msi", 15_261_696, "ee80ed4ac828522dbd948a3e724a46ec867dd7a9278cbd790f711261a95d9b22")],
    ),
    (
        "nekename/OpenDeck",
        "v2.14.2",
        &[("OpenDeck_2.14.2_x64_en-US.msi", 34_385_920, "b19228e8930fc5ed2d310a297fe97847ad16b3b106eea6dd72ebe3adf8e59af5")],
    ),
    (
        "nekename/OpenDeck",
        "v2.14.3",
        &[("OpenDeck_2.14.3_x64_en-US.msi", 34_390_016, "27c601680724ac326c7a7ba102bd07eede97b19dd2f937d913db4eaf481f9828")],
    ),
    (
        "beekeeper-studio/beekeeper-studio",
        "v6.3.2",
        &[("Beekeeper-Studio-6.3.2.msi", 295_075_840, "f87f04462fffe9c2a27b3996de79cb3567e7459523e60ab101a98c5ec4812658")],
    ),
    (
        "beekeeper-studio/beekeeper-studio",
        "v6.3.3",
        &[("Beekeeper-Studio-6.3.3.msi", 294_379_520, "5863a9148289977ea6145a44c0132eaddb0e4aad54bc451ffd609218424b8903")],
    ),
    ("AIEraDev/Clypra", "v1.9.3", &[("Clypra_1.9.3_x64_en-US.msi", 95_731_712, "b2810029a17ca06a39fba16936678fa3d3c60a331c7a9cf1a069339e82666420")]),
    ("AIEraDev/Clypra", "v1.7.3", &[("Clypra_1.7.3_x64_en-US.msi", 95_244_288, "44ab37a1e4d7a2766e8afff14dccaf1da9c8e3847c620926e5bd38e2b83a3e28")]),
    ("AIEraDev/Clypra", "v1.7.4", &[("Clypra_1.7.4_x64_en-US.msi", 95_567_872, "0beec67e236d42dd92a961c8381df7a6b5c2ad1083553ba4d5db80756a9633c7")]),
    (
        "WalletWasabi/WalletWasabi",
        "v2.8.4",
        &[
            ("Wasabi-2.8.4.msi", 99_340_288, "fca2249f81eebdcdbe1e80587c22a679c43fcb80a729514531c30d1b1526290f"),
            ("Wasabi-2.8.4-arm64.dmg", 86_220_139, "46f24ff28bb85eea0494d54894db9e77a2e6ab8c3d30ff936fbe737de1952fbe"),
        ],
    ),
    (
        "WalletWasabi/WalletWasabi",
        "v2.8.5",
        &[
            ("Wasabi-2.8.5.msi", 98_742_272, "6070d58601a27411026afa488f67e4912f54eb97c73e935afe2a28722d6a89e9"),
            ("Wasabi-2.8.5-arm64.dmg", 86_198_915, "cae8d3022ada9fb0c28f91f55d82734d48ee3545c92b953564017dc63d1704de"),
        ],
    ),
    (
        "tonyantony300/dashbeam",
        "v0.7.1",
        &[("DashBeam_0.7.1_x64_en-US.msi", 15_818_752, "624477c2f237dbddfb5b1e04fd7e5e0bc6004e660543cf9e6377f44b9dc3f4b4")],
    ),
    (
        "tonyantony300/dashbeam",
        "v0.7.2",
        &[
            ("DashBeam_0.7.2_x64_en-US.msi", 15_388_672, "a6d28e153590117665745a92be03539476e41062da0d5b3ab9e89e10c05a31ac"),
            ("DashBeam_0.7.2_aarch64.dmg", 16_134_568, "49408eb03b539f6f776f8e984692f3bde533b5db409e870fa8567abeacf2e900"),
        ],
    ),
    (
        "SECHAK-AG/capptivo",
        "v1.0.3",
        &[("Capptivo_1.0.3_x64_en-US.msi", 120_619_008, "fb2345131452d441981fb693c96bf40e55af97bba128e09647d8681206149363")],
    ),
    (
        "SECHAK-AG/capptivo",
        "v1.0.4",
        &[("Capptivo_1.0.4_x64_en-US.msi", 82_460_672, "bba18d4d6739c9e8fb29757c7f3343d79fee4a4f445e597fd7f5364a4d11575f")],
    ),
    (
        "mcthesw/game-save-manager",
        "v1.6.0",
        &[("RGSM_1.6.0_x64_en-US.msi", 8_261_632, "acc248d239f7912ec267fd03df97d23cadaf38819e9779dc638c7262cb5de7e5")],
    ),
    (
        "mcthesw/game-save-manager",
        "v1.8.0",
        &[("RGSM_1.8.0_x64_en-US.msi", 12_746_752, "55a016a0c2ae6ce7106ea2140cb9d1097abeacd2b9f1c81c4615fc6aa4207449")],
    ),
    (
        "SimonSchubert/LinuxCommandLibrary",
        "v4.9.1",
        &[
            ("LinuxCommandLibrary-4.9.1-windows.msi", 65_485_381, "4d1f4c2ab1c0ec9bcf8b4ef2666848e6dba659e3a2e9c162533749caa704b8f3"),
            ("LinuxCommandLibrary-4.9.1-linux.AppImage", 66_611_704, "189731e69f296a8e93c8342b2d67f52bc5a4c143e6d7eafd5293f4f5ae5ce5dc"),
        ],
    ),
    (
        "SimonSchubert/LinuxCommandLibrary",
        "v4.9.2",
        &[
            ("LinuxCommandLibrary-4.9.2-windows.msi", 66_424_512, "c597eeab3fb8f5fbefcd030de226113f7a692520c8b49a868bdb02ad1285adaf"),
            ("LinuxCommandLibrary-4.9.2-linux.AppImage", 67_516_920, "ca89678b0cd43d946de2829b7d560d2265cbcb166d0f02f5d1d9353d17800ca7"),
        ],
    ),
    ("hsr88/mouzi", "v0.2.0", &[("Mouzi_0.2.0_x64_en-US.msi", 6_836_224, "47d7a7a43b1cfdc0a97f8338a1433c22096afa9dd26f0ea809b7c3dd47ff4283")]),
    ("hsr88/mouzi", "v0.2.1", &[("Mouzi_0.2.1_x64_en-US.msi", 6_848_512, "9234d12b468481fa2f8556732ca7996a8d03b0a8c1363d8be6854b9068e3ee88")]),
    ("HuLaSpark/HuLa", "v3.0.8", &[("HuLa_3.0.8_x64_zh-CN.msi", 35_237_888, "21360570949b9813b3d3318a12810ea08a6699915ef0a079ed9829ae7b4e6729")]),
    ("HuLaSpark/HuLa", "v3.0.9", &[("HuLa_3.0.9_x64_zh-CN.msi", 35_225_600, "4d6d962a88b3de30991fdf21f235a479155d8df2a763f64bf446d136817c2ff5")]),
    (
        "ifer47/markeron",
        "v2.49.0",
        &[("MarkerOn_2.49.0_x64_zh-CN.msi", 5_013_504, "c8f0a2820d3d2e3a48c87a28d18822bef7c97d9569b767bdfb9b25b4999c41e6")],
    ),
    (
        "ifer47/markeron",
        "v2.35.4",
        &[("MarkerOn_2.35.4_x64_zh-CN.msi", 4_747_264, "86f9d439e87e75920ec896dffcbda7eca755c7317d11b2b44e214a01aebba45e")],
    ),
    (
        "ifer47/markeron",
        "v2.35.5",
        &[("MarkerOn_2.35.5_x64_zh-CN.msi", 4_747_264, "55ce1bff9404ea5551e7baefed71f877bb53a82468b6ca8dd670ee99abb56e61")],
    ),
    ("yuxino/Mimi", "v1.7.10", &[("mimi_1.7.10_x64_en-US.msi", 5_455_872, "f8855fe157c09d13f7bd4a60c28e89c542948ae13471c86489358d2639f3fb71")]),
    ("yuxino/Mimi", "v1.7.11", &[("mimi_1.7.11_x64_en-US.msi", 5_459_968, "d34db871054ae93420ae252583170118d20ee81503fc83688450fb2b0310415a")]),
    (
        "codedogQBY/ReadAny",
        "v1.3.6",
        &[("ReadAny_1.3.6_x64_en-US.msi", 21_970_944, "cc32b35227430d44de37813f3b1dae0faae8e4b3efdbf6ef06288ffc415ade15")],
    ),
    (
        "codedogQBY/ReadAny",
        "v1.3.7",
        &[("ReadAny_1.3.7_x64_en-US.msi", 22_175_744, "95c8eafca0d3c57f9623a6ce60614479b217d7fa0b0832fb646e808a24b2adc5")],
    ),
    (
        "arpanghosh8453/open-dronelog",
        "3.3.3",
        &[("Open.DroneLog_3.3.3_x64_en-US.msi", 16_842_752, "7569de6e200d5d449adb7404c00681abaef874ca09a0058b6c2699528ec47a51")],
    ),
    (
        "arpanghosh8453/open-dronelog",
        "3.4.0",
        &[("Open.DroneLog_3.4.0_x64_en-US.msi", 17_829_888, "807df3cd90faf1c7aa9a2a3b30c547c08f32463ef0d1ce36ad8444938fa775ab")],
    ),
    (
        "koharu-rs/koharu",
        "0.102.1",
        &[("koharu_0.102.1_x64_en-US.msi", 240_660_480, "aa377a7383e5b184189a9a37a4d74f2f6705e1b74c7f6a2a82add26625eae7b5")],
    ),
    (
        "koharu-rs/koharu",
        "0.102.2",
        &[("koharu_0.102.2_x64_en-US.msi", 240_676_864, "b8eb2c6abdc0859e48b1891eccde33c19f1d6575f1fd554d3d79860149c06780")],
    ),
    ("oliverschwendener/ueli", "v9.29.0", &[("Ueli-9.29.0.msi", 171_053_056, "800c42a3cfcdb0a49e555706a2742982565d454bdd55118d4519956ac5c51547")]),
    ("oliverschwendener/ueli", "v9.29.1", &[("Ueli-9.29.1.msi", 198_361_088, "57a1020829a43817cc8103649ef7bc3d21fe319853309417d37bc2f33c3fb5a7")]),
    ("yjid/kensaku", "v1.0.19", &[("kensaku_1.0.19_x64_en-US.msi", 21_995_520, "edcbc2566d8f0a471ed13b957f7c9d814296a190e4dad2b0c9be14d28b43fdcc")]),
    ("yjid/kensaku", "v1.0.20", &[("kensaku_1.0.20_x64_en-US.msi", 22_020_096, "e2ee37753fd06a58505174fb2fe14d2fa94934f84813b1841ad485eb238364de")]),
    (
        "WilliamVenner/gmpublisher",
        "2.12.2",
        &[("gmpublisher_2.12.2_x64_en-US.msi", 7_065_600, "6e940ac70a04605543b9b2a08a0897b7bb56484ec4494ca4de196bc6fcb65589")],
    ),
    (
        "WilliamVenner/gmpublisher",
        "3.0.0",
        &[("gmpublisher_3.0.0_x64_en-US.msi", 6_795_264, "aedd49df741a1904098e9a16509d9fec598eb50919ceed2146a3d8ced1948bb8")],
    ),
    (
        "luckjiawei/frpc-desktop",
        "v2.0.2",
        &[("Frpc-Desktop_2.0.2_x64_en-US.msi", 6_975_488, "d8e27c71ed5884e913645ffc174d12811cf888c3f4e001f3446522cd439e941b")],
    ),
    (
        "luckjiawei/frpc-desktop",
        "v2.0.3",
        &[("Frpc-Desktop_2.0.3_x64_en-US.msi", 7_000_064, "52ac66cf41c98df84b9791bd89609fd2ef0709849e136cbfac81e433c652997b")],
    ),
    ("TigerVNC/tigervnc", "v1.15.0", &[("TigerVNC-1.15.0.dmg", 6751177, "e43877091f694558f003c2b0e686585c80ed19dd8c8280f0e9817a48b269176c")]),
    ("TigerVNC/tigervnc", "v1.16.0", &[("TigerVNC-1.16.0.dmg", 6844016, "40b67a1478b798eed07df54e23bd3975c91b7abb07497044f93fe9b20f63ed5d")]),
    ("LibrePCB/LibrePCB", "2.1.0", &[("librepcb-2.1.0-mac-arm64.dmg", 53353250, "c7dfd88604d62b88c93229a092f0f16816e6051d702005d7c5e7c2b31516efe7")]),
    ("LibrePCB/LibrePCB", "2.1.1", &[("librepcb-2.1.1-mac-arm64.dmg", 53368611, "d3050399256c0d15cf7e561ca52e09b59facc25801d5bdf56d2df643236e3206")]),
    (
        "rzru/nightingale",
        "v1.4.0",
        &[("Nightingale_1.4.0_x64_en-US.msi", 38_289_408, "b20a6d5efb4133bf50d5e58b1c53dd3daffdcd784ff68c8ac91d40277a67962f")],
    ),
    (
        "rzru/nightingale",
        "v1.4.1",
        &[("Nightingale_1.4.1_x64_en-US.msi", 38_293_504, "d986f6fa06799c605a14f2cb005e464ac79cf950ab31885467fa549b6a677885")],
    ),
    (
        "rzru/nightingale",
        "v1.5.0",
        &[("Nightingale_1.5.0_x64_en-US.msi", 38_391_808, "3f1ea88286ee6153b4609c2c2f838d5c3f5d7a8a93a30d756a03e09d5a91ccf4")],
    ),
    (
        "drl990114/MarkFlowy",
        "v1.4.0",
        &[("MarkFlowy_v1.4.0_x64.msi", 30_236_672, "5c18a5f2b19f4bc6e0706a395f961ea64182663d0cd9fff04e30b0feb1fbfd0c")],
    ),
    (
        "drl990114/MarkFlowy",
        "v1.4.1",
        &[("MarkFlowy_v1.4.1_x64.msi", 30_261_248, "ca480dfe0596c41cc53ac7311e735167f47d7e5a99b1cd7de88c57c272c9798d")],
    ),
    (
        "drl990114/MarkFlowy",
        "v1.4.2",
        &[("MarkFlowy_v1.4.2_x64.msi", 30_437_376, "d3fc00671d4e6c6c4ea291770d8aa9a573197c24a9c9ae8aa960ac0b8a6ae5db")],
    ),
    ("t8y2/dbx", "v0.6.75", &[("DBX_0.6.75_x64_en-US.msi", 45_740_032, "c5385dc84adc5a9766456b1b4b702be1e8c574453c874c03702c5141020bcf4b")]),
    ("t8y2/dbx", "v0.6.76", &[("DBX_0.6.76_x64_en-US.msi", 45_981_696, "84a2c83ccfc8e7dcc48f03bc4fea75c5b6fd38d8af388b1fa16d64899bbff1ad")]),
    ("t8y2/dbx", "v0.6.79", &[("DBX_0.6.79_x64_en-US.msi", 50_163_712, "58cb5ddbb7f3ba0766b8f730e26537bee6e31e06821e85e1501d315ecc3d3718")]),
    (
        "opengeos/GeoLibre",
        "v3.10.1",
        &[("GeoLibre.Desktop_3.10.1_x64_en-US.msi", 49_394_719, "c26fd300fc31ad097f20b7c7f8e887fd8d56df3a370d2b550a255f9b408efea5")],
    ),
    (
        "opengeos/GeoLibre",
        "v3.11.0",
        &[("GeoLibre.Desktop_3.11.0_x64_en-US.msi", 49_660_692, "a00f66c3c1250eec7db67cfc0dbf189ace5b79ba217b21cd6133133e61f209b4")],
    ),
    (
        "opengeos/GeoLibre",
        "v3.13.0",
        &[("GeoLibre.Desktop_3.13.0_x64_en-US.msi", 50_812_094, "6b6b4eb184b68690a8fd5e3ccf0b373f217b218ba1e5d0b15d47b76b7d24aa20")],
    ),
    (
        "wealthfolio/wealthfolio",
        "v3.13.0",
        &[("Wealthfolio_3.13.0_x64_en-US.msi", 65_478_656, "e7a7afd64359d7ea93a8c2407b5a075a2fba9e234d7d2414110d9c9024a7f174")],
    ),
    (
        "wealthfolio/wealthfolio",
        "v3.13.1",
        &[("Wealthfolio_3.13.1_x64_en-US.msi", 65_777_664, "cb836f2c9fe79bff8d9ee14cf78734038b5cdeaf3f2a4082edf03dd2bb444702")],
    ),
    (
        "owncloud/client",
        "v7.1.1",
        &[("ownCloud-7.1.1.19543.x64.msi", 39_407_616, "91520fe07de44348f5df258863c3b1d57686c451ee40341cd02504768e2b235a")],
    ),
    (
        "owncloud/client",
        "v7.2.0",
        &[("ownCloud-7.2.0.20063.x64.msi", 39_469_056, "633054823376fa1590ed467dc45e44ab8c70b3ea60004727b4849ef61eaa190c")],
    ),
];

/// The (repository, tag) pairs of the table of reviewed assets, in table order.
pub fn reviewed_table_pairs() -> impl Iterator<Item = (&'static str, &'static str)> {
    REVIEWED_RECEIPTS.iter().map(|&(repo, tag, _)| (repo, tag))
}

/// Every (repository, tag) that a receipt table of the core names: the reviewed assets, the Mac, Linux, setup and ZIP
/// receipts, the lot's packages, the Linux archives and the reviewed digests of `pending`. The release feed (#661) keeps
/// these releases whatever its window, so the check that looks for the oldest receipted version finds it.
/// Sorted, without duplicates.
pub fn receipt_tags() -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
    let mut found: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> = std::collections::BTreeMap::new();
    let mut add = |repo: &str, tag: &str| {
        found.entry(repo.to_string()).or_default().insert(tag.to_string());
    };
    for (repo, tag) in reviewed_table_pairs() {
        add(repo, tag);
    }
    for (tag, _) in ZOTERO_DMG_RECEIPTS {
        add("zotero/zotero", tag);
    }
    for receipt in crate::mac_receipts::RECEIPTS {
        add(receipt.repo, receipt.tag);
    }
    for receipt in crate::linux_receipts::RECEIPTS {
        add(receipt.repo, receipt.tag);
    }
    for receipt in crate::windows_setups::RECEIPTS {
        add(receipt.repo, receipt.tag);
    }
    for receipt in crate::windows_zips::RECEIPTS {
        add(receipt.repo, receipt.tag);
    }
    for (repo, tag) in crate::linux_lot::receipt_tags() {
        add(repo, tag);
    }
    for (repo, tag) in crate::archivi_linux::receipt_tags() {
        add(repo, tag);
    }
    for receipt in crate::pending::UMI_OCR_ARCHIVES.iter() {
        add(crate::curated::UMI_OCR.repo, receipt.tag);
    }
    for receipt in crate::pending::TERMIX_APPIMAGES.iter() {
        add(crate::curated::TERMIX.repo, receipt.tag);
    }
    found
}

fn reviewed_assets<'a>(repo: &'a str, tag: &'a str) -> impl Iterator<Item = Asset> + 'a {
    let receipts: &[(&str, u64, &str)] = if repo == "zotero/zotero" {
        ZOTERO_DMG_RECEIPTS.iter().find(|&&(reviewed, _)| reviewed == tag).map_or(&[], |(_, receipt)| std::slice::from_ref(receipt))
    } else {
        REVIEWED_RECEIPTS.iter().find(|&&(table_repo, table_tag, _)| table_repo == repo && table_tag == tag).map_or(&[], |&(_, _, assets)| assets)
    };
    let receipts = receipts
        .iter()
        .copied()
        .chain(crate::linux_receipts::for_release(repo, tag))
        .chain(crate::mac_receipts::for_release(repo, tag))
        .chain(crate::windows_zips::for_release(repo, tag))
        .chain(crate::windows_setups::for_release(repo, tag));
    receipts.filter_map(move |(name, size, sha256)| {
        let archive_url = match (repo, tag, name) {
            ("https://gitlab.com/wireshark/wireshark", "v4.6.10", "Wireshark 4.6.10.dmg") => {
                Some("https://www.wireshark.org/download/osx/all-versions/Wireshark%204.6.10.dmg")
            }
            ("https://gitlab.com/wireshark/wireshark", "v5.0.0", "Wireshark 5.0.0.dmg") => {
                Some("https://www.wireshark.org/download/osx/all-versions/Wireshark%205.0.0.dmg")
            }
            ("https://invent.kde.org/education/labplot", "v2.12.0", "labplot-2.12.0-arm64.dmg") => {
                Some("https://download.kde.org/Attic/labplot/labplot-2.12.0-arm64.dmg")
            }
            ("https://invent.kde.org/education/labplot", "v2.12.1", "labplot-2.12.1-arm64.dmg") => {
                Some("https://download.kde.org/stable/labplot/labplot-2.12.1-arm64.dmg")
            }
            ("https://invent.kde.org/multimedia/kid3", "v3.10.1", "kid3-3.10.1-Darwin-arm64.dmg") => {
                Some("https://sourceforge.net/projects/kid3/files/kid3/3.10.1/kid3-3.10.1-Darwin-arm64.dmg/download")
            }
            ("https://invent.kde.org/multimedia/kid3", "v3.10.2", "kid3-3.10.2-Darwin-arm64.dmg") => {
                Some("https://prdownloads.sourceforge.net/kid3/kid3-3.10.2-Darwin-arm64.dmg?download")
            }
            ("LibrePCB/LibrePCB", "2.1.0", "librepcb-2.1.0-mac-arm64.dmg") => {
                Some("https://download.librepcb.org/releases/2.1.0/librepcb-2.1.0-mac-arm64.dmg")
            }
            ("LibrePCB/LibrePCB", "2.1.1", "librepcb-2.1.1-mac-arm64.dmg") => {
                Some("https://download.librepcb.org/releases/2.1.1/librepcb-2.1.1-mac-arm64.dmg")
            }

            ("TigerVNC/tigervnc", "v1.15.0", "TigerVNC-1.15.0.dmg") => {
                Some("https://sourceforge.net/projects/tigervnc/files/stable/1.15.0/TigerVNC-1.15.0.dmg/download")
            }
            ("TigerVNC/tigervnc", "v1.16.0", "TigerVNC-1.16.0.dmg") => {
                Some("https://sourceforge.net/projects/tigervnc/files/stable/1.16.0/TigerVNC-1.16.0.dmg/download")
            }
            _ => None,
        };
        let url = if let Some(url) = archive_url {
            url.to_string()
        } else if repo == crate::curated::CALIBRE.repo {
            format!("{CALIBRE_DMG_URL}{}/{name}", tag.trim_start_matches('v'))
        } else if repo == crate::curated::AIONUI.repo || repo == crate::curated::SCUMMVM.repo {
            let base = if repo == crate::curated::AIONUI.repo { AIONUI_DMG_URL } else { SCUMMVM_DMG_URL };
            format!("{base}{}/{name}", tag.strip_prefix('v')?)
        } else if repo == crate::curated::OPENTTD.repo {
            format!("{OPENTTD_DMG_URL}{tag}/{name}")
        } else if repo == crate::curated::ZOTERO.repo {
            format!("{ZOTERO_DMG_URL}{tag}/{name}")
        } else if repo == crate::curated::BLENDER.repo {
            let (series, _) = tag.rsplit_once('.')?;
            format!("{BLENDER_DMG_URL}Blender{series}/{name}")
        } else if repo == crate::curated::VLC.repo {
            format!("{VLC_DMG_URL}{tag}/macosx/{name}")
        } else if repo == crate::curated::INKSCAPE.repo {
            format!("{INKSCAPE_DMG_URL}{name}")
        } else if repo == crate::curated::KDENLIVE.repo {
            let series = tag.rsplit_once('.').map_or(tag, |(series, _)| series);
            format!("{KDENLIVE_DMG_URL}{series}/macOS/{name}")
        } else if repo == crate::curated::KRITA.repo {
            format!("{KRITA_DMG_URL}{tag}/{name}")
        } else if repo == crate::curated::GIMP.repo {
            let (series, _) = tag.rsplit_once('.')?;
            format!("{GIMP_DMG_URL}v{series}/macos/{name}")
        } else if repo == crate::curated::ELEMENT.repo {
            format!("{ELEMENT_DMG_URL}{name}")
        } else if repo == crate::curated::FIREFOX.repo {
            format!("{FIREFOX_ARCHIVE_URL}{tag}/mac/en-US/Firefox%20{tag}.dmg")
        } else {
            format!("{}{tag}/{name}", download_prefix(repo))
        };
        Some(Asset { name: name.into(), size, url, sha256: Some(sha256.into()) })
    })
}

/// A release reconstructed from its tag and the published checksum manifest, when available.
pub fn release_from_sums(repo: &str, tag: &str, sums: &[(String, String)]) -> Release {
    let prefix = download_prefix(repo);
    let mut assets: Vec<Asset> = sums
        .iter()
        .map(|(hash, name)| Asset { name: name.clone(), size: 0, url: format!("{prefix}{tag}/{name}"), sha256: Some(hash.clone()) })
        .collect();
    for asset in reviewed_assets(repo, tag).chain(crate::mac_consent::known_asset(repo, tag)) {
        if let Some(existing) = assets.iter_mut().find(|existing| existing.name == asset.name) {
            *existing = asset;
        } else {
            assets.push(asset);
        }
    }
    let manifest = checksum_manifest_name(repo);
    assets.push(Asset { name: manifest.into(), size: 0, url: format!("{prefix}{tag}/{manifest}"), sha256: None });
    Release {
        tag: tag.to_string(),
        version: release_tag_version(repo, tag),
        name: tag.to_string(),
        published_at: None,
        html_url: format!("https://github.com/{repo}/releases/tag/{tag}"),
        notes: String::new(),
        prerelease: false,
        assets,
        newer_without_package: None,
        update_without_checksum: None,
    }
}

/// The tag in a `https://github.com/<repo>/releases/tag/<tag>` redirect target.
pub fn tag_from_redirect(location: &str, repo: &str) -> Option<String> {
    let rest = location.strip_prefix(&format!("https://github.com/{repo}/releases/tag/"))?;
    valid_tag(rest).then(|| rest.to_string())
}

/// A release tag we'd put in a URL, a file or the UI: up to 64 of `[A-Za-z0-9._+-]`, not
/// starting with a dot, so no separators, control or bidi characters and no `.`/`..`.
pub fn valid_tag(tag: &str) -> bool {
    tag.len() <= 64 && !tag.starts_with('.') && plain_name(tag)
}

/// Non-empty and only `[A-Za-z0-9._+-]`, the characters every Craft release tag and asset uses.
fn plain_name(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b))
}

/// Reads `sha256sum` output: `<hex>  <name>` (or `<hex> *<name>`) per line.
pub fn parse_sha256sums(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let (hash, rest) = line.trim().split_once(char::is_whitespace)?;
            let name = rest.trim_start().trim_start_matches('*');
            (is_hex64(hash) && valid_file_name(name)).then(|| (hash.to_ascii_lowercase(), name.to_string()))
        })
        .collect()
}

/// A bare file name we'd be willing to save: ASCII letters, digits, `._+-` and internal
/// spaces; no traversal, leading option/space/dot, trailing space/dot or Windows device name.
/// Native downloads additionally bind a spaced name to the release's exact asset receipt.
pub fn valid_file_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 200
        && !name.starts_with(['.', '-', ' '])
        && !name.ends_with(['.', ' '])
        && !name.contains("..")
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-+ ".contains(&b))
        && !windows_device(name)
}

fn windows_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().to_ascii_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || matches!(stem.as_bytes(), [b'C', b'O', b'M', b'1'..=b'9'] | [b'L', b'P', b'T', b'1'..=b'9'])
}

/// `s` cut to at most `max` bytes (on a char boundary) with an ellipsis, for text from a
/// release or the feed shown in the UI.
pub(crate) fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &s[..end])
}

#[cfg(test)]
mod tests {
    /// The feed keeps the releases that receipts name (#661): every table of receipts has its releases in the list, so a
    /// new table or a new receipt cannot be left out of the feed by forgetting it here.
    #[test]
    fn receipt_tags_name_the_releases_of_every_receipt_table() {
        let found = receipt_tags();
        let has = |repo: &str, tag: &str| found.get(repo).is_some_and(|tags| tags.contains(tag));
        for receipt in crate::mac_receipts::RECEIPTS {
            assert!(has(receipt.repo, receipt.tag), "mac receipt {} {}", receipt.repo, receipt.tag);
        }
        for receipt in crate::linux_receipts::RECEIPTS {
            assert!(has(receipt.repo, receipt.tag), "linux receipt {} {}", receipt.repo, receipt.tag);
        }
        for receipt in crate::windows_setups::RECEIPTS {
            assert!(has(receipt.repo, receipt.tag), "setup receipt {} {}", receipt.repo, receipt.tag);
        }
        for receipt in crate::windows_zips::RECEIPTS {
            assert!(has(receipt.repo, receipt.tag), "zip receipt {} {}", receipt.repo, receipt.tag);
        }
        for (repo, tag) in reviewed_table_pairs() {
            assert!(has(repo, tag), "reviewed asset {repo} {tag}");
        }
        for (tag, _) in ZOTERO_DMG_RECEIPTS {
            assert!(has("zotero/zotero", tag), "zotero receipt {tag}");
        }
        for receipt in crate::pending::UMI_OCR_ARCHIVES.iter() {
            assert!(has(crate::curated::UMI_OCR.repo, receipt.tag), "umi-ocr archive {}", receipt.tag);
        }
        for receipt in crate::pending::TERMIX_APPIMAGES.iter() {
            assert!(has(crate::curated::TERMIX.repo, receipt.tag), "termix appimage {}", receipt.tag);
        }
        // The lot and the Linux archives: every (app, tag) of their receipts, read through their own accessors.
        for recipe in crate::linux_lot::RECIPES {
            for receipt in crate::linux_lot::receipts_of(recipe.id) {
                assert!(has(recipe.repo, &receipt.tag), "lot receipt {} {}", recipe.id, receipt.tag);
            }
        }
        for (repo, tag) in crate::archivi_linux::receipt_tags() {
            assert!(has(repo, tag), "linux archive {repo} {tag}");
        }
        // The case that opened #661: Wordcraft's receipts are older than its newest ordinary releases.
        assert!(found.contains_key("storytold/wordcraft"), "wordcraft receipts");
    }

    use super::*;

    /// The year-and-month reading is for Cardinal's tags only: every other repository reads a tag as it did before
    /// (`v1.2.3`, `2024.10.1`, `0.5`, a pre-release), and a leading zero in the month is still no version there.
    #[test]
    fn duplicati_stable_tag_keeps_its_fourth_version_number() {
        let repo = crate::curated::DUPLICATI.repo;
        let old = release_tag_version(repo, "v2.4.1.1_stable_2026-11-25").unwrap();
        let new = release_tag_version(repo, "v2.4.1.2_stable_2026-11-30").unwrap();
        assert!(crate::version::is_update(&new, &old));
        assert_eq!(crate::version::label(&new), "2.4.1.2");
        for bad in ["v2.4.1.2_beta_2026-11-30", "v2.4.1.2_stable_2026-02-30", "v2.4.1_stable_2026-11-30"] {
            assert!(release_tag_version(repo, bad).is_none(), "{bad}");
        }
        assert!(release_tag_version("other/duplicati", "v2.4.1.2_stable_2026-11-30").is_none());
    }

    #[test]
    fn only_cardinals_tags_are_read_as_year_and_month() {
        for repo in ["someone/else", "oobabooga/textgen", "xushengfeng/eSearch"] {
            for tag in ["v1.2.3", "2024.10.1", "0.5", "1.0.0-beta.1", "v26.2", "26.2.0"] {
                assert_eq!(release_tag_version(repo, tag), version::parse(tag), "{repo} {tag}");
            }
            assert_eq!(release_tag_version(repo, "26.02"), None, "{repo} keeps refusing a leading zero");
        }
        assert_eq!(release_tag_version("DISTRHO/Cardinal", "26.02"), Some(Version::new(26, 2, 0)));
        assert_eq!(release_tag_version("DISTRHO/Cardinal", "26.2.0"), None);
    }

    #[test]
    fn furnace_tags_accept_three_components_and_keep_a_fourth_revision() {
        let repo = crate::curated::FURNACE.repo;
        let stable = release_tag_version(repo, "v0.6.8").unwrap();
        let revision = release_tag_version(repo, "v0.6.8.3").unwrap();
        assert_eq!(stable, Version::new(0, 6, 8));
        assert_eq!(release_tag_version(repo, "0.6.8"), Some(stable.clone()));
        assert!(version::is_update(&revision, &stable));
        assert_eq!(version::label(&revision), "0.6.8.3");
        for invalid in ["v0.6", "v0.6.8-beta", "v0.6.8+build", "v0.6.8.0"] {
            assert_eq!(release_tag_version(repo, invalid), None, "{invalid}");
        }
    }

    #[test]
    fn doop_cli_tags_cannot_replace_the_desktop_release() {
        let repo = crate::curated::DOOP.repo;
        assert_eq!(release_tag_version(repo, "desktop-v0.15.2"), Some(Version::new(0, 15, 2)));
        assert_eq!(release_tag_version(repo, "v0.17.0"), None);
        assert_eq!(release_tag_version("other/doop", "desktop-v0.15.2"), None);
    }

    /// #105: the stand-in for a release without a package here is the newest older stable release
    /// that has one, never a newer one or a beta, and it names the release it stands in for.
    #[test]
    fn a_stand_in_is_the_newest_older_stable_release_with_a_package() {
        let release = |tag: &str| Release { tag: tag.into(), version: version::parse(tag), prerelease: tag.contains('-'), ..Default::default() };
        let latest = release("v2026.11.12");
        let list = [release("v2026.11.13"), latest.clone(), release("v2026.11.12-beta.1"), release("v2026.11.10"), release("v2026.11.11")];
        let all = stand_in_with_package(&latest, &list, false, |_| true).unwrap();
        assert_eq!((all.tag.as_str(), all.newer_without_package.as_deref()), ("v2026.11.11", Some("2026.11.12")));
        let older = stand_in_with_package(&latest, &list, false, |r| r.tag != "v2026.11.11").unwrap();
        assert_eq!(older.tag, "v2026.11.10");
        assert_eq!(stand_in_with_package(&latest, &list, true, |r| r.prerelease).unwrap().tag, "v2026.11.12-beta.1");
        assert!(stand_in_with_package(&latest, &list, false, |r| r.tag == "v2026.11.13").is_none());
    }
    #[test]
    fn the_text_lot_apps_use_only_their_reviewed_apple_silicon_disk_images() {
        use crate::{Arch, Os, PackageKind, Platform, curated};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        for (app, tags, next) in [
            (curated::KOHARU, ["0.116.3", "0.117.0"], "0.118.0"),
            (curated::DOOP, ["desktop-v0.15.1", "desktop-v0.15.2"], "desktop-v0.15.3"),
            (curated::SOLOMD, ["v5.5.1", "v5.5.2"], "v5.5.3"),
            (curated::GEANY, ["2.0.0", "2.1.0"], "2.2.0"),
            (curated::FREAC, ["v1.1.6", "v1.1.7"], "v1.1.8"),
            (curated::JITSI_MEET, ["v2026.8.0", "v2026.10.0"], "v2026.11.0"),
            (curated::LOCALLY_UNCENSORED, ["v3.1.2", "v3.1.3"], "v3.1.4"),
        ] {
            // The chosen package and its kind, from the whole release (MSI and AppImage included).
            let select = |release: &Release, platform: Platform| {
                crate::platform::pick_asset(release, &[app.id], platform, platform.default_kinds()).map(|(asset, kind)| (asset.name.clone(), kind))
            };
            let mut reviewed = None;
            for tag in tags {
                let release = release_from_sums(app.repo, tag, &[]);
                let dmgs: Vec<_> = release.assets.iter().filter(|asset| asset.name.ends_with(".dmg")).collect();
                assert_eq!(dmgs.len(), 1, "{} {tag}", app.id);
                let dmg = dmgs[0].name.clone();
                assert_eq!(select(&release, mac), Some((dmg.clone(), PackageKind::Dmg)), "{} {tag}", app.id);
                assert_eq!(select(&release, Platform { arch: Arch::X64, ..mac }), None, "{} {tag}", app.id);
                let at = release.assets.iter().position(|asset| asset.name == dmg).unwrap();
                let mut untrusted = release.clone();
                untrusted.prerelease = true;
                assert_eq!(select(&untrusted, mac), None);
                for change in [
                    (|asset: &mut Asset| asset.size += 1) as fn(&mut Asset),
                    |asset| asset.sha256 = None,
                    |asset| asset.url = asset.url.replace(".dmg", "-x64.dmg"),
                    |asset| asset.name = asset.name.replace(".dmg", "-x64.dmg"),
                ] {
                    untrusted = release.clone();
                    change(&mut untrusted.assets[at]);
                    assert_eq!(select(&untrusted, mac), None, "{} {tag}", app.id);
                }
                reviewed = Some(release);
            }
            // The same file under the next tag is not a reviewed package.
            let mut later = reviewed.unwrap();
            let last = tags[1];
            later.tag = next.to_string();
            later.version = release_tag_version(app.repo, next);
            for asset in &mut later.assets {
                asset.url = asset.url.replace(&format!("/download/{last}/"), &format!("/download/{next}/"));
            }
            assert!(later.version.is_some(), "{next}");
            assert_eq!(select(&later, mac), None, "{}", app.id);
        }
    }

    #[test]
    fn pika_uses_only_the_reviewed_apple_silicon_disk_images() {
        use crate::{Arch, Os, PackageKind, Platform, curated::PIKA_COLOR};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let select = |release: &Release, platform: Platform| {
            crate::platform::pick_asset(release, &[PIKA_COLOR.id], platform, platform.default_kinds()).map(|(_, kind)| kind)
        };
        for tag in ["2.0.2", "2.0.3"] {
            let mut release = release_from_sums(PIKA_COLOR.repo, tag, &[]);
            assert_eq!(select(&release, mac), Some(PackageKind::Dmg));
            assert_eq!(select(&release, Platform { arch: Arch::X64, ..mac }), None);
            release.assets[0].sha256 = None;
            assert_eq!(select(&release, mac), None);
        }
        assert_eq!(select(&release_from_sums(PIKA_COLOR.repo, "2.0.4", &[]), mac), None);
    }

    #[test]
    fn logseq_db_selects_only_reviewed_database_edition_packages() {
        use crate::{Arch, Os, PackageKind, Platform, curated::LOGSEQ_DB};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let select = |release: &Release, platform: Platform| {
            crate::platform::pick_asset(release, &[LOGSEQ_DB.id], platform, platform.default_kinds()).map(|(_, kind)| kind)
        };
        for tag in ["2.0.1", "2.0.2"] {
            let mut release = release_from_sums(LOGSEQ_DB.repo, tag, &[]);
            assert_eq!(select(&release, mac), Some(PackageKind::Dmg));
            assert_eq!(select(&release, linux), (tag == "2.0.2").then_some(PackageKind::AppImage));
            assert_eq!(select(&release, Platform { arch: Arch::X64, ..mac }), None);
            assert_eq!(select(&release, Platform { arch: Arch::Arm64, ..linux }), None);
            assert_eq!(select(&release, Platform { os: Os::Windows, ..linux }), None);
            for asset in &mut release.assets {
                asset.sha256 = None;
            }
            assert_eq!(select(&release, mac), None);
            assert_eq!(select(&release, linux), None);
        }
        for tag in ["0.10.15", "2.0.3"] {
            let release = release_from_sums(LOGSEQ_DB.repo, tag, &[]);
            assert_eq!(select(&release, mac), None);
            assert_eq!(select(&release, linux), None);
        }
    }

    #[test]
    fn wwdc_uses_only_the_reviewed_apple_silicon_disk_images() {
        use crate::{Arch, Os, PackageKind, Platform, curated::WWDC};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let intel = Platform { arch: Arch::X64, ..mac };
        let select = |release: &Release, platform: Platform| {
            crate::platform::pick_asset(release, &[WWDC.id], platform, platform.default_kinds()).map(|(_, kind)| kind)
        };
        for (tag, version) in [("7.4.2", "7.4.2"), ("7.5", "7.5.0")] {
            let release = release_from_sums(WWDC.repo, tag, &[]);
            assert_eq!(release.version, Version::parse(version).ok());
            assert_eq!(select(&release, mac), Some(PackageKind::Dmg));
            assert_eq!(select(&release, intel), None);

            let mut changed = release.clone();
            changed.assets[0].sha256 = None;
            assert_eq!(select(&changed, mac), None);
            changed.assets[0] = release.assets[0].clone();
            changed.prerelease = true;
            assert_eq!(select(&changed, mac), None);
        }
        assert_eq!(select(&release_from_sums(WWDC.repo, "7.6", &[]), mac), None);
    }

    #[test]
    fn raspberry_pi_imager_macos_uses_only_the_reviewed_disk_images() {
        use crate::{Arch, Os, PackageKind, Platform, curated::RASPBERRY_PI_IMAGER};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let intel = Platform { arch: Arch::X64, ..mac };
        let select = |release: &Release, platform: Platform| {
            crate::platform::pick_asset(release, &[RASPBERRY_PI_IMAGER.id], platform, platform.default_kinds()).map(|(_, kind)| kind)
        };
        for tag in ["v2.0.11", "v2.0.12"] {
            let release = release_from_sums(RASPBERRY_PI_IMAGER.repo, tag, &[]);
            assert_eq!(select(&release, mac), Some(PackageKind::Dmg));
            assert_eq!(select(&release, intel), None);

            let mut changed = release.clone();
            changed.assets[0].size += 1;
            assert_eq!(select(&changed, mac), None);

            let mut prerelease = release;
            prerelease.prerelease = true;
            assert_eq!(select(&prerelease, mac), None);
        }
        assert_eq!(select(&release_from_sums(RASPBERRY_PI_IMAGER.repo, "v2.1.0", &[]), mac), None);
    }

    #[test]
    fn karing_requires_the_exact_reviewed_build_and_only_enables_arm64() {
        use crate::{Arch, Os, PackageKind, Platform, curated::KARING};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let pick = |release: &Release, platform| crate::platform::pick_asset(release, &[KARING.id], platform, &[PackageKind::Dmg]).is_some();
        let previous = release_from_sums(KARING.repo, "v1.2.26.2932", &[]);
        let mut current = release_from_sums(KARING.repo, "v1.2.26.2934", &[]);
        assert_eq!(previous.version_label(), "1.2.26.2932");
        assert_eq!(current.version_label(), "1.2.26.2934");
        assert!(version::is_update(current.version.as_ref().unwrap(), previous.version.as_ref().unwrap()));
        assert!(pick(&previous, mac) && pick(&current, mac));
        assert!(!pick(&current, Platform { arch: Arch::X64, ..mac }));
        assert!(!pick(&release_from_sums(KARING.repo, "v1.2.26.2933", &[]), mac));
        assert_eq!(release_tag_version("example/karing", "v1.2.26.2934"), None);
        assert_eq!(release_tag_version(KARING.repo, "v1.2.26"), None);
        current.version = previous.version;
        assert!(!pick(&current, mac));
    }

    #[test]
    fn meetingbar_uses_the_signed_bundle_version_for_the_reviewed_release() {
        use crate::{Arch, Os, PackageKind, Platform, curated::MEETINGBAR};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let pick = |release: &Release, platform| crate::platform::pick_asset(release, &[MEETINGBAR.id], platform, &[PackageKind::Dmg]).is_some();
        let previous = release_from_sums(MEETINGBAR.repo, "v4.11.6", &[]);
        let mut current = release_from_sums(MEETINGBAR.repo, "v5.0.0", &[]);
        assert_eq!(previous.version, Some(Version::new(4, 11, 6)));
        assert_eq!(current.version, Some(Version::new(5, 0, 1)));
        assert_eq!(release_tag_version("example/MeetingBar", "v5.0.0"), Some(Version::new(5, 0, 0)));
        assert!(pick(&previous, mac));
        assert!(pick(&current, mac));
        assert!(!pick(&current, Platform { arch: Arch::X64, ..mac }));
        assert!(!pick(&release_from_sums(MEETINGBAR.repo, "v5.0.1", &[]), mac));
        current.assets[0].sha256 = Some("0".repeat(64));
        assert!(!pick(&current, mac));
    }

    #[test]
    fn syncthing_macos_stable_uses_only_reviewed_apple_silicon_dmgs() {
        use crate::{Arch, Os, PackageKind, Platform, curated::SYNCTHING_MACOS, protocol::VersionTrack};

        let apple_silicon = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let intel = Platform { arch: Arch::X64, ..apple_silicon };
        let previous = release_from_sums(SYNCTHING_MACOS.repo, "v2.1.5-1", &[]);
        let current = release_from_sums(SYNCTHING_MACOS.repo, "v2.1.6-1", &[]);
        assert_eq!(choose_version_for(&[current.clone(), previous.clone()], &VersionTrack::Stable, false), Some(current.clone()));
        let choose =
            |release: &Release, platform| crate::platform::pick_asset(release, &[SYNCTHING_MACOS.id], platform, &[PackageKind::Dmg]).is_some();
        for mut release in [previous, current] {
            assert!(choose(&release, apple_silicon));
            assert!(!choose(&release, intel));
            release.assets[0].sha256 = None;
            assert!(!choose(&release, apple_silicon));
        }
        assert!(!choose(&release_from_sums(SYNCTHING_MACOS.repo, "v2.1.6-2", &[]), apple_silicon));
    }

    #[test]
    fn sigil_macos_accepts_only_the_reviewed_apple_silicon_archives() {
        use crate::{Arch, Os, PackageKind, Platform, curated::SIGIL};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let intel = Platform { arch: Arch::X64, ..mac };
        let choose = |release: &Release, platform: Platform| {
            crate::platform::pick_asset(release, &[SIGIL.id], platform, platform.default_kinds()).map(|(_, kind)| kind)
        };
        for tag in ["2.8.1", "2.8.6"] {
            let mut release = release_from_sums(SIGIL.repo, tag, &[]);
            assert_eq!(choose(&release, mac), Some(PackageKind::MacTarXz));
            assert_eq!(choose(&release, intel), None);
            release.prerelease = true;
            assert_eq!(choose(&release, mac), None);
            release.prerelease = false;
            release.assets.iter_mut().for_each(|asset| asset.sha256 = None);
            assert_eq!(choose(&release, mac), None);
        }
        assert_eq!(choose(&release_from_sums(SIGIL.repo, "2.8.7", &[]), mac), None);
    }

    #[test]
    fn ruffle_macos_uses_only_the_reviewed_arm64_archive() {
        use crate::{Arch, Os, PackageKind, Platform, curated::RUFFLE};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let intel = Platform { arch: Arch::X64, ..mac };
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let select = |release: &Release, platform: Platform| {
            crate::platform::pick_asset(release, &[RUFFLE.id], platform, platform.default_kinds()).map(|(_, kind)| kind)
        };
        for tag in ["v0.7.1", "v0.8.0"] {
            let mut release = release_from_sums(RUFFLE.repo, tag, &[]);
            assert_eq!(select(&release, mac), Some(PackageKind::MacTarGz));
            assert_eq!(select(&release, intel), None);
            assert_eq!(select(&release, linux), None);
            release.assets.iter_mut().filter(|asset| asset.name.ends_with("-macos-universal.tar.gz")).for_each(|asset| asset.size += 1);
            assert_eq!(select(&release, mac), None);
        }
        assert_eq!(select(&release_from_sums(RUFFLE.repo, "v0.8.1", &[]), mac), None);
    }

    #[test]
    fn github_release_resolves_only_reviewed_publisher_downloads() {
        for (app, tag, newer_tag, url, size) in [
            (crate::curated::AIONUI, "v2.2.2", "v2.2.3", "https://static.aionui.com/releases/2.2.2/AionUi-2.2.2-mac-arm64.dmg", 290_125_639),
            (
                crate::curated::SCUMMVM,
                "v2026.4.0",
                "v2026.5.0",
                "https://downloads.scummvm.org/frs/scummvm/2026.4.0/scummvm-2026.4.0-macosx.dmg",
                169_280_944,
            ),
        ] {
            let release = release_from_value(&serde_json::json!({"tag_name": tag, "assets": []}), app.repo).unwrap();
            let [asset] = release.assets.as_slice() else { panic!("expected one reviewed DMG") };
            assert_eq!(asset.url, url);
            assert_eq!(asset.size, size);
            assert!(qualified_mac_dmg_asset(&app, &release, asset));
            assert!(release_from_sums(app.repo, tag, &[]).assets.contains(asset));

            let newer = release_from_value(&serde_json::json!({"tag_name": newer_tag, "assets": []}), app.repo).unwrap();
            assert!(newer.assets.is_empty());
            assert!(!release_from_sums(app.repo, newer_tag, &[]).assets.iter().any(|asset| asset.name.ends_with(".dmg")));
        }
    }

    #[test]
    fn netnewswire_mac_pointer_rejects_ios_prereleases_and_mismatched_assets() {
        let address = "https://github.com/Ranchero-Software/NetNewsWire/releases/download/mac-7.3.1/NetNewsWire7.3.1.zip";
        let current = netnewswire_mac_release_from_download(address).unwrap();
        assert!(netnewswire_mac_asset(&current, &current.assets[0]));
        assert!(!netnewswire_mac_asset(&current, &Asset { size: 1, ..current.assets[0].clone() }));
        let history = netnewswire_mac_release_history(current);
        assert_eq!(history.iter().map(|release| release.tag.as_str()).collect::<Vec<_>>(), ["mac-7.3.1", "mac-7.3"]);
        assert_eq!(history[1].version_label(), "7.3.0");
        assert!(netnewswire_mac_release_from_download(&address.replace("mac-", "iOS-")).is_none());
        assert!(netnewswire_mac_release_from_download(&address.replace("7.3.1", "7.3.1b1")).is_none());
        assert!(netnewswire_mac_release_from_download(&address.replace("NetNewsWire7.3.1.zip", "NetNewsWire7.3.2.zip")).is_none());
        assert!(netnewswire_mac_release_from_download(&address.replace("github.com", "example.org")).is_none());
    }

    #[test]
    fn zotero_stable_redirect_is_canonical_and_never_qualifies_new_packages() {
        use crate::{Arch, Os, PackageKind, Platform, curated::ZOTERO, platform::pick_asset};

        let location = "https://download.zotero.org/client/release/10.0.9/Zotero-10.0.9.dmg";
        let stable = zotero_release(zotero_stable_version(location).unwrap());
        let history = zotero_release_history(stable.clone());
        assert_eq!(history.iter().map(|release| release.tag.as_str()).collect::<Vec<_>>(), ["10.0.9", "10.0.8"]);
        assert_eq!(stable.html_url, ZOTERO.releases_url());
        for invalid in [
            location.replace("https://", "http://"),
            location.replace("download.zotero.org", "download.zotero.org.example.com"),
            location.replace("10.0.9/", "10.0.9-beta/"),
            location.replace("10.0.9/", "10.0.09/"),
            location.replace("Zotero-10.0.9", "Zotero-10.0.8"),
            format!("{location}?tracking=1"),
            format!("{location}/../"),
        ] {
            assert!(zotero_stable_version(&invalid).is_none(), "{invalid}");
        }

        let arm = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let pick = |release: &Release, platform| pick_asset(release, &[ZOTERO.id], platform, &[PackageKind::Dmg]).map(|(asset, _)| asset.clone());
        assert_eq!(pick(&stable, arm).as_ref().map(|asset| asset.url.as_str()), Some(location));
        assert!(pick(&history[1], arm).is_some());
        assert!(pick(&stable, Platform { arch: Arch::X64, ..arm }).is_none());
        let mut changed = stable.clone();
        changed.assets[0].sha256 = Some("0".repeat(64));
        assert!(pick(&changed, arm).is_none());
        let mut changed = stable.clone();
        changed.assets[0].url = "https://example.org/Zotero-10.0.9.dmg".into();
        assert!(pick(&changed, arm).is_none());
        let mut changed = stable.clone();
        changed.assets[0].size -= 1;
        assert!(pick(&changed, arm).is_none());
        assert!(pick(&zotero_release(version::parse("10.0.10").unwrap()), arm).is_none());
        assert_eq!(zotero_release_history(history[1].clone()).len(), 1);
    }

    #[test]
    fn deeptutor_uses_only_reviewed_apple_silicon_packages() {
        use crate::{Arch, Os, PackageKind, Platform, curated::DEEPTUTOR, platform::pick_asset};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let pick = |release: &Release, platform| pick_asset(release, &[DEEPTUTOR.id], platform, &[PackageKind::Dmg]).map(|(asset, _)| asset.clone());
        for tag in ["v1.7.3", "v1.7.4"] {
            let expected = reviewed_assets(DEEPTUTOR.repo, tag).next().unwrap();
            let api = serde_json::json!({
                "tag_name": tag,
                "assets": [{"name": expected.name, "size": expected.size, "browser_download_url": expected.url}]
            });
            let release = parse_github_release(&api.to_string(), DEEPTUTOR.repo).unwrap();
            assert_eq!(pick(&release, mac), Some(expected.clone()));
            assert_eq!(pick(&release_from_sums(DEEPTUTOR.repo, tag, &[]), mac), Some(expected));
            assert_eq!(pick(&release, Platform { arch: Arch::X64, ..mac }), None);
            assert_eq!(pick(&release, Platform { os: Os::Linux, arch: Arch::X64 }), None);

            let mut wrong_digest = release.clone();
            wrong_digest.assets[0].sha256 = Some("0".repeat(64));
            assert_eq!(pick(&wrong_digest, mac), None);
            let mut wrong_origin = release;
            wrong_origin.assets[0].url = "https://mirror.example/download.dmg".into();
            assert_eq!(pick(&wrong_origin, mac), None);
        }
        let unknown = release_from_sums(DEEPTUTOR.repo, "v1.7.5", &[]);
        assert_eq!(pick(&unknown, mac), None);
    }

    #[test]
    fn openwork_uses_only_reviewed_public_apple_silicon_packages() {
        use crate::{Arch, Os, PackageKind, Platform, curated::OPENWORK_DESKTOP, platform::pick_asset};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        for tag in ["v0.18.72", "v0.18.73"] {
            let expected = reviewed_assets(OPENWORK_DESKTOP.repo, tag).next().unwrap();
            let api = serde_json::json!({
                "tag_name": tag,
                "assets": [{"name": expected.name, "size": expected.size, "browser_download_url": expected.url}]
            });
            let mut release = parse_github_release(&api.to_string(), OPENWORK_DESKTOP.repo).unwrap();
            let pick = |release: &Release, platform| {
                pick_asset(release, &[OPENWORK_DESKTOP.id], platform, &[PackageKind::Dmg]).map(|(asset, _)| asset.clone())
            };
            assert_eq!(pick(&release, mac), Some(expected.clone()));
            assert_eq!(pick(&release_from_sums(OPENWORK_DESKTOP.repo, tag, &[]), mac), Some(expected.clone()));
            assert_eq!(pick(&release, Platform { arch: Arch::X64, ..mac }), None);
            assert_eq!(pick(&release, Platform { os: Os::Linux, arch: Arch::X64 }), None);
            for edition in ["cloud", "enterprise"] {
                let mut other_edition = expected.clone();
                other_edition.name = expected.name.replacen("openwork-", &format!("openwork-{edition}-"), 1);
                other_edition.url = expected.url.replace(&expected.name, &other_edition.name);
                release.assets = vec![other_edition];
                assert_eq!(pick(&release, mac), None, "{edition}");
            }
        }
    }

    /// The 29 November lot (`docs/verification/cicli-linux-lotto-29nov`): each app offers only the
    /// AppImage whose name, size and SHA-256 are in `reviewed_assets`, on Linux x86_64, and no other
    /// system's rules moved.
    #[test]
    fn linux_lot_selects_only_reviewed_appimages() {
        use crate::{
            Arch,
            Os,
            PackageKind,
            Platform,
            curated::AIDER_DESK,
            curated::ATOMIC_CHAT,
            curated::BOLT_DIY,
            curated::KARING,
            curated::LINUX_COMMAND_LIBRARY,
            curated::LOCALAI,
            curated::LOCALLY_UNCENSORED,
            curated::OPENCLAW,
            curated::OPENHANDS_CANVAS,
            curated::OPENMAUSBOT,
            curated::RIZZO_PII,
            curated::WHISPERING,
            // LOT-IMPORTS-END
            platform::{pick_asset, recipe_platform_verified},
        };

        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        // (app, tags with a receipt, a later tag with none)
        for (app, tags, next) in [
            (LOCALAI, &["v5.0.1", "v5.1.0"][..], "v5.1.1"),
            (KARING, &["v1.2.26.2933", "v1.2.26.2934"][..], "v1.2.26.2935"),
            (WHISPERING, &["v7.9.0", "v7.10.0"][..], "v7.11.0"),
            (LOCALLY_UNCENSORED, &["v3.1.2", "v3.1.3"][..], "v3.1.4"),
            (AIDER_DESK, &["v0.92.0", "v0.93.0"][..], "v0.94.0"),
            (ATOMIC_CHAT, &["v2.4.7", "v2.5.2"][..], "v2.5.3"),
            (OPENMAUSBOT, &["v0.1.186", "v0.1.187"][..], "v0.1.188"),
            (OPENCLAW, &["v2026.11.11", "v2026.11.12"][..], "v2026.11.13"),
            (OPENHANDS_CANVAS, &["v1.45.0", "v1.46.0"][..], "v1.47.0"),
            (BOLT_DIY, &["v1.0.2", "v1.0.3"][..], "v1.0.4"),
            (RIZZO_PII, &["v2.1.0", "v2.2.0"][..], "v2.3.0"),
            (LINUX_COMMAND_LIBRARY, &["v4.9.1", "v4.9.2"][..], "v4.9.3"),
            // LOT-TABLE-END
        ] {
            assert!(linux_lot_appimage(&[app.id]) && recipe_platform_verified(&[app.id], linux));
            // bolt.diy and OpenHands got their identity with the lot: no other system counts them as verified.
            if [crate::curated::BOLT_DIY.id, crate::curated::OPENHANDS_CANVAS.id].contains(&app.id) {
                for other in [
                    Platform { os: Os::MacOs, arch: Arch::Arm64 },
                    Platform { os: Os::MacOs, arch: Arch::X64 },
                    Platform { os: Os::Windows, arch: Arch::Arm64 },
                    Platform { os: Os::Windows, arch: Arch::X64 },
                    Platform { os: Os::Linux, arch: Arch::Arm64 },
                ] {
                    assert!(!recipe_platform_verified(&[app.id], other), "{} on {other:?}", app.id);
                }
            }
            let pick =
                |release: &Release, platform| pick_asset(release, &[app.id], platform, &[PackageKind::AppImage]).map(|(asset, _)| asset.clone());
            for tag in tags {
                let expected = reviewed_assets(app.repo, tag).find(|asset| asset.name.ends_with(".AppImage")).unwrap();
                assert!(expected.size > 0 && is_hex64(expected.sha256.as_deref().unwrap()), "{tag}");
                let api = |size: u64| serde_json::json!({"tag_name": tag, "assets": [{"name": expected.name, "size": size, "browser_download_url": expected.url}]});
                let mut release = parse_github_release(&api(expected.size).to_string(), app.repo).unwrap();
                assert_eq!(pick(&release, linux), Some(expected.clone()), "{tag}");
                assert_eq!(pick(&release_from_sums(app.repo, tag, &[]), linux), Some(expected.clone()), "{tag}");
                // A file of another size, another hash or another name is not the reviewed one.
                let other_size = parse_github_release(&api(expected.size + 1).to_string(), app.repo).unwrap();
                assert_eq!(pick(&other_size, linux), None, "{tag}");
                let mut other_hash = release.clone();
                other_hash.assets[0].sha256 = Some("a".repeat(64));
                assert_eq!(pick(&other_hash, linux), None, "{tag}");
                let mut other_name = release.clone();
                other_name.assets[0].name = format!("x-{}", expected.name);
                assert_eq!(pick(&other_name, linux), None, "{tag}");
                assert_eq!(pick(&release, Platform { arch: Arch::Arm64, ..linux }), None, "{tag}");
                assert_eq!(pick(&release, Platform { os: Os::Windows, arch: Arch::X64 }), None, "{tag}");
                // No other system is offered the lot's AppImage, whatever package kinds it takes.
                for other in [
                    Platform { os: Os::MacOs, arch: Arch::Arm64 },
                    Platform { os: Os::MacOs, arch: Arch::X64 },
                    Platform { os: Os::Windows, arch: Arch::Arm64 },
                    Platform { os: Os::Windows, arch: Arch::X64 },
                    Platform { os: Os::Linux, arch: Arch::Arm64 },
                ] {
                    let offered = pick_asset(&release, &[app.id], other, other.download_kinds()).map(|(asset, _)| asset.name.clone());
                    assert_ne!(offered.as_deref(), Some(expected.name.as_str()), "{tag} on {other:?}");
                }
                release.prerelease = true;
                assert_eq!(pick(&release, linux), None, "{tag}");
            }
            assert_eq!(pick(&release_from_sums(app.repo, next, &[]), linux), None, "{next} has no receipt");
        }
    }

    /// The lot added AppImage receipts to arms that already held macOS and Windows receipts: every one of
    /// the older receipts of its eleven repositories is still there, with the same size and hash.
    #[test]
    fn the_lot_kept_the_macos_and_windows_receipts_of_the_arms_it_shares() {
        for (repo, tag, name, size, sha256) in [
            (
                "magiksoft/aider-desk",
                "v0.92.0",
                "aider-desk-0.92.0-macos-arm64.dmg",
                339_492_455,
                "9472c4afd8bbe5bb3b15f730e151090b7c2559d5398c8321d9ddf7c85aae6cc6",
            ),
            (
                "magiksoft/aider-desk",
                "v0.93.0",
                "aider-desk-0.93.0-macos-arm64.dmg",
                338_687_954,
                "b166d37fc423172df8f38e6b2af44baa216d470f82241b0fe8cb4af6c47b25a8",
            ),
            (
                "KaringX/karing",
                "v1.2.26.2932",
                "karing_1.2.26.2932_macos_universal.dmg",
                116_879_271,
                "3631628da559b802aebb8435431f2f0aa01da132cb2a87985abc636fcb4369fc",
            ),
            (
                "KaringX/karing",
                "v1.2.26.2934",
                "karing_1.2.26.2934_macos_universal.dmg",
                116_908_954,
                "eade8421f83695ce440709fb07a477995fa64ff0608e6180d6e4cca1bf7bc79e",
            ),
            (
                "Rizzo-AI-Academy/rizzo-pii",
                "v2.1.0",
                "Rizzo-PII-2.1.0-macOS-arm64.dmg",
                132_561_673,
                "f94fd21db84e9e355b9bd873c50686ead334e38bebed39ae6daf7f54c336dfe7",
            ),
            (
                "Rizzo-AI-Academy/rizzo-pii",
                "v2.2.0",
                "Rizzo-PII-2.2.0-macOS-arm64.dmg",
                197_183_674,
                "eb732c316dc5a60c84afe5a921162c7abb52575b3fb6e0aaf0c7902642c0e808",
            ),
            (
                "EpicenterHQ/epicenter",
                "v7.9.0",
                "Whispering_7.9.0_aarch64.dmg",
                15_206_641,
                "6a0e45d47ecdb2ada6afa8309914dd73c03db896fd153272e0891976867851c7",
            ),
            (
                "EpicenterHQ/epicenter",
                "v7.9.0",
                "Whispering_7.9.0_x64_en-US.msi",
                24_821_760,
                "1c3dca5caf1de50fc476aaab5b1303a971e7d99da856503ca1e86bcc673ab1ab",
            ),
            (
                "EpicenterHQ/epicenter",
                "v7.11.0",
                "Whispering_7.11.0_aarch64.dmg",
                15_606_745,
                "7c15883a5562e594633e2636db5abbc8197b8ae93c4714711bf802b531eaf2d0",
            ),
            (
                "EpicenterHQ/epicenter",
                "v7.11.0",
                "Whispering_7.11.0_x64_en-US.msi",
                23_764_992,
                "e6d56e8503334b5efe8451ccbde31f90505fbe657aa53f36736367e152cc6f9c",
            ),
            (
                "openclaw/openclaw",
                "v2026.11.9",
                "OpenClaw-2026.11.9-arm64.dmg",
                256_294_306,
                "b8583ed29e820ff9482839a73744d433c0530ba54019440c7faa6ff733f4f56f",
            ),
            (
                "openclaw/openclaw",
                "v2026.11.10",
                "OpenClaw-2026.11.10-arm64.dmg",
                248_813_181,
                "e4d6ceaae36a9198a1410f985682541dfa719229ec30c9ed1a791f824db12f1a",
            ),
            (
                "openclaw/openclaw",
                "v2026.11.11",
                "OpenClaw-2026.11.11-arm64.dmg",
                249_192_004,
                "7760af3411440d4003a57a155a8596e8fdc2e4e9d0a1aa836b031972ee5c5574",
            ),
            ("mudler/LocalAI", "v5.0.0", "LocalAI.dmg", 120_721_974, "f7df5384af6523406ff303153d4c8058215356547ce7721de724ef4664298c62"),
            ("mudler/LocalAI", "v5.0.1", "LocalAI.dmg", 120_740_780, "bb6099e29a45fe3d9dd6c74403f8020d9fb7cd03cc1d54145d4d82e6985f8c85"),
            ("mudler/LocalAI", "v5.1.0", "LocalAI.dmg", 120_789_395, "5d80bf4a9920702de714bf127c32059b4191d67e1f5060d2e044bdaf0214f6d0"),
            (
                "milind-soni/OpenMausBot",
                "v0.1.182",
                "OpenMausBot-0.1.182-arm64.dmg",
                329_009_773,
                "6bd04ed658c9e56d840106947ba5dea4af60f538ec60a9661f236c52ffce46cd",
            ),
            (
                "milind-soni/OpenMausBot",
                "v0.1.184",
                "OpenMausBot-0.1.184-arm64.dmg",
                329_203_649,
                "6382b1cb17860aae80fd71a2da1643ecff13266dad406d1aecbf61e950271a44",
            ),
            (
                "milind-soni/OpenMausBot",
                "v0.1.186",
                "OpenMausBot-0.1.186-arm64.dmg",
                329_025_867,
                "e6cdee8a2116bc768e098503994e8f1bdd7ab2e1fe604c1ce8f7adfd0cf548a3",
            ),
            (
                "AtomicBot-ai/Atomic-Chat",
                "v2.5.2",
                "Atomic.Chat_2.5.2_x64_en-US.msi",
                257_912_832,
                "050bad4e6cb44658a4e6470cf788b73fcf00e203cdd4690823820d33a7a87539",
            ),
            (
                "AtomicBot-ai/Atomic-Chat",
                "v2.4.7",
                "Atomic.Chat_2.4.7_x64_en-US.msi",
                257_335_296,
                "05d102bd063236e50c397e9ce7e8b39b1a22cab32701749df17d893922222d9d",
            ),
            (
                "PurpleDoubleD/locally-uncensored",
                "v3.1.3",
                "Locally.Uncensored_3.1.3_x64_en-US.msi",
                44_494_848,
                "77718f720ca23129289249711d5a469b9a24df912858ce621770e053df1f71df",
            ),
            (
                "PurpleDoubleD/locally-uncensored",
                "v3.1.2",
                "Locally.Uncensored_3.1.2_x64_en-US.msi",
                42_520_576,
                "628452287453eca1dfca74813ae3d460e940d8ad6206024cd8be87cdf38e37dd",
            ),
        ] {
            let found = reviewed_assets(repo, tag).find(|asset| asset.name == name);
            let found = found.unwrap_or_else(|| panic!("{repo} {tag} lost {name}"));
            assert_eq!((found.size, found.sha256.as_deref()), (size, Some(sha256)), "{repo} {tag} {name}");
        }
    }

    #[test]
    fn publisher_pairs_require_the_measured_package_and_official_release_page() {
        use crate::{
            Arch, Os, Platform,
            curated::{KID3, LABPLOT},
            platform::pick_asset,
        };
        let host = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        for (app, tags) in [(KID3, ["v3.10.1", "v3.10.2"]), (LABPLOT, ["v2.12.0", "v2.12.1"]), (crate::curated::WIRESHARK, ["v4.6.10", "v5.0.0"])] {
            let select = |rel: &Release| pick_asset(rel, &[app.id], host, host.default_kinds()).map(|(asset, _)| asset.clone());
            let matches_receipt = |rel: &Release| rel.assets.iter().any(|asset| qualified_mac_dmg_asset(&app, rel, asset));
            // LabPlot keeps its measured receipts, but the failed isolated cycle withdrew its Mac qualification (#427).
            assert_eq!(qualified_mac_dmg_recipe(&[app.id]).is_some(), app.id == KID3.id);
            for tag in tags {
                let expected = publisher_mac_release(app.repo, tag).unwrap();
                assert!(matches_receipt(&expected));
                assert_eq!(select(&expected).is_some(), app.id == KID3.id);
                assert!(!expected.html_url.contains("github.com"));
                for field in 0..5 {
                    let mut changed = expected.clone();
                    match field {
                        0 => changed.assets[0].size += 1,
                        1 => changed.assets[0].sha256 = Some("0".repeat(64)),
                        2 => changed.assets[0].url.push_str("?foreign=1"),
                        3 => changed.html_url.push_str("foreign"),
                        _ => changed.version = crate::version::parse("99.0.0"),
                    }
                    assert!(!matches_receipt(&changed), "{} {tag} {field}", app.id);
                    assert!(select(&changed).is_none(), "{} {tag} {field}", app.id);
                }
                let intel = Platform { arch: Arch::X64, ..host };
                assert!(pick_asset(&expected, &[app.id], intel, intel.default_kinds()).is_none());
            }
            for bad in ["1.6", "v1.6", "1.6.7-rc.1", "v1.6.7-rc.1", "v01.6.7", "1.6.7.0"] {
                assert!(publisher_mac_release(app.repo, bad).is_none());
            }
        }
        assert!(publisher_mac_release("own/foreign", "v1.6.7").is_none());
    }

    #[test]
    fn frpc_mac_pair_rejects_other_packages_and_preserves_existing_systems() {
        use crate::{
            Arch, Os, PackageKind, Platform,
            curated::FRPC_DESKTOP,
            platform::{pick_asset, recipe_platform_verified},
        };
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let select = |release: &Release| pick_asset(release, &[FRPC_DESKTOP.id], mac, mac.default_kinds()).map(|(asset, _)| asset.clone());
        for tag in ["v2.1.0", "v2.1.1"] {
            let release = release_from_sums(FRPC_DESKTOP.repo, tag, &[]);
            let expected = reviewed_assets(FRPC_DESKTOP.repo, tag).next().unwrap();
            assert_eq!(select(&release), Some(expected.clone()));
            for field in 0..5 {
                let mut changed = release.clone();
                match field {
                    0 => changed.assets[0].name = changed.assets[0].name.replace("universal", "aarch64"),
                    1 => changed.assets[0].url.push_str("?unreviewed"),
                    2 => changed.assets[0].size += 1,
                    3 => changed.assets[0].sha256 = Some("f".repeat(64)),
                    _ => changed.prerelease = true,
                }
                assert!(select(&changed).is_none());
            }
            let intel = Platform { arch: Arch::X64, ..mac };
            assert!(pick_asset(&release, &[FRPC_DESKTOP.id], intel, intel.default_kinds()).is_none());
        }
        assert!(recipe_platform_verified(&[FRPC_DESKTOP.id], mac));
        assert!(select(&release_from_sums(FRPC_DESKTOP.repo, "v2.1.2", &[])).is_none());
        for (host, kind) in
            [(Platform { os: Os::Windows, arch: Arch::X64 }, PackageKind::Msi), (Platform { os: Os::Linux, arch: Arch::X64 }, PackageKind::Deb)]
        {
            let mut release = release_from_sums(FRPC_DESKTOP.repo, "v2.0.3", &[]);
            release.assets.extend(crate::linux_lot::receipts(FRPC_DESKTOP.repo, "v2.0.3"));
            assert_eq!(
                pick_asset(&release, &[FRPC_DESKTOP.id], host, &[kind]).unwrap_or_else(|| panic!("missing {host:?}; assets {:?}", release.assets)).1,
                kind
            );
        }
    }

    #[test]
    fn frescobaldi_mac_pair_preserves_windows_and_rejects_unreviewed_packages() {
        use crate::{Arch, Os, PackageKind, Platform, curated::FRESCOBALDI, platform::pick_asset};
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        for tag in ["v4.0.5", "v4.0.7"] {
            let release = release_from_sums(FRESCOBALDI.repo, tag, &[]);
            let selected = pick_asset(&release, &[FRESCOBALDI.id], mac, mac.default_kinds()).unwrap();
            assert_eq!(selected.1, PackageKind::Dmg);
            let mut changed = release.clone();
            changed.assets.iter_mut().filter(|asset| asset.name.ends_with(".dmg")).for_each(|asset| asset.size += 1);
            assert!(pick_asset(&changed, &[FRESCOBALDI.id], mac, mac.default_kinds()).is_none());
            let intel = Platform { arch: Arch::X64, ..mac };
            assert!(pick_asset(&release, &[FRESCOBALDI.id], intel, intel.default_kinds()).is_none());
        }
        let current = release_from_sums(FRESCOBALDI.repo, "v4.0.7", &[]);
        assert_eq!(pick_asset(&current, &[FRESCOBALDI.id], windows, windows.default_kinds()).unwrap().1, PackageKind::Msi);
        let unreviewed = release_from_sums(FRESCOBALDI.repo, "v4.0.8", &[]);
        assert!(pick_asset(&unreviewed, &[FRESCOBALDI.id], mac, mac.default_kinds()).is_none());
    }

    #[test]
    fn tigervnc_mac_pair_rejects_changed_bytes_or_locations() {
        use crate::{Arch, Os, PackageKind, Platform, curated::TIGERVNC};
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let (app, before, current, next) = (TIGERVNC, "v1.15.0", "v1.16.0", "v1.16.2");
        assert!(release_tag_version(app.repo, before) < release_tag_version(app.repo, current));
        let pick = |release: &Release| crate::platform::pick_asset(release, &[app.id], mac, &[PackageKind::Dmg]).map(|(asset, _)| asset.clone());
        for tag in [before, current] {
            let expected = reviewed_assets(app.repo, tag).next().unwrap();
            let api =
                serde_json::json!({"tag_name": tag, "assets": [{"name":expected.name, "size":expected.size, "browser_download_url":expected.url}]});
            let parsed = parse_github_release(&api.to_string(), app.repo).unwrap();
            assert_eq!(pick(&parsed), Some(expected.clone()));
            let release = release_from_sums(app.repo, tag, &[]);
            assert_eq!(pick(&release), Some(expected));
            for field in [0, 1, 2] {
                let mut changed = release.clone();
                for asset in &mut changed.assets {
                    match field {
                        0 => asset.size += 1,
                        1 => asset.url.push_str("?unreviewed"),
                        _ => asset.sha256 = Some("f".repeat(64)),
                    }
                }
                assert!(pick(&changed).is_none());
            }
        }
        assert!(pick(&release_from_sums(app.repo, next, &[])).is_none());
    }

    #[test]
    fn librepcb_mac_pair_rejects_changed_bytes_or_locations() {
        use crate::{Arch, Os, PackageKind, Platform, curated::LIBREPCB};
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        for (app, before, current, next) in [(LIBREPCB, "2.1.0", "2.1.1", "2.1.2")] {
            assert!(release_tag_version(app.repo, before) < release_tag_version(app.repo, current));
            let pick = |release: &Release| crate::platform::pick_asset(release, &[app.id], mac, &[PackageKind::Dmg]).map(|(asset, _)| asset.clone());
            for tag in [before, current] {
                let expected = reviewed_assets(app.repo, tag).next().unwrap();
                let api = serde_json::json!({"tag_name": tag, "assets": [{"name":expected.name, "size":expected.size, "browser_download_url":expected.url}]});
                let parsed = parse_github_release(&api.to_string(), app.repo).unwrap();
                assert_eq!(pick(&parsed), Some(expected.clone()));
                let release = release_from_sums(app.repo, tag, &[]);
                assert_eq!(pick(&release), Some(expected));
                for field in [0, 1, 2] {
                    let mut changed = release.clone();
                    for asset in &mut changed.assets {
                        match field {
                            0 => asset.size += 1,
                            1 => asset.url.push_str("?unreviewed"),
                            _ => asset.sha256 = Some("f".repeat(64)),
                        }
                    }
                    assert!(pick(&changed).is_none());
                }
            }
            assert!(pick(&release_from_sums(app.repo, next, &[])).is_none());
        }
    }

    #[test]
    fn desktop_recipes_use_only_reviewed_apple_silicon_packages() {
        use crate::{
            Arch, Os, PackageKind, Platform,
            curated::{DBEAVER_CE, FREECAD, MUSESCORE, OPENMAUSBOT, ORCA_SLICER, PASEO, PRUSA_SLICER},
            platform::pick_asset,
        };

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        for (app, tags, next) in [
            (PASEO, &["v0.17.6", "v0.18.0"][..], "v0.18.1"),
            (FREECAD, &["1.1.3", "1.1.4"], "1.1.5"),
            (OPENMAUSBOT, &["v0.1.182", "v0.1.184", "v0.1.186"], "v0.1.185"),
            (MUSESCORE, &["v4.7.6", "v4.7.7"], "v4.7.8"),
            (ORCA_SLICER, &["v2.5.1", "v2.5.2", "v2.5.3"], "v2.5.4"),
            (DBEAVER_CE, &["26.2.5", "26.2.5.2"], "26.2.6"),
            (PRUSA_SLICER, &["version_2.9.6", "version_2.9.7"], "version_2.9.8"),
        ] {
            let pick = |release: &Release, platform| pick_asset(release, &[app.id], platform, &[PackageKind::Dmg]).map(|(asset, _)| asset.clone());
            for tag in tags {
                let expected = reviewed_assets(app.repo, tag).find(|asset| asset.name.ends_with(".dmg")).unwrap();
                let api = serde_json::json!({
                    "tag_name": tag,
                    "assets": [{"name": expected.name, "size": expected.size, "browser_download_url": expected.url}]
                });
                let mut release = parse_github_release(&api.to_string(), app.repo).unwrap();
                assert_eq!(pick(&release, mac), Some(expected.clone()));
                assert_eq!(pick(&release_from_sums(app.repo, tag, &[]), mac), Some(expected));
                assert_eq!(pick(&release, Platform { arch: Arch::X64, ..mac }), None);
                assert_eq!(pick(&release, Platform { os: Os::Linux, arch: Arch::X64 }), None);
                release.prerelease = true;
                assert_eq!(pick(&release, mac), None);
            }
            assert_eq!(pick(&release_from_sums(app.repo, next, &[]), mac), None);
        }
    }

    #[test]
    fn calibre_archive_has_only_reviewed_official_arm64_dmgs() {
        use crate::{Arch, Os, PackageKind, Platform, curated::CALIBRE, platform::pick_asset};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let pick = |release: &Release, platform| pick_asset(release, &[CALIBRE.id], platform, &[PackageKind::Dmg]).map(|(asset, _)| asset.clone());
        for tag in ["v9.18.0", "v9.19.0", "v9.20.0"] {
            let name = format!("calibre-{}.dmg", &tag[1..]);
            let api = serde_json::json!({"tag_name": tag, "assets": []});
            let release = parse_github_release(&api.to_string(), CALIBRE.repo).unwrap();
            let asset = pick(&release, mac).unwrap();
            assert_eq!(asset.name, name);
            assert_eq!(asset.url, format!("{CALIBRE_DMG_URL}{}/{name}", &tag[1..]));
            assert_eq!(pick(&release_from_sums(CALIBRE.repo, tag, &[]), mac), Some(asset.clone()));
            assert_eq!(pick(&release, Platform { arch: Arch::X64, ..mac }), None);
            assert_eq!(pick(&release, Platform { os: Os::Linux, arch: Arch::X64 }), None);
            assert!(parse_github_release(&api.to_string(), "mirror/calibre").unwrap().assets.is_empty());

            let mut changed = release.clone();
            changed.assets[0].url = changed.assets[0].url.replace(CALIBRE_DMG_URL, "https://mirror.example/");
            assert_eq!(pick(&changed, mac), None);
            let mut changed = release.clone();
            changed.assets[0].size += 1;
            assert_eq!(pick(&changed, mac), None);
            let mut changed = release.clone();
            changed.assets[0].sha256 = Some("0".repeat(64));
            assert_eq!(pick(&changed, mac), None);
            let mut changed = release.clone();
            changed.tag = if tag == "v9.20.0" { "v9.21.0" } else { "v9.20.0" }.into();
            assert_eq!(pick(&changed, mac), None);
            let mut changed = release;
            changed.prerelease = true;
            assert_eq!(pick(&changed, mac), None);
        }
        let unknown = parse_github_release(r#"{"tag_name":"v9.21.0","assets":[]}"#, CALIBRE.repo).unwrap();
        assert_eq!(pick(&unknown, mac), None);
    }
    #[test]
    fn anki_calendar_tags_select_only_reviewed_arm64_dmgs() {
        use crate::{Arch, Os, PackageKind, Platform, curated::ANKI, platform::pick_asset};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let pick = |release: &Release, platform| pick_asset(release, &[ANKI.id], platform, &[PackageKind::Dmg]).map(|(asset, _)| asset.name.clone());
        for (tag, patch) in [("26.09.3", 3), ("26.09.4", 4)] {
            let release = release_from_sums(ANKI.repo, tag, &[]);
            let name = format!("anki-{tag}-mac-apple.dmg");
            assert_eq!(release.version, Some(Version::new(26, 9, patch)));
            assert_eq!(pick(&release, mac), Some(name));
            assert_eq!(pick(&release, Platform { arch: Arch::X64, ..mac }), None);
            assert_eq!(pick(&release, Platform { os: Os::Linux, arch: Arch::X64 }), None);

            let mut changed = release.clone();
            changed.assets[0].name = changed.assets[0].name.replace("apple", "intel");
            assert_eq!(pick(&changed, mac), None);
            let mut changed = release.clone();
            changed.assets[0].size += 1;
            assert_eq!(pick(&changed, mac), None);
            let mut changed = release.clone();
            changed.assets[0].sha256 = Some("0".repeat(64));
            assert_eq!(pick(&changed, mac), None);
            let mut changed = release;
            changed.prerelease = true;
            assert_eq!(pick(&changed, mac), None);
            assert!(release_tag_version("other/publisher", tag).is_none());
        }
        assert_eq!(pick(&release_from_sums(ANKI.repo, "26.09.5", &[]), mac), None);
        assert!(anki_date_version("26.9.4").is_none());
        assert!(anki_date_version("26.13.4").is_none());
        assert!(anki_date_version("26.09.4-rc.1").is_none());
    }

    #[test]
    fn opencode_desktop_manifest_requires_current_stable_apple_silicon_dmg() {
        let name = "opencode-desktop-mac-arm64.dmg";
        let expected = crate::release::release_from_sums(crate::curated::OPENCODE.repo, "v2.4.2", &[]);
        let approved = &expected.assets[0];
        let linux_name = "opencode-desktop-linux-x86_64.AppImage";
        let linux = expected.assets.iter().find(|asset| asset.name == linux_name).unwrap();
        let fixture = serde_json::json!({
            "channel": "latest",
            "distribution": "opencode",
            "name": "desktop",
            "active": true,
            "version": "2.4.2",
            "metadata": {"files": {(name): {
                "size": approved.size,
                "sha256": approved.sha256,
                "url": format!("https://opencode.ai/files/bin/2.4.2/{name}"),
            }, (linux_name): {
                "size": linux.size,
                "sha256": linux.sha256,
                "url": format!("https://opencode.ai/files/bin/2.4.2/{linux_name}"),
            }}}
        });
        let parse = |value: &serde_json::Value| opencode_desktop_release(&serde_json::to_vec(value).unwrap());
        let release = parse(&fixture).unwrap();
        assert_eq!(release.tag, "v2.4.2");
        assert_eq!(&release.assets[0], approved);
        assert!(qualified_mac_dmg_asset(&crate::curated::OPENCODE, &release, approved));
        assert_eq!(&release.assets[1], linux);
        assert!(qualified_linux_appimage_asset(&crate::curated::OPENCODE, &release, linux));
        let mut invalid_linux = fixture.clone();
        invalid_linux["metadata"]["files"][linux_name]["url"] = serde_json::json!("https://elsewhere.example/download");
        assert_eq!(parse(&invalid_linux).unwrap().assets, vec![approved.clone()]);
        for (pointer, field) in [
            ("/channel", serde_json::json!("beta")),
            ("/distribution", serde_json::json!("other")),
            ("/name", serde_json::json!("cli")),
            ("/active", serde_json::json!(false)),
            ("/version", serde_json::json!("1.19.6")),
            ("/version", serde_json::json!("2.4.2-rc.1")),
            ("/version", serde_json::json!("2.4.2+1")),
            ("/metadata/files/opencode-desktop-mac-arm64.dmg/url", serde_json::json!("https://elsewhere.example/download")),
            ("/metadata/files/opencode-desktop-mac-arm64.dmg/sha256", serde_json::json!("invalid")),
            ("/metadata/files/opencode-desktop-mac-arm64.dmg/size", serde_json::json!(0)),
        ] {
            let mut changed = fixture.clone();
            *changed.pointer_mut(pointer).unwrap() = field;
            assert!(parse(&changed).is_none(), "{pointer}");
        }
    }

    const REPO: &str = "storytold/photocraft";

    #[test]
    fn generic_prerelease_updates_cannot_select_a_separate_nightly() {
        let json = r#"[
            {"tag_name":"v9.0.0-nightly.20261120","prerelease":true},
            {"tag_name":"v1.0.0-beta.1","prerelease":true},
            {"tag_name":"v0.9.0","prerelease":false}
        ]"#;
        let release = parse_github_release_list(json, "storytold/photocraft", true).unwrap().unwrap();
        assert!(!is_nightly(&release));
        assert_eq!(release.version, crate::version::parse("v1.0.0-beta.1"));
    }

    #[test]
    fn truncate_keeps_whole_characters() {
        assert_eq!(truncate("short", 10), "short");
        assert_eq!(truncate("abcdef", 3), "abc…");
        // `é` is two bytes: cutting at 2 would split it, so the cut backs off to 1.
        assert_eq!(truncate("aé", 2), "a…");
    }

    #[test]
    fn only_plain_https_links_pass() {
        assert!(safe_web_link("https://github.com/storytold/photocraft/releases/tag/v1"));
        for bad in [
            "http://example.com/",
            "javascript:alert(1)",
            "file:///C:/Windows/System32/calc.exe",
            "ms-msdt:/id",
            "https://",
            "https://user@evil.example/",
            "https://example.com/a b",
            "https://example.com/\nx",
            "https:///path",
            // Shell/cmd metacharacters: the WSL opener fallback shells out, so these must be
            // refused even inside an otherwise valid https URL (CWE-78).
            "https://example.com/a|calc",
            "https://example.com/p?x=1&y=2",
            "https://example.com/`id`",
            "https://example.com/$(whoami)",
            "https://example.com/a;b",
            "https://example.com/a>b",
            "https://example.com/%COMSPEC%",
            "https://example.com/%PATH%",
        ] {
            assert!(!safe_web_link(bad), "{bad:?}");
        }
    }
    const HASH: &str = "8a5edab282632443219e051e4ade2d1d5bbc671c781051bf1437897cbdfea0f1";

    fn api_json(url: &str) -> String {
        format!(
            r#"{{"tag_name":"v0.5.0","name":"PhotoCraft v0.5.0","html_url":"https://github.com/storytold/photocraft/releases/tag/v0.5.0",
            "published_at":"2026-10-08T14:52:50Z","prerelease":false,"body":"Notes",
            "assets":[{{"name":"photocraft-0.5.0-macos-universal.dmg","size":123,"browser_download_url":"{url}","digest":"sha256:{HASH}"}}]}}"#
        )
    }

    #[test]
    fn reads_the_latest_release() {
        let r = parse_github_release(
            &api_json("https://github.com/storytold/photocraft/releases/download/v0.5.0/photocraft-0.5.0-macos-universal.dmg"),
            REPO,
        )
        .unwrap();
        assert_eq!(r.version, Some(Version::new(0, 5, 0)));
        assert_eq!(r.name, "PhotoCraft v0.5.0");
        assert_eq!(r.published_at, Some(1_791_471_170));
        assert_eq!(r.assets.len(), 1);
        assert_eq!(r.assets[0].sha256.as_deref(), Some(HASH));
        assert_eq!(r.assets[0].size, 123);
    }

    #[test]
    fn github_spaced_asset_keeps_exact_official_name_and_encoded_url() {
        let name = "Own official disk image.dmg";
        let make = |suffix: &str| {
            let mut value: serde_json::Value = serde_json::from_str(&api_json("unused")).unwrap();
            value["assets"][0]["name"] = name.into();
            value["assets"][0]["browser_download_url"] = format!("{}v0.5.0/{suffix}", download_prefix(REPO)).into();
            parse_github_release(&value.to_string(), REPO).unwrap()
        };
        for suffix in [name, "Own%20official%20disk%20image.dmg"] {
            let parsed = make(suffix);
            assert_eq!(parsed.assets[0].name, name);
            assert_eq!(parsed.assets[0].sha256.as_deref(), Some(HASH));
            assert_eq!(parsed.assets[0].size, 123);
        }
        for suffix in [
            "own%20official%20disk%20image.dmg",
            "Own%2520official%2520disk%2520image.dmg",
            "../Own%20official%20disk%20image.dmg",
            "Own%20official%2fdisk%20image.dmg",
            "Own%20official%5cdisk%20image.dmg",
            "Own%20official%20disk%20image.dmg%20",
        ] {
            assert!(make(suffix).assets.is_empty(), "{suffix}");
        }
    }

    #[test]
    fn drops_downloads_that_point_elsewhere() {
        for url in ["https://evil.example/photocraft.dmg", "https://github.com/storytold/other/releases/download/v1/x.dmg", "javascript:alert(1)"] {
            let r = parse_github_release(&api_json(url), REPO).unwrap();
            assert!(r.assets.is_empty(), "{url}");
        }
        assert_eq!(parse_github_release(r#"{"message":"Not Found"}"#, REPO).unwrap_err(), "no releases yet");
        assert!(parse_github_release("<html>", REPO).is_err());
    }

    #[test]
    fn release_html_url_rejects_traversal_and_metacharacters() {
        let repo = "storytold/photocraft";
        assert_eq!(
            safe_release_html_url(repo, "https://github.com/storytold/photocraft/releases/tag/v1.0.0"),
            Some("https://github.com/storytold/photocraft/releases/tag/v1.0.0".to_string())
        );
        assert_eq!(
            safe_release_html_url(repo, "https://github.com/storytold/photocraft/releases"),
            Some("https://github.com/storytold/photocraft/releases".to_string())
        );
        for bad in [
            "https://github.com/storytold/photocraft/releases/../../attacker/repo/releases/tag/v1",
            "https://github.com/storytold/photocraft/releases/tag/v1/../../../attacker/repo",
            "https://github.com/storytold/photocraft/releases/tag/v1|calc.exe",
            "https://github.com/storytold/photocraft/releases/tag/v1%2f..%2f..",
            "https://github.com/storytold/photocraft/releases/tag/v1?x=1",
            "https://github.com/storytold/photocraft/releases/tag/v1#hash",
            "https://github.com/storytold/other/releases/tag/v1.0.0",
            "http://github.com/storytold/photocraft/releases/tag/v1",
        ] {
            assert!(safe_release_html_url(repo, bad).is_none(), "should reject: {bad}");
        }
    }

    #[test]
    fn selected_release_cannot_download_an_asset_from_a_different_tag() {
        let wrong_tag = "https://github.com/storytold/photocraft/releases/download/v9.0.0/photocraft-0.5.0-macos-universal.dmg";
        let r = parse_github_release(&api_json(wrong_tag), REPO).unwrap();
        assert!(r.assets.is_empty());
    }

    #[test]
    fn traversal_cannot_escape_the_repository() {
        // Raw-prefix matches but the interpreted path climbs into another repository (CWE-180).
        for url in [
            "https://github.com/storytold/photocraft/releases/download/../../../../attacker/repo/releases/download/v99/photocraft-99.0.0-linux-x86_64.AppImage",
            "https://github.com/storytold/photocraft/releases/download/v1/../../../attacker/repo/x.dmg",
            "https://github.com/storytold/photocraft/releases/download/./v1/x.dmg",
            "https://github.com/storytold/photocraft/releases/download/v1/sub/x.dmg",
            "https://github.com/storytold/photocraft/releases/download/v1%2f..%2f..%2fx.dmg",
            "https://github.com/storytold/photocraft/releases/download/v1/x%2fy.dmg",
        ] {
            let prefix = download_prefix(REPO);
            assert!(!download_url_under(url, &prefix), "{url}");
            let r = parse_github_release(&api_json(url), REPO).unwrap();
            assert!(r.assets.is_empty(), "{url}");
        }
        // A plain, confined download still passes.
        let prefix = download_prefix(REPO);
        assert!(download_url_under("https://github.com/storytold/photocraft/releases/download/v0.5.0/photocraft-0.5.0-macos-universal.dmg", &prefix));
    }

    #[test]
    fn version_choices_exclude_drafts_and_distinguish_nightly_from_betas() {
        let json = r#"[
            {"tag_name":"v0.8.0-nightly.20261028","prerelease":true,"draft":false,"assets":[]},
            {"tag_name":"v0.8.0-beta.1","prerelease":true,"draft":false,"assets":[]},
            {"tag_name":"v0.7.0","prerelease":false,"draft":false,"assets":[]},
            {"tag_name":"v0.9.0-nightly.20261029","prerelease":true,"draft":true,"assets":[]},
            {"tag_name":"not-a-version","prerelease":false,"draft":false,"assets":[]}]"#;
        let choices = parse_github_versions(json, REPO).unwrap();
        assert_eq!(choices.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["v0.8.0-nightly.20261028", "v0.8.0-beta.1", "v0.7.0"]);
        assert!(is_nightly(&choices[0]));
        assert!(!is_nightly(&choices[1]));
        assert!(!is_nightly(&choices[2]));
    }

    fn nightly_release(tag: &str, published_at: Option<i64>) -> Release {
        Release {
            tag: tag.into(),
            version: version::parse(tag),
            prerelease: true,
            published_at,
            assets: vec![Asset { name: "app.zip".into(), sha256: Some(HASH.into()), ..Default::default() }],
            ..Default::default()
        }
    }

    #[test]
    fn nightly_selection_requires_canonical_matching_tags_but_not_descriptor_shape() {
        use crate::protocol::VersionTrack;
        for tag in ["1.2.3-nightly", "v1.2.3-nightly.20261120.runA", "v1.2.3-nightly+build.02"] {
            let release = nightly_release(tag, None);
            assert_eq!(canonical_nightly_version(&release), release.version, "{tag}");
            assert_eq!(choose_version(&[release], &VersionTrack::Nightly).unwrap().tag, tag);
        }
        for tag in [
            " 1.2.3-nightly",
            "1.2.3-nightly ",
            "V1.2.3-nightly",
            "artcraft-v1.2.3-nightly",
            "v1.2-nightly",
            "v01.2.3-nightly",
            "v1.2.3-Nightly",
            "v1.2.3-beta.nightly",
            "v1.2.3-nightlyish",
            "v1.2.3",
        ] {
            let release = nightly_release(tag, None);
            assert!(canonical_nightly_version(&release).is_none(), "{tag}");
            assert!(choose_version(&[release], &VersionTrack::Nightly).is_none(), "{tag}");
        }
        let canonical = nightly_release("v1.2.3-nightly+build.a", None);
        let mut unmarked = canonical.clone();
        unmarked.prerelease = false;
        let mut missing_version = canonical.clone();
        missing_version.version = None;
        let mut mismatched_version = canonical.clone();
        mismatched_version.version = version::parse("v1.2.4-nightly+build.a");
        let mut mismatched_build = canonical;
        mismatched_build.version = version::parse("v1.2.3-nightly+build.b");
        for release in [unmarked, missing_version, mismatched_version, mismatched_build] {
            assert!(canonical_nightly_version(&release).is_none());
            assert!(choose_version(&[release], &VersionTrack::Nightly).is_none());
        }
    }

    #[test]
    fn later_publication_of_an_older_nightly_cannot_replace_a_newer_version() {
        use crate::protocol::VersionTrack;
        let older = nightly_release("v1.2.3-nightly.20261120.runA", Some(200));
        let newer = nightly_release("v1.3.0-nightly.20261119.runB", Some(100));
        let old_policy = [older.clone(), newer.clone()];
        assert_eq!(
            old_policy.iter().max_by_key(|release| release.published_at).unwrap().tag,
            older.tag,
            "the old publication-time policy selects the counterexample's older SemVer"
        );
        for list in [[older.clone(), newer.clone()], [newer.clone(), older]] {
            assert_eq!(choose_version(&list, &VersionTrack::Nightly).unwrap().tag, newer.tag);
        }
    }

    #[test]
    fn rerun_dates_and_opaque_ids_are_compared_only_as_semver_components() {
        use crate::protocol::VersionTrack;
        for (older, newer) in [
            // A rerun retains its original tag date even when it is published later.
            ("v1.2.3-nightly.20261119.run999", "v1.2.3-nightly.20261120.run1"),
            // Opaque alphanumeric IDs follow SemVer lexical order, not extracted integers.
            ("v1.2.3-nightly.20261120.run10", "v1.2.3-nightly.20261120.run9"),
            // Numeric components still follow SemVer numeric order, not raw tag order.
            ("v1.2.3-nightly.20261120.9", "v1.2.3-nightly.20261120.10"),
        ] {
            let older = nightly_release(older, Some(200));
            let newer = nightly_release(newer, None);
            for list in [[older.clone(), newer.clone()], [newer.clone(), older]] {
                assert_eq!(choose_version(&list, &VersionTrack::Nightly).unwrap().tag, newer.tag);
            }
        }
    }

    #[test]
    fn equal_nightly_precedence_prefers_smallest_tag_without_metadata_or_publication_ordering() {
        use crate::protocol::VersionTrack;
        for tags in [["v1.2.3-nightly+z", "v1.2.3-nightly+a"], ["v1.2.3-nightly+a", "v1.2.3-nightly"], ["v1.2.3-nightly", "1.2.3-nightly+z"]] {
            let larger_tag = nightly_release(tags[0], Some(200));
            let smaller_tag = nightly_release(tags[1], Some(100));
            for list in [[larger_tag.clone(), smaller_tag.clone()], [smaller_tag.clone(), larger_tag]] {
                assert_eq!(choose_version(&list, &VersionTrack::Nightly).unwrap().tag, smaller_tag.tag);
            }
        }
        let older = nightly_release("v1.2.3-nightly.9+z", Some(200));
        let newer = nightly_release("v1.2.3-nightly.10+a", Some(100));
        assert_eq!(choose_version(&[older, newer.clone()], &VersionTrack::Nightly).unwrap().tag, newer.tag);
    }

    #[test]
    fn ordinary_version_list_keeps_its_order_limit_beta_filtering_and_exact_pins() {
        use crate::protocol::VersionTrack;
        let mut items: Vec<_> = (0..105).map(|i| serde_json::json!({"tag_name": format!("v0.1.{i}"), "prerelease": false})).collect();
        items[0] = serde_json::json!({"tag_name": "v99.0.0-nightly", "prerelease": true});
        items[1] = serde_json::json!({"tag_name": "v9.0.0-beta.1", "prerelease": true});
        let json = serde_json::to_string(&items).unwrap();
        let list = parse_github_versions(&json, REPO).unwrap();
        assert_eq!(list.len(), 100);
        assert_eq!(list[0].tag, "v99.0.0-nightly");
        assert_eq!(list[99].tag, "v0.1.99");
        assert_eq!(choose_version(&list, &VersionTrack::Stable).unwrap().tag, "v0.1.99");
        // Pinned releases retain exact matching, with neither checksum nor Nightly fallback.
        assert_eq!(choose_version(&list, &VersionTrack::Pinned("v99.0.0-nightly".into())).unwrap().tag, "v99.0.0-nightly");
        assert_eq!(choose_version(&list, &VersionTrack::Pinned("v0.1.99".into())).unwrap().tag, "v0.1.99");
        assert!(choose_version(&list, &VersionTrack::Pinned("v0.1.100".into())).is_none());
        assert!(choose_version(&list, &VersionTrack::Pinned("0.1.99".into())).is_none());
        assert_eq!(parse_github_release_list(&json, REPO, false).unwrap().unwrap().tag, "v0.1.104");
        assert_eq!(parse_github_release_list(&json, REPO, true).unwrap().unwrap().tag, "v9.0.0-beta.1");
    }

    #[test]
    fn a_nightly_without_published_checksums_is_unavailable() {
        let mut nightly = Release {
            tag: "v1.1.0-nightly.20261028".into(),
            version: crate::version::parse("v1.1.0-nightly.20261028"),
            prerelease: true,
            ..Default::default()
        };
        nightly.assets.push(Asset { name: "app.zip".into(), size: 3, url: "https://example.invalid/app.zip".into(), sha256: None });
        assert!(choose_version(&[nightly], &crate::protocol::VersionTrack::Nightly).is_none());
    }

    #[test]
    fn selection_follows_nightly_or_pins_an_older_release_without_beta_fallback() {
        use crate::protocol::VersionTrack;
        let json = r#"[
            {"tag_name":"v0.8.0-nightly.20261028","prerelease":true,"published_at":"2026-10-28T10:00:00Z"},
            {"tag_name":"v0.8.0-beta.1","prerelease":true,"published_at":"2026-10-28T12:00:00Z"},
            {"tag_name":"v0.8.0-nightly.20261027","prerelease":true,"published_at":"2026-10-27T10:00:00Z"},
            {"tag_name":"v0.7.0","prerelease":false},
            {"tag_name":"v0.6.0","prerelease":false}]"#;
        let mut list = parse_github_versions(json, REPO).unwrap();
        for r in list.iter_mut().filter(|r| is_nightly(r)) {
            r.assets.push(Asset { name: "app.zip".into(), size: 3, url: "https://example.invalid/app.zip".into(), sha256: Some(HASH.into()) });
        }
        assert_eq!(choose_version(&list, &VersionTrack::Stable).unwrap().tag, "v0.7.0");
        assert_eq!(choose_version(&list, &VersionTrack::Nightly).unwrap().tag, "v0.8.0-nightly.20261028");
        assert_eq!(choose_version(&list, &VersionTrack::Pinned("v0.6.0".into())).unwrap().tag, "v0.6.0");
        assert!(choose_version(&list, &VersionTrack::Pinned("v9.0.0".into())).is_none());
        assert!(choose_version(&list[3..], &VersionTrack::Nightly).is_none());
    }

    #[test]
    fn list_picks_the_newest_stable_release() {
        let json = r#"[
            {"tag_name":"v0.6.0-rc.1","prerelease":false,"draft":false,"assets":[]},
            {"tag_name":"v0.5.1","prerelease":true,"draft":false,"assets":[]},
            {"tag_name":"v0.7.0","draft":true,"assets":[]},
            {"tag_name":"v0.5.0","prerelease":false,"draft":false,"assets":[]},
            {"tag_name":"v0.4.0","prerelease":false,"draft":false,"assets":[]}]"#;
        assert_eq!(parse_github_release_list(json, REPO, false).unwrap().unwrap().tag, "v0.5.0");
        assert_eq!(parse_github_release_list(json, REPO, true).unwrap().unwrap().tag, "v0.6.0-rc.1");
        assert_eq!(parse_github_release_list("[]", REPO, false).unwrap(), None);
    }

    #[test]
    fn reads_checksums_and_redirects() {
        let sums = parse_sha256sums(&format!("{HASH}  photocraft-0.5.0-macos-universal.dmg\n{HASH} *b.zip\nnot a line\n{HASH}  ../escape\n"));
        assert_eq!(sums, [(HASH.to_string(), "photocraft-0.5.0-macos-universal.dmg".to_string()), (HASH.to_string(), "b.zip".to_string())]);
        assert_eq!(tag_from_redirect("https://github.com/storytold/photocraft/releases/tag/v0.5.0", REPO).as_deref(), Some("v0.5.0"));
        assert_eq!(tag_from_redirect("https://github.com/storytold/photocraft/releases", REPO), None);
        assert_eq!(tag_from_redirect("https://evil/storytold/photocraft/releases/tag/v1", REPO), None);
        let r = release_from_sums(REPO, "v0.5.0", &sums);
        assert_eq!(r.assets[0].url, "https://github.com/storytold/photocraft/releases/download/v0.5.0/photocraft-0.5.0-macos-universal.dmg");
        assert_eq!(r.version, Some(Version::new(0, 5, 0)));
    }

    #[test]
    fn reviewed_package_survives_quota_free_discovery_without_a_sums_manifest() {
        let platform = crate::Platform { os: crate::Os::MacOs, arch: crate::Arch::Arm64 };
        let release = release_from_sums("cjpais/Handy", "v0.10.2", &[]);
        let (asset, _) = crate::platform::pick_asset(&release, &["handy"], platform, &[crate::PackageKind::Dmg]).unwrap();
        assert!(asset.sha256.is_some());
        for (repo, tag) in [("cjpais/Handy", "v0.10.3"), ("other/Handy", "v0.10.2")] {
            let release = release_from_sums(repo, tag, &[]);
            assert!(crate::platform::pick_asset(&release, &["handy"], platform, &[crate::PackageKind::Dmg]).is_none());
        }
        let intel = crate::Platform { os: crate::Os::MacOs, arch: crate::Arch::X64 };
        assert!(crate::platform::pick_asset(&release, &["handy"], intel, &[crate::PackageKind::Dmg]).is_none());
        let localsend = release_from_sums("localsend/localsend", "v1.19.0", &[]);
        let stems: Vec<_> = crate::curated::LOCALSEND.stems().collect();
        let linux = crate::Platform { os: crate::Os::Linux, arch: crate::Arch::X64 };
        let (image, _) = crate::platform::pick_asset(&localsend, &stems, linux, &[crate::PackageKind::AppImage]).unwrap();
        assert_eq!(image.size, 61_752_512);
        assert_eq!(image.sha256.as_deref(), Some("e72ce88383a32beec9701583c22e298037f7683f9590cea7b3a281f58c2ec2b3"));
        let (dmg, _) = crate::platform::pick_asset(&localsend, &stems, platform, &[crate::PackageKind::Dmg]).unwrap();
        assert_eq!(dmg.size, 52_878_051);
    }

    #[test]
    fn audacity_release_tag_is_parsed_for_the_official_repo() {
        let json = r#"{"tag_name":"Audacity-4.0.2"}"#;
        let official = parse_github_release(json, crate::curated::AUDACITY.repo).unwrap();
        assert_eq!(official.version, Some(Version::new(4, 0, 2)));
        assert_eq!(official.tag, "Audacity-4.0.2");
        assert!(parse_github_release(json, "example/audacity").unwrap().version.is_none());
    }

    #[test]
    fn utm_only_maps_the_reviewed_retag_to_a_stable_version() {
        let repo = crate::curated::UTM.repo;
        assert_eq!(release_tag_version(repo, "v5.0.9-2"), Some(Version::new(5, 0, 9)));
        assert!(!release_tag_version("example/UTM", "v5.0.9-2").unwrap().pre.is_empty());
        assert!(!release_tag_version(repo, "v5.0.10-2").unwrap().pre.is_empty());
    }

    #[test]
    fn file_names_cannot_escape() {
        for bad in [
            "",
            "..",
            "a/b",
            "a\\b",
            ".hidden",
            "c:x",
            "x\u{0}",
            "a%2e.msi",
            "a#b",
            "evil\u{202e}gpj.exe",
            "x.msi.",
            "CON",
            "nul.txt",
            "COM1.msi",
            "lpt9",
            "prn",
            "aux.log",
            "a".repeat(201).as_str(),
        ] {
            assert!(!valid_file_name(bad), "{bad:?}");
        }
        for good in [
            "photocraft-0.5.0-linux-x86_64.AppImage",
            "lightcraft_0.9.0_amd64.deb",
            "x-1.0+git.tar.gz",
            "console.zip",
            "COM10.txt",
            "COM0.msi",
            "lpt0",
            "Own official disk image.dmg",
        ] {
            assert!(valid_file_name(good), "{good:?}");
        }
    }

    #[test]
    fn spaced_file_names_keep_path_and_shell_boundaries() {
        assert!(valid_file_name("Wireshark 4.6.10.dmg"));
        assert!(valid_file_name("Wireshark 5.0.0.dmg"));
        for bad in ["a /b.dmg", "a \\b.dmg", "a ..b.dmg", "a\tb.dmg", "a\nb.dmg", "a\rb.dmg", "a\0b.dmg", "-a b.dmg", " a.dmg", "a.dmg ", "a b.dmg."]
        {
            assert!(!valid_file_name(bad), "{bad:?}");
        }
    }

    #[test]
    fn tags_are_plain() {
        for good in ["v0.6.0", "v1.0.0-beta.2", "nightly-2026-10-29", "v1+build.7"] {
            assert!(valid_tag(good), "{good:?}");
        }
        for bad in ["", ".", "..", ".v1", "v1/x", "v1\\x", "v1\nx", "v1\u{0}x", "v1\u{202e}", "v 1", "v1?x", "v".repeat(65).as_str()] {
            assert!(!valid_tag(bad), "{bad:?}");
        }
        let api = r#"{"tag_name": "v1\u202egpj", "html_url": "", "assets": []}"#;
        assert!(parse_github_release(api, REPO).is_err());
        let prefix = download_prefix(REPO);
        assert!(download_url_under(&format!("{prefix}v1/a.dmg"), &prefix));
        assert!(!download_url_under(&format!("{prefix}v1\u{202e}/a.dmg"), &prefix), "an odd tag in a download link");
        assert!(!download_url_under(&format!("{prefix}v1/a\u{202e}.dmg"), &prefix), "an odd name in a download link");
        assert_eq!(tag_from_redirect(&format!("https://github.com/{REPO}/releases/tag/v1\u{202e}"), REPO), None);
    }
    /// A pre-release is a beta or release candidate, never a Nightly, for every app: one without
    /// its own Nightly channel (a community app) as much as one with it.
    #[test]
    fn ordinary_prerelease_lookup_never_offers_a_nightly_for_any_app() {
        // Authored representative metadata; not a claim about live SolidCraft releases.
        let json = r#"[{"tag_name":"v2.0.0-dev.nightly.1","prerelease":true},{"tag_name":"v1.0.0-beta.1","prerelease":true},{"tag_name":"v0.9.0","prerelease":false}]"#;
        for id in ["solidcraft", "filmcraft", "photocraft"] {
            let repo = crate::CraftApp::by_id(id).unwrap().repo;
            assert_eq!(parse_github_release_list(json, repo, true).unwrap().unwrap().tag, "v1.0.0-beta.1", "{id}");
            assert_eq!(parse_github_release_list(json, repo, false).unwrap().unwrap().tag, "v0.9.0", "{id}");
        }
    }
    #[test]
    fn a_feed_repo_rename_or_a_missing_prerelease_flag_cannot_bring_photocraft_nightlies_back() {
        let app = crate::CraftApp::by_id("photocraft").unwrap();
        let feed =
            crate::feed::Feed::parse(r#"{"repo_renames":[{"old_name":"storytold/photocraft","new_name":"storytold/photocraft-studio"}]}"#).unwrap();
        let query = ReleaseQuery::for_app(app, feed.repo_for(app));
        assert_eq!(query.repo, "storytold/photocraft-studio");
        let flagged =
            r#"[{"tag_name":"v2.0.0-nightly.20261123.1.1.gabcdefabcdef","prerelease":true},{"tag_name":"v1.0.0-beta.1","prerelease":true}]"#;
        assert_eq!(parse_github_release_list(flagged, &query.repo, true).unwrap().unwrap().tag, "v1.0.0-beta.1");
        let unflagged = r#"[{"tag_name":"v2.0.0-nightly.20261123.1.1.gabcdefabcdef","prerelease":false},{"tag_name":"v1.0.0","prerelease":false}]"#;
        assert_eq!(parse_github_release_list(unflagged, app.repo, true).unwrap().unwrap().tag, "v1.0.0");
        // Any other repo leaves nightlies out of ordinary lookups too.
        assert_eq!(parse_github_release_list(flagged, "storytold/photocraft-studio", true).unwrap().unwrap().tag, "v1.0.0-beta.1");
    }
}
