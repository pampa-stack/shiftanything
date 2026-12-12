//! Measure the machine-wide comparison of the generic per-user Windows install (`windows_generic::System::machine`), in a
//! disposable VM, as a normal user: how long one reading takes and how many entries it reads, and what two readings one after
//! the other say differs (the noise a real install would have to live with). Reads only; changes nothing.
//!
//! `measure_machine_state [rounds] [gap_seconds]` prints one `READ` line per round (waiting `gap_seconds` between rounds, 0 by default)
//! and a `DIFF` section for the first and last reading (every difference, up to 500 lines).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[cfg(not(all(windows, target_arch = "x86_64")))]
fn main() {
    eprintln!("This verification example requires Windows x64.");
    std::process::exit(2);
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn main() -> Result<(), String> {
    use artcraft_launcher_native::windows_generic::{DEEP_LIMIT, MachineState, RealSystem, ADMIN_ONLY, SELF_WRITTEN, System};
    use std::time::Instant;

    if std::env::var_os("SHIFT_WINDOWS_MSI_QA").as_deref() != Some(std::ffi::OsStr::new("disposable-vm")) {
        return Err("Run only in the disposable Windows verification VM (SHIFT_WINDOWS_MSI_QA=disposable-vm)".into());
    }
    let rounds: usize = std::env::args().nth(1).map_or(Ok(3), |text| text.parse().map_err(|_| "the rounds are not a number".to_string()))?;
    let gap: u64 = std::env::args().nth(2).map_or(Ok(0), |text| text.parse().map_err(|_| "the gap is not a number".to_string()))?;
    println!("DEEP_LIMIT {DEEP_LIMIT}");
    for rule in SELF_WRITTEN {
        println!("QUIET {} [{}]: {}", rule.folder, rule.ignored.join(","), rule.why);
    }
    for (folder, why) in ADMIN_ONLY {
        println!("NOT_READ {folder}: {why}");
    }
    let mut readings: Vec<MachineState> = Vec::new();
    for round in 1..=rounds.max(2) {
        let start = Instant::now();
        let state = RealSystem.machine()?;
        let took = start.elapsed();
        let registry = state.details.keys().filter(|path| path.starts_with("hklm64\\") || path.starts_with("hklm32\\")).count();
        println!(
            "READ {round} ms={} entries={} registry_values={} files_and_folders={} uninstall_keys={} top_level_folders={}",
            took.as_millis(),
            state.details.len(),
            registry,
            state.details.len() - registry,
            state.uninstall_keys.len(),
            state.folders.len()
        );
        readings.push(state);
        if gap > 0 && round < rounds.max(2) {
            std::thread::sleep(std::time::Duration::from_secs(gap));
        }
    }
    let (first, last) = match (readings.first(), readings.last()) {
        (Some(first), Some(last)) => (first, last),
        _ => return Err("no reading".into()),
    };
    let mut differ: Vec<String> = Vec::new();
    for (path, print) in &last.details {
        match first.details.get(path) {
            None => differ.push(format!("added {path}")),
            Some(was) if was != print => differ.push(format!("changed {path}")),
            _ => {}
        }
    }
    for path in first.details.keys().filter(|path| !last.details.contains_key(*path)) {
        differ.push(format!("gone {path}"));
    }
    println!("DIFF first-vs-last count={}", differ.len());
    for line in differ.iter().take(500) {
        println!("DIFF {line}");
    }
    Ok(())
}
