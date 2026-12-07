//! Native lifecycle probe for issues #105 and #104 on Apple Silicon, copied from the #89 one
//! (docs/verification/nuovo-ciclo-89/macos/shift89-cycle.rs): install the previous release, update
//! with a plain check (no chosen version), open it and remove it, through the launcher's backend.
//! Build it from a scratch checkout as `crates/native/src/bin/shift105-cycle.rs`.
use artcraft_launcher_core::platform::pick_asset;
use artcraft_launcher_core::protocol::{Backend, BackendOptions, Command, Event, InstallLocations, JobPhase, LatestRelease, Origin, VersionTrack};
use artcraft_launcher_core::{Arch, CraftApp, Os, Platform, release::Release};
use artcraft_launcher_native::{NativeBackend, manifest::Manifest, paths};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const APPS: [&str; 2] = ["openclaw", "gridcraft"];

struct Package<'a> {
    tag: &'a str,
    name: &'a str,
    size: u64,
    digest: &'a str,
    url: &'a str,
}

impl<'a> Package<'a> {
    fn parse(line: &'a str) -> Result<Self, String> {
        let [tag, name, size, digest, url] = line.split('\t').collect::<Vec<_>>().try_into().map_err(|_| "wrong official release metadata")?;
        Ok(Self { tag, name, size: size.parse().map_err(|_| "invalid official package size")?, digest, url })
    }

    fn version(&self, app: &CraftApp) -> Result<String, String> {
        let version = artcraft_launcher_core::release::release_tag_version(app.repo, self.tag).ok_or("tag without a version")?;
        Ok(artcraft_launcher_core::version::label(&version))
    }

    fn assert_release(&self, app: &CraftApp, release: &Release) -> Result<(), String> {
        let platform = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let (asset, kind) = pick_asset(release, &[app.id], platform, &[app.mac_package_kind()])
            .ok_or_else(|| format!("no selectable Apple Silicon package in {}, expected {}", release.tag, self.tag))?;
        if release.tag != self.tag
            || release.version_label() != self.version(app)?
            || asset.name != self.name
            || asset.url != self.url
            || asset.size != self.size
            || asset.sha256.as_deref() != Some(self.digest)
        {
            return Err(format!(
                "unexpected official package {asset:?} in {}; expected {} {} {} {}",
                release.tag, self.tag, self.name, self.size, self.digest
            ));
        }
        println!("PASS OFFICIAL {} {kind:?} {} {} {}", self.tag, asset.url, self.size, self.digest);
        Ok(())
    }
}

