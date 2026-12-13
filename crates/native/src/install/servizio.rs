//! The life of a program without a window (`artcraft_launcher_core::archivi_linux::Service`): started by the
//! launcher on the loopback address, "open" only when the program the launcher started is the one that answers,
//! and stopped when the check fails, before an update or a removal, and when the launcher closes.
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use artcraft_launcher_core::archivi_linux::{ArchiveRecipe, Service};

use super::archivi_gz::{self, answers_once};

/// The services this launcher started and has not stopped: app id → (its folder, the process).
static RUNNING: Mutex<Vec<(String, PathBuf, Child)>> = Mutex::new(Vec::new());

/// A program without a window is never started by the administrator: its data and its port would be root's.
pub fn refuse_root(uid: u32) -> Result<(), String> {
    if uid == 0 {
        return Err("This program has no window and runs as you; the launcher won't start it as the administrator".into());
    }
    Ok(())
}

fn own_uid() -> Option<u32> {
    std::fs::metadata("/proc/self").ok().map(|meta| meta.uid())
}

/// Whether something already answers (or at least accepts a connection) on the loopback `port`.
fn port_in_use(port: u16) -> bool {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(500)).is_ok()
}

/// Whether the process `pid` owns the socket that listens on the loopback `port`: the inode of that socket in
/// `/proc/net/tcp` is one of the descriptors of `pid`.
pub fn listener_owned_by(port: u16, pid: u32) -> bool {
    let wanted = format!("0100007F:{port:04X}");
    let mut inodes = Vec::new();
    for table in ["/proc/net/tcp"] {
        let Ok(text) = std::fs::read_to_string(table) else { continue };
        for line in text.lines().skip(1) {
            let fields: Vec<&str> = line.split_whitespace().collect();
            // local address, state 0A = LISTEN, inode
            if fields.len() > 9 && fields[1] == wanted && fields[3] == "0A" {
                inodes.push(format!("socket:[{}]", fields[9]));
            }
        }
    }
    let Ok(entries) = std::fs::read_dir(format!("/proc/{pid}/fd")) else { return false };
    entries.flatten().any(|entry| std::fs::read_link(entry.path()).is_ok_and(|target| inodes.iter().any(|inode| Path::new(inode) == target)))
}

/// Prepares and tracks the service at the archive root even when its executable is in a subdirectory.
pub(super) fn start_archive(recipe: &ArchiveRecipe, entry: &Path, mut cmd: Command, service: &Service, log: &Path) -> Result<(), String> {
    let folder = archivi_gz::recipe_folder(recipe, entry).ok_or("couldn't locate the installed service folder")?;
    archivi_gz::make_user_folders(&folder, &recipe.layout)?;
    cmd.envs(archivi_gz::secret_values(&folder, recipe)?);
    start(recipe.id, &folder, cmd, service, log, Duration::from_secs(90))
}

