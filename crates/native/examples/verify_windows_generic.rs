//! Drive the generic per-user Windows install (`windows_generic`) on one package, in a disposable VM, as a normal user.
//! A proof of the function, not of the app: it is given a downloaded file and the data an entry of the signed list would
//! carry, and it installs, reports and removes.
//!
//! `verify_windows_generic identify <file>` says what the file is, from its bytes;
//! `verify_windows_generic install <id> <name> <kind> <file> <tag> <sha256> <size>` installs it for this account;
//! `verify_windows_generic install-machine <id> <name> <kind> <file> <tag> <sha256> <size>` uses the consent flow.
//! `verify_windows_generic remove <id> <name>` removes what `install` put (the record it printed is kept beside the data).
//! `verify_windows_generic sweep` removes the leftover `generic-*` staging folders, as the launcher does at startup;
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[cfg(not(all(windows, target_arch = "x86_64")))]
fn main() {
    eprintln!("This verification example requires Windows x64.");
    std::process::exit(2);
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn main() -> Result<(), String> {
    use artcraft_launcher_core::windows_generic::{self as generic, Kind, Package};
    use artcraft_launcher_native::manifest::Record;
    use artcraft_launcher_native::paths::Paths;
    use artcraft_launcher_native::windows_generic::{RealSystem, install, remove};

    if std::env::var_os("SHIFT_WINDOWS_MSI_QA").as_deref() != Some(std::ffi::OsStr::new("disposable-vm")) {
        return Err("Run only in the disposable Windows verification VM (SHIFT_WINDOWS_MSI_QA=disposable-vm)".into());
    }
    let mut args = std::env::args().skip(1);
    let phase = args.next().ok_or("expected identify, install, install-machine, remove or sweep")?;
    let app_of = |id: &str, name: &str| {
        // An app of the signed list is data: this one is the launcher's own description with the id and name of the entry.
        let (id, name): (&'static str, &'static str) = (Box::leak(id.to_string().into_boxed_str()), Box::leak(name.to_string().into_boxed_str()));
        artcraft_launcher_core::CraftApp { id, name, ..artcraft_launcher_core::catalog::LAUNCHER }
    };
    if phase == "identify" {
        let file = args.next().ok_or("expected a file")?;
        let found = generic::identify(std::fs::File::open(&file).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        match found.kind {
            Ok(kind) => {
                println!("IDENTIFIED kind={} asks_administrator={}", kind.label(), found.asks_administrator);
                if kind == Kind::Msi {
                    match generic::msi_package_code(std::fs::File::open(&file).map_err(|e| e.to_string())?) {
                        Ok(code) => println!("PRODUCT_CODE {code}"),
                        Err(why) => println!("PRODUCT_CODE_UNREADABLE {why}"),
                    }
                    match generic::msi_is_per_machine(std::fs::File::open(&file).map_err(|e| e.to_string())?) {
                        Ok(per_machine) => println!("PER_MACHINE {per_machine}"),
                        Err(why) => println!("SCOPE_UNREADABLE {why}"),
                    }
                }
            }
            Err(problem) => println!("NOT_RUN {}", problem.sentence()),
        }
        return Ok(());
    }
    if phase == "sweep" {
        // What the launcher does at startup: takes away the `generic-*` folders a previous run could not
        // remove (a file was still open), by exact path and never through a link.
        let paths = Paths::new()?;
        let staging = paths.cache.join("staging");
        let before = generic_folders(&staging);
        artcraft_launcher_native::windows_generic::sweep_staging(&paths);
        let after = generic_folders(&staging);
        println!("SWEEP staging={} before={} after={}", staging.display(), before.len(), after.len());
        for folder in &after {
            println!("SWEEP_LEFT {folder}");
        }
        return Ok(());
    }
    let id = args.next().ok_or("expected an app id")?;
    let name = args.next().ok_or("expected an app name")?;
    let app = app_of(&id, &name);
    let paths = Paths::new()?;
    let kept = paths.data.join(format!("generic-proof-{id}.json"));
    match phase.as_str() {
        "install" | "install-machine" => {
            let kind = args.next().and_then(|text| Kind::declared(&text)).ok_or("expected a kind: nsis, inno, msi or zip")?;
            let file = args.next().ok_or("expected a file")?;
            let (tag, sha256, size) =
                (args.next().ok_or("expected a tag")?, args.next().ok_or("expected a sha256")?, args.next().ok_or("expected a size")?);
            let package = Package {
                tag,
                file: "package".into(),
                sha256,
                size: size.parse().map_err(|_| "the size is not a number")?,
                kind: kind.into(),
                machine_scope: phase == "install-machine",
            };
            let record = install(&app, &package, std::path::Path::new(&file), &paths, &RealSystem, None, &mut |record, version| {
                println!("ACCEPT kind={:?} path={} registered_version={}", record.kind, record.path.display(), version.unwrap_or("-"));
                Ok(())
            })?;
            std::fs::create_dir_all(&paths.data).map_err(|e| e.to_string())?;
            std::fs::write(&kept, serde_json::to_vec_pretty(&record).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            println!("PASS install {} {} version={} path={}", app.name, kind.label(), record.version, record.path.display());
        }
        "remove" => {
            let record: Record = serde_json::from_slice(&std::fs::read(&kept).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            remove(&app, &record, &paths, &RealSystem)?;
            std::fs::remove_file(&kept).map_err(|e| e.to_string())?;
            println!("PASS remove {}", app.name);
        }
        _ => return Err("expected identify, install, install-machine, remove or sweep".into()),
    }
    Ok(())
}

/// The names of the `generic-*` entries directly inside `staging`, for the proof log.
#[cfg(all(windows, target_arch = "x86_64"))]
fn generic_folders(staging: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(staging)
        .map(|items| {
            items.flatten().map(|item| item.file_name().to_string_lossy().into_owned()).filter(|name| name.starts_with("generic-")).collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}
