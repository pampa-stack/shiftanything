//! Drive the desktop backend through one install or removal of an app that has no recipe of its own on Windows x64 and goes by an
//! entry of the signed list (the automatic check, #208): the generic per-user install, in a disposable VM, as a normal user.
//!
//! `verify_windows_standard <id> detect` prints what the backend finds;
//! `verify_windows_standard <id> install` installs the package the entry names, the way the Install button does, and prints
//! what was installed; `verify_windows_standard <id> uninstall` removes it the way the Remove button does.
//! The entry (the JSON of one `auto-checked-platforms.json` windows/x64 entry) is read from `SHIFT_STANDARD_ENTRY`, and the
//! GitHub release of its tag (the API's answer, fetched by the host) from `SHIFT_STANDARD_RELEASE`.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[cfg(not(all(windows, target_arch = "x86_64")))]
fn main() {
    eprintln!("This verification example requires Windows x64.");
    std::process::exit(2);
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let id = args.next().ok_or("expected an app id")?;
    let phase = args.next().ok_or("expected detect, install or uninstall")?;
    if std::env::var_os("SHIFT_WINDOWS_MSI_QA").as_deref() != Some(std::ffi::OsStr::new("disposable-vm")) {
        return Err("Run only in the disposable Windows verification VM (SHIFT_WINDOWS_MSI_QA=disposable-vm)".into());
    }
    windows::run(&id, &phase)
}

#[cfg(all(windows, target_arch = "x86_64"))]
mod windows {
    use std::collections::BTreeMap;
    use std::time::{Duration, Instant};

    use artcraft_launcher_core::auto_check::{AutoCheck, AutoChecked};
    use artcraft_launcher_core::protocol::{Backend, Command, Event, JobPhase};
    use artcraft_launcher_core::release::parse_github_release;
    use artcraft_launcher_core::{Arch, CraftApp, Installed, Os, Platform};
    use artcraft_launcher_native::{NativeBackend, install, paths};
    use sha2::{Digest, Sha256};

    const PLATFORM: Platform = Platform { os: Os::Windows, arch: Arch::X64 };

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

    /// The signed list's entry for `id`, made the run's automatic checks the way the launcher does at start-up: the checks chosen
    /// once, then the recipes the list adds to the compiled ones.
    fn activate(id: &str) -> Result<AutoCheck, String> {
        let file = std::env::var_os("SHIFT_STANDARD_ENTRY").ok_or("SHIFT_STANDARD_ENTRY names the entry's JSON file")?;
        let entry: AutoCheck = serde_json::from_slice(&std::fs::read(file).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let auto: AutoChecked =
            BTreeMap::from([("windows".to_string(), BTreeMap::from([("x64".to_string(), BTreeMap::from([(id.to_string(), entry.clone())]))]))]);
        artcraft_launcher_core::auto_check::install(auto.clone());
        artcraft_launcher_core::standard::activate(&auto, PLATFORM);
        Ok(entry)
    }

    pub fn run(id: &str, phase: &str) -> Result<(), String> {
        let entry = activate(id)?;
        let app: &CraftApp =
            CraftApp::by_id(id).ok_or_else(|| format!("{id} has no recipe from the list: is its card in this build and its entry well formed?"))?;
        println!(
            "RECIPE {} repo={} entry: tag={} file={} kind={:?} bytes={} sha256={}",
            app.name, app.repo, entry.tag, entry.asset, entry.kind, entry.size, entry.sha256
        );
        let paths = paths::Paths::new()?;
        let before = detected(id)?;
        println!("BEFORE {}", describe(&before));
        if phase == "detect" {
            return Ok(());
        }
        match (phase, &before) {
            ("install", Some(_)) => return Err("install needs an empty machine".into()),
            ("uninstall", None) => return Err("nothing installed".into()),
            ("install" | "uninstall", _) => {}
            _ => return Err("expected detect, install or uninstall".into()),
        }
        // The release the entry was made from, as the host read it: the backend reads it from this cache, not from GitHub's API.
        let release = if phase == "install" {
            let file = std::env::var_os("SHIFT_STANDARD_RELEASE").ok_or("SHIFT_STANDARD_RELEASE names the release's JSON file")?;
            let body = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
            let release = parse_github_release(&body, app.release_repository())?;
            if release.tag != entry.tag {
                return Err(format!("the release is {} and the entry says {}", release.tag, entry.tag));
            }
            let now = artcraft_launcher_native::now();
            let cache = serde_json::json!({
                "entries": {app.release_repository(): {"release": release, "etag": null, "prereleases": false, "fetched_at": now}},
                "versions": {app.release_repository(): [now, [release.clone()]]},
            });
            paths::write_atomic(&paths.release_cache(), &serde_json::to_vec(&cache).map_err(|e| e.to_string())?)?;
            Some(release)
        } else {
            None
        };
        let started = Instant::now();
        let mut backend = NativeBackend::new(|| {});
        let _ = wait_for(&mut backend, Duration::from_secs(40), |event| matches!(&event, Event::Detected { app, .. } if app == id).then_some(()));
        let work = if phase == "install" { Command::Install { app: id.to_owned() } } else { Command::Uninstall { app: id.to_owned() } };
        backend.send(work);
        let owned = id.to_owned();
        let download = release.as_ref().and_then(|release| release.assets.iter().find(|asset| asset.name == entry.asset)).cloned();
        let mut package = None;
        let mut transferred = None;
        let limit = std::env::var("SHIFT_WINDOWS_MSI_JOB_SECS").ok().and_then(|secs| secs.parse().ok()).unwrap_or(900);
        let result = wait_for(&mut backend, Duration::from_secs(limit), |event| match event {
            Event::Progress { app, phase: JobPhase::Downloading { done, total } } if app == owned && done == total => {
                transferred = Some(total);
                None
            }
            // Opened once the download is complete: a successful install deletes it, and an open file can still be read.
            Event::Progress { app, phase: JobPhase::Verifying | JobPhase::Installing } if app == owned => {
                if package.is_none()
                    && let Some(asset) = &download
                {
                    package = std::fs::File::open(install::download_path(&paths, asset)).ok();
                }
                None
            }
            Event::JobFinished { app, result } if app == owned => Some(result),
            Event::Occupied { app, path } if app == owned => Some(Err(format!("occupied: {path}"))),
            _ => None,
        })?;
        let seconds = started.elapsed().as_secs_f64();
        let result = result.map_err(|error| format!("{phase} failed after {seconds:.1}s: {error}"))?;
        let after = detected(id)?;
        println!("AFTER {}", describe(&after));
        match (phase, &after) {
            ("install", Some(found)) => {
                if transferred.is_some_and(|bytes| bytes != entry.size) {
                    return Err(format!("transferred {transferred:?} bytes, the entry says {}", entry.size));
                }
                let mut file = package.ok_or("the downloaded package could not be opened to measure it")?;
                let mut hasher = Sha256::new();
                let bytes = std::io::copy(&mut file, &mut hasher).map_err(|e| e.to_string())?;
                let digest: String = hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
                if bytes != entry.size || digest != entry.sha256 {
                    return Err(format!("downloaded package differs from the entry: bytes={bytes} sha256={digest}"));
                }
                println!("VERIFIED {} {} bytes={bytes} sha256={digest}", entry.asset, entry.tag);
                println!("LOCATION_EXISTS {}", std::path::Path::new(&found.location).exists());
            }
            ("uninstall", None) => {}
            _ => return Err(format!("unexpected state after {phase}")),
        }
        println!("PASS {phase} {seconds:.1}s: {result}");
        Ok(())
    }
}
