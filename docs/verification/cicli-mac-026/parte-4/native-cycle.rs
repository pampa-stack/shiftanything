//! Native lifecycle probe for the assigned Air, derived from our #105/#104
//! one (docs/verification/mac-testo-105-104/shift105-cycle.rs): install the previous release, update
//! with a plain check (no chosen version), open it and remove it, through the launcher's backend.
//! The LabPlot TCC proof stages the two exact KDE images privately while its Mac offer is withdrawn.
//! Build it as the example `crates/native/examples/lotto_cycle.rs` (not committed there):
//! `cargo build -p artcraft-launcher-native --example lotto_cycle`.
use artcraft_launcher_core::platform::pick_asset;
use artcraft_launcher_core::protocol::{Backend, BackendOptions, Command, Event, InstallLocations, JobPhase, LatestRelease, Origin, VersionTrack};
use artcraft_launcher_core::{
    Arch, CraftApp, Os, Platform,
    release::{Asset, Release},
};
use artcraft_launcher_native::{NativeBackend, manifest::Manifest, paths};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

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

    fn matches_asset(&self, asset: &Asset) -> bool {
        asset.name == self.name && asset.url == self.url && asset.size == self.size && asset.sha256.as_deref() == Some(self.digest)
    }

    fn assert_release(&self, app: &CraftApp, release: &Release) -> Result<(), String> {
        let platform = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let (asset, kind) = pick_asset(release, &[app.id], platform, &[app.mac_package_kind()])
            .ok_or_else(|| format!("no selectable Apple Silicon package in {}, expected {}", release.tag, self.tag))?;
        if release.tag != self.tag || release.version_label() != self.version(app)? || !self.matches_asset(asset) {
            return Err(format!(
                "unexpected official package {asset:?} in {}; expected {} {} {} {}",
                release.tag, self.tag, self.name, self.size, self.digest
            ));
        }
        println!("PASS OFFICIAL {} {kind:?} {} {} {}", self.tag, asset.url, self.size, self.digest);
        Ok(())
    }
}

/// LabPlot's historical receipts bind the two DMGs even while the public Mac
/// offer is withdrawn. This path is only used by the disposable TCC proof.
#[cfg(any(target_os = "macos", test))]
fn labplot_release(package: &Package<'_>) -> Result<Release, String> {
    use artcraft_launcher_core::{
        curated::LABPLOT,
        release::{publisher_mac_release, qualified_mac_dmg_asset},
    };
    let release = publisher_mac_release(LABPLOT.repo, package.tag).ok_or("LabPlot tag is not a stable KDE release")?;
    match release.assets.as_slice() {
        [asset] if package.matches_asset(asset) && qualified_mac_dmg_asset(&LABPLOT, &release, asset) => Ok(release),
        _ => Err(format!("no exact KDE arm64 receipt for LabPlot {}", package.tag)),
    }
}

