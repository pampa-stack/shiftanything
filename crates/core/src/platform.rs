//! Platforms, package formats, and choosing the right release asset.
//!
//! Every Craft App release names its files `<app>-<version>-<os>-<arch>[-portable].<ext>`, for
//! example `photocraft-0.5.0-windows-x64.msi` or `photocraft-0.5.0-linux-aarch64.AppImage`.
//!
//! Labels are English. The UI translates [`PackageKind::label`]; OS and architecture names are
//! shown as they are.

use serde::{Deserialize, Serialize};

use std::collections::BTreeSet;

use crate::release::{Asset, Release};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Os {
    Windows,
    MacOs,
    Linux,
    FreeBsd,
}

impl Os {
    pub fn label(self) -> &'static str {
        match self {
            Self::Windows => "Windows",
            Self::MacOs => "macOS",
            Self::Linux => "Linux",
            Self::FreeBsd => "FreeBSD",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Arch {
    X64,
    X86,
    Arm64,
    Riscv64,
}

impl Arch {
    pub fn label(self) -> &'static str {
        match self {
            Self::X64 => "x64",
            Self::X86 => "x86",
            Self::Arm64 => "ARM64",
            Self::Riscv64 => "RISC-V",
        }
    }
}

/// A package format a release ships.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PackageKind {
    /// Windows Installer package (per user by default; an existing per-machine copy stays per-machine).
    Msi,
    /// Windows zip with the exe at the top level.
    PortableZip,
    /// Windows setup program (`.exe`, Inno Setup or NSIS) with a reviewed receipt, run silently for the user's
    /// own account into a folder the launcher chose: see [`crate::windows_setups`].
    SetupExe,
    /// macOS disk image with the `.app` bundle.
    Dmg,
    /// A signed macOS .app bundle in a ZIP from an approved release source.
    MacZip,
    /// An approved macOS PKG from which the launcher extracts one verified application.
    MacPkg,
    /// A signed macOS .app bundle in a reviewed gzip-compressed tar archive.
    MacTarGz,
    /// A signed macOS .app bundle in a reviewed xz-compressed tar archive.
    MacTarXz,
    AppImage,
    Deb,
    Rpm,
    /// Arch Linux package (`.pkg.tar.zst`).
    ArchPkg,
    Flatpak,
    /// Linux or FreeBSD tarball (`bin/<app>`, `share/…`).
    TarGz,
    /// Linux xz-compressed tarball holding one self-contained app folder. No recipe selects it
    /// yet: see [`crate::pending`].
    TarXz,
    /// Linux gzip-compressed tarball holding one self-contained app folder, with a reviewed layout
    /// and a receipt per version: see [`crate::archivi_linux`]. Not the `bin/<app>` tarball (`TarGz`).
    TarGzFolder,
    /// A single Linux executable whose exact file is covered by a reviewed receipt.
    LinuxExecutable,
}

impl PackageKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Msi => "Installer (.msi)",
            Self::PortableZip => "Portable (.zip)",
            Self::SetupExe => "Setup program (.exe)",
            Self::Dmg => "Disk image (.dmg)",
            Self::MacZip => "App archive (.zip)",
            Self::MacPkg => "Application package (.pkg)",
            Self::MacTarGz => "App archive (.tar.gz)",
            Self::MacTarXz => "App archive (.txz)",
            Self::AppImage => "AppImage",
            Self::Deb => "Debian package (.deb)",
            Self::Rpm => "RPM package (.rpm)",
            Self::ArchPkg => "Arch package (.pkg.tar.zst)",
            Self::Flatpak => "Flatpak bundle",
            Self::TarGz => "Tarball (.tar.gz)",
            Self::TarXz => "Tarball (.tar.xz)",
            Self::TarGzFolder => "App folder (.tar.gz)",
            Self::LinuxExecutable => "Linux executable",
        }
    }

    fn suffix(self) -> &'static str {
        match self {
            Self::Msi => ".msi",
            Self::PortableZip => "-portable.zip",
            Self::SetupExe => "-setup.exe",
            Self::Dmg => ".dmg",
            Self::MacZip => ".zip",
            Self::MacPkg => ".pkg",
            Self::AppImage => ".AppImage",
            Self::Deb => ".deb",
            Self::Rpm => ".rpm",
            Self::ArchPkg => ".pkg.tar.zst",
            Self::Flatpak => ".flatpak",
            Self::MacTarGz | Self::TarGz | Self::TarGzFolder => ".tar.gz",
            Self::TarXz => ".tar.xz",
            Self::MacTarXz => ".txz",
            Self::LinuxExecutable => "",
        }
    }
}

/// Where the launcher is running (or, on the web, the visitor's machine).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Platform {
    pub os: Os,
    pub arch: Arch,
}

impl Platform {
    /// The platform this binary was built for, or `None` for wasm and unsupported targets.
    pub fn current() -> Option<Self> {
        let os = if cfg!(target_os = "windows") {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::MacOs
        } else if cfg!(target_os = "linux") {
            Os::Linux
        } else if cfg!(target_os = "freebsd") {
            Os::FreeBsd
        } else {
            return None;
        };
        let arch = if cfg!(target_arch = "x86_64") {
            Arch::X64
        } else if cfg!(target_arch = "x86") {
            Arch::X86
        } else if cfg!(target_arch = "aarch64") {
            Arch::Arm64
        } else if cfg!(target_arch = "riscv64") {
            Arch::Riscv64
        } else {
            return None;
        };
        Some(Self { os, arch })
    }

    pub fn label(self) -> String {
        match self.os {
            Os::MacOs => "macOS".into(),
            os => format!("{} {}", os.label(), self.arch.label()),
        }
    }

    /// Asset platform tokens to try, best first. Windows can fall back to emulated builds.
    /// macOS prefers universal builds and only accepts packages with code for the current CPU.
    pub fn tokens(self) -> &'static [&'static str] {
        match (self.os, self.arch) {
            (Os::Windows, Arch::X64) => &["windows-x64", "windows-x86"],
            (Os::Windows, Arch::X86) => &["windows-x86"],
            (Os::Windows, Arch::Arm64) => &["windows-arm64", "windows-x64", "windows-x86"],
            (Os::MacOs, Arch::X64) => &["macos-universal", "macos-x86_64"],
            (Os::MacOs, Arch::Arm64) => &["macos-universal", "macos-aarch64", "macos-arm64"],
            (Os::Linux, Arch::X64) => &["linux-x86_64"],
            (Os::Linux, Arch::Arm64) => &["linux-aarch64"],
            (Os::Linux, Arch::Riscv64) => &["linux-riscv64"],
            (Os::FreeBsd, Arch::X64) => &["freebsd-x86_64"],
            (Os::FreeBsd, Arch::Arm64) => &["freebsd-aarch64"],
            (Os::Windows | Os::MacOs | Os::FreeBsd, _) | (Os::Linux, Arch::X86) => &[],
        }
    }

    /// Package formats the launcher installs on this OS, in order of preference.
    pub fn default_kinds(self) -> &'static [PackageKind] {
        match self.os {
            Os::Windows => &[PackageKind::Msi, PackageKind::PortableZip],
            Os::MacOs => &[PackageKind::Dmg, PackageKind::MacZip, PackageKind::MacPkg, PackageKind::MacTarGz, PackageKind::MacTarXz],
            Os::Linux => &[PackageKind::AppImage, PackageKind::TarGz],
            Os::FreeBsd => &[PackageKind::TarGz],
        }
    }

    /// Every format offered as a manual download on this OS (the web build's download menu).
    pub fn download_kinds(self) -> &'static [PackageKind] {
        match self.os {
            Os::Windows => &[PackageKind::Msi, PackageKind::PortableZip, PackageKind::SetupExe],
            Os::MacOs => &[PackageKind::Dmg, PackageKind::MacZip, PackageKind::MacPkg, PackageKind::MacTarGz, PackageKind::MacTarXz],
            Os::Linux => &[PackageKind::AppImage, PackageKind::Deb, PackageKind::Rpm, PackageKind::ArchPkg, PackageKind::Flatpak, PackageKind::TarGz],
            Os::FreeBsd => &[PackageKind::TarGz],
        }
    }
}

/// What an asset name says about itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetName {
    pub stem: String,
    pub version: String,
    pub token: String,
    pub kind: PackageKind,
}

impl AssetName {
    /// The architecture the asset is built for: the last part of its token (`windows-x86` → x86).
    /// `None` for a token that names none (`macos-universal`).
    pub fn arch(&self) -> Option<Arch> {
        match self.token.rsplit('-').next()? {
            "x64" | "x86_64" => Some(Arch::X64),
            "x86" => Some(Arch::X86),
            "arm64" | "aarch64" => Some(Arch::Arm64),
            "riscv64" => Some(Arch::Riscv64),
            _ => None,
        }
    }
}

/// Strips `<stem><sep>` (ASCII case-insensitively) from the start of `base`, returning the rest.
fn strip_stem_prefix<'a>(base: &'a str, stem: &str, sep: char) -> Option<&'a str> {
    if base.get(..stem.len()).is_some_and(|prefix| prefix.eq_ignore_ascii_case(stem)) && base.as_bytes().get(stem.len()) == Some(&(sep as u8)) {
        Some(&base[stem.len() + 1..])
    } else {
        None
    }
}

fn community_dmg_format(stem: &str) -> Option<(&'static str, &'static str, &'static str)> {
    match stem {
        id if id == crate::curated::LOCALSEND.id => Some(("LocalSend-", "", "macos-universal")),
        id if id == crate::curated::OBS_STUDIO.id => Some(("OBS-Studio-", "-macOS-Apple", "macos-aarch64")),
        id if id == crate::curated::KOPIA.id => Some(("KopiaUI-", "-arm64", "macos-aarch64")),
        id if id == crate::curated::TRANSMISSION.id => Some(("Transmission-", "", "macos-universal")),
        id if id == crate::curated::IINA.id => Some(("IINA.v", "", "macos-universal")),
        id if id == crate::curated::HANDBRAKE.id => Some(("HandBrake-", "", "macos-universal")),
        id if id == crate::curated::MEETILY.id => Some(("meetily_", "_aarch64", "macos-aarch64")),
        id if id == crate::curated::RIZZO_PII.id => Some(("Rizzo-PII-", "-macOS-arm64", "macos-aarch64")),
        id if id == crate::curated::AUDACITY.id => Some(("audacity-macOS-", "-arm64", "macos-aarch64")),
        id if id == crate::curated::KEEPASSXC.id => Some(("KeePassXC-", "-arm64", "macos-aarch64")),
        id if id == crate::curated::LIBREOFFICE.id => Some(("LibreOffice_", "_MacOS_aarch64", "macos-aarch64")),
        id if id == crate::curated::JOPLIN.id => Some(("Joplin-", "-arm64", "macos-aarch64")),
        id if id == crate::curated::SHOTCUT.id => Some(("shotcut-macos-", "", "macos-universal")),
        id if id == crate::curated::DRAWIO.id => Some(("draw.io-arm64-", "", "macos-aarch64")),
        id if id == crate::curated::WHISPERING.id => Some(("Whispering_", "_aarch64", "macos-aarch64")),
        id if id == crate::curated::ENTE_AUTH.id => Some(("ente-auth-v", "", "macos-universal")),
        id if id == crate::curated::CRYPTOMATOR.id => Some(("Cryptomator-", "-arm64", "macos-aarch64")),
        id if id == crate::curated::ACTIVITYWATCH.id => Some(("activitywatch-v", "-macos-arm64", "macos-aarch64")),
        _ => None,
    }
}

fn valid_community_dmg_version(stem: &str, version: &str) -> bool {
    use crate::curated::{ACTIVITYWATCH, AUDACITY, CRYPTOMATOR, JOPLIN, KEEPASSXC};

    crate::version::parse(version).is_some_and(|parsed| {
        parsed.to_string() == version
            && parsed.pre.is_empty()
            && match stem {
                id if id == AUDACITY.id => parsed.major == 4,
                id if [ACTIVITYWATCH.id, CRYPTOMATOR.id].contains(&id) => parsed.build.is_empty(),
                id if id == KEEPASSXC.id => (parsed.major, parsed.minor, parsed.patch) >= (2, 7, 12),
                id if id == JOPLIN.id => parsed.build.is_empty() && (parsed.major, parsed.minor, parsed.patch) >= (3, 7, 22),
                _ => true,
            }
    })
}

/// Reads `<stem>-<version>-<os>-<arch>[-portable].<ext>` or Studio's `<Stem>_<version>_<arch>[_<locale>].<ext>`;
/// `None` for checksums, zsync files, CLI and web bundles, or anything else.
pub fn parse_asset_name(name: &str, stems: &[&str]) -> Option<AssetName> {
    const KINDS: [PackageKind; 10] = [
        PackageKind::PortableZip,
        PackageKind::MacZip,
        PackageKind::TarGz,
        PackageKind::Msi,
        PackageKind::Dmg,
        PackageKind::AppImage,
        PackageKind::Deb,
        PackageKind::Rpm,
        PackageKind::ArchPkg,
        PackageKind::Flatpak,
    ];
    // Joplin publishes its signed macOS images with a capitalized extension.
    let joplin_dmg = name
        .strip_suffix(".DMG")
        .filter(|base| base.starts_with("Joplin-") && stems.contains(&crate::curated::JOPLIN.id))
        .map(|base| (PackageKind::Dmg, base));
    let (kind, base) = KINDS.iter().find_map(|k| name.strip_suffix(k.suffix()).map(|b| (*k, b))).or(joplin_dmg)?;
    if kind == PackageKind::MacZip {
        let version = base.strip_prefix("Godot_v")?.strip_suffix("-stable_macos.universal")?;
        let stem = crate::curated::GODOT.id;
        return (stems.contains(&stem) && crate::release::godot_stable_version(&format!("{version}-stable")).is_some()).then(|| AssetName {
            stem: stem.into(),
            version: version.into(),
            token: "macos-universal".into(),
            kind,
        });
    }
    for stem in stems {
        if *stem == crate::curated::GHOST_DOWNLOADER.id
            && kind == PackageKind::AppImage
            && let Some(version) = base.strip_prefix("Ghost-Downloader-v").and_then(|rest| rest.strip_suffix("-Linux-x86_64"))
            && crate::version::parse(version).is_some_and(|parsed| parsed.to_string() == version && parsed.pre.is_empty() && parsed.build.is_empty())
        {
            return Some(AssetName { stem: (*stem).to_string(), version: version.to_string(), token: "linux-x86_64".into(), kind });
        }
        if *stem == crate::curated::LOCALSEND.id {
            // LocalSend publishes a hyphenated architecture label. Recognize only this recipe's reviewed format.
            if kind == PackageKind::AppImage
                && let Some(version) = strip_stem_prefix(base, stem, '-').and_then(|rest| rest.strip_suffix("-linux-x86-64"))
                && version.starts_with(|c: char| c.is_ascii_digit())
                && crate::version::parse(version).is_some()
            {
                return Some(AssetName { stem: (*stem).to_string(), version: version.to_string(), token: "linux-x86_64".into(), kind });
            }
        }
        if let Some((prefix, suffix, token)) = community_dmg_format(stem) {
            // The publisher replaced its original 2.8.0 DMG with the -1 build under the same tag.
            let suffix = if *stem == crate::curated::KEEPASSXC.id && base.starts_with("KeePassXC-2.8.0-") { "-1-arm64" } else { suffix };
            if kind == PackageKind::Dmg
                && let Some(version) = base.strip_prefix(prefix).and_then(|rest| rest.strip_suffix(suffix))
                && valid_community_dmg_version(stem, version)
            {
                return Some(AssetName { stem: (*stem).to_string(), version: version.to_string(), token: token.into(), kind });
            }
            continue;
        }
        if let Some(rest) = strip_stem_prefix(base, stem, '-') {
            // rest = <version>-<os>-<arch>; os and arch never contain '-', versions may.
            let mut parts = rest.rsplitn(3, '-');
            let (Some(arch), Some(os), Some(version)) = (parts.next(), parts.next(), parts.next()) else { continue };
            if crate::version::parse(version).is_none() || !version.starts_with(|c: char| c.is_ascii_digit()) {
                continue;
            }
            let arch = if os == "macos" && matches!(arch, "universal2" | "x86_64+arm64") { "universal" } else { arch };
            return Some(AssetName { stem: (*stem).to_string(), version: version.to_string(), token: format!("{os}-{arch}"), kind });
        }
        if let Some(rest) = strip_stem_prefix(base, stem, '_') {
            // Studio / Tauri format: <version>_<arch>[_<locale>] where <arch> may be `x86_64`.
            let Some((version, suffix)) = rest.split_once('_') else { continue };
            if crate::version::parse(version).is_none() || !version.starts_with(|c: char| c.is_ascii_digit()) {
                continue;
            }
            let arch_token = if suffix == "x86_64+arm64" || suffix.starts_with("x86_64+arm64_") {
                "universal"
            } else if suffix == "x86_64" || suffix.starts_with("x86_64_") {
                "x86_64"
            } else {
                suffix.split('_').next().unwrap_or("")
            };
            let token = match (kind, arch_token) {
                (PackageKind::Dmg, "universal" | "universal2") => Some("macos-universal".to_string()),
                (PackageKind::Dmg, "x86_64" | "x64") => Some("macos-x86_64".to_string()),
                (PackageKind::Dmg, "aarch64" | "arm64") => Some("macos-aarch64".to_string()),
                (PackageKind::Msi | PackageKind::PortableZip, "x86_64" | "x64") => Some("windows-x64".to_string()),
                (PackageKind::Msi | PackageKind::PortableZip, "x86") => Some("windows-x86".to_string()),
                (PackageKind::Msi | PackageKind::PortableZip, "arm64" | "aarch64") => Some("windows-arm64".to_string()),
                _ => None,
            };
            if let Some(token) = token {
                return Some(AssetName { stem: (*stem).to_string(), version: version.to_string(), token, kind });
            }
        }
    }
    None
}

type AssetMatcher = fn(&Release, &Asset) -> bool;

fn reviewed_mac_archive(stems: &[&str]) -> Option<(PackageKind, AssetMatcher)> {
    use crate::{curated, release};

    let recipes: [(&str, PackageKind, AssetMatcher); 19] = [
        (curated::NAPS2.id, PackageKind::MacPkg, release::naps2_mac_asset),
        (curated::RUFFLE.id, PackageKind::MacTarGz, release::ruffle_mac_asset),
        (curated::SIGIL.id, PackageKind::MacTarXz, release::sigil_mac_asset),
        (curated::KEYCASTR.id, PackageKind::MacZip, release::keycastr_mac_asset),
        (curated::MACCY.id, PackageKind::MacZip, release::maccy_mac_asset),
        (curated::NETNEWSWIRE.id, PackageKind::MacZip, release::netnewswire_mac_asset),
        (curated::STELLARIUM.id, PackageKind::MacZip, release::stellarium_mac_asset),
        (curated::ALT_TAB.id, PackageKind::MacZip, release::alt_tab_mac_asset),
        (curated::AMETHYST.id, PackageKind::MacZip, release::amethyst_mac_asset),
        (curated::HIDDEN_BAR.id, PackageKind::MacZip, release::hidden_bar_mac_asset),
        (curated::SWIFTBAR.id, PackageKind::MacZip, release::swiftbar_mac_asset),
        (curated::SLOTH.id, PackageKind::MacZip, release::sloth_mac_asset),
        (curated::GITHUB_DESKTOP.id, PackageKind::MacZip, release::github_desktop_mac_asset),
        (curated::ITERM2.id, PackageKind::MacZip, release::iterm2_mac_asset),
        (curated::ITSYCAL.id, PackageKind::MacZip, release::itsycal_mac_asset),
        (curated::LOOP.id, PackageKind::MacZip, release::loop_mac_asset),
        (curated::DYAD.id, PackageKind::MacZip, release::dyad_mac_asset),
        (curated::HAMMERSPOON.id, PackageKind::MacZip, release::hammerspoon_mac_asset),
        (curated::ICE.id, PackageKind::MacZip, release::ice_mac_asset),
    ];
    recipes.into_iter().find(|(id, _, _)| stems.contains(id)).map(|(_, kind, matches_asset)| (kind, matches_asset))
}

/// The reviewed Umi-OCR archive of `release`, when `kinds` takes it. It is the only `.tar.xz` app
/// folder the launcher installs: [`parse_asset_name`] reads no `.tar.xz` name for any other app.
fn umi_ocr_archive<'a>(release: &'a Release, kinds: &[PackageKind]) -> Option<(&'a Asset, PackageKind)> {
    if !kinds.contains(&PackageKind::TarXz) {
        return None;
    }
    release.assets.iter().find(|asset| crate::pending::umi_ocr_asset(release, asset)).map(|asset| (asset, PackageKind::TarXz))
}

/// The archive routes of Umi-OCR (`.tar.xz`) and of the reviewed `.tar.gz` app folders: `None` for an app that has neither.
fn archive_package<'a>(release: &'a Release, stems: &[&str], platform: Platform, kinds: &[PackageKind]) -> Option<Option<(&'a Asset, PackageKind)>> {
    if stems.contains(&crate::curated::UMI_OCR.id) {
        return Some(umi_ocr_archive(release, kinds));
    }
    archive_folder(release, stems, platform, kinds)
}

/// A publisher's `.tar.gz` app folder ([`crate::archivi_linux`]): `None` when `stems` has no such recipe on
/// `platform` (only Linux x86_64 has them), else the file of `release` that has a receipt, if any.
fn archive_folder<'a>(release: &'a Release, stems: &[&str], platform: Platform, kinds: &[PackageKind]) -> Option<Option<(&'a Asset, PackageKind)>> {
    if platform != (Platform { os: Os::Linux, arch: Arch::X64 }) {
        return None;
    }
    let recipe = crate::archivi_linux::recipe(stems)?;
    if !kinds.contains(&crate::archivi_linux::KIND) {
        return Some(None);
    }
    Some(
        release
            .assets
            .iter()
            .find(|asset| crate::archivi_linux::asset_matches(recipe, release, asset))
            .map(|asset| (asset, crate::archivi_linux::KIND)),
    )
}

/// For an app that installs on `platform` only a package with a receipt for its version (Windows
/// MSIs, GridCraft's macOS image: docs/install-sources.md), that package of `release`, if any.
/// `None` when the app goes by another recipe on `platform`.
fn receipted_package<'a>(
    release: &'a Release,
    stems: &[&str],
    platform: Platform,
    kinds: &[PackageKind],
) -> Option<Option<(&'a Asset, PackageKind)>> {
    let (repo, kind, receipted): (_, _, fn(&str, &Release, &Asset) -> bool) = match platform.os {
        Os::Windows => {
            (stems.iter().find_map(|id| crate::release::reviewed_windows_msi_repo(id))?, PackageKind::Msi, crate::release::reviewed_windows_msi_asset)
        }
        Os::MacOs => {
            (stems.iter().find_map(|id| crate::release::mac_receipt_repo(id))?, PackageKind::Dmg, crate::release::reviewed_mac_receipt_asset)
        }
        _ => return None,
    };
    Some(kinds.contains(&kind).then(|| release.assets.iter().find(|asset| receipted(repo, release, asset)).map(|asset| (asset, kind))).flatten())
}

/// For an app of the AX42 lot (`crate::linux_lot`) on Linux x86_64, its package with a receipt in `release`: a
/// third-party Debian package or AppImage, only that file (docs/install-sources.md). `None` when the app or the
/// platform is not the lot's, so every other system goes by the rule it had.
fn lot_package<'a>(release: &'a Release, stems: &[&str], platform: Platform, kinds: &[PackageKind]) -> Option<Option<(&'a Asset, PackageKind)>> {
    if platform != (Platform { os: Os::Linux, arch: Arch::X64 }) {
        return None;
    }
    let recipe = crate::linux_lot::recipe(stems)?;
    Some(
        kinds
            .contains(&recipe.kind)
            .then(|| release.assets.iter().find(|asset| crate::linux_lot::asset_matches(recipe, release, asset)).map(|asset| (asset, recipe.kind)))
            .flatten(),
    )
}

/// The best asset of `release` for `platform`, trying `kinds` in order and, within a kind, the
/// platform's tokens in order (native before emulated). Only for an app whose recipe is verified
/// on `platform`, or whose exact package passed the automatic check of this run (#208).
pub fn pick_asset<'a>(release: &'a Release, stems: &[&str], platform: Platform, kinds: &[PackageKind]) -> Option<(&'a Asset, PackageKind)> {
    pick_asset_with(release, stems, platform, kinds, &crate::auto_check::active())
}

/// [`pick_asset`] against the automatic checks in `auto`, for a caller that keeps its own.
pub fn pick_asset_with<'a>(
    release: &'a Release,
    stems: &[&str],
    platform: Platform,
    kinds: &[PackageKind],
    auto: &crate::auto_check::AutoChecked,
) -> Option<(&'a Asset, PackageKind)> {
    pick_asset_inner(release, stems, platform, kinds, false, true, auto, None)
}

/// [`pick_asset`] for a copy that is already installed (#204): for one of the 15 official
/// Craft apps the offer gate ([`recipe_platform_verified`]) does not apply, so an installed app
/// keeps its updates on a system where it is no longer offered to new installs. For every other
/// app the gate applies as usual, installed or not — proven here, or the exact package of the
/// automatic check (#208). The package rules always apply: only a package that matches the
/// platform's tokens (for example a universal macOS build on Intel) is picked, and nothing is
/// picked where no compatible package exists.
pub fn pick_asset_for_update<'a>(
    release: &'a Release,
    stems: &[&str],
    platform: Platform,
    kinds: &[PackageKind],
) -> Option<(&'a Asset, PackageKind)> {
    pick_asset_for_update_from(release, stems, platform, kinds, None)
}

/// [`pick_asset_for_update`] knowing the installed version, so a reviewed package of that version can say which line of
/// package the newer release continues ([`crate::live_update`]).
pub fn pick_asset_for_update_from<'a>(
    release: &'a Release,
    stems: &[&str],
    platform: Platform,
    kinds: &[PackageKind],
    installed: Option<&crate::version::Version>,
) -> Option<(&'a Asset, PackageKind)> {
    let auto = crate::auto_check::active();
    // A copy that already reports a current third-party file's own version is current for
    // the channel's file: with a manifest or cask behind the release, that same file must
    // not come back as an update until the manifest or cask catches up. The author's own
    // file for this tag still counts, so only the checked branch is skipped, not the
    // whole search.
    let channel_current = installed.is_some_and(|installed| {
        crate::auto_check::entry_of(&auto, stems, platform).is_some_and(|entry| {
            !entry.expired && entry.tag == release.tag && crate::auto_check::file_version_is_current(entry, release.version.as_ref(), installed)
        })
    });
    pick_asset_inner(release, stems, platform, kinds, official_craft_suite(stems), !channel_current, &auto, installed)
        .or_else(|| live_asset(release, stems, platform, kinds, &auto, installed))
}

/// The package an installed copy follows to the author's newer release, checked now ([`crate::live_update`]):
/// the last resort when no receipt, recipe or signed check names one.
fn live_asset<'a>(
    release: &'a Release,
    stems: &[&str],
    platform: Platform,
    kinds: &[PackageKind],
    auto: &crate::auto_check::AutoChecked,
    installed: Option<&crate::version::Version>,
) -> Option<(&'a Asset, PackageKind)> {
    let repo = stems.iter().find_map(|id| crate::CraftApp::by_id(id))?.release_repository();
    crate::live_update::package(auto, crate::live_update::Copy { repo, stems, platform, installed }, release, kinds)
        .map(|live| (live.asset, live.kind))
}

fn pick_asset_inner<'a>(
    release: &'a Release,
    stems: &[&str],
    platform: Platform,
    kinds: &[PackageKind],
    for_update: bool,
    allow_channel: bool,
    auto: &crate::auto_check::AutoChecked,
    installed: Option<&crate::version::Version>,
) -> Option<(&'a Asset, PackageKind)> {
    // An app installed with the person's consent takes only its recipe's file, new or installed.
    if let Some(picked) = crate::mac_consent::pick(release, stems, platform, kinds) {
        return picked;
    }
    // An app that goes by an automatic check here takes only the very package the check passed on
    // (#208), whose name needs no rule of its own: the signed entry says which file it is.
    // Skipped when the installed copy already reports that file's version: the channel's own
    // behind file must not come back, but the author's own file still counts.
    if allow_channel && crate::auto_check::checked(auto, stems, platform) {
        return crate::auto_check::passed_asset(auto, stems, platform, release, kinds);
    }
    (for_update || recipe_platform_verified(stems, platform))
        .then(|| {
            select_asset(release, stems, platform, kinds).or_else(|| {
                if installed.is_some_and(|version| !release.version.as_ref().is_some_and(|candidate| crate::version::is_update(candidate, version))) {
                    return None;
                }
                crate::live_update::verified_recipe_package(stems, platform, release, kinds)
            })
        })
        .flatten()
}

fn localsend_windows_package<'a>(release: &'a Release, platform: Platform, kinds: &[PackageKind]) -> Option<(&'a Asset, PackageKind)> {
    if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
        return None;
    }
    release.assets.iter().find(|asset| crate::release::localsend_windows_asset(release, asset)).map(|asset| (asset, PackageKind::PortableZip))
}

fn kando_windows_package<'a>(release: &'a Release, platform: Platform, kinds: &[PackageKind]) -> Option<(&'a Asset, PackageKind)> {
    if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
        return None;
    }
    release.assets.iter().find(|asset| crate::release::kando_windows_asset(release, asset)).map(|asset| (asset, PackageKind::PortableZip))
}

/// The portable ZIP of a table app (`windows_zip_recipe`) in `release`: only on Windows x64, only when portable ZIPs are
/// wanted, and only the asset that matches one of the `reviewed` receipts exactly.
fn table_zip_package<'a>(
    release: &'a Release,
    repo: &str,
    platform: Platform,
    kinds: &[PackageKind],
    reviewed: &[Asset],
) -> Option<(&'a Asset, PackageKind)> {
    if platform != (Platform { os: Os::Windows, arch: Arch::X64 }) || !kinds.contains(&PackageKind::PortableZip) {
        return None;
    }
    release
        .assets
        .iter()
        .find(|asset| crate::release::windows_zip_admitted(repo, release, asset, reviewed))
        .map(|asset| (asset, PackageKind::PortableZip))
}

