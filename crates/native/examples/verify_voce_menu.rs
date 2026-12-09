//! Real install and removal of one AppImage through the launcher's own backend, in a disposable profile, to
//! read back the menu entry the code writes. The release (tag, file, size, hash) is given on the command line:
//! no request to GitHub's API, only the download of the checked file. No app is opened.
//! Usage: `verify_voce_menu <id> <tag> <asset> <size> <sha256> <out-file>`, with `HOME` set to a folder that holds
//! the file `.voce-menu-proof`, `XDG_*_HOME` set to its `config`, `data`, `cache` and `state` folders.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[cfg(target_os = "linux")]
fn main() -> Result<(), String> {
    use artcraft_launcher_core::CraftApp;
    use artcraft_launcher_core::protocol::{Backend, Command, Event};
    use artcraft_launcher_core::release::{Asset, Release, download_prefix, release_tag_version};
    use artcraft_launcher_native::{NativeBackend, manifest::Manifest, paths};
    use std::time::{Duration, Instant};

    let home = std::path::PathBuf::from(std::env::var("HOME").map_err(|e| e.to_string())?);
    if !home.join(".voce-menu-proof").is_file() {
        return Err("need a disposable Linux profile (a file `.voce-menu-proof` in HOME)".into());
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [id, tag, asset, size, sha256, out] = args.as_slice() else {
        return Err("usage: verify_voce_menu <id> <tag> <asset> <size> <sha256> <out-file>".into());
    };
    let app = CraftApp::by_id(id).ok_or_else(|| format!("{id}: unknown app"))?;
    let paths = paths::Paths::new()?;
    let asset = Asset {
        name: asset.clone(),
        size: size.parse().map_err(|_| "size is not a number".to_string())?,
        url: format!("{}{}/{}", download_prefix(app.repo), tag, asset),
        sha256: Some(sha256.clone()),
    };
    let release = Release { tag: tag.clone(), version: release_tag_version(app.repo, tag), assets: vec![asset], ..Release::default() };
    let cache = serde_json::json!({"entries": {app.repo: {
        "release": release, "etag": null, "prereleases": false, "fetched_at": artcraft_launcher_native::now()
    }}});
    paths::write_atomic(&paths.release_cache(), &serde_json::to_vec(&cache).map_err(|e| e.to_string())?)?;

    let mut backend = NativeBackend::new_isolated_linux_profile(&home, || {})?;
    let wait = |backend: &mut NativeBackend, done: &dyn Fn(&Event) -> bool| -> Result<Event, String> {
        let end = Instant::now() + Duration::from_secs(600);
        while Instant::now() < end {
            if let Some(event) = backend.poll().into_iter().find(|e| done(e)) {
                return Ok(event);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Err("timed out".into())
    };
    backend.send(Command::Detect);
    wait(&mut backend, &|e| matches!(e, Event::Detected { app: a, .. } if a == app.id))?;
    backend.send(Command::InstallExpected { apps: vec![app.id.into()], installed: false });
    match wait(&mut backend, &|e| matches!(e, Event::JobFinished { app: a, .. } if a == app.id))? {
        Event::JobFinished { result, .. } => println!("INSTALL {}", result?),
        _ => return Err("unexpected event".into()),
    }
    let record = Manifest::load(&paths.manifest()).apps.get(app.id).cloned().ok_or("not in the manifest")?;
    let entry = paths.data.parent().ok_or("no data parent")?.join("applications").join(format!("{}.desktop", app.linux_desktop_id()));
    let text = std::fs::read_to_string(&entry).map_err(|e| format!("no menu entry at {} ({e})", entry.display()))?;
    std::fs::write(out, &text).map_err(|e| e.to_string())?;
    println!("RECORD path={}", record.path.display());
    println!("ENTRY {} -> {out}", entry.display());
    backend.send(Command::Uninstall { app: app.id.into() });
    wait(&mut backend, &|e| matches!(e, Event::JobFinished { app: a, .. } if a == app.id))?;
    if entry.exists() || Manifest::load(&paths.manifest()).apps.contains_key(app.id) {
        return Err("the removal left the app or its menu entry behind".into());
    }
    println!("PASS {id}: install, menu entry read back, removal (record and entry gone)");
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This probe needs Linux.");
}
