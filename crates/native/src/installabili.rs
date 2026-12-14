//! Which apps the launcher offers «Installa» for, on one system and chip, from the signed file of releases (#662).
//!
//! The same two steps the launcher takes, with no rule of their own here:
//!
//! 1. the list ([`Active::offered_ids`]): proven apps, fresh automatic checks, Apple Silicon consent recipes;
//! 2. today's release ([`latest_in`], then `has_package_for` and the stand-in search of #105): an app whose newest
//!    release has no package for this system, and no older one has, is the card the launcher shows with «has no
//!    package for this system yet» and no button.
//!
//! An app the file cannot judge (no release of its repo in it, an own route of its own, a Flathub route) stays
//! offered, as it is without the file, and is named apart so the person reading the numbers sees it.

use std::collections::{BTreeMap, BTreeSet};

use artcraft_launcher_core::platform::{has_package_for, stand_in_allowed};
use artcraft_launcher_core::release::{ReleaseQuery, stand_in_with_package};
use artcraft_launcher_core::shift_catalog::Active;
use artcraft_launcher_core::shift_releases::Feed;
use artcraft_launcher_core::{CraftApp, Platform};

use crate::shift_releases::{latest_in, versions_in};

/// Why an app of the list is not offered on a system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoPackage {
    /// The newest release the file holds for the app's repo.
    pub tag: String,
    /// How many other releases of the file were searched for a stand-in (0: the search may not run for a new install).
    /// The file holds only the newest few of each repo, so a small number here is a search the launcher, which asks
    /// GitHub for the rest, could carry further.
    pub searched: usize,
}

/// The answer for one system and chip.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Offered {
    /// The apps with «Installa»: the list's, less `removed`.
    pub ids: BTreeSet<String>,
    /// In the list, taken out: the newest release has no package here and no older one has.
    pub removed: BTreeMap<String, NoPackage>,
    /// In the list and kept, because the file cannot judge them (no release of the repo in it, or a route of their own).
    pub unjudged: BTreeSet<String>,
}

/// `app_of` finds the recipe of an id of the list; an id without one stays offered and is named in `unjudged`.
pub fn offered(active: &Active, feed: &Feed, platform: Platform, app_of: &dyn Fn(&str) -> Option<&'static CraftApp>) -> Offered {
    let (system, architecture) = (platform.os.label().to_ascii_lowercase(), platform.arch.label().to_ascii_lowercase());
    let mut answer = Offered::default();
    for id in active.offered_ids(&system, &architecture) {
        match judge(&id, feed, platform, app_of) {
            Some(Err(no_package)) => {
                answer.removed.insert(id, no_package);
            }
            Some(Ok(())) => {
                answer.ids.insert(id);
            }
            None => {
                answer.unjudged.insert(id.clone());
                answer.ids.insert(id);
            }
        }
    }
    answer
}

/// `Some(Ok)`: a release with a package. `Some(Err)`: none has one. `None`: the file does not say.
fn judge(id: &str, feed: &Feed, platform: Platform, app_of: &dyn Fn(&str) -> Option<&'static CraftApp>) -> Option<Result<(), NoPackage>> {
    let app = app_of(id)?;
    // The same route the card takes: Flathub on Linux needs no release of the author's.
    if crate::flatpak::supported(app.id, platform) {
        return None;
    }
    let query = ReleaseQuery::for_app(app, app.release_repository());
    let latest = latest_in(feed, &query, false)?;
    let has_package = |release: &_| has_package_for(app, release, platform);
    if has_package(&latest) {
        return Some(Ok(()));
    }
    let stems: Vec<&str> = app.stems().collect();
    // `false`: a new install, never an installed copy.
    let releases = stand_in_allowed(&stems, platform, false).then(|| versions_in(feed, &query)).flatten();
    let stand_in = releases.as_deref().and_then(|releases| stand_in_with_package(&latest, releases, false, has_package));
    Some(if stand_in.is_some() {
        Ok(())
    } else {
        Err(NoPackage { tag: latest.tag, searched: releases.map_or(0, |releases| releases.len().saturating_sub(1)) })
    })
}

