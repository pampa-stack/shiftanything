//! Receipts of the AppImages whose cycle on Linux x64 has passed (#123).
//!
//! The rule is in `docs/install-sources.md`: a version is installed on a system only with a
//! receipt for its package there (file name, size, SHA-256), added in the same change that records
//! its cycle on that system (install the previous verified version, open, update to the new one,
//! open, remove). The logs are in `docs/verification/ricevute-altre-app-123/linux/<app>/`. The
//! receipt covers the AppImage, the package the cycle ran on: an AppImage newer than the last
//! receipt is not installed, and the check offers the newest release whose AppImage has one and says
//! which newer release has none yet (#105). The `.deb`, `.rpm`, Arch, Flatpak and tarball of the same
//! releases still go by the generic rule: no cycle has recorded them.
//!
//! The AppImage is still checked against the publisher's digest or the release's
//! `SHA256SUMS.txt` when it is downloaded: the receipt adds to that check and does not replace it.

use crate::release::{Asset, Release, download_prefix, release_tag_version};

/// One reviewed AppImage: exact repository, release tag, file name, size and SHA-256.
pub struct LinuxReceipt {
    pub repo: &'static str,
    pub tag: &'static str,
    pub name: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// The apps that on Linux x64 install only a release with a receipt: catalog id and repository.
pub const APPS: &[(&str, &str)] = &[
    ("anicraft", "storytold/anicraft"),
    ("cadcraft", "storytold/cadcraft"),
    ("craft-anything", "storytold/craft-anything"),
    ("deckcraft", "storytold/deckcraft"),
    ("designcraft", "storytold/designcraft"),
    ("effectcraft", "storytold/effectcraft"),
    ("figcraft", "storytold/figcraft"),
    ("filmcraft", "storytold/filmcraft"),
    ("gridcraft", "storytold/gridcraft"),
    ("lightcraft", "storytold/lightcraft"),
    ("mailcraft", "UCSLabs/mailcraft"),
    ("pdfcraft", "storytold/pdfcraft"),
    ("photocraft", "storytold/photocraft"),
    ("solidcraft", "tangency-labs/solidcraft"),
    ("soundcraft", "storytold/soundcraft"),
    ("texturecraft", "storytold/texturecraft"),
    ("vectorcraft", "storytold/vectorcraft"),
    ("wordcraft", "storytold/wordcraft"),
];

/// Apps that are verified on Linux x64, would be accepted without a receipt by the generic
/// `<app>-<version>-linux-x86_64.AppImage` rule, and stay out of [`APPS`]: id and the reason.
/// A test fails when an app that takes a never-reviewed release is in neither list, or when an
/// entry here is not such an app any more.
pub const EXEMPT: &[(&str, &str)] = &[(
    "materialcraft",
    "Its cycle passed (docs/verification/ricevute-altre-app-123/linux/materialcraft) but it is not on the verified Linux list yet. The tests that only need an app with no receipts use the example app (catalog::EXAMPLE_APP); the few that go through the catalog's own list (discovery, `Command::Configure`) still name this one, and move with its receipts (#172).",
)];

/// The reviewed AppImages, newest release first for each app. Each pair is the two releases of an
/// app's cycle: the one it started from and the one it updated to.
pub const RECEIPTS: &[LinuxReceipt] = &[
    LinuxReceipt {
        repo: "storytold/anicraft",
        tag: "v0.3.0",
        name: "anicraft-0.3.0-linux-x86_64.AppImage",
        size: 33_978_872,
        sha256: "2f6ed01e0e4ffa17c5d771227836113e0323a806ee0a7d8be3530a000322c911",
    },
    LinuxReceipt {
        repo: "storytold/anicraft",
        tag: "v0.2.1",
        name: "anicraft-0.2.1-linux-x86_64.AppImage",
        size: 19_024_376,
        sha256: "352456384d1e82f373d836dcbcd9f1473b1603c5c9c7b185d763218470091b31",
    },
    LinuxReceipt {
        repo: "storytold/cadcraft",
        tag: "v0.21.0",
        name: "cadcraft-0.21.0-linux-x86_64.AppImage",
        size: 85_723_640,
        sha256: "ff4123478f18e5a7e9d0678c1dd9131ede72868f2bfd4201e09b89be9c5c75ee",
    },
    LinuxReceipt {
        repo: "storytold/cadcraft",
        tag: "v0.20.1",
        name: "cadcraft-0.20.1-linux-x86_64.AppImage",
        size: 71_125_496,
        sha256: "e7a5d244500fe45ccabfa85c632c25ecda1fb03799c318d9ad541f65b150e78f",
    },
    LinuxReceipt {
        repo: "storytold/craft-anything",
        tag: "v0.6.1",
        name: "craft-anything-0.6.1-linux-x86_64.AppImage",
        size: 66_660_856,
        sha256: "7eadde1d74ab42cc838862fe3f831e3cf3c9fa6ba5e2bf04e2824bbc47146134",
    },
    LinuxReceipt {
        repo: "storytold/craft-anything",
        tag: "v0.6.0",
        name: "craft-anything-0.6.0-linux-x86_64.AppImage",
        size: 65_829_368,
        sha256: "9acc2befae0381dee9dcebd255bcdc7592b169f4ef4779c2e2d423f17cf6bf39",
    },
    LinuxReceipt {
        repo: "storytold/deckcraft",
        tag: "v0.20.0",
        name: "deckcraft-0.20.0-linux-x86_64.AppImage",
        size: 104_925_688,
        sha256: "55343fb3b2dcb1ffca35623b0f8321cdee59639edfad2c66a30bfba960058ed0",
    },
    LinuxReceipt {
        repo: "storytold/deckcraft",
        tag: "v0.19.1",
        name: "deckcraft-0.19.1-linux-x86_64.AppImage",
        size: 100_628_984,
        sha256: "8295d0fb795bbd0c7ab8ae97cdf0993e1e6cf14d90aac35aab78b816dcdaa2fe",
    },
    LinuxReceipt {
        repo: "storytold/designcraft",
        tag: "v0.22.0",
        name: "designcraft-0.22.0-linux-x86_64.AppImage",
        size: 130_800_120,
        sha256: "f848d467e462c408dcab166d70f4c1b4a847cc0d2975e593441f03d752a7efa4",
    },
    LinuxReceipt {
        repo: "storytold/designcraft",
        tag: "v0.21.1",
        name: "designcraft-0.21.1-linux-x86_64.AppImage",
        size: 130_423_288,
        sha256: "bb08f639ca036da0d271aca1f1f4c9bd711415c4f7e085bc1bf42d7b1f6e0c03",
    },
    LinuxReceipt {
        repo: "storytold/effectcraft",
        tag: "v0.26.0",
        name: "effectcraft-0.26.0-linux-x86_64.AppImage",
        size: 93_252_088,
        sha256: "34bb3aa28e07ad910651337b56488d8f231e5e8fc643da6678279e6607b25e8b",
    },
    LinuxReceipt {
        repo: "storytold/effectcraft",
        tag: "v0.25.1",
        name: "effectcraft-0.25.1-linux-x86_64.AppImage",
        size: 82_725_368,
        sha256: "7da14f5ca82027e2cb709dc91806c70ce41ff432adf27d2d0a37889d21b7a1ba",
    },
    LinuxReceipt {
        repo: "storytold/figcraft",
        tag: "v0.18.1",
        name: "figcraft-0.18.1-linux-x86_64.AppImage",
        size: 95_914_488,
        sha256: "9586942dd631b96b4c5522988e9e80213907b8022ffafbca624a3fc11ae7a9e9",
    },
    LinuxReceipt {
        repo: "storytold/figcraft",
        tag: "v0.18.0",
        name: "figcraft-0.18.0-linux-x86_64.AppImage",
        size: 95_820_280,
        sha256: "0b7ae3c415598a5762c57f5fed01b7737f487d9bcf53995968a5b65a254df22d",
    },
    LinuxReceipt {
        repo: "storytold/filmcraft",
        tag: "v0.21.0",
        name: "filmcraft-0.21.0-linux-x86_64.AppImage",
        size: 114_694_648,
        sha256: "3479b541325f0ceb6353a8322af85b6e4f14fe035f322190906f8d3cf8a3b9a5",
    },
    LinuxReceipt {
        repo: "storytold/filmcraft",
        tag: "v0.20.1",
        name: "filmcraft-0.20.1-linux-x86_64.AppImage",
        size: 106_338_808,
        sha256: "4a25aecb2e9481b65e7353528bca9e4a8c5388dd55f1486ffe64502e08bdfa02",
    },
    LinuxReceipt {
        repo: "storytold/gridcraft",
        tag: "v0.20.0",
        name: "gridcraft-0.20.0-linux-x86_64.AppImage",
        size: 60_115_448,
        sha256: "1dbbf8f11a7a3af6dff2b7d094107a26e2ff2a5014d5fb9a9553707c0f1d2235",
    },
    LinuxReceipt {
        repo: "storytold/gridcraft",
        tag: "v0.19.1",
        name: "gridcraft-0.19.1-linux-x86_64.AppImage",
        size: 50_297_336,
        sha256: "5b1ce10ad6c7a2d389249dfd259010014a85fce1aa42c627fc4cda571671e221",
    },
    LinuxReceipt {
        repo: "storytold/lightcraft",
        tag: "v0.22.0",
        name: "lightcraft-0.22.0-linux-x86_64.AppImage",
        size: 125_008_376,
        sha256: "ffcc2c93c821a49aea5daf3fe16e4925055d051889822e58ab115aee1aa381d3",
    },
    LinuxReceipt {
        repo: "storytold/lightcraft",
        tag: "v0.21.1",
        name: "lightcraft-0.21.1-linux-x86_64.AppImage",
        size: 115_673_592,
        sha256: "c4212da22777a0000d9eb66c85b7865e9e9911f47a60207d7852b7c063ada8a9",
    },
    LinuxReceipt {
        repo: "UCSLabs/mailcraft",
        tag: "v0.15.0",
        name: "mailcraft-0.15.0-linux-x86_64.AppImage",
        size: 38_500_856,
        sha256: "07b85f9a10a55989c05a9391e185d698dd7e37797378fc036fff966bfd845bce",
    },
    LinuxReceipt {
        repo: "UCSLabs/mailcraft",
        tag: "v0.14.0",
        name: "mailcraft-0.14.0-linux-x86_64.AppImage",
        size: 37_480_952,
        sha256: "8543b249b69bd484e1fb203a3590c0c21026601380f80b02b0e51bd1f73fc4a6",
    },
    LinuxReceipt {
        repo: "storytold/pdfcraft",
        tag: "v0.22.0",
        name: "pdfcraft-0.22.0-linux-x86_64.AppImage",
        size: 123_992_568,
        sha256: "771f61b07aaf8cc17e73cb1f93fbe88526f27b0aa82ff32d0710e2c375f49248",
    },
    LinuxReceipt {
        repo: "storytold/pdfcraft",
        tag: "v0.21.1",
        name: "pdfcraft-0.21.1-linux-x86_64.AppImage",
        size: 115_087_864,
        sha256: "730276cda9addb3d48f26c602686d18fc5bc0ebe360a60a2f522d70cfd428d21",
    },
    LinuxReceipt {
        repo: "storytold/photocraft",
        tag: "v0.23.1",
        name: "photocraft-0.23.1-linux-x86_64.AppImage",
        size: 132_164_088,
        sha256: "05747b3e527e1e0a0c1de39970361cf38c8fca7e8d3e3601ef2082fb0e6dd17f",
    },
    LinuxReceipt {
        repo: "storytold/photocraft",
        tag: "v0.23.0",
        name: "photocraft-0.23.0-linux-x86_64.AppImage",
        size: 132_078_072,
        sha256: "2419663622c98f16c461dafabeb4df7923d2ec4e4a6c7e001a1df8a2804d93c3",
    },
    LinuxReceipt {
        repo: "tangency-labs/solidcraft",
        tag: "v0.52.0",
        name: "solidcraft-0.52.0-linux-x86_64.AppImage",
        size: 226_462_200,
        sha256: "8c357a823c0b9fb09a67dcf951a0693341319e14e72c385ac263bc3c7299d94e",
    },
    LinuxReceipt {
        repo: "tangency-labs/solidcraft",
        tag: "v0.51.2",
        name: "solidcraft-0.51.2-linux-x86_64.AppImage",
        size: 215_984_632,
        sha256: "aa10bfa6b4f64e3ced99ebc4678e5f55f99bb03b042396ce90a59d3606f82e2e",
    },
    LinuxReceipt {
        repo: "storytold/soundcraft",
        tag: "v0.21.0",
        name: "soundcraft-0.21.0-linux-x86_64.AppImage",
        size: 27_711_992,
        sha256: "26844a28fb90a0491b9d170a9d42c102f75be2d23341309b667a1fd45cef6210",
    },
    LinuxReceipt {
        repo: "storytold/soundcraft",
        tag: "v0.20.1",
        name: "soundcraft-0.20.1-linux-x86_64.AppImage",
        size: 20_916_728,
        sha256: "4dbb402a413ec2a53103b9fa77d6356e6feeb086d94975c95e635c74b434daf8",
    },
    LinuxReceipt {
        repo: "storytold/texturecraft",
        tag: "v0.6.1",
        name: "texturecraft-0.6.1-linux-x86_64.AppImage",
        size: 41_236_984,
        sha256: "904760016fd374bf09fd1b4a3c8401cbc7e6bc3cbc0d4427e374b9bf81316ca6",
    },
    LinuxReceipt {
        repo: "storytold/texturecraft",
        tag: "v0.6.0",
        name: "texturecraft-0.6.0-linux-x86_64.AppImage",
        size: 41_224_696,
        sha256: "3a5da730f7300d6a0e85a361957ed838b1a50829361730db336247167fa59651",
    },
    LinuxReceipt {
        repo: "storytold/vectorcraft",
        tag: "v0.24.1",
        name: "vectorcraft-0.24.1-linux-x86_64.AppImage",
        size: 148_195_832,
        sha256: "bdce7e82e981f9f4ed0bf25fa6f25e6fe4fab27e89641e6f948899e01b13a514",
    },
    LinuxReceipt {
        repo: "storytold/vectorcraft",
        tag: "v0.24.0",
        name: "vectorcraft-0.24.0-linux-x86_64.AppImage",
        size: 147_462_648,
        sha256: "a13720750a2afaa2f411ed7ebf95adc60dc336eca26352b15a14e429d7baf7f0",
    },
    LinuxReceipt {
        repo: "storytold/wordcraft",
        tag: "v0.19.1",
        name: "wordcraft-0.19.1-linux-x86_64.AppImage",
        size: 122_628_600,
        sha256: "10176ffa8b8b4e0d298516c656b201959bb8280444f059d7b8838b6a691590de",
    },
    LinuxReceipt {
        repo: "storytold/wordcraft",
        tag: "v0.18.1",
        name: "wordcraft-0.18.1-linux-x86_64.AppImage",
        size: 112_032_248,
        sha256: "bbc5c15b06d4403cfd5a59475bdf9264a49c2bcf1f92d123311b50a9dce3c888",
    },
];

/// The catalog repository of an app in [`APPS`].
pub fn repo_of(id: &str) -> Option<&'static str> {
    APPS.iter().find(|(app, _)| *app == id).map(|(_, repo)| *repo)
}

