//! Recipes written for the beta 0.21 lot (`docs/verification/pro-371-beta-021-lot`).
//!
//! Nothing in the Flathub table below reaches the installer: release selection,
//! [`crate::flathub::supported`] and the verified Linux AppImage list do not read it. An entry
//! moves into the live tables in the same commit that adds its lifecycle proof (install, open,
//! update, reopen, remove, synthetic data kept) to `verified-platforms.json`, and not before.
//!
//! Umi-OCR is live on Linux x64 since its cycle (issue #11, `docs/verification/umi-ocr-linux-11`):
//! release selection reads [`umi_ocr_asset`], the download reads [`reviewed_archive_digest`] and
//! the installer reads [`archive_layout`]. Its receipts and layout stay in this file so that moving
//! them is a change of its own.
//!
//! Termix is already live: its Linux AppImage is checked by the generic gate in
//! [`crate::release::qualified_linux_appimage_asset`], so a new stable release with the same file
//! is offered without a new receipt. [`TERMIX_APPIMAGES`] only records the two files the
//! lifecycle proof ran on.
use crate::release::{Asset, Release, download_prefix, is_hex64, release_tag_version};

/// A Flathub package that is catalogued but has no lifecycle proof yet.
pub struct FlatpakCandidate {
    /// Catalog id in `curated.json`.
    pub id: &'static str,
    /// Flathub application id.
    pub flatpak: &'static str,
    /// The catalog's repository URL for the app; the identity the recipe is bound to.
    pub upstream: &'static str,
}

/// Flathub recipes still waiting for their cycle on Ubuntu 24.04 x64.
pub const FLATPAK: [FlatpakCandidate; 1] =
    [FlatpakCandidate { id: "openutau", flatpak: "com.openutau.OpenUtau", upstream: "https://github.com/openutau/OpenUtau" }];

/// The Flathub id for a candidate whose catalog identity matches, `None` otherwise.
pub fn flatpak_candidate(id: &str, repo_url: &str) -> Option<&'static str> {
    FLATPAK.iter().find(|candidate| candidate.id == id && candidate.upstream == repo_url).map(|candidate| candidate.flatpak)
}

/// One reviewed upstream file: exact release, name, size and SHA-256.
pub struct Receipt {
    pub tag: &'static str,
    pub name: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// Umi-OCR 2.1.4 and 2.1.5 for Linux x64. GitHub reports no digest for these files, so the
/// hashes are the ones computed from the downloaded bytes on 28 November 2026.
pub const UMI_OCR_ARCHIVES: [Receipt; 2] = [
    Receipt {
        tag: "v2.1.4",
        name: "Umi-OCR_Linux_Paddle_2.1.4.tar.xz",
        size: 277_414_412,
        sha256: "0dae3a93eb4fc8da23097944f403d143430ec27a91ce3fa563ac5d363b69246e",
    },
    Receipt {
        tag: "v2.1.5",
        name: "Umi-OCR_Linux_Paddle_2.1.5.tar.xz",
        size: 277_369_884,
        sha256: "7ff32e5dc818d67171820545100433c86e7e71155f9bad0851fad2ced9588f9b",
    },
];

/// The Termix 26.11.2 and 26.11.3 AppImages for Linux x64 the lifecycle proof ran on, with the
/// digests GitHub reports. Records of that proof: no gate reads them.
pub const TERMIX_APPIMAGES: [Receipt; 2] = [
    Receipt {
        tag: "v26.11.2",
        name: "termix_linux_x64_appimage.AppImage",
        size: 263_185_084,
        sha256: "a002a84337140c2a6558c5a6f7d5167b9a9f31405dbf566a56cd0697d940996a",
    },
    Receipt {
        tag: "v26.11.3",
        name: "termix_linux_x64_appimage.AppImage",
        size: 269_939_874,
        sha256: "0d8066fe07cbc64f4682bfd037329aaa0bbdfc076461f982502855528a1df926",
    },
];

/// A folder of the app where the user adds their own entries next to the ones the archive ships.
pub struct UserFolder {
    /// Path of the folder, relative to the app folder; never contains `..`.
    pub path: &'static str,
    /// Names of the entries directly inside it that the archive ships. Every other entry is the
    /// user's. Names are added when a release with a new receipt ships another one, and never
    /// removed: an install made from an older release still holds the old name.
    pub shipped: &'static [&'static str],
}

