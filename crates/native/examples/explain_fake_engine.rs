//! A stand-in for the explanation engine's start-up program, used by the contract tests of
//! `artcraft-launcher-native` (`tests/it/explain.rs`). A real process with a real socket, std only.
//!
//! It keeps the contract of `docs/explain-module.md`: key on the first line of standard input,
//! `{"ready":true,"port":N}` once it listens, requests only with the key and the right `Host` and no
//! `Origin`, a provider other than `ollama` refused, exit when standard input closes. What it answers
//! is scripted by the arguments the test gives it:
//!
//! - `--answers FILE`: `[{"contains": "...", "answer": "..."}]`, the answer of the first entry whose
//!   `contains` is in the question;
//! - `--behavior NAME`: `ok`, `die` (prints the key to standard error and exits before it is ready),
//!   `no-guard` (accepts anything), `prepare-error`, `never-indexed` (always 425), `noisy` (writes a
//!   megabyte to standard output at every request), `echo-error` (answers a question with HTTP 500 and
//!   the request's own `Authorization` header in the body), `grandchild` (starts a process that sleeps and
//!   writes its pid to `--pidfile`), `sleeper` (the answer to a question takes a minute);
//! - `--sleep-forever`: the grandchild itself.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

fn arg(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|arg| arg == name).and_then(|at| args.get(at + 1)).cloned()
}

fn all(name: &str) -> Vec<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().enumerate().filter(|(_, arg)| *arg == name).filter_map(|(at, _)| args.get(at + 1).cloned()).collect()
}

struct Request {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: String,
}

fn read_request(stream: &mut TcpStream) -> Option<Request> {
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let mut parts = line.split_whitespace();
    let (method, path) = (parts.next()?.to_string(), parts.next()?.to_string());
    let mut headers = Vec::new();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).ok()?;
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        let (name, value) = header.split_once(':')?;
        headers.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
    }
    let length: usize = headers.iter().find(|(name, _)| name == "content-length").and_then(|(_, value)| value.parse().ok()).unwrap_or(0);
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body).ok()?;
    Some(Request { method, path, headers, body: String::from_utf8_lossy(&body).into_owned() })
}