/// The setup program of a table app ([`crate::windows_setups`]) in `release`: only on Windows x64, only when setup
/// programs are wanted, and only the asset that matches one of the receipts exactly. `None` when `stems` has no
/// setup recipe, so the other Windows rules go on.
fn reviewed_windows_setup<'a>(
    release: &'a Release,
    stems: &[&str],
    platform: Platform,
    kinds: &[PackageKind],
) -> Option<Option<(&'a Asset, PackageKind)>> {
    if platform.os != Os::Windows {
        return None;
    }
    let repo = stems.iter().find_map(|id| crate::release::reviewed_windows_setup_repo(id))?;
    let reviewed: Vec<Asset> = crate::release::reviewed_assets_of(repo, &release.tag);
    Some(table_setup_package(release, repo, platform, kinds, &reviewed))
}

/// The setup program in `release` that matches one of the `reviewed` receipts exactly, on Windows x64 and only when
/// setup programs are wanted.
fn table_setup_package<'a>(
    release: &'a Release,
    repo: &str,
    platform: Platform,
    kinds: &[PackageKind],
    reviewed: &[Asset],
) -> Option<(&'a Asset, PackageKind)> {
    if platform != (Platform { os: Os::Windows, arch: Arch::X64 }) || !kinds.contains(&PackageKind::SetupExe) {
        return None;
    }
    release
        .assets
        .iter()
        .find(|asset| crate::release::windows_setup_admitted(repo, release, asset, reviewed))
        .map(|asset| (asset, PackageKind::SetupExe))
}

fn reviewed_windows_zip<'a>(
    release: &'a Release,
    stems: &[&str],
    platform: Platform,
    kinds: &[PackageKind],
) -> Option<Option<(&'a Asset, PackageKind)>> {
    if platform.os != Os::Windows {
        return None;
    }
    if let Some(repo) = stems.iter().find_map(|id| crate::release::reviewed_windows_zip_repo(id)) {
        let reviewed: Vec<Asset> = crate::release::reviewed_assets_of(repo, &release.tag);
        return Some(table_zip_package(release, repo, platform, kinds, &reviewed));
    }
    if stems.contains(&crate::curated::LOCALSEND.id) {
        return Some(localsend_windows_package(release, platform, kinds));
    }
    if stems.contains(&crate::curated::PEAZIP.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release.assets.iter().find(|asset| crate::release::peazip_windows_asset(release, asset)).map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::PIXELORAMA.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release
                .assets
                .iter()
                .find(|asset| crate::release::pixelorama_windows_asset(release, asset))
                .map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::SHOTCUT.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release.assets.iter().find(|asset| crate::release::shotcut_windows_asset(release, asset)).map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::PENCIL2D.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release.assets.iter().find(|asset| crate::release::pencil2d_windows_asset(release, asset)).map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::KANDO.id) {
        return Some(kando_windows_package(release, platform, kinds));
    }
    if stems.contains(&crate::curated::KOPIA.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release.assets.iter().find(|asset| crate::release::kopia_windows_asset(release, asset)).map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::CUTTER.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release.assets.iter().find(|asset| crate::release::cutter_windows_asset(release, asset)).map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::GODOT.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release.assets.iter().find(|asset| crate::release::godot_windows_asset(release, asset)).map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::MATERIAL_MAKER.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release
                .assets
                .iter()
                .find(|asset| crate::release::material_maker_windows_asset(release, asset))
                .map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::LOGSEQ_DB.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release
                .assets
                .iter()
                .find(|asset| crate::release::logseq_db_windows_asset(release, asset))
                .map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::APPFLOWY.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release.assets.iter().find(|asset| crate::release::appflowy_windows_asset(release, asset)).map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::FREAC.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release.assets.iter().find(|asset| crate::release::freac_windows_asset(release, asset)).map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::MOONLIGHT.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release
                .assets
                .iter()
                .find(|asset| crate::release::moonlight_windows_asset(release, asset))
                .map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::FURNACE.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release.assets.iter().find(|asset| crate::release::furnace_windows_asset(release, asset)).map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    if stems.contains(&crate::curated::CAESIUM.id) {
        if platform.arch != Arch::X64 || !kinds.contains(&PackageKind::PortableZip) {
            return Some(None);
        }
        return Some(
            release.assets.iter().find(|asset| crate::release::caesium_windows_asset(release, asset)).map(|asset| (asset, PackageKind::PortableZip)),
        );
    }
    None
}

/// The package the launcher would take for `app` on `platform`, by its recipes alone, without
/// asking whether the app was proven there. What the automatic check runs (#208): a candidate is
/// not an installable release until `pick_asset` admits it.
pub fn select_asset<'a>(release: &'a Release, stems: &[&str], platform: Platform, kinds: &[PackageKind]) -> Option<(&'a Asset, PackageKind)> {
    use crate::curated::{
        ACTIVITYWATCH, AUDACITY, CRYPTOMATOR, DRAWIO, ENTE_AUTH, HANDBRAKE, IINA, JOPLIN, KEEPASSXC, KOPIA, LOCALSEND, MEETILY, NEOVIDE, OBS_STUDIO,
        PINTA, RIZZO_PII, SHOTCUT, STATS, TERMIX, TRANSMISSION, WHISPERING, ZED,
    };

    use crate::curated::NEXTCLOUD_DESKTOP;

    if let Some(picked) = reviewed_windows_setup(release, stems, platform, kinds).or_else(|| reviewed_windows_zip(release, stems, platform, kinds)) {
        return picked;
    }

    if let Some(picked) = lot_package(release, stems, platform, kinds) {
        return picked;
    }
    if let Some(picked) = archive_package(release, stems, platform, kinds) {
        return picked;
    }
    if platform.os == Os::Linux && stems.contains(&crate::curated::NAPS2.id) {
        if !kinds.contains(&PackageKind::Flatpak) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::naps2_linux_asset(release, asset)).map(|asset| (asset, PackageKind::Flatpak));
    }
    if let Some(picked) = receipted_package(release, stems, platform, kinds) {
        return picked;
    }
    if platform.os == Os::Linux
        && (platform.arch == Arch::X64 || !crate::release::linux_lot_appimage(stems))
        && let Some(app) = crate::release::qualified_linux_appimage_recipe(stems)
            .or_else(|| [crate::curated::GHOST_DOWNLOADER, crate::curated::HANDY].iter().find(|app| stems.contains(&app.id)))
    {
        kinds.iter().find(|kind| **kind == PackageKind::AppImage)?;
        return release
            .assets
            .iter()
            .find(|asset| match app.id {
                id if id == crate::curated::GHOST_DOWNLOADER.id => crate::release::ghost_downloader_linux_asset(release, asset),
                "handy" => crate::release::handy_linux_asset(release, asset),
                _ => crate::release::qualified_linux_appimage_asset(app, release, asset),
            })
            .map(|asset| (asset, PackageKind::AppImage));
    }
    if platform.os == Os::MacOs
        && let Some(app) = crate::release::qualified_mac_dmg_recipe(stems)
    {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release
            .assets
            .iter()
            .find(|asset| crate::release::qualified_mac_dmg_asset(app, release, asset))
            .map(|asset| (asset, PackageKind::Dmg));
    }
    if let Some((kind, matches_asset)) = reviewed_mac_archive(stems) {
        if platform.os != Os::MacOs || !kinds.contains(&kind) {
            return None;
        }
        return release.assets.iter().find(|asset| matches_asset(release, asset)).map(|asset| (asset, kind));
    }
    if stems.contains(&crate::curated::LAPCE.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::lapce_mac_asset(release, asset)).map(|asset| (asset, PackageKind::Dmg));
    }
    if stems.contains(&crate::curated::SUPER_PRODUCTIVITY.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release
            .assets
            .iter()
            .find(|asset| crate::release::super_productivity_mac_asset(release, asset))
            .map(|asset| (asset, PackageKind::Dmg));
    }
    if stems.contains(&crate::curated::DB_BROWSER_SQLITE.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release
            .assets
            .iter()
            .find(|asset| crate::release::db_browser_sqlite_mac_asset(release, asset))
            .map(|asset| (asset, PackageKind::Dmg));
    }
    if stems.contains(&crate::curated::BLOCKBENCH.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::blockbench_mac_asset(release, asset)).map(|asset| (asset, PackageKind::Dmg));
    }
    if stems.contains(&crate::curated::APPFLOWY.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::appflowy_mac_asset(release, asset)).map(|asset| (asset, PackageKind::Dmg));
    }
    if stems.contains(&crate::curated::ACTUAL_BUDGET.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::actual_budget_mac_asset(release, asset)).map(|asset| (asset, PackageKind::Dmg));
    }
    if stems.contains(&crate::curated::OPENSCREEN.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::openscreen_mac_asset(release, asset)).map(|asset| (asset, PackageKind::Dmg));
    }
    if stems.contains(&crate::curated::VIBE.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::vibe_mac_asset(release, asset)).map(|asset| (asset, PackageKind::Dmg));
    }
    if stems.contains(&crate::curated::DOSBOX_STAGING.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::dosbox_staging_mac_asset(release, asset)).map(|asset| (asset, PackageKind::Dmg));
    }
    if stems.contains(&crate::curated::SOLVESPACE.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::solvespace_mac_asset(release, asset)).map(|asset| (asset, PackageKind::Dmg));
    }
    if stems.contains(&crate::curated::VORTA.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::vorta_mac_asset(release, asset)).map(|asset| (asset, PackageKind::Dmg));
    }
    if stems.contains(&crate::curated::PICARD.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::picard_mac_asset(release, asset)).map(|asset| (asset, PackageKind::Dmg));
    }
    if stems.contains(&NEOVIDE.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::neovide_mac_asset(release, asset)).map(|asset| (asset, PackageKind::Dmg));
    }
    use crate::curated::NOTEPAD_NEXT;
    use crate::curated::RAPIDRAW;
    use crate::curated::RUSTDESK;
    if platform.os == Os::Linux
        && ["drawio", "audacity", "nextcloud-desktop", "cryptomator", "joplin", "notepadnext", "rapidraw", "rustdesk", "activitywatch"]
            .iter()
            .any(|id| stems.contains(id))
    {
        let app = [AUDACITY, DRAWIO, NEXTCLOUD_DESKTOP, CRYPTOMATOR, JOPLIN, NOTEPAD_NEXT, RAPIDRAW, RUSTDESK, ACTIVITYWATCH]
            .into_iter()
            .find(|app| stems.contains(&app.id))?;
        if release.prerelease || !kinds.contains(&PackageKind::AppImage) {
            return None;
        }
        let version = release.version.as_ref().filter(|version| version.pre.is_empty() && version.build.is_empty())?;
        let (tag_prefix, expected_name) = match app.id {
            "audacity" => ("Audacity-", format!("audacity-linux-{version}-x86_64.AppImage")),
            "drawio" => ("v", format!("drawio-x86_64-{version}.AppImage")),
            "nextcloud-desktop" => ("v", format!("Nextcloud-{version}-x86_64.AppImage")),
            "activitywatch" => ("v", "activitywatch-linux-x86_64.AppImage".to_owned()),
            "rustdesk" => ("", format!("rustdesk-{version}-x86_64.AppImage")),
            "rapidraw" => ("v", format!("03_RapidRAW_v{version}_ubuntu-22.04_amd64.AppImage")),
            "notepadnext" if version.patch == 0 => ("v", format!("NotepadNext-v{}.{}-x86_64.AppImage", version.major, version.minor)),
            "cryptomator" => ("", format!("cryptomator-{version}-x86_64.AppImage")),
            "joplin" => ("v", format!("Joplin-{version}.AppImage")),
            _ => return None,
        };
        let tag_version = if app.id == "notepadnext" { format!("{}.{}", version.major, version.minor) } else { version.to_string() };
        if release.tag != format!("{tag_prefix}{tag_version}") {
            return None;
        }
        let expected_url = format!("{}{}/{expected_name}", crate::release::download_prefix(app.release_repository()), release.tag);
        return release
            .assets
            .iter()
            .find(|asset| {
                asset.name == expected_name
                    && asset.url == expected_url
                    && asset.size > 0
                    && asset.sha256.as_deref().is_some_and(crate::release::is_hex64)
            })
            .map(|asset| (asset, PackageKind::AppImage));
    }
    use crate::curated::{LOSSLESSCUT, MUSESCORE, ONLYOFFICE, OPENSHOT, ORCA_SLICER, PENCIL2D, ZETTLR};
    if let Some(app) = [PENCIL2D, OPENSHOT, MUSESCORE, ORCA_SLICER, LOSSLESSCUT, ZETTLR, ONLYOFFICE].into_iter().find(|app| stems.contains(&app.id)) {
        if release.prerelease || !kinds.contains(&PackageKind::AppImage) {
            return None;
        }
        let version = release.version.as_ref().filter(|version| version.pre.is_empty() && version.build.is_empty())?;
        if release.tag.strip_prefix('v') != Some(version.to_string().as_str()) {
            return None;
        }
        let exact_name = match app.id {
            "pencil2d" => Some(format!("pencil2d-linux-amd64-v{version}.AppImage")),
            "openshot-video-editor" => Some(format!("OpenShot-v{version}-x86_64.AppImage")),
            "orca-slicer" => Some(format!("OrcaSlicer_Linux_AppImage_Ubuntu2404_V{version}.AppImage")),
            "losslesscut" => Some("LosslessCut-linux-x86_64.AppImage".into()),
            "zettlr" => Some(format!("Zettlr-{version}-x86_64.AppImage")),
            "onlyoffice" => Some("DesktopEditors-x86_64.AppImage".into()),
            _ => None,
        };
        let versioned_musescore = format!("MuseScore-Studio-{version}.");
        let url_prefix = format!("{}{}/", crate::release::download_prefix(app.repo), release.tag);
        return release
            .assets
            .iter()
            .find(|asset| {
                let expected_name = exact_name.as_ref().map_or_else(
                    || {
                        asset
                            .name
                            .strip_prefix(&versioned_musescore)
                            .and_then(|rest| rest.strip_suffix("-x86_64.AppImage"))
                            .is_some_and(|build| build.len() == 9 && build.bytes().all(|byte| byte.is_ascii_digit()))
                    },
                    |name| asset.name == *name,
                );
                expected_name
                    && asset.url.strip_prefix(&url_prefix) == Some(asset.name.as_str())
                    && asset.size > 0
                    && asset.sha256.as_deref().is_some_and(crate::release::is_hex64)
            })
            .map(|asset| (asset, PackageKind::AppImage));
    }
    if stems.contains(&TERMIX.id) {
        if !kinds.contains(&PackageKind::Dmg) {
            return None;
        }
        return release.assets.iter().find(|asset| crate::release::termix_mac_asset(release, asset)).map(|asset| (asset, PackageKind::Dmg));
    }
    // These Apple Silicon-compatible images keep the same filename across releases. The stable tag in
    // the canonical URL binds the package; installation checks the signed bundle.
    if let Some((app, filename)) =
        [(PINTA, "Pinta-macos-arm64.dmg"), (ZED, "Zed-aarch64.dmg"), (STATS, "Stats.dmg")].into_iter().find(|(app, _)| stems.contains(&app.id))
    {
        if !kinds.contains(&PackageKind::Dmg)
            || release.prerelease
            || !release.version.as_ref().is_some_and(|version| {
                version.pre.is_empty()
                    && version.build.is_empty()
                    && crate::version::parse(&release.tag).as_ref() == Some(version)
                    && (![STATS.id, ZED.id].contains(&app.id) || release.tag.strip_prefix('v') == Some(version.to_string().as_str()))
            })
        {
            return None;
        }
        let expected = format!("{}{}/{filename}", crate::release::download_prefix(app.repo), release.tag);
        return release
            .assets
            .iter()
            .find(|asset| {
                asset.name == filename && asset.url == expected && asset.size > 0 && asset.sha256.as_deref().is_some_and(crate::release::is_hex64)
            })
            .map(|asset| (asset, PackageKind::Dmg));
    }
    let parsed: Vec<(&Asset, AssetName)> = release
        .assets
        .iter()
        .filter_map(|asset| parse_asset_name(&asset.name, stems).map(|name| (asset, name)))
        .filter(|(asset, name)| {
            // Linux x64 AppImages of the apps whose cycle has a receipt (#123). Only this format: the
            // distro packages, Flatpak and tarballs of the same release go by the generic rule below.
            // The receipt is looked up by every stem the app's files may carry (its former ids too).
            if platform.os == Os::Linux
                && platform.arch == Arch::X64
                && name.kind == PackageKind::AppImage
                && let Some(repo) = stems.iter().find_map(|id| crate::release::linux_receipt_repo(id))
            {
                return crate::release::reviewed_linux_receipt_asset(repo, release, asset);
            }
            if name.kind == PackageKind::MacZip {
                return crate::release::godot_mac_asset(release, asset);
            }
            if name.stem == crate::curated::LIBREOFFICE.id {
                return crate::release::libreoffice_arm64_asset(release, asset);
            }
            if name.stem == ENTE_AUTH.id {
                return !release.prerelease
                    && crate::release::ente_auth_tag_from_download(&asset.url).as_deref() == Some(release.tag.as_str())
                    && release.tag.strip_prefix("auth-v") == Some(name.version.as_str())
                    && release.version.as_ref().is_some_and(|version| version.to_string() == name.version)
                    && asset.size > 0
                    && asset.sha256.as_deref().is_some_and(crate::release::is_hex64);
            }
            let official = [
                KOPIA,
                TRANSMISSION,
                IINA,
                HANDBRAKE,
                MEETILY,
                RIZZO_PII,
                AUDACITY,
                KEEPASSXC,
                JOPLIN,
                SHOTCUT,
                DRAWIO,
                WHISPERING,
                CRYPTOMATOR,
                ACTIVITYWATCH,
            ]
            .iter()
            .find(|app| app.id == name.stem)
            .map(|app| app.repo);
            if !official.is_none_or(|repo| {
                !release.prerelease && asset.url == format!("{}{}/{}", crate::release::download_prefix(repo), release.tag, asset.name)
            }) {
                return false;
            }
            let tag_prefix = match name.stem.as_str() {
                id if id == CRYPTOMATOR.id => Some(""),
                id if [ACTIVITYWATCH.id, JOPLIN.id, SHOTCUT.id, DRAWIO.id, WHISPERING.id].contains(&id) => Some("v"),
                _ => None,
            };
            if tag_prefix.is_some_and(|prefix| {
                release.tag.strip_prefix(prefix) != Some(name.version.as_str())
                    || !asset.sha256.as_deref().is_some_and(crate::release::is_hex64)
                    || asset.size == 0
            }) {
                return false;
            }
            let needs_checksum = official.is_some() || [LOCALSEND.id, OBS_STUDIO.id].contains(&name.stem.as_str());
            !needs_checksum
                || (release.version.as_ref().is_some_and(|version| name.version == version.to_string())
                    && (asset.sha256.is_some() || release.sums_asset().is_some()))
        })
        .collect();
    first_compatible_asset(&parsed, platform, kinds)
}

