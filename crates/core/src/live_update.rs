//! The update of a copy the launcher installed (#495): checked on the author's release, now, not by a list.
//!
//! A new install goes by a receipt or by a signed automatic check, which bind one release. A copy that
//! is already installed follows its author: the newer stable release is offered when its package passes,
//! at the moment of the update, the checks of an install:
//!
//! 1. the release is stable and strictly newer than the installed version (never an older one);
//! 2. the file is in the app's own release repository at its canonical download address, with a size and a
//!    published SHA-256 (the install then re-reads that digest from GitHub for this very file);
//! 3. the format is the installed copy's and one the launcher takes on this system, with the recipe it
//!    needs (a folder package or a system `.deb` only when the app has its recipe, as the install requires);
//! 4. it is the same line of package, for this system's architecture: the earlier package's name with the
//!    version replaced where the version is, or, for an AppImage or a disk image, the platform's own file of
//!    that version;
//! 5. the install itself runs the checks of an install: name, tag and version agree, the SHA-256 matches, and on a
//!    Mac the new package passes codesign and notarization and carries the team of the installed copy.
//!
//! Nothing is signed by the launcher and nothing is written: the entry that comes out is derived from the
//! release in memory, for this update only.

use crate::auto_check::{ArchiveShape, AutoCheck, AutoChecked, MacIdentity, Source};
use crate::platform::{Arch, Os, PackageKind, Platform};
use crate::release::{Asset, Release, download_prefix, is_hex64, valid_file_name};

/// The publisher package formats the native updater can apply on this platform.
fn supported(platform: Platform, kind: PackageKind) -> bool {
    match (platform.os, platform.arch) {
        (Os::Linux, arch) => {
            matches!(kind, PackageKind::AppImage | PackageKind::TarGz | PackageKind::Rpm | PackageKind::ArchPkg)
                || (arch == Arch::X64
                    && matches!(kind, PackageKind::TarGzFolder | PackageKind::Deb | PackageKind::TarXz | PackageKind::LinuxExecutable))
        }
        (Os::FreeBsd, _) => kind == PackageKind::TarGz,
        (Os::MacOs, _) => {
            matches!(kind, PackageKind::Dmg | PackageKind::MacZip | PackageKind::MacPkg | PackageKind::MacTarGz | PackageKind::MacTarXz)
        }
        (Os::Windows, Arch::X64) => matches!(kind, PackageKind::Msi | PackageKind::PortableZip | PackageKind::SetupExe),
        _ => false,
    }
}

/// The installed copy an update is asked for: the app's release repository and ids, the system, the version on the disk.
#[derive(Clone, Copy, Debug)]
pub struct Copy<'a> {
    pub repo: &'a str,
    pub stems: &'a [&'a str],
    pub platform: Platform,
    pub installed: Option<&'a crate::version::Version>,
}

/// The package of `release` an installed copy may be updated to.
#[derive(Debug)]
pub struct Live<'a> {
    pub asset: &'a Asset,
    pub kind: PackageKind,
    /// What an install of this package runs on: the earlier entry's shape and pins carried over, the
    /// release's tag, file, hash and size.
    pub entry: AutoCheck,
}

/// The version of a stable release, `None` for a pre-release or one with no version.
fn stable(release: &Release) -> Option<String> {
    let version = release.version.as_ref()?;
    (!release.prerelease && version.pre.is_empty() && version.build.is_empty()).then(|| version.to_string())
}

/// The package an installed copy came from: the run's check, or the newest receipt of the app's own recipe.
struct Earlier {
    tag: String,
    asset: String,
    kind: PackageKind,
    mac: Option<MacIdentity>,
    archive: Option<ArchiveShape>,
    scope: Option<String>,
}

/// The format a file name says on `platform`, when it is one an update follows.
fn kind_of(name: &str, platform: Platform) -> Option<PackageKind> {
    let lower = name.to_ascii_lowercase();
    let kind = match platform.os {
        Os::Windows if lower.ends_with(".msi") => PackageKind::Msi,
        Os::Windows if lower.ends_with(".zip") => PackageKind::PortableZip,
        Os::Windows if lower.ends_with(".exe") => PackageKind::SetupExe,
        Os::MacOs if lower.ends_with(".dmg") => PackageKind::Dmg,
        Os::MacOs if lower.ends_with(".zip") => PackageKind::MacZip,
        Os::MacOs if lower.ends_with(".pkg") => PackageKind::MacPkg,
        Os::MacOs if lower.ends_with(".tar.gz") => PackageKind::MacTarGz,
        Os::MacOs if lower.ends_with(".tar.xz") || lower.ends_with(".txz") => PackageKind::MacTarXz,
        Os::Linux if lower.ends_with(".appimage") => PackageKind::AppImage,
        Os::Linux if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") || lower.ends_with(".zip") => PackageKind::TarGzFolder,
        Os::Linux if lower.ends_with(".deb") => PackageKind::Deb,
        Os::Linux if lower.ends_with(".rpm") => PackageKind::Rpm,
        Os::Linux if lower.ends_with(".pkg.tar.zst") => PackageKind::ArchPkg,
        Os::Linux if lower.ends_with(".tar.xz") => PackageKind::TarXz,
        Os::FreeBsd if lower.ends_with(".tar.gz") => PackageKind::TarGz,
        _ => return None,
    };
    supported(platform, kind).then_some(kind)
}

/// The architectures a file name says it is built for, as words of the name (`x86_64` and `x86-64` read as `x64`).
fn arch_words(name: &str) -> Vec<Arch> {
    let lower = name.to_ascii_lowercase().replace("x86_64", "x64").replace("x86-64", "x64");
    let mut found = Vec::new();
    for word in lower.split(|c: char| !c.is_ascii_alphanumeric()) {
        let arch = match word {
            "x64" | "amd64" | "win64" => Arch::X64,
            "arm64" | "aarch64" => Arch::Arm64,
            "x86" | "i386" | "i686" | "ia32" | "win32" => Arch::X86,
            _ => continue,
        };
        if !found.contains(&arch) {
            found.push(arch);
        }
    }
    found
}

/// Whether a name nobody can read says, in words, the architecture of this system (or a universal build): the only unreadable
/// name that is taken. A name that says none, or one nobody can be sure of (`Silicon`, `AppleSilicon`, `Apple-Silicon`...), is not
/// guessed: the update is left to the person, with the link to the author's page. The system's own order of preference,
/// [`Platform::tokens`], decides which architectures it takes (Windows x64 also takes x86, a Mac only its own chip).
fn names_this_architecture(name: &str, platform: Platform) -> bool {
    let taken = |arch: Arch| {
        platform.tokens().iter().any(|token| {
            token
                .rsplit('-')
                .next()
                .is_some_and(|last| matches!((last, arch), ("x64" | "x86_64", Arch::X64) | ("arm64" | "aarch64", Arch::Arm64) | ("x86", Arch::X86)))
        })
    };
    if name.to_ascii_lowercase().contains("universal") {
        return true;
    }
    let words = arch_words(name);
    !words.is_empty() && words.iter().all(|arch| taken(*arch))
}

