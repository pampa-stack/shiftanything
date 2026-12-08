//! Native lifecycle probe for the `.tar.gz` app folders of `artcraft_launcher_core::archivi_linux`
//! (Linux x86_64): install the previous release, update to the new one, open both, remove, through
//! the launcher's own recipe gate. Copy of `cicli-linux-lotto-29nov/strumento/lotto-appimage.rs`
//! with three changes: the package is the app folder (`PackageKind::TarGzFolder`), the installed
//! identity file (`ARCHIVI_IDENTITY`) is compared with the one inside the independently downloaded archive (`<which>.entry.sha256`),
//! and opening takes its arguments from `ARCHIVI_LAUNCH_ARGS` (space separated, e.g. `--no-sandbox`).
//! Build it as `crates/native/src/bin/archivi-ciclo.rs` (not committed there).
//!
//! Usage (from `run-ciclo.sh`): `archivi-ciclo <id> <install|update|open-old|open-new|remove|install-refused>`.
use std::path::Path;
use std::time::{Duration, Instant};

use artcraft_launcher_core::archivi_linux;
use artcraft_launcher_core::platform::pick_asset;
use artcraft_launcher_core::protocol::{Backend, Command, Event};
use artcraft_launcher_core::release::{Release, parse_github_release};
use artcraft_launcher_core::{CraftApp, PackageKind, Platform};
use artcraft_launcher_native::{NativeBackend, http, manifest::Manifest, paths};

fn read(root: &Path, name: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(name)).map_err(|err| format!("{name}: {err}"))
}

fn first_word(text: &str) -> String {
    text.split_whitespace().next().unwrap_or_default().to_ascii_lowercase()
}

struct Official {
    release: Release,
    name: String,
    size: u64,
    sha: String,
    entry_sha: String,
}

