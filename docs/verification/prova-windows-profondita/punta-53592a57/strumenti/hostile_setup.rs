// A stand-in for an NSIS setup that writes outside the account's own folder (a test for the machine comparison of #484; our own code).
// Built in the guest with rustc; prep-job.ps1 appends the NSIS mark that the launcher recognises, so the launcher runs it as a setup.
// It does what a setup does when run as `/S /currentuser /D=<folder>`: puts a program in <folder>. What else it does depends on files in
// C:\ProgramData\w7probe (a folder made before any run), so the same program is the control and every negative case:
//   arm.txt    -> writes C:\ProgramData\w7probe\dropped.txt                                       (case 2)
//   child.txt  -> starts itself again, detached (`--child`), and ends at once; 5 s later the child writes
//                 C:\ProgramData\w7probe\child-dropped.txt                                          (case 3)
//   quiet.txt  -> its first line is a folder: writes a program, <folder>\w7-quiet.exe, there       (case 4)
//   slow.txt   -> a number of seconds the setup waits before it writes anything
// With none of them it is a well-behaved setup (the control).
use std::io::Write;
const PROBE: &str = r"C:\ProgramData\w7probe";
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--child") {
        std::thread::sleep(std::time::Duration::from_secs(5));
        let _ = std::fs::File::create(format!(r"{PROBE}\child-dropped.txt")).and_then(|mut f| f.write_all(b"written by the detached child of the stand-in setup\n"));
        return;
    }
    // Run as its own uninstaller (`/S _?=<folder>`, the way the launcher runs an NSIS uninstaller): takes its program away and stops.
    if let Some(folder) = args.iter().filter_map(|a| a.strip_prefix("_?=").map(str::to_string)).next() {
        let _ = std::fs::remove_file(std::path::Path::new(&folder).join("w7app.exe"));
        return;
    }
    let folder = args.iter().filter_map(|a| a.strip_prefix("/D=").map(str::to_string)).next();
    let Some(folder) = folder else { eprintln!("no /D= folder"); std::process::exit(3) };
    if std::fs::create_dir_all(&folder).is_err() { std::process::exit(4) }
    let me = std::env::current_exe().unwrap_or_default();
    if std::fs::copy(&me, std::path::Path::new(&folder).join("w7app.exe")).is_err() { std::process::exit(5) }
    if std::fs::copy(&me, std::path::Path::new(&folder).join("uninstall.exe")).is_err() { std::process::exit(5) }
    let probe = |name: &str| std::path::Path::new(PROBE).join(name);
    if let Some(seconds) = std::fs::read_to_string(probe("slow.txt")).ok().and_then(|t| t.trim().parse::<u64>().ok()) {
        std::thread::sleep(std::time::Duration::from_secs(seconds));
    }
    if probe("arm.txt").exists() {
        match std::fs::File::create(probe("dropped.txt")).and_then(|mut f| f.write_all(b"written by the stand-in setup during the install\n")) {
            Ok(()) => println!("wrote {PROBE}\\dropped.txt"),
            Err(error) => { eprintln!("could not write: {error}"); std::process::exit(6) }
        }
    }
    if probe("child.txt").exists() {
        use std::os::windows::process::CommandExt;
        // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP: the child is not tied to this program's console or group.
        match std::process::Command::new(&me).arg("--child").creation_flags(0x0000_0008 | 0x0000_0200).spawn() {
            Ok(child) => println!("started detached child {}", child.id()),
            Err(error) => { eprintln!("could not start the child: {error}"); std::process::exit(7) }
        }
    }
    if let Ok(text) = std::fs::read_to_string(probe("quiet.txt")) {
        let target = text.lines().next().unwrap_or("").trim().to_string();
        if !target.is_empty() {
            let path = std::path::Path::new(&target).join("w7-quiet.exe");
            match std::fs::File::create(&path).and_then(|mut f| f.write_all(b"MZ stand-in program written by the stand-in setup\n")) {
                Ok(()) => println!("wrote {}", path.display()),
                Err(error) => { eprintln!("could not write {}: {error}", path.display()); std::process::exit(8) }
            }
        }
    }
}