/// The file an install would take among `assets`: the one whose architecture token comes first in the system's own order of
/// preference (native before emulated), of a format in `allowed`. A name the launcher cannot read is taken only when it is the
/// only candidate there is (a setup program has no token to read).
fn preferred<'a>(
    assets: impl IntoIterator<Item = &'a Asset>,
    stems: &[&str],
    platform: Platform,
    allowed: &[PackageKind],
) -> Option<(&'a Asset, PackageKind)> {
    let mut read = Vec::new();
    let mut unread = Vec::new();
    for asset in assets {
        let parsed = crate::platform::parse_asset_name(&asset.name, stems);
        let Some(kind) = package_format(&asset.name, stems, platform, parsed.as_ref()).filter(|kind| allowed.contains(kind)) else { continue };
        match parsed {
            Some(name) => read.push((asset, kind, name)),
            None => unread.push((asset, kind)),
        }
    }
    for token in platform.tokens() {
        if let Some((asset, kind, _)) = read.iter().find(|(_, _, name)| name.token == *token) {
            return Some((asset, *kind));
        }
    }
    (read.is_empty() && unread.len() == 1).then(|| unread[0]).filter(|(asset, _)| names_this_architecture(&asset.name, platform))
}

/// The package the installed version or its platform's historical verification has a receipt for.
fn earlier_receipt(copy: &Copy<'_>, release: &Release, version: &str, allowed: &[PackageKind]) -> Option<Earlier> {
    let installed = copy.installed?;
    let old = installed.to_string();
    let tags = [release.tag.replace(version, &old), format!("v{old}"), old];
    let historical = crate::auto_check::names(copy.platform)
        .and_then(|(os, arch)| crate::verified_versions::bundled().get(os)?.get(arch))
        .and_then(|rows| copy.stems.iter().find_map(|id| rows.get(*id)));
    let tags = tags
        .into_iter()
        .filter(|tag| crate::release::release_tag_version(copy.repo, tag).as_ref() == Some(installed))
        .chain(historical.filter(|tag| crate::release::release_tag_version(copy.repo, tag).is_some()).cloned());
    for tag in tags {
        let assets = crate::release::reviewed_assets_of(copy.repo, &tag);
        if let Some((asset, kind)) = preferred(&assets, copy.stems, copy.platform, allowed) {
            return Some(Earlier { tag, asset: asset.name.clone(), kind, mac: None, archive: None, scope: None });
        }
    }
    None
}

/// The newest receipt of a reviewed recipe of Linux x64, by the version its tag reads as.
fn newest_receipt(repo: &str, receipts: Vec<(String, String)>) -> Option<(String, String)> {
    receipts
        .into_iter()
        .filter_map(|(tag, name)| crate::release::release_tag_version(repo, &tag).map(|version| (version, tag, name)))
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, tag, name)| (tag, name))
}

/// `Some(None)`: the app has an earlier package that offers nothing.
fn earlier(auto: &AutoChecked, copy: &Copy<'_>, release: &Release, version: &str, allowed: &[PackageKind]) -> Option<Option<Earlier>> {
    let (repo, stems, platform) = (copy.repo, copy.stems, copy.platform);
    let entry = crate::auto_check::entry_of(auto, stems, platform);
    // An entry with a rule this version lacks says nothing of its own: the app's recipe, if it has one, is used.
    if let Some(entry) = entry.filter(|entry| {
        allowed.contains(&entry.kind)
            && (entry.rule.is_none()
                || (entry.rule.as_deref() == Some(crate::standard::MAC_CMS_RULE) && crate::standard::installable(entry, platform)))
    }) {
        return Some(Some(Earlier {
            tag: entry.tag.clone(),
            asset: entry.asset.clone(),
            kind: entry.kind,
            mac: entry.mac.clone(),
            archive: entry.archive.clone(),
            scope: entry.scope.clone(),
        }));
    }
    if platform == (Platform { os: Os::Linux, arch: Arch::X64 }) {
        if let Some(recipe) = crate::archivi_linux::recipe(stems) {
            let receipts = recipe.receipts.iter().map(|r| (r.tag.to_string(), r.name.to_string())).collect();
            let (tag, asset) = newest_receipt(repo, receipts)?;
            return Some(Some(Earlier { tag, asset, kind: PackageKind::TarGzFolder, mac: None, archive: None, scope: None }));
        }
        if let Some(recipe) = crate::linux_lot::recipe(stems) {
            let (tag, asset) = newest_receipt(repo, crate::linux_lot::receipts_of(recipe.id).map(|r| (r.tag, r.name)).collect())?;
            return Some(Some(Earlier { tag, asset, kind: recipe.kind, mac: None, archive: None, scope: None }));
        }
    }
    if let Some(found) = earlier_receipt(copy, release, version, allowed) {
        return Some(Some(found));
    }
    entry.map(|_| None)
}

