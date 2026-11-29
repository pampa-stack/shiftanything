//! Packages of other publishers (a Debian package or an AppImage) that the launcher installs on Linux
//! x86_64 only.
//!
//! The rule is the one Windows MSIs follow (`docs/install-sources.md`): a version is installed on a
//! system only with a receipt for its package there (file name, size, SHA-256), added in the change
//! that records its cycle on that system. A release without a receipt is never offered; the check
//! offers the newest one that has one. Nothing here changes the answer for another system: the
//! hooks in [`crate::platform`] look at Linux x86_64 and leave every other platform to the rules it
//! had before.

use crate::PackageKind;
use crate::release::{Asset, Release, download_prefix, is_hex64, release_tag_version};

/// What the launcher needs to know about one app's package that its release name does not say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LotRecipe {
    /// The catalog id.
    pub id: &'static str,
    /// The only repository whose releases are read for this app.
    pub repo: &'static str,
    /// [`PackageKind::Deb`] or [`PackageKind::AppImage`].
    pub kind: PackageKind,
    /// For a `.deb`, the `Package:` field: what `dpkg-query` lists once it is installed. Empty for an AppImage.
    pub package: &'static str,
    /// For a `.deb`, the program the package puts in `/usr/bin`, which the launcher starts. Empty for an AppImage.
    pub executable: &'static str,
}

impl LotRecipe {
    /// The file extension of the package this recipe installs.
    pub fn suffix(&self) -> &'static str {
        match self.kind {
            PackageKind::AppImage => ".AppImage",
            _ => ".deb",
        }
    }
}

/// Apps that completed install, launch, update and removal from their official package on Linux x86_64.
pub const RECIPES: &[LotRecipe] = &[
    LotRecipe { id: "clash-verge-rev", repo: "clash-verge-rev/clash-verge-rev", kind: PackageKind::Deb, package: "clash-verge", executable: "clash-verge" },
    LotRecipe { id: "deepchat", repo: "ThinkInAIXYZ/deepchat", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "easytier", repo: "EasyTier/EasyTier", kind: PackageKind::AppImage, package: "", executable: "" },
    LotRecipe { id: "codenomad", repo: "NeuralNomadsAI/CodeNomad", kind: PackageKind::AppImage, package: "", executable: "" },
    // LOT-APPS-END
];

/// The recipe of the first of `stems` that has one.
pub fn recipe(stems: &[&str]) -> Option<&'static LotRecipe> {
    RECIPES.iter().find(|recipe| stems.contains(&recipe.id))
}

/// The recipe of an app, only when its repository is the reviewed one.
pub fn recipe_of(id: &str, repo: &str) -> Option<&'static LotRecipe> {
    RECIPES.iter().find(|recipe| recipe.id == id && recipe.repo == repo)
}

/// The program the launcher starts for an app installed from a Debian package: the recipe's, else `id`.
pub fn executable(id: &str) -> &str {
    RECIPES.iter().find(|recipe| recipe.id == id && !recipe.executable.is_empty()).map_or(id, |recipe| recipe.executable)
}

