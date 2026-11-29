//! Drive the desktop backend through one reviewed Windows x64 MSI lifecycle in a disposable VM.
//! Copy of `crates/native/examples/verify_windows_msi.rs` for issue #89: `install <tag>` pins that
//! release and installs it with `InstallChosen`, because the live catalog now offers the newest
//! reviewed release (GridCraft 0.20.0) instead of the one cached for the step.
//! Build it in the VM as `crates/native/examples/shift89_windows_msi.rs`.
//!
//! `verify_windows_msi <app> install <tag>` installs the reviewed MSI of `tag`,
//! `verify_windows_msi <app> update <tag>` updates the installed copy to the reviewed MSI of `tag`,
//! `verify_windows_msi <app> launch` opens the installed copy, `verify_windows_msi <app> uninstall` removes it,
//! and `verify_windows_msi <app> detect` prints what the backend finds.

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

#[cfg(all(windows, target_arch = "x86_64"))]
mod windows {
    use std::time::{Duration, Instant};

    use artcraft_launcher_core::platform::pick_asset;
    use artcraft_launcher_core::protocol::{Backend, BackendOptions, Command, Event, JobPhase, LatestRelease, VersionTrack};
    use artcraft_launcher_core::release::{Asset, Release, parse_github_release, reviewed_windows_msi_repo};
    use artcraft_launcher_core::{Arch, CraftApp, Installed, Os, PackageKind, Platform};
    use artcraft_launcher_native::{NativeBackend, http, install, paths};

    const PLATFORM: Platform = Platform { os: Os::Windows, arch: Arch::X64 };

    fn app_by_id(id: &str) -> Result<&'static CraftApp, String> {
        CraftApp::by_id(id).ok_or_else(|| format!("unknown app {id}"))
    }

    /// The official release `tag` and the one reviewed x64 MSI the platform rules select from it.
    fn reviewed_release(app: &CraftApp, tag: &str) -> Result<(Release, Asset), String> {
        let repo = reviewed_windows_msi_repo(app.id).ok_or("app has no reviewed Windows MSI recipe")?;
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
        let (asset, kind) = pick_asset(&release, &stems, PLATFORM, &[PackageKind::Msi]).ok_or("release has no reviewed x64 MSI")?;
        if release.tag != tag || release.prerelease || kind != PackageKind::Msi || asset.sha256.is_none() {
            return Err(format!("official release metadata differs from the reviewed MSI: {} {}", release.tag, asset.name));
        }
        println!("OFFICIAL {} bytes={} sha256={}", asset.url, asset.size, asset.sha256.as_deref().unwrap_or_default());
        let asset = asset.clone();
        Ok((release, asset))
    }

    fn url_segment(tag: &str) -> String {
        tag.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
    }

    /// Cache the official release so the ordinary Install command selects it.
    fn seed(paths: &paths::Paths, repo: &str, release: &Release) -> Result<(), String> {
        let cache = serde_json::json!({"entries": {repo: {
            "release": release, "etag": null, "prereleases": false, "fetched_at": artcraft_launcher_native::now()
        }}});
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
        let target = match (phase, tag) {
            ("install" | "update", Some(tag)) => {
                let (release, asset) = reviewed_release(app, tag)?;
                let repo = reviewed_windows_msi_repo(id).ok_or("no reviewed repository")?;
                seed(&paths, repo, &release)?;
                Some((release, asset))
            }
            ("launch" | "uninstall" | "detect", None) => None,
            _ => return Err("unknown verification phase".into()),
        };
        match phase {
            "install" if before.is_some() => return Err("install needs an empty machine".into()),
            "update"
                if before.as_ref().and_then(|found| found.version.as_ref()) >= target.as_ref().and_then(|(release, _)| release.version.as_ref()) =>
            {
                return Err("update needs an older installed copy".into());
            }
            "launch" | "uninstall" if before.is_none() => return Err("nothing installed".into()),
            "detect" => return Ok(()),
            _ => {}
        }
        let command = match phase {
            "launch" => Command::Launch { app: id.to_owned(), args: vec![] },
            "uninstall" => Command::Uninstall { app: id.to_owned() },
            "install" => Command::InstallChosen { app: id.to_owned(), tag: tag.unwrap_or_default().to_owned(), fallback: None },
            _ => Command::Install { app: id.to_owned() },
        };
        let started = Instant::now();
        let mut backend = NativeBackend::new(|| {});
        let _ = wait_for(&mut backend, Duration::from_secs(40), |event| matches!(&event, Event::Detected { app, .. } if app == id).then_some(()));
        if let ("install", Some(tag)) = (phase, tag) {
            // Pin the release and wait until the backend has read it, as Choose version does.
            let versions = [(id.to_owned(), VersionTrack::Pinned(tag.to_owned()))].into();
            backend.send(Command::Configure(BackendOptions { versions, ..Default::default() }));
            backend.send(Command::CheckForUpdates { force: true });
            let pinned = wait_for(&mut backend, Duration::from_secs(120), |event| match event {
                Event::Latest { app, latest: LatestRelease::Found(release), from } if app == id && release.tag == tag => {
                    println!("PINNED {} from {from:?}", release.tag);
                    Some(())
                }
                _ => None,
            });
            pinned.map_err(|error| format!("pinned release {tag} never arrived: {error}"))?;
        }
        backend.send(command);
        let mut transferred = None;
        let owned = id.to_owned();
        // Packages over a gigabyte can take longer than 15 minutes to download inside the VM.
        let limit = std::env::var("SHIFT_WINDOWS_MSI_JOB_SECS").ok().and_then(|secs| secs.parse().ok()).unwrap_or(900);
        let result = wait_for(&mut backend, Duration::from_secs(limit), |event| match event {
            Event::Progress { app, phase: JobPhase::Downloading { done, total } } if app == owned && done == total => {
                transferred = Some(total);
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
                let file = install::download_path(&paths, asset);
                let digest = if file.is_file() { Some(http::sha256_file(&file)?) } else { None };
                if found.version.as_ref() != release.version.as_ref() || transferred.is_some_and(|bytes| bytes != asset.size) {
                    return Err(format!("installed copy differs from the official package: transferred={transferred:?}"));
                }
                if let Some(digest) = digest
                    && Some(digest.as_str()) != asset.sha256.as_deref()
                {
                    return Err("downloaded package hash differs from the release digest".into());
                }
                println!("VERIFIED {} {} bytes={} sha256={}", asset.name, release.tag, asset.size, asset.sha256.as_deref().unwrap_or_default());
            }
            (None, None) if phase == "uninstall" => {}
            _ => return Err(format!("unexpected state after {phase}")),
        }
        println!("PASS {phase} {seconds:.1}s: {result}");
        Ok(())
    }
}
