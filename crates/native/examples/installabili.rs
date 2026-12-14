//! The apps the launcher offers «Installa» for, on macOS arm64, Linux x64 and Windows x64 (#662).
//!
//! Reads the catalog built into the app (`verified-platforms.json`, `auto-checked-platforms.json`, `catalog-edition.json`)
//! and the file of releases (`shift-releases-v1.json`, as the generator writes it, or the signed `.signed` file), and asks
//! the launcher's own rules (`Active::offered_ids`, then `has_package_for` on the newest release) for each system.
//! Prints the `shift-installabili-v1` document the web page reads: `frontend/installabili.json`.
//!
//!     cargo run -q -p artcraft-launcher-native --example installabili -- --feed shift-releases-v1.json [--report numeri.json]
//!
//! `--today YYYY-MM-DD` computes on another day, `--no-feed` skips the release step (the list alone), `--catalog-dir DIR`
//! reads the three catalog files from another folder. The rules keep a process-wide state per system (the recipes of the
//! list), so each system runs in a process of its own: this one starts itself three times with `--platform`.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use artcraft_launcher_core::shift_catalog::{Active, Catalog, Source};
use artcraft_launcher_core::shift_releases::{self, Feed};
use artcraft_launcher_core::{Arch, CraftApp, Os, Platform, curated, standard};
use artcraft_launcher_native::installabili::offered;
use serde_json::{Value, json};

const FORMAT: &str = "shift-installabili-v1";
const SYSTEMS: [(&str, Os, Arch); 3] = [("macos", Os::MacOs, Arch::Arm64), ("linux", Os::Linux, Arch::X64), ("windows", Os::Windows, Arch::X64)];

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("error: {why}");
            ExitCode::FAILURE
        }
    }
}

struct Options {
    catalog_dir: PathBuf,
    feed: Option<PathBuf>,
    platform: Option<String>,
    today: Option<String>,
    report: Option<PathBuf>,
}

fn options() -> Result<Options, String> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut options =
        Options { catalog_dir: manifest.join("../../apps/shiftanything-tauri-proof"), feed: None, platform: None, today: None, report: None };
    let mut args = std::env::args().skip(1);
    let mut no_feed = false;
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--catalog-dir" => options.catalog_dir = value()?.into(),
            "--feed" => options.feed = Some(value()?.into()),
            "--platform" => options.platform = Some(value()?),
            "--today" => options.today = Some(value()?),
            "--report" => options.report = Some(value()?.into()),
            "--no-feed" => no_feed = true,
            other => return Err(format!("unknown option {other}")),
        }
    }
    if options.feed.is_none() && !no_feed {
        return Err("--feed FILE (or --no-feed) is required".into());
    }
    Ok(options)
}

fn run() -> Result<(), String> {
    let options = options()?;
    let today = match &options.today {
        Some(text) => text.parse::<artcraft_launcher_core::shift_catalog::Date>().map_err(|why| format!("--today: {why}"))?,
        None => artcraft_launcher_native::shift_catalog::today().ok_or("no date")?,
    };
    match &options.platform {
        Some(name) => {
            let (_, os, arch) = SYSTEMS.iter().find(|(key, ..)| key == name).ok_or("unknown --platform")?;
            let answer = for_platform(&options, today, Platform { os: *os, arch: *arch })?;
            println!("{}", serde_json::to_string(&answer).map_err(|why| why.to_string())?);
            Ok(())
        }
        None => {
            let exe = std::env::current_exe().map_err(|why| why.to_string())?;
            let mut systems = BTreeMap::new();
            let mut report = BTreeMap::new();
            for (name, ..) in SYSTEMS {
                let mut command = Command::new(&exe);
                command.args(["--platform", name, "--catalog-dir"]).arg(&options.catalog_dir).args(["--today", &today.to_string()]);
                match &options.feed {
                    Some(feed) => command.arg("--feed").arg(feed),
                    None => command.arg("--no-feed"),
                };
                let out = command.output().map_err(|why| why.to_string())?;
                if !out.status.success() {
                    return Err(format!("{name}: {}", String::from_utf8_lossy(&out.stderr).trim()));
                }
                let part: Value = serde_json::from_slice(&out.stdout).map_err(|why| format!("{name}: {why}"))?;
                systems.insert(name, part["ids"].clone());
                report.insert(name, part);
            }
            let document = json!({"format": FORMAT, "date": today.to_string(), "systems": systems});
            println!("{}", serde_json::to_string(&document).map_err(|why| why.to_string())?);
            if let Some(path) = &options.report {
                let text = serde_json::to_string_pretty(&report).map_err(|why| why.to_string())?;
                std::fs::write(path, text + "\n").map_err(|why| format!("{}: {why}", path.display()))?;
            }
            Ok(())
        }
    }
}

fn read(dir: &Path, name: &str) -> Result<String, String> {
    let path = dir.join(name);
    std::fs::read_to_string(&path).map_err(|why| format!("{}: {why}", path.display()))
}

fn feed(path: &Path) -> Result<Feed, String> {
    let bytes = std::fs::read(path).map_err(|why| format!("{}: {why}", path.display()))?;
    // The generator's file is the JSON body; the published one has the signature line on top, checked with the pinned key.
    let body = if bytes.first() == Some(&b'{') {
        shift_releases::read(&bytes, 0, i64::MIN / 2)
    } else {
        let key = artcraft_launcher_core::shift_catalog::pinned_key().map_err(|why| format!("{why:?}"))?;
        shift_releases::verify(&bytes, &key, 0, artcraft_launcher_native::now())
    };
    body.map_err(|why| format!("{}: {why:?}", path.display()))
}

fn for_platform(options: &Options, today: artcraft_launcher_core::shift_catalog::Date, platform: Platform) -> Result<Value, String> {
    let dir = &options.catalog_dir;
    let auto = read(dir, "auto-checked-platforms.json")?;
    let catalog = Catalog::bundled_v2_with(&read(dir, "verified-platforms.json")?, &read(dir, "catalog-edition.json")?, Some(&auto), Some(today))?;
    let (system, architecture) = (platform.os.label().to_ascii_lowercase(), platform.arch.label().to_ascii_lowercase());
    let active = Active::new(&catalog, Source::Bundled, None, Some((&system, &architecture)), Some(today), curated::has_recipe);
    // As the launcher does at start-up: the recipes of the list and its checks, once per process.
    standard::activate(&active.recipes, platform);
    let _ = artcraft_launcher_core::auto_check::install(active.recipes.clone());
    let Some(path) = &options.feed else {
        let ids = active.offered_ids(&system, &architecture);
        return Ok(json!({"ids": ids, "removed": {}, "unjudged": []}));
    };
    let app_of = |id: &str| -> Option<&'static CraftApp> { standard::apps().iter().find(|app| app.id == id).or_else(|| CraftApp::by_id(id)) };
    let answer = offered(&active, &feed(path)?, platform, &app_of);
    let removed: BTreeMap<_, _> = answer.removed.iter().map(|(id, why)| (id.as_str(), json!({"tag": why.tag, "searched": why.searched}))).collect();
    Ok(json!({"ids": answer.ids, "removed": removed, "unjudged": answer.unjudged, "from_list": answer.ids.len() + removed.len()}))
}
