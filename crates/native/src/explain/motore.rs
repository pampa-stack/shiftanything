//! The explanation engine as a child process: started with an environment built from nothing and a key on
//! its standard input, found ready by one line on its standard output, called over HTTP on `127.0.0.1`.
//!
//! What the module needs from the engine's start-up program is in `docs/explain-module.md`:
//! it reads the key from the first line of its standard input, exits by itself when that input closes,
//! prints `{"ready":true,"port":N}` once it listens, and answers only requests with the key.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::local_http::{Reply, agent, error_text, excerpt, get, loopback_base, post, post_truncated};

/// How the engine is started. The program and its fixed arguments describe the installed layout
/// (the engine's own folder, its configuration, the vocabulary of `tiktoken`, the port); the rest is
/// added by the module.
#[derive(Debug, Clone)]
pub struct EngineLaunch {
    pub program: PathBuf,
    pub fixed_args: Vec<OsString>,
    /// `<data>/explain-engine`: the engine's `home/`, its working folder and its log live under it.
    pub data_dir: PathBuf,
    /// The folder the engine may read sources from (`--read-root`).
    pub sources_root: PathBuf,
    /// Where Ollama listens (`--ollama-host`), a loopback address.
    pub ollama_base: String,
    /// The models the engine may use (`--allow-model`).
    pub models: Vec<String>,
    pub ready_timeout: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// Could not start, or never said it was ready.
    Start(String),
    /// Said what it is but does not behave as the guard of the engine does.
    Guard(String),
    /// Stopped (by the user, or because it died).
    Died {
        status: String,
        last_output: Vec<String>,
    },
    /// The answer to a request.
    Request(String),
    Cancelled,
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EngineError::Start(why) | EngineError::Guard(why) | EngineError::Request(why) => write!(out, "{why}"),
            EngineError::Died { status, last_output } if last_output.is_empty() => write!(out, "the engine stopped ({status})"),
            EngineError::Died { status, last_output } => write!(out, "the engine stopped ({status}): {}", last_output.join(" | ")),
            EngineError::Cancelled => write!(out, "cancelled"),
        }
    }
}

/// The key of one run. Its `Debug` and `Display` never show it.
#[derive(Clone)]
struct Key(String);

impl std::fmt::Debug for Key {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("Key(…)")
    }
}

impl Key {
    fn random() -> Result<Self, EngineError> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|why| EngineError::Start(format!("couldn't get random numbers for the key ({why})")))?;
        Ok(Self(bytes.iter().map(|byte| format!("{byte:02x}")).collect()))
    }

    /// `text` with the key, if it is there, taken out.
    fn redact(&self, text: &str) -> String {
        text.replace(&self.0, "[key]")
    }
}

type Tail = Arc<Mutex<VecDeque<String>>>;

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Ends the engine from another thread: a cancel stops the read that waits for an answer.
#[derive(Clone)]
pub struct Stopper {
    /// None for an engine that was started by someone else ([`Engine::attach`], the quality trial).
    child: Option<Arc<Mutex<Child>>>,
    stdin: Arc<Mutex<Option<ChildStdin>>>,
    stopped: Arc<AtomicBool>,
}

impl Stopper {
    /// Closes the engine's standard input, which makes it exit; after a short wait, kills it (the
    /// whole group of processes on Unix) and waits for it so no zombie is left.
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        drop(lock(&self.stdin).take());
        let Some(child) = &self.child else { return };
        let mut child = lock(child);
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            if matches!(child.try_wait(), Ok(Some(_))) {
                #[cfg(unix)]
                kill_group(child.id());
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        #[cfg(unix)]
        kill_group(child.id());
        let _ = child.kill();
        let _ = child.wait();
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }

    fn exited(&self) -> Option<std::process::ExitStatus> {
        self.child.as_ref().and_then(|child| lock(child).try_wait().ok().flatten())
    }
}

/// Signals the whole group the engine was started in (it is its own leader), so a helper it started
/// does not outlive it.
#[cfg(unix)]
fn kill_group(pid: u32) {
    use rustix::process::{Pid, Signal, kill_process_group};
    if let Some(group) = i32::try_from(pid).ok().and_then(Pid::from_raw) {
        let _ = kill_process_group(group, Signal::KILL);
    }
}

pub struct Engine {
    stopper: Stopper,
    port: u16,
    key: Key,
    last_used: Mutex<Instant>,
    tail: Tail,
}