fn reply(stream: &mut TcpStream, status: u16, content_type: &str, body: &str) {
    let _ =
        write!(stream, "HTTP/1.1 {status} X\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}

fn chunked(stream: &mut TcpStream, content_type: &str, pieces: &[&str]) {
    let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n");
    for piece in pieces {
        let _ = write!(stream, "{:x}\r\n{piece}\r\n", piece.len());
        let _ = stream.flush();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let _ = write!(stream, "0\r\n\r\n");
}

fn header<'a>(request: &'a Request, name: &str) -> Option<&'a str> {
    request.headers.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
}

fn main() {
    if std::env::args().any(|arg| arg == "--sleep-forever") {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(3600));
        }
    }
    let behavior = arg("--behavior").unwrap_or_else(|| "ok".into());
    let mut key = String::new();
    let _ = std::io::stdin().read_line(&mut key);
    let key = key.trim().to_string();
    if key.len() < 32 {
        eprintln!("key too short");
        std::process::exit(2);
    }
    if behavior == "die" {
        println!("starting");
        eprintln!("cannot start with key {key}: no such file");
        std::process::exit(3);
    }
    // Exit by itself when standard input closes (the launcher is gone, or asked).
    std::thread::spawn(|| {
        let mut sink = [0u8; 64];
        while std::io::stdin().read(&mut sink).is_ok_and(|read| read > 0) {}
        std::process::exit(0);
    });
    if behavior == "grandchild" {
        let exe = std::env::current_exe().expect("exe");
        let mut child = std::process::Command::new(exe)
            .arg("--sleep-forever")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("grandchild");
        if let Some(path) = arg("--pidfile") {
            std::fs::write(path, child.id().to_string()).expect("pidfile");
        }
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
    let answers: Vec<(String, String)> = arg("--answers")
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str::<Vec<serde_json::Value>>(&text).ok())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|entry| Some((entry.get("contains")?.as_str()?.to_string(), entry.get("answer")?.as_str()?.to_string())))
        .collect();
    let read_root = arg("--read-root").unwrap_or_default();
    let models = all("--allow-model");
    let args: Vec<String> = std::env::args().skip(1).collect();
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    println!("some banner line");
    println!("{{\"ready\":true,\"port\":{port}}}");
    let _ = std::io::stdout().flush();
    let indexed = Arc::new(AtomicBool::new(false));
    let questions = Arc::new(Mutex::new(Vec::<String>::new()));
    let (answers, args) = (Arc::new(answers), Arc::new(args));
    for stream in listener.incoming().flatten() {
        let (indexed, questions, answers, args, key, behavior, read_root, models) =
            (indexed.clone(), questions.clone(), answers.clone(), args.clone(), key.clone(), behavior.clone(), read_root.clone(), models.clone());
        std::thread::spawn(move || {
            let mut stream = stream;
            let Some(request) = read_request(&mut stream) else { return };
            if behavior == "noisy" {
                let line = format!("{}\n", "x".repeat(1023));
                for _ in 0..1024 {
                    print!("{line}");
                }
                let _ = std::io::stdout().flush();
            }
            let guarded = behavior != "no-guard";
            if guarded {
                if header(&request, "host") != Some(&format!("127.0.0.1:{port}")) {
                    return reply(&mut stream, 421, "application/json", r#"{"error":"Host"}"#);
                }
                if header(&request, "origin").is_some() {
                    return reply(&mut stream, 403, "application/json", r#"{"error":"browser"}"#);
                }
                if header(&request, "authorization") != Some(&format!("Bearer {key}")) {
                    return reply(&mut stream, 401, "application/json", r#"{"error":"key"}"#);
                }
            }
            let body: serde_json::Value = serde_json::from_str(&request.body).unwrap_or_default();
            let field = |name: &str| body.get(name).and_then(|value| value.as_str()).unwrap_or_default().to_string();
            let post = request.method == "POST";
            let source_ok = std::fs::canonicalize(field("repo_url"))
                .ok()
                .zip(std::fs::canonicalize(&read_root).ok())
                .is_some_and(|(dir, root)| dir.starts_with(root));
            let checked = |stream: &mut TcpStream| -> bool {
                if guarded && field("provider") != "ollama" {
                    reply(stream, 400, "application/json", r#"{"error":"provider"}"#);
                    return false;
                }
                if guarded && (field("provider") == "ollama" && !models.contains(&field("model")) || field("type") != "local" || !source_ok) {
                    reply(stream, 400, "application/json", r#"{"error":"request not allowed"}"#);
                    return false;
                }
                true
            };
            match (request.method.as_str(), request.path.as_str()) {
                ("GET", "/health") => {
                    let mut env: Vec<String> = std::env::vars_os().map(|(name, _)| name.to_string_lossy().into_owned()).collect();
                    env.sort();
                    let info = serde_json::json!({ "status": "ok", "args": *args, "env": env, "cwd": std::env::current_dir().ok(), "pid": std::process::id() });
                    reply(&mut stream, 200, "application/json", &info.to_string());
                }
                ("POST", "/repo/prepare") if post => {
                    if !checked(&mut stream) {
                        return;
                    }
                    if behavior == "prepare-error" {
                        return chunked(
                            &mut stream,
                            "text/event-stream",
                            &[": indexing-start\n\n", "event: error\ndata: {\"error\": \"No valid documents with embeddings found\"}\n\n"],
                        );
                    }
                    indexed.store(true, Ordering::SeqCst);
                    chunked(
                        &mut stream,
                        "text/event-stream",
                        &[": indexing-start\n\n", "event: progress\ndata: {\"elapsed_sec\": 10}\n\n", "event: done\ndata: ok\n\n"],
                    );
                }
                ("POST", "/chat/completions/stream") if post => {
                    if !checked(&mut stream) {
                        return;
                    }
                    if behavior == "never-indexed" || !indexed.load(Ordering::SeqCst) {
                        return reply(&mut stream, 425, "application/json", r#"{"detail":"Repo is not indexed yet"}"#);
                    }
                    let question = body
                        .get("messages")
                        .and_then(|messages| messages.get(0))
                        .and_then(|message| message.get("content"))
                        .and_then(|content| content.as_str())
                        .unwrap_or_default()
                        .to_string();
                    if let Ok(mut seen) = questions.lock() {
                        seen.push(question.clone());
                    }
                    if behavior == "echo-error" {
                        let auth = header(&request, "authorization").unwrap_or_default().to_string();
                        return reply(
                            &mut stream,
                            500,
                            "application/json",
                            &serde_json::json!({ "detail": format!("bad request, headers: {auth}") }).to_string(),
                        );
                    }
                    if behavior == "sleeper" {
                        std::thread::sleep(std::time::Duration::from_secs(60));
                    }
                    let answer = answers
                        .iter()
                        .find(|(contains, _)| question.contains(contains.as_str()))
                        .map_or("I could not find it.", |(_, answer)| answer.as_str());
                    let middle = answer.char_indices().nth(answer.chars().count() / 2).map_or(0, |(at, _)| at);
                    chunked(&mut stream, "text/event-stream", &[&answer[..middle], &answer[middle..]]);
                }
                _ => reply(&mut stream, 404, "application/json", r#"{"error":"path"}"#),
            }
        });
    }
}
