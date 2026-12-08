//! The life of a program without a window (`artcraft_launcher_core::archivi_linux::Service`): started by the
//! launcher on the loopback address, "open" only when the program the launcher started is the one that answers,
//! and stopped when the check fails, before an update or a removal, and when the launcher closes.
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use artcraft_launcher_core::archivi_linux::Service;

use super::archivi_gz::answers_once;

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

/// Starts the service of `app_id` with `cmd` (already given its arguments, environment and folder) and waits up to
/// `limit` for it to answer. It succeeds only if the port was free before, the process is still ours and alive, and the
/// listener on the port belongs to it. On any failure the process is stopped before the error is returned.
pub fn start(app_id: &str, folder: &Path, mut cmd: Command, service: &Service, log: &Path, limit: Duration) -> Result<(), String> {
    refuse_root(own_uid().ok_or("couldn't tell which user runs the launcher")?)?;
    // A copy of ours from before (a window closed without the launcher) is stopped first; anyone else's is not touched.
    stop_in(folder);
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
                    running.retain(|(_, _, child)| child.id() != pid);
                    return Err(format!("The program stopped on its own ({status}) before it answered; its output is in {}", log.display()));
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
            stop_pid(pid);
            return Err(format!("The program didn't answer in time and was stopped: {last}"));
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

fn terminate(child: &mut Child) {
    let group = format!("-{}", child.id());
    // The program started in its own group (its pid is the group's id): signal the group, so what it started stops too.
    let signal = |name: &str| Command::new("kill").arg(name).arg("--").arg(&group).status().is_ok_and(|status| status.success());
    let group_alive = || Command::new("kill").arg("-0").arg("--").arg(&group).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    if !signal("-TERM") {
        log::warn!("couldn't send the stop signal to the service (pid {})", child.id());
    }
    let end = Instant::now() + Duration::from_secs(10);
    while Instant::now() < end {
        let main_gone = matches!(child.try_wait(), Ok(Some(_)));
        if main_gone && !group_alive() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    if !signal("-KILL") {
        let _ = child.kill();
    }
    if let Err(e) = child.wait() {
        log::warn!("couldn't wait for the service (pid {}) to end: {e}", child.id());
    }
    let end = Instant::now() + Duration::from_secs(5);
    while group_alive() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(50));
    }
    if group_alive() {
        log::error!("the service (group {}) is still running after the kill signal", child.id());
    }
}

fn stop_pid(pid: u32) {
    let taken: Vec<Child> = {
        let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
        let (stop, keep): (Vec<_>, Vec<_>) = running.drain(..).partition(|(_, _, child)| child.id() == pid);
        *running = keep;
        stop.into_iter().map(|(_, _, child)| child).collect()
    };
    for mut child in taken {
        terminate(&mut child);
    }
}

/// Stops the service the launcher started from `folder`, if it is still running. True when one was.
pub fn stop_in(folder: &Path) -> bool {
    let taken: Vec<Child> = {
        let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
        let (stop, keep): (Vec<_>, Vec<_>) = running.drain(..).partition(|(_, own, _)| own == folder);
        *running = keep;
        stop.into_iter().map(|(_, _, child)| child).collect()
    };
    let any = !taken.is_empty();
    for mut child in taken {
        terminate(&mut child);
    }
    any
}

/// Stops every service the launcher started from under `apps`: called when the backend that unpacked them closes.
pub fn stop_under(apps: &Path) {
    let taken: Vec<Child> = {
        let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
        let (stop, keep): (Vec<_>, Vec<_>) = running.drain(..).partition(|(_, own, _)| own.starts_with(apps));
        *running = keep;
        stop.into_iter().map(|(_, _, child)| child).collect()
    };
    for mut child in taken {
        terminate(&mut child);
    }
}

/// Ids of the services that are running now.
#[cfg(test)]
fn running_ids() -> Vec<String> {
    let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
    running.retain_mut(|(_, _, child)| matches!(child.try_wait(), Ok(None)));
    running.iter().map(|(id, _, _)| id.clone()).collect()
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
        let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
        let folder = dir.path().join("app");
        std::fs::create_dir_all(&folder).unwrap();
        start("demo", &folder, helper(port, None), &service(port), &dir.path().join("log"), Duration::from_secs(20)).unwrap();
        assert!(running_ids().contains(&"demo".to_owned()));
        assert!(stop_in(&folder), "a service the launcher started is stopped before an update or a removal");
        assert!(gone(port), "the port is free again");
        assert!(!running_ids().contains(&"demo".to_owned()));
    }

    #[test]
    fn a_program_that_never_answers_is_stopped_and_the_start_fails() {
        let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
        let mut sleeper = Command::new("sleep");
        sleeper.arg("60");
        let error = start("silent", dir.path(), sleeper, &service(port), &dir.path().join("log"), Duration::from_millis(800)).unwrap_err();
        assert!(error.contains("didn't answer"), "{error}");
        assert!(running_ids().iter().all(|id| id != "silent"), "the failed check left nothing running");
    }

    #[test]
    fn a_port_somebody_else_listens_on_is_not_taken_for_the_service() {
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
        assert!(stop_in(&folder));
        let ended = (0..40).any(|_| {
            std::thread::sleep(Duration::from_millis(100));
            std::fs::read_to_string(format!("/proc/{child}/stat")).map_or(true, |stat| stat.contains(") Z"))
        });
        assert!(ended, "the process the service left behind is stopped too");
    }

    #[test]
    fn closing_the_launcher_stops_the_services_it_started() {
        let (dir, port) = (tempfile::tempdir().unwrap(), free_port());
        let folder = dir.path().join("app");
        std::fs::create_dir_all(&folder).unwrap();
        start("closing", &folder, helper(port, None), &service(port), &dir.path().join("log"), Duration::from_secs(20)).unwrap();
        stop_under(dir.path());
        assert!(gone(port));
    }
}