impl std::fmt::Debug for Engine {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("Engine").field("port", &self.port).finish_non_exhaustive()
    }
}

/// The environment of the engine, from nothing: what it needs to run and nothing of the user's.
fn clean_environment(cmd: &mut Command, data: &Path, empty_path: &Path) {
    let home = data.join("home");
    cmd.env_clear();
    cmd.env("PATH", empty_path).env("LOG_FILE_PATH", data.join("logs").join("engine.log")).env("NODE_ENV", "production");
    #[cfg(windows)]
    {
        // Python's sockets and random numbers need these on Windows; `APPDATA` is where it keeps its data.
        cmd.env("APPDATA", &home).env("USERPROFILE", &home).env("LOCALAPPDATA", &home);
        for name in ["SYSTEMROOT", "SYSTEMDRIVE"] {
            if let Some(value) = std::env::var_os(name) {
                cmd.env(name, value);
            }
        }
        cmd.env("TEMP", data.join("tmp")).env("TMP", data.join("tmp"));
    }
    #[cfg(not(windows))]
    {
        cmd.env("HOME", &home).env("TMPDIR", data.join("tmp"));
    }
}

fn spawn_tail(reader: impl std::io::Read + Send + 'static, key: Key, tail: Tail, lines: Option<mpsc::Sender<String>>) {
    std::thread::spawn(move || {
        // Reads to the end of the stream, whatever the starter does: a pipe nobody empties would
        // block the engine in the middle of a question.
        for line in BufReader::new(reader).lines().map_while(Result::ok) {
            if let Some(lines) = &lines {
                let _ = lines.send(line.clone());
            }
            let mut tail = lock(&tail);
            tail.push_back(excerpt(&key.redact(&line)));
            while tail.len() > 20 {
                tail.pop_front();
            }
        }
    });
}

#[derive(serde::Deserialize)]
struct Ready {
    ready: bool,
    port: u16,
}