/// The earlier package's names for `version`: the old version replaced in all its places, or in one of them (a name can
/// carry the version twice and the author change only one), most replaced first.
fn renamed(repo: &str, earlier: &Earlier, version: &str) -> Vec<String> {
    let old = crate::release::release_tag_version(repo, &earlier.tag)
        .map_or_else(|| earlier.tag.trim_start_matches(['v', 'V']).to_string(), |parsed| parsed.to_string());
    let at: Vec<usize> = if old.is_empty() { Vec::new() } else { earlier.asset.match_indices(&old).map(|(i, _)| i).collect() };
    if at.is_empty() || at.len() > 4 {
        return vec![earlier.asset.clone()];
    }
    let mut names = Vec::new();
    for mask in (1u32..(1 << at.len())).rev() {
        let mut name = String::new();
        let mut last = 0;
        for (n, i) in at.iter().enumerate() {
            name.push_str(&earlier.asset[last..*i]);
            name.push_str(if mask & (1 << n) != 0 { version } else { &old });
            last = i + old.len();
        }
        name.push_str(&earlier.asset[last..]);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

fn package_format(name: &str, stems: &[&str], platform: Platform, parsed: Option<&crate::platform::AssetName>) -> Option<PackageKind> {
    let kind = kind_of(name, platform);
    if platform.os == Os::Linux {
        let folder_recipe = crate::archivi_linux::recipe(stems);
        if folder_recipe.is_some_and(|recipe| {
            kind == Some(PackageKind::TarXz)
                || (kind.is_none() && (name.to_ascii_lowercase().ends_with(".gz") || recipe.receipts.iter().any(|receipt| receipt.name == name)))
        }) {
            return Some(PackageKind::TarGzFolder);
        }
        if kind == Some(PackageKind::TarGzFolder) && parsed.is_some_and(|name| name.kind == PackageKind::TarGz) && folder_recipe.is_none() {
            return Some(PackageKind::TarGz);
        }
        if kind.is_none()
            && crate::linux_lot::recipe(stems).is_some_and(|recipe| recipe.kind == PackageKind::LinuxExecutable)
            && supported(platform, PackageKind::LinuxExecutable)
        {
            return Some(PackageKind::LinuxExecutable);
        }
    }
    kind
}

/// Whether a publisher asset can be considered for checksum resolution on this system,
/// including packages whose names use a publisher-specific convention.
pub fn has_supported_format(app: &crate::CraftApp, platform: Platform, asset: &Asset) -> bool {
    let stems: Vec<_> = app.stems().collect();
    let parsed = crate::platform::parse_asset_name(&asset.name, &stems);
    package_format(&asset.name, &stems, platform, parsed.as_ref()).is_some_and(|kind| app.installs(kind))
}

/// The checks 1 and 2: the file is the release's own, canonical, with a published hash and a size.
fn official(repo: &str, release: &Release, asset: &Asset) -> bool {
    canonical_asset(repo, release, asset) && asset.sha256.as_deref().is_some_and(is_hex64)
}

fn canonical_asset(repo: &str, release: &Release, asset: &Asset) -> bool {
    valid_file_name(&asset.name) && asset.size > 0 && asset.url == format!("{}{}/{}", download_prefix(repo), release.tag, asset.name)
}

/// Receipted Craft apps with a versioned package name can install a stable publisher release
/// after the automatic checks. The platform offer rule still applies to new installs.
pub fn verified_recipe_package<'a>(
    stems: &[&str],
    platform: Platform,
    release: &'a Release,
    kinds: &[PackageKind],
) -> Option<(&'a Asset, PackageKind)> {
    verified_recipe_candidate(stems, platform, release, kinds, |asset| asset.sha256.as_deref().is_some_and(is_hex64))
}

/// Whether the otherwise compatible stable package has no published hash.
pub fn verified_recipe_missing_checksum(stems: &[&str], platform: Platform, release: &Release, kinds: &[PackageKind]) -> bool {
    verified_recipe_candidate(stems, platform, release, kinds, |asset| asset.sha256.is_none()).is_some()
}

fn verified_recipe_candidate<'a>(
    stems: &[&str],
    platform: Platform,
    release: &'a Release,
    kinds: &[PackageKind],
    checksum: impl Fn(&Asset) -> bool,
) -> Option<(&'a Asset, PackageKind)> {
    let app = stems.iter().find_map(|id| crate::CraftApp::by_id(id))?;
    let repo = app.release_repository();
    if !crate::platform::official_craft_suite(stems) {
        return None;
    }
    let kind = match platform.os {
        Os::MacOs if app.mac_team.is_some() && crate::release::mac_receipt_repo(app.id) == Some(repo) => PackageKind::Dmg,
        Os::Linux if crate::release::linux_receipt_repo(app.id) == Some(repo) => PackageKind::AppImage,
        _ => return None,
    };
    if !kinds.contains(&kind) {
        return None;
    }
    let version = stable(release)?;
    // Historical releases retain their exact receipt requirements.
    let mac = crate::mac_receipts::RECEIPTS.iter().filter(|row| row.repo == repo && kind == PackageKind::Dmg).map(|row| row.tag);
    let linux = crate::linux_receipts::RECEIPTS.iter().filter(|row| row.repo == repo && kind == PackageKind::AppImage).map(|row| row.tag);
    let newest_reviewed = mac.chain(linux).filter_map(|tag| crate::release::release_tag_version(repo, tag)).max_by(crate::version::compare)?;
    if !release.version.as_ref().is_some_and(|candidate| crate::version::is_update(candidate, &newest_reviewed)) {
        return None;
    }
    if crate::release::release_tag_version(repo, &release.tag).as_ref() != release.version.as_ref() {
        return None;
    }
    let candidates: Vec<_> = release
        .assets
        .iter()
        .filter(|asset| canonical_asset(repo, release, asset) && checksum(asset))
        .filter_map(|asset| crate::platform::parse_asset_name(&asset.name, stems).map(|name| (asset, name)))
        .filter(|(_, name)| name.kind == kind && name.version == version)
        .collect();
    crate::platform::first_compatible_asset(&candidates, platform, &[kind])
}

// A publisher-specific name can change its suffix while retaining the same product prefix.
fn same_package_prefix(repo: &str, earlier: &Earlier, next: &str, version: &str) -> bool {
    let Some(old) = crate::release::release_tag_version(repo, &earlier.tag) else { return false };
    let prefix = |name: &str, version: &str| {
        let before = name.split_once(version)?.0;
        Some(before.trim_end_matches(['-', '_', '.', ' ']).to_ascii_lowercase())
    };
    prefix(&earlier.asset, &old.to_string()).zip(prefix(next, version)).is_some_and(|(previous, next)| !previous.is_empty() && previous == next)
}

fn same_archive_format(previous: &str, next: &str) -> bool {
    let previous = previous.to_ascii_lowercase();
    let next = next.to_ascii_lowercase();
    let extensions: &[&[&str]] = &[&[".zip"], &[".tar.xz"], &[".tar.gz", ".tgz"]];
    extensions.iter().all(|group| group.iter().any(|suffix| previous.ends_with(suffix)) == group.iter().any(|suffix| next.ends_with(suffix)))
}

/// Whether the recipe an install of `kind` needs is there.
fn recipe_present(copy: &Copy<'_>, kind: PackageKind) -> bool {
    match kind {
        PackageKind::TarGzFolder => copy.stems.iter().any(|id| crate::archivi_linux::recipe_of(id, copy.repo).is_some()),
        PackageKind::TarXz => copy.stems.iter().any(|id| crate::pending::archive_layout(id).is_some()),
        _ => true,
    }
}

