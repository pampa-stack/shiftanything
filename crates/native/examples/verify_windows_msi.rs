//! Drive the desktop backend through one reviewed Windows x64 MSI lifecycle in a disposable VM.
//! See docs/verification/shiftanything-windows-ax42/cicli-50/README.md for the VM and evidence, and
//! docs/verification/cicli-windows-103/README.md for how `install <tag>` and the VERIFIED line work.
//!
//! `verify_windows_msi <app> install <tag>` installs the reviewed MSI of `tag`,
//! `verify_windows_msi <app> update <tag>` updates the installed copy to the reviewed MSI of `tag`,
//! `verify_windows_msi <app> launch` opens the installed copy, `verify_windows_msi <app> uninstall` removes it,
//! and `verify_windows_msi <app> detect` prints what the backend finds.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[cfg(not(all(windows, target_arch = "x86_64")))]
fn main() {
    eprintln!("This verification example requires Windows x64.");
    std::process::exit(2);
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let app = args.next().ok_or("expected an app id")?;
    let phase = args.next().ok_or("expected install, update, launch, uninstall or detect")?;
    let tag = args.next();
    if std::env::var_os("SHIFT_WINDOWS_MSI_QA").as_deref() != Some(std::ffi::OsStr::new("disposable-vm")) {
        return Err("Run only in the disposable Windows verification VM (SHIFT_WINDOWS_MSI_QA=disposable-vm)".into());
    }
    windows::run(&app, &phase, tag.as_deref())
}

/// What each phase asks of the backend, and the proof printed for a package. Nothing here needs
/// Windows, so the example's tests run on every platform.
#[cfg(any(test, all(windows, target_arch = "x86_64")))]
mod plan {
    use std::io::Read;

    use artcraft_launcher_core::protocol::{BackendOptions, Command, VersionTrack};
    use artcraft_launcher_core::release::{Asset, Release};
    use sha2::{Digest, Sha256};

    /// The commands of one phase.
    pub struct Plan {
        /// Sent first, before the work.
        pub setup: Vec<Command>,
        /// The tag the backend must report for the app before `work` is sent.
        pub pinned: Option<String>,
        pub work: Command,
    }

    pub fn plan(app: &str, phase: &str, tag: Option<&str>) -> Result<Plan, String> {
        let app = app.to_owned();
        let plain = |work| Plan { setup: Vec::new(), pinned: None, work };
        Ok(match (phase, tag) {
            // The live catalog offers the newest reviewed release, so the ordinary Install would put
            // that one in. Pin `tag` and install it by name, as Choose version does.
            ("install", Some(tag)) => Plan {
                setup: vec![
                    Command::Configure(BackendOptions {
                        versions: [(app.clone(), VersionTrack::Pinned(tag.to_owned()))].into(),
                        ..Default::default()
                    }),
                    Command::CheckForUpdates { force: true },
                ],
                pinned: Some(tag.to_owned()),
                work: Command::InstallChosen { app, tag: tag.to_owned(), fallback: None },
            },
            // An update is the ordinary Install, as the Update button sends; the check afterwards
            // confirms it reached `tag`.
            ("update", Some(_)) => plain(Command::Install { app }),
            ("launch", None) => plain(Command::Launch { app, args: Vec::new() }),
            ("uninstall", None) => plain(Command::Uninstall { app }),
            _ => return Err("unknown verification phase".into()),
        })
    }

    /// The release cache the backend reads, with `release` as the repo's latest stable release and
    /// as its saved version list: a pinned `tag` is then read from it, not from GitHub's API, whose
    /// anonymous quota the VM's address spends quickly.
    pub fn release_cache(repo: &str, release: &Release, now: i64) -> serde_json::Value {
        serde_json::json!({
            "entries": {repo: {"release": release, "etag": null, "prereleases": false, "fetched_at": now}},
            "versions": {repo: [now, [release]]},
        })
    }