/// How a self-contained app folder in a `.tar.xz` is run and what of it belongs to the user.
pub struct ArchiveLayout {
    /// Script or binary at the top of the unpacked folder that starts the app.
    pub entry: &'static str,
    /// Files inside the folder that hold the user's settings: carried into an update and left
    /// behind by a removal. Paths are relative to the folder and never contain `..`.
    pub keep: &'static [&'static str],
    /// Folders whose entries the user added: carried and left behind the same way.
    pub user_folders: &'static [UserFolder],
    /// Shared libraries the app loads from the system rather than from its folder.
    pub libraries: &'static [SystemLibrary],
    /// The entry doesn't quote its own path, so it only starts from a folder whose path has no
    /// space, tab or glob character.
    pub plain_path_only: bool,
}

/// A shared library an app folder needs from the system, and the Debian/Ubuntu package with it.
pub struct SystemLibrary {
    /// File name the dynamic loader looks for.
    pub file: &'static str,
    /// Debian and Ubuntu package that installs it.
    pub debian_package: &'static str,
}

impl ArchiveLayout {
    /// Whether `relative` is a path the layout leaves to the user: a kept file, or an entry of a
    /// user folder that the archive doesn't ship. Anything inside such an entry is the user's too.
    pub fn is_user_path(&self, relative: &std::path::Path) -> bool {
        self.keep.iter().any(|kept| relative == std::path::Path::new(kept))
            || self.user_folders.iter().any(|folder| {
                relative
                    .strip_prefix(folder.path)
                    .ok()
                    .and_then(|inside| inside.components().next())
                    .is_some_and(|first| !folder.shipped.iter().any(|name| std::ffi::OsStr::new(name) == first.as_os_str()))
            })
    }
}

/// What Umi-OCR's own documentation (v2.1.5, commit 83173ef) leaves to the user, 29 November 2026:
/// `.settings` (docs/README_CLI.md), `.pre_settings` (language, port and OpenGL type;
/// `utils/pre_configs.py`), `themes.json` (the theme file, outside the program; `utils/theme_connector.py`)
/// and the plugins added to `UmiOCR-data/plugins` (README of Umi-OCR_plugins). `logs/` is diagnostics,
/// not user data. The OCR engine the archive ships (v2.1.4 and v2.1.5 alike) is replaced by an update.
pub const UMI_OCR_LAYOUT: ArchiveLayout = ArchiveLayout {
    entry: "umi-ocr.sh",
    keep: &["UmiOCR-data/.settings", "UmiOCR-data/.pre_settings", "UmiOCR-data/themes.json"],
    user_folders: &[UserFolder { path: "UmiOCR-data/plugins", shipped: &["linux_x64_PaddleOCR-json_v141"] }],
    libraries: &UMI_OCR_LIBRARIES,
    // `umi-ocr.sh` runs `cd $(dirname ${BASH_SOURCE[0]})` without quotes (v2.1.4 and v2.1.5).
    plain_path_only: true,
};

/// The layout of a reviewed archive recipe, by catalog id.
pub fn archive_layout(id: &str) -> Option<&'static ArchiveLayout> {
    if id == crate::curated::UMI_OCR.id { Some(&UMI_OCR_LAYOUT) } else { crate::archivi_linux::layout(id) }
}

/// The libraries the bundled Qt xcb plugin needs and a stock Ubuntu 24.04 lacks, with their
/// packages. Found with `ldd` on `libqxcb.so` (see the preflight in the lot's `umi-ocr` folder).
pub const UMI_OCR_LIBRARIES: [SystemLibrary; 7] = [
    SystemLibrary { file: "libxcb-icccm.so.4", debian_package: "libxcb-icccm4" },
    SystemLibrary { file: "libxcb-image.so.0", debian_package: "libxcb-image0" },
    SystemLibrary { file: "libxcb-keysyms.so.1", debian_package: "libxcb-keysyms1" },
    SystemLibrary { file: "libxcb-render-util.so.0", debian_package: "libxcb-render-util0" },
    SystemLibrary { file: "libxcb-xinerama.so.0", debian_package: "libxcb-xinerama0" },
    SystemLibrary { file: "libxcb-xkb.so.1", debian_package: "libxcb-xkb1" },
    SystemLibrary { file: "libxkbcommon-x11.so.0", debian_package: "libxkbcommon-x11-0" },
];