/// The package of `release` an installed copy may be updated to. `auto` is the run's list of checks, whose entry for the app
/// (of any tag, expired or not) says its format, folder shape and pinned publisher; an app of a reviewed recipe goes by the
/// newest receipt of that recipe.
pub fn package<'a>(auto: &AutoChecked, copy: Copy<'_>, release: &'a Release, kinds: &[PackageKind]) -> Option<Live<'a>> {
    let version = stable(release)?;
    if crate::release::release_tag_version(copy.repo, &release.tag) != release.version {
        return None;
    }
    // Never an older release, nor the same one: only a version the installed copy can move up to.
    if !release.version.as_ref().zip(copy.installed).is_some_and(|(new, installed)| crate::version::is_update(new, installed)) {
        return None;
    }
    if copy.platform.os == Os::MacOs && copy.stems.iter().any(|id| crate::mac_consent::recipe_of(id, copy.repo).is_some()) {
        return None;
    }
    let allowed: Vec<PackageKind> = kinds.iter().copied().filter(|kind| supported(copy.platform, *kind)).collect();
    if allowed.is_empty() {
        return None;
    }
    let live = match earlier(auto, &copy, release, &version, &allowed) {
        Some(earlier) => {
            let earlier = earlier.filter(|earlier| allowed.contains(&earlier.kind))?;
            let eligible = |asset: &&Asset| {
                let parsed = crate::platform::parse_asset_name(&asset.name, copy.stems);
                official(copy.repo, release, asset)
                    && package_format(&asset.name, copy.stems, copy.platform, parsed.as_ref()) == Some(earlier.kind)
                    && (earlier.kind != PackageKind::TarGzFolder || same_archive_format(&earlier.asset, &asset.name))
                    && parsed.is_none_or(|name| crate::version::parse(&name.version) == release.version)
            };
            let asset = renamed(copy.repo, &earlier, &version)
                .into_iter()
                .find_map(|name| release.assets.iter().filter(eligible).find(|asset| asset.name == name))
                .or_else(|| {
                    let candidates = release.assets.iter().filter(eligible).filter(|asset| {
                        crate::platform::parse_asset_name(&asset.name, copy.stems).is_some()
                            || earlier.kind != PackageKind::LinuxExecutable && same_package_prefix(copy.repo, &earlier, &asset.name, &version)
                    });
                    preferred(candidates, copy.stems, copy.platform, &[earlier.kind]).map(|(asset, _)| asset)
                })?;
            let mut live = derived(release, asset, earlier.kind, earlier.mac, earlier.archive);
            live.entry.scope = earlier.scope;
            live
        }
        None => {
            // No earlier package: only what needs nothing pinned beyond the app's recipe, read from the platform's own name.
            let generic = if copy.platform.os == Os::MacOs { PackageKind::Dmg } else { PackageKind::AppImage };
            if !allowed.contains(&generic) {
                return None;
            }
            let parsed: Vec<_> = release
                .assets
                .iter()
                .filter(|asset| official(copy.repo, release, asset))
                .filter_map(|asset| crate::platform::parse_asset_name(&asset.name, copy.stems).map(|name| (asset, name)))
                .filter(|(_, name)| name.kind == generic && name.version == version)
                .collect();
            let (asset, _) = crate::platform::first_compatible_asset(&parsed, copy.platform, &[generic])?;
            derived(release, asset, generic, None, None)
        }
    };
    recipe_present(&copy, live.kind).then_some(live)
}

fn derived<'a>(release: &Release, asset: &'a Asset, kind: PackageKind, mac: Option<MacIdentity>, archive: Option<ArchiveShape>) -> Live<'a> {
    Live {
        asset,
        kind,
        entry: AutoCheck {
            date: String::new(),
            tag: release.tag.clone(),
            asset: asset.name.clone(),
            kind,
            sha256: asset.sha256.clone().unwrap_or_default(),
            size: asset.size,
            source: Source::Digest,
            url: None,
            scope: None,
            file_version: None,
            sample: false,
            mac,
            rule: None,
            archive,
            expired: false,
        },
    }
}

/// Whether `asset` is the package [`package`] finds in `release`: what an install of an update re-asks.
pub fn accepts(auto: &AutoChecked, copy: Copy<'_>, release: &Release, asset: &Asset, kind: PackageKind) -> bool {
    package(auto, copy, release, &[kind]).is_some_and(|live| live.asset == asset && live.kind == kind)
}

