//! One step of the Umi-OCR lifecycle on Linux x64, driven through NativeBackend.
//! Copy of `pro-371-beta-021-lot/termix/verify.rs` for the reviewed `.tar.xz` app folder.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use artcraft_launcher_core::PackageKind;
use artcraft_launcher_core::protocol::{Backend, Command, Event, JobPhase};
use artcraft_launcher_core::release::parse_github_release;
use artcraft_launcher_native::{NativeBackend, manifest::Manifest, paths};

const REPO: &str = "hiroi-sora/Umi-OCR";
const ID: &str = "umi-ocr";

fn wait<T>(backend: &mut NativeBackend, seconds: u64, read: impl Fn(Event) -> Option<T>) -> Result<T, String> {
    let deadline = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < deadline {
        if let Some(value) = backend.poll().into_iter().find_map(&read) {
            return Ok(value);
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    Err("timed out waiting for native event".into())
}

fn main() -> Result<(), String> {
    let root = Path::new("/fixture");
    if !root.join(".shift-official-batch").is_file()
        || ![("HOME", "home"), ("XDG_DATA_HOME", "data"), ("XDG_CACHE_HOME", "cache"), ("XDG_CONFIG_HOME", "config")]
            .iter()
            .all(|(key, rel)| std::env::var_os(key).as_deref() == Some(root.join(rel).as_os_str()))
    {
        return Err("disposable /fixture environment required".into());
    }
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let [phase, old, new] = args.as_slice() else {
        return Err("expected phase, old and new".into());
    };
    let paths = paths::Paths::new()?;
    if paths.data != root.join("data/shiftanything") {
        return Err("unexpected launcher storage".into());
    }
    let wanted = match phase.as_str() {
        "install" | "install-refused" => Some(old),
        "update" | "update-open" => Some(new),
        _ => None,
    };
    // These two must be refused before anything is downloaded or changed.
    let refused = match phase.as_str() {
        "install-refused" => Some("needs system libraries that aren't installed"),
        "update-open" => Some("is running. Quit it, then try again."),
        _ => None,
    };
    let mut expected = None;
    if let Some(wanted) = wanted {
        let version = wanted.trim_start_matches('v');
        // GitHub's own answer for the release, saved before the cycle.
        let release = parse_github_release(&std::fs::read_to_string(root.join(format!("{wanted}.json"))).map_err(|e| e.to_string())?, REPO)?;
        if release.tag != *wanted || release.prerelease {
            return Err(format!("unexpected upstream release {:?}", release.tag));
        }
        let name = format!("Umi-OCR_Linux_Paddle_{version}.tar.xz");
        let asset = release.assets.iter().find(|a| a.name == name).ok_or("missing exact package from official release")?;
        let canonical = format!("https://github.com/{REPO}/releases/download/{wanted}/{name}");
        if asset.url != canonical || asset.size == 0 {
            return Err(format!("bad upstream asset {:?}", asset.url));
        }
        // SHA-256 of the file downloaded independently for this cycle (run.sh), never typed in.
        let digest = std::fs::read_to_string(root.join(format!("{wanted}.sha256"))).map_err(|e| e.to_string())?;
        let digest = digest.split_whitespace().next().unwrap_or_default().to_ascii_lowercase();
        if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("missing SHA-256 of the downloaded file".into());
        }
        // GitHub publishes no digest for this file: the launcher's own receipt must supply it and
        // match the bytes that were downloaded.
        if asset.sha256.as_deref() != Some(digest.as_str()) {
            return Err(format!("launcher receipt {:?} differs from the downloaded file {digest}", asset.sha256));
        }
        expected = Some((version.to_owned(), digest, asset.size));
        let mut entries = serde_json::Map::new();
        entries.insert(
            REPO.to_owned(),
            serde_json::json!({"release": release, "etag": null, "prereleases": false, "fetched_at": artcraft_launcher_native::now()}),
        );
        paths::write_atomic(&paths.release_cache(), &serde_json::to_vec(&serde_json::json!({"entries": entries})).map_err(|e| e.to_string())?)?;
    }
    let mut backend = NativeBackend::new(|| {});
    let previous = wait(&mut backend, 30, |event| match event {
        Event::Detected { app, installed } if app == ID => Some(installed),
        _ => None,
    })?;
    let previous_version = previous.as_ref().and_then(|state| state.version.as_ref()).map(ToString::to_string);
    let expect_previous = match phase.as_str() {
        "install" | "install-refused" => None,
        "update" | "update-open" | "launch-old" => Some(old.trim_start_matches('v')),
        "launch" | "uninstall" => Some(new.trim_start_matches('v')),
        _ => return Err("unknown test phase".into()),
    };
    if previous_version.as_deref() != expect_previous {
        return Err(format!("unexpected before state {previous:?} for {phase}"));
    }
    println!("DETECTED before {phase}: {previous:?}");
    let command = match phase.as_str() {
        "launch" | "launch-old" => Command::Launch { app: ID.into(), args: vec![] },
        "uninstall" => Command::Uninstall { app: ID.into() },
        _ => Command::Install { app: ID.into() },
    };
    let start = Instant::now();
    backend.send(command);
    let mut transferred = None;
    let result = loop {
        if start.elapsed() > Duration::from_secs(600) {
            return Err("native action timed out".into());
        }
        let mut result = None;
        for event in backend.poll() {
            match event {
                Event::Progress { app, phase: JobPhase::Downloading { done, total } } if app == ID && done == total => transferred = Some(total),
                Event::JobFinished { app, result: value } if app == ID => result = Some(value),
                _ => {}
            }
        }
        if let Some(result) = result {
            break result;
        }
        std::thread::sleep(Duration::from_millis(40));
    };
    if let Some(reason) = refused {
        let error = result.err().ok_or(format!("{phase} was not refused"))?;
        let manifest = Manifest::load(&paths.manifest());
        let record = manifest.apps.get(ID).map(|record| record.version.clone());
        if !error.contains(reason) || transferred.is_some() || record != expect_previous.map(str::to_owned) {
            return Err(format!("unexpected refusal {error:?}, bytes transferred {transferred:?}, record {record:?}"));
        }
        println!("PASS {ID} {phase}: refused before the download: {error}");
        return Ok(());
    }
    let result = result?;
    let manifest = Manifest::load(&paths.manifest());
    let folder = paths.apps().join(ID);
    if let Some((version, digest, size)) = expected.filter(|_| refused.is_none()) {
        let record = manifest.apps.get(ID).ok_or("installed app missing from ownership manifest")?;
        let path = PathBuf::from(&record.path);
        if transferred != Some(size)
            || record.version != version
            || record.kind != PackageKind::TarXz
            || record.needs_root
            || path != folder.join("umi-ocr.sh")
            || !path.is_file()
        {
            return Err(format!("unexpected installed folder {record:?}, bytes transferred {transferred:?}"));
        }
        println!("OFFICIAL {REPO} {version} {size} sha256={digest}");
        println!("RECORD {:?} files={:?}", record.path, record.files);
    }
    if phase == "uninstall" && manifest.apps.contains_key(ID) {
        return Err("removed app was still in ownership manifest".into());
    }
    if phase == "uninstall" && folder.join("umi-ocr.sh").exists() {
        return Err("the program is still in its folder after the removal".into());
    }
    // After every step, detection reads the state the step left.
    drop(backend);
    let mut backend = NativeBackend::new(|| {});
    let after = wait(&mut backend, 30, |event| match event {
        Event::Detected { app, installed } if app == ID => Some(installed),
        _ => None,
    })?;
    println!("DETECTED after {phase}: {after:?}");
    match phase.as_str() {
        "uninstall" if after.is_some() => return Err("removed app is still detected".into()),
        "install" | "update" if after.as_ref().and_then(|a| a.version.as_ref()).map(ToString::to_string) != wanted.map(|w| w.trim_start_matches('v').to_owned()) => {
            return Err("the installed folder isn't detected at its version".into());
        }
        _ => {}
    }
    println!("PASS {ID} {phase} {}ms: {result}", start.elapsed().as_millis());
    Ok(())
}
