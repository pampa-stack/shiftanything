//! Receipts of the macOS disk images whose cycle on Apple Silicon has passed (#123).
//!
//! The same rule as [`crate::linux_receipts`] and GridCraft (#104), written in
//! `docs/install-sources.md`: a version is installed on a system only with a receipt for its
//! package there (file name, size, SHA-256), added in the same change that records its cycle on
//! that system (install the previous verified version, open, update to the new one, open, remove).
//! The logs are in `docs/verification/ricevute-altre-app-123/macos/<app>/`. A disk image newer than
//! the last receipt is not installed, and the check offers the newest release whose image has one and
//! says which newer release has none yet (#105).
//!
//! A release's image is taken only when its listed SHA-256 is the receipt's, and the downloaded
//! file is checked against that SHA-256. The receipt applies on Intel Macs too, which take the same
//! universal image; the cycles ran on Apple Silicon only.

use crate::release::{Asset, download_prefix};
#[cfg(test)]
use crate::release::{Release, release_tag_version};

/// One reviewed disk image: exact repository, release tag, file name, size and SHA-256.
pub struct MacReceipt {
    pub repo: &'static str,
    pub tag: &'static str,
    pub name: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// The apps that on macOS install only a release with a receipt, besides GridCraft (#104, whose
/// receipts are with the other reviewed assets): catalog id and repository.
pub const APPS: &[(&str, &str)] = &[
    ("anicraft", "storytold/anicraft"),
    ("cadcraft", "storytold/cadcraft"),
    ("deckcraft", "storytold/deckcraft"),
    ("designcraft", "storytold/designcraft"),
    ("effectcraft", "storytold/effectcraft"),
    ("figcraft", "storytold/figcraft"),
    ("pdfcraft", "storytold/pdfcraft"),
    ("photocraft", "storytold/photocraft"),
    ("texturecraft", "storytold/texturecraft"),
    ("vectorcraft", "storytold/vectorcraft"),
    ("wordcraft", "storytold/wordcraft"),
];

/// Apps that on macOS would be accepted without a receipt by the generic
/// `<app>-<version>-macos-universal.dmg` rule and stay out of [`APPS`]: id and the reason. A test
/// fails when an app that takes a never-reviewed release is in neither list, or when an entry here
/// is not such an app any more.
pub const EXEMPT: &[(&str, &str)] = &[
    (
        "solidcraft",
        "Package cycle of 27 November (v0.49.1 -> v0.50.0, docs/verification/pro-371-macos-artcraft.md) without opening it, so no receipt; when 0.51.2 first opened on the Mac the cycles ran on, a system window (CoreServicesUIAgent) came on screen and the cycle stopped there without touching it (PR #163, macos/solidcraft/stopped.log). A receipt enters only with a cycle that opens it, on a Mac where that is possible.",
    ),
    (
        "filmcraft",
        "Not cycled: its Info.plist asks for the microphone (NSMicrophoneUsageDescription, audio-input entitlement) in 0.20.1 and 0.21.0, and the Mac the cycles ran on is a person's own, where opening it could put a permission prompt on their screen.",
    ),
    (
        "lightcraft",
        "Not cycled: its Info.plist asks to control other apps (NSAppleEventsUsageDescription, apple-events entitlement) in 0.21.1 and 0.22.0, and the Mac the cycles ran on is a person's own, where opening it could put a permission prompt on their screen.",
    ),
    (
        "materialcraft",
        "Not on the verified macOS list and no cycle was run for it, as on Linux (linux_receipts::EXEMPT). The tests that only need an app with no receipts use the example app (catalog::EXAMPLE_APP); the few that go through the catalog's own list (discovery, `Command::Configure`) still name this one (#172).",
    ),
    (
        "soundcraft",
        "Not cycled: its Info.plist asks for the microphone (NSMicrophoneUsageDescription, audio-input entitlement) in 0.20.1 and 0.21.0, and the Mac the cycles ran on is a person's own, where opening it could put a permission prompt on their screen.",
    ),
];

/// The reviewed disk images, newest release first for each app. Each pair is the two releases of
/// an app's cycle: the one it started from and the one it updated to.
pub const RECEIPTS: &[MacReceipt] = &[
    MacReceipt {
        repo: "storytold/anicraft",
        tag: "v0.3.0",
        name: "anicraft-0.3.0-macos-universal.dmg",
        size: 68_429_994,
        sha256: "4f49f9a2a19d7ef870c6d18f3043fee90801322207e199094deb91d74825824e",
    },
    MacReceipt {
        repo: "storytold/anicraft",
        tag: "v0.2.1",
        name: "anicraft-0.2.1-macos-universal.dmg",
        size: 35_683_097,
        sha256: "e42c864afb704d1e302092f9a903935c2edada1161b336328255de653405b215",
    },
    MacReceipt {
        repo: "storytold/cadcraft",
        tag: "v0.21.0",
        name: "cadcraft-0.21.0-macos-universal.dmg",
        size: 109_605_795,
        sha256: "e5b64321393ae4d2dd3a24c320e57b7d8d4977c0b1b7ec627ee11a4308019c1c",
    },
    MacReceipt {
        repo: "storytold/cadcraft",
        tag: "v0.20.1",
        name: "cadcraft-0.20.1-macos-universal.dmg",
        size: 84_807_713,
        sha256: "c9ef1cf02234e6a5e854287a64fe314ad6d53227915c3c6664fa4161e2a1fe70",
    },
    MacReceipt {
        repo: "storytold/deckcraft",
        tag: "v0.20.0",
        name: "deckcraft-0.20.0-macos-universal.dmg",
        size: 124_264_814,
        sha256: "e820ee8f0d4cf938de1e759607a45e6361111c938eca1491c796d5825d6ead86",
    },
    MacReceipt {
        repo: "storytold/deckcraft",
        tag: "v0.19.1",
        name: "deckcraft-0.19.1-macos-universal.dmg",
        size: 114_480_941,
        sha256: "a5233f28b031b74edc4a07df2a0068d43b82ccadfdac865f145765d28b2ce746",
    },
    MacReceipt {
        repo: "storytold/designcraft",
        tag: "v0.22.0",
        name: "designcraft-0.22.0-macos-universal.dmg",
        size: 277_520_533,
        sha256: "46ad9c9826ec5915d4682d22b5add6dab96e34b4b1ae77bdaec2284412dd3443",
    },
    MacReceipt {
        repo: "storytold/designcraft",
        tag: "v0.21.1",
        name: "designcraft-0.21.1-macos-universal.dmg",
        size: 276_940_818,
        sha256: "9964d13556c7e0f03abf6f4ab20bde8a9d6c9db744d4d3cc6c67753862064f00",
    },
    MacReceipt {
        repo: "storytold/effectcraft",
        tag: "v0.26.0",
        name: "effectcraft-0.26.0-macos-universal.dmg",
        size: 102_578_691,
        sha256: "0e522f524168be056d575c216f8ff0c94ecf917f3b1f806e352c82af60209179",
    },
    MacReceipt {
        repo: "storytold/effectcraft",
        tag: "v0.25.1",
        name: "effectcraft-0.25.1-macos-universal.dmg",
        size: 90_485_479,
        sha256: "c54579332a66d8b0f3b9e01d8a712039516eed9f624bde9cefe6d134b3caec28",
    },
    MacReceipt {
        repo: "storytold/figcraft",
        tag: "v0.18.1",
        name: "figcraft-0.18.1-macos-universal.dmg",
        size: 111_559_702,
        sha256: "de7bc22fb363c57a350927f5ca009bd444b19993bdeb2863b564e99f3fbae230",
    },
    MacReceipt {
        repo: "storytold/figcraft",
        tag: "v0.18.0",
        name: "figcraft-0.18.0-macos-universal.dmg",
        size: 111_451_767,
        sha256: "bc0fd41e20156c4dfcf1b91c05776e6d5600959958ffdd03b801edda4d1277e5",
    },
    MacReceipt {
        repo: "storytold/pdfcraft",
        tag: "v0.22.0",
        name: "pdfcraft-0.22.0-macos-universal.dmg",
        size: 145_835_486,
        sha256: "ad45ca52a793c7cda1bae1acb6757b5ee12f07bfaec22ce4344e5e5460340634",
    },
    MacReceipt {
        repo: "storytold/pdfcraft",
        tag: "v0.21.1",
        name: "pdfcraft-0.21.1-macos-universal.dmg",
        size: 135_468_910,
        sha256: "1adc9bf3d319e707e9247004db05a32a059634e3710fe79bc14f92f689ca4d4a",
    },
    MacReceipt {
        repo: "storytold/photocraft",
        tag: "v0.23.1",
        name: "photocraft-0.23.1-macos-universal.dmg",
        size: 274_188_048,
        sha256: "606a52917188c65dc71709781180a0e3244e0f3b7f40b2f5b80170e87364420d",
    },
    MacReceipt {
        repo: "storytold/photocraft",
        tag: "v0.23.0",
        name: "photocraft-0.23.0-macos-universal.dmg",
        size: 274_134_041,
        sha256: "8ca761f3e9af4d932cc6efdd6ecbfa22128153ba30cce955547ca6256e61516d",
    },
    MacReceipt {
        repo: "storytold/texturecraft",
        tag: "v0.6.1",
        name: "texturecraft-0.6.1-macos-universal.dmg",
        size: 65_066_767,
        sha256: "581b51964b812b517f82fadc1876cbfa2aeb9a399137366fa7401b92bd6bdd2d",
    },
    MacReceipt {
        repo: "storytold/texturecraft",
        tag: "v0.6.0",
        name: "texturecraft-0.6.0-macos-universal.dmg",
        size: 64_983_981,
        sha256: "0d44b797ad30064c41afd6e832d62f9e975ba8a76de0034aedca26fa18e3560f",
    },
    MacReceipt {
        repo: "storytold/vectorcraft",
        tag: "v0.24.1",
        name: "vectorcraft-0.24.1-macos-universal.dmg",
        size: 178_405_039,
        sha256: "8dee5996b0d95fc0a8bc8b9d95cac24834a623cb08036a0cea8bb6c0e974caad",
    },
    MacReceipt {
        repo: "storytold/vectorcraft",
        tag: "v0.24.0",
        name: "vectorcraft-0.24.0-macos-universal.dmg",
        size: 177_522_295,
        sha256: "f1a0471273742dad0d4d37934b5a60cd75ae163d8e5e1b8cf3739a47197baf12",
    },
    MacReceipt {
        repo: "storytold/wordcraft",
        tag: "v0.19.1",
        name: "wordcraft-0.19.1-macos-universal.dmg",
        size: 144_499_906,
        sha256: "df13cabf63bb2591045ebf6782c17440e7ecee9556550d6dd2affecd983825b2",
    },
    MacReceipt {
        repo: "storytold/wordcraft",
        tag: "v0.18.1",
        name: "wordcraft-0.18.1-macos-universal.dmg",
        size: 132_189_627,
        sha256: "89f6e0a910f8ad5a815d8024c79324d205b56fcd2e05deed010e9016f5813dec",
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
pub fn asset_of(receipt: &MacReceipt) -> Asset {
    Asset {
        name: receipt.name.into(),
        size: receipt.size,
        url: format!("{}{}/{}", download_prefix(receipt.repo), receipt.tag, receipt.name),
        sha256: Some(receipt.sha256.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::pick_asset;
    use crate::{Arch, CraftApp, Os, Platform};

    const MAC: Platform = Platform { os: Os::MacOs, arch: Arch::Arm64 };

    fn release_of(repo: &str, tag: &str, assets: Vec<Asset>) -> Release {
        Release { tag: tag.into(), version: release_tag_version(repo, tag), assets, ..Release::default() }
    }

    fn picked<'a>(app: &CraftApp, release: &'a Release) -> Option<&'a Asset> {
        pick_asset(release, &app.stems().collect::<Vec<_>>(), MAC, &[app.mac_package_kind()]).map(|(asset, _)| asset)
    }

    /// What a publisher lists for a release the launcher has never seen: the usual file name, the
    /// repository's own URL and a digest, exactly what `SHA256SUMS.txt` alone used to be enough for.
    fn unreviewed(app: &CraftApp, version: &str) -> Release {
        let name = format!("{}-{version}-macos-universal.dmg", app.id);
        let url = format!("{}v{version}/{name}", download_prefix(app.repo));
        release_of(app.repo, &format!("v{version}"), vec![Asset { name, size: 40_000_000, url, sha256: Some("ab".repeat(32)) }])
    }

    #[test]
    fn exact_receipts_and_newer_publisher_packages_with_checksums_are_taken() {
        for (id, repo) in APPS {
            let app = CraftApp::by_id(id).expect("receipt app is in the catalog");
            assert_eq!(app.repo, *repo, "{id}");
            let receipts: Vec<&MacReceipt> = RECEIPTS.iter().filter(|receipt| receipt.repo == *repo).collect();
            assert!(!receipts.is_empty(), "{id} has no receipt");
            for receipt in receipts {
                let release = release_of(repo, receipt.tag, vec![asset_of(receipt)]);
                assert_eq!(picked(app, &release), Some(&asset_of(receipt)), "{id} {}", receipt.tag);
            }
            let mut new = unreviewed(app, "99.0.0");
            assert_eq!(picked(app, &new), new.assets.first(), "{id}");
            new.assets[0].sha256 = None;
            assert!(picked(app, &new).is_none(), "{id}: missing checksum");
            let intel = Platform { os: Os::MacOs, arch: Arch::X64 };
            let stems = app.stems().collect::<Vec<_>>();
            assert!(pick_asset(&new, &stems, intel, &[app.mac_package_kind()]).is_none(), "{id} on Intel: missing checksum");
            let checksummed = unreviewed(app, "99.0.0");
            let expected = crate::platform::recipe_platform_verified(&stems, intel).then(|| &checksummed.assets[0]);
            assert_eq!(pick_asset(&checksummed, &stems, intel, &[app.mac_package_kind()]).map(|(asset, _)| asset), expected, "{id} on Intel");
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

    #[test]
    fn newest_package_is_offered_with_a_checksum_and_falls_back_to_the_receipt_without_one() {
        for (id, repo) in APPS {
            let app = CraftApp::by_id(id).expect("receipt app is in the catalog");
            let receipt = RECEIPTS.iter().find(|receipt| receipt.repo == *repo).expect("app has a receipt");
            let reviewed = release_of(repo, receipt.tag, vec![asset_of(receipt)]);
            let has_package = |release: &Release| crate::platform::has_package_for(app, release, MAC);
            let mut latest = unreviewed(app, "99.0.0");
            assert!(has_package(&latest), "{id}: newest release has a checksum");
            latest.assets[0].sha256 = None;
            assert!(!has_package(&latest), "{id}: newest release has no checksum");
            assert!(has_package(&reviewed), "{id}: reviewed package remains available");
            let history = [latest.clone(), reviewed];
            let fallback = crate::release::stand_in_with_package(&latest, &history, false, has_package);
            assert_eq!(fallback.as_ref().map(|release| release.tag.as_str()), Some(receipt.tag), "{id}");
            assert!(crate::platform::reviewed_recipe_on(&app.stems().collect::<Vec<_>>(), MAC), "{id}");
        }
    }

    #[test]
    fn receipts_belong_to_the_apps_they_name() {
        for receipt in RECEIPTS {
            assert!(APPS.iter().any(|(_, repo)| *repo == receipt.repo), "{} is not in APPS", receipt.repo);
            let version = release_tag_version(receipt.repo, receipt.tag).expect("tag is a version").to_string();
            assert!(receipt.name.contains(&version) && receipt.name.ends_with("-macos-universal.dmg"), "{}", receipt.name);
            assert!(receipt.sha256.len() == 64 && receipt.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
            assert!(receipt.size > 0, "{}", receipt.name);
        }
        for (id, _) in APPS {
            let repo = repo_of(id).expect("listed app");
            let digests: std::collections::HashSet<&str> =
                RECEIPTS.iter().filter(|receipt| receipt.repo == repo).map(|receipt| receipt.sha256).collect();
            let tags: std::collections::HashSet<&str> = RECEIPTS.iter().filter(|receipt| receipt.repo == repo).map(|receipt| receipt.tag).collect();
            assert!(tags.len() >= 2 && digests.len() == tags.len(), "{id}: a cycle goes from one release to another");
            assert_ne!(*id, "gridcraft", "GridCraft's receipts are with the other reviewed assets (#104)");
        }
    }

    /// A newer publisher DMG needs a reviewed recipe with a signing team and a checksum,
    /// or a documented exception.
    #[test]
    fn no_app_verified_on_macos_takes_a_never_cycled_disk_image_without_a_reason() {
        let list: serde_json::Value =
            serde_json::from_str(include_str!("../../../apps/shiftanything-tauri-proof/verified-platforms.json")).expect("verified list");
        let verified = |id: &str| list["macos"]["arm64"].as_array().is_some_and(|ids| ids.iter().any(|listed| listed == id));
        let mut taking = Vec::new();
        for app in crate::hosted_catalog::apps() {
            if !(verified(app.id) || app.repo.starts_with("storytold/")) {
                continue;
            }
            // Every Mac file name the generic rule reads, under every name the app went by.
            let mut takes_without_reviewed_recipe = false;
            for stem in app.stems() {
                for token in ["universal", "arm64", "aarch64"] {
                    let name = format!("{stem}-9.8.7-macos-{token}.dmg");
                    let url = format!("{}v9.8.7/{name}", download_prefix(app.repo));
                    let mut release = release_of(app.repo, "v9.8.7", vec![Asset { name, size: 40_000_000, url, sha256: Some("ab".repeat(32)) }]);
                    if picked(app, &release).is_some() {
                        if repo_of(app.id) == Some(app.release_repository()) && app.mac_team.is_some() {
                            release.assets[0].sha256 = None;
                            assert!(picked(app, &release).is_none(), "{}: reviewed recipe requires a checksum", app.id);
                        } else {
                            takes_without_reviewed_recipe = true;
                        }
                    }
                }
            }
            if takes_without_reviewed_recipe {
                taking.push(app.id);
            }
        }
        let unlisted: Vec<&str> = taking.iter().copied().filter(|id| !EXEMPT.iter().any(|(exempt, _)| exempt == id)).collect();
        assert!(unlisted.is_empty(), "{unlisted:?} take a disk image nobody cycled on macOS: add their receipts or the reason in EXEMPT");
        for (id, reason) in EXEMPT {
            assert!(taking.contains(id), "{id} is in EXEMPT but no longer takes a never-cycled disk image");
            assert!(repo_of(id).is_none() && reason.len() > 20, "{id} needs its reason written and no receipts");
        }
    }

    /// A receipt enters in the same change as the log of its cycle: the log of each app names both
    /// of its receipts (file, size, SHA-256) and ends with the pass line.
    #[test]
    fn every_receipt_has_the_log_of_its_cycle() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/verification/ricevute-altre-app-123/macos");
        for (id, repo) in APPS {
            let log = std::fs::read_to_string(root.join(id).join("cycle.log")).unwrap_or_else(|err| panic!("{id}: no cycle log ({err})"));
            assert!(log.contains(&format!("PASS NATIVE CYCLE {id}, private Trash and synthetic data preserved")), "{id}: the cycle did not pass");
            assert!(log.contains("OUTSIDE THE WORKTREE nothing"), "{id}: the cycle left something outside its profile");
            for receipt in RECEIPTS.iter().filter(|receipt| receipt.repo == *repo) {
                assert!(
                    log.contains(&format!("DMG {} bytes={} sha256={}", receipt.name, receipt.size, receipt.sha256)),
                    "{id}: the log never measured {}",
                    receipt.name
                );
                assert!(log.contains(&format!("{} {}", receipt.size, receipt.sha256)), "{id}: the launcher never took {}", receipt.name);
            }
        }
    }
}