#[cfg(test)]
mod tests {
    use artcraft_launcher_core::shift_catalog::{Catalog, Source};
    use artcraft_launcher_core::shift_releases::read;
    use artcraft_launcher_core::{Arch, Os, catalog::EXAMPLE_APP};

    use super::*;

    const LINUX: Platform = Platform { os: Os::Linux, arch: Arch::X64 };
    const WINDOWS: Platform = Platform { os: Os::Windows, arch: Arch::X64 };
    const NOW: i64 = 1_797_000_000;

    fn feed(assets: &[&str]) -> Feed {
        let assets: Vec<String> = assets
            .iter()
            .map(|name| {
                format!(
                    r#"{{"name":"{name}","browser_download_url":"https://github.com/{}/releases/download/v0.5.0/{name}","size":1048576,"digest":"sha256:{}"}}"#,
                    EXAMPLE_APP.repo,
                    "ab".repeat(32)
                )
            })
            .collect();
        let body = format!(
            r#"{{"schema":"shift-releases-v1","sequence":1,"generated":"2026-12-13T20:00:00Z","expires":"2026-12-20T20:00:00Z","latest":{{"{}":"v0.5.0"}},"releases":{{"{}":[{{"tag_name":"v0.5.0","name":"0.5.0","draft":false,"prerelease":false,"published_at":"2026-12-13T10:00:00Z","assets":[{}]}}]}}}}"#,
            EXAMPLE_APP.repo,
            EXAMPLE_APP.repo,
            assets.join(",")
        );
        read(body.as_bytes(), 0, NOW).unwrap()
    }

    /// The list proves the app on Linux and Windows, as it does for the apps of the real one.
    fn active() -> Active {
        let edition = r#"{"sequence":1,"date":"2026-12-13","content_sha256":"x","file_sha256":"abc","v2":{"sequence":2026121301,"date":"2026-12-13","content_sha256":"y"}}"#;
        let verified = r#"{"linux":{"x64":["examplecraft"]},"windows":{"x64":["examplecraft"]}}"#;
        let catalog = Catalog::bundled_v2_with(verified, edition, None, None).unwrap();
        Active::new(&catalog, Source::Bundled, None, None, None, |_| true)
    }

    fn app_of(id: &str) -> Option<&'static CraftApp> {
        (id == EXAMPLE_APP.id).then_some(&EXAMPLE_APP)
    }

    #[test]
    fn an_app_without_a_package_for_windows_is_offered_on_linux_and_not_on_windows() {
        let feed = feed(&["examplecraft-0.5.0-linux-x86_64.AppImage"]);
        let (linux, windows) = (offered(&active(), &feed, LINUX, &app_of), offered(&active(), &feed, WINDOWS, &app_of));
        assert!(linux.ids.contains("examplecraft") && linux.removed.is_empty());
        assert!(!windows.ids.contains("examplecraft"), "no Windows package: no «Installa»");
        assert_eq!(windows.removed.get("examplecraft").map(|why| why.tag.as_str()), Some("v0.5.0"));
    }

    #[test]
    fn a_release_with_a_package_for_each_system_is_offered_on_both() {
        let feed = feed(&["examplecraft-0.5.0-linux-x86_64.AppImage", "examplecraft-0.5.0-windows-x64.msi"]);
        for platform in [LINUX, WINDOWS] {
            assert!(offered(&active(), &feed, platform, &app_of).ids.contains("examplecraft"), "{platform:?}");
        }
    }

    #[test]
    fn an_app_the_file_does_not_hold_stays_offered_and_is_named_apart() {
        let feed = read(
            br#"{"schema":"shift-releases-v1","sequence":1,"generated":"2026-12-13T20:00:00Z","expires":"2026-12-20T20:00:00Z","releases":{}}"#,
            0,
            NOW,
        )
        .unwrap();
        let answer = offered(&active(), &feed, WINDOWS, &app_of);
        assert!(answer.ids.contains("examplecraft") && answer.unjudged.contains("examplecraft") && answer.removed.is_empty());
    }
}