pub(crate) fn first_compatible_asset<'a>(
    parsed: &[(&'a Asset, AssetName)],
    platform: Platform,
    kinds: &[PackageKind],
) -> Option<(&'a Asset, PackageKind)> {
    for kind in kinds {
        let compatible = platform.tokens().iter().find_map(|token| parsed.iter().find(|(_, name)| name.kind == *kind && name.token == *token));
        if let Some((asset, _)) = compatible {
            return Some((asset, *kind));
        }
    }
    None
}

/// Whether `stems` install on `platform` through a reviewed recipe (a receipt per version or an
/// exactly qualified package): an app the launcher was proven to install there. The check looks
/// for an older release with a package only for these and for copies already installed (#105).
pub fn reviewed_recipe_on(stems: &[&str], platform: Platform) -> bool {
    // A checked package stays the one offered when the publisher releases again (#105).
    if crate::auto_check::current(&crate::auto_check::active(), stems, platform) {
        return true;
    }
    if platform == (Platform { os: Os::Linux, arch: Arch::X64 }) && crate::archivi_linux::recipe(stems).is_some() {
        return true;
    }
    match platform.os {
        Os::MacOs => {
            crate::release::qualified_mac_dmg_recipe(stems).is_some()
                || reviewed_mac_archive(stems).is_some()
                || stems.iter().any(|id| crate::release::mac_receipt_repo(id).is_some())
        }
        Os::Windows => stems
            .iter()
            .any(|id| crate::release::reviewed_windows_msi_repo(id).is_some() || crate::release::reviewed_windows_setup_repo(id).is_some()),
        Os::Linux => {
            crate::release::qualified_linux_appimage_recipe(stems).is_some()
                || (platform.arch == Arch::X64 && crate::linux_lot::recipe(stems).is_some())
                || (platform.arch == Arch::X64 && stems.iter().any(|id| crate::release::linux_receipt_repo(id).is_some()))
        }
        Os::FreeBsd => false,
    }
}

/// Whether `release` has a package the launcher takes for `app` on `platform`, in any format the
/// app installs there. When the newest release has none, the check offers the newest one that
/// has (#105). For an app whose Linux x64 AppImage goes by receipts (#123) only that AppImage
/// counts: its distro packages are published too, but they are not what the receipt covers, so
/// a release whose AppImage has no receipt is "without a package" and the check falls back.
pub fn has_package_for(app: &crate::CraftApp, release: &Release, platform: Platform) -> bool {
    has_package_for_inner(app, release, platform, false, None)
}

/// [`has_package_for`] for a copy that is already installed (#204): the offer gate does not
/// apply, so the stand-in check (#105) still finds a release with a package for an installed
/// app on a system where it is no longer offered.
pub fn has_package_for_update(app: &crate::CraftApp, release: &Release, platform: Platform) -> bool {
    has_package_for_inner(app, release, platform, true, None)
}

/// [`has_package_for_update`] knowing the installed version.
pub fn has_package_for_update_from(
    app: &crate::CraftApp,
    release: &Release,
    platform: Platform,
    installed: Option<&crate::version::Version>,
) -> bool {
    has_package_for_inner(app, release, platform, true, installed)
}

fn has_package_for_inner(
    app: &crate::CraftApp,
    release: &Release,
    platform: Platform,
    for_update: bool,
    installed: Option<&crate::version::Version>,
) -> bool {
    let stems: Vec<&str> = app.stems().collect();
    let mut kinds: Vec<PackageKind> = platform
        .download_kinds()
        .iter()
        .chain(&[PackageKind::TarXz, PackageKind::TarGzFolder, PackageKind::LinuxExecutable])
        .copied()
        .filter(|kind| app.installs(*kind))
        .collect();
    if platform.os == Os::Linux && platform.arch == Arch::X64 && stems.iter().any(|id| crate::release::linux_receipt_repo(id).is_some()) {
        kinds.retain(|kind| *kind == PackageKind::AppImage);
    }
    if for_update {
        pick_asset_for_update_from(release, &stems, platform, &kinds, installed).is_some()
    } else {
        pick_asset(release, &stems, platform, &kinds).is_some()
    }
}

/// Whether the search for an older release with a package (#105) may run for `stems` on `platform`: for a copy that is
/// installed, always; for a new install, only when the recipe is proven here and its receipts are reviewed.
pub fn stand_in_allowed(stems: &[&str], platform: Platform, has_copy: bool) -> bool {
    has_copy || (recipe_platform_verified(stems, platform) && reviewed_recipe_on(stems, platform))
}

/// Whether the card may offer an install on `platform`: a verified GitHub recipe or a Flathub route.
pub fn offered_on(app_id: &str, stems: &[&str], platform: Platform) -> bool {
    recipe_platform_verified(stems, platform) || crate::flathub::supported(app_id, platform)
}

/// A receipted file a card weighs exactly: the package Install takes for that version on
/// that system, by name and size. The `card_weights` example writes them to
/// `crates/core/card-weights.json`; a test fails when the file drifts from the receipts.
pub struct CardExact {
    pub id: &'static str,
    /// The card's platform: `"linux"`, `"macos"` or `"windows"`.
    pub system: &'static str,
    pub tag: String,
    pub name: String,
    pub size: u64,
    pub kind: PackageKind,
}

/// Every reviewed Windows installer the cards may weigh, as (app id, [(tag, file name)]):
/// the index the MSI selection test and `card_exact` share. Sizes and digests always come
/// from the reviewed receipts at generation time, never from here: when a recipe gains a
/// receipt tag, add its row here too, or the test fails and the file misses it (#324).
/// New MSI recipes (such as the six in #552) extend this same list on their own branch.
pub(crate) const WINDOWS_MSI_RECEIPTS: &[(&str, &[(&str, &str)])] = &[
    (
        "lightcraft",
        &[
            ("v0.21.0", "lightcraft-0.21.0-windows-x64.msi"),
            ("v0.21.1", "lightcraft-0.21.1-windows-x64.msi"),
            ("v0.22.0", "lightcraft-0.22.0-windows-x64.msi"),
        ],
    ),
    (
        "photocraft",
        &[
            ("v0.23.0", "photocraft-0.23.0-windows-x64.msi"),
            ("v0.23.1", "photocraft-0.23.1-windows-x64.msi"),
            ("v0.24.6", "photocraft-0.24.6-windows-x64.msi"),
        ],
    ),
    ("soundcraft", &[("v0.20.0", "soundcraft-0.20.0-windows-x64.msi"), ("v0.20.1", "soundcraft-0.20.1-windows-x64.msi")]),
    ("texturecraft", &[("v0.6.0", "texturecraft-0.6.0-windows-x64.msi"), ("v0.6.1", "texturecraft-0.6.1-windows-x64.msi")]),
    ("wordcraft", &[("v0.18.0", "wordcraft-0.18.0-windows-x64.msi"), ("v0.19.1", "wordcraft-0.19.1-windows-x64.msi")]),
    (
        "mailcraft",
        &[
            ("v0.15.0", "mailcraft-0.15.0-windows-x64.msi"),
            ("v0.16.0", "mailcraft-0.16.0-windows-x64.msi"),
            ("v0.17.1", "mailcraft-0.17.1-windows-x64.msi"),
        ],
    ),
    ("normcap", &[("v0.5.9", "NormCap-0.5.9-x86_64-Windows.msi"), ("v0.6.0", "NormCap-0.6.0-x86_64-Windows.msi")]),
    (
        "duplicati",
        &[
            ("v2.4.1.1_stable_2026-11-25", "duplicati-2.4.1.1_stable_2026-11-25-win-x64-gui.msi"),
            ("v2.4.1.2_stable_2026-11-30", "duplicati-2.4.1.2_stable_2026-11-30-win-x64-gui.msi"),
        ],
    ),
    ("nextcloud-desktop", &[("v35.0.3", "Nextcloud-35.0.3-x64.msi"), ("v35.0.5", "Nextcloud-35.0.5-x64.msi")]),
    ("keepassxc", &[("2.7.12", "KeePassXC-2.7.12-Win64.msi"), ("2.8.0", "KeePassXC-2.8.0-x64.msi")]),
    ("drawio", &[("v31.5.2", "draw.io-31.5.2.msi"), ("v32.7.4", "draw.io-32.7.4.msi")]),
    ("cadcraft", &[("v0.20.0", "cadcraft-0.20.0-windows-x64.msi"), ("v0.20.1", "cadcraft-0.20.1-windows-x64.msi")]),
    ("craft-anything", &[("v0.6.0", "craft-anything-0.6.0-windows-x64.msi"), ("v0.6.1", "craft-anything-0.6.1-windows-x64.msi")]),
    ("deckcraft", &[("v0.18.1", "deckcraft-0.18.1-windows-x64.msi"), ("v0.19.1", "deckcraft-0.19.1-windows-x64.msi")]),
    ("designcraft", &[("v0.20.1", "designcraft-0.20.1-windows-x64.msi"), ("v0.21.1", "designcraft-0.21.1-windows-x64.msi")]),
    ("effectcraft", &[("v0.24.1", "effectcraft-0.24.1-windows-x64.msi"), ("v0.25.1", "effectcraft-0.25.1-windows-x64.msi")]),
    ("figcraft", &[("v0.18.0", "figcraft-0.18.0-windows-x64.msi"), ("v0.18.1", "figcraft-0.18.1-windows-x64.msi")]),
    ("filmcraft", &[("v0.20.0", "filmcraft-0.20.0-windows-x64.msi"), ("v0.20.1", "filmcraft-0.20.1-windows-x64.msi")]),
    (
        "gridcraft",
        &[
            ("v0.19.0", "gridcraft-0.19.0-windows-x64.msi"),
            ("v0.19.1", "gridcraft-0.19.1-windows-x64.msi"),
            ("v0.20.0", "gridcraft-0.20.0-windows-x64.msi"),
        ],
    ),
    ("pdfcraft", &[("v0.21.1", "pdfcraft-0.21.1-windows-x64.msi"), ("v0.22.0", "pdfcraft-0.22.0-windows-x64.msi")]),
    ("vectorcraft", &[("v0.24.0", "vectorcraft-0.24.0-windows-x64.msi"), ("v0.24.1", "vectorcraft-0.24.1-windows-x64.msi")]),
    (
        "solidcraft",
        &[
            ("v0.51.1", "solidcraft-0.51.1-windows-x64.msi"),
            ("v0.51.2", "solidcraft-0.51.2-windows-x64.msi"),
            ("v0.62.0", "solidcraft-0.62.0-windows-x64.msi"),
        ],
    ),
    ("handy", &[("v0.10.1", "Handy_0.10.1_x64_en-US.msi"), ("v0.10.2", "Handy_0.10.2_x64_en-US.msi")]),
    ("naps2", &[("v8.6.0", "naps2-8.6.0-win-x64.msi"), ("v8.6.1", "naps2-8.6.1-win-x64.msi")]),
    ("onionshare", &[("v2.7.2", "OnionShare-win64-2.7.2.msi"), ("v2.7.3", "OnionShare-win64-2.7.3.msi")]),
    ("rapidraw", &[("v1.6.9", "01_RapidRAW_v1.6.9_windows_x64.msi"), ("v1.7.0", "01_RapidRAW_v1.7.0_windows_x64.msi")]),
    ("rustdesk", &[("1.5.1", "rustdesk-1.5.1-x86_64.msi"), ("1.5.3", "rustdesk-1.5.3-x86_64.msi")]),
    ("bruno", &[("v4.3.0", "bruno_4.3.0_x64_win.msi"), ("v4.4.0", "bruno_4.4.0_x64_win.msi")]),
    ("zulip", &[("v5.14.2", "Zulip-5.14.2-x64.msi"), ("v5.14.3", "Zulip-5.14.3-x64.msi")]),
    ("termix", &[("v26.11.2", "termix_windows_x64_msi.msi"), ("v26.11.3", "termix_windows_x64_msi.msi")]),
    ("cryptomator", &[("1.19.6", "Cryptomator-1.19.6-x64.msi"), ("1.19.7", "Cryptomator-1.19.7-x64.msi")]),
    ("onlyoffice", &[("v9.3.1", "DesktopEditors_x64.msi"), ("v9.4.0", "DesktopEditors_x64.msi")]),
    ("deskreen", &[("v3.2.15", "deskreen-ce-3.2.15-x64.msi"), ("v3.2.16", "deskreen-ce-3.2.16-x64.msi")]),
    ("simplex-chat", &[("v7.1.4", "simplex-desktop-windows-x86_64.msi"), ("v7.1.5", "simplex-desktop-windows-x86_64.msi")]),
    ("epicenter-whispering", &[("v7.9.0", "Whispering_7.9.0_x64_en-US.msi"), ("v7.11.0", "Whispering_7.11.0_x64_en-US.msi")]),
    ("meetily", &[("v0.4.1", "meetily_0.4.1_x64_en-US.msi"), ("v0.5.0", "meetily_0.5.0_x64_en-US.msi")]),
    ("vscodium", &[("1.143.17183", "VSCodium-x64-1.143.17183.msi"), ("1.143.17232", "VSCodium-x64-1.143.17232.msi")]),
    ("db-browser-for-sqlite", &[("v3.12.2", "DB.Browser.for.SQLite-3.12.2-win64.msi"), ("v3.13.1", "DB.Browser.for.SQLite-v3.13.1-win64.msi")]),
    ("lapce", &[("v0.4.5", "Lapce-windows.msi"), ("v0.4.6", "Lapce-windows.msi")]),
    ("transmission", &[("4.1.3", "transmission-4.1.3-x64.msi"), ("4.1.4", "transmission-4.1.4-x64.msi")]),
    ("neovide", &[("0.17.4", "neovide.msi"), ("0.17.5", "neovide.msi")]),
    ("frescobaldi", &[("v4.0.6", "Frescobaldi-4.0.6.msi"), ("v4.0.7", "Frescobaldi-4.0.7.msi")]),
    ("ksnip", &[("v1.10.0", "ksnip-1.10.0.msi"), ("v1.10.1", "ksnip-1.10.1.msi")]),
    ("pdf4qt", &[("v1.7.0.0", "JakubMelka.PDF4QT_1.7.0.0.msi"), ("v1.7.1.0", "JakubMelka.PDF4QT_1.7.1.0.msi")]),
    ("sonic-visualiser", &[("sv_v5.2", "sonic-visualiser-5.2-win64.msi"), ("sv_v5.2.1", "sonic-visualiser-5.2.1-win64.msi")]),
    ("mumble", &[("v1.5.634", "mumble_client-1.5.634.x64.msi"), ("v1.5.735", "mumble_client-1.5.735.x64.msi")]),
    ("headlamp", &[("v0.45.0", "Headlamp-0.45.0-win-x64.msi"), ("v0.46.0", "Headlamp-0.46.0-win-x64.msi")]),
    ("logseq", &[("0.10.14", "Logseq-win-x64-0.10.14.msi"), ("0.10.15", "Logseq-win-x64-0.10.15.msi")]),
    ("mattermost", &[("v6.3.2", "mattermost-desktop-6.3.2-win-x64.msi"), ("v6.4.0", "mattermost-desktop-6.4.0-win-x64.msi")]),
    ("rocketchat", &[("4.19.3", "rocketchat-4.19.3-win-x64.msi"), ("4.19.4", "rocketchat-4.19.4-win-x64.msi")]),
    ("zeal", &[("v0.9.1", "zeal-0.9.1-windows-x64.msi"), ("v0.9.2", "zeal-0.9.2-windows-x64.msi")]),
    ("yubico-authenticator", &[("7.5.0", "yubico-authenticator-7.5.0-win-x64.msi"), ("7.5.1", "yubico-authenticator-7.5.1-win-x64.msi")]),
    ("blinko", &[("1.8.8", "Blinko_1.8.8_x64_en-US.msi"), ("1.8.9", "Blinko_1.8.9_x64_en-US.msi")]),
    ("lap", &[("v0.4.0", "Lap_0.4.0_x64_en-US.msi"), ("v0.4.1", "Lap_0.4.1_x64_en-US.msi")]),
    ("lrcget", &[("2.2.1", "LRCGET_2.2.1_x64_en-US.msi"), ("2.2.2", "LRCGET_2.2.2_x64_en-US.msi")]),
    ("solomd", &[("v5.4.5", "SoloMD_5.4.5_x64_en-US.msi"), ("v5.4.6", "SoloMD_5.4.6_x64_en-US.msi"), ("v5.5.6", "SoloMD_5.5.6_x64_en-US.msi")]),
    ("opendeck", &[("v2.14.2", "OpenDeck_2.14.2_x64_en-US.msi"), ("v2.14.3", "OpenDeck_2.14.3_x64_en-US.msi")]),
    ("beekeeper-studio", &[("v6.3.2", "Beekeeper-Studio-6.3.2.msi"), ("v6.3.3", "Beekeeper-Studio-6.3.3.msi")]),
    ("clypra", &[("v1.7.3", "Clypra_1.7.3_x64_en-US.msi"), ("v1.7.4", "Clypra_1.7.4_x64_en-US.msi"), ("v1.9.3", "Clypra_1.9.3_x64_en-US.msi")]),
    ("wasabi-wallet", &[("v2.8.4", "Wasabi-2.8.4.msi"), ("v2.8.5", "Wasabi-2.8.5.msi")]),
    ("dashbeam", &[("v0.7.1", "DashBeam_0.7.1_x64_en-US.msi"), ("v0.7.2", "DashBeam_0.7.2_x64_en-US.msi")]),
    ("capptivo", &[("v1.0.3", "Capptivo_1.0.3_x64_en-US.msi"), ("v1.0.4", "Capptivo_1.0.4_x64_en-US.msi")]),
    ("game-save-manager", &[("v1.6.0", "RGSM_1.6.0_x64_en-US.msi"), ("v1.8.0", "RGSM_1.8.0_x64_en-US.msi")]),
    ("linux-command-library", &[("v4.9.1", "LinuxCommandLibrary-4.9.1-windows.msi"), ("v4.9.2", "LinuxCommandLibrary-4.9.2-windows.msi")]),
    ("mouzi", &[("v0.2.0", "Mouzi_0.2.0_x64_en-US.msi"), ("v0.2.1", "Mouzi_0.2.1_x64_en-US.msi")]),
    ("hula", &[("v3.0.8", "HuLa_3.0.8_x64_zh-CN.msi"), ("v3.0.9", "HuLa_3.0.9_x64_zh-CN.msi")]),
    (
        "markeron",
        &[("v2.35.4", "MarkerOn_2.35.4_x64_zh-CN.msi"), ("v2.35.5", "MarkerOn_2.35.5_x64_zh-CN.msi"), ("v2.49.0", "MarkerOn_2.49.0_x64_zh-CN.msi")],
    ),
    ("mimi", &[("v1.7.10", "mimi_1.7.10_x64_en-US.msi"), ("v1.7.11", "mimi_1.7.11_x64_en-US.msi")]),
    ("readany", &[("v1.3.6", "ReadAny_1.3.6_x64_en-US.msi"), ("v1.3.7", "ReadAny_1.3.7_x64_en-US.msi")]),
    ("open-dronelog", &[("3.3.3", "Open.DroneLog_3.3.3_x64_en-US.msi"), ("3.4.0", "Open.DroneLog_3.4.0_x64_en-US.msi")]),
    (
        "koharu",
        &[("0.102.1", "koharu_0.102.1_x64_en-US.msi"), ("0.102.2", "koharu_0.102.2_x64_en-US.msi"), ("0.119.1", "Koharu_0.119.1_x64_en-US.msi")],
    ),
    ("ueli", &[("v9.29.0", "Ueli-9.29.0.msi"), ("v9.29.1", "Ueli-9.29.1.msi")]),
    ("kensaku", &[("v1.0.19", "kensaku_1.0.19_x64_en-US.msi"), ("v1.0.20", "kensaku_1.0.20_x64_en-US.msi")]),
    ("gmpublisher", &[("2.12.2", "gmpublisher_2.12.2_x64_en-US.msi"), ("3.0.0", "gmpublisher_3.0.0_x64_en-US.msi")]),
    ("frpc-desktop", &[("v2.0.2", "Frpc-Desktop_2.0.2_x64_en-US.msi"), ("v2.0.3", "Frpc-Desktop_2.0.3_x64_en-US.msi")]),
    ("anki", &[("26.09.3", "anki-26.09.3-win-x64.msi"), ("26.11", "anki-26.11-win-x64.msi")]),
    ("atomic-chat", &[("v2.4.7", "Atomic.Chat_2.4.7_x64_en-US.msi")]),
    ("audacity", &[("Audacity-4.0.1", "audacity-win-4.0.1-x86_64.msi"), ("Audacity-4.0.2", "audacity-win-4.0.2-x86_64.msi")]),
    ("drawpile", &[("2.3.0", "Drawpile-2.3.0-x86_64.msi")]),
    ("flameshot", &[("v14.0.0", "Flameshot-14.0.0-win64.msi")]),
    ("jasp", &[("v0.98.8", "JASP-0.98.8-Community.msi"), ("v0.99.0", "JASP-0.99.0-Community.msi")]),
    ("locally-uncensored", &[("v3.1.2", "Locally.Uncensored_3.1.2_x64_en-US.msi"), ("v3.1.3", "Locally.Uncensored_3.1.3_x64_en-US.msi")]),
    ("musescore", &[("v4.7.6", "MuseScore-Studio-4.7.6.261022093-x86_64.msi")]),
    ("nomacs", &[("3.22.4", "nomacs-setup-x64.msi")]),
    ("openpencil", &[("v0.16.0", "OpenPencil_0.16.0_x64_en-US.msi"), ("v0.17.0", "OpenPencil_0.17.0_x64_en-US.msi")]),
    ("pdfarranger", &[("1.13.0", "pdfarranger-1.13.0-windows-installer.msi")]),
    ("pdfsam-basic", &[("v6.0.10", "pdfsam-basic-6.0.10-windows-x64.msi")]),
    ("qalculate", &[("v5.11.0", "qalculate-5.11.0-x64.msi"), ("v5.12.0", "qalculate-5.12.0-x64.msi")]),
    ("qownnotes", &[("v26.11.15", "QOwnNotes.msi"), ("v26.12.9", "QOwnNotes.msi")]),
    ("screentogif", &[("2.43.1", "ScreenToGif.2.43.1.Setup.x64.msi")]),
    (
        "nightingale",
        &[
            ("v1.4.0", "Nightingale_1.4.0_x64_en-US.msi"),
            ("v1.4.1", "Nightingale_1.4.1_x64_en-US.msi"),
            ("v1.5.0", "Nightingale_1.5.0_x64_en-US.msi"),
        ],
    ),
    ("markflowy", &[("v1.4.0", "MarkFlowy_v1.4.0_x64.msi"), ("v1.4.1", "MarkFlowy_v1.4.1_x64.msi"), ("v1.4.2", "MarkFlowy_v1.4.2_x64.msi")]),
    ("dbx", &[("v0.6.75", "DBX_0.6.75_x64_en-US.msi"), ("v0.6.76", "DBX_0.6.76_x64_en-US.msi"), ("v0.6.79", "DBX_0.6.79_x64_en-US.msi")]),
    (
        "geolibre",
        &[
            ("v3.10.1", "GeoLibre.Desktop_3.10.1_x64_en-US.msi"),
            ("v3.11.0", "GeoLibre.Desktop_3.11.0_x64_en-US.msi"),
            ("v3.13.0", "GeoLibre.Desktop_3.13.0_x64_en-US.msi"),
        ],
    ),
    ("wealthfolio", &[("v3.13.0", "Wealthfolio_3.13.0_x64_en-US.msi"), ("v3.13.1", "Wealthfolio_3.13.1_x64_en-US.msi")]),
    ("owncloud-client", &[("v7.1.1", "ownCloud-7.1.1.19543.x64.msi"), ("v7.2.0", "ownCloud-7.2.0.20063.x64.msi")]),
];

/// Every receipted file the cards weigh exactly: the lot's third-party packages on Linux x64,
/// the reviewed AppImages on Linux x64, the reviewed disk images on macOS, and every reviewed
/// Windows installer the catalog, the verified versions, and the shared index name.
/// Sorted by id, system, tag.
pub fn card_exact() -> Vec<CardExact> {
    let mut out = Vec::new();
    for recipe in crate::linux_lot::RECIPES {
        for receipt in crate::linux_lot::receipts_of(recipe.id) {
            out.push(CardExact { id: recipe.id, system: "linux", tag: receipt.tag, name: receipt.name, size: receipt.size, kind: recipe.kind });
        }
    }
    for &(id, repo) in crate::linux_receipts::APPS {
        for receipt in crate::linux_receipts::RECEIPTS.iter().filter(|receipt| receipt.repo == repo) {
            out.push(CardExact {
                id,
                system: "linux",
                tag: receipt.tag.to_string(),
                name: receipt.name.to_string(),
                size: receipt.size,
                kind: PackageKind::AppImage,
            });
        }
    }
    for &(id, repo) in crate::mac_receipts::APPS {
        for receipt in crate::mac_receipts::RECEIPTS.iter().filter(|receipt| receipt.repo == repo) {
            out.push(CardExact {
                id,
                system: "macos",
                tag: receipt.tag.to_string(),
                name: receipt.name.to_string(),
                size: receipt.size,
                kind: PackageKind::Dmg,
            });
        }
    }
    // The reviewed Windows installers: the real tags of the catalog (`curated.json`) and
    // of the verified versions, plus every receipted (id, tag) of the shared index, so the
    // file also carries the historic tags the first two sources no longer name. Only the
    // files the receipts pin are emitted, with their sizes.
    let mut windows: BTreeSet<(&'static str, String, String, u64)> = BTreeSet::new();
    for app in crate::curated::bundled() {
        if let Some(release) = &app.release {
            for asset in crate::release::reviewed_windows_msi_exact(&app.id, &release.version) {
                windows.insert((app.id.as_str(), release.version.clone(), asset.name, asset.size));
            }
        }
    }
    if let Some(rows) = crate::verified_versions::bundled().get("windows").and_then(|architectures| architectures.get("x64")) {
        for (id, tag) in rows {
            if tag.as_str() == crate::verified_versions::UNKNOWN {
                continue;
            }
            for asset in crate::release::reviewed_windows_msi_exact(id, tag) {
                windows.insert((id.as_str(), tag.clone(), asset.name, asset.size));
            }
        }
    }
    for &(id, releases) in WINDOWS_MSI_RECEIPTS {
        for &(tag, name) in releases {
            for asset in crate::release::reviewed_windows_msi_exact(id, tag).into_iter().filter(|asset| asset.name == name) {
                windows.insert((id, tag.to_string(), asset.name, asset.size));
            }
        }
    }
    for (id, tag, name, size) in windows {
        out.push(CardExact { id, system: "windows", tag, name, size, kind: PackageKind::Msi });
    }
    out.sort_by(|a, b| (a.id, a.system, a.tag.as_str()).cmp(&(b.id, b.system, b.tag.as_str())));
    out
}

/// The file a card weighs for `release` on `system` (`"linux"`, `"macos"`, `"windows"`):
/// the receipted file when the release carries it, the one Install takes, else `None`, and the
/// card keeps its interval (or nothing) as before. On Windows the core already has the tag and
/// the id, so it verifies the recipe and queries the reviewed receipts directly, for any
/// receipted tag. Without a receipt no file is installable, so a newer release never weighs
/// a file the launcher cannot install (review of #533). The release watcher applies the same
/// rule from `card-weights.json` (#324).
pub fn card_asset<'a>(release: &'a Release, id: &str, system: &str) -> Option<(&'a Asset, PackageKind)> {
    if system == "windows" {
        let receipted = crate::release::reviewed_windows_msi_exact(id, &release.tag);
        let found = release.assets.iter().find(|asset| receipted.iter().any(|receipt| receipt.name == asset.name && receipt.size == asset.size))?;
        return Some((found, PackageKind::Msi));
    }
    let exact = card_exact().into_iter().find(|exact| exact.id == id && exact.system == system && exact.tag == release.tag)?;
    let found = release.assets.iter().find(|asset| asset.name == exact.name && asset.size == exact.size)?;
    Some((found, exact.kind))
}

const VERIFIED_ON_WINDOWS: Platform = Platform { os: Os::Windows, arch: Arch::X64 };
const VERIFIED_ON_MAC: Platform = Platform { os: Os::MacOs, arch: Arch::Arm64 };
const VERIFIED_ON_LINUX: Platform = Platform { os: Os::Linux, arch: Arch::X64 };

/// The 15 official Craft apps (#204): the only apps whose installed copies keep their updates
/// where the offer gate no longer passes. Everywhere else the gate applies, new or installed.
pub const OFFICIAL_CRAFT_SUITE: [&str; 15] = [
    "photocraft",
    "vectorcraft",
    "filmcraft",
    "lightcraft",
    "pdfcraft",
    "effectcraft",
    "anicraft",
    "designcraft",
    "figcraft",
    "soundcraft",
    "wordcraft",
    "deckcraft",
    "cadcraft",
    "gridcraft",
    "texturecraft",
];

/// Whether `stems` belong to one of the 15 official Craft apps (#204).
pub fn official_craft_suite(stems: &[&str]) -> bool {
    stems.iter().any(|stem| OFFICIAL_CRAFT_SUITE.contains(stem))
}

/// The systems an app with a partial recipe was verified on: the same systems as `verified-platforms.json`, which a test
/// compares (#149). Windows x64 is the reviewed MSI; Linux x64 an AppImage, a DEB or the Flathub route; Mac arm64 a DMG.
pub(crate) const VERIFIED_SYSTEMS: [(&str, &[Platform]); 48] = [
    ("atomic-chat", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("pdfsam-basic", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("qownnotes", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("drawpile", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("flameshot", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("nomacs", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("qalculate", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("pdfarranger", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("jasp", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("labplot", &[VERIFIED_ON_LINUX]),
    ("wireshark", &[VERIFIED_ON_LINUX]),
    ("screentogif", &[VERIFIED_ON_WINDOWS]),
    ("locally-uncensored", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("solidcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("mailcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("nextcloud-desktop", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("ruffle", &[VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("pixelorama", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("peazip", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("sigil", &[VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("karing", &[VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("aiderdesk", &[VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("openclaw", &[VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("localai", &[VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("openmausbot", &[VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("codenomad", &[VERIFIED_ON_LINUX]),
    ("chainner", &[VERIFIED_ON_LINUX]),
    ("rescuezilla", &[VERIFIED_ON_LINUX]),
    ("sonic-visualiser", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("rocketchat", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("zeal", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    ("solomd", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX, VERIFIED_ON_MAC]),
    ("opendeck", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_LINUX]),
    // The 15 official Craft apps (#204): offered only where the verified list proves them
    // (Windows x64, Mac arm64, Linux x64), not on Mac Intel, Linux arm64 or FreeBSD.
    ("photocraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("vectorcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("filmcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("lightcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("pdfcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("effectcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("anicraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("designcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("figcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("soundcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("wordcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("deckcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("cadcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("gridcraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
    ("texturecraft", &[VERIFIED_ON_WINDOWS, VERIFIED_ON_MAC, VERIFIED_ON_LINUX]),
];

fn verified_systems(stems: &[&str]) -> Option<&'static [Platform]> {
    VERIFIED_SYSTEMS.iter().find(|(id, _)| stems.contains(id)).map(|(_, systems)| *systems)
}

/// Recipe validation is separate from the publisher's list of supported platforms.
pub fn recipe_platform_verified(stems: &[&str], platform: Platform) -> bool {
    #[cfg(feature = "test-support")]
    if platform.os == Os::Windows && stems.iter().any(|id| crate::test_windows::matches(id)) {
        return platform.arch == Arch::X64;
    }
    use crate::curated::{
        ACTIVITYWATCH, AUDACITY, CRYPTOMATOR, DRAWIO, ENTE_AUTH, GODOT, HANDBRAKE, HANDY, IINA, JOPLIN, KEEPASSXC, KOPIA, LIBREOFFICE, LOCALSEND,
        MEETILY, NEOVIDE, OBS_STUDIO, PINTA, RIZZO_PII, SHOTCUT, STATS, TERMIX, TRANSMISSION, WHISPERING, ZED,
    };

    let mac_arm64 = Platform { os: Os::MacOs, arch: Arch::Arm64 };
    let linux_x64 = Platform { os: Os::Linux, arch: Arch::X64 };
    if platform.os == Os::Windows
        && stems.iter().any(|id| crate::release::reviewed_windows_zip_repo(id).is_some() || crate::release::reviewed_windows_setup_repo(id).is_some())
    {
        return platform.arch == Arch::X64;
    }
    if stems.contains(&crate::curated::KOPIA.id) && platform.os == Os::Windows {
        return platform.arch == Arch::X64;
    }
    if stems.contains(&crate::curated::CUTTER.id) && platform.os == Os::Windows {
        return platform.arch == Arch::X64;
    }
    if stems.contains(&crate::curated::GODOT.id) && platform.os == Os::Windows {
        return platform.arch == Arch::X64;
    }
    if stems.contains(&crate::curated::MATERIAL_MAKER.id) && platform.os == Os::Windows {
        return platform.arch == Arch::X64;
    }
    if stems.contains(&crate::curated::LOGSEQ_DB.id) && platform.os == Os::Windows {
        return platform.arch == Arch::X64;
    }
    if stems.contains(&crate::curated::APPFLOWY.id) && platform.os == Os::Windows {
        return platform.arch == Arch::X64;
    }
    if stems.contains(&crate::curated::FURNACE.id) {
        return platform == linux_x64 || platform == Platform { os: Os::Windows, arch: Arch::X64 };
    }
    if stems.contains(&crate::curated::CAESIUM.id) {
        return platform == Platform { os: Os::Windows, arch: Arch::X64 };
    }
    if [crate::curated::FREAC.id, crate::curated::MOONLIGHT.id, crate::curated::KANDO.id].iter().any(|id| stems.contains(id))
        && platform.os == Os::Windows
    {
        return platform.arch == Arch::X64;
    }
    // Czkawka has no verified package anywhere: only the macOS consent recipe installs it.
    if stems.contains(&crate::curated::CZKAWKA.id) {
        return false;
    }
    // A reviewed `.tar.gz` app folder is verified on Linux x86_64 and on no other system: these apps have no other route.
    // Duplicati keeps its other routes (its Windows MSI): the recipe only adds Linux x86_64.
    if crate::archivi_linux::recipe(stems).is_some() && (platform == linux_x64 || !stems.contains(&crate::curated::DUPLICATI.id)) {
        return platform == linux_x64 || (stems.contains(&crate::curated::SUBTITLE_EDIT.id) && platform == mac_arm64);
    }
    if stems.contains(&crate::curated::UMI_OCR.id) {
        return platform == linux_x64;
    }
    if stems.contains(&crate::curated::KOBOLDCPP.id) {
        return platform == linux_x64;
    }
    if [crate::curated::GANTTPROJECT.id, crate::curated::ESEARCH.id].iter().any(|id| stems.contains(id)) {
        return platform == linux_x64;
    }
    // A package with a receipt is verified on Linux x86_64; every other system keeps the rules below.
    if platform == linux_x64 && crate::linux_lot::recipe(stems).is_some() {
        return true;
    }
    if platform.os == Os::MacOs && [crate::curated::RUFFLE.id, crate::curated::SIGIL.id].iter().any(|id| stems.contains(id)) {
        return platform == mac_arm64;
    }
    if platform.os == Os::Windows && stems.iter().any(|id| crate::release::reviewed_windows_msi_repo(id).is_some()) {
        return platform.arch == Arch::X64;
    }
    // The lot's AppImages are x86_64: Linux x64 is verified, every other system keeps the rule it had.
    if crate::release::linux_lot_appimage(stems) && platform == linux_x64 {
        return true;
    }
    // Signed DMG pairs exercised in the isolated Air profile with a GUI Keychain broker (#280).
    if stems.contains(&crate::curated::DOOP.id) {
        return platform == mac_arm64;
    }
    if platform == mac_arm64
        && [crate::curated::KOHARU.id, crate::curated::DASHBEAM.id, crate::curated::WASABI_WALLET.id].iter().any(|id| stems.contains(id))
    {
        return true;
    }
    // Signed disk-image pair proved by the text-only Mac cycle of 7 December.
    if platform == mac_arm64 && stems.contains(&crate::curated::SOLOMD.id) {
        return true;
    }
    if platform == mac_arm64 && [crate::curated::FRESCOBALDI.id, crate::curated::FRPC_DESKTOP.id].iter().any(|id| stems.contains(id)) {
        return true;
    }
    // Known to the launcher only for their reviewed Windows x64 MSI (#103): elsewhere they keep
    // the route they had before, Flathub on Linux and none on macOS.
    if [
        crate::curated::DUPLICATI.id,
        crate::curated::NORMCAP.id,
        crate::curated::KSNIP.id,
        crate::curated::FRESCOBALDI.id,
        crate::curated::PDF4QT.id,
        crate::curated::SONIC_VISUALISER.id,
        crate::curated::MUMBLE.id,
        crate::curated::LOGSEQ.id,
        crate::curated::MATTERMOST.id,
        crate::curated::ROCKET_CHAT.id,
        crate::curated::ZEAL.id,
        crate::curated::YUBICO_AUTHENTICATOR.id,
        crate::curated::BLINKO.id,
        crate::curated::LAP.id,
        crate::curated::LRCGET.id,
        crate::curated::SOLOMD.id,
        crate::curated::OPENDECK.id,
        crate::curated::BEEKEEPER_STUDIO.id,
        crate::curated::CLYPRA.id,
        crate::curated::WASABI_WALLET.id,
        crate::curated::DASHBEAM.id,
        crate::curated::CAPPTIVO.id,
        crate::curated::GAME_SAVE_MANAGER.id,
        crate::curated::LINUX_COMMAND_LIBRARY.id,
        crate::curated::MOUZI.id,
        crate::curated::HULA.id,
        crate::curated::MARKERON.id,
        crate::curated::MIMI.id,
        crate::curated::READANY.id,
        crate::curated::OPEN_DRONELOG.id,
        crate::curated::KOHARU.id,
        crate::curated::UELI.id,
        crate::curated::KENSAKU.id,
        crate::curated::GMPUBLISHER.id,
        crate::curated::FRPC_DESKTOP.id,
        crate::curated::NIGHTINGALE.id,
        crate::curated::MARKFLOWY.id,
        crate::curated::DBX.id,
        crate::curated::GEOLIBRE.id,
        crate::curated::WEALTHFOLIO.id,
        crate::curated::OWNCLOUD_CLIENT.id,
    ]
    .iter()
    .any(|id| stems.contains(id))
    {
        return false;
    }
    if [crate::curated::PENCIL2D.id, crate::curated::SHOTCUT.id].iter().any(|id| stems.contains(id))
        && platform == (Platform { os: Os::Windows, arch: Arch::X64 })
    {
        return true;
    }
    if stems.contains(&crate::curated::NOTEPAD_NEXT.id) && platform.os == Os::Windows {
        return false;
    }
    // Apps whose recipe covers some systems only are offered exactly where the catalog verified them (#149).
    if let Some(systems) = verified_systems(stems) {
        return systems.contains(&platform);
    }
    if ["drawio", "audacity", "nextcloud-desktop", "cryptomator", "joplin", "notepadnext", "rapidraw", "rustdesk", "activitywatch"]
        .iter()
        .any(|id| stems.contains(id))
        && platform.os == Os::Linux
    {
        return platform == linux_x64;
    }
    // bolt.diy and OpenHands got their identity with the 29 November lot, for Linux x64 only.
    if [crate::curated::BOLT_DIY.id, crate::curated::OPENHANDS_CANVAS.id].iter().any(|id| stems.contains(id)) {
        return platform == linux_x64;
    }
    if crate::release::qualified_linux_appimage_recipe(stems).is_some() && !crate::release::linux_lot_appimage(stems) {
        return platform == linux_x64
            || (platform == mac_arm64
                && ([crate::curated::DYAD.id, NEOVIDE.id, crate::curated::OPENSCREEN.id, crate::curated::TERMIX.id]
                    .iter()
                    .any(|id| stems.contains(id))
                    || crate::release::qualified_mac_dmg_recipe(stems).is_some()));
    }
    if [
        crate::curated::DBEAVER_CE.id,
        crate::curated::GHOST_DOWNLOADER.id,
        crate::curated::LOSSLESSCUT.id,
        crate::curated::MUSESCORE.id,
        crate::curated::ONLYOFFICE.id,
        crate::curated::ORCA_SLICER.id,
        crate::curated::PRUSA_SLICER.id,
        crate::curated::ZETTLR.id,
    ]
    .iter()
    .any(|id| stems.contains(id))
    {
        return platform == mac_arm64 || platform == linux_x64;
    }
    if stems.contains(&"craft-anything") {
        return platform == mac_arm64 || platform == linux_x64;
    }
    if crate::release::qualified_mac_dmg_recipe(stems).is_some() {
        // A lot AppImage app that also has a reviewed Mac DMG keeps its old rule off macOS.
        if crate::release::linux_lot_appimage(stems) && platform.os != Os::MacOs {
            return true;
        }
        return platform == mac_arm64;
    }
    if ["nextcloud-desktop", "notepadnext", "rapidraw", "rustdesk"].iter().any(|id| stems.contains(id)) {
        return false;
    }
    if [
        OBS_STUDIO.id,
        KOPIA.id,
        TRANSMISSION.id,
        IINA.id,
        HANDBRAKE.id,
        MEETILY.id,
        RIZZO_PII.id,
        AUDACITY.id,
        KEEPASSXC.id,
        LIBREOFFICE.id,
        JOPLIN.id,
        SHOTCUT.id,
        PINTA.id,
        ZED.id,
        DRAWIO.id,
        STATS.id,
        WHISPERING.id,
        ENTE_AUTH.id,
        CRYPTOMATOR.id,
        ACTIVITYWATCH.id,
        GODOT.id,
        TERMIX.id,
        NEOVIDE.id,
        crate::curated::KEYCASTR.id,
        crate::curated::MACCY.id,
        crate::curated::NETNEWSWIRE.id,
        crate::curated::STELLARIUM.id,
        crate::curated::ALT_TAB.id,
        crate::curated::AMETHYST.id,
        crate::curated::HIDDEN_BAR.id,
        crate::curated::SWIFTBAR.id,
        crate::curated::SLOTH.id,
        crate::curated::GITHUB_DESKTOP.id,
        crate::curated::ITERM2.id,
        crate::curated::ITSYCAL.id,
        crate::curated::LOOP.id,
        crate::curated::DYAD.id,
        crate::curated::HAMMERSPOON.id,
        crate::curated::ICE.id,
        crate::curated::PICARD.id,
        crate::curated::LAPCE.id,
        crate::curated::VORTA.id,
        crate::curated::SOLVESPACE.id,
        crate::curated::DOSBOX_STAGING.id,
        crate::curated::VIBE.id,
        crate::curated::OPENSCREEN.id,
        crate::curated::ACTUAL_BUDGET.id,
        crate::curated::APPFLOWY.id,
        crate::curated::BLOCKBENCH.id,
        crate::curated::DB_BROWSER_SQLITE.id,
        crate::curated::SUPER_PRODUCTIVITY.id,
    ]
    .iter()
    .any(|id| stems.contains(id))
    {
        return platform == mac_arm64;
    }
    use crate::curated::{MUSESCORE, OPENSHOT, ORCA_SLICER, PENCIL2D};
    if [PENCIL2D, OPENSHOT, MUSESCORE, ORCA_SLICER].iter().any(|app| stems.contains(&app.id)) {
        return platform == linux_x64;
    }
    if stems.contains(&LOCALSEND.id) {
        return platform == mac_arm64 || platform == linux_x64 || platform == Platform { os: Os::Windows, arch: Arch::X64 };
    }
    if [HANDY.id, crate::curated::NAPS2.id].iter().any(|id| stems.contains(id)) {
        return platform == mac_arm64 || platform == linux_x64;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notepadnext_without_runtime_is_not_offered_on_windows() {
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        assert!(!recipe_platform_verified(&[crate::curated::NOTEPAD_NEXT.id], windows));
    }

    #[test]
    fn reviewed_windows_zips_reject_changed_bytes_and_other_architectures() {
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let other_arch = Platform { os: Os::Windows, arch: Arch::Arm64 };
        for (app, tags) in [
            (crate::curated::PENCIL2D, ["v0.7.1", "v0.7.2"]),
            (crate::curated::SHOTCUT, ["v26.9.27", "v26.11.15"]),
            (crate::curated::PIXELORAMA, ["v1.2.3", "v1.2.4"]),
            (crate::curated::PEAZIP, ["11.4.0", "11.5.0"]),
        ] {
            for tag in tags {
                let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
                let (asset, kind) = pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).expect("reviewed ZIP");
                assert_eq!(kind, PackageKind::PortableZip);
                let name = asset.name.clone();
                assert!(pick_asset(&release, &[app.id], other_arch, &[PackageKind::PortableZip]).is_none());
                let asset = release.assets.iter_mut().find(|asset| asset.name == name).expect("ZIP");
                asset.sha256 = Some("0".repeat(64));
                assert!(pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
            }
        }
    }

    #[test]
    fn localsend_windows_zip_rejects_unproven_bytes_and_versions() {
        let app = crate::curated::LOCALSEND;
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        for tag in ["v1.18.2", "v1.19.0"] {
            let known = crate::release::release_from_sums(app.repo, tag, &[]);
            let (asset, _) = pick_asset(&known, &[app.id], windows, &[PackageKind::PortableZip]).expect("proven ZIP");
            assert_eq!(asset.name, format!("LocalSend-{}-windows-x86-64.zip", tag.trim_start_matches('v')));
        }
        let name = "LocalSend-1.19.0-windows-x86-64.zip";
        let body = serde_json::json!({"tag_name":"v1.19.0", "assets":[{
            "name": name, "browser_download_url": format!("https://github.com/{}/releases/download/v1.19.0/{name}", app.repo),
            "size": 26092132, "digest": "sha256:1b131a225e30bb46c7b4ffee23577716b2d0605108aded27899375033ff69abc"
        }]})
        .to_string();
        let release = crate::release::parse_github_release(&body, app.repo).expect("release");
        assert!(pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).is_some());
        let mut changed = release.clone();
        changed.assets[0].sha256 = Some("a".repeat(64));
        assert!(pick_asset(&changed, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
        let mut changed = release.clone();
        changed.assets[0].size += 1;
        assert!(pick_asset(&changed, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
        let other = body.replace("1.19.0", "1.20.0");
        let other = crate::release::parse_github_release(&other, app.repo).expect("other release");
        assert!(pick_asset(&other, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
    }

    #[test]
    fn material_maker_windows_zip_requires_the_proven_release_and_architecture() {
        let app = crate::curated::MATERIAL_MAKER;
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let arm = Platform { arch: Arch::Arm64, ..windows };
        for tag in ["1.7", "1.8"] {
            let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
            let (asset, kind) = pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).expect("reviewed Windows ZIP");
            assert_eq!(kind, PackageKind::PortableZip);
            assert_eq!(asset.name, format!("material_maker_{}_windows.zip", tag.replace('.', "_")));
            assert!(pick_asset(&release, &[app.id], arm, &[PackageKind::PortableZip]).is_none());
            let asset = release.assets.iter_mut().find(|asset| asset.name.ends_with(".zip")).expect("ZIP");
            asset.sha256 = Some("0".repeat(64));
            assert!(pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
        }
    }

    #[test]
    fn logseq_db_windows_zip_requires_the_proven_release_and_architecture() {
        let app = crate::curated::LOGSEQ_DB;
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let arm = Platform { arch: Arch::Arm64, ..windows };
        for tag in ["2.0.3", "2.0.4"] {
            let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
            let (asset, kind) = pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).expect("reviewed Windows ZIP");
            assert_eq!(kind, PackageKind::PortableZip);
            assert_eq!(asset.name, format!("Logseq-win-x64-{tag}.zip"));
            assert!(pick_asset(&release, &[app.id], arm, &[PackageKind::PortableZip]).is_none());
            let asset = release.assets.iter_mut().find(|asset| asset.name.ends_with(".zip")).expect("ZIP");
            asset.sha256 = Some("0".repeat(64));
            assert!(pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
        }
    }

    #[test]
    fn appflowy_windows_zip_requires_the_proven_release_and_architecture() {
        let app = crate::curated::APPFLOWY;
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let arm = Platform { arch: Arch::Arm64, ..windows };
        for tag in ["0.15.1", "0.15.2"] {
            let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
            let (asset, kind) = pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).expect("reviewed Windows ZIP");
            assert_eq!(kind, PackageKind::PortableZip);
            assert_eq!(asset.name, format!("AppFlowy-{tag}-windows-x86_64.zip"));
            assert!(pick_asset(&release, &[app.id], arm, &[PackageKind::PortableZip]).is_none());
            let asset = release.assets.iter_mut().find(|asset| asset.name.ends_with("windows-x86_64.zip")).expect("ZIP");
            asset.sha256 = Some("0".repeat(64));
            assert!(pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
        }
    }

    #[test]
    fn kopia_windows_zip_requires_the_reviewed_bytes() {
        let app = crate::curated::KOPIA;
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let arm = Platform { os: Os::Windows, arch: Arch::Arm64 };
        for tag in ["v0.23.0", "v0.23.1"] {
            let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
            let (asset, kind) = pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).expect("reviewed KopiaUI ZIP");
            assert_eq!(kind, PackageKind::PortableZip);
            assert_eq!(asset.name, format!("KopiaUI-{}-win.zip", tag.trim_start_matches('v')));
            assert!(pick_asset(&release, &[app.id], arm, &[PackageKind::PortableZip]).is_none());
            release.assets.iter_mut().find(|asset| asset.name.ends_with("-win.zip")).unwrap().sha256 = Some("0".repeat(64));
            assert!(pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
        }
    }

    #[test]
    fn cutter_windows_zip_requires_the_reviewed_bytes() {
        let app = crate::curated::CUTTER;
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let arm = Platform { os: Os::Windows, arch: Arch::Arm64 };
        for tag in ["v2.4.1", "v2.5.0"] {
            let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
            let (asset, kind) = pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).expect("reviewed Cutter ZIP");
            assert_eq!(kind, PackageKind::PortableZip);
            assert_eq!(asset.name, format!("Cutter-{tag}-Windows-x86_64.zip"));
            assert!(pick_asset(&release, &[app.id], arm, &[PackageKind::PortableZip]).is_none());
            release.assets.iter_mut().find(|asset| asset.name.ends_with("Windows-x86_64.zip")).unwrap().sha256 = Some("0".repeat(64));
            assert!(pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
        }
    }

    #[test]
    fn godot_windows_zip_requires_the_reviewed_editor_and_bytes() {
        let app = crate::curated::GODOT;
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let arm = Platform { os: Os::Windows, arch: Arch::Arm64 };
        for tag in ["4.7.1-stable", "4.7.2-stable"] {
            let mut release = crate::release::release_from_sums(app.release_repository(), tag, &[]);
            let (asset, kind) = pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).expect("reviewed editor");
            assert_eq!(kind, PackageKind::PortableZip);
            assert_eq!(asset.name, format!("Godot_v{tag}_win64.exe.zip"));
            assert!(pick_asset(&release, &[app.id], arm, &[PackageKind::PortableZip]).is_none());
            release.assets.iter_mut().find(|asset| asset.name.ends_with("win64.exe.zip")).unwrap().sha256 = Some("0".repeat(64));
            assert!(pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
        }
    }

    /// The table rule against a table built here, so it is checked even while the real table is empty: a ZIP is taken only
    /// when it is the exact receipt, on Windows x64, from a stable release whose tag names the version.
    #[test]
    fn a_table_zip_without_its_receipt_or_with_other_bytes_or_off_x64_is_refused() {
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let repo = "someone/app";
        let name = "app-1.2.3-win.zip";
        let receipt = Asset {
            name: name.into(),
            size: 1000,
            url: format!("https://github.com/{repo}/releases/download/v1.2.3/{name}"),
            sha256: Some("a".repeat(64)),
        };
        let release_with = |asset: Asset, prerelease: bool| {
            let mut release = crate::release::release_from_sums(repo, "v1.2.3", &[]);
            release.assets = vec![asset];
            release.prerelease = prerelease;
            release
        };
        let reviewed = [receipt.clone()];
        let zip = [PackageKind::PortableZip];
        // The exact receipt is taken.
        let release = release_with(receipt.clone(), false);
        assert_eq!(
            table_zip_package(&release, repo, windows, &zip, &reviewed).map(|(asset, kind)| (asset.name.as_str(), kind)),
            Some((name, PackageKind::PortableZip))
        );
        // No receipt for it, other bytes (digest or size), or a different file name: refused.
        assert!(table_zip_package(&release, repo, windows, &zip, &[]).is_none(), "a ZIP without a receipt");
        let changed_digest = Asset { sha256: Some("b".repeat(64)), ..receipt.clone() };
        assert!(table_zip_package(&release_with(changed_digest, false), repo, windows, &zip, &reviewed).is_none(), "other digest");
        let changed_size = Asset { size: 1001, ..receipt.clone() };
        assert!(table_zip_package(&release_with(changed_size, false), repo, windows, &zip, &reviewed).is_none(), "other size");
        let other_name = Asset { name: "app-1.2.3-win-other.zip".into(), ..receipt.clone() };
        assert!(table_zip_package(&release_with(other_name, false), repo, windows, &zip, &reviewed).is_none(), "other file");
        // Not a stable release, not the right kind, not x64, not Windows: refused.
        assert!(table_zip_package(&release_with(receipt.clone(), true), repo, windows, &zip, &reviewed).is_none(), "a pre-release");
        assert!(table_zip_package(&release, repo, windows, &[PackageKind::Msi], &reviewed).is_none(), "an MSI request");
        for platform in
            [Platform { arch: Arch::Arm64, ..windows }, Platform { os: Os::Linux, ..windows }, Platform { os: Os::MacOs, arch: Arch::Arm64 }]
        {
            assert!(table_zip_package(&release, repo, platform, &zip, &reviewed).is_none(), "{platform:?}");
        }
    }

    /// The setup rule against receipts built here, so it is checked while the real table is still short: a setup program
    /// is taken only when it is the exact receipt, on Windows x64, from a stable release whose tag names the version.
    #[test]
    fn a_setup_program_without_its_receipt_or_with_other_bytes_or_off_x64_is_refused() {
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let repo = "someone/app";
        let name = "app-1.2.3-setup.exe";
        let receipt = Asset {
            name: name.into(),
            size: 1000,
            url: format!("https://github.com/{repo}/releases/download/v1.2.3/{name}"),
            sha256: Some("a".repeat(64)),
        };
        let release_with = |asset: Asset, tag: &str, prerelease: bool| {
            let mut release = crate::release::release_from_sums(repo, tag, &[]);
            release.assets = vec![asset];
            release.prerelease = prerelease;
            release
        };
        let reviewed = [receipt.clone()];
        let setup = [PackageKind::SetupExe];
        let release = release_with(receipt.clone(), "v1.2.3", false);
        assert_eq!(
            table_setup_package(&release, repo, windows, &setup, &reviewed).map(|(asset, kind)| (asset.name.as_str(), kind)),
            Some((name, PackageKind::SetupExe))
        );
        assert!(table_setup_package(&release, repo, windows, &setup, &[]).is_none(), "a setup without a receipt");
        let changed_digest = Asset { sha256: Some("b".repeat(64)), ..receipt.clone() };
        assert!(table_setup_package(&release_with(changed_digest, "v1.2.3", false), repo, windows, &setup, &reviewed).is_none(), "other digest");
        let no_digest = Asset { sha256: None, ..receipt.clone() };
        assert!(table_setup_package(&release_with(no_digest, "v1.2.3", false), repo, windows, &setup, &reviewed).is_none(), "no published digest");
        let changed_size = Asset { size: 1001, ..receipt.clone() };
        assert!(table_setup_package(&release_with(changed_size, "v1.2.3", false), repo, windows, &setup, &reviewed).is_none(), "other size");
        let other_name = Asset { name: "app-1.2.3-other-setup.exe".into(), ..receipt.clone() };
        assert!(table_setup_package(&release_with(other_name, "v1.2.3", false), repo, windows, &setup, &reviewed).is_none(), "other file");
        assert!(table_setup_package(&release_with(receipt.clone(), "v1.2.3", true), repo, windows, &setup, &reviewed).is_none(), "a pre-release");
        assert!(
            table_setup_package(&release_with(receipt.clone(), "nightly", false), repo, windows, &setup, &reviewed).is_none(),
            "a tag with no version"
        );
        assert!(
            table_setup_package(&release, repo, windows, &[PackageKind::Msi, PackageKind::PortableZip], &reviewed).is_none(),
            "setups not wanted"
        );
        for platform in
            [Platform { arch: Arch::Arm64, ..windows }, Platform { os: Os::Linux, ..windows }, Platform { os: Os::MacOs, arch: Arch::Arm64 }]
        {
            assert!(table_setup_package(&release, repo, platform, &setup, &reviewed).is_none(), "{platform:?}");
        }
    }

    /// Every app of the setup table is offered on Windows x64 only, at the exact reviewed bytes of each receipt.
    #[test]
    fn table_windows_setups_require_the_reviewed_bytes_and_x64() {
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let arm = Platform { arch: Arch::Arm64, ..windows };
        for setup in crate::windows_setups::APPS {
            for receipt in crate::windows_setups::RECEIPTS.iter().filter(|receipt| receipt.repo == setup.repo) {
                let mut release = crate::release::release_from_sums(setup.repo, receipt.tag, &[]);
                let (asset, kind) = pick_asset(&release, &[setup.id], windows, &[PackageKind::SetupExe]).expect("reviewed setup");
                assert_eq!((kind, asset.name.as_str()), (PackageKind::SetupExe, receipt.name));
                assert!(pick_asset(&release, &[setup.id], arm, &[PackageKind::SetupExe]).is_none());
                assert!(pick_asset(&release, &[setup.id], windows, &[PackageKind::Msi, PackageKind::PortableZip]).is_none());
                assert!(recipe_platform_verified(&[setup.id], windows) && !recipe_platform_verified(&[setup.id], arm));
                release.assets.iter_mut().find(|asset| asset.name == receipt.name).unwrap().sha256 = Some("0".repeat(64));
                assert!(
                    pick_asset(&release, &[setup.id], windows, &[PackageKind::SetupExe]).is_none(),
                    "changed bytes of {} {}",
                    setup.id,
                    receipt.tag
                );
            }
        }
    }

    /// Every app of the portable-ZIP table (`windows_zip_recipe`) is offered on Windows x64 only, at the exact reviewed bytes of each receipt.
    #[test]
    fn table_windows_zips_require_the_reviewed_bytes_and_x64() {
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let arm = Platform { arch: Arch::Arm64, ..windows };
        for (id, repo, ..) in crate::windows_zips::APPS {
            let receipts: Vec<_> = crate::windows_zips::RECEIPTS.iter().filter(|receipt| receipt.repo == *repo).collect();
            assert!(receipts.len() >= 2, "{id} needs the receipts of two versions");
            for receipt in receipts {
                let mut release = crate::release::release_from_sums(repo, receipt.tag, &[]);
                let (asset, kind) = pick_asset(&release, &[id], windows, &[PackageKind::PortableZip]).expect("reviewed ZIP");
                assert_eq!((kind, asset.name.as_str()), (PackageKind::PortableZip, receipt.name));
                assert!(pick_asset(&release, &[id], arm, &[PackageKind::PortableZip]).is_none());
                assert!(pick_asset(&release, &[id], windows, &[PackageKind::Msi]).is_none());
                assert!(recipe_platform_verified(&[id], windows) && !recipe_platform_verified(&[id], arm));
                release.assets.iter_mut().find(|asset| asset.name == receipt.name).unwrap().sha256 = Some("0".repeat(64));
                assert!(pick_asset(&release, &[id], windows, &[PackageKind::PortableZip]).is_none(), "changed bytes of {id} {}", receipt.tag);
            }
        }
    }

    #[test]
    fn furnace_windows_zip_requires_the_proven_release_and_architecture() {
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let arm = Platform { arch: Arch::Arm64, ..windows };
        for tag in ["v0.6.8.2", "v0.6.8.3"] {
            let mut release = crate::release::release_from_sums("tildearrow/furnace", tag, &[]);
            let (asset, kind) = pick_asset(&release, &["furnace"], windows, &[PackageKind::PortableZip]).expect("reviewed Furnace ZIP");
            assert_eq!(kind, PackageKind::PortableZip);
            assert_eq!(asset.name, format!("furnace-{}-win64.zip", tag.trim_start_matches('v')));
            assert!(pick_asset(&release, &["furnace"], arm, &[PackageKind::PortableZip]).is_none());
            release.assets[0].sha256 = Some("0".repeat(64));
            assert!(pick_asset(&release, &["furnace"], windows, &[PackageKind::PortableZip]).is_none());
        }
    }

    #[test]
    fn caesium_windows_zip_requires_the_exact_proven_release_bytes() {
        let app = crate::curated::CAESIUM;
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        for tag in ["v2.8.4", "v2.8.5"] {
            let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
            let (asset, kind) = pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).expect("reviewed Windows ZIP");
            assert_eq!(kind, PackageKind::PortableZip);
            assert!(asset.name.ends_with("-win-portable.zip"));
            release.assets[0].sha256 = Some("0".repeat(64));
            assert!(pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
        }
    }

    #[test]
    fn moonlight_windows_zip_requires_the_exact_proven_release_bytes() {
        let app = crate::curated::MOONLIGHT;
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        for tag in ["v6.1.0", "v6.2.0"] {
            let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
            let (asset, kind) = pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).expect("reviewed Windows ZIP");
            assert_eq!(kind, PackageKind::PortableZip);
            assert!(asset.name.starts_with("MoonlightPortable-x64-"));
            let asset = release.assets.iter_mut().find(|asset| asset.name.starts_with("MoonlightPortable-x64-")).expect("ZIP");
            asset.sha256 = Some("0".repeat(64));
            assert!(pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
        }
    }

    #[test]
    fn freac_windows_zip_requires_the_exact_proven_release_bytes() {
        let app = crate::curated::FREAC;
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        for tag in ["v1.1.6", "v1.1.7"] {
            let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
            let (asset, kind) = pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).expect("reviewed Windows ZIP");
            assert_eq!(kind, PackageKind::PortableZip);
            assert!(asset.name.ends_with("-windows-x64.zip"));
            let asset = release.assets.iter_mut().find(|asset| asset.name.ends_with("-windows-x64.zip")).expect("ZIP");
            asset.sha256 = Some("0".repeat(64));
            assert!(pick_asset(&release, &[app.id], windows, &[PackageKind::PortableZip]).is_none());
        }
    }

    #[test]
    fn ghost_downloader_selects_its_reviewed_linux_package() {
        let app = crate::curated::GHOST_DOWNLOADER;
        let release = crate::release::release_from_sums(app.repo, "v4.6.1", &[]);
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let (asset, kind) = pick_asset(&release, &[app.id], linux, &[PackageKind::AppImage]).expect("reviewed Linux AppImage");
        assert_eq!(kind, PackageKind::AppImage);
        assert_eq!(asset.name, "Ghost-Downloader-v4.6.1-Linux-x86_64.AppImage");
    }
    /// The tests' example app (#172): a made-up release is taken for it through the generic rule.
    const EXAMPLE: &str = crate::catalog::EXAMPLE_APP_ID;

    #[test]
    fn a_lot_appimage_app_with_a_mac_dmg_is_verified_on_apple_silicon_and_nowhere_it_was_not_proven() {
        let lu = [crate::curated::LOCALLY_UNCENSORED.id];
        assert!(recipe_platform_verified(&lu, Platform { os: Os::MacOs, arch: Arch::Arm64 }));
        assert!(!recipe_platform_verified(&lu, Platform { os: Os::MacOs, arch: Arch::X64 }));
        assert!(recipe_platform_verified(&lu, Platform { os: Os::Linux, arch: Arch::X64 }));
        assert!(!recipe_platform_verified(&lu, Platform { os: Os::Linux, arch: Arch::Arm64 }));
        assert!(!recipe_platform_verified(&lu, Platform { os: Os::FreeBsd, arch: Arch::X64 }));
    }

    /// Handy and draw.io on macOS (#164): a disk image is taken only when its name and digest are a receipt's
    /// (`reviewed_assets`); a release with the right name and any other digest, or none, is not.
    #[test]
    fn handy_and_drawio_take_a_mac_disk_image_only_with_its_receipt() {
        use crate::curated::{DRAWIO, HANDY};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let fake = |repo: &str, tag: &str, name: &str, sha256: Option<&str>| {
            let mut release = crate::release::release_from_sums(repo, tag, &[]);
            release.assets = vec![crate::release::Asset {
                name: name.to_string(),
                url: format!("{}{tag}/{name}", crate::release::download_prefix(repo)),
                size: 1_000_000,
                sha256: sha256.map(str::to_string),
            }];
            release
        };
        let picked = |app: &crate::CraftApp, release: &Release| {
            let stems: Vec<&str> = app.stems().collect();
            pick_asset(release, &stems, mac, &[PackageKind::Dmg]).map(|(asset, _)| asset.name.clone())
        };
        let random = "c".repeat(64);
        // The names the generic rule reads, and the publishers' real ones, on a release nobody reviewed.
        for (app, tag, version, names) in [
            (HANDY, "v9.8.7", "9.8.7", ["handy-9.8.7-macos-universal.dmg", "handy-9.8.7-macos-arm64.dmg", "Handy_9.8.7_aarch64.dmg"]),
            (DRAWIO, "v9.8.7", "9.8.7", ["draw.io-9.8.7-macos-arm64.dmg", "draw.io-9.8.7-macos-universal.dmg", "draw.io-arm64-9.8.7.dmg"]),
        ] {
            assert_eq!(release_version(&fake(app.repo, tag, names[0], None)), Some(version.to_string()));
            for name in names {
                for digest in [Some(random.as_str()), None] {
                    let release = fake(app.repo, tag, name, digest);
                    assert_eq!(picked(&app, &release), None, "{} takes {name} with digest {digest:?} and no receipt", app.id);
                }
            }
        }
        // A receipt's release is still taken, with its own asset; one changed digit or byte of size is not.
        for (app, tag) in [(HANDY, "v0.10.2"), (DRAWIO, "v32.7.4")] {
            let release = crate::release::release_from_sums(app.repo, tag, &[]);
            let name = picked(&app, &release).unwrap_or_else(|| panic!("{} lost its receipt's disk image", app.id));
            // Only Apple Silicon takes it, and a newer release without a receipt falls back to this one (#105).
            let intel = Platform { arch: Arch::X64, ..mac };
            let stems: Vec<&str> = app.stems().collect();
            assert!(pick_asset(&release, &stems, intel, &[PackageKind::Dmg]).is_none(), "{} on an Intel Mac", app.id);
            assert!(reviewed_recipe_on(&stems, mac), "{} is not on the macOS list the fallback reads", app.id);
            let receipt = release.assets.iter().find(|asset| asset.name == name).unwrap();
            let mut wrong_digest = release.clone();
            wrong_digest.assets.iter_mut().find(|asset| asset.name == name).unwrap().sha256 = Some(random.clone());
            assert_eq!(picked(&app, &wrong_digest), None, "{}: the receipt's name with another digest", app.id);
            let mut wrong_size = release.clone();
            wrong_size.assets.iter_mut().find(|asset| asset.name == name).unwrap().size = receipt.size + 1;
            assert_eq!(picked(&app, &wrong_size), None, "{}: the receipt's name with another size", app.id);
            let mut fork = release.clone();
            fork.assets.iter_mut().find(|asset| asset.name == name).unwrap().url =
                format!("https://github.com/someone/{}/releases/download/{tag}/{name}", app.id);
            assert_eq!(picked(&app, &fork), None, "{}: the receipt's file from another repository", app.id);
            let mut prerelease = release.clone();
            prerelease.prerelease = true;
            assert_eq!(picked(&app, &prerelease), None, "{}: a pre-release with the receipt's file", app.id);
            let mut moved = release.clone();
            moved.version = Some(crate::version::Version::new(9, 9, 9));
            assert_eq!(picked(&app, &moved), None, "{}: the receipt's file under another version", app.id);
        }
    }

    fn release_version(release: &Release) -> Option<String> {
        release.version.as_ref().map(ToString::to_string)
    }

    #[test]
    fn openscreen_and_neovide_route_only_reviewed_appimages_on_linux_x64() {
        use crate::curated::{NEOVIDE, OPENSCREEN};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        for (app, tags) in [(OPENSCREEN, &["v2.3.0", "v2.4.0"][..]), (NEOVIDE, &["0.17.3", "0.17.4", "0.17.5"])] {
            for tag in tags {
                let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
                assert!(pick_asset(&release, &[app.id], mac, &[PackageKind::Dmg]).is_some());
                assert!(pick_asset(&release, &[app.id], linux, &[PackageKind::AppImage]).is_some());
                assert!(pick_asset(&release, &[app.id], Platform { arch: Arch::Arm64, ..linux }, &[PackageKind::AppImage]).is_none());
                let asset = release.assets.iter_mut().find(|asset| asset.name.ends_with(".AppImage")).unwrap();
                asset.sha256 = Some("a".repeat(64));
                assert!(pick_asset(&release, &[app.id], linux, &[PackageKind::AppImage]).is_none());
            }
        }
    }

    #[test]
    fn craft_anything_uses_reviewed_dmg_on_apple_silicon() {
        let id = "craft-anything";
        let app = crate::CraftApp::by_id(id).unwrap();
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let select = |release: &Release, platform| pick_asset(release, &[id], platform, &[PackageKind::Dmg]).is_some();
        assert!(recipe_platform_verified(&[id], linux));
        for tag in ["v0.6.0", "v0.6.1"] {
            let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
            assert!(select(&release, mac));
            assert!(!select(&release, Platform { arch: Arch::X64, ..mac }));
            let dmg = release.assets.iter_mut().find(|asset| asset.name.ends_with(".dmg")).unwrap();
            dmg.sha256 = Some("a".repeat(64));
            assert!(!select(&release, mac));
        }
    }

    #[test]
    fn subtitle_edit_keeps_mac_and_adds_linux_x64() {
        let id = ["subtitle-edit"];
        assert!(recipe_platform_verified(&id, Platform { os: Os::Linux, arch: Arch::X64 }));
        assert!(recipe_platform_verified(&id, Platform { os: Os::MacOs, arch: Arch::Arm64 }));
        assert!(!recipe_platform_verified(&id, Platform { os: Os::Linux, arch: Arch::Arm64 }));
    }

    #[test]
    fn linux_command_library_keeps_windows_and_adds_linux_x64() {
        let id = ["linux-command-library"];
        assert!(recipe_platform_verified(&id, Platform { os: Os::Linux, arch: Arch::X64 }));
        assert!(recipe_platform_verified(&id, Platform { os: Os::Windows, arch: Arch::X64 }));
        assert!(!recipe_platform_verified(&id, Platform { os: Os::Linux, arch: Arch::Arm64 }));
        assert!(!recipe_platform_verified(&id, Platform { os: Os::MacOs, arch: Arch::Arm64 }));
    }

    #[test]
    fn apps_added_for_their_windows_msi_keep_their_reviewed_platforms() {
        for id in [
            "ksnip",
            "frescobaldi",
            "pdf4qt",
            "mumble",
            "logseq",
            "mattermost",
            "yubico-authenticator",
            "blinko",
            "lap",
            "lrcget",
            "beekeeper-studio",
            "clypra",
            "wasabi-wallet",
            "dashbeam",
            "capptivo",
            "game-save-manager",
            "linux-command-library",
            "mouzi",
            "hula",
            "markeron",
            "mimi",
            "readany",
            "open-dronelog",
            "koharu",
            "ueli",
            "kensaku",
            "gmpublisher",
            "frpc-desktop",
            "nightingale",
            "markflowy",
            "dbx",
            "geolibre",
            "wealthfolio",
            "owncloud-client",
        ] {
            for os in [Os::Windows, Os::MacOs, Os::Linux, Os::FreeBsd] {
                for arch in [Arch::X64, Arch::Arm64] {
                    let platform = Platform { os, arch };
                    let windows = os == Os::Windows && arch == Arch::X64;
                    let mac = ["koharu", "dashbeam", "wasabi-wallet", "frescobaldi", "frpc-desktop"].contains(&id)
                        && os == Os::MacOs
                        && arch == Arch::Arm64;
                    let linux = [
                        "linux-command-library",
                        "lrcget",
                        "clypra",
                        "mimi",
                        "readany",
                        "hula",
                        "mattermost",
                        "kensaku",
                        "dashbeam",
                        "lap",
                        "blinko",
                        "capptivo",
                        "frpc-desktop",
                        "koharu",
                        "ueli",
                        "wasabi-wallet",
                        "beekeeper-studio",
                    ]
                    .contains(&id)
                        && os == Os::Linux
                        && arch == Arch::X64;
                    assert_eq!(recipe_platform_verified(&[id], platform), windows || mac || linux, "{id} on {platform:?}");
                }
            }
        }
    }

    /// AnythingLLM has a reviewed Linux AppImage cycle next to its Mac one: Windows and the other targets are not marked verified.
    #[test]
    fn anythingllm_is_verified_on_linux_x64_and_mac_only() {
        for os in [Os::Windows, Os::MacOs, Os::Linux, Os::FreeBsd] {
            for arch in [Arch::X64, Arch::Arm64] {
                let platform = Platform { os, arch };
                let verified = (os == Os::Linux && arch == Arch::X64) || (os == Os::MacOs && arch == Arch::Arm64);
                assert_eq!(recipe_platform_verified(&["anythingllm"], platform), verified, "anythingllm on {platform:?}");
            }
        }
    }

    #[test]
    fn jasp_is_offered_only_where_the_catalog_verified_it() {
        // The relation: the GitHub recipe gate says yes exactly on the systems whose verified list names JASP.
        let list: serde_json::Value = serde_json::from_str(include_str!("../../../apps/shiftanything-tauri-proof/verified-platforms.json")).unwrap();
        let verified = |os: &str, arch: &str| list[os][arch].as_array().is_some_and(|ids| ids.iter().any(|id| id == "jasp"));
        for (os, name) in [(Os::Windows, "windows"), (Os::MacOs, "macos"), (Os::Linux, "linux"), (Os::FreeBsd, "freebsd")] {
            for (arch, arch_name) in [(Arch::X64, "x64"), (Arch::Arm64, "arm64")] {
                let platform = Platform { os, arch };
                assert_eq!(recipe_platform_verified(&["jasp"], platform), verified(name, arch_name), "jasp on {platform:?}");
            }
        }
    }

    /// What the launcher proved, per system: the verified list names the app, or its Flathub route covers the system.
    fn proven(list: &serde_json::Value, app: &crate::CraftApp, platform: Platform) -> bool {
        let (os, arch) = (
            match platform.os {
                Os::Windows => "windows",
                Os::MacOs => "macos",
                Os::Linux => "linux",
                Os::FreeBsd => "freebsd",
            },
            if platform.arch == Arch::X64 { "x64" } else { "arm64" },
        );
        list[os][arch].as_array().is_some_and(|ids| app.stems().any(|stem| ids.iter().any(|id| id == stem)))
            || crate::flathub::supported(app.id, platform)
    }

    fn verified_list() -> serde_json::Value {
        serde_json::from_str(include_str!("../../../apps/shiftanything-tauri-proof/verified-platforms.json")).unwrap()
    }

    const EVERY_SYSTEM: [Platform; 8] = [
        Platform { os: Os::Windows, arch: Arch::X64 },
        Platform { os: Os::Windows, arch: Arch::Arm64 },
        Platform { os: Os::MacOs, arch: Arch::X64 },
        Platform { os: Os::MacOs, arch: Arch::Arm64 },
        Platform { os: Os::Linux, arch: Arch::X64 },
        Platform { os: Os::Linux, arch: Arch::Arm64 },
        Platform { os: Os::FreeBsd, arch: Arch::X64 },
        Platform { os: Os::FreeBsd, arch: Arch::Arm64 },
    ];

    /// MaterialCraft still has a catalog path that offers Windows without a verified package.
    /// MailCraft left the exceptions after its Windows MSI cycle, and is gated by VERIFIED_SYSTEMS.
    const SUITE_OFFERED_WITHOUT_LIST: [&str; 1] = ["materialcraft"];

    #[test]
    fn no_card_offers_a_system_without_a_recipe_and_a_proof() {
        let list = verified_list();
        let mut offered_without_proof = vec![];
        for app in crate::curated::NATIVE_APPS.iter().filter(|app| !SUITE_OFFERED_WITHOUT_LIST.contains(&app.id)) {
            let stems: Vec<&str> = app.stems().collect();
            for platform in EVERY_SYSTEM {
                if recipe_platform_verified(&stems, platform) && !proven(&list, app, platform) {
                    offered_without_proof.push(format!("{} on {:?} {:?}", app.id, platform.os, platform.arch));
                }
            }
        }
        assert!(offered_without_proof.is_empty(), "offered without a recipe and a proof: {offered_without_proof:#?}");
    }

    #[test]
    fn the_written_exceptions_are_still_needed() {
        let list = verified_list();
        for id in SUITE_OFFERED_WITHOUT_LIST {
            let app = crate::curated::NATIVE_APPS.iter().find(|app| app.id == id).unwrap_or_else(|| panic!("{id} is not in the catalog any more"));
            let stems: Vec<&str> = app.stems().collect();
            assert!(
                EVERY_SYSTEM.iter().any(|platform| recipe_platform_verified(&stems, *platform) && !proven(&list, app, *platform)),
                "{id} no longer offers an unproven system: take it out of the exceptions"
            );
        }
    }

    #[test]
    fn apps_with_a_recipe_on_some_systems_are_offered_exactly_where_the_catalog_verified_them() {
        let list = verified_list();
        for (id, _) in VERIFIED_SYSTEMS {
            let app = crate::curated::NATIVE_APPS.iter().find(|app| app.id == id).unwrap_or_else(|| panic!("{id} is not in the catalog"));
            let stems: Vec<&str> = app.stems().collect();
            for platform in EVERY_SYSTEM {
                assert_eq!(recipe_platform_verified(&stems, platform), proven(&list, app, platform), "{id} on {platform:?}");
            }
        }
    }

    #[test]
    fn the_official_craft_apps_are_offered_only_where_the_list_proves_them() {
        let list = verified_list();
        for id in OFFICIAL_CRAFT_SUITE {
            assert!(!SUITE_OFFERED_WITHOUT_LIST.contains(&id), "{id} is still a written exception");
            let app = crate::curated::NATIVE_APPS.iter().find(|app| app.id == id).unwrap_or_else(|| panic!("{id} is not in the catalog"));
            let stems: Vec<&str> = app.stems().collect();
            for platform in EVERY_SYSTEM {
                assert_eq!(recipe_platform_verified(&stems, platform), proven(&list, app, platform), "{id} on {platform:?}");
                assert_eq!(offered_on(id, &stems, platform), proven(&list, app, platform), "{id} offered on {platform:?}");
            }
            // Named systems of the ticket: nothing on Mac Intel, Linux arm64 or FreeBSD; the proven three stay.
            for platform in [
                Platform { os: Os::MacOs, arch: Arch::X64 },
                Platform { os: Os::Linux, arch: Arch::Arm64 },
                Platform { os: Os::FreeBsd, arch: Arch::X64 },
                Platform { os: Os::FreeBsd, arch: Arch::Arm64 },
            ] {
                assert!(!offered_on(id, &stems, platform), "{id} offered on {platform:?} without a proof");
            }
            for platform in [
                Platform { os: Os::Windows, arch: Arch::X64 },
                Platform { os: Os::MacOs, arch: Arch::Arm64 },
                Platform { os: Os::Linux, arch: Arch::X64 },
            ] {
                assert!(offered_on(id, &stems, platform), "{id} no longer offered on {platform:?}");
            }
        }
    }

    #[test]
    fn an_installed_official_app_keeps_its_update_where_it_is_no_longer_offered() {
        // PhotoCraft's cycled universal image (mac_receipts) is the package an Intel copy updates with.
        let receipt = crate::mac_receipts::RECEIPTS.iter().find(|r| r.repo == "storytold/photocraft").expect("a PhotoCraft receipt");
        let release = Release {
            version: crate::version::parse(receipt.tag.trim_start_matches('v')),
            tag: receipt.tag.to_string(),
            assets: vec![crate::mac_receipts::asset_of(receipt)],
            ..Release::default()
        };
        let intel = Platform { os: Os::MacOs, arch: Arch::X64 };
        assert!(pick_asset(&release, &["photocraft"], intel, &[PackageKind::Dmg]).is_none(), "no new install on Mac Intel");
        let app = crate::curated::NATIVE_APPS.iter().find(|app| app.id == "photocraft").expect("PhotoCraft is in the catalog");
        assert!(!has_package_for(app, &release, intel), "no package for a new install on Mac Intel");
        assert!(has_package_for_update(app, &release, intel), "a package for the installed copy on Mac Intel");
        let (asset, kind) = pick_asset_for_update(&release, &["photocraft"], intel, &[PackageKind::Dmg]).expect("an installed copy still updates");
        assert_eq!(asset.name, receipt.name);
        assert_eq!(kind, PackageKind::Dmg);
        // A FreeBSD copy updates with the tarball the generic rule takes there.
        let tarball = Release {
            version: crate::version::parse("0.23.1"),
            tag: "v0.23.1".to_string(),
            assets: vec![Asset {
                name: "photocraft-0.23.1-freebsd-x86_64.tar.gz".into(),
                size: 1,
                url: "https://example.invalid/photocraft-0.23.1-freebsd-x86_64.tar.gz".into(),
                sha256: None,
            }],
            ..Release::default()
        };
        let freebsd = Platform { os: Os::FreeBsd, arch: Arch::X64 };
        assert!(pick_asset(&tarball, &["photocraft"], freebsd, &[PackageKind::TarGz]).is_none(), "no new install on FreeBSD");
        let (asset, kind) =
            pick_asset_for_update(&tarball, &["photocraft"], freebsd, &[PackageKind::TarGz]).expect("an installed copy still updates");
        assert_eq!(asset.name, "photocraft-0.23.1-freebsd-x86_64.tar.gz");
        assert_eq!(kind, PackageKind::TarGz);
        // Where no compatible package exists, an update picks nothing either.
        assert!(pick_asset_for_update(&release, &["photocraft"], Platform { os: Os::Linux, arch: Arch::Arm64 }, &[PackageKind::AppImage]).is_none());
    }

    /// The update bypass is only for the 15 official Craft apps (#204): an installed copy of any
    /// other app gets no package where the offer gate does not pass. Ruffle's universal tarball
    /// is taken on Mac Intel only through the bypass, so it must stay refused there.
    #[test]
    fn an_installed_non_craft_app_gets_no_update_where_it_is_not_offered() {
        let intel = Platform { os: Os::MacOs, arch: Arch::X64 };
        let tarball = Release {
            version: crate::version::parse("0.8.0"),
            tag: "v0.8.0".to_string(),
            assets: vec![Asset {
                name: "ruffle-0.8.0-macos-universal.tar.gz".into(),
                size: 1,
                url: "https://example.invalid/ruffle-0.8.0-macos-universal.tar.gz".into(),
                sha256: None,
            }],
            ..Release::default()
        };
        assert!(!official_craft_suite(&["ruffle"]));
        assert!(pick_asset(&tarball, &["ruffle"], intel, &[PackageKind::TarGz]).is_none());
        assert!(pick_asset_for_update(&tarball, &["ruffle"], intel, &[PackageKind::TarGz]).is_none(), "no update bypass outside the 15");
    }

    /// #208 end to end at the gate: an app proven nowhere (Ksnip keeps only its reviewed
    /// Windows route) installs on Linux x64 only the exact package its automatic-check
    /// entry names — tag, file and hash — and nothing without the entry.
    /// An app that goes by an automatic check takes the file the entry names, whatever its name looks
    /// like, and nothing else: not another release's package, even one its recipe would take (#208).
    #[test]
    fn a_checked_app_takes_only_the_checked_file() {
        use crate::auto_check::{AutoCheck, AutoChecked, Source};
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let file = |name: &str| Asset { name: name.into(), size: 1, url: String::new(), sha256: Some("a".repeat(64)) };
        let entry = AutoCheck {
            date: "2026-12-08".into(),
            tag: "v1.0".into(),
            asset: "Some Publisher Name.AppImage".into(),
            kind: PackageKind::AppImage,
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
        };
        let auto: AutoChecked = std::collections::BTreeMap::from([(
            "linux".to_string(),
            std::collections::BTreeMap::from([("x64".to_string(), std::collections::BTreeMap::from([("example".to_string(), entry)]))]),
        )]);
        let checked =
            Release { tag: "v1.0".into(), assets: vec![file("other.AppImage"), file("Some Publisher Name.AppImage")], ..Default::default() };
        let picked = pick_asset_with(&checked, &["example"], linux, &[PackageKind::AppImage], &auto);
        assert_eq!(picked.map(|(asset, _)| asset.name.as_str()), Some("Some Publisher Name.AppImage"));
        let newer = Release { tag: "v2.0".into(), assets: vec![file("example-2.0-linux-x86_64.AppImage")], ..Default::default() };
        assert!(pick_asset_with(&newer, &["example"], linux, &[PackageKind::AppImage], &auto).is_none());
        // Expired: it installs nothing, and the app stays bound, so not even a file its recipe would take.
        let mut old = auto.clone();
        old.values_mut().flat_map(|a| a.values_mut()).flat_map(|e| e.values_mut()).for_each(|entry| entry.expired = true);
        for release in [&checked, &newer] {
            assert!(pick_asset_with(release, &["example"], linux, &[PackageKind::AppImage], &old).is_none());
            assert!(pick_asset_inner(release, &["example"], linux, &[PackageKind::AppImage], true, true, &old, None).is_none(), "nor as an update");
        }
    }

    /// The automatic check on Windows x64 (the generic per-user install): an app with no recipe of its own takes the very file
    /// the entry names, in each of the three formats, and nothing else; the data the install runs on comes from that entry.
    #[test]
    fn a_checked_windows_app_takes_the_checked_package_in_each_format() {
        use crate::auto_check::{AutoCheck, AutoChecked, Source};
        use std::collections::BTreeMap;

        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let kinds = [PackageKind::Msi, PackageKind::PortableZip, PackageKind::SetupExe];
        let sha = "c".repeat(64);
        for (name, kind) in [("Gimlet Setup.exe", PackageKind::SetupExe), ("gimlet-portable.zip", PackageKind::PortableZip)] {
            let release = Release {
                tag: "v3.1".to_string(),
                assets: vec![
                    Asset { name: "gimlet-other-x64.msi".into(), size: 9, url: String::new(), sha256: Some("d".repeat(64)) },
                    Asset { name: name.into(), size: 7, url: "https://x/f".into(), sha256: Some(sha.clone()) },
                ],
                ..Release::default()
            };
            let entry = AutoCheck {
                date: "2026-12-09".into(),
                tag: "v3.1".into(),
                asset: name.into(),
                kind,
                sha256: sha.clone(),
                size: 7,
                source: Source::Digest,
                url: None,
                scope: None,
                file_version: None,
                sample: false,
                mac: None,
                rule: None,
                archive: None,
                expired: false,
            };
            let auto: AutoChecked =
                BTreeMap::from([("windows".to_string(), BTreeMap::from([("x64".to_string(), BTreeMap::from([("gimlet".to_string(), entry)]))]))]);
            let stems = ["gimlet"];
            let (asset, picked) = pick_asset_with(&release, &stems, windows, &kinds, &auto).expect("the checked package installs");
            assert_eq!((asset.name.as_str(), picked), (name, kind));
            let found = crate::auto_check::passed_entry(&auto, &stems, windows, &release, asset, kind).expect("the entry behind the pick");
            let package = crate::windows_generic::Package::from_check(found).expect("a format the generic install runs");
            assert_eq!((package.tag.as_str(), package.file.as_str(), package.sha256.as_str(), package.size), ("v3.1", name, sha.as_str(), 7));
            // another hash, another release and no entry at all install nothing
            let swapped = Release { assets: vec![Asset { sha256: Some("e".repeat(64)), ..release.assets[1].clone() }], ..release.clone() };
            assert!(pick_asset_with(&swapped, &stems, windows, &kinds, &auto).is_none(), "{name}: another hash is never taken");
            let newer = Release { tag: "v3.2".into(), ..release.clone() };
            assert!(pick_asset_with(&newer, &stems, windows, &kinds, &auto).is_none(), "{name}: only the checked release");
            assert!(pick_asset_with(&release, &stems, windows, &kinds, &AutoChecked::new()).is_none(), "{name}: no entry, no install");
            assert!(pick_asset_with(&release, &stems, Platform { os: Os::Windows, arch: Arch::Arm64 }, &kinds, &auto).is_none(), "{name}: x64 only");
        }
    }

    /// A checked MSI is offered on Windows from the automatic check: the generic install runs it for the
    /// user's own account, and refuses a per-machine package before running anything.
    #[test]
    fn a_checked_windows_msi_is_offered() {
        use crate::auto_check::{AutoCheck, AutoChecked, Source};
        use std::collections::BTreeMap;

        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let sha = "c".repeat(64);
        let release = Release {
            tag: "v3.1".to_string(),
            assets: vec![Asset { name: "gimlet-x64.msi".into(), size: 7, url: "https://x/f".into(), sha256: Some(sha.clone()) }],
            ..Release::default()
        };
        let entry = AutoCheck {
            date: "2026-12-09".into(),
            tag: "v3.1".into(),
            asset: "gimlet-x64.msi".into(),
            kind: PackageKind::Msi,
            sha256: sha,
            size: 7,
            source: Source::Digest,
            url: None,
            scope: None,
            file_version: None,
            sample: false,
            mac: None,
            rule: None,
            archive: None,
            expired: false,
        };
        let auto: AutoChecked =
            BTreeMap::from([("windows".to_string(), BTreeMap::from([("x64".to_string(), BTreeMap::from([("gimlet".to_string(), entry)]))]))]);
        assert!(crate::auto_check::proven_kinds(windows).contains(&PackageKind::Msi));
        let (asset, picked) =
            pick_asset_with(&release, &["gimlet"], windows, &[PackageKind::Msi, PackageKind::PortableZip, PackageKind::SetupExe], &auto)
                .expect("the checked package installs");
        assert_eq!((asset.name.as_str(), picked), ("gimlet-x64.msi", PackageKind::Msi));
    }

    #[test]
    fn an_unproven_app_installs_only_its_checked_package() {
        use crate::auto_check::{AutoCheck, AutoChecked, Source};
        use std::collections::BTreeMap;

        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let sha = "a".repeat(64);
        let release = Release {
            version: crate::version::parse("2.0"),
            tag: "v2.0".to_string(),
            assets: vec![Asset { name: "ksnip-2.0-linux-x86_64.AppImage".into(), size: 1, url: "https://x/ksnip".into(), sha256: Some(sha.clone()) }],
            ..Release::default()
        };
        let stems = [crate::curated::KSNIP.id];
        assert!(pick_asset_with(&release, &stems, linux, &[PackageKind::AppImage], &AutoChecked::new()).is_none(), "no check, no install");
        let entry = AutoCheck {
            date: "2026-12-01".into(),
            tag: "v2.0".into(),
            asset: "ksnip-2.0-linux-x86_64.AppImage".into(),
            kind: PackageKind::AppImage,
            sha256: sha.clone(),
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
        };
        let auto: AutoChecked =
            BTreeMap::from([("linux".to_string(), BTreeMap::from([("x64".to_string(), BTreeMap::from([("ksnip".to_string(), entry)]))]))]);
        let (asset, kind) = pick_asset_with(&release, &stems, linux, &[PackageKind::AppImage], &auto).expect("the checked package installs");
        assert_eq!((asset.name.as_str(), kind), ("ksnip-2.0-linux-x86_64.AppImage", PackageKind::AppImage));
        let other_hash = Release { assets: vec![Asset { sha256: Some("b".repeat(64)), ..release.assets[0].clone() }], ..release.clone() };
        assert!(pick_asset_with(&other_hash, &stems, linux, &[PackageKind::AppImage], &auto).is_none(), "another hash is never taken");
    }

    #[test]
    fn a_copy_with_the_behind_file_version_gets_no_phantom_update() {
        use crate::auto_check::{AutoCheck, AutoChecked, Source};
        use std::collections::BTreeMap;

        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let sha = "c".repeat(64);
        let url = "https://gimlet.example/gimlet-1.13.1-win-x64.exe";
        let release = Release {
            version: crate::version::parse("1.14.0"),
            tag: "v1.14.0".to_string(),
            assets: vec![Asset { name: "gimlet-1.13.1-win-x64.exe".into(), size: 1, url: url.into(), sha256: Some(sha.clone()) }],
            ..Release::default()
        };
        let entry = AutoCheck {
            date: "2026-12-10".into(),
            tag: "v1.14.0".into(),
            asset: "gimlet-1.13.1-win-x64.exe".into(),
            kind: PackageKind::SetupExe,
            sha256: sha,
            size: 1,
            source: Source::Winget,
            url: Some(url.into()),
            scope: None,
            file_version: Some("1.13.1".into()),
            sample: false,
            mac: None,
            rule: None,
            archive: None,
            expired: false,
        };
        let auto: AutoChecked =
            BTreeMap::from([("windows".to_string(), BTreeMap::from([("x64".to_string(), BTreeMap::from([("gimlet".to_string(), entry)]))]))]);
        crate::auto_check::reset_for_test(auto);
        let installed = crate::version::parse("1.13.1").unwrap();
        assert!(
            pick_asset_for_update_from(&release, &["gimlet"], windows, &[PackageKind::SetupExe], Some(&installed)).is_none(),
            "the installed file version is current: no phantom update"
        );
        let older = crate::version::parse("1.12.0").unwrap();
        assert!(
            pick_asset_for_update_from(&release, &["gimlet"], windows, &[PackageKind::SetupExe], Some(&older)).is_some(),
            "an older copy still takes the checked file"
        );
        crate::auto_check::reset_for_test(AutoChecked::new());
    }

    #[test]
    fn an_old_channel_file_version_does_not_hide_the_authors_newer_package() {
        use crate::auto_check::{AutoCheck, AutoChecked, Source};
        use std::collections::BTreeMap;

        // Synthetic offline fixture: a channel at 1.14.0 reported file version 1.13.1,
        // but the author's release now has its own independently hashed 1.15.0 package.
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let app = crate::CraftApp::by_id("localsend").unwrap();
        let repo = app.release_repository();
        let name = "localsend-1.15.0-win-x64.exe";
        let release = Release {
            version: crate::version::parse("1.15.0"),
            tag: "v1.15.0".into(),
            assets: vec![Asset {
                name: name.into(),
                size: 10,
                url: format!("https://github.com/{repo}/releases/download/v1.15.0/{name}"),
                sha256: Some("b".repeat(64)),
            }],
            ..Release::default()
        };
        let entry = AutoCheck {
            date: "2026-10-01".into(),
            tag: "v1.14.0".into(),
            asset: "localsend-1.14.0-win-x64.exe".into(),
            kind: PackageKind::SetupExe,
            sha256: "a".repeat(64),
            size: 9,
            source: Source::Winget,
            url: Some(format!("https://github.com/{repo}/releases/download/v1.14.0/localsend-1.14.0-win-x64.exe")),
            scope: None,
            file_version: None,
            sample: false,
            mac: None,
            rule: None,
            archive: None,
            expired: true,
        };
        let installed = crate::version::parse("1.13.1").unwrap();
        let pick = |release: &Release, kinds: &[PackageKind]| {
            pick_asset_for_update_from(release, &["localsend"], windows, kinds, Some(&installed)).map(|(asset, _)| asset.name.clone())
        };
        for expired in [true, false] {
            for file_version in [None, Some("1.13.1".to_string())] {
                let entry = AutoCheck { expired, file_version, ..entry.clone() };
                let auto: AutoChecked =
                    BTreeMap::from([("windows".into(), BTreeMap::from([("x64".into(), BTreeMap::from([("localsend".into(), entry)]))]))]);
                crate::auto_check::reset_for_test(auto);
                assert_eq!(pick(&release, &[PackageKind::SetupExe]).as_deref(), Some(name), "old channel: expired={expired}");
                let mut invalid = release.clone();
                invalid.assets[0].sha256 = None;
                assert!(pick(&invalid, &[PackageKind::SetupExe]).is_none(), "a published hash is still required");
                invalid = release.clone();
                invalid.assets[0].url = "https://mirror.example/setup.exe".into();
                assert!(pick(&invalid, &[PackageKind::SetupExe]).is_none(), "the author's canonical URL is still required");
                assert!(pick(&release, &[PackageKind::PortableZip]).is_none(), "the installed package format must still match");
            }
        }
        crate::auto_check::reset_for_test(AutoChecked::new());
    }

    #[test]
    fn a_current_channel_file_does_not_hide_the_same_tag_official_package() {
        use crate::auto_check::{AutoCheck, AutoChecked, Source};
        use std::collections::BTreeMap;

        // Codex #537: the channel said 1.14.0 while its file was still 1.13.1, and the
        // author's release for that same tag now carries its own hashed package. The
        // channel's behind file must not come back, but the author's own file counts.
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let app = crate::CraftApp::by_id("localsend").unwrap();
        let repo = app.release_repository();
        let name = "localsend-1.14.0-win-x64.exe";
        let release = Release {
            version: crate::version::parse("1.14.0"),
            tag: "v1.14.0".into(),
            assets: vec![Asset {
                name: name.into(),
                size: 10,
                url: format!("https://github.com/{repo}/releases/download/v1.14.0/{name}"),
                sha256: Some("b".repeat(64)),
            }],
            ..Release::default()
        };
        let entry = AutoCheck {
            date: "2026-10-01".into(),
            tag: "v1.14.0".into(),
            asset: "localsend-1.14.0-win-x64.exe".into(),
            kind: PackageKind::SetupExe,
            sha256: "a".repeat(64),
            size: 9,
            source: Source::Winget,
            url: Some(format!("https://github.com/{repo}/releases/download/v1.14.0/{name}")),
            scope: None,
            file_version: Some("1.13.1".into()),
            sample: false,
            mac: None,
            rule: None,
            archive: None,
            expired: false,
        };
        let installed = crate::version::parse("1.13.1").unwrap();
        let auto: AutoChecked = BTreeMap::from([("windows".into(), BTreeMap::from([("x64".into(), BTreeMap::from([("localsend".into(), entry)]))]))]);
        crate::auto_check::reset_for_test(auto);
        let pick = pick_asset_for_update_from(&release, &["localsend"], windows, &[PackageKind::SetupExe], Some(&installed))
            .map(|(asset, _)| asset.name.clone());
        assert_eq!(pick.as_deref(), Some(name), "the author's own file for the tag still counts");
        crate::auto_check::reset_for_test(AutoChecked::new());
    }

    #[test]
    fn every_card_the_list_names_on_linux_x64_with_a_flathub_route_can_be_offered_there() {
        // The list, not `offered_on`, says where the Flathub route was verified: the button must follow it.
        let list = verified_list();
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let mut checked = 0;
        for app in crate::curated::NATIVE_APPS.iter().filter(|app| crate::flathub::RECIPES.iter().any(|(id, _)| *id == app.id)) {
            let stems: Vec<&str> = app.stems().collect();
            let listed = list["linux"]["x64"].as_array().is_some_and(|ids| ids.iter().any(|id| id == app.id));
            if listed {
                checked += 1;
                assert!(offered_on(app.id, &stems, linux), "{}: verified on Linux x64 through Flathub, the button would stay disabled", app.id);
            }
        }
        assert!(checked > 0);
    }

    #[test]
    fn furnace_keeps_its_linux_recipe_and_flathub_route() {
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let id = crate::curated::FURNACE.id;
        assert!(recipe_platform_verified(&[id], linux));
        assert!(crate::flathub::supported(id, linux));
        assert!(offered_on(id, &[id], linux));
    }

    #[test]
    fn a_flathub_route_makes_the_card_offerable_where_the_github_recipe_is_not() {
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        for id in ["ksnip", "frescobaldi", "pdf4qt", "mumble", "logseq"] {
            assert!(!recipe_platform_verified(&[id], linux), "{id}: the GitHub recipe has no verified Linux package");
            assert!(offered_on(id, &[id], linux), "{id} has a Flathub route on Linux x64");
            for other in EVERY_SYSTEM.into_iter().filter(|platform| *platform != linux && !(platform.os == Os::Windows && platform.arch == Arch::X64))
            {
                let reviewed_mac = id == "frescobaldi" && other == (Platform { os: Os::MacOs, arch: Arch::Arm64 });
                assert_eq!(offered_on(id, &[id], other), reviewed_mac, "{id} on {other:?}");
            }
        }
    }

    #[test]
    fn windows_x64_selects_only_reviewed_msi_receipts() {
        use crate::release::release_from_sums;

        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        for &(id, releases) in WINDOWS_MSI_RECEIPTS {
            let repo = crate::release::reviewed_windows_msi_repo(id).unwrap();
            let select = |release: &Release, platform, kinds: &[PackageKind]| {
                pick_asset(release, &[id], platform, kinds).map(|(asset, kind)| (asset.clone(), kind))
            };
            for &(tag, name) in releases {
                let mut release = release_from_sums(repo, tag, &[]);
                let (verified, kind) = select(&release, windows, &[PackageKind::PortableZip, PackageKind::Msi]).unwrap();
                assert_eq!(kind, PackageKind::Msi);
                assert_eq!(verified.name, name);
                assert!(verified.sha256.as_deref().is_some_and(crate::release::is_hex64));
                for arch in [Arch::X86, Arch::Arm64] {
                    assert!(select(&release, Platform { arch, ..windows }, &[PackageKind::Msi]).is_none());
                }
                assert!(select(&release, windows, &[PackageKind::PortableZip]).is_none());
                for substituted in [
                    Asset { sha256: None, ..verified.clone() },
                    Asset { sha256: Some("a".repeat(64)), ..verified.clone() },
                    Asset { size: verified.size + 1, ..verified.clone() },
                    Asset { url: verified.url.replace(repo, "other/installer"), ..verified.clone() },
                    Asset { name: verified.name.replace(".msi", "-x86.msi"), ..verified.clone() },
                    Asset { name: verified.name.replace(".msi", "-portable.zip"), ..verified.clone() },
                ] {
                    release.assets = vec![substituted];
                    assert!(select(&release, windows, &[PackageKind::Msi, PackageKind::PortableZip]).is_none());
                }
                release.assets = vec![verified];
                release.prerelease = true;
                assert!(select(&release, windows, &[PackageKind::Msi]).is_none());
                release.prerelease = false;
                release.version = crate::version::parse("99.0.0");
                assert!(select(&release, windows, &[PackageKind::Msi]).is_none());
            }
            let future = release_from_sums(repo, "v99.0.0", &[("a".repeat(64), format!("{id}-99.0.0-windows-x64.msi"))]);
            assert!(select(&future, windows, &[PackageKind::Msi]).is_none());
        }
    }

    #[test]
    fn libreoffice_windows_x64_uses_only_pinned_vendor_msis() {
        use crate::{curated::LIBREOFFICE, release};

        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        let select = |release: &Release, platform| pick_asset(release, &[LIBREOFFICE.id], platform, &[PackageKind::Msi]).is_some();
        for tag in ["26.8.2", "26.8.3"] {
            let version = release::libreoffice_stable_version(tag).unwrap();
            let exact = release::libreoffice_windows_msi(&version).unwrap();
            let mut release = Release { version: Some(version), tag: tag.to_string(), assets: vec![exact.clone()], ..Release::default() };
            assert!(select(&release, windows));
            assert!(!select(&release, Platform { arch: Arch::Arm64, ..windows }));
            assert!(!select(&release, Platform { arch: Arch::X86, ..windows }));
            for substituted in [
                Asset { name: exact.name.replace("x86-64", "x86"), ..exact.clone() },
                Asset { url: exact.url.replace("download.documentfoundation.org", "other.example"), ..exact.clone() },
                Asset { sha256: None, ..exact.clone() },
                Asset { sha256: Some("a".repeat(64)), ..exact.clone() },
                Asset { size: exact.size + 1, ..exact.clone() },
            ] {
                release.assets = vec![substituted];
                assert!(!select(&release, windows));
            }
            release.assets = vec![exact];
            release.prerelease = true;
            assert!(!select(&release, windows));
            release.prerelease = false;
            release.tag = format!("v{tag}");
            assert!(!select(&release, windows));
        }
        assert!(release::libreoffice_windows_msi(&crate::version::Version::new(26, 8, 4)).is_none());
    }

    #[test]
    fn magpie_macos_takes_any_stable_build_of_the_fixed_file_with_a_digest_under_the_size_ceiling() {
        use crate::curated::MAGPIE;

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let selects = |release: &Release, platform| pick_asset(release, &[MAGPIE.id], platform, &[PackageKind::Dmg]).is_some();
        let dmg = |tag: &str| Asset {
            name: "magpie-darwin-arm64.dmg".into(),
            size: 47_765_247,
            url: format!("https://github.com/yetone/magpie/releases/download/{tag}/magpie-darwin-arm64.dmg"),
            sha256: Some("a1a341681060c6673ae2137dac0d8c27795ee77b3d915b440963f6307c50942c".into()),
        };
        // A build newer than every receipt.
        let mut release = crate::release::release_from_sums(MAGPIE.repo, "v0.1.5063", &[]);
        release.assets = vec![dmg("v0.1.5063")];
        assert!(selects(&release, mac));
        assert!(!selects(&release, Platform { arch: Arch::X64, ..mac }));
        assert!(!selects(&release, Platform { os: Os::Linux, arch: Arch::X64 }));

        let mut prerelease = release.clone();
        prerelease.prerelease = true;
        assert!(!selects(&prerelease, mac));
        let good = dmg("v0.1.5063");
        for substituted in [
            Asset { sha256: None, ..good.clone() },
            Asset { sha256: Some("not a digest".into()), ..good.clone() },
            Asset { size: 0, ..good.clone() },
            Asset { size: 96 * 1024 * 1024 + 1, ..good.clone() },
            Asset { name: "magpie-darwin-amd64.dmg".into(), url: good.url.replace("arm64", "amd64"), ..good.clone() },
            Asset { url: good.url.replace("yetone/magpie", "other/magpie"), ..good.clone() },
            Asset { url: good.url.replace("v0.1.5063", "v0.1.5062"), ..good.clone() },
        ] {
            let mut untrusted = release.clone();
            untrusted.assets = vec![substituted];
            assert!(!selects(&untrusted, mac));
        }

        // A receipt, where one exists, still binds that release's size and digest.
        let mut reviewed = crate::release::release_from_sums(MAGPIE.repo, "v0.1.5061", &[]);
        reviewed.assets.retain(|asset| asset.name.ends_with(".dmg"));
        assert!(selects(&reviewed, mac));
        reviewed.assets[0].sha256 = Some("a".repeat(64));
        assert!(!selects(&reviewed, mac));
    }

    #[test]
    fn super_productivity_macos_requires_stable_tag_and_official_arm64_asset() {
        use crate::curated::SUPER_PRODUCTIVITY;
        use crate::release::release_from_sums;

        let platform = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let select = |release: &Release, target| pick_asset(release, &[SUPER_PRODUCTIVITY.id], target, &[PackageKind::Dmg]).is_some();
        for tag in ["v20.0.0", "v20.1.0", "v20.2.0"] {
            let mut release = release_from_sums(SUPER_PRODUCTIVITY.repo, tag, &[]);
            assert!(select(&release, platform));
            assert!(!select(&release, Platform { arch: Arch::X64, ..platform }));
            release.prerelease = true;
            assert!(!select(&release, platform));
            release.prerelease = false;
            release.assets[0].sha256 = None;
            assert!(!select(&release, platform));
        }
        let mut release = release_from_sums(SUPER_PRODUCTIVITY.repo, "v20.1.0", &[]);
        let wrong_tag = release.assets[0].url.replace("/v20.1.0/", "/v20.0.0/");
        let canonical_url = std::mem::replace(&mut release.assets[0].url, wrong_tag);
        assert!(!select(&release, platform));
        release.assets[0].url = canonical_url.replace("superProductivity-arm64.dmg", "superProductivity-x64.dmg");
        release.assets[0].name = "superProductivity-x64.dmg".into();
        assert!(!select(&release, platform));
    }

    #[test]
    fn db_browser_sqlite_selects_only_version_bound_verified_macos_assets() {
        use crate::curated::DB_BROWSER_SQLITE;
        use crate::release::release_from_sums;

        let platform = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let select = |release: &Release, target| pick_asset(release, &[DB_BROWSER_SQLITE.id], target, &[PackageKind::Dmg]).is_some();
        let mut previous = release_from_sums(DB_BROWSER_SQLITE.repo, "v3.12.2", &[]);
        assert!(select(&previous, platform));
        assert!(!select(&previous, Platform { arch: Arch::X64, ..platform }));
        previous.assets[0].name = "DB.Browser.for.SQLite-3.12.2.dmg".into();
        assert!(!select(&previous, platform));

        let mut latest = release_from_sums(DB_BROWSER_SQLITE.repo, "v3.13.1", &[]);
        assert!(select(&latest, platform));
        latest.assets[0].size += 1;
        assert!(!select(&latest, platform));
        latest.assets[0].size -= 1;
        latest.assets[0].sha256 = Some("a".repeat(64));
        assert!(!select(&latest, platform));
        latest.assets[0].name = "DB.Browser.for.SQLite-v3.13.0.dmg".into();
        latest.assets[0].url = format!("{}v3.13.0/{}", crate::release::download_prefix(DB_BROWSER_SQLITE.repo), latest.assets[0].name);
        latest.version = crate::version::parse("3.13.0");
        latest.tag = "v3.13.0".into();
        assert!(!select(&latest, platform));
    }

    /// A receipt still binds its exact asset while newer releases can pass automatic checks.
    #[test]
    fn gridcraft_keeps_exact_receipts_and_accepts_newer_publisher_packages() {
        use crate::release::{Asset, release_from_sums};

        let app = crate::CraftApp::by_id("gridcraft").unwrap();
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let receipted = release_from_sums(app.repo, "v0.20.0", &[]);
        assert_eq!(
            pick_asset(&receipted, &["gridcraft"], mac, &[PackageKind::Dmg]).map(|(asset, _)| asset.name.as_str()),
            Some("gridcraft-0.20.0-macos-universal.dmg")
        );
        let mut changed = receipted.clone();
        changed.assets.iter_mut().filter(|asset| asset.name.ends_with(".dmg")).for_each(|asset| asset.size += 1);
        assert!(!has_package_for(app, &changed, mac), "an image unlike its receipt is refused");

        let newer = |name: &str| Asset {
            name: name.into(),
            size: 110_000_000,
            url: format!("{}v0.21.0/{name}", crate::release::download_prefix(app.repo)),
            sha256: Some("b".repeat(64)),
        };
        let mut untested = release_from_sums(app.repo, "v0.21.0", &[]);
        untested.assets = vec![newer("gridcraft-0.21.0-macos-universal.dmg"), newer("gridcraft-0.21.0-linux-x86_64.AppImage")];
        assert!(!has_package_for(app, &untested, mac), "GridCraft uses a separate Mac recipe");
        assert!(has_package_for(app, &untested, linux));
        assert!(has_package_for(app, &receipted, linux), "the cycled 0.20.0 AppImage is taken");
    }

    #[test]
    fn qualified_mac_dmg_matches_only_the_exact_reviewed_apple_silicon_artifact() {
        let host = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        for (app, tags) in [
            (crate::curated::OPENCLAW, &["v2026.11.9", "v2026.11.10", "v2026.11.11"][..]),
            (crate::curated::PLAYCOVER, &["3.0.0", "3.1.0"]),
            (crate::curated::MATERIAL_MAKER, &["1.7", "1.8"]),
            (crate::curated::MULLVAD_BROWSER, &["16.0.2", "16.0.3"]),
            (crate::curated::OPENBOARD, &["v1.7.6", "v1.7.7"]),
            (crate::curated::MARKEDIT, &["v1.37.0", "v1.37.1"]),
            (crate::curated::CAPSO, &["v1.2.10", "v1.2.11"]),
            (crate::curated::VORSSAINT, &["v3.4.4", "v3.4.5"]),
            (crate::curated::ONIONSHARE, &["v2.7.2", "v2.7.3"]),
            (crate::curated::ZULIP, &["v5.14.2", "v5.14.3"]),
            (crate::curated::AIDER_DESK, &["v0.92.0", "v0.93.0"]),
            (crate::curated::RUSTDESK, &["1.5.1", "1.5.3"]),
            (crate::curated::DESKREEN, &["v3.2.15", "v3.2.16"]),
            (crate::curated::MOONLIGHT, &["v6.1.0", "v6.2.0"]),
            (crate::curated::SUNSHINE, &["v2026.906.222525", "v2026.914.233613"]),
            (crate::curated::OPENTTD, &["15.2", "15.3"]),
            (crate::curated::GNUCASH, &["5.16", "5.17"]),
            (crate::curated::FLOORP, &["v12.21.1", "v12.21.2", "v12.21.3"]),
            (crate::curated::JELLYFIN_DESKTOP, &["v1.11.1", "v1.12.0"]),
            (crate::curated::RECTANGLE, &["v2.0.4", "v2.0.5"]),
            (crate::curated::CODEEDIT, &["v0.3.5", "v0.3.6"]),
            (crate::curated::BLENDER, &["5.2.5", "5.3.0"]),
            (crate::curated::GIMP, &["3.2.6", "3.2.8"]),
            (crate::curated::KRITA, &["5.3.4.1", "5.3.5"]),
            (crate::curated::VLC, &["3.0.23", "3.0.24"]),
            (crate::curated::INKSCAPE, &["1.4.3", "1.4.4"]),
            (crate::curated::KDENLIVE, &["26.08.2", "26.08.3"]),
            (crate::curated::SUBTITLE_EDIT, &["v5.3.0", "v5.4.0"]),
            (crate::curated::DEEPCHAT, &["v1.1.3", "v1.1.4"]),
            (crate::curated::EASYDICT, &["2.25.0", "2.26.0"]),
            (crate::curated::UTM, &["v5.0.8", "v5.0.9-2"]),
            (crate::curated::OPENMTP, &["v3.2.25", "v3.3.0"]),
            (crate::curated::INVOKE_COMMUNITY, &["v1.8.4", "v1.8.5"]),
            (crate::curated::MIST, &["v0.30", "v0.40"]),
            (crate::curated::COTEDITOR, &["7.1.3", "7.2.0"]),
            (crate::curated::MACSHOT, &["v4.3.0", "v4.4.0"]),
            (crate::curated::FREEPLANE, &["release-1.13.3", "release-1.13.5"]),
            (crate::curated::DOCKDOOR, &["1.42.4", "1.42.5"]),
            (crate::curated::MACVIM, &["release-183", "release-184"]),
            (crate::curated::OPEN_PENCIL, &["v0.16.0", "v0.17.0"]),
            (crate::curated::OPEN_WHISPR, &["v1.12.1", "v1.12.2"]),
            (crate::curated::OPENCODE, &["v2.4.1", "v2.4.2"]),
            (crate::curated::LINEAR_MOUSE, &["v0.12.0", "v0.13.0"]),
            (crate::curated::FINICKY, &["v4.2.1", "v4.2.2"]),
            (crate::curated::VIRTUALBUDDY, &["2.2", "2.2.1"]),
            (crate::curated::OLLAMA, &["v0.40.17", "v0.40.18", "v0.40.19"]),
            (crate::curated::SIYUAN, &["v3.8.11", "v3.8.12"]),
            (crate::curated::MAGPIE, &["v0.1.4969", "v0.1.4971", "v0.1.5061"]),
            (crate::curated::GHOST_DOWNLOADER, &["v4.5.11", "v4.6.1"]),
            (crate::curated::KANDO, &["v3.0.0", "v3.0.1"]),
            (crate::curated::TRILIUM, &["v0.106.1", "v0.107.0"]),
            (crate::curated::RECORDLY, &["v1.3.3", "v1.4.0"]),
            (crate::curated::VSCODIUM, &["1.143.17183", "1.143.17232"]),
            (crate::curated::OPENCHAMBER, &["v2.8.0", "v2.8.1"]),
            (crate::curated::OSAURUS, &["1.0.12", "1.0.13", "1.0.14"]),
            (crate::curated::ZEN, &["1.24.2b", "1.24.3b"]),
            (crate::curated::HEADLAMP, &["v0.45.0", "v0.46.0"]),
            (crate::curated::KAP, &["v3.5.5", "v3.6.0"]),
            (crate::curated::SIMPLEX_CHAT, &["v7.1.3", "v7.1.4", "v7.1.5"]),
            (crate::curated::LOCALAI, &["v5.0.0", "v5.0.1", "v5.1.0"]),
            (crate::curated::UPSCAYL, &["v2.11.5", "v2.15.0"]),
            (crate::curated::LOSSLESSCUT, &["v3.70.1", "v3.70.2"]),
            (crate::curated::BRUNO, &["v4.3.0", "v4.4.0"]),
            (crate::curated::ONLYOFFICE, &["v9.4.0", "v10.0.0"]),
            (crate::curated::AIONUI, &["v2.2.1", "v2.2.2"]),
            (crate::curated::SCUMMVM, &["v2026.3.0", "v2026.4.0"]),
            (crate::curated::ANYTHING_LLM, &["v1.19.0", "v1.20.0"]),
            (crate::curated::T3_CODE, &["v0.1.12", "v0.1.13"]),
            (crate::curated::VOICE_STUDIO, &["v0.5.7", "v0.5.8"]),
            (crate::curated::CLASH_VERGE_REV, &["v2.5.9", "v2.5.10"]),
            (crate::curated::ORCA, &["v1.4.279", "v1.4.280", "v1.4.281"]),
            (crate::curated::CUTTER, &["v2.4.1", "v2.5.0"]),
            (crate::curated::DASHBEAM, &["v0.7.2", "v0.7.3"]),
            (crate::curated::WASABI_WALLET, &["v2.8.4", "v2.8.5"]),
        ] {
            let selects = |release: &Release, platform| pick_asset(release, &[app.id], platform, &[PackageKind::Dmg]).is_some();
            for tag in tags {
                let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
                release.assets.retain(|asset| asset.name.ends_with(".dmg"));
                assert!(selects(&release, host), "{} {tag}", app.id);
                assert!(!selects(&release, Platform { arch: Arch::X64, ..host }));
                assert!(!selects(&release, Platform { os: Os::Linux, ..host }));

                let mut untrusted = release.clone();
                untrusted.prerelease = true;
                assert!(!selects(&untrusted, host));
                untrusted = release.clone();
                untrusted.assets[0].url = untrusted.assets[0].url.replace(tag.trim_start_matches('v'), "0.0.1");
                assert!(!selects(&untrusted, host));
                untrusted = release.clone();
                untrusted.assets[0].url = untrusted.assets[0].url.replacen("https://", "https://example.invalid/", 1);
                assert!(!selects(&untrusted, host));
                untrusted = release.clone();
                untrusted.assets[0].sha256 = None;
                assert!(!selects(&untrusted, host));
                untrusted = release.clone();
                untrusted.assets[0].size += 1;
                assert!(!selects(&untrusted, host));
                untrusted = release;
                untrusted.assets[0].name = "foreign.dmg".into();
                assert!(!selects(&untrusted, host));
            }
        }
    }

    #[test]
    fn monitorcontrol_selects_only_the_reviewed_apple_silicon_package() {
        let app = crate::curated::MONITORCONTROL;
        let host = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let selects = |release: &Release, platform| pick_asset(release, &[app.id], platform, &[PackageKind::Dmg]).is_some();
        let stable = crate::release::release_from_sums(app.repo, "v4.4.0", &[]);
        assert!(selects(&stable, host));
        assert!(!selects(&stable, Platform { arch: Arch::X64, ..host }));
        let mut older = crate::release::release_from_sums(app.repo, "v4.2.0", &[]);
        older.assets.push(Asset {
            name: "MonitorControl.4.2.0.dmg".into(),
            url: "https://github.com/MonitorControl/MonitorControl/releases/download/v4.2.0/MonitorControl.4.2.0.dmg".into(),
            size: 20_436_666,
            sha256: Some("43deae2bac157b50f6b8bbd62fea4547a2dc9ab53b7209abd98e6d3efbd30e02".into()),
        });
        assert!(!selects(&older, host));
        let mut modified = stable;
        modified.assets[0].sha256 = None;
        assert!(!selects(&modified, host));
    }

    #[test]
    fn freeplane_cannot_select_the_unnotarized_intermediate_release() {
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let app = crate::curated::FREEPLANE;
        let mut release = crate::release::release_from_sums(app.repo, "release-1.13.4", &[]);
        let name = "Freeplane-1.13.4-apple.dmg";
        release.assets.push(Asset {
            name: name.into(),
            size: 147_305_756,
            url: format!("{}{}/{name}", crate::release::download_prefix(app.repo), release.tag),
            sha256: Some("109885a01fb229bb7789469d79f04227561a4d91b3700dd7b958261449623981".into()),
        });
        assert!(pick_asset(&release, &[app.id], mac, &[PackageKind::Dmg]).is_none());
    }

    #[test]
    fn selects_only_reviewed_stable_apple_silicon_archives() {
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        for (app, tags) in [
            (crate::curated::MACCY, ["2.7.1", "2.8.0"]),
            (crate::curated::STELLARIUM, ["v26.2", "v26.3"]),
            (crate::curated::ALT_TAB, ["v11.10.1", "v11.10.2"]),
            (crate::curated::AMETHYST, ["v0.25.0", "v0.25.1"]),
            (crate::curated::HIDDEN_BAR, ["v1.13.3", "v1.13.4"]),
            (crate::curated::SWIFTBAR, ["v2.1.0", "v2.1.1"]),
            (crate::curated::SLOTH, ["3.5", "3.6"]),
            (crate::curated::LOOP, ["1.4.1", "1.4.2"]),
            (crate::curated::DYAD, ["v1.23.0", "v1.24.0"]),
            (crate::curated::HAMMERSPOON, ["1.1.0", "1.1.1"]),
            (crate::curated::ICE, ["0.11.11", "0.11.12"]),
        ] {
            let accepts = |release: &Release, platform| pick_asset(release, &[app.id], platform, &[PackageKind::MacZip]).is_some();
            for tag in tags {
                let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
                release.assets.retain(|asset| asset.name.ends_with(".zip"));
                assert_eq!(release.assets.len(), 1);
                assert!(accepts(&release, mac), "{} {tag}", app.id);
                assert!(!accepts(&release, Platform { arch: Arch::X64, ..mac }));
                assert!(!accepts(&release, Platform { os: Os::Linux, ..mac }));
                assert!(pick_asset(&release, &[app.id], mac, &[PackageKind::Dmg]).is_none());
                let mut untrusted = release.clone();
                untrusted.prerelease = true;
                assert!(!accepts(&untrusted, mac));
                untrusted = release.clone();
                untrusted.assets[0].size += 1;
                assert!(!accepts(&untrusted, mac));
                untrusted = release.clone();
                untrusted.assets[0].url = untrusted.assets[0].url.replace(app.repo, "example/replacement");
                assert!(!accepts(&untrusted, mac));
                untrusted = release;
                untrusted.assets[0].sha256 = None;
                assert!(!accepts(&untrusted, mac));
            }
        }
    }

    #[test]
    fn github_desktop_accepts_only_the_reviewed_current_apple_silicon_zip() {
        let app = crate::curated::GITHUB_DESKTOP;
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let selected = |release: &Release, platform| pick_asset(release, &[app.id], platform, &[PackageKind::MacZip]).is_some();
        let mut release = crate::release::release_from_sums(app.repo, "release-3.7.1", &[]);
        assert_eq!(pick_asset(&release, &[app.id], mac, &[PackageKind::MacZip]).unwrap().0.size, 556_131_016);
        assert!(!selected(&release, Platform { arch: Arch::X64, ..mac }));
        assert!(!selected(&release, Platform { os: Os::Linux, ..mac }));
        release.assets[0].name = "GitHub.Desktop-x64.zip".into();
        assert!(!selected(&release, mac));
        release.assets[0].name = "GitHub.Desktop-arm64.zip".into();
        release.assets[0].size += 1;
        assert!(!selected(&release, mac));
        let future = crate::release::release_from_sums(app.repo, "release-3.7.2", &[]);
        assert!(!selected(&future, mac));
        let mut previous = crate::release::release_from_sums(app.repo, "release-3.7.0", &[]);
        let name = "GitHub.Desktop-arm64.zip";
        previous.assets.push(Asset {
            name: name.into(),
            size: 538_188_819,
            url: format!("{}{}/{name}", crate::release::download_prefix(app.repo), previous.tag),
            sha256: Some("cc41c3cfdae2eaa332ef6547f82c6e672b5a11b0bf637aada2bf2796921eb1a5".into()),
        });
        assert!(!selected(&previous, mac));
    }

    #[test]
    fn iterm2_offers_only_the_reviewed_modern_stable_zip_on_apple_silicon() {
        let app = crate::curated::ITERM2;
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let mut release = crate::release::iterm2_mac_release("3.7.9").unwrap();
        let selected = |release: &Release, platform| pick_asset(release, &[app.id], platform, &[PackageKind::MacZip]).is_some();
        assert!(selected(&release, mac));
        assert!(!selected(&release, Platform { arch: Arch::X64, ..mac }));
        assert!(!selected(&release, Platform { os: Os::Linux, ..mac }));
        assert!(!selected(&crate::release::iterm2_mac_release("3.7.10").unwrap(), mac));
        release.assets[0].size += 1;
        assert!(!selected(&release, mac));
        assert!(crate::release::iterm2_mac_release("3.7.8").is_none());
    }

    #[test]
    fn itsycal_selects_only_the_pinned_zip_on_apple_silicon() {
        use crate::curated::ITSYCAL;

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let selected = |release: &Release, platform| pick_asset(release, &[ITSYCAL.id], platform, &[PackageKind::MacZip]).is_some();
        for tag in ["0.15.14", "0.15.15"] {
            let mut release = crate::release::itsycal_mac_release(tag).unwrap();
            assert!(selected(&release, mac));
            assert!(!selected(&release, Platform { arch: Arch::X64, ..mac }));
            assert!(!selected(&release, Platform { os: Os::Linux, ..mac }));
            release.assets[0].sha256 = None;
            assert!(!selected(&release, mac));
        }
        assert!(!selected(&crate::release::itsycal_mac_release("0.29.0").unwrap(), mac));
    }

    #[test]
    fn signal_offers_only_the_reviewed_official_dmg_on_apple_silicon() {
        use crate::curated::SIGNAL_DESKTOP;

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let selected = |release: &Release, target| pick_asset(release, &[SIGNAL_DESKTOP.id], target, &[PackageKind::Dmg]).is_some();
        for tag in ["8.35.0", "8.36.0"] {
            let mut release = crate::release::signal_mac_release(tag).unwrap();
            assert!(selected(&release, mac));
            assert!(!selected(&release, Platform { arch: Arch::X64, ..mac }));
            assert!(!selected(&release, Platform { os: Os::Linux, ..mac }));
            let original = release.assets[0].clone();
            release.assets[0].size += 1;
            assert!(!selected(&release, mac));
            release.assets[0] = original.clone();
            release.assets[0].url = original.url.replace("updates.signal.org", "example.test");
            assert!(!selected(&release, mac));
            release.assets[0] = original;
            release.prerelease = true;
            assert!(!selected(&release, mac));
        }
        assert!(!selected(&crate::release::signal_mac_release("8.37.0").unwrap(), mac));
    }

    #[test]
    fn firefox_requires_an_exact_reviewed_mozilla_package_on_apple_silicon() {
        use crate::curated::FIREFOX;
        use crate::release::{FIREFOX_REVIEWED_TAGS, firefox_mac_release};

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let selected = |release: &Release, target| pick_asset(release, &[FIREFOX.id], target, &[PackageKind::Dmg]).is_some();
        for tag in FIREFOX_REVIEWED_TAGS {
            let mut release = firefox_mac_release(tag).unwrap();
            assert!(selected(&release, mac));
            assert!(!selected(&release, Platform { arch: Arch::X64, ..mac }));
            assert!(!selected(&release, Platform { os: Os::Windows, ..mac }));
            let original = release.assets[0].clone();
            release.assets[0].size += 1;
            assert!(!selected(&release, mac));
            release.assets[0] = original.clone();
            release.assets[0].url = original.url.replace("/en-US/", "/it/");
            assert!(!selected(&release, mac));
            release.assets[0] = original;
            release.assets[0].sha256 = None;
            assert!(!selected(&release, mac));
        }
        assert!(!selected(&firefox_mac_release("163.0").unwrap(), mac));
    }

    #[test]
    fn jan_macos_accepts_only_the_patched_apple_silicon_release() {
        let app = crate::curated::JAN;
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let accepted = |release: &Release, platform| pick_asset(release, &[app.id], platform, &[PackageKind::Dmg]).is_some();
        let release = crate::release::release_from_sums(app.repo, "v0.8.8", &[]);
        assert!(accepted(&release, mac));
        assert!(!accepted(&release, Platform { arch: Arch::X64, ..mac }));
        assert!(!accepted(&release, Platform { os: Os::Linux, ..mac }));

        let mut previous = crate::release::release_from_sums(app.repo, "v0.8.7", &[]);
        previous.assets = vec![crate::release::Asset {
            name: "Jan_0.8.7_universal.dmg".into(),
            url: "https://github.com/janhq/jan/releases/download/v0.8.7/Jan_0.8.7_universal.dmg".into(),
            size: 105_287_843,
            sha256: Some("bda3da88f0c799e4bbe08b95d039937e6f0d504d62b1bb79423b34aaae3aa1da".into()),
        }];
        assert!(!accepted(&previous, mac));
    }

    #[test]
    fn naps2_macos_accepts_only_reviewed_arm64_packages() {
        use crate::curated::NAPS2;

        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let select = |release: &Release, target| pick_asset(release, &[NAPS2.id], target, target.default_kinds()).is_some();
        for tag in ["v8.6.0", "v8.6.1"] {
            let mut release = crate::release::release_from_sums(NAPS2.repo, tag, &[]);
            assert!(select(&release, mac));
            assert!(!select(&release, Platform { arch: Arch::X64, ..mac }));
            assert!(pick_asset(&release, &["handy"], mac, mac.default_kinds()).is_none());
            release.prerelease = true;
            assert!(!select(&release, mac));
            release.prerelease = false;
            let asset = &mut release.assets[0];
            let original = asset.sha256.replace("a".repeat(64));
            assert!(!select(&release, mac));
            release.assets[0].sha256 = original;
            release.assets[0].url = release.assets[0].url.replace("arm64", "x64");
            release.assets[0].name = release.assets[0].name.replace("arm64", "x64");
            assert!(!select(&release, mac));
        }
        let mut future = crate::release::release_from_sums(NAPS2.repo, "v8.6.1", &[]);
        future.version = crate::version::parse("v8.6.2");
        future.tag = "v8.6.2".into();
        assert!(!select(&future, mac));
    }

    #[test]
    fn naps2_linux_requires_the_reviewed_bundle_for_its_architecture() {
        use crate::curated::NAPS2;

        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let select = |release: &Release, platform, kinds: &[PackageKind]| {
            pick_asset(release, &[NAPS2.id], platform, kinds).map(|(asset, kind)| (asset.name.clone(), kind))
        };
        for tag in ["v8.6.0", "v8.6.1"] {
            let mut release = crate::release::release_from_sums(NAPS2.repo, tag, &[]);
            let name = format!("naps2-{}-linux-x64.flatpak", &tag[1..]);
            let flatpak = &[PackageKind::Flatpak];
            assert_eq!(select(&release, linux, flatpak), Some((name.clone(), PackageKind::Flatpak)));
            assert!(select(&release, linux, &[PackageKind::Deb, PackageKind::MacPkg]).is_none());
            assert!(select(&release, Platform { arch: Arch::Arm64, ..linux }, flatpak).is_none());
            assert!(select(&release, Platform { os: Os::MacOs, arch: Arch::Arm64 }, flatpak).is_none());
            release.prerelease = true;
            assert!(select(&release, linux, flatpak).is_none());
            release.prerelease = false;
            release.assets.iter_mut().find(|asset| asset.name == name).unwrap().sha256 = Some("a".repeat(64));
            assert!(select(&release, linux, flatpak).is_none());
        }
    }

    #[test]
    fn reviewed_linux_appimages_require_verified_stable_asset_metadata() {
        use crate::curated::{LOSSLESSCUT, MUSESCORE, ONLYOFFICE, OPENSHOT, ORCA_SLICER, PENCIL2D, ZETTLR};

        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        for (app, version, filename) in [
            (crate::curated::OPENCODE, "2.4.2", "opencode-desktop-linux-x86_64.AppImage"),
            (crate::curated::ORCA, "1.4.280", "orca-linux.AppImage"),
            (crate::curated::ORCA, "1.4.281", "orca-linux.AppImage"),
            (crate::curated::TERMIX, "26.11.4", "termix_linux_x64_appimage.AppImage"),
            (PENCIL2D, "0.7.2", "pencil2d-linux-amd64-v0.7.2.AppImage"),
            (OPENSHOT, "4.1.1", "OpenShot-v4.1.1-x86_64.AppImage"),
            (MUSESCORE, "4.7.7", "MuseScore-Studio-4.7.7.261109195-x86_64.AppImage"),
            (ORCA_SLICER, "2.5.2", "OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.5.2.AppImage"),
            (ORCA_SLICER, "2.5.3", "OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.5.3.AppImage"),
            (LOSSLESSCUT, "3.70.2", "LosslessCut-linux-x86_64.AppImage"),
            (ZETTLR, "4.11.0", "Zettlr-4.11.0-x86_64.AppImage"),
            (ONLYOFFICE, "10.0.0", "DesktopEditors-x86_64.AppImage"),
        ] {
            let tag = format!("v{version}");
            let mut release = Release {
                assets: vec![Asset {
                    url: format!("{}{tag}/{filename}", crate::release::download_prefix(app.repo)),
                    name: filename.into(),
                    size: 42,
                    sha256: Some("a".repeat(64)),
                }],
                version: crate::version::parse(version),
                tag,
                ..Release::default()
            };
            let select = |release: &Release, platform| pick_asset(release, &[app.id], platform, &[PackageKind::AppImage]).is_some();
            assert!(select(&release, linux));
            assert!(!select(&release, Platform { arch: Arch::Arm64, ..linux }));
            assert!(!select(&release, Platform { os: Os::MacOs, ..linux }));
            release.prerelease = true;
            assert!(!select(&release, linux));
            release.prerelease = false;
            let expected_url = std::mem::replace(&mut release.assets[0].url, format!("https://example.com/{filename}"));
            assert!(!select(&release, linux));
            release.assets[0].url = expected_url;
            release.assets[0].sha256 = None;
            assert!(!select(&release, linux));
        }
    }

    #[test]
    fn a_new_termix_release_is_offered_only_with_the_same_asset() {
        let termix = &crate::curated::TERMIX;
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let name = "termix_linux_x64_appimage.AppImage";
        let release = |tag: &str, asset_name: &str, url_tag: &str, sha256: Option<&str>| Release {
            tag: tag.into(),
            version: crate::release::release_tag_version(termix.repo, tag),
            assets: vec![Asset {
                name: asset_name.into(),
                size: 270_000_000,
                url: format!("{}{url_tag}/{asset_name}", crate::release::download_prefix(termix.repo)),
                sha256: sha256.map(Into::into),
            }],
            ..Release::default()
        };
        let digest = "b".repeat(64);
        let offered = |release: &Release| pick_asset(release, &[termix.id], linux, &[PackageKind::AppImage]).map(|(asset, _)| asset.name.clone());
        // Releases published after the two the lifecycle proof ran on.
        for tag in ["v26.11.4", "v26.12.0"] {
            assert_eq!(offered(&release(tag, name, tag, Some(&digest))).as_deref(), Some(name), "{tag}");
        }
        // Anything that is not the same file of the same stable release stays out.
        for (label, candidate) in [
            ("another file", release("v26.11.4", "termix_linux_arm64_appimage.AppImage", "v26.11.4", Some(&digest))),
            ("a signature file", release("v26.11.4", "termix_linux_x64_appimage.AppImage.sig", "v26.11.4", Some(&digest))),
            ("a file of another release", release("v26.11.4", name, "v26.11.3", Some(&digest))),
            ("no digest", release("v26.11.4", name, "v26.11.4", None)),
            ("a malformed digest", release("v26.11.4", name, "v26.11.4", Some("not-a-digest"))),
            ("a pre-release tag", release("v26.11.4-rc1", name, "v26.11.4-rc1", Some(&digest))),
            ("a tag without the v", release("26.11.4", name, "26.11.4", Some(&digest))),
            ("a tag that isn't a version", release("nightly", name, "nightly", Some(&digest))),
        ] {
            assert_eq!(offered(&candidate), None, "{label}");
        }
        let mut flagged = release("v26.11.4", name, "v26.11.4", Some(&digest));
        flagged.prerelease = true;
        assert_eq!(offered(&flagged), None);
        let mut other_repo = release("v26.11.4", name, "v26.11.4", Some(&digest));
        other_repo.assets[0].url = other_repo.assets[0].url.replace(termix.repo, "someone-else/fork");
        assert_eq!(offered(&other_repo), None);
    }

    #[test]
    fn qualified_appimages_match_reviewed_bytes_and_platform() {
        use crate::curated::{
            DUST3D, INVOKE_COMMUNITY, MISTER_DOWNLOAD_MANAGER, OPEN_PENCIL, OPENWORK_DESKTOP, PASEO, RAWTHERAPEE, T3_CODE, ULTIMAKER_CURA,
            VOICE_STUDIO,
        };

        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        for (app, tags) in [
            (MISTER_DOWNLOAD_MANAGER, ["v0.5.0", "v0.5.2"]),
            (DUST3D, ["1.1.5", "1.1.6"]),
            (INVOKE_COMMUNITY, ["v1.8.4", "v1.8.5"]),
            (RAWTHERAPEE, ["5.12", "5.13"]),
            (OPEN_PENCIL, ["v0.16.0", "v0.17.0"]),
            (OPENWORK_DESKTOP, ["v0.18.72", "v0.18.73"]),
            (PASEO, ["v0.18.0", "v0.18.1"]),
            (T3_CODE, ["v0.1.12", "v0.1.13"]),
            (ULTIMAKER_CURA, ["5.13.0", "5.14.0"]),
            (VOICE_STUDIO, ["v0.5.7", "v0.5.8"]),
        ] {
            let select = |release: &Release, host| pick_asset(release, &[app.id], host, &[PackageKind::AppImage]).is_some();
            assert!(recipe_platform_verified(&[app.id], linux));
            assert_eq!(
                recipe_platform_verified(&[app.id], Platform { os: Os::MacOs, arch: Arch::Arm64 }),
                crate::release::qualified_mac_dmg_recipe(&[app.id]).is_some(),
            );
            for tag in tags {
                let mut release = crate::release::release_from_sums(app.repo, tag, &[]);
                assert!(select(&release, linux), "{} {tag}", app.id);
                assert!(!select(&release, Platform { arch: Arch::Arm64, ..linux }));
                assert!(!select(&release, Platform { os: Os::Windows, ..linux }));
                release.prerelease = true;
                assert!(!select(&release, linux));
                release.prerelease = false;
                let asset = release.assets.iter_mut().find(|asset| asset.name.ends_with(".AppImage")).unwrap();
                asset.sha256 = Some("f".repeat(64));
                assert!(!select(&release, linux));
            }
            assert!(!select(&crate::release::release_from_sums(app.repo, "v99.0.0", &[]), linux));
        }
    }

    #[test]
    fn tested_linux_appimages_are_available_without_github_api_quota() {
        let platform = Platform { os: Os::Linux, arch: Arch::X64 };
        for (repo, tag, filename, size) in [
            ("anomalyco/opencode", "v2.4.1", "opencode-desktop-linux-x86_64.AppImage", 325_645_884),
            ("anomalyco/opencode", "v2.4.2", "opencode-desktop-linux-x86_64.AppImage", 325_566_590),
            ("stablyai/orca", "v1.4.279", "orca-linux.AppImage", 287_088_086),
            ("stablyai/orca", "v1.4.280", "orca-linux.AppImage", 285_631_432),
            ("stablyai/orca", "v1.4.281", "orca-linux.AppImage", 287_697_368),
            ("pencil2d/pencil", "v0.7.1", "pencil2d-linux-amd64-v0.7.1.AppImage", 60_471_800),
            ("pencil2d/pencil", "v0.7.2", "pencil2d-linux-amd64-v0.7.2.AppImage", 60_471_800),
            ("OpenShot/openshot-qt", "v4.1.0", "OpenShot-v4.1.0-x86_64.AppImage", 258_708_672),
            ("OpenShot/openshot-qt", "v4.1.1", "OpenShot-v4.1.1-x86_64.AppImage", 258_921_664),
            ("musescore/MuseScore", "v4.7.6", "MuseScore-Studio-4.7.6.261022093-x86_64.AppImage", 192_616_952),
            ("musescore/MuseScore", "v4.7.7", "MuseScore-Studio-4.7.7.261109195-x86_64.AppImage", 192_743_928),
            ("mifi/lossless-cut", "v3.70.1", "LosslessCut-linux-x86_64.AppImage", 221_418_564),
            ("mifi/lossless-cut", "v3.70.2", "LosslessCut-linux-x86_64.AppImage", 221_357_823),
            ("OrcaSlicer/OrcaSlicer", "v2.5.1", "OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.5.1.AppImage", 201_116_152),
            ("OrcaSlicer/OrcaSlicer", "v2.5.2", "OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.5.2.AppImage", 201_034_232),
            ("OrcaSlicer/OrcaSlicer", "v2.5.3", "OrcaSlicer_Linux_AppImage_Ubuntu2404_V2.5.3.AppImage", 201_165_304),
            ("audacity/audacity", "Audacity-4.0.1", "audacity-linux-4.0.1-x86_64.AppImage", 73_755_128),
            ("audacity/audacity", "Audacity-4.0.2", "audacity-linux-4.0.2-x86_64.AppImage", 73_726_456),
            ("jgraph/drawio-desktop", "v32.6.10", "drawio-x86_64-32.6.10.AppImage", 152_706_651),
            ("jgraph/drawio-desktop", "v32.7.4", "drawio-x86_64-32.7.4.AppImage", 154_092_007),
            ("nextcloud-releases/desktop", "v35.0.2", "Nextcloud-35.0.2-x86_64.AppImage", 63_248_888),
            ("nextcloud-releases/desktop", "v35.0.3", "Nextcloud-35.0.3-x86_64.AppImage", 63_248_888),
            ("cryptomator/cryptomator", "1.19.6", "cryptomator-1.19.6-x86_64.AppImage", 59_075_064),
            ("cryptomator/cryptomator", "1.19.7", "cryptomator-1.19.7-x86_64.AppImage", 59_075_064),
            ("laurent22/joplin", "v3.7.22", "Joplin-3.7.22.AppImage", 207_329_204),
            ("laurent22/joplin", "v3.7.24", "Joplin-3.7.24.AppImage", 207_407_075),
            ("dail8859/NotepadNext", "v0.14", "NotepadNext-v0.14-x86_64.AppImage", 34_466_296),
            ("dail8859/NotepadNext", "v0.15", "NotepadNext-v0.15-x86_64.AppImage", 36_092_408),
            ("CyberTimon/RapidRAW", "v1.7.0", "03_RapidRAW_v1.7.0_ubuntu-22.04_amd64.AppImage", 114_608_632),
            ("CyberTimon/RapidRAW", "v1.7.1", "03_RapidRAW_v1.7.1_ubuntu-22.04_amd64.AppImage", 117_078_520),
            ("rustdesk/rustdesk", "1.5.1", "rustdesk-1.5.1-x86_64.AppImage", 88_472_056),
            ("rustdesk/rustdesk", "1.5.3", "rustdesk-1.5.3-x86_64.AppImage", 88_492_536),
            ("ActivityWatch/activitywatch", "v0.14.2", "activitywatch-linux-x86_64.AppImage", 109_992_440),
            ("ActivityWatch/activitywatch", "v0.14.3", "activitywatch-linux-x86_64.AppImage", 110_492_152),
            ("Zettlr/Zettlr", "v4.10.0", "Zettlr-4.10.0-x86_64.AppImage", 172_628_308),
            ("Zettlr/Zettlr", "v4.11.0", "Zettlr-4.11.0-x86_64.AppImage", 172_657_896),
            ("ONLYOFFICE/DesktopEditors", "v9.4.0", "DesktopEditors-x86_64.AppImage", 625_961_464),
            ("ONLYOFFICE/DesktopEditors", "v10.0.0", "DesktopEditors-x86_64.AppImage", 425_810_424),
        ] {
            let app = crate::hosted_catalog::apps().iter().find(|app| app.release_repository() == repo).unwrap_or_else(|| panic!("missing {repo}"));
            let release = crate::release::release_from_sums(repo, tag, &[]);
            let (asset, _) = pick_asset(&release, &[app.id], platform, &[PackageKind::AppImage]).expect("a reviewed fallback asset");
            assert_eq!(asset.name, filename);
            assert_eq!(asset.size, size);
            assert!(asset.sha256.as_ref().is_some_and(|sha| sha.len() == 64));
        }
    }

    /// KoboldCpp ships one Linux x64 file with no installer (`LinuxExecutable`): only the `nocuda` build whose name,
    /// size and SHA-256 are in the receipt is offered, on Linux x64 only (#309).
    #[test]
    fn koboldcpp_offers_only_its_receipted_nocuda_executable_on_linux_x64() {
        use crate::curated::KOBOLDCPP;
        let linux_x64 = Platform { os: Os::Linux, arch: Arch::X64 };
        let tag = "v1.126.2";
        let receipted = crate::linux_lot::receipts(KOBOLDCPP.repo, tag).next().expect("a receipt for the tag");
        assert_eq!(receipted.name, "koboldcpp-linux-x64-nocuda");
        let other =
            |name: &str| Asset { name: name.into(), size: receipted.size, url: format!("https://x/{name}"), sha256: receipted.sha256.clone() };
        let with = |assets: Vec<Asset>| Release { tag: tag.into(), version: Some(semver::Version::new(1, 126, 2)), assets, ..Release::default() };

        let release = with(vec![
            other("koboldcpp-linux-x64"),
            other("koboldcpp-linux-x64-oldpc"),
            other("koboldcpp.exe"),
            other("koboldcpp-mac-arm64"),
            receipted.clone(),
        ]);
        let (asset, kind) = pick_asset(&release, &[KOBOLDCPP.id], linux_x64, &[PackageKind::LinuxExecutable]).expect("the receipted file");
        assert_eq!((asset.name.as_str(), kind), ("koboldcpp-linux-x64-nocuda", PackageKind::LinuxExecutable));
        assert!(has_package_for(&KOBOLDCPP, &release, linux_x64));

        // The other files of the release, and a file of the right name that is not the receipt's, are refused.
        let wrong_hash = Asset { sha256: Some("0".repeat(64)), ..receipted.clone() };
        let wrong_size = Asset { size: receipted.size + 1, ..receipted.clone() };
        let refused = with(vec![
            other("koboldcpp-linux-x64"),
            other("koboldcpp-linux-x64-oldpc"),
            other("koboldcpp.exe"),
            other("koboldcpp-mac-arm64"),
            wrong_hash,
            wrong_size,
        ]);
        assert!(!has_package_for(&KOBOLDCPP, &refused, linux_x64));
        assert!(pick_asset(&refused, &[KOBOLDCPP.id], linux_x64, &[PackageKind::LinuxExecutable]).is_none());

        // A prerelease is never the reviewed package.
        let prerelease = Release { prerelease: true, ..release.clone() };
        assert!(!has_package_for(&KOBOLDCPP, &prerelease, linux_x64));

        // Not offered on any other system, even when the receipted file is in the release.
        for platform in [
            Platform { os: Os::Linux, arch: Arch::Arm64 },
            Platform { os: Os::MacOs, arch: Arch::Arm64 },
            Platform { os: Os::Windows, arch: Arch::X64 },
        ] {
            assert!(!has_package_for(&KOBOLDCPP, &release, platform), "{platform:?}");
        }
    }

    fn release(names: &[&str]) -> Release {
        Release {
            assets: names.iter().map(|n| Asset { name: (*n).into(), size: 1, url: format!("https://x/{n}"), sha256: None }).collect(),
            ..Release::default()
        }
    }

    const PHOTO: &[&str] = &[
        "photocraft-0.5.0-freebsd-x86_64.tar.gz",
        "photocraft-0.5.0-linux-aarch64.AppImage",
        "photocraft-0.5.0-linux-aarch64.AppImage.zsync",
        "photocraft-0.5.0-linux-aarch64.deb",
        "photocraft-0.5.0-linux-riscv64.tar.gz",
        "photocraft-0.5.0-linux-x86_64.AppImage",
        "photocraft-0.5.0-linux-x86_64.tar.gz",
        "photocraft-0.5.0-macos-universal.dmg",
        "photocraft-0.5.0-windows-x64-portable.zip",
        "photocraft-0.5.0-windows-x64.msi",
        "photocraft-0.5.0-windows-x86.msi",
        "photocraft-cli-0.5.0-macos-universal.zip",
        "photocraft-web-0.5.0.zip",
        "SHA256SUMS.txt",
    ];

    #[test]
    fn photocraft_selects_the_latest_hashed_universal_dmg_on_apple_silicon() {
        let app = crate::CraftApp::by_id("photocraft").unwrap();
        let host = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let tag = "v0.24.6";
        for arch in ["universal", "universal2", "x86_64+arm64"] {
            // Version and canonical DMG name from storytold/photocraft's v0.24.6 GitHub release.
            // Other architecture labels and the hash are generated test inputs.
            let name = format!("photocraft-0.24.6-macos-{arch}.dmg");
            let mut release = Release {
                tag: tag.into(),
                version: crate::version::parse(tag),
                assets: vec![Asset {
                    url: format!("{}{tag}/{name}", crate::release::download_prefix(app.repo)),
                    name: name.clone(),
                    size: 1,
                    sha256: Some("a".repeat(64)),
                }],
                ..Release::default()
            };
            assert_eq!(pick_asset(&release, &[app.id], host, &[PackageKind::Dmg]).map(|(asset, _)| &asset.name), Some(&name));
            let installed = crate::version::parse("0.23.1");
            assert!(has_package_for_update_from(app, &release, host, installed.as_ref()));
            release.assets[0].sha256 = None;
            assert!(!has_package_for(app, &release, host));
            assert!(!has_package_for_update_from(app, &release, host, installed.as_ref()));
        }
    }

    #[test]
    fn macos_prefers_the_published_universal_build() {
        // PhotoCraft v0.9.0's GitHub metadata, trimmed to its desktop DMG, under the name of the
        // example app: PhotoCraft's historical releases still require a matching receipt.
        let json = include_str!("../tests/fixtures/photocraft-release.json").replace("photocraft", EXAMPLE);
        let mut r = crate::release::parse_github_release(&json, &format!("storytold/{EXAMPLE}")).unwrap();
        // Split builds must not outrank the published universal DMG, even when listed first.
        r.assets.splice(0..0, release(&["examplecraft-0.9.0-macos-arm64.dmg", "examplecraft-0.9.0-macos-x86_64.dmg"]).assets);
        for arch in [Arch::X64, Arch::Arm64] {
            let (asset, kind) = pick_asset(&r, &[EXAMPLE], Platform { os: Os::MacOs, arch }, &[PackageKind::Dmg]).unwrap();
            assert_eq!(asset.name, "examplecraft-0.9.0-macos-universal.dmg");
            assert_eq!(kind, PackageKind::Dmg);
        }
    }

    #[test]
    fn texturecraft_selects_published_desktop_assets() {
        let release =
            crate::release::parse_github_release(include_str!("../tests/fixtures/texturecraft-release.json"), "storytold/texturecraft").unwrap();
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        assert!(pick_asset(&release, &["texturecraft"], windows, &[PackageKind::Msi]).is_none());
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let (asset, selected) = pick_asset(&release, &["texturecraft"], linux, &[PackageKind::Flatpak]).unwrap();
        assert_eq!(asset.name, "texturecraft-0.1.0-linux-x86_64.flatpak");
        assert_eq!(selected, PackageKind::Flatpak);
        // On macOS TextureCraft installs only a disk image with a receipt (#123): 0.1.0 was never
        // cycled there, so its published image is not taken.
        let mac = Platform { os: Os::MacOs, arch: Arch::X64 };
        assert!(pick_asset(&release, &["texturecraft"], mac, &[PackageKind::Dmg]).is_none());
    }

    /// ArtCraft Studio's release fixture resolves the right asset across macOS, Windows, and Linux.
    #[test]
    fn artcraft_studio_selects_published_desktop_assets() {
        let release = crate::release::parse_github_release(include_str!("../tests/fixtures/artcraft-release.json"), "storytold/artcraft").unwrap();
        assert_eq!(release.version, Some(crate::version::Version::new(0, 41, 1)));
        for (os, arch, kind, expected) in [
            (Os::Windows, Arch::X64, PackageKind::Msi, "ArtCraft_0.41.1_x64_en-US.msi"),
            (Os::MacOs, Arch::Arm64, PackageKind::Dmg, "ArtCraft_0.41.1_universal.dmg"),
            (Os::MacOs, Arch::X64, PackageKind::Dmg, "ArtCraft_0.41.1_universal.dmg"),
            (Os::Linux, Arch::X64, PackageKind::AppImage, "artcraft-0.41.1-linux-x86_64.AppImage"),
            (Os::Linux, Arch::X64, PackageKind::Flatpak, "artcraft-0.41.1-linux-x86_64.flatpak"),
            (Os::Linux, Arch::X64, PackageKind::TarGz, "artcraft-0.41.1-linux-x86_64.tar.gz"),
            (Os::Linux, Arch::Arm64, PackageKind::TarGz, "artcraft-0.41.1-linux-aarch64.tar.gz"),
        ] {
            let platform = Platform { os, arch };
            let (asset, selected) = pick_asset(&release, &["artcraft"], platform, &[kind]).unwrap();
            assert_eq!(asset.name, expected);
            assert_eq!(selected, kind);
        }
    }

    #[test]
    fn freebsd_picks_the_tarball_for_the_processor() {
        // SoundCraft v0.10.0's GitHub metadata, trimmed to its FreeBSD tarballs, renamed to the
        // example app (#172): SoundCraft itself is no longer offered on FreeBSD (#204).
        let json = include_str!("../tests/fixtures/soundcraft-release.json").replace("soundcraft", EXAMPLE);
        let r = crate::release::parse_github_release(&json, &format!("storytold/{EXAMPLE}")).unwrap();
        let pick = |arch| {
            let platform = Platform { os: Os::FreeBsd, arch };
            pick_asset(&r, &[EXAMPLE], platform, platform.default_kinds()).map(|(a, k)| (a.name.as_str(), k))
        };
        assert_eq!(pick(Arch::X64), Some(("examplecraft-0.10.0-freebsd-x86_64.tar.gz", PackageKind::TarGz)));
        assert_eq!(pick(Arch::Arm64), Some(("examplecraft-0.10.0-freebsd-aarch64.tar.gz", PackageKind::TarGz)));
        for arch in [Arch::X86, Arch::Riscv64] {
            assert_eq!(pick(arch), None);
        }
        // An x86_64 machine never takes the ARM tarball, nor an ARM machine the x86_64 one.
        let only_arm = release(&["examplecraft-0.10.0-freebsd-aarch64.tar.gz"]);
        assert_eq!(pick_asset(&only_arm, &[EXAMPLE], Platform { os: Os::FreeBsd, arch: Arch::X64 }, &[PackageKind::TarGz]), None);
        let only_x64 = release(&["examplecraft-0.10.0-freebsd-x86_64.tar.gz"]);
        assert_eq!(pick_asset(&only_x64, &[EXAMPLE], Platform { os: Os::FreeBsd, arch: Arch::Arm64 }, &[PackageKind::TarGz]), None);
    }

    #[test]
    fn macos_split_builds_match_the_processor() {
        let r = release(&["examplecraft-0.5.0-macos-arm64.dmg", "examplecraft-0.5.0-macos-x86_64.dmg"]);
        let pick = |arch| pick_asset(&r, &[EXAMPLE], Platform { os: Os::MacOs, arch }, &[PackageKind::Dmg]).map(|(a, _)| a.name.as_str());
        assert_eq!(pick(Arch::X64), Some("examplecraft-0.5.0-macos-x86_64.dmg"));
        assert_eq!(pick(Arch::Arm64), Some("examplecraft-0.5.0-macos-arm64.dmg"));
    }

    #[test]
    fn intel_macos_never_selects_an_arm_only_build() {
        for token in ["macos-aarch64", "macos-arm64"] {
            let name = format!("examplecraft-0.5.0-{token}.dmg");
            let r = release(&[&name]);
            assert_eq!(pick_asset(&r, &[EXAMPLE], Platform { os: Os::MacOs, arch: Arch::X64 }, &[PackageKind::Dmg]), None);
            assert_eq!(
                pick_asset(&r, &[EXAMPLE], Platform { os: Os::MacOs, arch: Arch::Arm64 }, &[PackageKind::Dmg]).map(|(a, _)| a.name.as_str()),
                Some(name.as_str())
            );
        }
    }

    #[test]
    fn apple_silicon_rejects_an_intel_only_release() {
        let r = release(&["examplecraft-0.5.0-macos-x86_64.dmg"]);
        for arch in [Arch::Arm64, Arch::X86, Arch::Riscv64] {
            assert_eq!(pick_asset(&r, &[EXAMPLE], Platform { os: Os::MacOs, arch }, &[PackageKind::Dmg]), None);
        }
        assert!(pick_asset(&r, &[EXAMPLE], Platform { os: Os::MacOs, arch: Arch::X64 }, &[PackageKind::Dmg]).is_some());
    }

    #[test]
    fn asset_names_carry_their_architecture() {
        let arch = |name: &str| parse_asset_name(name, &["photocraft"]).unwrap().arch();
        assert_eq!(arch("photocraft-0.5.0-windows-x64.msi"), Some(Arch::X64));
        assert_eq!(arch("photocraft-0.5.0-windows-x86.msi"), Some(Arch::X86));
        assert_eq!(arch("photocraft-0.5.0-linux-aarch64.tar.gz"), Some(Arch::Arm64));
        assert_eq!(arch("photocraft-0.5.0-macos-universal.dmg"), None);
    }

    #[test]
    fn reads_asset_names() {
        let n = parse_asset_name("photocraft-0.2.0-rc.1-windows-arm64-portable.zip", &["photocraft"]).unwrap();
        assert_eq!((n.version.as_str(), n.token.as_str(), n.kind), ("0.2.0-rc.1", "windows-arm64", PackageKind::PortableZip));
        let n = parse_asset_name("printcraft-0.2.1-linux-x86_64.tar.gz", &["pdfcraft", "printcraft"]).unwrap();
        assert_eq!((n.stem.as_str(), n.kind), ("printcraft", PackageKind::TarGz));
        for other in
            ["photocraft-cli-0.5.0-macos-universal.zip", "photocraft-web-0.5.0.zip", "SHA256SUMS.txt", "photocraft-0.5.0-linux-x86_64.AppImage.zsync"]
        {
            assert_eq!(parse_asset_name(other, &["photocraft"]), None, "{other}");
        }
        // FigCraft also ships its collaboration server; that tarball is not the app.
        assert_eq!(parse_asset_name("figcraft-server-0.5.1-linux-x86_64.tar.gz", &["figcraft"]), None);
        assert!(parse_asset_name("figcraft-0.5.1-linux-x86_64.tar.gz", &["figcraft"]).is_some());
    }

    /// Studio's underscore-form MSI and DMG names parse cleanly, including `x86_64` and non-ASCII prefixes.
    #[test]
    fn reads_artcraft_studio_asset_names() {
        let dmg = parse_asset_name("ArtCraft_0.41.1_universal.dmg", &["artcraft"]).unwrap();
        assert_eq!((dmg.version.as_str(), dmg.token.as_str(), dmg.kind), ("0.41.1", "macos-universal", PackageKind::Dmg));

        let x86_64_dmg = parse_asset_name("ArtCraft_0.41.1_x86_64.dmg", &["artcraft"]).unwrap();
        assert_eq!((x86_64_dmg.version.as_str(), x86_64_dmg.token.as_str(), x86_64_dmg.kind), ("0.41.1", "macos-x86_64", PackageKind::Dmg));

        let msi = parse_asset_name("ArtCraft_0.41.1_x64_en-US.msi", &["artcraft"]).unwrap();
        assert_eq!((msi.version.as_str(), msi.token.as_str(), msi.kind), ("0.41.1", "windows-x64", PackageKind::Msi));

        let x86_64_msi = parse_asset_name("ArtCraft_0.41.1_x86_64.msi", &["artcraft"]).unwrap();
        assert_eq!((x86_64_msi.version.as_str(), x86_64_msi.token.as_str(), x86_64_msi.kind), ("0.41.1", "windows-x64", PackageKind::Msi));

        assert_eq!(parse_asset_name("artcrafé_0.41.1_x64.msi", &["artcraft"]), None);
    }

    #[test]
    fn picks_the_native_build_first_and_falls_back_to_emulation() {
        // The generic rule, on the example app (#172): PhotoCraft itself is offered only where
        // the verified list proves it (#204) and installs only a reviewed image on macOS (#123).
        let names: Vec<String> = PHOTO.iter().map(|name| name.replace("photocraft", EXAMPLE)).collect();
        let r = release(&names.iter().map(String::as_str).collect::<Vec<_>>());
        let pick = |os, arch, kinds: &[PackageKind]| pick_asset(&r, &[EXAMPLE], Platform { os, arch }, kinds).map(|(a, _)| a.name.clone());
        let mac_pick = pick_asset(&r, &[EXAMPLE], Platform { os: Os::MacOs, arch: Arch::Arm64 }, &[PackageKind::Dmg]);
        assert_eq!(mac_pick.map(|(a, _)| a.name.as_str()), Some("examplecraft-0.5.0-macos-universal.dmg"));
        assert_eq!(pick(Os::Linux, Arch::Arm64, &[PackageKind::AppImage]).as_deref(), Some("examplecraft-0.5.0-linux-aarch64.AppImage"));
        assert_eq!(pick(Os::Linux, Arch::Arm64, &[PackageKind::TarGz]), None);
        assert_eq!(pick(Os::Linux, Arch::Riscv64, &[PackageKind::TarGz]).as_deref(), Some("examplecraft-0.5.0-linux-riscv64.tar.gz"));
        assert_eq!(pick(Os::FreeBsd, Arch::X64, &[PackageKind::TarGz]).as_deref(), Some("examplecraft-0.5.0-freebsd-x86_64.tar.gz"));
        let windows = release(&["generic-0.5.0-windows-x64.msi", "generic-0.5.0-windows-x86.msi", "generic-0.5.0-windows-x64-portable.zip"]);
        let pick_windows = |arch, kinds: &[PackageKind]| {
            pick_asset(&windows, &["generic"], Platform { os: Os::Windows, arch }, kinds).map(|(asset, _)| asset.name.as_str())
        };
        assert_eq!(pick_windows(Arch::X64, &[PackageKind::Msi]), Some("generic-0.5.0-windows-x64.msi"));
        // No arm64 MSI in this release: Windows on ARM runs the x64 build.
        assert_eq!(pick_windows(Arch::Arm64, &[PackageKind::Msi]), Some("generic-0.5.0-windows-x64.msi"));
        // Preference order across kinds.
        assert_eq!(pick_windows(Arch::X64, &[PackageKind::PortableZip, PackageKind::Msi]), Some("generic-0.5.0-windows-x64-portable.zip"));
        assert_eq!(pick_windows(Arch::X86, &[PackageKind::PortableZip, PackageKind::Msi]), Some("generic-0.5.0-windows-x86.msi"));

        let p_riscv = Platform { os: Os::Linux, arch: Arch::Riscv64 };
        assert_eq!(
            pick_asset(&r, &[EXAMPLE], p_riscv, p_riscv.default_kinds()).map(|(a, _)| a.name.clone()).as_deref(),
            Some("examplecraft-0.5.0-linux-riscv64.tar.gz")
        );
        assert_eq!(
            pick_asset(&r, &[EXAMPLE], p_riscv, p_riscv.download_kinds()).map(|(a, _)| a.name.clone()).as_deref(),
            Some("examplecraft-0.5.0-linux-riscv64.tar.gz")
        );
        let r_riscv_deb =
            release(&["examplecraft-0.5.0-linux-riscv64.tar.gz", "examplecraft-0.5.0-linux-riscv64.deb", "examplecraft-0.5.0-linux-riscv64.rpm"]);
        assert_eq!(
            pick_asset(&r_riscv_deb, &[EXAMPLE], p_riscv, p_riscv.download_kinds()).map(|(a, _)| a.name.clone()).as_deref(),
            Some("examplecraft-0.5.0-linux-riscv64.deb")
        );
    }

    #[test]
    fn strictly_matches_architecture_for_all_linux_package_formats() {
        let multi_arch_release = release(&[
            "examplecraft-0.5.0-linux-aarch64.AppImage",
            "examplecraft-0.5.0-linux-x86_64.AppImage",
            "examplecraft-0.5.0-linux-aarch64.deb",
            "examplecraft-0.5.0-linux-x86_64.deb",
            "examplecraft-0.5.0-linux-aarch64.rpm",
            "examplecraft-0.5.0-linux-x86_64.rpm",
            "examplecraft-0.5.0-linux-aarch64.pkg.tar.zst",
            "examplecraft-0.5.0-linux-x86_64.pkg.tar.zst",
            "examplecraft-0.5.0-linux-aarch64.flatpak",
            "examplecraft-0.5.0-linux-x86_64.flatpak",
            "examplecraft-0.5.0-linux-aarch64.tar.gz",
            "examplecraft-0.5.0-linux-x86_64.tar.gz",
        ]);

        let p_x64 = Platform { os: Os::Linux, arch: Arch::X64 };
        let p_arm64 = Platform { os: Os::Linux, arch: Arch::Arm64 };

        for kind in [PackageKind::AppImage, PackageKind::Deb, PackageKind::Rpm, PackageKind::ArchPkg, PackageKind::Flatpak, PackageKind::TarGz] {
            let pick_x64 = pick_asset(&multi_arch_release, &[EXAMPLE], p_x64, &[kind]).map(|(a, _)| a.name.clone());
            assert!(pick_x64.as_deref().unwrap().contains("linux-x86_64"), "Expected x86_64 asset for {kind:?}, got {pick_x64:?}");

            let pick_arm64 = pick_asset(&multi_arch_release, &[EXAMPLE], p_arm64, &[kind]).map(|(a, _)| a.name.clone());
            assert!(pick_arm64.as_deref().unwrap().contains("linux-aarch64"), "Expected aarch64 asset for {kind:?}, got {pick_arm64:?}");
        }

        // On x86_64 Linux, an aarch64-only asset must NEVER match or fall back
        let arm_only_release = release(&[
            "examplecraft-0.5.0-linux-aarch64.AppImage",
            "examplecraft-0.5.0-linux-aarch64.deb",
            "examplecraft-0.5.0-linux-aarch64.rpm",
            "examplecraft-0.5.0-linux-aarch64.pkg.tar.zst",
            "examplecraft-0.5.0-linux-aarch64.flatpak",
            "examplecraft-0.5.0-linux-aarch64.tar.gz",
        ]);
        for kind in [PackageKind::AppImage, PackageKind::Deb, PackageKind::Rpm, PackageKind::ArchPkg, PackageKind::Flatpak, PackageKind::TarGz] {
            assert_eq!(pick_asset(&arm_only_release, &[EXAMPLE], p_x64, &[kind]), None, "x86_64 must never match an aarch64 asset for {kind:?}");
        }
    }

    /// The checked-in weights are the receipts' own: the watcher reads the file, so it must not drift (#324).
    #[test]
    fn card_weights_file_matches_the_receipts() {
        let file: serde_json::Value = serde_json::from_str(include_str!("../card-weights.json")).expect("card weights file reads");
        assert_eq!(file["schema"], serde_json::Value::from(1));
        let rows: Vec<serde_json::Value> = card_exact()
            .into_iter()
            .map(|receipt| serde_json::json!({"id": receipt.id, "platform": receipt.system, "tag": receipt.tag, "name": receipt.name, "size": receipt.size}))
            .collect();
        let filed: Vec<serde_json::Value> = file["exact"]
            .as_array()
            .expect("exact array")
            .iter()
            .map(|row| serde_json::json!({"id": row["id"], "platform": row["platform"], "tag": row["tag"], "name": row["name"], "size": row["size"]}))
            .collect();
        assert_eq!(filed, rows);
    }

    /// A release with a receipt weighs the receipted file: Beekeeper Studio v6.3.5 ships x64
    /// and arm64 AppImages, and the launcher installs the receipted x64 one (#324).
    #[test]
    fn card_weighs_the_receipted_file() {
        let repo = "beekeeper-studio/beekeeper-studio";
        let tag = "v6.3.5";
        let sha = "89ddb6e274e04432a33341e7db0e5e81cecef4a387cffd9f32c4a44e6c3c4985";
        let assets: Vec<Asset> = [("Beekeeper-Studio-6.3.5-arm64.AppImage", 363_233_178), ("Beekeeper-Studio-6.3.5.AppImage", 364_281_356)]
            .into_iter()
            .map(|(name, size)| Asset {
                name: name.into(),
                size,
                url: format!("https://github.com/{repo}/releases/download/{tag}/{name}"),
                sha256: Some(sha.into()),
            })
            .collect();
        let release = Release { tag: tag.into(), version: crate::release::release_tag_version(repo, tag), assets, ..Release::default() };
        let (asset, kind) = card_asset(&release, "beekeeper-studio", "linux").expect("the receipted x64 AppImage");
        assert_eq!(asset.name, "Beekeeper-Studio-6.3.5.AppImage");
        assert_eq!(asset.size, 364_281_356);
        assert_eq!(kind, PackageKind::AppImage);
    }

    /// CodeNomad v1.3.0 (ticket #324) has no receipt on Linux: the launcher installs nothing
    /// of it, so the card keeps the interval instead of weighing the Tauri file it cannot
    /// install (review of #533). Where the launcher takes nothing the choice stays unknown.
    #[test]
    fn card_without_receipt_keeps_the_interval() {
        let repo = crate::curated::CODENOMAD.repo;
        let tag = "v1.3.0";
        let assets: Vec<Asset> = [
            ("CodeNomad-Electron-linux-x64-1.3.0.deb", 162_418_992),
            ("CodeNomad-Rune-linux-arm64-1.3.0.AppImage", 58_812_936),
            ("CodeNomad-Rune-linux-x64-1.3.0.AppImage", 61_467_128),
            ("CodeNomad-Server-linux-arm64-1.3.0.tar.gz", 25_827_174),
            ("CodeNomad-Server-linux-x64-1.3.0.tar.gz", 26_710_638),
            ("CodeNomad-Tauri-linux-x64-1.3.0.AppImage", 213_727_736),
        ]
        .into_iter()
        .map(|(name, size)| Asset { name: name.into(), size, url: format!("https://github.com/{repo}/releases/download/{tag}/{name}"), sha256: None })
        .collect();
        let release = Release { tag: tag.into(), version: crate::release::release_tag_version(repo, tag), assets, ..Release::default() };
        assert!(card_asset(&release, "codenomad", "linux").is_none());
        assert!(card_asset(&release, "codenomad", "macos").is_none());
        assert!(card_asset(&release, "codenomad", "windows").is_none());
        assert!(card_asset(&release, "unknown-app", "linux").is_none());
    }

    /// A Windows release with a receipt weighs the receipted MSI, decoys aside: Mailcraft's
    /// verified tag resolves the installer Install takes on Windows x64 (#324).
    #[test]
    fn card_weighs_the_receipted_windows_msi() {
        let id = "mailcraft";
        let tag = crate::verified_versions::bundled()["windows"]["x64"][id].clone();
        let receipted = crate::release::reviewed_windows_msi_exact(id, &tag);
        assert!(!receipted.is_empty(), "the verified tag keeps its Windows receipt");
        let receipt = &receipted[0];
        let repo = crate::release::reviewed_windows_msi_repo(id).expect("a Windows recipe");
        let mut assets = vec![Asset {
            name: receipt.name.clone(),
            size: receipt.size,
            url: format!("https://github.com/{repo}/releases/download/{tag}/{}", receipt.name),
            sha256: receipt.sha256.clone(),
        }];
        assets.push(Asset {
            name: receipt.name.replace(".msi", "-portable.zip"),
            size: receipt.size + 1,
            url: format!("https://github.com/{repo}/releases/download/{tag}/portable.zip"),
            sha256: None,
        });
        let release = Release { tag: tag.clone(), version: crate::release::release_tag_version(repo, &tag), assets, ..Release::default() };
        let (asset, kind) = card_asset(&release, id, "windows").expect("the receipted MSI");
        assert_eq!(asset.name, receipt.name);
        assert_eq!(asset.size, receipt.size);
        assert_eq!(kind, PackageKind::Msi);
    }

    /// Without a Windows receipt the card keeps the interval even where a recipe exists:
    /// a tag the receipts do not know resolves nothing, like an id without a recipe.
    #[test]
    fn card_without_windows_receipt_keeps_the_interval() {
        let id = "mailcraft";
        let tag = "v99.99.99";
        let known = crate::verified_versions::bundled()["windows"]["x64"][id].clone();
        let receipted = crate::release::reviewed_windows_msi_exact(id, &known);
        assert!(!receipted.is_empty(), "the test tag below stays unknown");
        let receipt = &receipted[0];
        let repo = crate::release::reviewed_windows_msi_repo(id).expect("a Windows recipe");
        let release = Release {
            tag: tag.into(),
            version: crate::release::release_tag_version(repo, tag),
            assets: vec![Asset {
                name: receipt.name.clone(),
                size: receipt.size,
                url: format!("https://github.com/{repo}/releases/download/{tag}/{}", receipt.name),
                sha256: receipt.sha256.clone(),
            }],
            ..Release::default()
        };
        assert!(card_asset(&release, id, "windows").is_none());
    }

    /// The index also carries historic receipted tags: Mailcraft v0.15.0 is neither the
    /// catalog nor the verified tag, yet its reviewed MSI is listed with the pinned size.
    #[test]
    fn card_exact_contains_the_historic_windows_receipt() {
        let found = card_exact().into_iter().find(|exact| exact.id == "mailcraft" && exact.system == "windows" && exact.tag == "v0.15.0");
        let receipt = found.expect("the historic receipted tag stays in the file");
        assert_eq!(receipt.name, "mailcraft-0.15.0-windows-x64.msi");
        assert_eq!(receipt.size, 29_908_992);
        assert_eq!(receipt.kind, PackageKind::Msi);
    }

    /// Arm keys of `reviewed_assets` for the receipt guard: literal (`repo`, `tag`)
    /// keys plus the two explicit exceptions (Godot, Zotero). Values always come from
    /// the compiled selectors, never from this text.
    fn receipt_arm_keys() -> Vec<(String, String)> {
        // The arm span of `reviewed_assets`, string-aware so a `=>` inside a receipt can
        // never split an arm.
        fn balanced<'a>(source: &'a str, from: &str, open: u8, shut: u8) -> &'a str {
            let mut rest = &source[source.find(from).unwrap_or_else(|| panic!("unknown {from}"))..];
            rest = &rest[rest.find(open as char).unwrap_or_else(|| panic!("open {from}"))..];
            let bytes = rest.as_bytes();
            let mut depth = 0usize;
            let mut at = 0usize;
            let mut quote = false;
            while at < bytes.len() {
                let byte = bytes[at];
                if quote {
                    if byte == b'\\' {
                        at += 1;
                    } else if byte == b'"' {
                        quote = false;
                    }
                } else if byte == b'"' {
                    quote = true;
                } else if byte == open {
                    depth += 1;
                } else if byte == shut {
                    depth -= 1;
                    if depth == 0 {
                        return &rest[..=at];
                    }
                }
                at += 1;
            }
            panic!("shut {from}");
        }
        // Two views of the arm span: keys keep their strings but lose comments and
        // whitespace (format-proof parsing); the arrow count additionally loses strings,
        // so a `=>` inside a receipt can never split an arm.
        fn views(span: &str) -> (String, String) {
            let mut bare = String::with_capacity(span.len());
            let mut quote = false;
            let mut escape = false;
            let mut line_comment = false;
            let mut chars = span.chars();
            while let Some(cell) = chars.next() {
                if line_comment {
                    if cell == '\n' {
                        line_comment = false;
                    }
                    continue;
                }
                if quote {
                    bare.push(cell);
                    if escape {
                        escape = false;
                    } else if cell == '\\' {
                        escape = true;
                    } else if cell == '"' {
                        quote = false;
                    }
                    continue;
                }
                if cell == '"' {
                    quote = true;
                    bare.push(cell);
                    continue;
                }
                if cell == '/' && chars.clone().next() == Some('/') {
                    line_comment = true;
                    chars.next();
                    continue;
                }
                bare.push(cell);
            }
            let keys: String = bare.split_whitespace().collect();
            let mut count = String::with_capacity(keys.len());
            let mut rest = keys.as_str();
            while let Some(open) = rest.find('"') {
                count.push_str(&rest[..open]);
                let mut shut = open + 1;
                while rest.as_bytes()[shut] != b'"' {
                    shut += 1 + usize::from(rest.as_bytes()[shut] == b'\\');
                }
                rest = &rest[shut + 1..];
            }
            count.push_str(rest);
            (keys, count)
        }
        let source = include_str!("release.rs");
        let span = balanced(source, "match (repo, tag)", b'{', b'}');
        let (mut keys, count) = views(span);
        // Godot keeps its repo in the compiled const: tags stay literal, the repo value
        // comes from `crate::curated::GODOT_RELEASES_REPO`, never from this text.
        let godot = "(crate::curated::GODOT_RELEASES_REPO,\"";
        let mut godot_tags: Vec<String> = Vec::new();
        while let Some(open) = keys.find(godot) {
            let after = &keys[open + godot.len()..];
            let shut = after.find('"').unwrap_or_else(|| panic!("shut godot tag"));
            godot_tags.push(after[..shut].to_string());
            keys.replace_range(open..open + godot.len() + shut + "\")=>".len(), "");
        }
        // Zotero is the one dynamic arm: a tag binding over the dmg table. The table is
        // proven msi-free below, so this arm contributes no Windows weight by
        // construction; any other binding form fails.
        let mut dynamic = 0;
        let zotero = "(\"zotero/zotero\",";
        if let Some(open) = keys.find(zotero) {
            let after = &keys[open + zotero.len()..];
            let shut = after.find(")=>").unwrap_or_else(|| panic!("shut zotero key"));
            let binding = &after[..shut];
            if binding.starts_with('"') {
                panic!("zotero turned literal: weigh it as a receipted pair");
            }
            assert!(!binding.is_empty() && binding.chars().all(|cell| cell.is_ascii_alphanumeric() || cell == '_'), "unknown zotero key");
            assert!(span.contains("ZOTERO_DMG_RECEIPTS"), "unknown zotero body");
            keys.replace_range(open..open + zotero.len() + shut + ")=>".len(), "");
            dynamic += 1;
        }
        let decl = &source[source.find("const ZOTERO_DMG_RECEIPTS").unwrap_or_else(|| panic!("unknown zotero table"))..];
        let init = decl.find("= &[").unwrap_or_else(|| panic!("open zotero table"));
        // Balance from the initializer: the first `[` after the name belongs to the type.
        let receipts = balanced(&decl[init + 3..], "[", b'[', b']');
        assert!(!views(receipts).0.contains(".msi"), "zotero table must stay msi-free");
        assert!(!receipts.contains("DigestReceipt"), "the zotero span is the table, not its type");
        assert!(receipts.contains("Zotero-") && receipts.contains(".dmg"), "the zotero span holds table entries");
        // The next code point outside a receipt string: a `(` inside a file name must
        // never open a group.
        fn outside(hay: &str, needle: char) -> Option<usize> {
            let mut quote = false;
            let mut escape = false;
            for (at, cell) in hay.char_indices() {
                if quote {
                    if escape {
                        escape = false;
                    } else if cell == '\\' {
                        escape = true;
                    } else if cell == '"' {
                        quote = false;
                    }
                    continue;
                }
                if cell == '"' {
                    quote = true;
                } else if cell == needle {
                    return Some(at);
                }
            }
            None
        }
        // Literal arm keys: a parenthesised group followed by `=>`. Body tuples, calls
        // and closures are skipped: only `=>` marks a key. Names, sizes and admissibility
        // always come from the compiled selectors below, never from this text.
        let mut pairs: Vec<(String, String)> = Vec::new();
        let mut rest = keys.as_str();
        while let Some(open) = outside(rest, '(') {
            let len = balanced(&rest[open..], "(", b'(', b')').len();
            let group = rest[open..open + len].to_string();
            rest = &rest[open + len..];
            if !rest.starts_with("=>") {
                continue;
            }
            let inner = &group[1..group.len() - 1];
            let Some(inner) = inner.strip_prefix('"') else {
                panic!("unknown receipt key {group}");
            };
            let Some(comma) = inner.find("\",\"") else {
                panic!("unknown receipt key {group}");
            };
            let (repo, tag) = (&inner[..comma], &inner[comma + 3..]);
            let Some(tag) = tag.strip_suffix('"') else {
                panic!("unknown receipt key {group}");
            };
            pairs.push((repo.to_string(), tag.to_string()));
        }
        for tag in &godot_tags {
            pairs.push((crate::curated::GODOT_RELEASES_REPO.to_string(), tag.clone()));
        }
        // Every `=>` is accounted for: literal keys, the explicit exceptions, and the one
        // empty catch-all. A new arm shape leaves a surplus and fails here.
        let total = count.matches("=>").count();
        assert_eq!(total, pairs.len() + dynamic + 1, "unparsed receipt arm");
        assert!(keys.contains("_=>&[],"), "the receipt catch-all must stay empty");
        pairs
    }

    /// A weighed Windows file: app id, tag, asset name and bytes.
    type WindowsWeight = (String, String, String, u64);

    /// Expected Windows weights from the compiled selectors: the receipted MSI files
    /// Install takes for each (`id`, `tag`); repos without a recipe come back as orphans.
    fn expected_msi_weights(pairs: &[(String, String)]) -> (std::collections::BTreeSet<WindowsWeight>, Vec<(String, u64)>) {
        use std::collections::{BTreeMap, BTreeSet};
        // Recipe repos to app ids, from the compiled selectors.
        let mut repo_to_id: BTreeMap<String, String> = BTreeMap::new();
        for app in crate::curated::apps() {
            if let Some(repo) = crate::release::reviewed_windows_msi_repo(&app.id) {
                assert!(repo_to_id.insert(repo.to_string(), app.id.clone()).is_none(), "two ids share a windows recipe repo");
            }
        }
        // Expected weights, resolved by the compiled selectors: the receipted MSI files
        // Install takes for each (`id`, `tag`). Repos without a recipe are orphans.
        let mut expected: BTreeSet<(String, String, String, u64)> = BTreeSet::new();
        let mut orphans: Vec<(String, u64)> = Vec::new();
        for (repo, tag) in pairs {
            match repo_to_id.get(repo.as_str()) {
                Some(id) => {
                    for asset in crate::release::reviewed_windows_msi_exact(id, tag) {
                        assert!(asset.name.ends_with(".msi"), "the exact selector weighs only msi");
                        expected.insert((id.clone(), tag.clone(), asset.name, asset.size));
                    }
                }
                None => {
                    for asset in crate::release::reviewed_assets_of(repo, tag) {
                        if asset.name.ends_with(".msi") {
                            orphans.push((asset.name, asset.size));
                        }
                    }
                }
            }
        }
        (expected, orphans)
    }

    /// Windows rows the cards generate in memory.
    fn generated_windows_weights() -> std::collections::BTreeSet<WindowsWeight> {
        use std::collections::BTreeSet;
        // The generated card and the checked-in file must carry exactly the expected set.
        let mut generated: BTreeSet<(String, String, String, u64)> = BTreeSet::new();
        for receipt in card_exact().into_iter().filter(|receipt| receipt.system == "windows") {
            generated.insert((receipt.id.to_string(), receipt.tag, receipt.name, receipt.size));
        }
        generated
    }

    /// Windows rows of the checked-in weights file.
    fn filed_windows_weights() -> std::collections::BTreeSet<WindowsWeight> {
        use std::collections::BTreeSet;
        let filed: BTreeSet<(String, String, String, u64)> = {
            let document: serde_json::Value = serde_json::from_str(include_str!("../card-weights.json")).expect("weights file reads");
            let rows = document["exact"].as_array().unwrap_or_else(|| panic!("weights file shape"));
            rows.iter()
                .filter(|row| row["platform"].as_str() == Some("windows"))
                .map(|row| {
                    (
                        row["id"].as_str().unwrap_or_else(|| panic!("weights id")).to_string(),
                        row["tag"].as_str().unwrap_or_else(|| panic!("weights tag")).to_string(),
                        row["name"].as_str().unwrap_or_else(|| panic!("weights name")).to_string(),
                        row["size"].as_u64().unwrap_or_else(|| panic!("weights size")),
                    )
                })
                .collect()
        };
        filed
    }

    /// Every reviewed Windows MSI receipt is weighed on the card, and nothing is weighed
    /// without one: the guard reads only the arm keys of the receipt source and resolves
    /// names, sizes and admissibility through the compiled selectors, so omitting a
    /// receipted pair from the shared index and the file (like Anki 26.09.3) fails here.
    /// It also fails on invented rows, on orphan receipts, and on any receipt arm shape it
    /// does not know, while CodeNomad without any recipe keeps every interval (#324).
    #[test]
    fn every_reviewed_msi_receipt_is_weighed() {
        // Windows MSI receipts live only in `reviewed_assets`: the chained receipt tables
        // must stay msi-free.
        for chained in
            [include_str!("linux_receipts.rs"), include_str!("mac_receipts.rs"), include_str!("windows_zips.rs"), include_str!("windows_setups.rs")]
        {
            assert!(!chained.contains(".msi"), "chained receipts must stay msi-free");
        }

        let pairs = receipt_arm_keys();
        let (expected, orphans) = expected_msi_weights(&pairs);
        let generated = generated_windows_weights();
        let filed = filed_windows_weights();
        let missing: Vec<(String, String, String, u64)> = expected.difference(&generated).cloned().collect();
        assert!(missing.is_empty(), "receipted pairs missing from the card weights: {missing:?}");
        let missing_file: Vec<(String, String, String, u64)> = expected.difference(&filed).cloned().collect();
        assert!(missing_file.is_empty(), "receipted pairs missing from the checked-in weights: {missing_file:?}");
        let invented: Vec<(String, String, String, u64)> = generated.difference(&expected).cloned().collect();
        assert!(invented.is_empty(), "card weights without a receipt: {invented:?}");
        let invented_file: Vec<(String, String, String, u64)> = filed.difference(&expected).cloned().collect();
        assert!(invented_file.is_empty(), "checked-in weights without a receipt: {invented_file:?}");
        for (name, size) in &orphans {
            assert!(!generated.iter().any(|row| &row.2 == name && &row.3 == size), "orphan receipt weighed on the card: {name}");
            assert!(!filed.iter().any(|row| &row.2 == name && &row.3 == size), "orphan receipt weighed on file: {name}");
        }
        // CodeNomad has no Windows recipe, so a receipt-less release weighs nothing: the
        // card and the file keep the interval.
        assert!(crate::release::reviewed_windows_msi_repo("codenomad").is_none(), "codenomad must stay recipe-less");
        assert!(crate::release::reviewed_windows_msi_exact("codenomad", "v1.3.0").is_empty(), "a receipt-less release weighs nothing");
        assert!(generated.iter().all(|row| row.0 != "codenomad"), "codenomad must keep the interval");
        assert!(filed.iter().all(|row| row.0 != "codenomad"), "codenomad must keep the interval on file");
    }
    /// A receipted release weighs the receipted file, the one Install takes: CodeNomad v1.2.0
    /// on Linux x64 weighs the Tauri AppImage, not the Rune minimum (#324).
    #[test]
    fn card_weighs_the_receipted_codenomad() {
        let repo = crate::curated::CODENOMAD.repo;
        let tag = "v1.2.0";
        let assets: Vec<Asset> = [("CodeNomad-Rune-linux-x64-1.2.0.AppImage", 61_000_000), ("CodeNomad-Tauri-linux-x64-1.2.0.AppImage", 229_386_744)]
            .into_iter()
            .map(|(name, size)| Asset {
                name: name.into(),
                size,
                url: format!("https://github.com/{repo}/releases/download/{tag}/{name}"),
                sha256: None,
            })
            .collect();
        let release = Release { tag: tag.into(), version: crate::release::release_tag_version(repo, tag), assets, ..Release::default() };
        let (asset, kind) = card_asset(&release, "codenomad", "linux").expect("the receipted Tauri AppImage");
        assert_eq!(asset.name, "CodeNomad-Tauri-linux-x64-1.2.0.AppImage");
        assert_eq!(asset.size, 229_386_744);
        assert_eq!(kind, PackageKind::AppImage);
    }
}
