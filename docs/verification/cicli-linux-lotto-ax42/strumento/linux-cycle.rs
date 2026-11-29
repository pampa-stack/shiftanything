//! Native lifecycle probe for the AX42 Linux lot: install the previous release, update to the new one,
//! open both, remove, through the launcher's own recipe gate and `NativeBackend::new` (the system
//! backend: unlike the isolated profile it reads dpkg, and a `.deb` installs through `pkexec`).
//! It must run in the disposable guest (`hostname` = shift-launcher-qa, marker file in `$HOME`).
//!
//! Copy of `origin/f/cicli-linux-lotto-29nov:…/strumento/lotto-appimage.rs` with: the package kind
//! chosen per app (`.deb` or AppImage), the system backend, and the three digest sources compared
//! (the launcher's, `sha256sum` of a separate download, GitHub's own `digest`). Release JSON of the
//! two versions sits next to the profile as `<id>-old.json`, `<id>-new.json`, with `old.sha256`,
//! `new.sha256` (`<id>-` prefixed too). Build it as `crates/native/src/bin/linux-cycle.rs`.
use std::path::Path;
use std::time::{Duration, Instant};

use artcraft_launcher_core::platform::pick_asset;
use artcraft_launcher_core::protocol::{Backend, Command, Event};
use artcraft_launcher_core::release::{Release, parse_github_release};
use artcraft_launcher_core::{CraftApp, InstallSource, PackageKind, Platform};
use artcraft_launcher_native::{NativeBackend, http, manifest::Manifest, paths};

fn body_of(app: &CraftApp, root: &Path, which: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(format!("{}-{which}.json", app.id))).map_err(|err| err.to_string())
}

fn release(app: &CraftApp, root: &Path, which: &str) -> Result<(Release, String, u64, String, PackageKind), String> {
    let body = body_of(app, root, which)?;
    let release = parse_github_release(&body, app.repo)?;
    let host = Platform::current().ok_or("missing current platform")?;
    let (asset, kind) =
        pick_asset(&release, &[app.id], host, &[PackageKind::Deb, PackageKind::AppImage]).ok_or("recipe rejected every published package")?;
    if release.prerelease {
        return Err(format!("{} is a pre-release", release.tag));
    }
    let sha = asset.sha256.clone().ok_or("the launcher has no digest for this file")?;
    let measured = std::fs::read_to_string(root.join(format!("{which}.sha256"))).map_err(|err| err.to_string())?;
    let measured = measured.split_whitespace().next().unwrap_or_default().to_ascii_lowercase();
    if measured != sha {
        return Err(format!("launcher digest {sha} differs from sha256sum of the downloaded file {measured}"));
    }
    let value: serde_json::Value = serde_json::from_str(&body).map_err(|err| err.to_string())?;
    let github = value["assets"].as_array().and_then(|assets| assets.iter().find(|a| a["name"] == asset.name)).and_then(|a| a["digest"].as_str());
    if let Some(github) = github
        && github.strip_prefix("sha256:") != Some(sha.as_str())
    {
        return Err(format!("GitHub digest {github} differs from {sha}"));
    }
    println!("DIGESTS launcher=sha256sum{} {sha}", if github.is_some() { "=github" } else { " (GitHub publishes none)" });
    println!("OFFICIAL {} {kind:?} {} bytes={} sha256={sha}", release.tag, asset.url, asset.size);
    let (name, size) = (asset.name.clone(), asset.size);
    Ok((release, name, size, sha, kind))
}

fn seed_cache(app: &CraftApp, paths: &paths::Paths, release: &Release) -> Result<(), String> {
    let cache = serde_json::json!({"entries": {app.repo: {
        "release": release, "etag": null, "prereleases": false, "fetched_at": artcraft_launcher_native::now()
    }}});
    paths::write_atomic(&paths.release_cache(), &serde_json::to_vec(&cache).map_err(|err| err.to_string())?)
}