fn official(app: &CraftApp, root: &Path, which: &str) -> Result<Official, String> {
    let body = read(root, &format!("{}-{which}.json", app.id))?;
    let release = parse_github_release(&body, app.repo)?;
    let host = Platform::current().ok_or("missing current platform")?;
    let (asset, kind) = pick_asset(&release, &[app.id], host, &[PackageKind::TarGzFolder]).ok_or("the recipe rejected the published archive")?;
    if kind != PackageKind::TarGzFolder || release.prerelease {
        return Err(format!("unexpected package {kind:?} in {}", release.tag));
    }
    let sha = asset.sha256.clone().ok_or("the launcher has no digest for this file")?;
    // Four sources must agree: the launcher's digest (the receipt, or GitHub's own when it gave one),
    // `sha256sum` of an independent download, GitHub's release JSON, and the receipt in the code.
    let measured = first_word(&read(root, &format!("{which}.sha256"))?);
    if measured != sha {
        return Err(format!("launcher digest {sha} differs from sha256sum of the downloaded file {measured}"));
    }
    let recipe = archivi_linux::recipe_of(app.id, app.repo).ok_or("no recipe")?;
    let receipt = recipe.receipts.iter().find(|receipt| receipt.tag == release.tag).ok_or("no receipt for this tag")?;
    if receipt.sha256 != measured || receipt.size != asset.size || receipt.name != asset.name {
        return Err(format!("receipt {} {} {} {} differs from the measured file", receipt.tag, receipt.name, receipt.size, receipt.sha256));
    }
    let value: serde_json::Value = serde_json::from_str(&body).map_err(|err| err.to_string())?;
    let github = value["assets"].as_array().and_then(|assets| assets.iter().find(|a| a["name"] == asset.name)).and_then(|a| a["digest"].as_str());
    if let Some(github) = github
        && github.strip_prefix("sha256:") != Some(sha.as_str())
    {
        return Err(format!("GitHub digest {github} differs from {sha}"));
    }
    println!("DIGESTS sha256sum=receipt=launcher{} {sha}", if github.is_some() { "=github" } else { " (GitHub publishes none)" });
    println!("OFFICIAL {} {} bytes={} sha256={sha}", release.tag, asset.url, asset.size);
    let entry_sha = first_word(&read(root, &format!("{which}.entry.sha256"))?);
    let (name, size) = (asset.name.clone(), asset.size);
    Ok(Official { release, name, size, sha, entry_sha })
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
    if !home.join(".archivi-ciclo-proof").is_file() {
        return Err("need a disposable Linux profile".into());
    }
    let root = home.parent().ok_or("no proof root")?.to_path_buf();
    let args: Vec<String> = std::env::args().collect();
    let app = args.get(1).and_then(|id| CraftApp::by_id(id)).ok_or("unknown proof app")?;
    let phase = args.get(2).ok_or("missing phase")?.as_str();
    let recipe = archivi_linux::recipe_of(app.id, app.repo).ok_or("the app has no archive recipe")?;
    let paths = paths::Paths::new()?;
    let folder = paths.apps().join(app.id);
    let entry = folder.join(recipe.layout.entry);
    // A file of the archive that differs between the two versions (`prepara.sh`): the program itself, or its main library.
    let identity = folder.join(std::env::var("ARCHIVI_IDENTITY").ok().filter(|name| !name.is_empty()).unwrap_or_else(|| recipe.layout.entry.to_string()));
    // The release the profile starts from: the previous one, unless a second round over the data left by the first
    // (a program may refuse a database written by a newer version) asks for the new one.
    let from = if std::env::var("ARCHIVI_WHICH").is_ok_and(|which| which == "new") { "new" } else { "old" };
    let after = match phase {
        "install" | "install-refused" => Some(official(app, &root, from)?),
        "update" => Some(official(app, &root, "new")?),
        "open-old" | "open-new" | "open-refused" | "open-remove" | "remove" => None,
        _ => return Err("unknown phase".into()),
    };
    if let Some(Official { release, .. }) = &after {
        seed_cache(app, &paths, release)?;
    }
    let mut backend = NativeBackend::new_isolated_linux_profile(&home, || {})?;

    backend.send(Command::Detect);
    let before = poll(&mut backend, Duration::from_secs(60), |event| match event {
        Event::Detected { app: id, installed } if id == app.id => Some(installed),
        _ => None,
    })?;
    let label = |which| official(app, &root, which).map(|official| official.release.version_label());
    let expected = match phase {
        "install" | "install-refused" => None,
        "open-remove" => Some(label(from)?),
        "update" | "open-old" => Some(label("old")?),
        "open-refused" => Some(label("new")?),
        _ => Some(label("new")?),
    };
    let detected = before.as_ref().and_then(|installed| installed.version.as_ref()).map(artcraft_launcher_core::version::label);
    if detected != expected {
        return Err(format!("unexpected detected state before {phase}: {before:?}"));
    }
    let launch_args: Vec<String> = std::env::var("ARCHIVI_LAUNCH_ARGS").unwrap_or_default().split_whitespace().map(str::to_string).collect();
    let command = match phase {
        "open-old" | "open-new" | "open-refused" | "open-remove" => Command::Launch { app: app.id.into(), args: launch_args },
        "remove" => Command::Uninstall { app: app.id.into() },
        _ => Command::InstallExpected { apps: vec![app.id.into()], installed: phase == "update" },
    };
    let start = Instant::now();
    backend.send(command);
    let result = poll(&mut backend, Duration::from_secs(1800), |event| match event {
        Event::JobFinished { app: id, result } if id == app.id => Some(result),
        _ => None,
    })?;
    let elapsed = start.elapsed().as_millis();
    if phase == "open-refused" {
        // The user's arguments would open the service to the network: the launch must end as an error, nothing listens.
        let message = result.err().ok_or("a launch with a network address should have been refused")?;
        println!("PASS {} open-refused {elapsed} ms: {message}", app.id);
        return Ok(());
    }
    if phase == "open-old" || phase == "open-new" || phase == "open-remove" {
        let ok = result.as_ref().map_err(|error| error.clone())?;
        println!("OPENED {} {elapsed} ms {ok}", app.id);
        // The proof holds the backend open while the service is looked at; closing it must stop the service.
        if let Ok(hold) = std::env::var("ARCHIVI_HOLD_FILE") {
            std::fs::write(format!("{hold}.ready"), b"ready").map_err(|err| err.to_string())?;
            let end = Instant::now() + Duration::from_secs(300);
            while !Path::new(&hold).exists() && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(100));
            }
        }
        if phase == "open-remove" {
            backend.send(Command::Uninstall { app: app.id.into() });
            let removed = poll(&mut backend, Duration::from_secs(300), |event| match event {
                Event::JobFinished { app: id, result } if id == app.id => Some(result),
                _ => None,
            })?;
            let message = removed?;
            let manifest = Manifest::load(&paths.manifest());
            if manifest.apps.contains_key(app.id) || entry.exists() {
                return Err("the removal left the app behind".into());
            }
            println!("PASS {} open-remove {elapsed} ms: running service stopped by the removal: {message}", app.id);
            return Ok(());
        }
        println!("PASS {} {phase} {elapsed} ms {ok}", app.id);
        return Ok(());
    }
    let manifest = Manifest::load(&paths.manifest());
    let desktop = home.join(format!("data/applications/{}.desktop", app.linux_desktop_id()));
    if phase == "install-refused" {
        // The refusal comes before any download: nothing is written, and the message names what is missing.
        let message = result.err().ok_or("the install should have been refused")?;
        if folder.exists() || desktop.exists() || manifest.apps.contains_key(app.id) {
            return Err(format!("a refused install left something behind: {message}"));
        }
        println!("PASS {} install-refused {elapsed} ms: {message}", app.id);
        return Ok(());
    }
    let result = result?;
    if let Some(Official { release, name, size, sha, entry_sha }) = &after {
        let record = manifest.apps.get(app.id).ok_or("the app folder is missing from the manifest")?;
        if record.version != release.version_label() || record.kind != PackageKind::TarGzFolder || record.needs_root || record.path != entry || record.files.contains(&desktop) || desktop.exists() {
            // a program without a window gets no menu entry: none is recorded and none is written
            return Err(format!("unexpected app folder record: {record:?}"));
        }
        // The identity file is the one inside the downloaded archive, byte for byte, and differs between the versions.
        let installed_entry = http::sha256_file(&identity)?;
        if installed_entry != *entry_sha {
            return Err(format!("installed identity file {installed_entry} differs from the archive's {entry_sha}"));
        }
        // No leftover staging folder, and the launcher's menu entry points at the start file.
        let staging = paths.apps().join(format!(".{}.new", app.id));
        if staging.exists() {
            return Err("the staging folder was left behind".into());
        }
        println!("FOLDER {} version={} archive={name} bytes={size} sha256={sha} identity-file-sha256={installed_entry}", folder.display(), record.version);
    }
    if phase == "remove" {
        if manifest.apps.contains_key(app.id) || desktop.exists() {
            return Err("the removed app left a launcher manifest entry or a menu entry".into());
        }
        if entry.exists() {
            return Err("the start file is still there after the removal".into());
        }
    }
    println!("PASS {} {phase} {elapsed} ms {result}", app.id);
    Ok(())
}
