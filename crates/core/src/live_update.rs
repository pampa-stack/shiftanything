//! The update of a copy the launcher installed (#495): checked on the author's release, now, not by a list.
//!
//! A new install goes by a receipt or by a signed automatic check, which bind one release. A copy that
//! is already installed follows its author: the newer stable release is offered when its package passes,
//! at the moment of the update, the checks the automatic check makes (`tools/controllo_automatico.py`):
//!
//! 1. the file is in the app's own release repository, at its canonical download address, in a stable
//!    release;
//! 2. the author's SHA-256 is published (GitHub's digest or the author's manifest) and the size is known;
//!    without it nothing is offered, and the download refuses a file without one anyway;
//! 3. the format is the installed copy's and one the launcher takes on this system ([`proven_kinds`]);
//! 4. it is the same line of package: the previous package's name with the version replaced, or, for an
//!    AppImage on Linux x64, the platform's own AppImage of that version;
//! 5. what the system checks of the author's signature (macOS: bundle id, team, notarization) is checked at
//!    the install against what an earlier check pinned, as for a new install.
//!
//! Nothing is signed by the launcher and nothing is written: the entry that comes out is derived from the
//! release in memory, for this update only.

use crate::auto_check::{ArchiveShape, AutoCheck, AutoChecked, MacIdentity, Source};
use crate::platform::{Arch, Os, PackageKind, Platform};
use crate::release::{Asset, Release, download_prefix, is_hex64, valid_file_name};