fn wait_for<T>(backend: &mut NativeBackend, mut pick: impl FnMut(Event) -> Option<T>) -> Result<T, String> {
    let deadline = Instant::now() + Duration::from_secs(900);
    while Instant::now() < deadline {
        if let Some(result) = backend.poll().into_iter().find_map(&mut pick) {
            return Ok(result);
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    Err("timed out waiting for native event".into())
}

fn native_release(backend: &mut NativeBackend, id: &str) -> Result<Release, String> {
    let latest = wait_for(backend, |event| match event {
        Event::Latest { app, latest, from } if app == id => {
            println!("NATIVE ORIGIN {id} {from:?}");
            matches!(from, Origin::GitHub | Origin::ArtCraftApi).then_some(latest)
        }
        _ => None,
    })?;
    match latest {
        LatestRelease::Found(release) => Ok(release),
        failure => Err(format!("official release unavailable: {failure:?}")),
    }
}

fn assert_marker(home: &Path) -> Result<(), String> {
    if std::fs::read(home.join("synthetic-user-data.txt")).map_err(|error| error.to_string())? != b"synthetic user data\n" {
        return Err("synthetic user data changed".into());
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let [id, phase] = args.as_slice() else { return Err("expected recipe and phase".into()) };
    let app = CraftApp::by_id(id).ok_or("no native recipe")?;
    let home = PathBuf::from(std::env::var_os("HOME").ok_or("HOME missing")?).canonicalize().map_err(|error| error.to_string())?;
    let root = home.parent().ok_or("no proof scratch path")?;
    if root.file_name().and_then(|name| name.to_str()) != Some("proof")
        || root.parent().and_then(|parent| parent.file_name()).and_then(|name| name.to_str()) != Some("shift-105-104")
        || !root.join(".shift-owned").is_file()
        || !home.join(".shift89-cycle").is_file()
        || !APPS.contains(&app.id)
        || app.mac_team.is_none()
    {
        return Err("run only in a disposable proof profile".into());
    }
    assert_marker(&home)?;
    let metadata = std::fs::read_to_string(root.join(format!("{id}.tsv"))).map_err(|error| error.to_string())?;
    let [before, after] =
        metadata.lines().map(Package::parse).collect::<Result<Vec<_>, _>>()?.try_into().map_err(|_| "expected two official packages")?;
    let start = Instant::now();
    let applications = home.join("Applications");
    let paths = paths::Paths::new()?;
    let mut backend = NativeBackend::new_isolated_macos_profile(|| {})?;
    let configure = |versions| {
        Command::Configure(BackendOptions {
            install_locations: InstallLocations { root: Some(applications.display().to_string()), ..Default::default() },
            versions,
            simultaneous_downloads: 1,
            ..Default::default()
        })
    };
    backend.send(configure(Default::default()));
    backend.send(Command::Detect);
    let installed = wait_for(&mut backend, |event| match event {
        Event::Detected { app, installed } if app == *id => Some(installed),
        _ => None,
    })?;
    let initial = installed.as_ref().and_then(|installed| installed.version.as_ref()).map(artcraft_launcher_core::version::label);
    let record_path = Manifest::load(&paths.manifest()).apps.get(id).map(|record| record.path.clone());

    if phase == "open" {
        if initial.as_deref() != Some(after.version(app)?.as_str()) {
            return Err(format!("open expects {} installed, found {initial:?}", after.version(app)?));
        }
        // Optional launch arguments, one per line, forwarded as the app's own command line.
        let launch_args = std::env::var("SHIFT89_LAUNCH_ARGS").map(|args| args.lines().map(str::to_string).collect()).unwrap_or_default();
        backend.send(Command::Launch { app: id.clone(), args: launch_args });
        let result = wait_for(&mut backend, |event| match event {
            Event::JobFinished { app, result } if app == *id => Some(result),
            _ => None,
        })??;
        assert_marker(&home)?;
        println!("PASS NATIVE {id} open: {result}; bundle={}", record_path.map(|p| p.display().to_string()).unwrap_or_default());
        return Ok(());
    }

    let expected = match (phase.as_str(), initial.as_deref()) {
        ("install", None) => {
            backend.send(Command::ListVersions { app: id.clone() });
            let versions = wait_for(&mut backend, |event| match event {
                Event::Versions { app, result } if app == *id => Some(result),
                _ => None,
            })??;
            for expected in [&before, &after] {
                let release =
                    versions.iter().find(|release| release.tag == expected.tag).ok_or_else(|| format!("official tag {} missing", expected.tag))?;
                expected.assert_release(app, release)?;
            }
            backend.send(configure([(id.clone(), VersionTrack::Pinned(before.tag.into()))].into()));
            before.assert_release(app, &native_release(&mut backend, id)?)?;
            backend.send(Command::InstallChosen { app: id.clone(), tag: before.tag.into(), fallback: None });
            Some(before)
        }
        ("update", Some(tag)) if tag == before.version(app)? => {
            if std::env::var("SHIFT89_PIN_UPDATE").is_ok_and(|pin| pin == "1") {
                println!("PIN UPDATE {id} to {}", after.tag);
                // A newer release than the reviewed one is out (see the README): choose the
                // reviewed release over the installed copy, as Choose version does.
                backend.send(Command::ListVersions { app: id.clone() });
                wait_for(&mut backend, |event| match event {
                    Event::Versions { app, result } if app == *id => Some(result),
                    _ => None,
                })??;
                backend.send(configure([(id.clone(), VersionTrack::Pinned(after.tag.into()))].into()));
                after.assert_release(app, &native_release(&mut backend, id)?)?;
                backend.send(Command::InstallChosen { app: id.clone(), tag: after.tag.into(), fallback: None });
            } else {
                backend.send(Command::CheckForUpdates { force: true });
                let offered = native_release(&mut backend, id)?;
                println!("OFFERED {} newer_without_package={:?}", offered.tag, offered.newer_without_package);
                after.assert_release(app, &offered)?;
                backend.send(Command::InstallExpected { apps: vec![id.clone()], installed: true });
            }
            Some(after)
        }
        ("remove", Some(tag)) if tag == after.version(app)? => {
            backend.send(Command::Uninstall { app: id.clone() });
            None
        }
        // Magpie updates itself while it is open: the launcher removes the copy it finds.
        ("remove", Some(tag))
            if id == "magpie"
                && artcraft_launcher_core::version::parse(tag) > artcraft_launcher_core::version::parse(&after.version(app)?) =>
        {
            println!("SELF-UPDATED {id} to {tag} while open");
            backend.send(Command::Uninstall { app: id.clone() });
            None
        }
        _ => return Err(format!("unexpected proof phase {phase} at {initial:?}")),
    };
    let mut package_bytes = 0;
    let result = wait_for(&mut backend, |event| match event {
        Event::Progress { app, phase: JobPhase::Downloading { done, .. } } if app == *id => {
            package_bytes = package_bytes.max(done);
            None
        }
        Event::JobFinished { app, result } if app == *id => Some(result),
        _ => None,
    })??;
    let manifest = Manifest::load(&paths.manifest());
    if let Some(package) = expected {
        let record = manifest.apps.get(id).ok_or("missing native receipt")?;
        if package_bytes != package.size
            || record.version != package.version(app)?
            || record.kind != app.mac_package_kind()
            || !record.path.starts_with(&applications)
            || !record.path.is_dir()
        {
            return Err(format!("unexpected native receipt {record:?}, package_bytes {package_bytes}, expected {}", package.size));
        }
        println!("BUNDLE {}", record.path.display());
    } else {
        let gone = record_path.as_ref().is_some_and(|path| !path.exists());
        let trashed = record_path.as_ref().and_then(|path| path.file_name()).is_some_and(|name| home.join(".Trash").join(name).is_dir());
        if !gone || !trashed || manifest.apps.contains_key(id) {
            return Err("expected only the isolated Trash bundle and no native record".into());
        }
    }
    assert_marker(&home)?;
    println!("PASS NATIVE {id} {phase}: {result}; package_bytes={package_bytes}; elapsed={:.3}s", start.elapsed().as_secs_f64());
    Ok(())
}