/// The receipts of `repo`'s release `tag`, as (name, size, SHA-256).
pub fn for_release(repo: &str, tag: &str) -> impl Iterator<Item = (&'static str, u64, &'static str)> {
    let (repo, tag) = (repo.to_owned(), tag.to_owned());
    RECEIPTS.iter().filter(move |receipt| receipt.repo == repo && receipt.tag == tag).map(|receipt| (receipt.name, receipt.size, receipt.sha256))
}

/// The receipt's file as the release would list it.
pub fn asset_of(receipt: &LinuxReceipt) -> Asset {
    Asset {
        name: receipt.name.into(),
        size: receipt.size,
        url: format!("{}{}/{}", download_prefix(receipt.repo), receipt.tag, receipt.name),
        sha256: Some(receipt.sha256.into()),
    }
}

/// Whether `asset` is the reviewed AppImage of `release` of `repo`.
pub fn reviewed(repo: &str, release: &Release, asset: &Asset) -> bool {
    !release.prerelease
        && release.version.is_some()
        && release_tag_version(repo, &release.tag) == release.version
        && asset.name.ends_with(".AppImage")
        && RECEIPTS.iter().any(|receipt| receipt.repo == repo && receipt.tag == release.tag && &asset_of(receipt) == asset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::pick_asset;
    use crate::{Arch, CraftApp, Os, PackageKind, Platform};

    const LINUX: Platform = Platform { os: Os::Linux, arch: Arch::X64 };

    fn release_of(repo: &str, tag: &str, assets: Vec<Asset>) -> Release {
        Release { tag: tag.into(), version: release_tag_version(repo, tag), assets, ..Release::default() }
    }

    fn picked<'a>(app: &CraftApp, release: &'a Release) -> Option<&'a Asset> {
        pick_asset(release, &app.stems().collect::<Vec<_>>(), LINUX, &[PackageKind::AppImage]).map(|(asset, _)| asset)
    }

    /// What a publisher lists for a release the launcher has never seen: the usual file name, the
    /// repository's own URL and a digest, exactly what `SHA256SUMS.txt` alone used to be enough for.
    fn unreviewed(app: &CraftApp, version: &str) -> Release {
        let name = format!("{}-{version}-linux-x86_64.AppImage", app.id);
        let url = format!("{}v{version}/{name}", download_prefix(app.repo));
        release_of(app.repo, &format!("v{version}"), vec![Asset { name, size: 40_000_000, url, sha256: Some("ab".repeat(32)) }])
    }

    #[test]
    fn exact_receipts_and_newer_publisher_packages_with_checksums_are_taken() {
        for (id, repo) in APPS {
            let app = CraftApp::by_id(id).expect("receipt app is in the catalog");
            assert_eq!(app.repo, *repo, "{id}");
            let receipts: Vec<&LinuxReceipt> = RECEIPTS.iter().filter(|receipt| receipt.repo == *repo).collect();
            assert!(!receipts.is_empty(), "{id} has no receipt");
            for receipt in receipts {
                let release = release_of(repo, receipt.tag, vec![asset_of(receipt)]);
                assert_eq!(picked(app, &release), Some(&asset_of(receipt)), "{id} {}", receipt.tag);
            }
            let mut new = unreviewed(app, "99.0.0");
            let expected = crate::platform::OFFICIAL_CRAFT_SUITE.contains(id).then(|| &new.assets[0]);
            assert_eq!(picked(app, &new), expected, "{id}");
            new.assets[0].sha256 = None;
            assert!(picked(app, &new).is_none(), "{id}: missing checksum");
        }
    }

    #[test]
    fn a_receipt_is_exact() {
        for (id, repo) in APPS {
            let app = CraftApp::by_id(id).expect("receipt app is in the catalog");
            let receipt = RECEIPTS.iter().find(|receipt| receipt.repo == *repo).expect("app has a receipt");
            let good = asset_of(receipt);
            let take = |release: &Release| picked(app, release).is_some();
            assert!(take(&release_of(repo, receipt.tag, vec![good.clone()])), "{id}");
            let mut varied = Vec::new();
            for change in 0..5 {
                let mut asset = good.clone();
                match change {
                    0 => asset.size += 1,
                    1 => asset.sha256 = Some("0".repeat(64)),
                    2 => asset.url = asset.url.replacen(repo, "someone-else/fork", 1),
                    // Another version in the name, same URL: a valid file name that is not the receipt's.
                    3 => asset.name = asset.name.replacen(&format!("-{}-", &receipt.tag[1..]), "-0.0.1-", 1),
                    _ => asset.sha256 = None,
                }
                varied.push(asset);
            }
            for asset in varied {
                assert!(!take(&release_of(repo, receipt.tag, vec![asset.clone()])), "{id}: a changed receipt file was taken: {asset:?}");
            }
            let mut beta = release_of(repo, receipt.tag, vec![good.clone()]);
            beta.prerelease = true;
            assert!(!take(&beta), "{id}: a prerelease with a reviewed file name was taken");
            // The same receipt on another tag does not carry over.
            let mut moved = good;
            moved.url = moved.url.replace(receipt.tag, "v99.0.0");
            assert!(!take(&release_of(repo, "v99.0.0", vec![moved])), "{id}");
        }
    }

    /// Distro packages keep their generic selection rule alongside the AppImage recipe.
    #[test]
    fn the_appimage_requires_a_checksum_and_the_deb_remains_selectable() {
        let app = CraftApp::by_id("photocraft").expect("PhotoCraft is in the catalog");
        let mut new = unreviewed(app, "99.0.0");
        let deb = Asset {
            name: "photocraft-99.0.0-linux-x86_64.deb".into(),
            size: 40_000_000,
            url: format!("{}v99.0.0/photocraft-99.0.0-linux-x86_64.deb", download_prefix(app.repo)),
            sha256: Some("cd".repeat(32)),
        };
        new.assets.push(deb.clone());
        let stems: Vec<&str> = app.stems().collect();
        assert_eq!(
            pick_asset(&new, &stems, LINUX, &[PackageKind::Deb, PackageKind::AppImage]).map(|(asset, kind)| (asset.clone(), kind)),
            Some((deb.clone(), PackageKind::Deb))
        );
        assert_eq!(picked(app, &new), new.assets.first());
        new.assets[0].sha256 = None;
        assert!(picked(app, &new).is_none());
        assert_eq!(pick_asset(&new, &stems, LINUX, &[PackageKind::Deb]), Some((&deb, PackageKind::Deb)));
        // Linux on another CPU is not touched by the receipt rule. PhotoCraft is no longer
        // offered there (#204), so this goes through the update pick, which the offer gate
        // does not block.
        let arm = Platform { os: Os::Linux, arch: Arch::Arm64 };
        let name = "photocraft-99.0.0-linux-aarch64.AppImage";
        let arm_release = release_of(
            app.repo,
            "v99.0.0",
            vec![Asset {
                name: name.into(),
                size: 40_000_000,
                url: format!("{}v99.0.0/{name}", download_prefix(app.repo)),
                sha256: Some("ab".repeat(32)),
            }],
        );
        assert!(crate::platform::pick_asset_for_update(&arm_release, &stems, arm, &[PackageKind::AppImage]).is_some());
    }

    /// #495: a copy already installed follows its author's newer release even with no receipt, when the package passes
    /// the checks now (official file, published hash, the installed format).
    #[test]
    fn an_installed_copy_follows_a_newer_release_without_a_receipt() {
        for (id, _) in APPS {
            let app = CraftApp::by_id(id).expect("receipt app is in the catalog");
            let stems: Vec<&str> = app.stems().collect();
            let new = unreviewed(app, "99.0.0");
            let expected = crate::platform::OFFICIAL_CRAFT_SUITE.contains(id).then(|| &new.assets[0]);
            assert_eq!(picked(app, &new), expected, "{id}: first install still follows the app's recipe");
            let installed = crate::version::parse("0.0.1");
            let update = crate::platform::pick_asset_for_update_from(&new, &stems, LINUX, &[PackageKind::AppImage], installed.as_ref());
            assert_eq!(update.map(|(asset, kind)| (asset.name.as_str(), kind)), Some((new.assets[0].name.as_str(), PackageKind::AppImage)), "{id}");
            assert!(
                crate::platform::has_package_for_update_from(app, &new, LINUX, installed.as_ref()),
                "{id}: the newest release is not stood in for"
            );
            // No published hash: nothing is offered.
            let mut bare = unreviewed(app, "99.0.0");
            bare.assets[0].sha256 = None;
            assert!(picked(app, &bare).is_none(), "{id}: a new install also needs the checksum");
            assert!(
                crate::platform::pick_asset_for_update_from(&bare, &stems, LINUX, &[PackageKind::AppImage], installed.as_ref()).is_none(),
                "{id}"
            );
            // Not the app's own release.
            let mut mirror = unreviewed(app, "99.0.0");
            mirror.assets[0].url = "https://example.com/mirror.AppImage".into();
            assert!(
                crate::platform::pick_asset_for_update_from(&mirror, &stems, LINUX, &[PackageKind::AppImage], installed.as_ref()).is_none(),
                "{id}"
            );
            // An installed version newer than the release: no way back.
            let newer = crate::version::parse("100.0.0");
            assert!(
                crate::platform::pick_asset_for_update_from(&new, &stems, LINUX, &[PackageKind::AppImage], newer.as_ref()).is_none(),
                "{id}: no downgrade"
            );
        }
    }

    #[test]
    fn newest_package_is_offered_with_a_checksum_and_falls_back_to_the_receipt_without_one() {
        for (id, repo) in APPS {
            let app = CraftApp::by_id(id).expect("receipt app is in the catalog");
            let receipt = RECEIPTS.iter().find(|receipt| receipt.repo == *repo).expect("app has a receipt");
            let reviewed = release_of(repo, receipt.tag, vec![asset_of(receipt)]);
            let has_package = |release: &Release| crate::platform::has_package_for(app, release, LINUX);
            let mut latest = unreviewed(app, "99.0.0");
            assert_eq!(has_package(&latest), crate::platform::OFFICIAL_CRAFT_SUITE.contains(id), "{id}: newest release has a checksum");
            latest.assets[0].sha256 = None;
            assert!(!has_package(&latest), "{id}: newest release has no checksum");
            assert!(has_package(&reviewed), "{id}: reviewed package remains available");
            let history = [latest.clone(), reviewed];
            let fallback = crate::release::stand_in_with_package(&latest, &history, false, has_package);
            assert_eq!(fallback.as_ref().map(|release| release.tag.as_str()), Some(receipt.tag), "{id}");
            assert!(crate::platform::reviewed_recipe_on(&app.stems().collect::<Vec<_>>(), LINUX), "{id}");
        }
    }

    /// Package availability follows the AppImage's checksum, including under a former app name.
    #[test]
    fn a_distro_package_does_not_hide_an_appimage_without_a_checksum() {
        for (id, _) in APPS {
            let app = CraftApp::by_id(id).expect("receipt app is in the catalog");
            let mut new = unreviewed(app, "99.0.0");
            new.assets.push(Asset {
                name: format!("{id}-99.0.0-linux-x86_64.deb"),
                size: 40_000_000,
                url: format!("{}v99.0.0/{id}-99.0.0-linux-x86_64.deb", download_prefix(app.repo)),
                sha256: Some("cd".repeat(32)),
            });
            assert_eq!(
                crate::platform::has_package_for(app, &new, LINUX),
                crate::platform::OFFICIAL_CRAFT_SUITE.contains(id),
                "{id}: checksummed AppImage"
            );
            new.assets[0].sha256 = None;
            assert!(!crate::platform::has_package_for(app, &new, LINUX), "{id}: the .deb cannot stand in for the AppImage");
        }
        let app = CraftApp::by_id("pdfcraft").expect("PDFCraft is in the catalog");
        let former = app.former_ids.first().copied().expect("PDFCraft keeps its former id");
        let name = format!("{former}-99.0.0-linux-x86_64.AppImage");
        let mut old_name = release_of(
            app.repo,
            "v99.0.0",
            vec![Asset { size: 40_000_000, url: format!("{}v99.0.0/{name}", download_prefix(app.repo)), name, sha256: Some("ab".repeat(32)) }],
        );
        assert_eq!(picked(app, &old_name), old_name.assets.first(), "checksummed AppImage under the former id");
        old_name.assets[0].sha256 = None;
        assert!(picked(app, &old_name).is_none(), "the former id cannot bypass the checksum");
    }

    #[test]
    fn receipts_belong_to_the_apps_they_name() {
        for receipt in RECEIPTS {
            assert!(APPS.iter().any(|(_, repo)| *repo == receipt.repo), "{} is not in APPS", receipt.repo);
            let version = release_tag_version(receipt.repo, receipt.tag).expect("tag is a version").to_string();
            assert!(receipt.name.contains(&version) && receipt.name.ends_with("-linux-x86_64.AppImage"), "{}", receipt.name);
            assert!(receipt.sha256.len() == 64 && receipt.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert!(receipt.size > 0, "{}", receipt.name);
        }
        for (id, _) in APPS {
            let repo = repo_of(id).expect("listed app");
            let digests: std::collections::HashSet<&str> =
                RECEIPTS.iter().filter(|receipt| receipt.repo == repo).map(|receipt| receipt.sha256).collect();
            let tags: std::collections::HashSet<&str> = RECEIPTS.iter().filter(|receipt| receipt.repo == repo).map(|receipt| receipt.tag).collect();
            assert!(tags.len() >= 2 && digests.len() == tags.len(), "{id}: a cycle goes from one release to another");
        }
    }

    /// A receipt enters in the same change as the log of its cycle: the log of each app names both
    /// of its receipts (file, size, SHA-256) and ends with the pass line.
    #[test]
    fn every_receipt_has_the_log_of_its_cycle() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/verification/ricevute-altre-app-123/linux");
        for (id, repo) in APPS {
            let log = std::fs::read_to_string(root.join(id).join("cycle.log")).unwrap_or_else(|err| panic!("{id}: no cycle log ({err})"));
            assert!(log.contains(&format!("PASS NATIVE APPIMAGE CYCLE {id}; DATA PRESERVED")), "{id}: the cycle did not pass");
            for receipt in RECEIPTS.iter().filter(|receipt| receipt.repo == *repo) {
                assert!(log.contains(receipt.sha256), "{id}: the log never saw {}", receipt.name);
                assert!(
                    log.contains(&format!("bytes={} sha256={}", receipt.size, receipt.sha256)),
                    "{id}: size of {} differs in the log",
                    receipt.name
                );
            }
        }
    }

    /// A newer publisher AppImage needs an existing recipe and a checksum, or a documented exception.
    #[test]
    fn no_app_verified_on_linux_takes_a_never_cycled_release_without_a_reason() {
        let mut taking = Vec::new();
        for app in crate::hosted_catalog::apps() {
            if !(crate::curated::verified_linux_appimage(app, LINUX) || app.repo.starts_with("storytold/")) {
                continue;
            }
            let mut new = unreviewed(app, "9.8.7");
            if picked(app, &new).is_some() {
                if repo_of(app.id) == Some(app.release_repository()) && crate::platform::OFFICIAL_CRAFT_SUITE.contains(&app.id) {
                    new.assets[0].sha256 = None;
                    assert!(picked(app, &new).is_none(), "{}: reviewed recipe requires a checksum", app.id);
                } else {
                    taking.push(app.id);
                }
            }
        }
        for id in &taking {
            assert!(
                EXEMPT.iter().any(|(exempt, _)| exempt == id),
                "{id} takes a release nobody cycled on Linux: add its receipts or the reason in EXEMPT"
            );
        }
        for (id, reason) in EXEMPT {
            assert!(taking.contains(id), "{id} is in EXEMPT but no longer takes a never-cycled release");
            assert!(reason.len() > 20, "{id} needs its reason written");
        }
    }
}