    /// The proof line for the package the backend installed, with the size and SHA-256 measured
    /// on it. `package` is `None` when the downloaded file couldn't be opened while it was there.
    pub fn verified(release: &Release, asset: &Asset, package: Option<impl Read>) -> Result<String, String> {
        let mut package = package.ok_or("the downloaded package could not be opened to measure it")?;
        let mut hasher = Sha256::new();
        let bytes = std::io::copy(&mut package, &mut hasher).map_err(|error| format!("couldn't read the downloaded package ({error})"))?;
        let digest: String = hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
        if bytes != asset.size || asset.sha256.as_deref() != Some(digest.as_str()) {
            return Err(format!("downloaded package differs from the reviewed one: bytes={bytes} sha256={digest}"));
        }
        Ok(format!("VERIFIED {} {} bytes={bytes} sha256={digest}", asset.name, release.tag))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn installing_an_older_release_pins_it_and_installs_it_by_name() -> Result<(), String> {
            let plan = plan("gridcraft", "install", Some("v0.19.1"))?;
            let pinned = VersionTrack::Pinned("v0.19.1".into());
            assert!(
                plan.setup.iter().any(|command| matches!(command, Command::Configure(options) if options.versions.get("gridcraft") == Some(&pinned))),
                "the requested release must be pinned before installing"
            );
            assert_eq!(plan.pinned.as_deref(), Some("v0.19.1"));
            assert!(
                matches!(&plan.work, Command::InstallChosen { app, tag, fallback: None } if app == "gridcraft" && tag == "v0.19.1"),
                "the ordinary Install follows the newest release, not the requested one"
            );
            Ok(())
        }

        #[test]
        fn a_pinned_release_is_read_from_the_seeded_cache_without_asking_github() -> Result<(), String> {
            use artcraft_launcher_core::protocol::{LatestRelease, Source};
            use artcraft_launcher_core::release::ReleaseQuery;
            use artcraft_launcher_native::source::{GitHubSource, ReleaseSource};
            // A repository GitHub doesn't have: only the seeded cache can answer for it.
            let repo = "shiftanything-qa/no-such-repository";
            let app = artcraft_launcher_core::CraftApp::by_id("ksnip").ok_or("ksnip is in the catalog")?;
            let release = Release { tag: "v1.10.0".into(), version: artcraft_launcher_core::version::parse("1.10.0"), ..Default::default() };
            let dir = tempfile::tempdir().map_err(|error| error.to_string())?;
            let path = dir.path().join("release-cache.json");
            let cache = serde_json::to_vec(&release_cache(repo, &release, artcraft_launcher_native::now())).map_err(|error| error.to_string())?;
            std::fs::write(&path, cache).map_err(|error| error.to_string())?;
            let source = GitHubSource::new(artcraft_launcher_native::http::Http::new()?, path);
            let answer = source.chosen(&ReleaseQuery::for_app(app, repo), &VersionTrack::Pinned("v1.10.0".into()));
            assert!(matches!(&answer.latest, LatestRelease::Found(found) if found.tag == "v1.10.0"), "{:?}", answer.latest);
            assert_eq!(answer.source, Source::Cache);
            Ok(())
        }

        #[test]
        fn the_proof_line_carries_what_was_measured_on_the_package() -> Result<(), String> {
            let package = b"stand-in for an official MSI".as_slice();
            let measured: String = Sha256::digest(package).iter().map(|byte| format!("{byte:02x}")).collect();
            let release = Release { tag: "v1.2.3".into(), ..Default::default() };
            let asset = |sha256: &str| Asset {
                name: "app-1.2.3-x64.msi".into(),
                size: package.len() as u64,
                sha256: Some(sha256.into()),
                ..Default::default()
            };
            let line = verified(&release, &asset(&measured), Some(package))?;
            assert!(line.contains(&format!("sha256={measured}")) && line.contains(&format!("bytes={}", package.len())), "{line}");
            // A recorded digest the file doesn't have, a missing file and a cut file are failures,
            // never a line that repeats the release digest.
            let other = "0".repeat(64);
            assert!(verified(&release, &asset(&other), Some(package)).is_err());
            assert!(verified(&release, &asset(&measured), None::<&[u8]>).is_err());
            assert!(verified(&release, &asset(&measured), Some(&package[1..])).is_err());
            Ok(())
        }
    }
}

#[cfg(all(windows, target_arch = "x86_64"))]
mod windows {
    use std::time::{Duration, Instant};

    use artcraft_launcher_core::platform::pick_asset;
    use artcraft_launcher_core::protocol::{Backend, Event, JobPhase, LatestRelease};
    use artcraft_launcher_core::release::{
        Asset, Release, parse_github_release, reviewed_windows_msi_repo, reviewed_windows_setup_repo, reviewed_windows_zip_repo,
    };
    use artcraft_launcher_core::{Arch, CraftApp, Installed, Os, PackageKind, Platform};
    use artcraft_launcher_native::{NativeBackend, http, install, paths};

    const PLATFORM: Platform = Platform { os: Os::Windows, arch: Arch::X64 };