#[cfg(target_os = "macos")]
fn labplot_proof(home: &Path, phase: &str, before: &Package<'_>, after: &Package<'_>) -> Result<(), String> {
    use artcraft_launcher_core::curated::LABPLOT;
    use artcraft_launcher_native::{detect::macos::read_bundle, http::sha256_file, install::macos};

    if !cfg!(target_arch = "aarch64") || before.tag != "v2.12.0" || after.tag != "v2.12.1" {
        return Err("LabPlot proof requires Apple Silicon and the two reviewed releases".into());
    }
    let previous = labplot_release(before)?;
    let next = labplot_release(after)?;
    let applications = home.join("Applications");
    let trash = home.join(".Trash");
    if [&applications, &trash].into_iter().any(|dir| !dir.is_dir() || dir.canonicalize().as_ref().ok() != Some(dir)) {
        return Err("LabPlot proof requires real private Applications and Trash directories".into());
    }
    let bundle = applications.join("LabPlot.app");
    let existing = if bundle.exists() || bundle.is_symlink() {
        if !bundle.is_dir() || bundle.is_symlink() {
            return Err("LabPlot proof found an unexpected private bundle path".into());
        }
        Some(read_bundle(&LABPLOT, &bundle).ok_or("LabPlot proof could not identify the private bundle")?)
    } else {
        None
    };
    let installed = existing.as_ref().and_then(|copy| copy.version.as_ref());
    let (package, release) = match (phase, existing.as_ref()) {
        ("install", None) => (before, &previous),
        ("update", Some(_)) if installed.is_some() && installed == previous.version.as_ref() => (after, &next),
        ("remove", Some(_)) if installed.is_some() && installed == next.version.as_ref() => {
            let trashed = trash.join("LabPlot.app");
            if trashed.exists() || trashed.is_symlink() {
                return Err("LabPlot proof requires an empty private Trash destination".into());
            }
            macos::move_to_trash_in(&bundle, &trash)?;
            if bundle.exists() || !trashed.is_dir() {
                return Err("expected only the private Trash bundle".into());
            }
            assert_marker(home)?;
            println!("PASS LABPLOT PRIVATE TRASH");
            return Ok(());
        }
        _ => return Err(format!("unexpected LabPlot proof phase {phase} for installed version {installed:?}")),
    };
    let dmg = home.join("Library/Caches/ShiftAnything/downloads").join(package.name);
    let metadata = std::fs::symlink_metadata(&dmg).map_err(|e| format!("LabPlot requires both verified DMGs in prefetch/labplot: {e}"))?;
    if !metadata.is_file() || metadata.len() != package.size || dmg.canonicalize().as_ref().ok() != Some(&dmg) || sha256_file(&dmg)? != package.digest
    {
        return Err(format!("LabPlot proof DMG does not match the size and SHA-256 of {}", package.tag));
    }
    let placed = macos::install_dmg(&LABPLOT, &dmg, existing.as_ref(), Some(&applications), None, &macos::Expect::release(&LABPLOT, release))?;
    if placed != bundle {
        return Err("LabPlot proof installed an unexpected bundle path".into());
    }
    assert_marker(home)?;
    println!("PASS LABPLOT PRIVATE DMG {phase} {}; signature and version checked", package.tag);
    Ok(())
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
            let allowed = match id {
                "scribus" | "kid3" => from == Origin::SourceForge,
                _ => matches!(from, Origin::GitHub | Origin::ArtCraftApi),
            };
            allowed.then_some(latest)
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
        || root.parent().and_then(|parent| parent.file_name()).and_then(|name| name.to_str()) != Some(".prova")
        || !root.join(".shift-owned").is_file()
        || !home.join(".shift89-cycle").is_file()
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
    #[cfg(target_os = "macos")]
    if id == "labplot" {
        return labplot_proof(&home, phase, &before, &after);
    }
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

    if phase == "open" || phase == "open-before" {
        let expected = if phase == "open-before" { &before } else { &after };
        if initial.as_deref() != Some(expected.version(app)?.as_str()) {
            return Err(format!("open expects {} installed, found {initial:?}", expected.version(app)?));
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

#[cfg(test)]
mod tests {
    use super::*;
    use artcraft_launcher_core::{curated::LABPLOT, release::publisher_mac_release};

    #[test]
    fn labplot_proof_accepts_the_exact_kde_receipts_with_the_mac_offer_withdrawn() {
        let platform = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let recipe = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/verification/cicli-mac-026/parte-4/labplot.tsv"));
        for line in recipe.lines() {
            let package = Package::parse(line).unwrap();
            let release = publisher_mac_release(LABPLOT.repo, package.tag).unwrap();
            assert!(pick_asset(&release, &[LABPLOT.id], platform, platform.default_kinds()).is_none());
            assert_eq!(labplot_release(&package).unwrap().assets, release.assets);
            assert!(labplot_release(&Package { digest: "", ..package }).is_err());
        }
        let current = publisher_mac_release(LABPLOT.repo, "v3.0.0").unwrap();
        assert!(current.assets.is_empty());
        assert!(pick_asset(&current, &[LABPLOT.id], platform, platform.default_kinds()).is_none());
    }
}