impl Engine {
    pub fn start(launch: &EngineLaunch, cancel: &AtomicBool) -> Result<Engine, EngineError> {
        let ollama = loopback_base(&launch.ollama_base).map_err(EngineError::Start)?;
        let key = Key::random()?;
        let empty_path = launch.data_dir.join("empty-path");
        for dir in [
            launch.data_dir.join("home"),
            launch.data_dir.join("work"),
            launch.data_dir.join("logs"),
            launch.data_dir.join("tmp"),
            empty_path.clone(),
        ] {
            std::fs::create_dir_all(&dir).map_err(|why| EngineError::Start(format!("couldn't create {} ({why})", dir.display())))?;
        }
        let mut cmd = Command::new(&launch.program);
        cmd.args(&launch.fixed_args)
            .arg("--read-root")
            .arg(&launch.sources_root)
            .arg("--workdir")
            .arg(launch.data_dir.join("work"))
            .arg("--ollama-host")
            .arg(&ollama);
        for model in &launch.models {
            cmd.arg("--allow-model").arg(model);
        }
        clean_environment(&mut cmd, &launch.data_dir, &empty_path);
        cmd.current_dir(launch.data_dir.join("work")).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut child = cmd.spawn().map_err(|why| EngineError::Start(format!("couldn't start {} ({why})", launch.program.display())))?;
        let (Some(mut stdin), Some(stdout), Some(stderr)) = (child.stdin.take(), child.stdout.take(), child.stderr.take()) else {
            let _ = child.kill();
            return Err(EngineError::Start("the engine's pipes are missing".into()));
        };
        let tail: Tail = Arc::default();
        let stopper =
            Stopper { child: Some(Arc::new(Mutex::new(child))), stdin: Arc::new(Mutex::new(None)), stopped: Arc::new(AtomicBool::new(false)) };
        if let Err(why) = writeln!(stdin, "{}", key.0).and_then(|()| stdin.flush()) {
            stopper.stop();
            return Err(EngineError::Start(format!("couldn't give the engine its key ({why})")));
        }
        *lock(&stopper.stdin) = Some(stdin);
        let (lines, seen) = mpsc::channel();
        spawn_tail(stdout, key.clone(), tail.clone(), Some(lines));
        spawn_tail(stderr, key.clone(), tail.clone(), None);
        let started = Instant::now();
        let mut read = 0usize;
        loop {
            if cancel.load(Ordering::SeqCst) {
                stopper.stop();
                return Err(EngineError::Cancelled);
            }
            match seen.recv_timeout(Duration::from_millis(200)) {
                Ok(line) => {
                    read += 1;
                    if let Ok(Ready { ready: true, port }) = serde_json::from_str::<Ready>(line.trim()) {
                        if port < 1024 {
                            stopper.stop();
                            return Err(EngineError::Start(format!("the engine says it listens on port {port}")));
                        }
                        return Ok(Engine { stopper, port, key, last_used: Mutex::new(Instant::now()), tail });
                    }
                    if read >= 64 {
                        stopper.stop();
                        return Err(EngineError::Start("the engine printed 64 lines and was not ready".into()));
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                // Standard output closed and no ready line: do not spin until the exit shows or the time is up.
                Err(RecvTimeoutError::Disconnected) => std::thread::sleep(Duration::from_millis(200)),
            }
            if let Some(status) = stopper.exited() {
                std::thread::sleep(Duration::from_millis(200));
                let last_output: Vec<String> = lock(&tail).iter().cloned().collect();
                stopper.stop();
                return Err(EngineError::Died { status: status.to_string(), last_output });
            }
            if started.elapsed() > launch.ready_timeout {
                stopper.stop();
                return Err(EngineError::Start(format!("the engine was not ready after {} seconds", launch.ready_timeout.as_secs())));
            }
        }
    }

    /// An engine somebody else started and keeps (the prototype of the quality trial): the key and
    /// the port are all there is, and `stop` does nothing to it.
    pub fn attach(port: u16, key: &str) -> Engine {
        let stopper = Stopper { child: None, stdin: Arc::new(Mutex::new(None)), stopped: Arc::new(AtomicBool::new(false)) };
        Engine { stopper, port, key: Key(key.to_string()), last_used: Mutex::new(Instant::now()), tail: Arc::default() }
    }

    pub fn stopper(&self) -> Stopper {
        self.stopper.clone()
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    fn base(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn touch(&self) {
        *lock(&self.last_used) = Instant::now();
    }

    pub fn idle_for(&self) -> Duration {
        lock(&self.last_used).elapsed()
    }

    /// Stops the engine when it has had no work for `max`. Returns true when it stopped it.
    pub fn stop_if_idle(&self, max: Duration) -> bool {
        let idle = self.idle_for() >= max;
        if idle {
            self.stopper.stop();
        }
        idle
    }

    /// The last lines the engine printed (key taken out), for an error message.
    pub fn last_output(&self) -> Vec<String> {
        lock(&self.tail).iter().cloned().collect()
    }

    /// What the engine said, short, on one line, and without the key if it echoed it.
    fn said(&self, text: &str) -> String {
        self.key.redact(&error_text(text))
    }

    fn auth(&self) -> String {
        format!("Bearer {}", self.key.0)
    }

    /// Turns a transport failure into "the engine died" when it did.
    fn failed(&self, why: String) -> EngineError {
        if self.stopper.is_stopped() {
            return EngineError::Cancelled;
        }
        match self.stopper.exited() {
            Some(status) => EngineError::Died { status: status.to_string(), last_output: self.last_output() },
            None => EngineError::Request(why),
        }
    }

    /// `GET /health`: the engine's answer, as text. A slow answer is not a dead engine (the guard
    /// answered every call during a generation of 40 minutes), so the caller also looks at the process.
    pub fn health(&self) -> Result<String, EngineError> {
        let auth = self.auth();
        let reply = get(&agent(Duration::from_secs(60)), &format!("{}/health", self.base()), &[("Authorization", &auth)], 1 << 16)
            .map_err(|why| self.failed(why))?;
        if reply.status != 200 {
            return Err(EngineError::Request(format!("/health answered HTTP {}", reply.status)));
        }
        self.touch();
        Ok(reply.body)
    }

    /// Before any source is sent: the engine must refuse a wrong key, a request from a browser, and a
    /// provider that is not Ollama, as its guard does. Not a proof that it is the guard, but a plain
    /// upstream engine, which accepts all of those, does not pass.
    pub fn self_check(&self) -> Result<(), EngineError> {
        let client = agent(Duration::from_secs(15));
        let url = format!("{}/health", self.base());
        let wrong = get(&client, &url, &[("Authorization", "Bearer 0")], 1 << 16).map_err(|why| self.failed(why))?;
        if wrong.status != 401 {
            return Err(EngineError::Guard(format!(
                "the engine answered HTTP {} to a wrong key instead of 401: it is not behind its guard",
                wrong.status
            )));
        }
        let auth = self.auth();
        let browser = get(&client, &url, &[("Authorization", &auth), ("Origin", "https://example.org")], 1 << 16).map_err(|why| self.failed(why))?;
        if browser.status != 403 {
            return Err(EngineError::Guard(format!("the engine answered HTTP {} to a request from a web page instead of 403", browser.status)));
        }
        let elsewhere =
            serde_json::json!({ "repo_url": self.base(), "type": "local", "provider": "openai", "model": "x", "language": "en" }).to_string();
        let provider = post(&client, &format!("{}/repo/prepare", self.base()), &[("Authorization", &auth)], &elsewhere, 1 << 16)
            .map_err(|why| self.failed(why))?;
        if provider.status != 400 {
            return Err(EngineError::Guard(format!("the engine answered HTTP {} to a provider that is not Ollama instead of 400", provider.status)));
        }
        let ok = get(&client, &url, &[("Authorization", &auth)], 1 << 16).map_err(|why| self.failed(why))?;
        if ok.status != 200 {
            return Err(EngineError::Guard(format!("/health answered HTTP {} to the right key", ok.status)));
        }
        self.touch();
        Ok(())
    }

    fn body(repo_dir: &Path, model: &str, prompt: Option<&str>) -> String {
        let mut body = serde_json::json!({ "repo_url": repo_dir, "type": "local", "provider": "ollama", "model": model, "language": "en" });
        if let (Some(prompt), Some(map)) = (prompt, body.as_object_mut()) {
            map.insert("messages".into(), serde_json::json!([{ "role": "user", "content": prompt }]));
        }
        body.to_string()
    }

    /// Makes the engine index the source folder (`POST /repo/prepare`, a stream of events): `done`
    /// is success, `error` carries the engine's reason.
    pub fn prepare(&self, repo_dir: &Path, model: &str, timeout: Duration, cancel: &AtomicBool) -> Result<(), EngineError> {
        self.touch();
        let client = agent(timeout);
        let auth = self.auth();
        let request = client.post(format!("{}/repo/prepare", self.base())).header("Content-Type", "application/json").header("Authorization", &auth);
        let mut response =
            request.send(Self::body(repo_dir, model, None).as_bytes()).map_err(|why| self.failed(format!("couldn't reach the engine ({why})")))?;
        let status = response.status().as_u16();
        if status != 200 {
            let mut text = String::new();
            let _ = std::io::Read::read_to_string(&mut response.body_mut().with_config().limit(1 << 16).reader(), &mut text);
            return Err(EngineError::Request(format!("indexing was refused (HTTP {status}): {}", self.said(&text))));
        }
        let reader = response.body_mut().with_config().limit(1 << 20).reader();
        let mut event = String::new();
        for line in BufReader::new(reader).lines() {
            if cancel.load(Ordering::SeqCst) || self.stopper.is_stopped() {
                return Err(EngineError::Cancelled);
            }
            let line = line.map_err(|why| self.failed(format!("the indexing stream broke ({why})")))?;
            if let Some(name) = line.strip_prefix("event:") {
                event = name.trim().to_string();
            } else if let Some(data) = line.strip_prefix("data:") {
                match event.as_str() {
                    "done" => {
                        self.touch();
                        return Ok(());
                    }
                    "error" => return Err(EngineError::Request(format!("the engine could not index the source: {}", self.said(data.trim())))),
                    _ => self.touch(),
                }
            }
        }
        Err(self.failed("the indexing stream ended without a result".into()))
    }

    /// One question: the engine searches the indexed files and the model answers. The answer is text.
    pub fn ask(&self, repo_dir: &Path, model: &str, prompt: &str, timeout: Duration) -> Result<String, EngineError> {
        self.touch();
        let client = agent(timeout);
        let auth = self.auth();
        let reply: Reply = post_truncated(
            &client,
            &format!("{}/chat/completions/stream", self.base()),
            &[("Authorization", &auth)],
            &Self::body(repo_dir, model, Some(prompt)),
            64 << 10,
        )
        .map_err(|why| self.failed(why))?;
        self.touch();
        match reply.status {
            200 => Ok(reply.body),
            425 => Err(EngineError::Request("the source is not indexed yet".into())),
            status => Err(EngineError::Request(format!("the engine answered HTTP {status}: {}", self.said(&reply.body)))),
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.stopper.stop();
    }
}