fn reviewed(app: &crate::CraftApp, receipts: &'static [Receipt], release: &Release, asset: &Asset) -> bool {
    let Some(version) = release.version.as_ref() else {
        return false;
    };
    let Some(receipt) = receipts.iter().find(|receipt| receipt.tag == release.tag) else {
        return false;
    };
    !release.prerelease
        && version.pre.is_empty()
        && version.build.is_empty()
        && release_tag_version(app.repo, &release.tag).as_ref() == Some(version)
        && asset.name == receipt.name
        && asset.url == format!("{}{}/{}", download_prefix(app.repo), release.tag, receipt.name)
        && asset.size == receipt.size
        && is_hex64(receipt.sha256)
        && asset.sha256.as_deref() == Some(receipt.sha256)
}

/// The SHA-256 of a reviewed archive, for the exact repository, tag and file name of its receipt.
/// GitHub publishes no digest for these files, so the download is checked against this one.
pub fn reviewed_archive_digest(repo: &str, tag: &str, name: &str) -> Option<&'static str> {
    if repo != crate::curated::UMI_OCR.repo {
        return None;
    }
    UMI_OCR_ARCHIVES.iter().find(|receipt| receipt.tag == tag && receipt.name == name).map(|receipt| receipt.sha256)
}

/// Whether `asset` is the reviewed Umi-OCR Linux archive of `release`.
pub fn umi_ocr_asset(release: &Release, asset: &Asset) -> bool {
    reviewed(&crate::curated::UMI_OCR, &UMI_OCR_ARCHIVES, release, asset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Os, Platform};

    fn release(app: &crate::CraftApp, receipt: &Receipt) -> (Release, Asset) {
        let asset = Asset {
            name: receipt.name.into(),
            size: receipt.size,
            url: format!("{}{}/{}", download_prefix(app.repo), receipt.tag, receipt.name),
            sha256: Some(receipt.sha256.into()),
        };
        let release = Release {
            tag: receipt.tag.into(),
            version: release_tag_version(app.repo, receipt.tag),
            assets: vec![asset.clone()],
            ..Release::default()
        };
        (release, asset)
    }

    fn catalog(id: &str) -> &'static crate::curated::App {
        crate::curated::apps().iter().find(|app| app.id == id).unwrap_or_else(|| panic!("{id} is not in the catalog"))
    }

    #[test]
    fn every_candidate_is_a_catalogued_app_with_a_matching_identity() {
        for candidate in &FLATPAK {
            let app = catalog(candidate.id);
            assert_eq!(app.repo, candidate.upstream, "{}", candidate.id);
            assert_eq!(flatpak_candidate(candidate.id, &app.repo), Some(candidate.flatpak));
            assert_eq!(flatpak_candidate(candidate.id, "https://github.com/someone-else/fork"), None);
            assert!(app.stars.as_ref().is_some_and(|stars| stars.count > 1_000), "{} needs more than 1000 stars", candidate.id);
        }
        for id in [crate::curated::UMI_OCR.id, crate::curated::TERMIX.id] {
            assert!(catalog(id).stars.as_ref().is_some_and(|stars| stars.count > 1_000), "{id}");
        }
        let ids: std::collections::BTreeSet<_> = FLATPAK.iter().map(|candidate| candidate.id).collect();
        let flatpaks: std::collections::BTreeSet<_> = FLATPAK.iter().map(|candidate| candidate.flatpak).collect();
        assert_eq!((ids.len(), flatpaks.len()), (FLATPAK.len(), FLATPAK.len()));
    }

    #[test]
    fn candidates_stay_out_of_every_live_table() {
        let linux = Platform { os: Os::Linux, arch: crate::Arch::X64 };
        for candidate in &FLATPAK {
            assert!(!crate::flathub::supported(candidate.id, linux), "{} is live", candidate.id);
            assert!(!crate::flathub::RECIPES.iter().any(|(id, flatpak)| *id == candidate.id || *flatpak == candidate.flatpak));
        }
    }

    #[test]
    fn the_manifest_gains_nothing_before_the_lifecycle_proof() {
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../../../apps/shiftanything-tauri-proof/verified-platforms.json")).unwrap();
        let linux: Vec<&str> = manifest["linux"]["x64"].as_array().unwrap().iter().filter_map(|id| id.as_str()).collect();
        let waiting: Vec<&str> = FLATPAK.iter().map(|candidate| candidate.id).collect();
        for id in waiting {
            assert!(!linux.contains(&id), "{id} is in the Linux manifest: move it out of pending.rs in the same commit as its proof");
        }
    }

    #[test]
    fn receipts_are_exact_and_belong_to_two_distinct_stable_releases() {
        for receipts in [&UMI_OCR_ARCHIVES, &TERMIX_APPIMAGES] {
            assert_ne!(receipts[0].tag, receipts[1].tag);
            assert_ne!(receipts[0].sha256, receipts[1].sha256);
            for receipt in receipts {
                assert!(is_hex64(receipt.sha256) && receipt.sha256 == receipt.sha256.to_ascii_lowercase());
                assert!(receipt.size > 100_000_000, "{}", receipt.name);
            }
        }
        // Stable: the tag reads as a plain version, with no pre-release or build part.
        for (app, receipts) in [(&crate::curated::UMI_OCR, &UMI_OCR_ARCHIVES), (&crate::curated::TERMIX, &TERMIX_APPIMAGES)] {
            for receipt in receipts {
                let version = release_tag_version(app.repo, receipt.tag).unwrap_or_else(|| panic!("{} is not a version tag", receipt.tag));
                assert!(version.pre.is_empty() && version.build.is_empty(), "{} is not a stable release", receipt.tag);
            }
        }
    }

    #[test]
    fn only_the_exact_reviewed_umi_ocr_files_pass_the_asset_gate() {
        for (app, receipts, gate) in [(&crate::curated::UMI_OCR, &UMI_OCR_ARCHIVES, umi_ocr_asset as fn(&Release, &Asset) -> bool)] {
            for receipt in receipts {
                let (release, asset) = release(app, receipt);
                assert!(gate(&release, &asset), "{} should pass", receipt.name);
                let tampered = [
                    Asset { size: asset.size + 1, ..asset.clone() },
                    Asset { sha256: Some("0".repeat(64)), ..asset.clone() },
                    Asset { sha256: None, ..asset.clone() },
                    Asset { name: format!("other-{}", asset.name), ..asset.clone() },
                    Asset { url: asset.url.replace(app.repo, "someone-else/fork"), ..asset.clone() },
                ];
                for bad in tampered {
                    assert!(!gate(&release, &bad), "{bad:?} must fail");
                }
                assert!(!gate(&Release { prerelease: true, ..release.clone() }, &asset));
                assert!(!gate(&Release { tag: format!("{}-rc1", release.tag), ..release.clone() }, &asset));
            }
            // A release whose file is correct but whose tag has no receipt is refused.
            let (mut unknown, asset) = release(app, &receipts[1]);
            unknown.tag = "v0.0.1".into();
            unknown.version = release_tag_version(app.repo, "v0.0.1");
            assert!(!gate(&unknown, &asset));
        }
    }

    /// GitHub's own answer for a release, which carries no digest for these archives.
    fn github_release(app: &crate::CraftApp, receipt: &Receipt, size: u64) -> Release {
        let asset = |name: &str, size: u64| serde_json::json!({"name": name, "size": size, "browser_download_url": format!("{}{}/{name}", download_prefix(app.repo), receipt.tag)});
        let json = serde_json::json!({
            "tag_name": receipt.tag,
            "assets": [asset(receipt.name, size), asset(&format!("Umi-OCR_Paddle_{}.7z.exe", receipt.tag), 1_000_000)],
        });
        crate::release::parse_github_release(&json.to_string(), app.repo).unwrap()
    }

    #[test]
    fn umi_ocr_installs_its_reviewed_archive_on_linux_x64_and_nowhere_else() {
        use crate::platform::pick_asset;
        use crate::{Arch, PackageKind};
        let app = &crate::curated::UMI_OCR;
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let linux_kinds = [PackageKind::AppImage, PackageKind::TarGz, PackageKind::TarXz];
        for receipt in &UMI_OCR_ARCHIVES {
            let release = github_release(app, receipt, receipt.size);
            // The digest comes from the receipt, so the download can be checked.
            let picked = pick_asset(&release, &[app.id], linux, &linux_kinds).map(|(asset, kind)| (asset.name.clone(), asset.sha256.clone(), kind));
            assert_eq!(picked, Some((receipt.name.to_string(), Some(receipt.sha256.to_string()), PackageKind::TarXz)), "{}", receipt.tag);
            assert!(pick_asset(&release, &[app.id], linux, &[PackageKind::AppImage, PackageKind::TarGz]).is_none());
            // A file of another size is not the reviewed one.
            assert!(pick_asset(&github_release(app, receipt, receipt.size - 1), &[app.id], linux, &linux_kinds).is_none());
            for platform in [
                Platform { os: Os::Linux, arch: Arch::Arm64 },
                Platform { os: Os::Windows, arch: Arch::X64 },
                Platform { os: Os::MacOs, arch: Arch::Arm64 },
            ] {
                let mut kinds = platform.download_kinds().to_vec();
                kinds.push(PackageKind::TarXz);
                assert!(pick_asset(&release, &[app.id], platform, &kinds).is_none(), "{platform:?}");
            }
        }
        // Another repository's file of the same name gets no digest from the receipts.
        assert_eq!(reviewed_archive_digest("someone-else/Umi-OCR", UMI_OCR_ARCHIVES[0].tag, UMI_OCR_ARCHIVES[0].name), None);
        // A release saved without the digest gets it back, and only for the receipt's own file.
        let mut saved = github_release(app, &UMI_OCR_ARCHIVES[0], UMI_OCR_ARCHIVES[0].size);
        for asset in &mut saved.assets {
            asset.sha256 = None;
        }
        crate::release::add_reviewed_digests(app.repo, &saved.tag, &mut saved.assets);
        let digests: Vec<Option<&str>> = saved.assets.iter().map(|asset| asset.sha256.as_deref()).collect();
        assert_eq!(digests, [Some(UMI_OCR_ARCHIVES[0].sha256), None]);
        assert!(pick_asset(&saved, &[app.id], linux, &linux_kinds).is_some());
    }

    #[test]
    fn the_termix_proof_files_pass_the_live_gate() {
        let termix = &crate::curated::TERMIX;
        for receipt in &TERMIX_APPIMAGES {
            let (release, asset) = release(termix, receipt);
            assert!(crate::release::qualified_linux_appimage_asset(termix, &release, &asset), "{}", receipt.tag);
        }
    }

    #[test]
    fn the_archive_layout_is_bound_to_umi_ocr_and_its_user_files_stay_inside_the_folder() {
        assert!(archive_layout("umi-ocr").is_some());
        assert!(archive_layout("termix").is_none());
        let layout = &UMI_OCR_LAYOUT;
        assert!(!layout.entry.contains('/'));
        assert!(!layout.keep.is_empty());
        let plain = |path: &std::path::Path| path.is_relative() && path.components().all(|part| matches!(part, std::path::Component::Normal(_)));
        for path in layout.keep {
            let path = std::path::Path::new(path);
            assert!(plain(path), "{path:?}");
        }
        assert!(!layout.user_folders.is_empty());
        for folder in layout.user_folders {
            assert!(plain(std::path::Path::new(folder.path)), "{}", folder.path);
            assert!(!folder.shipped.is_empty(), "{} names what the archive ships there", folder.path);
            for name in folder.shipped {
                let name = std::path::Path::new(name);
                assert!(plain(name) && name.components().count() == 1, "{name:?} is one name");
            }
        }
    }

    #[test]
    fn the_user_paths_of_umi_ocr_are_the_documented_data_and_not_what_the_archive_ships() {
        use std::path::Path;
        let layout = &UMI_OCR_LAYOUT;
        for mine in [
            "UmiOCR-data/.settings",
            "UmiOCR-data/.pre_settings",
            "UmiOCR-data/themes.json",
            "UmiOCR-data/plugins/my_engine",
            "UmiOCR-data/plugins/my_engine/models/model.bin",
        ] {
            assert!(layout.is_user_path(Path::new(mine)), "{mine} is the user's");
        }
        for theirs in [
            "umi-ocr.sh",
            "UmiOCR-data/plugins",
            "UmiOCR-data/plugins/linux_x64_PaddleOCR-json_v141",
            "UmiOCR-data/plugins/linux_x64_PaddleOCR-json_v141/models/ch_PP-OCRv3_det_infer",
            "UmiOCR-data/logs/log_2026-11-29.jsonl.txt",
            "UmiOCR-data/py_src/run.py",
        ] {
            assert!(!layout.is_user_path(Path::new(theirs)), "{theirs} is the program's");
        }
    }
}