/// Whether GitHub's own answer for the release (`json`, the API's release by tag) publishes `asset`'s SHA-256 as the one in hand:
/// the digest the download is checked against is GitHub's for this very file, not one a feed wrote.
pub fn digest_is_published(json: &str, repo: &str, asset: &Asset) -> bool {
    let Ok(published) = crate::release::parse_github_release(json, repo) else { return false };
    asset.sha256.as_deref().is_some_and(is_hex64)
        && published
            .assets
            .iter()
            .any(|found| found.name == asset.name && found.url == asset.url && found.sha256.is_some() && found.sha256 == asset.sha256)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    static OLD: std::sync::LazyLock<crate::version::Version> = std::sync::LazyLock::new(|| crate::version::parse("0.0.1").unwrap());
    const REPO: &str = "alice/alpha";
    const LINUX: Platform = Platform { os: Os::Linux, arch: Arch::X64 };

    fn asset(tag: &str, name: &str, sha: Option<&str>) -> Asset {
        Asset { name: name.into(), size: 10, url: format!("{}{tag}/{name}", download_prefix(REPO)), sha256: sha.map(str::to_string) }
    }

    fn release(tag: &str, assets: Vec<Asset>) -> Release {
        Release { tag: tag.into(), version: crate::version::parse(tag), assets, ..Default::default() }
    }

    fn list(kind: PackageKind, tag: &str, name: &str) -> AutoChecked {
        let entry = AutoCheck {
            date: "2026-01-01".into(),
            tag: tag.into(),
            asset: name.into(),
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
            expired: true,
        };
        BTreeMap::from([("linux".to_string(), BTreeMap::from([("x64".to_string(), BTreeMap::from([("alpha".to_string(), entry)]))]))])
    }

    fn pick(auto: &AutoChecked, release: &Release) -> Option<String> {
        package(auto, Copy { repo: REPO, stems: &["alpha"], platform: LINUX, installed: Some(&OLD) }, release, &[PackageKind::AppImage])
            .map(|live| live.asset.name.clone())
    }

    #[test]
    fn a_newer_release_follows_an_expired_check_bound_to_an_older_tag() {
        let auto = list(PackageKind::AppImage, "v1.0.0", "Alpha_1.0.0_amd64.AppImage");
        let new = release("v1.1.0", vec![asset("v1.1.0", "Alpha_1.1.0_amd64.AppImage", Some(&"b".repeat(64)))]);
        assert_eq!(pick(&auto, &new).as_deref(), Some("Alpha_1.1.0_amd64.AppImage"));
        let live =
            package(&auto, Copy { repo: REPO, stems: &["alpha"], platform: LINUX, installed: Some(&OLD) }, &new, &[PackageKind::AppImage]).unwrap();
        assert_eq!((live.entry.tag.as_str(), live.entry.sha256.as_str()), ("v1.1.0", "b".repeat(64).as_str()));
    }

    #[test]
    fn a_release_without_a_published_hash_is_never_offered() {
        let auto = list(PackageKind::AppImage, "v1.0.0", "Alpha_1.0.0_amd64.AppImage");
        let new = release("v1.1.0", vec![asset("v1.1.0", "Alpha_1.1.0_amd64.AppImage", None)]);
        assert_eq!(pick(&auto, &new), None);
        assert_eq!(pick(&AutoChecked::new(), &release("v1.1.0", vec![asset("v1.1.0", "alpha-1.1.0-linux-x86_64.AppImage", None)])), None);
    }

    #[test]
    fn a_file_outside_the_apps_release_or_of_another_line_is_never_offered() {
        let auto = list(PackageKind::AppImage, "v1.0.0", "Alpha_1.0.0_amd64.AppImage");
        let mut mirror = asset("v1.1.0", "Alpha_1.1.0_amd64.AppImage", Some(&"b".repeat(64)));
        mirror.url = "https://example.com/Alpha_1.1.0_amd64.AppImage".into();
        assert_eq!(pick(&auto, &release("v1.1.0", vec![mirror])), None);
        let other = asset("v1.1.0", "Alpha-lite_1.1.0_amd64.AppImage", Some(&"b".repeat(64)));
        assert_eq!(pick(&auto, &release("v1.1.0", vec![other])), None);
        let mut pre = release("v1.1.0-beta.1", vec![asset("v1.1.0-beta.1", "Alpha_1.1.0-beta.1_amd64.AppImage", Some(&"b".repeat(64)))]);
        pre.prerelease = true;
        assert_eq!(pick(&auto, &pre), None);
    }

    #[test]
    fn the_format_of_the_installed_copy_is_kept() {
        let auto = list(PackageKind::AppImage, "v1.0.0", "Alpha_1.0.0_amd64.AppImage");
        let new = release("v1.1.0", vec![asset("v1.1.0", "Alpha_1.1.0_amd64.AppImage", Some(&"b".repeat(64)))]);
        assert!(package(&auto, Copy { repo: REPO, stems: &["alpha"], platform: LINUX, installed: Some(&OLD) }, &new, &[PackageKind::Deb]).is_none());
    }

    #[test]
    fn an_app_with_no_check_follows_its_linux_appimage_only() {
        let sha = "c".repeat(64);
        let new = release(
            "v0.24.4",
            vec![
                asset("v0.24.4", "alpha-0.24.4-linux-aarch64.AppImage", Some(&sha)),
                asset("v0.24.4", "alpha-0.24.4-linux-x86_64.AppImage", Some(&sha)),
            ],
        );
        assert_eq!(pick(&AutoChecked::new(), &new).as_deref(), Some("alpha-0.24.4-linux-x86_64.AppImage"));
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        assert!(
            package(&AutoChecked::new(), Copy { repo: REPO, stems: &["alpha"], platform: mac, installed: Some(&OLD) }, &new, &[PackageKind::Dmg])
                .is_none()
        );
    }

    #[test]
    fn an_entry_with_a_rule_the_launcher_lacks_offers_nothing() {
        let mut auto = list(PackageKind::AppImage, "v1.0.0", "Alpha_1.0.0_amd64.AppImage");
        for entry in auto.values_mut().flat_map(BTreeMap::values_mut).flat_map(BTreeMap::values_mut) {
            entry.rule = Some("archivio_tar".into());
        }
        let new = release("v1.1.0", vec![asset("v1.1.0", "Alpha_1.1.0_amd64.AppImage", Some(&"b".repeat(64)))]);
        assert_eq!(pick(&auto, &new), None);
    }

    const MAC: Platform = Platform { os: Os::MacOs, arch: Arch::Arm64 };

    fn mac_list(identity: MacIdentity) -> AutoChecked {
        let mut auto = list(PackageKind::Dmg, "v1.0.0", "Alpha-1.0.0.dmg");
        let entry = auto.remove("linux").and_then(|mut a| a.remove("x64")).and_then(|mut e| e.remove("alpha")).unwrap();
        let entry = AutoCheck { mac: Some(identity), ..entry };
        BTreeMap::from([("macos".to_string(), BTreeMap::from([("arm64".to_string(), BTreeMap::from([("alpha".to_string(), entry)]))]))])
    }

    /// #495: a macOS disk image of the author's newer release carries over the publisher the earlier check pinned (the
    /// team is checked at the install against the installed copy's), and only with a published hash.
    #[test]
    fn a_newer_disk_image_keeps_the_pinned_publisher() {
        let identity = MacIdentity {
            bundle_id: Some("io.alpha".into()),
            bundle_name: Some("Alpha".into()),
            team: Some("ABCDE12345".into()),
            ..Default::default()
        };
        let auto = mac_list(identity.clone());
        let sha = "d".repeat(64);
        let new = release("v1.1.0", vec![asset("v1.1.0", "Alpha-1.1.0.dmg", Some(&sha))]);
        let live =
            package(&auto, Copy { repo: REPO, stems: &["alpha"], platform: MAC, installed: Some(&OLD) }, &new, &[PackageKind::Dmg]).expect("offered");
        assert_eq!((live.kind, live.entry.mac), (PackageKind::Dmg, Some(identity)));
        let bare = release("v1.1.0", vec![asset("v1.1.0", "Alpha-1.1.0.dmg", None)]);
        assert!(package(&auto, Copy { repo: REPO, stems: &["alpha"], platform: MAC, installed: Some(&OLD) }, &bare, &[PackageKind::Dmg]).is_none());
        assert!(
            package(&auto, Copy { repo: REPO, stems: &["alpha"], platform: MAC, installed: Some(&OLD) }, &new, &[PackageKind::MacZip]).is_none(),
            "another format"
        );
    }

    /// #495: every reviewed folder package (`.tar.gz`, `.zip`, `.deb` unpacked) and system `.deb` of Linux x64 follows a
    /// newer release with a published hash, and never one without.
    #[test]
    fn reviewed_folder_packages_and_debs_follow_a_newer_release() {
        let mut seen = 0;
        for recipe in crate::archivi_linux::RECIPES {
            let Some(last) = recipe.receipts.last() else { continue };
            let Some(old) = crate::release::release_tag_version(recipe.repo, last.tag).map(|v| v.to_string()) else { continue };
            if !last.name.contains(&old) {
                continue;
            }
            let name = last.name.replace(&old, "99.0.0");
            let tag = "v99.0.0".to_string();
            let url = format!("{}{tag}/{name}", download_prefix(recipe.repo));
            let with = |sha: Option<String>| Release {
                tag: tag.clone(),
                version: crate::version::parse("99.0.0"),
                assets: vec![Asset { name: name.clone(), size: 9, url: url.clone(), sha256: sha }],
                ..Default::default()
            };
            let stems = [recipe.id];
            let kinds = [PackageKind::TarGzFolder];
            // Only when the tag reads as 99.0.0 for this repository (some publishers tag another way).
            if crate::release::release_tag_version(recipe.repo, &tag).is_none() {
                continue;
            }
            let hashed = with(Some("f".repeat(64)));
            let found =
                package(&AutoChecked::new(), Copy { repo: recipe.repo, stems: &stems, platform: LINUX, installed: Some(&OLD) }, &hashed, &kinds);
            assert_eq!(found.map(|l| l.asset.name.clone()), Some(name.clone()), "{}", recipe.id);
            assert!(
                package(&AutoChecked::new(), Copy { repo: recipe.repo, stems: &stems, platform: LINUX, installed: Some(&OLD) }, &with(None), &kinds)
                    .is_none(),
                "{}",
                recipe.id
            );
            seen += 1;
        }
        assert!(seen > 0, "no reviewed folder package has its version in its name");
    }

    /// #495: an app whose installed version has a reviewed package (a receipt) continues that line of package in the
    /// author's newer release: the file with the version replaced, with its published hash.
    #[test]
    fn a_reviewed_package_of_the_installed_version_gives_the_line_to_follow() {
        let repo = "luckjiawei/frpc-desktop";
        let name = "Frpc-Desktop_9.9.9_universal.dmg";
        let sha = "9".repeat(64);
        let url = format!("{}v9.9.9/{name}", download_prefix(repo));
        let new = Release {
            tag: "v9.9.9".into(),
            version: crate::version::parse("9.9.9"),
            assets: vec![Asset { name: name.into(), size: 5, url, sha256: Some(sha) }],
            ..Default::default()
        };
        let installed = crate::version::parse("2.1.1");
        let copy = |installed| Copy { repo, stems: &["frpc-desktop"], platform: MAC, installed };
        let live = package(&AutoChecked::new(), copy(installed.as_ref()), &new, &[PackageKind::Dmg]).expect("follows the reviewed line");
        assert_eq!(live.asset.name, name);
    }

    fn new_release(tag: &str, names: &[&str]) -> Release {
        release(tag, names.iter().map(|name| asset(tag, name, Some(&"b".repeat(64)))).collect())
    }

    #[test]
    fn a_verified_copy_follows_a_renamed_package_of_the_same_format() {
        let auto = list(PackageKind::AppImage, "v1.0.0", "Alpha_1.0.0_amd64.AppImage");
        let copy = at("", REPO, LINUX, &OLD);
        let matching = "alpha-1.1.0-linux-x86_64.AppImage";
        let other_arch = "alpha-1.1.0-linux-aarch64.AppImage";
        let other_format = "alpha-1.1.0-linux-x86_64.deb";
        let wrong_version = "alpha-1.0.0-linux-x86_64.AppImage";
        let kinds = [PackageKind::AppImage, PackageKind::Deb];
        let mut release = new_release("v1.1.0", &[other_arch, other_format, wrong_version, matching]);
        assert_eq!(package(&auto, copy, &release, &kinds).map(|live| live.asset.name.as_str()), Some(matching));
        release.assets.last_mut().unwrap().sha256 = None;
        assert!(package(&auto, copy, &release, &kinds).is_none());
    }

    #[test]
    fn a_verified_windows_msi_follows_the_publisher_after_one_update() {
        let repo = "onionshare/onionshare";
        let platform = Platform { os: Os::Windows, arch: Arch::X64 };
        let installed = crate::version::parse("2.7.4").unwrap();
        let copy = Copy { repo, stems: &["onionshare"], platform, installed: Some(&installed) };
        let tag = "v3.0.0";
        let files = ["onionshare-3.0.0-windows-arm64.msi", "onionshare-3.0.0-windows-x64.msi"];
        let release = release(
            tag,
            files
                .iter()
                .map(|name| Asset {
                    name: (*name).into(),
                    url: format!("{}{tag}/{name}", download_prefix(repo)),
                    size: 10,
                    sha256: Some("a".repeat(64)),
                })
                .collect(),
        );
        assert_eq!(package(&AutoChecked::new(), copy, &release, &[PackageKind::Msi]).map(|live| live.asset.name.as_str()), Some(files[1]));
    }

    fn at(version: &str, repo: &'static str, platform: Platform, installed: &'static crate::version::Version) -> Copy<'static> {
        let _ = version;
        Copy { repo, stems: &["alpha"], platform, installed: Some(installed) }
    }

    /// #495 review: never an older release, nor the same one, than the installed version (no way back through the stand-in).
    #[test]
    fn an_older_or_equal_release_is_never_offered() {
        let auto = list(PackageKind::AppImage, "v1.0.0", "Alpha_1.0.0_amd64.AppImage");
        let installed = crate::version::parse("2.1.0").unwrap();
        let copy = Copy { repo: REPO, stems: &["alpha"], platform: LINUX, installed: Some(&installed) };
        for tag in ["v1.9.0", "v2.1.0"] {
            let old = new_release(tag, &[&format!("Alpha_{}_amd64.AppImage", &tag[1..])]);
            assert!(package(&auto, copy, &old, &[PackageKind::AppImage]).is_none(), "{tag}");
        }
        let unknown = Copy { installed: None, ..copy };
        let new = new_release("v2.2.0", &["Alpha_2.2.0_amd64.AppImage"]);
        assert!(package(&auto, unknown, &new, &[PackageKind::AppImage]).is_none(), "an unknown installed version is not a base to move from");
        assert!(package(&auto, copy, &new, &[PackageKind::AppImage]).is_some());
    }

    /// #495 review: the name's version is replaced where the version is; a name that carries it twice may change only one, and
    /// a tag is never taken for another line (`v1.10.0` is not `1.1`).
    #[test]
    fn the_version_is_replaced_in_the_right_place() {
        let auto = list(PackageKind::AppImage, "v1.2.3", "Foo_1.2.3_1.2.3_amd64.AppImage");
        let installed = crate::version::parse("1.2.3").unwrap();
        let copy = Copy { repo: REPO, stems: &["foo"], platform: LINUX, installed: Some(&installed) };
        let mut auto = auto;
        for entry in auto.values_mut().flat_map(BTreeMap::values_mut).flat_map(BTreeMap::values_mut) {
            entry.expired = false;
        }
        let mut renamed_auto = AutoChecked::new();
        for (system, architectures) in auto {
            for (arch, entries) in architectures {
                renamed_auto
                    .entry(system.clone())
                    .or_default()
                    .entry(arch)
                    .or_default()
                    .insert("foo".to_string(), entries.into_values().next().unwrap());
            }
        }
        let one_place = new_release("v1.2.4", &["Foo_1.2.4_1.2.3_amd64.AppImage"]);
        assert_eq!(
            package(&renamed_auto, copy, &one_place, &[PackageKind::AppImage]).map(|l| l.asset.name.clone()).as_deref(),
            Some("Foo_1.2.4_1.2.3_amd64.AppImage")
        );
        let both = new_release("v1.2.4", &["Foo_1.2.4_1.2.4_amd64.AppImage"]);
        assert!(package(&renamed_auto, copy, &both, &[PackageKind::AppImage]).is_some());
        // The tag of another line is never read as the installed version.
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let installed = crate::version::parse("1.1.0").unwrap();
        let repo = "luckjiawei/frpc-desktop";
        let tagged = Release { tag: "v1.10.0".into(), version: crate::version::parse("1.10.0"), ..Default::default() };
        let copy = Copy { repo, stems: &["frpc-desktop"], platform: mac, installed: Some(&installed) };
        assert!(earlier_receipt(&copy, &tagged, "1.10.0", &[PackageKind::Dmg]).is_none());
    }

    /// #495 review: Linux on another CPU and a Mac on Intel follow their author too; the file is the one of the system's
    /// own architecture, never another one.
    #[test]
    fn other_architectures_follow_too_with_their_own_file() {
        let sha = "c".repeat(64);
        let names = ["alpha-1.1.0-linux-x86_64.AppImage", "alpha-1.1.0-linux-aarch64.AppImage"];
        let new = release("v1.1.0", names.iter().map(|name| asset("v1.1.0", name, Some(&sha))).collect());
        let arm = Platform { os: Os::Linux, arch: Arch::Arm64 };
        let found = package(&AutoChecked::new(), at("", REPO, arm, &OLD), &new, &[PackageKind::AppImage]);
        assert_eq!(found.map(|l| l.asset.name.clone()).as_deref(), Some("alpha-1.1.0-linux-aarch64.AppImage"));
        let intel = Platform { os: Os::MacOs, arch: Arch::X64 };
        let dmg = new_release("v1.1.0", &["alpha-1.1.0-macos-x86_64.dmg", "alpha-1.1.0-macos-arm64.dmg"]);
        let found = package(&AutoChecked::new(), at("", REPO, intel, &OLD), &dmg, &[PackageKind::Dmg]);
        assert!(found.is_some_and(|l| !l.asset.name.contains("arm64")));
    }

    /// #495 review: formats are read from the name, `.tar.gz`, `.zip` and `.deb` included.
    #[test]
    fn folder_packages_and_debs_are_recognised_by_name() {
        assert_eq!(kind_of("a-1.0.tar.gz", LINUX), Some(PackageKind::TarGzFolder));
        assert_eq!(kind_of("a-1.0.zip", LINUX), Some(PackageKind::TarGzFolder));
        assert_eq!(kind_of("a_1.0_amd64.deb", LINUX), Some(PackageKind::Deb));
        assert_eq!(kind_of("a-1.0.deb", Platform { os: Os::Linux, arch: Arch::Arm64 }), None);
    }

    /// #495 review: an entry that carries a rule this version lacks does not stop the app's recipe from being used; and a
    /// folder package with no recipe is not offered, because the install would refuse it.
    #[test]
    fn a_rule_does_not_hide_the_recipe_and_a_folder_without_one_is_not_offered() {
        let recipe = crate::archivi_linux::RECIPES
            .iter()
            .find(|recipe| {
                recipe.receipts.last().is_some_and(|last| {
                    crate::release::release_tag_version(recipe.repo, last.tag).is_some_and(|v| last.name.contains(&v.to_string()))
                })
            })
            .expect("a recipe with its version in its file name");
        let last = recipe.receipts.last().unwrap();
        let old = crate::release::release_tag_version(recipe.repo, last.tag).unwrap().to_string();
        let name = last.name.replace(&old, "99.0.0");
        let new = Release {
            tag: "v99.0.0".into(),
            version: crate::version::parse("99.0.0"),
            assets: vec![Asset {
                name: name.clone(),
                size: 9,
                url: format!("{}v99.0.0/{name}", download_prefix(recipe.repo)),
                sha256: Some("f".repeat(64)),
            }],
            ..Default::default()
        };
        let mut auto = list(PackageKind::TarGzFolder, last.tag, last.name);
        let entry = auto.remove("linux").and_then(|mut a| a.remove("x64")).and_then(|mut e| e.remove("alpha")).unwrap();
        let entry = AutoCheck { rule: Some("archivio_tar".into()), ..entry };
        let auto =
            BTreeMap::from([("linux".to_string(), BTreeMap::from([("x64".to_string(), BTreeMap::from([(recipe.id.to_string(), entry.clone())]))]))]);
        let installed = crate::version::parse("0.0.1").unwrap();
        let copy = Copy { repo: recipe.repo, stems: &[recipe.id], platform: LINUX, installed: Some(&installed) };
        let found = package(&auto, copy, &new, &[PackageKind::TarGzFolder]);
        assert_eq!(found.map(|l| l.asset.name.clone()), Some(name));
        // No recipe for the app: nothing, whatever the entry says.
        let bare = Copy { repo: REPO, stems: &["alpha"], platform: LINUX, installed: Some(&installed) };
        let folder = BTreeMap::from([(
            "linux".to_string(),
            BTreeMap::from([(
                "x64".to_string(),
                BTreeMap::from([(
                    "alpha".to_string(),
                    AutoCheck {
                        rule: None,
                        kind: PackageKind::TarGzFolder,
                        asset: "alpha-1.0.0.tar.gz".into(),
                        tag: "v1.0.0".into(),
                        archive: Some(ArchiveShape { program: "alpha".into(), flat: false, deb_root: None }),
                        expired: false,
                        ..entry
                    },
                )]),
            )]),
        )]);
        let alpha = new_release("v1.1.0", &["alpha-1.1.0.tar.gz"]);
        assert!(package(&folder, bare, &alpha, &[PackageKind::TarGzFolder]).is_none());
    }

    /// #495 review: the digest in hand must be the one GitHub publishes for that file.
    #[test]
    fn the_digest_must_be_the_one_github_publishes() {
        let sha = "a".repeat(64);
        let name = "Alpha_1.1.0_amd64.AppImage";
        let json = format!(
            r#"{{"tag_name":"v1.1.0","name":"1.1.0","draft":false,"prerelease":false,"html_url":"https://github.com/alice/alpha/releases/tag/v1.1.0","body":"","assets":[{{"name":"{name}","size":10,"browser_download_url":"https://github.com/alice/alpha/releases/download/v1.1.0/{name}","digest":"sha256:{sha}"}}]}}"#
        );
        let mine = asset("v1.1.0", name, Some(&sha));
        assert!(digest_is_published(&json, REPO, &mine));
        let other = asset("v1.1.0", name, Some(&"d".repeat(64)));
        assert!(!digest_is_published(&json, REPO, &other), "a digest a feed wrote is not GitHub's");
        assert!(!digest_is_published("not json", REPO, &mine));
    }

    /// #495 review: an entry that carries a rule this version lacks (a consent rule on a Mac) does not hide the reviewed line of
    /// the installed version: that one is followed.
    #[test]
    fn a_consent_rule_does_not_hide_the_reviewed_line() {
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let identity = MacIdentity { bundle_id: Some("io.frpc".into()), bundle_name: Some("Frpc".into()), ..Default::default() };
        let entry = AutoCheck {
            kind: PackageKind::Dmg,
            asset: "Other-1.0.0.dmg".into(),
            tag: "v1.0.0".into(),
            rule: Some("licenza_dmg_con_consenso".into()),
            mac: Some(identity),
            expired: false,
            ..list(PackageKind::Dmg, "v1.0.0", "x").remove("linux").and_then(|mut a| a.remove("x64")).and_then(|mut e| e.remove("alpha")).unwrap()
        };
        let auto =
            BTreeMap::from([("macos".to_string(), BTreeMap::from([("arm64".to_string(), BTreeMap::from([("frpc-desktop".to_string(), entry)]))]))]);
        let repo = "luckjiawei/frpc-desktop";
        let name = "Frpc-Desktop_9.9.9_universal.dmg";
        let new = Release {
            tag: "v9.9.9".into(),
            version: crate::version::parse("9.9.9"),
            assets: vec![Asset { name: name.into(), size: 5, url: format!("{}v9.9.9/{name}", download_prefix(repo)), sha256: Some("9".repeat(64)) }],
            ..Default::default()
        };
        let installed = crate::version::parse("2.1.1");
        let copy = Copy { repo, stems: &["frpc-desktop"], platform: mac, installed: installed.as_ref() };
        assert_eq!(package(&auto, copy, &new, &[PackageKind::Dmg]).map(|l| l.asset.name.clone()).as_deref(), Some(name));
    }

    fn plain_asset(name: &str) -> Asset {
        Asset { name: name.into(), size: 1, url: String::new(), sha256: None }
    }

    /// #495 review: among a tag's files the one an install would take is chosen, by the system's order of preference: x64 before x86
    /// on Windows whatever the listing order, amd64 and never arm64 for a `.deb` on Linux x64, and a name nobody can read only when
    /// it is the only candidate.
    #[test]
    fn the_file_is_the_one_an_install_prefers() {
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let zips = [plain_asset("alpha-1.0.0-windows-x86-portable.zip"), plain_asset("alpha-1.0.0-windows-x64-portable.zip")];
        let (asset, kind) = preferred(&zips, &["alpha"], windows, &[PackageKind::PortableZip]).expect("a zip");
        assert_eq!((asset.name.as_str(), kind), ("alpha-1.0.0-windows-x64-portable.zip", PackageKind::PortableZip));
        let debs = [plain_asset("alpha-1.0.0-linux-aarch64.deb"), plain_asset("alpha-1.0.0-linux-x86_64.deb")];
        let (asset, _) = preferred(&debs, &["alpha"], LINUX, &[PackageKind::Deb]).expect("a deb");
        assert_eq!(asset.name, "alpha-1.0.0-linux-x86_64.deb");
        assert!(preferred(&debs[..1], &["alpha"], LINUX, &[PackageKind::Deb]).is_none(), "only another architecture");
        let setups = [plain_asset("AlphaSetup.exe"), plain_asset("alpha-1.0.0-windows-x64-portable.zip")];
        assert_eq!(
            preferred(&setups, &["alpha"], windows, &[PackageKind::SetupExe, PackageKind::PortableZip]).map(|(a, _)| a.name.as_str()),
            Some("alpha-1.0.0-windows-x64-portable.zip")
        );
        // Names nobody can read (x86 listed before x64): not guessed.
        let unreadable = [plain_asset("alpha-1.0.0-windows-x86.zip"), plain_asset("alpha-1.0.0-windows-x64.zip")];
        assert!(preferred(&unreadable, &["alpha"], windows, &[PackageKind::PortableZip]).is_none());
        let one = [plain_asset("Alpha-x64-setup.exe")];
        assert!(preferred(&one, &["alpha"], windows, &[PackageKind::SetupExe]).is_some(), "the only setup program, saying x64");
        let two = [plain_asset("Alpha-x64-setup.exe"), plain_asset("Other-x64.exe")];
        assert!(preferred(&two, &["alpha"], windows, &[PackageKind::SetupExe]).is_none(), "unreadable and ambiguous");
    }

    /// #495 review: a name nobody can read is taken only when it is the only candidate AND says in words the system's architecture
    /// (or universal). Another architecture, no architecture, and the spellings nobody can be sure of are left to the person.
    #[test]
    fn an_unreadable_name_is_taken_only_when_it_says_this_architecture() {
        let intel_mac = Platform { os: Os::MacOs, arch: Arch::X64 };
        let arm_mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let arm_linux = Platform { os: Os::Linux, arch: Arch::Arm64 };
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let one = |name: &str, platform, kind| preferred(&[plain_asset(name)], &["zulip"], platform, &[kind]).is_some();
        assert!(!one("Zulip-5.14.3-arm64.dmg", intel_mac, PackageKind::Dmg));
        assert!(!one("dyad_1.24.0_x86_64.AppImage", arm_linux, PackageKind::AppImage));
        assert!(!one("GitHub.Desktop-arm64.zip", windows, PackageKind::PortableZip));
        // The names of the receipts that say Apple Silicon in words that are not an architecture token: never guessed.
        for name in ["AnythingLLMDesktop-Silicon.dmg", "JellyfinMediaPlayer-1.12.0-AppleSilicon.dmg", "Open-DeepTutor-MacOS-Apple-Silicon-v1.7.4.dmg"]
        {
            assert!(!one(name, arm_mac, PackageKind::Dmg), "{name}");
            assert!(!one(name, intel_mac, PackageKind::Dmg), "{name}");
        }
        assert!(!one("Zulip-5.14.3.dmg", intel_mac, PackageKind::Dmg), "a name that says no architecture is not guessed");
        assert!(!one("AlphaSetup.exe", windows, PackageKind::SetupExe));
        // Explicit: the system's own architecture, a universal build.
        for name in ["Cryptomator-1.19.7-arm64.dmg", "Clash.Verge_2.5.10_aarch64.dmg", "Blockbench_arm64_5.2.3.dmg", "doop_0.15.2_universal.dmg"] {
            assert!(one(name, arm_mac, PackageKind::Dmg), "{name}");
        }
        assert!(one("doop_0.15.2_universal.dmg", intel_mac, PackageKind::Dmg));
        assert!(one("dyad_1.24.0_aarch64.AppImage", arm_linux, PackageKind::AppImage));
        assert!(one("App-x86.zip", windows, PackageKind::PortableZip), "Windows x64 also runs x86");
    }
}