/// Starts the service of `app_id` with `cmd` (already given its arguments, environment and folder) and waits up to
/// `limit` for it to answer. It succeeds only if the port was free before, the process is still ours and alive, and the
/// listener on the port belongs to it. On any failure the process is stopped before the error is returned.
pub fn start(app_id: &str, folder: &Path, mut cmd: Command, service: &Service, log: &Path, limit: Duration) -> Result<(), String> {
    refuse_root(own_uid().ok_or("couldn't tell which user runs the launcher")?)?;
    // A copy of ours from before (a window closed without the launcher) is stopped first; anyone else's is not touched.
    stop_in(folder)?;
    if port_in_use(service.port) {
        return Err(format!("Port {} is already in use by another program, so this one can't start", service.port));
    }
    if let Some(parent) = log.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let out = std::fs::File::create(log).map_err(|error| format!("couldn't open {} ({error})", log.display()))?;
    let err = out.try_clone().map_err(|error| error.to_string())?;
    cmd.stdin(Stdio::null()).stdout(out).stderr(err).process_group(0);
    let child = cmd.spawn().map_err(|error| format!("couldn't start the program ({error})"))?;
    let pid = child.id();
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner).push((app_id.to_owned(), folder.to_path_buf(), child));
    let end = Instant::now() + limit;
    let mut last = format!("nothing listens on port {}", service.port);
    loop {
        {
            let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
            let Some(entry) = running.iter_mut().find(|(_, _, child)| child.id() == pid) else {
                return Err("the program was stopped".into());
            };
            match entry.2.try_wait() {
                Ok(Some(status)) => {
                    drop(running);
                    // What the program started may outlive it: the group is stopped too, and the record goes only
                    // once that has worked (otherwise a later stop can try again).
                    let rest = forget_after_group_stop(pid, "kill", PATIENCE);
                    return Err(match rest {
                        Ok(()) => format!("The program stopped on its own ({status}) before it answered; its output is in {}", log.display()),
                        Err(stop) => format!("The program stopped on its own ({status}) but what it started could not be stopped: {stop}"),
                    });
                }
                Ok(None) => {}
                Err(error) => return Err(format!("couldn't watch the program ({error})")),
            }
        }
        match answers_once(service) {
            Ok(_) if listener_owned_by(service.port, pid) => return Ok(()),
            Ok(_) => last = format!("port {} answers, but not the program the launcher started", service.port),
            Err(why) => last = why,
        }
        if Instant::now() >= end {
            return Err(match stop_pid(pid) {
                Ok(()) => format!("The program didn't answer in time and was stopped: {last}"),
                Err(stop) => format!("The program didn't answer in time ({last}) and could not be stopped: {stop}"),
            });
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

/// How long a stop waits after the polite signal, and after the kill.
#[derive(Clone, Copy)]
struct Patience {
    term: Duration,
    kill: Duration,
}

const PATIENCE: Patience = Patience { term: Duration::from_secs(10), kill: Duration::from_secs(5) };

/// Whether any process is still in the group `pgid`.
fn group_alive(pgid: u32) -> bool {
    Command::new("kill").arg("-0").arg("--").arg(format!("-{pgid}")).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

/// Stops the group `pgid` (the program and whatever it started): the polite signal, then the kill after `patience.term`.
/// `signal_with` is the program that sends the signals (`kill`). Ok only when no process of the group is left.
fn stop_group(pgid: u32, mut child: Option<&mut Child>, signal_with: &str, patience: Patience) -> Result<(), String> {
    let group = format!("-{pgid}");
    let signal = |name: &str| Command::new(signal_with).arg(name).arg("--").arg(&group).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    let main_gone = |child: &mut Option<&mut Child>| child.as_mut().is_none_or(|c| matches!(c.try_wait(), Ok(Some(_))));
    if !signal("-TERM") {
        log::warn!("couldn't send the stop signal to the service (group {pgid})");
    }
    let end = Instant::now() + patience.term;
    while Instant::now() < end {
        if main_gone(&mut child) && !group_alive(pgid) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    if !signal("-KILL") {
        // The group could not be killed: at least the main process, and the verdict comes from looking at the group.
        if let Some(Err(e)) = child.as_mut().map(|c| c.kill()) {
            log::warn!("couldn't kill the service (pid {pgid}): {e}");
        }
    }
    let end = Instant::now() + patience.kill;
    while !(main_gone(&mut child) && !group_alive(pgid)) && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(50));
    }
    if !main_gone(&mut child) {
        let error = format!("the service (pid {pgid}) is still running after the stop and kill signals");
        log::error!("{error}");
        return Err(error);
    }
    if group_alive(pgid) {
        let error = format!("the service (process group {pgid}) is still running after the stop and kill signals");
        log::error!("{error}");
        return Err(error);
    }
    Ok(())
}

/// Stops the group of a program that has already ended, and only then takes it out of the record: if the group does
/// not stop, the record stays, so the launcher still knows something of its own is alive.
fn forget_after_group_stop(pid: u32, signal_with: &str, patience: Patience) -> Result<(), String> {
    stop_group(pid, None, signal_with, patience)?;
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner).retain(|(_, _, child)| child.id() != pid);
    Ok(())
}

/// Stops what the launcher started in `child`'s group. On failure the child is handed back to be kept in the record.
fn terminate(mut child: Child, signal_with: &str, patience: Patience) -> Result<(), (Child, String)> {
    let pgid = child.id();
    match stop_group(pgid, Some(&mut child), signal_with, patience) {
        Ok(()) => Ok(()),
        Err(error) => Err((child, error)),
    }
}

/// Stops every service the launcher started whose record `matches`. A service that does not stop stays in the record
/// (so a later stop tries again) and the error says so. Ok(true) when at least one was stopped.
fn stop_matching(matches: impl Fn(&str, &Path, u32) -> bool, signal_with: &str, patience: Patience) -> Result<bool, String> {
    let taken: Vec<(String, PathBuf, Child)> = {
        let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
        let (stop, keep): (Vec<_>, Vec<_>) = running.drain(..).partition(|(id, own, child)| matches(id, own, child.id()));
        *running = keep;
        stop
    };
    let any = !taken.is_empty();
    let mut errors = Vec::new();
    for (id, own, child) in taken {
        if let Err((child, error)) = terminate(child, signal_with, patience) {
            errors.push(format!("{id}: {error}"));
            RUNNING.lock().unwrap_or_else(PoisonError::into_inner).push((id, own, child));
        }
    }
    if errors.is_empty() { Ok(any) } else { Err(errors.join("; ")) }
}

fn stop_pid(pid: u32) -> Result<(), String> {
    stop_matching(|_, _, p| p == pid, "kill", PATIENCE).map(|_| ())
}

/// Stops the service the launcher started from `folder`, if it is still running. Ok(true) when one was; an error when
/// one could not be stopped.
pub fn stop_in(folder: &Path) -> Result<bool, String> {
    stop_matching(|_, own, _| own == folder, "kill", PATIENCE)
}

/// Stops every service the launcher started from under `apps`: called when the backend that unpacked them closes.
pub fn stop_under(apps: &Path) -> Result<(), String> {
    stop_matching(|_, own, _| own.starts_with(apps), "kill", PATIENCE).map(|_| ())
}

/// Ids of the services that are running now.
#[cfg(test)]
fn running_ids() -> Vec<String> {
    let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
    running.iter_mut().filter_map(|(id, _, child)| matches!(child.try_wait(), Ok(None)).then(|| id.clone())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The test binary itself plays the program that listens: started with `SHIFT_SERVICE_HELPER=<port>` it serves
    /// `200 OK` on that loopback port until it is killed.
    #[test]
    fn service_helper() {
        let Ok(port) = std::env::var("SHIFT_SERVICE_HELPER") else { return };
        let listener = std::net::TcpListener::bind(("127.0.0.1", port.parse().unwrap_or(0))).unwrap();
        for stream in listener.incoming().flatten() {
            use std::io::{Read, Write};
            let mut stream = stream;
            let mut buffer = [0u8; 256];
            let _ = stream.read(&mut buffer);
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\n\r\nok");
        }
    }

    /// The tests share the registry and look for free ports: one at a time.
    fn lock() -> std::sync::MutexGuard<'static, ()> {
        static SERIAL: Mutex<()> = Mutex::new(());
        SERIAL.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn free_port() -> u16 {
        std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
    }

    fn service(port: u16) -> Service {
        Service { args: &[], env: &[], port, path: "/", status: &[200] }
    }

    fn helper(port: u16, marker: Option<&Path>) -> Command {
        let mut cmd = match marker {
            Some(marker) => {
                let mut cmd = Command::new("sh");
                cmd.arg("-c").arg(format!("touch '{}'; exec \"$0\" \"$@\"", marker.display())).arg(std::env::current_exe().unwrap());
                cmd
            }
            None => Command::new(std::env::current_exe().unwrap()),
        };
        cmd.args(["--exact", "install::servizio::tests::service_helper", "--nocapture"]).env("SHIFT_SERVICE_HELPER", port.to_string());
        cmd
    }

    fn gone(port: u16) -> bool {
        (0..40).any(|_| {
            std::thread::sleep(Duration::from_millis(100));
            !port_in_use(port)
        })
    }

    #[test]
    fn the_administrator_is_refused() {
        assert!(refuse_root(0).is_err());
        assert!(refuse_root(1000).is_ok());
    }

    #[test]
    fn the_program_that_answers_is_the_one_the_launcher_started_and_it_is_stopped_on_request() {
        let _serial = lock();
        let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
        let folder = dir.path().join("app");
        std::fs::create_dir_all(&folder).unwrap();
        start("demo", &folder, helper(port, None), &service(port), &dir.path().join("log"), Duration::from_secs(20)).unwrap();
        assert!(running_ids().contains(&"demo".to_owned()));
        assert_eq!(stop_in(&folder), Ok(true), "a service the launcher started is stopped before an update or a removal");
        assert!(gone(port), "the port is free again");
        assert!(!running_ids().contains(&"demo".to_owned()));
    }

    #[test]
    fn a_nested_archive_service_stops_by_its_installation_root() {
        use artcraft_launcher_core::archivi_linux::Limits;
        use artcraft_launcher_core::pending::{ArchiveLayout, UserFolder};

        let _serial = lock();
        let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
        let recipe = ArchiveRecipe {
            id: "nested-service",
            repo: "example/nested-service",
            layout: ArchiveLayout {
                entry: "bin/server",
                keep: &[],
                user_folders: &[UserFolder { path: "data", shipped: &[] }],
                libraries: &[],
                plain_path_only: false,
            },
            icon: None,
            categories: "",
            wm_class: None,
            programs: &[],
            limits: Limits { entries: 10, bytes: 1024 },
            flat: true,
            service: Some(service(port)),
            secrets: &[],
            entry_from: None,
            deb_root: Some("usr/share/nested-service"),
            receipts: &[],
        };
        let folder = dir.path().join(recipe.id);
        let bin = folder.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let mut cmd = helper(port, None);
        cmd.current_dir(&bin);
        start_archive(&recipe, &folder.join(recipe.layout.entry), cmd, recipe.service.as_ref().unwrap(), &dir.path().join("log")).unwrap();

        let stopped = stop_in(&folder);
        // Clean up the child even if it was mistakenly registered under bin/.
        if stopped == Ok(false) {
            stop_under(&folder).unwrap();
        }
        assert_eq!(stopped, Ok(true));
        assert!(gone(port));
        assert!(folder.join("data").is_dir());
        assert!(!bin.join("data").exists());
    }

    #[test]
    fn a_program_that_never_answers_is_stopped_and_the_start_fails() {
        let _serial = lock();
        let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
        let mut sleeper = Command::new("sleep");
        sleeper.arg("60");
        let error = start("silent", dir.path(), sleeper, &service(port), &dir.path().join("log"), Duration::from_millis(800)).unwrap_err();
        assert!(error.contains("didn't answer"), "{error}");
        assert!(running_ids().iter().all(|id| id != "silent"), "the failed check left nothing running");
    }

    #[test]
    fn a_port_somebody_else_listens_on_is_not_taken_for_the_service() {
        let _serial = lock();
        let (dir, marker) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap().keep().join("started"));
        let other = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = other.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in other.incoming().flatten() {
                use std::io::Write;
                let mut stream = stream;
                let _ = stream.write_all(b"HTTP/1.1 200 OK\r\n\r\nthe other program");
            }
        });
        let error =
            start("busy", dir.path(), helper(port, Some(&marker)), &service(port), &dir.path().join("log"), Duration::from_secs(2)).unwrap_err();
        assert!(error.contains("already in use"), "{error}");
        assert!(!marker.exists(), "the program was not even started");
    }

    #[test]
    fn an_answer_from_another_process_that_takes_the_port_later_is_refused() {
        let _serial = lock();
        let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
        // the program the launcher starts never listens; another process takes the port a moment later
        let squatter = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            let listener = std::net::TcpListener::bind(("127.0.0.1", port)).unwrap();
            listener.set_nonblocking(true).unwrap();
            let end = Instant::now() + Duration::from_secs(4);
            while Instant::now() < end {
                if let Ok((mut stream, _)) = listener.accept() {
                    use std::io::Write;
                    let _ = stream.write_all(b"HTTP/1.1 200 OK\r\n\r\nsquatter");
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        let mut sleeper = Command::new("sleep");
        sleeper.arg("60");
        let error = start("squat", dir.path(), sleeper, &service(port), &dir.path().join("log"), Duration::from_secs(2)).unwrap_err();
        assert!(error.contains("not the program the launcher started"), "{error}");
        squatter.join().unwrap();
        assert!(running_ids().iter().all(|id| id != "squat"));
    }

    #[test]
    fn what_the_service_started_stops_with_it() {
        let _serial = lock();
        let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
        let (folder, pidfile) = (dir.path().join("app"), dir.path().join("child.pid"));
        std::fs::create_dir_all(&folder).unwrap();
        // a program that leaves a helper process behind, as a shell wrapper does
        let mut cmd = Command::new("sh");
        cmd.arg("-c")
            .arg(format!("sleep 300 & echo $! > '{}'; exec \"$0\" \"$@\"", pidfile.display()))
            .arg(std::env::current_exe().unwrap())
            .args(["--exact", "install::servizio::tests::service_helper", "--nocapture"])
            .env("SHIFT_SERVICE_HELPER", port.to_string());
        start("group", &folder, cmd, &service(port), &dir.path().join("log"), Duration::from_secs(20)).unwrap();
        let child: u32 = std::fs::read_to_string(&pidfile).unwrap().trim().parse().unwrap();
        assert!(Path::new(&format!("/proc/{child}")).exists(), "the helper process runs");
        assert_eq!(stop_in(&folder), Ok(true));
        let ended = (0..40).any(|_| {
            std::thread::sleep(Duration::from_millis(100));
            std::fs::read_to_string(format!("/proc/{child}/stat")).map_or(true, |stat| stat.contains(") Z"))
        });
        assert!(ended, "the process the service left behind is stopped too");
    }

    #[test]
    fn when_the_main_process_ends_first_what_it_started_is_stopped_and_the_start_fails() {
        let _serial = lock();
        let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
        let pidfile = dir.path().join("child.pid");
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(format!("sleep 300 & echo $! > '{}'; exit 0", pidfile.display()));
        let error = start("early", dir.path(), cmd, &service(port), &dir.path().join("log"), Duration::from_secs(5)).unwrap_err();
        assert!(error.contains("stopped on its own"), "{error}");
        let child: u32 = std::fs::read_to_string(&pidfile).unwrap().trim().parse().unwrap();
        let ended = (0..40).any(|_| {
            std::thread::sleep(Duration::from_millis(100));
            std::fs::read_to_string(format!("/proc/{child}/stat")).map_or(true, |stat| stat.contains(") Z"))
        });
        assert!(ended, "the process the program left behind is stopped");
    }

    #[test]
    fn a_stop_that_fails_is_an_error_and_the_service_stays_in_the_record() {
        let _serial = lock();
        let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
        let folder = dir.path().join("app");
        std::fs::create_dir_all(&folder).unwrap();
        let mut cmd = Command::new("sh");
        cmd.arg("-c")
            .arg("sleep 300 & exec \"$0\" \"$@\"")
            .arg(std::env::current_exe().unwrap())
            .args(["--exact", "install::servizio::tests::service_helper", "--nocapture"])
            .env("SHIFT_SERVICE_HELPER", port.to_string());
        start("stubborn", &folder, cmd, &service(port), &dir.path().join("log"), Duration::from_secs(20)).unwrap();
        // the group signals can't be sent (the sender is `false`): the main process is killed by the fallback, but
        // what it left in the group lives on, and the stop must say so, not report success
        let quick = Patience { term: Duration::from_millis(300), kill: Duration::from_millis(300) };
        let result = stop_matching(|_, own, _| own == folder, "false", quick);
        assert!(result.is_err(), "{result:?}");
        assert!(RUNNING.lock().unwrap().iter().any(|(id, _, _)| id == "stubborn"), "it is still recorded, so a later stop can try again");
        assert_eq!(stop_in(&folder), Ok(true), "and the real stop works");
        assert!(gone(port));
    }

    #[test]
    fn a_group_left_behind_by_an_ended_program_stays_in_the_record_until_it_is_stopped() {
        let _serial = lock();
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("app");
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg("sleep 300 & exit 0").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
        let mut child = cmd.spawn().unwrap();
        let pid = child.id();
        child.wait().unwrap();
        RUNNING.lock().unwrap().push(("leftover".to_owned(), folder.clone(), child));
        // the signals can't be sent: the stop fails, and the record must still be there
        let quick = Patience { term: Duration::from_millis(300), kill: Duration::from_millis(300) };
        assert!(forget_after_group_stop(pid, "false", quick).is_err());
        assert!(RUNNING.lock().unwrap().iter().any(|(id, _, _)| id == "leftover"), "the launcher still knows it");
        // a real stop works, and then the record goes
        assert_eq!(stop_in(&folder), Ok(true));
        assert!(!group_alive(pid));
        assert!(RUNNING.lock().unwrap().iter().all(|(id, _, _)| id != "leftover"));
    }

    #[test]
    fn closing_the_launcher_stops_the_services_it_started() {
        let _serial = lock();
        let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
        let folder = dir.path().join("app");
        std::fs::create_dir_all(&folder).unwrap();
        start("closing", &folder, helper(port, None), &service(port), &dir.path().join("log"), Duration::from_secs(20)).unwrap();
        stop_under(dir.path()).unwrap();
        assert!(gone(port));
    }
}
