//! Real install and removal of the Linux archives the signed list describes (`TarGzFolder` entries of
//! `auto-checked-platforms.json`), through the launcher's own backend, in a disposable profile. The release
//! comes from the list (tag, file, hash): no request to GitHub's API, only the download of the checked file.
//! No app is opened. Usage: `verify_archivi_dal_dato <auto-checked-platforms.json> <id>...`, with `HOME` set to a
//! folder that holds the file `.archivi-ciclo-proof` (never a real profile).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[cfg(target_os = "linux")]
fn main() -> Result<(), String> {
    use artcraft_launcher_core::auto_check::{self, AutoChecked};
    use artcraft_launcher_core::protocol::{Backend, Command, Event};
    use artcraft_launcher_core::release::{Release, download_prefix, release_tag_version};
    use artcraft_launcher_core::{CraftApp, PackageKind, Platform, archivi_linux, release::Asset, standard};
    use artcraft_launcher_native::{NativeBackend, http, manifest::Manifest, paths};
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, Instant};

    let home = std::path::PathBuf::from(std::env::var("HOME").map_err(|e| e.to_string())?);
    if !home.join(".archivi-ciclo-proof").is_file() {
        return Err("need a disposable Linux profile (a file `.archivi-ciclo-proof` in HOME)".into());
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (list, ids) = args.split_first().ok_or("supply the list and the ids")?;
    let checked: AutoChecked = serde_json::from_str(&std::fs::read_to_string(list).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let platform = Platform::current().ok_or("no platform")?;
    auto_check::install(checked.clone());
    standard::activate(&checked, platform);
    let entries = checked.get("linux").and_then(|a| a.get("x64")).ok_or("the list has nothing for linux/x64")?;
    let paths = paths::Paths::new()?;
    let wait = |backend: &mut NativeBackend, id: &str| -> Result<Result<String, String>, String> {
        let end = Instant::now() + Duration::from_secs(1800);
        while Instant::now() < end {
            for event in backend.poll() {
                if let Event::JobFinished { app, result } = event
                    && app == id
                {
                    return Ok(result);
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Err("timed out".into())
    };
    for id in ids {
        let entry = entries.get(id).ok_or_else(|| format!("{id}: no entry in the list"))?;
        let app = CraftApp::by_id(id).ok_or_else(|| format!("{id}: no recipe was made from the list"))?;
        let recipe = archivi_linux::recipe_of(app.id, app.repo).ok_or_else(|| format!("{id}: no archive recipe"))?;
        let asset = Asset {
            name: entry.asset.clone(),
            size: entry.size,
            url: format!("{}{}/{}", download_prefix(app.repo), entry.tag, entry.asset),
            sha256: Some(entry.sha256.clone()),
        };
        let release =
            Release { tag: entry.tag.clone(), version: release_tag_version(app.repo, &entry.tag), assets: vec![asset], ..Release::default() };
        let cache = serde_json::json!({"entries": {app.repo: {
            "release": release, "etag": null, "prereleases": false, "fetched_at": artcraft_launcher_native::now()
        }}});
        paths::write_atomic(&paths.release_cache(), &serde_json::to_vec(&cache).map_err(|e| e.to_string())?)?;
        let outside = home.join("fuori-dalla-cartella.txt");
        std::fs::write(&outside, b"mio").map_err(|e| e.to_string())?;

        // The backend reads the release cache when it starts, so the seed comes first.
        let mut backend = NativeBackend::new_isolated_linux_profile(&home, || {})?;
        backend.send(Command::Detect);
        let end = Instant::now() + Duration::from_secs(60);
        loop {
            if backend.poll().into_iter().any(|event| matches!(event, Event::Detected { app, .. } if app == id.as_str())) {
                break;
            }
            if Instant::now() > end {
                return Err(format!("{id}: detection timed out"));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let start = Instant::now();
        backend.send(Command::InstallExpected { apps: vec![app.id.into()], installed: false });
        let message = wait(&mut backend, app.id)??;
        let folder = paths.apps().join(app.id);
        let start_file = folder.join(recipe.layout.entry);
        let meta = std::fs::symlink_metadata(&start_file).map_err(|e| format!("{id}: no start file ({e})"))?;
        if !meta.file_type().is_file() || meta.permissions().mode() & 0o111 == 0 {
            return Err(format!("{id}: the start file is not an executable file"));
        }
        let record = Manifest::load(&paths.manifest()).apps.get(app.id).cloned().ok_or("not in the manifest")?;
        if record.kind != PackageKind::TarGzFolder || record.needs_root || record.path != start_file {
            return Err(format!("{id}: unexpected record {record:?}"));
        }
        let (files, links) = walk(&folder)?;
        println!(
            "INSTALLED {id} {} {} ms: {files} files, {links} links (all inside), start file sha256={} ({message})",
            entry.tag,
            start.elapsed().as_millis(),
            http::sha256_file(&start_file)?
        );
        let folder_mode = std::fs::metadata(&folder).map_err(|e| e.to_string())?.permissions().mode() & 0o777;
        println!("FOLDER MODE {folder_mode:o}");
        if folder_mode & 0o022 != 0 {
            return Err(format!("{id}: the app folder can be written by group or others"));
        }
        backend.send(Command::Uninstall { app: app.id.into() });
        wait(&mut backend, app.id)??;
        if folder.exists() || Manifest::load(&paths.manifest()).apps.contains_key(app.id) {
            return Err(format!("{id}: the removal left the app behind"));
        }
        if std::fs::read(&outside).map_err(|e| e.to_string())? != b"mio" {
            return Err("a file outside the app folder changed".into());
        }
        println!("PASS {id}: install, executable start file, folder not writable by others, removal; a file outside was left alone");
    }
    Ok(())
}

/// Counts files and links under `folder`; a link that points outside it is an error.
#[cfg(target_os = "linux")]
fn walk(folder: &std::path::Path) -> Result<(usize, usize), String> {
    let (mut files, mut links) = (0, 0);
    let mut stack = vec![folder.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for item in std::fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten() {
            let kind = item.file_type().map_err(|e| e.to_string())?;
            if kind.is_symlink() {
                links += 1;
                let target = std::fs::read_link(item.path()).map_err(|e| e.to_string())?;
                let resolved = dir.join(&target);
                let mut depth = 0i32;
                for part in resolved.strip_prefix(folder).map_err(|_| format!("{} leaves the folder", item.path().display()))?.components() {
                    match part {
                        std::path::Component::ParentDir => depth -= 1,
                        std::path::Component::Normal(_) => depth += 1,
                        _ => {}
                    }
                    if depth < 0 {
                        return Err(format!("{} leaves the folder", item.path().display()));
                    }
                }
            } else if kind.is_dir() {
                stack.push(item.path());
            } else {
                files += 1;
            }
        }
    }
    Ok((files, links))
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This probe needs Linux x86_64.");
}