/// The formats an update follows, per system: the ones whose install asks of the app only its file, its hash and what its
/// recipe pins. Linux x64: an AppImage, a folder package (`.tar.gz`, `.zip`, or the `.deb` unpacked into a folder) and a
/// system `.deb`. macOS on Apple Silicon: a disk image or a zip. Windows x64: a portable ZIP or a setup program.
fn supported(platform: Platform, kind: PackageKind) -> bool {
    match (platform.os, platform.arch) {
        (Os::Linux, Arch::X64) => matches!(kind, PackageKind::AppImage | PackageKind::TarGzFolder | PackageKind::Deb),
        (Os::MacOs, Arch::Arm64) => matches!(kind, PackageKind::Dmg | PackageKind::MacZip),
        (Os::Windows, Arch::X64) => matches!(kind, PackageKind::PortableZip | PackageKind::SetupExe),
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

fn plain(tag: &str) -> &str {
    tag.strip_prefix(['v', 'V']).unwrap_or(tag)
}

/// The package an installed copy came from: the run's check, or the newest receipt of the app's own recipe.
struct Earlier {
    tag: String,
    asset: String,
    kind: PackageKind,
    mac: Option<MacIdentity>,
    archive: Option<ArchiveShape>,
}

/// The reviewed package of the installed version, when the tables of receipts have one: the release it came from is
/// the new tag with the installed version in place of the new one.
fn earlier_receipt(
    repo: &str,
    release: &Release,
    version: &str,
    installed: &crate::version::Version,
    platform: Platform,
    allowed: &[PackageKind],
) -> Option<Earlier> {
    let old = installed.to_string();
    let mut tags = vec![release.tag.replace(version, &old), format!("v{old}"), old.clone()];
    tags.dedup();
    for tag in tags {
        for asset in crate::release::reviewed_assets_of(repo, &tag) {
            let kind = match (platform.os, asset.name.rsplit('.').next().unwrap_or_default()) {
                (Os::Windows, "zip") => PackageKind::PortableZip,
                (Os::Windows, "exe") => PackageKind::SetupExe,
                (Os::MacOs, "dmg") => PackageKind::Dmg,
                (Os::Linux, "AppImage") => PackageKind::AppImage,
                _ => continue,
            };
            if allowed.contains(&kind) {
                return Some(Earlier { tag, asset: asset.name, kind, mac: None, archive: None });
            }
        }
    }
    None
}

/// `Some(None)`: the app has an earlier package that offers nothing (a rule this version lacks).
fn earlier(auto: &AutoChecked, repo: &str, stems: &[&str], platform: Platform) -> Option<Option<Earlier>> {
    if let Some(entry) = crate::auto_check::entry_of(auto, stems, platform) {
        let usable = entry.rule.is_none();
        return Some(usable.then(|| Earlier {
            tag: entry.tag.clone(),
            asset: entry.asset.clone(),
            kind: entry.kind,
            mac: entry.mac.clone(),
            archive: entry.archive.clone(),
        }));
    }
    if platform != (Platform { os: Os::Linux, arch: Arch::X64 }) {
        return None;
    }
    let newest = |receipts: Vec<(String, String)>| {
        receipts
            .into_iter()
            .filter_map(|(tag, name)| crate::release::release_tag_version(repo, &tag).map(|version| (version, tag, name)))
            .max_by(|a, b| a.0.cmp(&b.0))
    };
    if let Some(recipe) = crate::archivi_linux::recipe(stems) {
        let (_, tag, asset) = newest(recipe.receipts.iter().map(|r| (r.tag.to_string(), r.name.to_string())).collect())?;
        let kind = if recipe.deb_root.is_some() || asset.ends_with(".deb") { PackageKind::TarGzFolder } else { crate::archivi_linux::KIND };
        return Some(Some(Earlier { tag, asset, kind, mac: None, archive: None }));
    }
    if let Some(recipe) = crate::linux_lot::recipe(stems) {
        let (_, tag, asset) = newest(crate::linux_lot::receipts_of(recipe.id).map(|r| (r.tag, r.name)).collect())?;
        return Some(Some(Earlier { tag, asset, kind: recipe.kind, mac: None, archive: None }));
    }
    None
}

/// The earlier package's name for `version`: its old version, when it carries one, replaced.
fn renamed(repo: &str, earlier: &Earlier, version: &str) -> String {
    let old = crate::release::release_tag_version(repo, &earlier.tag).map_or_else(|| plain(&earlier.tag).to_string(), |parsed| parsed.to_string());
    if !old.is_empty() && earlier.asset.contains(&old) { earlier.asset.replace(&old, version) } else { earlier.asset.clone() }
}

/// The checks 1 and 2: the file is the release's own, canonical, with a published hash and a size.
fn official(repo: &str, release: &Release, asset: &Asset) -> bool {
    valid_file_name(&asset.name)
        && asset.size > 0
        && asset.url == format!("{}{}/{}", download_prefix(repo), release.tag, asset.name)
        && asset.sha256.as_deref().is_some_and(is_hex64)
}

/// The package of `release` an installed copy of the app (`stems`, repository `repo`) may be updated to. `auto` is the
/// run's list of checks, whose entry for the app (of any tag, expired or not) says its format, folder shape and pinned
/// publisher; an app of a reviewed recipe goes by the newest receipt of that recipe.
pub fn package<'a>(auto: &AutoChecked, copy: Copy<'_>, release: &'a Release, kinds: &[PackageKind]) -> Option<Live<'a>> {
    let Copy { repo, stems, platform, installed } = copy;
    let version = stable(release)?;
    let allowed: Vec<PackageKind> = kinds.iter().copied().filter(|kind| supported(platform, *kind)).collect();
    if allowed.is_empty() {
        return None;
    }
    let found = earlier(auto, repo, stems, platform)
        .or_else(|| installed.and_then(|installed| earlier_receipt(repo, release, &version, installed, platform, &allowed)).map(Some));
    if let Some(earlier) = found {
        let earlier = earlier.filter(|earlier| allowed.contains(&earlier.kind))?;
        let name = renamed(repo, &earlier, &version);
        let asset = release.assets.iter().find(|asset| asset.name == name && official(repo, release, asset))?;
        return Some(derived(release, asset, earlier.kind, earlier.mac, earlier.archive));
    }
    // No earlier package: only what needs nothing pinned beyond the app's recipe, read from the platform's own name.
    let generic = if platform.os == Os::MacOs { PackageKind::Dmg } else { PackageKind::AppImage };
    if !allowed.contains(&generic) {
        return None;
    }
    let parsed: Vec<_> = release
        .assets
        .iter()
        .filter(|asset| official(repo, release, asset))
        .filter_map(|asset| crate::platform::parse_asset_name(&asset.name, stems).map(|name| (asset, name)))
        .filter(|(_, name)| name.kind == generic && name.version == version)
        .collect();
    let (asset, _) = crate::platform::first_compatible_asset(&parsed, platform, &[generic])?;
    Some(derived(release, asset, generic, None, None))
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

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
            sample: false,
            mac: None,
            rule: None,
            archive: None,
            expired: true,
        };
        BTreeMap::from([("linux".to_string(), BTreeMap::from([("x64".to_string(), BTreeMap::from([("alpha".to_string(), entry)]))]))])
    }

    fn pick(auto: &AutoChecked, release: &Release) -> Option<String> {
        package(auto, Copy { repo: REPO, stems: &["alpha"], platform: LINUX, installed: None }, release, &[PackageKind::AppImage])
            .map(|live| live.asset.name.clone())
    }

    #[test]
    fn a_newer_release_follows_an_expired_check_bound_to_an_older_tag() {
        let auto = list(PackageKind::AppImage, "v1.0.0", "Alpha_1.0.0_amd64.AppImage");
        let new = release("v1.1.0", vec![asset("v1.1.0", "Alpha_1.1.0_amd64.AppImage", Some(&"b".repeat(64)))]);
        assert_eq!(pick(&auto, &new).as_deref(), Some("Alpha_1.1.0_amd64.AppImage"));
        let live = package(&auto, Copy { repo: REPO, stems: &["alpha"], platform: LINUX, installed: None }, &new, &[PackageKind::AppImage]).unwrap();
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
        assert!(package(&auto, Copy { repo: REPO, stems: &["alpha"], platform: LINUX, installed: None }, &new, &[PackageKind::Deb]).is_none());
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
            package(&AutoChecked::new(), Copy { repo: REPO, stems: &["alpha"], platform: mac, installed: None }, &new, &[PackageKind::Dmg]).is_none()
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
            package(&auto, Copy { repo: REPO, stems: &["alpha"], platform: MAC, installed: None }, &new, &[PackageKind::Dmg]).expect("offered");
        assert_eq!((live.kind, live.entry.mac), (PackageKind::Dmg, Some(identity)));
        let bare = release("v1.1.0", vec![asset("v1.1.0", "Alpha-1.1.0.dmg", None)]);
        assert!(package(&auto, Copy { repo: REPO, stems: &["alpha"], platform: MAC, installed: None }, &bare, &[PackageKind::Dmg]).is_none());
        assert!(
            package(&auto, Copy { repo: REPO, stems: &["alpha"], platform: MAC, installed: None }, &new, &[PackageKind::MacZip]).is_none(),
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
            let found = package(&AutoChecked::new(), Copy { repo: recipe.repo, stems: &stems, platform: LINUX, installed: None }, &hashed, &kinds);
            assert_eq!(found.map(|l| l.asset.name.clone()), Some(name.clone()), "{}", recipe.id);
            assert!(
                package(&AutoChecked::new(), Copy { repo: recipe.repo, stems: &stems, platform: LINUX, installed: None }, &with(None), &kinds)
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
}
