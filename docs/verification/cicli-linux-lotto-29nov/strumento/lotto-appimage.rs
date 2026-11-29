//! Native AppImage lifecycle probe for the 29 November Linux lot: install the previous release,
//! update to the new one, open both, remove, through the launcher's own recipe gate. Copy of
//! `nuovo-ciclo-89/linux/shift89-appimage.rs` with three changes: any app id is accepted, the file
//! downloaded by the launcher is also compared with the SHA-256 that `run-ciclo.sh` computed with
//! `sha256sum` on a separate download (`old.sha256`, `new.sha256`) and with the digest in GitHub's
//! release JSON, and opening passes `--no-sandbox` (Chromium needs user namespaces, which the
//! container does not have). Build it as `crates/native/src/bin/lotto-appimage.rs`.
use std::path::Path;
use std::time::{Duration, Instant};

use artcraft_launcher_core::platform::pick_asset;
use artcraft_launcher_core::protocol::{Backend, Command, Event};
use artcraft_launcher_core::release::{Release, parse_github_release};
use artcraft_launcher_core::{CraftApp, PackageKind, Platform};
use artcraft_launcher_native::{NativeBackend, http, manifest::Manifest, paths};

fn body_of(app: &CraftApp, root: &Path, which: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(format!("{}-{which}.json", app.id))).map_err(|err| err.to_string())
}

fn release(app: &CraftApp, root: &Path, which: &str) -> Result<(Release, String, u64, String), String> {
    let body = body_of(app, root, which)?;
    let release = parse_github_release(&body, app.repo)?;
    let host = Platform::current().ok_or("missing current platform")?;
    let (asset, kind) = pick_asset(&release, &[app.id], host, &[PackageKind::AppImage]).ok_or("recipe rejected the published AppImage")?;
    if kind != PackageKind::AppImage || release.prerelease {
        return Err(format!("unexpected package {kind:?} in {}", release.tag));
    }
    let sha = asset.sha256.clone().ok_or("the launcher has no digest for this file")?;
    // Three sources must agree: the launcher's digest (receipt or GitHub), `sha256sum` of an
    // independent download, and what GitHub's own release JSON says when it says anything.
    let measured = std::fs::read_to_string(root.join(format!("{which}.sha256"))).map_err(|err| err.to_string())?;
    let measured = measured.split_whitespace().next().unwrap_or_default().to_ascii_lowercase();
    if measured != sha {
        return Err(format!("launcher digest {sha} differs from sha256sum of the downloaded file {measured}"));
    }
    let value: serde_json::Value = serde_json::from_str(&body_of(app, root, which)?).map_err(|err| err.to_string())?;
    let github = value["assets"].as_array().and_then(|assets| assets.iter().find(|a| a["name"] == asset.name)).and_then(|a| a["digest"].as_str());
    if let Some(github) = github
        && github.strip_prefix("sha256:") != Some(sha.as_str())
    {
        return Err(format!("GitHub digest {github} differs from {sha}"));
    }
    println!("DIGESTS launcher=sha256sum{} {sha}", if github.is_some() { "=github" } else { " (GitHub publishes none)" });
    println!("OFFICIAL {} {} bytes={} sha256={sha}", release.tag, asset.url, asset.size);
    let (name, size) = (asset.name.clone(), asset.size);
    Ok((release, name, size, sha))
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

fn main() -> Result<(), String> {
    let home = std::path::PathBuf::from(std::env::var("HOME").map_err(|err| err.to_string())?);
    if !home.join(".lotto-appimage-proof").is_file() {
        return Err("need a disposable Linux profile".into());
    }
    let root = home.parent().ok_or("no proof root")?.to_path_buf();
    let args: Vec<String> = std::env::args().collect();
    let app = args.get(1).and_then(|id| CraftApp::by_id(id)).ok_or("unknown proof app")?;
    let phase = args.get(2).ok_or("missing phase")?.as_str();
    let paths = paths::Paths::new()?;
    let after = match phase {
        "install" => Some(release(app, &root, "old")?),
        "update" => Some(release(app, &root, "new")?),
        "open-old" | "open-new" | "remove" => None,
        _ => return Err("unknown phase".into()),
    };
    if let Some((release, ..)) = &after {
        seed_cache(app, &paths, release)?;
    }
    let mut backend = NativeBackend::new_isolated_linux_profile(&home, || {})?;
    backend.send(Command::Detect);
    let before = poll(&mut backend, Duration::from_secs(60), |event| match event {
        Event::Detected { app: id, installed } if id == app.id => Some(installed),
        _ => None,
    })?;
    let label = |which| release(app, &root, which).map(|(release, ..)| release.version_label());
    let expected = match phase {
        "install" => None,
        "update" | "open-old" => Some(label("old")?),
        _ => Some(label("new")?),
    };
    let detected = before.as_ref().and_then(|installed| installed.version.as_ref()).map(artcraft_launcher_core::version::label);
    if detected != expected {
        return Err(format!("unexpected detected state before {phase}: {before:?}"));
    }
    let command = match phase {
        "open-old" | "open-new" => Command::Launch { app: app.id.into(), args: vec!["--no-sandbox".into()] },
        "remove" => Command::Uninstall { app: app.id.into() },
        _ => Command::InstallExpected { apps: vec![app.id.into()], installed: phase == "update" },
    };
    let start = Instant::now();
    backend.send(command);
    let result = poll(&mut backend, Duration::from_secs(1800), |event| match event {
        Event::JobFinished { app: id, result } if id == app.id => Some(result),
        _ => None,
    })??;
    let elapsed = start.elapsed().as_millis();
    let manifest = Manifest::load(&paths.manifest());
    let desktop_id = app.linux_desktop_id();
    let desktop = home.join(format!("data/applications/{desktop_id}.desktop"));
    if let Some((release, name, size, sha)) = &after {
        let record = manifest.apps.get(app.id).ok_or("AppImage missing from manifest")?;
        if record.version != release.version_label()
            || record.kind != PackageKind::AppImage
            || record.needs_root
            || record.path != home.join("Applications").join(name)
            || record.path.metadata().map_err(|err| err.to_string())?.len() != *size
            || http::sha256_file(&record.path)? != *sha
            || !record.files.contains(&desktop)
        {
            return Err(format!("unexpected AppImage record: {record:?}"));
        }
        println!("FILE {} version={} bytes={size} sha256={sha}", record.path.display(), record.version);
    }
    if phase == "remove" && (manifest.apps.contains_key(app.id) || desktop.exists()) {
        return Err("removed AppImage left a launcher manifest entry or desktop entry".into());
    }
    if phase == "remove" && before.as_ref().is_some_and(|installed| Path::new(&installed.location).exists()) {
        return Err("previous AppImage still exists".into());
    }
    println!("PASS {} {phase} {elapsed} ms {result}", app.id);
    Ok(())
}