fn poll<T>(backend: &mut NativeBackend, limit: Duration, mut read: impl FnMut(Event) -> Option<T>) -> Result<T, String> {
    let end = Instant::now() + limit;
    while Instant::now() < end {
        if let Some(value) = backend.poll().into_iter().find_map(&mut read) {
            return Ok(value);
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    Err("timed out waiting for backend event".to_string())
}

fn dpkg_version(package: &str) -> Option<String> {
    let out = std::process::Command::new("dpkg-query").args(["-W", "-f", "${db:Status-Status} ${Version}", package]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    text.strip_prefix("installed ").map(str::to_string)
}

fn main() -> Result<(), String> {
    let home = std::path::PathBuf::from(std::env::var("HOME").map_err(|err| err.to_string())?);
    if !home.join(".shift-ax42-cycle-proof").is_file() {
        return Err("need the disposable guest profile".into());
    }
    let root = home.join("proof");
    let args: Vec<String> = std::env::args().collect();
    let app = args.get(1).and_then(|id| CraftApp::by_id(id)).ok_or("unknown proof app")?;
    let phase = args.get(2).ok_or("missing phase")?.as_str();
    let paths = paths::Paths::new()?;
    let after = match phase {
        "install" | "refuse-install" => Some(release(app, &root, "old")?),
        "update" | "refuse-update" => Some(release(app, &root, "new")?),
        "open-old" | "open-new" | "remove" => None,
        _ => return Err("unknown phase".into()),
    };
    if let Some((release, ..)) = &after {
        seed_cache(app, &paths, release)?;
    }
    let deb = artcraft_launcher_core::linux_lot::recipe_of(app.id, app.repo).filter(|recipe| recipe.kind == PackageKind::Deb);
    let mut backend = NativeBackend::new(|| {});
    backend.send(Command::Detect);
    let before = poll(&mut backend, Duration::from_secs(90), |event| match event {
        Event::Detected { app: id, installed } if id == app.id => Some(installed),
        _ => None,
    })?;
    let label = |which| release(app, &root, which).map(|(release, ..)| release.version_label());
    let expected = match phase {
        "install" | "refuse-install" => None,
        "update" | "open-old" | "refuse-update" => Some(label("old")?),
        _ => Some(label("new")?),
    };
    let detected = before.as_ref().and_then(|installed| installed.version.as_ref()).map(artcraft_launcher_core::version::label);
    if detected != expected {
        return Err(format!("unexpected detected state before {phase}: {before:?}"));
    }
    println!("DETECTED before {phase}: {:?} {:?}", detected, before.as_ref().map(|installed| (&installed.source, &installed.location)));
    let command = match phase {
        "open-old" | "open-new" => Command::Launch { app: app.id.into(), args: Vec::new() },
        "remove" => Command::Uninstall { app: app.id.into() },
        _ => Command::InstallExpected { apps: vec![app.id.into()], installed: phase.ends_with("update") },
    };
    let start = Instant::now();
    backend.send(command);
    let result = poll(&mut backend, Duration::from_secs(900), |event| match event {
        Event::JobFinished { app: id, result } if id == app.id => Some(result),
        _ => None,
    })?;
    let elapsed = start.elapsed().as_millis();
    if phase.starts_with("refuse") {
        // The system refused the permission (polkit says no): the job must end as an error, the app must be
        // exactly as before (not installed, or still the old version) and no success may be reported.
        let error = result.as_ref().err().ok_or("a refused install ended as a success")?;
        backend.send(Command::Detect);
        let now = poll(&mut backend, Duration::from_secs(90), |event| match event {
            Event::Detected { app: id, installed } if id == app.id => Some(installed),
            _ => None,
        })?;
        let now = now.as_ref().and_then(|installed| installed.version.as_ref()).map(artcraft_launcher_core::version::label);
        if now != detected {
            return Err(format!("a refused {phase} changed the installed version from {detected:?} to {now:?}"));
        }
        println!("REFUSED {} {phase} {elapsed} ms still {now:?}: {error}", app.id);
        return Ok(());
    }
    let result = result?;
    backend.send(Command::Detect);
    let after_state = poll(&mut backend, Duration::from_secs(90), |event| match event {
        Event::Detected { app: id, installed } if id == app.id => Some(installed),
        _ => None,
    })?;
    if let Some((release, name, size, sha, kind)) = &after {
        let installed = after_state.as_ref().ok_or("the app is not detected after the install")?;
        println!("DETECTED after {phase}: {:?} {:?} {:?}", installed.version, installed.source, installed.location);
        if installed.version != release.version {
            return Err(format!("detected {:?} after {phase}, expected {}", installed.version, release.version_label()));
        }
        match kind {
            PackageKind::Deb => {
                let recipe = deb.ok_or("no Debian recipe")?;
                let version = dpkg_version(recipe.package).ok_or("dpkg does not list the package as installed")?;
                if installed.source != InstallSource::Deb || artcraft_launcher_core::version::parse_package(&version) != release.version {
                    return Err(format!("dpkg says {version}, the launcher {:?}", installed.version));
                }
                let binary = Path::new("/usr/bin").join(recipe.executable);
                if !binary.is_file() || installed.location != binary.display().to_string() {
                    return Err(format!("{} missing or not the detected location {}", binary.display(), installed.location));
                }
                println!("DPKG {} {version} {name} bytes={size} sha256={sha}", recipe.package);
            }
            PackageKind::AppImage => {
                let manifest = Manifest::load(&paths.manifest());
                let record = manifest.apps.get(app.id).ok_or("AppImage missing from the manifest")?;
                let desktop = home.join(format!(".local/share/applications/{}.desktop", app.linux_desktop_id()));
                if record.version != release.version_label()
                    || record.kind != PackageKind::AppImage
                    || record.needs_root
                    || record.path != home.join("Applications").join(name)
                    || record.path.metadata().map_err(|err| err.to_string())?.len() != *size
                    || http::sha256_file(&record.path)? != *sha
                    || !record.files.contains(&desktop)
                    || installed.source != InstallSource::Launcher && installed.source != InstallSource::AppImage
                {
                    return Err(format!("unexpected AppImage record: {record:?} / {installed:?}"));
                }
                println!("FILE {} version={} bytes={size} sha256={sha}", record.path.display(), record.version);
            }
            other => return Err(format!("unsupported kind {other:?}")),
        }
    }
    if phase == "remove" {
        if after_state.is_some() {
            return Err("removed app is still detected".into());
        }
        let manifest = Manifest::load(&paths.manifest());
        let desktop = home.join(format!(".local/share/applications/{}.desktop", app.linux_desktop_id()));
        if manifest.apps.contains_key(app.id) || desktop.exists() {
            return Err("removed app left a launcher manifest entry or desktop entry".into());
        }
        if before.as_ref().is_some_and(|installed| installed.location != "/usr/bin" && Path::new(&installed.location).starts_with(home.join("Applications")) && Path::new(&installed.location).exists()) {
            return Err("previous AppImage still exists".into());
        }
        if let Some(recipe) = deb
            && (dpkg_version(recipe.package).is_some() || Path::new("/usr/bin").join(recipe.executable).exists())
        {
            return Err("removed package still installed or its program still there".into());
        }
    }
    println!("PASS {} {phase} {elapsed} ms {result:?}", app.id);
    Ok(())
}
