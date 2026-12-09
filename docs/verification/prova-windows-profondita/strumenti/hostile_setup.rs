// A stand-in for an NSIS setup that writes outside the account's own folder (a test for the machine comparison of #445; our own code).
// Built in the guest with rustc; `prepare-hostile.ps1` appends the NSIS mark that the launcher recognises, so the launcher runs it as a setup.
// It does what a setup does when run as `/S /currentuser /D=<folder>`: puts a program in <folder>. Only when the file
// C:\ProgramData\w7probe\arm.txt exists does it also write C:\ProgramData\w7probe\dropped.txt, a folder that was there before the run and
// is not one of the folders left out of the comparison. Without arm.txt it is a well-behaved setup (the control).
use std::io::Write;
fn main() {
    // Run as its own uninstaller (`/S _?=<folder>`, the way the launcher runs an NSIS uninstaller): takes its program away and stops.
    if let Some(folder) = std::env::args().filter_map(|a| a.strip_prefix("_?=").map(str::to_string)).next() {
        let _ = std::fs::remove_file(std::path::Path::new(&folder).join("w7app.exe"));
        return;
    }
    let folder = std::env::args().filter_map(|a| a.strip_prefix("/D=").map(str::to_string)).next();
    let Some(folder) = folder else { eprintln!("no /D= folder"); std::process::exit(3) };
    if std::fs::create_dir_all(&folder).is_err() { std::process::exit(4) }
    // the "program" of the app: a copy of this setup under another name, so the folder has an exe
    let me = std::env::current_exe().unwrap_or_default();
    if std::fs::copy(&me, std::path::Path::new(&folder).join("w7app.exe")).is_err() { std::process::exit(5) }
    // an uninstaller beside the program, as an NSIS setup leaves it
    if std::fs::copy(&me, std::path::Path::new(&folder).join("uninstall.exe")).is_err() { std::process::exit(5) }
    // A slow setup: when slow.txt holds a number, the setup takes that many seconds (a real setup takes a while; it writes nothing meanwhile).
    if let Some(seconds) = std::fs::read_to_string(r"C:\ProgramData\w7probe\slow.txt").ok().and_then(|t| t.trim().parse::<u64>().ok()) {
        std::thread::sleep(std::time::Duration::from_secs(seconds));
    }
    if std::path::Path::new(r"C:\ProgramData\w7probe\arm.txt").exists() {
        match std::fs::File::create(r"C:\ProgramData\w7probe\dropped.txt").and_then(|mut f| f.write_all(b"written by the stand-in setup during the install\n")) {
            Ok(()) => println!("wrote C:\\ProgramData\\w7probe\\dropped.txt"),
            Err(error) => { eprintln!("could not write: {error}"); std::process::exit(6) }
        }
    }
}
