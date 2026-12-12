//! Live proof driver for #512 only (not shipped, not merged): runs a program in a Windows job and waits the way the launcher
//! does in `RealSystem::run`, but with a caller-given time limit instead of the half hour. It exercises the real `RealJob` (job
//! object), the real PID list (`QueryInformationJobObject`) and the real grace logic (`hung`), and prints what the launcher
//! would refuse.
//!
//! The install wrapper around `wait_for_job` is unchanged by #512 (its sentences are covered by unit tests); what is proved here
//! is the job part: after the launcher ends the job, a child seen at any moment of the 5-second grace is `still running` with
//! its name, and an empty job reads empty.
//!
//! Usage: `verify_windows_hung512 <longest_secs> <program> [args...]`. Prints one line, `REFUSED <sentence>` or
//! `FINISHED code=<code>` (or `START_FAILED <why>`), and always exits 0 once the program started.
//!
//! `verify_windows_hung512 LIST <program> [args...]` instead starts the program, waits 8 seconds, prints the names in the
//! job (`MID ...`), ends the whole job, prints the names again at once (`AFTER ...`) and 2 seconds later (`AFTER2 ...`).
//! It shows the PID list and the naming on a live job.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[cfg(not(all(windows, target_arch = "x86_64")))]
fn main() {
    eprintln!("This proof driver requires Windows x64.");
    std::process::exit(2);
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn main() {
    use artcraft_launcher_native::windows_generic::{RealJob, SETTLE_LIMIT, WATCH_STEP, wait_for_job};
    use std::time::Duration;

    let mut args = std::env::args().skip(1);
    let first = args.next().unwrap_or_else(|| "90".to_string());
    if first == "LIST" {
        list();
        return;
    }
    let longest_secs: u64 = first.parse().ok().unwrap_or(90);
    let program = args.next().unwrap_or_else(|| "cmd.exe".to_string());
    let rest: Vec<String> = args.collect();
    let started = std::time::Instant::now();
    let mut command = std::process::Command::new(&program);
    command.args(&rest);
    let mut job = match RealJob::start(command) {
        Ok(job) => job,
        Err(error) => {
            println!("START_FAILED {error}");
            return;
        }
    };
    let answer = wait_for_job(&mut job, &program, Duration::from_secs(longest_secs), SETTLE_LIMIT, WATCH_STEP, &std::thread::sleep);
    let elapsed = started.elapsed().as_secs();
    match answer {
        Ok(code) => println!("FINISHED code={code} seconds={elapsed}"),
        Err(why) => println!("REFUSED seconds={elapsed} {why}"),
    }
}

/// Starts the rest of the command line in a job, waits 8 seconds, prints the names in the job (`MID ...`), ends the whole job,
/// prints the names again at once (`AFTER ...`) and 2 seconds later (`AFTER2 ...`).
#[cfg(all(windows, target_arch = "x86_64"))]
fn list() {
    use artcraft_launcher_native::windows_generic::{RealJob, Started};
    let mut args = std::env::args().skip(2);
    let program = args.next().unwrap_or_else(|| "cmd.exe".to_string());
    let mut command = std::process::Command::new(&program);
    command.args(args.collect::<Vec<String>>());
    let mut job = match RealJob::start(command) {
        Ok(job) => job,
        Err(error) => {
            println!("START_FAILED {error}");
            return;
        }
    };
    std::thread::sleep(std::time::Duration::from_secs(8));
    println!(
        "MID {} ACT={}",
        job.job_processes().unwrap_or_else(|why| vec![format!("UNREADABLE {why}")]).join(","),
        job.job_active().map_or_else(|why| format!("UNREADABLE {why}"), |active| active.to_string())
    );
    match job.end_job() {
        Ok(()) => println!("ENDED ok"),
        Err(why) => println!("ENDED FAILED {why}"),
    }
    println!(
        "AFTER {} ACT={}",
        job.job_processes().unwrap_or_else(|why| vec![format!("UNREADABLE {why}")]).join(","),
        job.job_active().map_or_else(|why| format!("UNREADABLE {why}"), |active| active.to_string())
    );
    std::thread::sleep(std::time::Duration::from_secs(2));
    println!(
        "AFTER2 {} ACT={}",
        job.job_processes().unwrap_or_else(|why| vec![format!("UNREADABLE {why}")]).join(","),
        job.job_active().map_or_else(|why| format!("UNREADABLE {why}"), |active| active.to_string())
    );
}