/// `(app id, tag, file name, bytes, SHA-256)` of every package that has completed its cycle. The hash is
/// that of the file the launcher downloaded, measured with `sha256sum` on a separate download too.
const RECEIPTS: &[(&str, &str, &str, u64, &str)] = &[
    (
        "clash-verge-rev",
        "v2.5.9",
        "Clash.Verge_2.5.9_amd64.deb",
        103_358_910,
        "f1466d934ead64d46b64351e6789f1823b24a794f834965a2c3a97bfdc667261",
    ),
    (
        "clash-verge-rev",
        "v2.5.10",
        "Clash.Verge_2.5.10_amd64.deb",
        103_408_266,
        "add8564811ba4d2305da443288d23a26c5ed19674b676a0bb58b99ec4f7d13cf",
    ),
    (
        "deepchat",
        "v1.1.3",
        "DeepChat-1.1.3-linux-x86_64.AppImage",
        408_276_328,
        "67b9065aecd8c9d4f88fc85dd2f78f47c8d67f1c86c52077cd0280b476ef9d86",
    ),
    (
        "deepchat",
        "v1.1.4",
        "DeepChat-1.1.4-linux-x86_64.AppImage",
        401_749_554,
        "d09d9818d3f4bd4a7e347555a4223dc9b912e210b7fa27be1dfcb12e338e5721",
    ),
    (
        "easytier",
        "v2.4.5",
        "easytier-gui_2.4.5_amd64.AppImage",
        95_020_224,
        "5449234fd4f834f50def843e26eaccb7abad4c7381857f5d34d731cbe30e9daf",
    ),
    (
        "easytier",
        "v2.6.4",
        "easytier-gui_2.6.4_amd64.AppImage",
        97_793_216,
        "d49b0fd888913e0f6796ef0d046e78ab499b2833e7274e08db0cf4a5189316d9",
    ),
    (
        "codenomad",
        "v1.1.0",
        "CodeNomad-Tauri-linux-x64-1.1.0.AppImage",
        186_120_696,
        "cc5d82dbd45b4987857db043e276bd986ae040d78d85750f618f8b4b58943ca3",
    ),
    (
        "codenomad",
        "v1.2.0",
        "CodeNomad-Tauri-linux-x64-1.2.0.AppImage",
        229_386_744,
        "385a06be4035eceffc37a5584c3ec118a88702d11f63a8a27de9663f21572d08",
    ),
    // LOT-RECEIPTS-END
];

/// The receipts of `repo`'s release `tag`, as the assets they describe.
pub fn receipts<'a>(repo: &'a str, tag: &'a str) -> impl Iterator<Item = Asset> + 'a {
    RECEIPTS.iter().filter_map(move |&(id, receipt_tag, name, size, sha256)| {
        let recipe = recipe_of(id, repo)?;
        (receipt_tag == tag).then(|| Asset {
            name: name.into(),
            size,
            url: format!("{}{tag}/{name}", download_prefix(recipe.repo)),
            sha256: Some(sha256.into()),
        })
    })
}

/// Gives each asset of `repo`'s release `tag` that has a receipt the receipt's SHA-256, whatever GitHub said.
pub fn add_digests(repo: &str, tag: &str, assets: &mut [Asset]) {
    for asset in assets {
        if let Some(receipt) = receipts(repo, tag).find(|receipt| receipt.name == asset.name) {
            asset.sha256 = receipt.sha256;
        }
    }
}