    /// The repository of the app's reviewed Windows MSI, or else of its reviewed portable ZIP (the table, or one of the four
    /// apps whose ZIP rule is its own function: Kopia, Cutter, Material Maker and Godot), or of its reviewed setup program.
    fn reviewed_repo(id: &str) -> Option<&'static str> {
        use artcraft_launcher_core::curated::{CUTTER, GODOT, GODOT_RELEASES_REPO, KOPIA, MATERIAL_MAKER};
        reviewed_windows_msi_repo(id).or_else(|| reviewed_windows_zip_repo(id)).or_else(|| reviewed_windows_setup_repo(id)).or_else(|| match id {
            id if id == GODOT.id => Some(GODOT_RELEASES_REPO),
            id if [KOPIA.id, CUTTER.id, MATERIAL_MAKER.id].contains(&id) => CraftApp::by_id(id).map(|app| app.repo),
            _ => None,
        })
    }

    fn app_by_id(id: &str) -> Result<&'static CraftApp, String> {
        CraftApp::by_id(id).ok_or_else(|| format!("unknown app {id}"))
    }

    /// The official release `tag` and the one reviewed x64 MSI the platform rules select from it.
    fn reviewed_release(app: &CraftApp, tag: &str) -> Result<(Release, Asset), String> {
        let repo = reviewed_repo(app.id).ok_or("app has no reviewed Windows MSI or ZIP recipe")?;
        // The GitHub API answer for this tag, fetched by the host when the VM's anonymous quota is spent.
        let saved = std::env::var_os("SHIFT_WINDOWS_MSI_RELEASES")
            .map(|dir| std::path::PathBuf::from(dir).join(format!("{}-{}.json", app.id, url_segment(tag))))
            .filter(|path| path.is_file());
        let body = match saved {
            Some(path) => {
                println!("RELEASE_JSON {}", path.display());
                std::fs::read_to_string(path).map_err(|error| error.to_string())?
            }
            None => {
                let url = format!("https://api.github.com/repos/{repo}/releases/tags/{}", url_segment(tag));
                http::Http::new()?.get_text(&url)?.ok_or("missing official release body")?
            }
        };
        let release = parse_github_release(&body, repo)?;
        let stems: Vec<_> = app.stems().collect();
        let (asset, kind) = pick_asset(&release, &stems, PLATFORM, &[PackageKind::Msi, PackageKind::PortableZip, PackageKind::SetupExe])
            .ok_or("release has no reviewed x64 MSI, ZIP or setup program")?;
        if release.tag != tag
            || release.prerelease
            || !matches!(kind, PackageKind::Msi | PackageKind::PortableZip | PackageKind::SetupExe)
            || asset.sha256.is_none()
        {
            return Err(format!("official release metadata differs from the reviewed MSI: {} {}", release.tag, asset.name));
        }
        println!("OFFICIAL {} bytes={} sha256={}", asset.url, asset.size, asset.sha256.as_deref().unwrap_or_default());
        let asset = asset.clone();
        Ok((release, asset))
    }

    fn url_segment(tag: &str) -> String {
        tag.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
    }

    /// Cache the official release so the ordinary Install command selects it, and save it as the
    /// app's version list, which a pinned `tag` is then read from instead of GitHub's API.
    fn seed(paths: &paths::Paths, repo: &str, release: &Release) -> Result<(), String> {
        let cache = crate::plan::release_cache(repo, release, artcraft_launcher_native::now());
        paths::write_atomic(&paths.release_cache(), &serde_json::to_vec(&cache).map_err(|error| error.to_string())?)
    }

    fn wait_for<T>(backend: &mut NativeBackend, limit: Duration, mut read: impl FnMut(Event) -> Option<T>) -> Result<T, String> {
        let end = Instant::now() + limit;
        while Instant::now() < end {
            if let Some(result) = backend.poll().into_iter().find_map(&mut read) {
                return Ok(result);
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        Err("timed out waiting for a backend event".into())
    }

    fn detected(app: &str) -> Result<Option<Installed>, String> {
        let mut backend = NativeBackend::new(|| {});
        let id = app.to_owned();
        wait_for(&mut backend, Duration::from_secs(40), |event| match event {
            Event::Detected { app, installed } if app == id => Some(installed),
            _ => None,
        })
    }

    fn describe(installed: &Option<Installed>) -> String {
        match installed {
            Some(found) => format!(
                "version={} source={:?} location={} package={}",
                found.version.as_ref().map(ToString::to_string).unwrap_or_default(),
                found.source,
                found.location,
                found.package.as_deref().unwrap_or_default()
            ),
            None => "none".into(),
        }
    }

    pub fn run(id: &str, phase: &str, tag: Option<&str>) -> Result<(), String> {
        let app = app_by_id(id)?;
        let paths = paths::Paths::new()?;
        let before = detected(id)?;
        println!("BEFORE {}", describe(&before));
        if (phase, tag) == ("detect", None) {
            return Ok(());
        }
        let plan = crate::plan::plan(id, phase, tag)?;
        let target = match tag {
            Some(tag) => {
                let (release, asset) = reviewed_release(app, tag)?;
                let repo = reviewed_repo(id).ok_or("no reviewed repository")?;
                seed(&paths, repo, &release)?;
                Some((release, asset))
            }
            None => None,
        };
        match phase {
            "install" if before.is_some() => return Err("install needs an empty machine".into()),
            "update"
                if before.is_none()
                    || before.as_ref().and_then(|found| found.version.as_ref())
                        >= target.as_ref().and_then(|(release, _)| release.version.as_ref()) =>
            {
                return Err("update needs an older installed copy".into());
            }
            "launch" | "uninstall" if before.is_none() => return Err("nothing installed".into()),
            _ => {}
        }
        let started = Instant::now();
        let mut backend = NativeBackend::new(|| {});
        let _ = wait_for(&mut backend, Duration::from_secs(40), |event| matches!(&event, Event::Detected { app, .. } if app == id).then_some(()));
        for command in plan.setup {
            backend.send(command);
        }
        if let Some(tag) = &plan.pinned {
            // InstallChosen refuses a release the backend hasn't read yet, so wait for it.
            let mut other = None;
            let pinned = wait_for(&mut backend, Duration::from_secs(120), |event| match event {
                Event::Latest { app, latest: LatestRelease::Found(release), from } if app == id && release.tag == *tag => {
                    println!("PINNED {} from {from:?}", release.tag);
                    Some(())
                }
                Event::Latest { app, latest, .. } if app == id => {
                    other = Some(latest);
                    None
                }
                _ => None,
            });
            pinned.map_err(|error| format!("pinned release {tag} never arrived: {error}; the backend said {other:?}"))?;
        }
        backend.send(plan.work);
        let mut transferred = None;
        // Opened once the download is complete (verifying, or installing when it was already
        // here): a successful install deletes the download, and an open file can still be read.
        let mut package = None;
        let owned = id.to_owned();
        // Packages over a gigabyte can take longer than 15 minutes to download inside the VM.
        let limit = std::env::var("SHIFT_WINDOWS_MSI_JOB_SECS").ok().and_then(|secs| secs.parse().ok()).unwrap_or(900);
        let result = wait_for(&mut backend, Duration::from_secs(limit), |event| match event {
            Event::Progress { app, phase: JobPhase::Downloading { done, total } } if app == owned && done == total => {
                transferred = Some(total);
                None
            }
            Event::Progress { app, phase: JobPhase::Verifying | JobPhase::Installing } if app == owned => {
                if package.is_none()
                    && let Some((_, asset)) = &target
                {
                    package = std::fs::File::open(install::download_path(&paths, asset)).ok();
                }
                None
            }
            Event::JobFinished { app, result } if app == owned => Some(result),
            Event::Notice { app, result } if app == owned && phase == "launch" => Some(result),
            Event::Occupied { app, path } if app == owned => Some(Err(format!("occupied: {path}"))),
            _ => None,
        })?;
        let seconds = started.elapsed().as_secs_f64();
        let result = result.map_err(|error| format!("{phase} failed after {seconds:.1}s: {error}"))?;
        if phase == "launch" {
            println!("PASS launch {seconds:.1}s: {result}");
            return Ok(());
        }
        let after = detected(id)?;
        println!("AFTER {}", describe(&after));
        match (&target, &after) {
            (Some((release, asset)), Some(found)) => {
                if found.version.as_ref() != release.version.as_ref() || transferred.is_some_and(|bytes| bytes != asset.size) {
                    return Err(format!("installed copy differs from the official package: transferred={transferred:?}"));
                }
                println!("{}", crate::plan::verified(release, asset, package)?);
            }
            (None, None) if phase == "uninstall" => {}
            _ => return Err(format!("unexpected state after {phase}")),
        }
        println!("PASS {phase} {seconds:.1}s: {result}");
        Ok(())
    }
}
