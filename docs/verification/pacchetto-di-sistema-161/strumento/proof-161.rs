//! Live proof for #161 in the disposable guest (`hostname` = shift-launcher-qa, marker file in `$HOME`): what the
//! launcher's system backend (`NativeBackend::new`: it reads dpkg and apt, and a `.deb` installs through `pkexec`)
//! says and does about the Debian package of the same name that Ubuntu installed. Build it as
//! `crates/native/src/bin/proof-161.rs` in a tree where the Input Remapper recipe of the AX42 lot is put back
//! (`proof-tree.patch`): the recipe is not in the product.
//!
//! Phases: `detect` (what is installed and why it is left alone), `status` (what the window would offer for the
//! release `input-remapper-new.json` next to the profile), `install` (an update or install through the backend),
//! `remove`, `check` (a check for updates, which may adopt a copy that is a published release).
use std::time::{Duration, Instant};

use artcraft_launcher_core::protocol::{Backend, Command, Event, LatestRelease};
use artcraft_launcher_core::release::parse_github_release;
use artcraft_launcher_core::status::{Latest, status};
use artcraft_launcher_core::{CraftApp, Installed};
use artcraft_launcher_native::{NativeBackend, manifest::Manifest, paths};

/// Waits for an event `read` accepts. The events it skips are kept in `stash`, so a later question
/// (was `Installable` sent?) can still find them.
fn poll<T>(backend: &mut NativeBackend, stash: &mut Vec<Event>, limit: Duration, mut read: impl FnMut(Event) -> Option<T>) -> Result<T, String> {
    let end = Instant::now() + limit;
    while Instant::now() < end {
        for event in backend.poll() {
            match read(event.clone()) {
                Some(value) => return Ok(value),
                None => stash.push(event),
            }
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    Err("timed out waiting for backend event".to_string())
}

fn dpkg_state(package: &str) -> String {
    let out = std::process::Command::new("dpkg-query").args(["-W", "-f", "${db:Status-Status} ${Version}", package]).output();
    out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

fn describe(installed: &Option<Installed>) -> String {
    match installed {
        None => "not installed".into(),
        Some(i) => format!(
            "source={:?} version={:?} package={:?} externally_managed={} left_alone={:?}",
            i.source,
            i.version.as_ref().map(artcraft_launcher_core::version::label),
            i.package,
            i.externally_managed,
            i.left_alone
        ),
    }
}

fn main() -> Result<(), String> {
    let home = std::path::PathBuf::from(std::env::var("HOME").map_err(|err| err.to_string())?);
    if !home.join(".shift-ax42-cycle-proof").is_file() {
        return Err("need the disposable guest profile".into());
    }
    let args: Vec<String> = std::env::args().collect();
    let app = args.get(1).and_then(|id| CraftApp::by_id(id)).ok_or("unknown proof app")?;
    let phase = args.get(2).ok_or("missing phase")?.as_str();
    let package = args.get(3).map_or(app.id, String::as_str);
    let paths = paths::Paths::new()?;
    let mut backend = NativeBackend::new(|| {});
    let mut stash: Vec<Event> = Vec::new();

    if phase == "status" || phase == "install" {
        let body = std::fs::read_to_string(home.join("proof").join(format!("{}-new.json", app.id))).map_err(|err| err.to_string())?;
        let release = parse_github_release(&body, app.repo)?;
        let cache = serde_json::json!({"entries": {app.repo: {"release": release, "etag": null, "prereleases": false, "fetched_at": artcraft_launcher_native::now()}}});
        paths::write_atomic(&paths.release_cache(), &serde_json::to_vec(&cache).map_err(|err| err.to_string())?)?;
    }
    backend.send(Command::Detect);
    let mut installed = poll(&mut backend, &mut stash, Duration::from_secs(90), |event| match event {
        Event::Detected { app: id, installed } if id == app.id => Some(installed),
        _ => None,
    })?;
    println!("DETECTED before {phase}: {}", describe(&installed));
    println!("DPKG before {phase}: {}", dpkg_state(package));
    match phase {
        "detect" => {}
        "versions" => {
            // What the versions panel does: the published list of the app is asked for once and saved.
            backend.send(Command::ListVersions { app: app.id.into() });
            let list = poll(&mut backend, &mut stash, Duration::from_secs(120), |event| match event {
                Event::Versions { app: id, result } if id == app.id => Some(result),
                _ => None,
            })?;
            println!("VERSIONS {:?}", list.map(|releases| releases.iter().map(|r| r.tag.clone()).collect::<Vec<_>>()));
        }
        "check" => {
            // A check covers every app of the catalog, four at a time: this app's answer can come late. The
            // check may adopt the copy (a record is written and the copy detected again), so every `Detected`
            // the backend sends for it afterwards is printed, in order.
            backend.send(Command::CheckForUpdates { force: true });
            poll(&mut backend, &mut stash, Duration::from_secs(1500), |event| match event {
                Event::Latest { app: id, latest, .. } if id == app.id => Some(latest),
                _ => None,
            })?;
            std::thread::sleep(Duration::from_secs(5));
            stash.extend(backend.poll());
            for event in &stash {
                if let Event::Detected { app: id, installed } = event
                    && id == app.id
                {
                    println!("DETECTED during check: {}", describe(installed));
                }
            }
            println!("RECORD {:?}", Manifest::load(&paths.manifest()).system_packages.get(app.id));
        }
        "status" | "install" => {
            let sent = |events: &[Event]| {
                events.iter().rev().find_map(|event| match event {
                    Event::Installable { app: id, installable } if id == app.id => Some(*installable),
                    _ => None,
                })
            };
            let mut installable = sent(&stash);
            backend.send(Command::CheckForUpdates { force: false });
            let latest = poll(&mut backend, &mut stash, Duration::from_secs(60), |event| match event {
                Event::Latest { app: id, latest, .. } if id == app.id => Some(latest),
                _ => None,
            })?;
            installable = sent(&stash).or(installable);
            let LatestRelease::Found(release) = latest else { return Err("no release in the cache".into()) };
            let shown = status(installed.as_ref(), Latest::Found { version: release.version.as_ref(), has_asset: installable.unwrap_or(false) });
            println!("STATUS release={} installable={installable:?} window-offers={shown:?}", release.version_label());
            if phase == "install" {
                let start = Instant::now();
                backend.send(Command::InstallExpected { apps: vec![app.id.into()], installed: installed.is_some() });
                let result = poll(&mut backend, &mut stash, Duration::from_secs(600), |event| match event {
                    Event::JobFinished { app: id, result } if id == app.id => Some(result),
                    _ => None,
                })?;
                println!("JOB install {} ms: {result:?}", start.elapsed().as_millis());
                backend.send(Command::Detect);
                installed = poll(&mut backend, &mut stash, Duration::from_secs(90), |event| match event {
                    Event::Detected { app: id, installed } if id == app.id => Some(installed),
                    _ => None,
                })?;
                println!("DETECTED after install: {}", describe(&installed));
                println!("RECORD {:?}", Manifest::load(&paths.manifest()).system_packages.get(app.id));
            }
        }
        "remove" => {
            let start = Instant::now();
            backend.send(Command::Uninstall { app: app.id.into() });
            let result = poll(&mut backend, &mut stash, Duration::from_secs(600), |event| match event {
                Event::JobFinished { app: id, result } if id == app.id => Some(result),
                _ => None,
            })?;
            println!("JOB remove {} ms: {result:?}", start.elapsed().as_millis());
        }
        _ => return Err("unknown phase".into()),
    }
    println!("DPKG after {phase}: {}", dpkg_state(package));
    Ok(())
}