/// Whether `asset` is the reviewed package of `recipe` in `release`: a stable release of the recipe's own
/// repository whose tag says its version, and a file whose name, URL, size and SHA-256 are the receipt's.
pub fn asset_matches(recipe: &LotRecipe, release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.as_ref().is_some_and(|version| version.pre.is_empty() && version.build.is_empty())
        && release_tag_version(recipe.repo, &release.tag) == release.version
        && asset.name.ends_with(recipe.suffix())
        && asset.size > 0
        && asset.sha256.as_deref().is_some_and(is_hex64)
        && receipts(recipe.repo, &release.tag).any(|receipt| &receipt == asset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_receipt_is_well_formed_and_belongs_to_a_recipe() {
        assert!(!RECEIPTS.is_empty());
        for &(id, tag, name, size, sha256) in RECEIPTS {
            let recipe = RECIPES.iter().find(|recipe| recipe.id == id).unwrap_or_else(|| panic!("{id} has no recipe"));
            assert!(name.ends_with(recipe.suffix()) && !name.contains('/'), "{name}");
            assert!(size > 0 && is_hex64(sha256) && sha256 == sha256.to_ascii_lowercase(), "{name}");
            assert!(release_tag_version(recipe.repo, tag).is_some(), "{tag}");
            assert_eq!(receipts(recipe.repo, tag).filter(|asset| asset.name == name).count(), 1, "{name} listed twice for {tag}");
        }
        for recipe in RECIPES {
            assert!(RECEIPTS.iter().filter(|receipt| receipt.0 == recipe.id).count() >= 2, "{} needs two receipts for its cycle", recipe.id);
        }
    }

    /// Each app offers, on Linux x86_64 only, the `.deb` whose name, size and SHA-256 are in its receipt,
    /// from a stable release of its own repository; nothing else, and no other system's answer moves.
    #[test]
    fn linux_x64_offers_only_the_package_with_a_receipt() {
        use crate::platform::{pick_asset, recipe_platform_verified};
        use crate::release::parse_github_release;
        use crate::{Arch, Os, Platform};

        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        for recipe in RECIPES {
            assert!(recipe_platform_verified(&[recipe.id], linux));
            let tags: Vec<&str> = RECEIPTS.iter().filter(|receipt| receipt.0 == recipe.id).map(|receipt| receipt.1).collect();
            let pick = |release: &Release, platform: Platform, kinds: &[PackageKind]| {
                pick_asset(release, &[recipe.id], platform, kinds).map(|(asset, kind)| (asset.clone(), kind))
            };
            for tag in &tags {
                let expected = receipts(recipe.repo, tag).next().unwrap();
                let api = |name: &str, size: u64, prerelease: bool| {
                    serde_json::json!({"tag_name": tag, "prerelease": prerelease, "assets": [{
                        "name": name, "size": size, "browser_download_url": format!("{}{tag}/{name}", download_prefix(recipe.repo)),
                    }]})
                    .to_string()
                };
                let release = parse_github_release(&api(&expected.name, expected.size, false), recipe.repo).unwrap();
                assert_eq!(pick(&release, linux, &[recipe.kind]), Some((expected.clone(), recipe.kind)), "{tag}");
                // Only when the system can install a Debian package.
                let wrong = if recipe.kind == PackageKind::Deb { PackageKind::AppImage } else { PackageKind::Deb };
                assert_eq!(pick(&release, linux, &[wrong, PackageKind::TarGz]), None, "{tag}");
                // The same file for another system, or another processor, is never offered by this recipe.
                for other in [
                    Platform { arch: Arch::Arm64, ..linux },
                    Platform { os: Os::Windows, arch: Arch::X64 },
                    Platform { os: Os::MacOs, arch: Arch::Arm64 },
                ] {
                    assert_eq!(pick(&release, other, &[recipe.kind]), None, "{tag} on {other:?}");
                }
                // A file of another size, another hash or another name is not the reviewed one.
                let other_size = parse_github_release(&api(&expected.name, expected.size + 1, false), recipe.repo).unwrap();
                assert_eq!(pick(&other_size, linux, &[recipe.kind]), None, "{tag}");
                let mut other_hash = release.clone();
                other_hash.assets[0].sha256 = Some("a".repeat(64));
                assert_eq!(pick(&other_hash, linux, &[recipe.kind]), None, "{tag}");
                let mut other_name = release.clone();
                other_name.assets[0].name = format!("x-{}", expected.name);
                assert_eq!(pick(&other_name, linux, &[recipe.kind]), None, "{tag}");
                let mut other_url = release.clone();
                other_url.assets[0].url = other_url.assets[0].url.replace(recipe.repo, "elsewhere/repository");
                assert_eq!(pick(&other_url, linux, &[recipe.kind]), None, "{tag}");
                // A pre-release is never offered, receipt or not.
                let mut prerelease = release.clone();
                prerelease.prerelease = true;
                assert_eq!(pick(&prerelease, linux, &[recipe.kind]), None, "{tag}");
            }
            // A release nobody has run through the cycle has no receipt, so it is not offered.
            let next = parse_github_release(
                &serde_json::json!({"tag_name": "v999.0.0", "assets": [{
                    "name": format!("next{}", recipe.suffix()), "size": 10, "browser_download_url": format!("{}v999.0.0/next{}", download_prefix(recipe.repo), recipe.suffix()),
                    "digest": format!("sha256:{}", "b".repeat(64)),
                }]})
                .to_string(),
                recipe.repo,
            )
            .unwrap();
            assert_eq!(pick(&next, linux, &[recipe.kind]), None);
        }
    }

    /// The Debian package name is what detection looks for, and the program is what opening starts.
    #[test]
    fn the_package_and_program_come_from_the_recipe() {
        for recipe in RECIPES {
            assert_eq!(recipe_of(recipe.id, recipe.repo), Some(recipe));
            assert_eq!(recipe_of(recipe.id, "elsewhere/repository"), None);
            assert_eq!(executable(recipe.id), recipe.executable);
        }
        assert_eq!(executable("photocraft"), "photocraft");
    }
}
