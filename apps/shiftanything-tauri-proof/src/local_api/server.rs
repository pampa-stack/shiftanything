//! Loopback-only HTTP/1 server. Checks run in order: Host, browser origin, key, permission.
use super::audit::{Audit, Entry};
use super::keys::{Granted, Keys, Permission};
use artcraft_launcher_core::ai_install::{AiRequest, AiTool, InstallScope};
use artcraft_launcher_core::automation::{LauncherUpdate, Operation, Request, Snapshot};
use artcraft_launcher_native::automation::{self, QueueError};
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::{Bytes, Incoming};
use hyper::header::{AUTHORIZATION, CACHE_CONTROL, CONTENT_TYPE, HOST, HeaderMap, HeaderValue, ORIGIN, WWW_AUTHENTICATE};
use hyper::{Method, StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Duration;

const MAX_BODY: usize = 8192;
const STALE_AFTER: u64 = 10;
const MAX_CONNECTIONS: usize = 32;
// A peer that trickles bytes must not hold one of the connection slots for long.
const BODY_TIMEOUT: Duration = Duration::from_secs(10);
const CONNECTION_TIMEOUT: Duration = Duration::from_secs(60);

/// The launcher's own update, driven the way the window drives it. An implementation takes no version, address or file from
/// the caller: it runs the same signed check and the same signed install the window's buttons run, and returns the state as it
/// is right after the call (the work goes on in the background).
pub trait UpdateControl: Send + Sync {
    fn state(&self) -> Result<LauncherUpdate, String>;
    fn check(&self) -> Result<Step, String>;
    fn install(&self) -> Result<Step, String>;
}

/// The state right after a step, and whether that very step started the work. A check or download already under way, a restart
/// waiting and a refusal are `started: false`: they must not be told as «started».
pub struct Step {
    pub update: LauncherUpdate,
    pub started: bool,
}

/// Everything a request may touch: keys, the action log, the launcher bridge folder, AI roots and the launcher's own update.
pub struct Context {
    pub keys: Arc<Keys>,
    pub audit: Arc<Audit>,
    pub bridge: PathBuf,
    pub ai_roots: Result<artcraft_launcher_native::ai_automation::AiAutomationRoots, String>,
    updates: Option<Arc<dyn UpdateControl>>,
    issued: Mutex<BTreeSet<String>>,
}

impl Context {
    pub fn new(
        keys: Arc<Keys>,
        audit: Arc<Audit>,
        bridge: PathBuf,
        ai_roots: Result<artcraft_launcher_native::ai_automation::AiAutomationRoots, String>,
        updates: Option<Arc<dyn UpdateControl>>,
    ) -> Self {
        Self { keys, audit, bridge, ai_roots, updates, issued: Mutex::default() }
    }
}

pub struct Server {
    address: SocketAddr,
    shutdown: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Server {
    /// Binds `127.0.0.1:port` (0 picks a free port) before returning, so a busy port is reported.
    pub fn start(port: u16, context: Arc<Context>) -> Result<Self, String> {
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|error| format!("Port {port} unavailable: {error}"))?;
        listener.set_nonblocking(true).map_err(|error| error.to_string())?;
        let address = listener.local_addr().map_err(|error| error.to_string())?;
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|error| error.to_string())?;
        let (shutdown, stop) = tokio::sync::oneshot::channel();
        let thread = std::thread::Builder::new()
            .name("local-api".into())
            .spawn(move || runtime.block_on(serve(listener, address.port(), context, stop)))
            .map_err(|error| error.to_string())?;
        Ok(Self { address, shutdown: Some(shutdown), thread: Some(thread) })
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

async fn serve(listener: std::net::TcpListener, port: u16, context: Arc<Context>, mut stop: tokio::sync::oneshot::Receiver<()>) {
    let Ok(listener) = tokio::net::TcpListener::from_std(listener) else { return };
    let slots = Arc::new(tokio::sync::Semaphore::new(MAX_CONNECTIONS));
    loop {
        let next = async {
            let slot = slots.clone().acquire_owned().await;
            (slot, listener.accept().await)
        };
        let (slot, accepted) = tokio::select! {
            _ = &mut stop => return,
            next = next => next,
        };
        let (Ok(slot), Ok((stream, _))) = (slot, accepted) else { continue };
        let context = context.clone();
        tokio::spawn(async move {
            let _slot = slot;
            let service = hyper::service::service_fn(move |request| handle(request, port, context.clone()));
            let connection = hyper::server::conn::http1::Builder::new()
                .timer(hyper_util::rt::TokioTimer::new())
                .header_read_timeout(Duration::from_secs(10))
                .serve_connection(hyper_util::rt::TokioIo::new(stream), service);
            let _ = tokio::time::timeout(CONNECTION_TIMEOUT, connection).await;
        });
    }
}

async fn handle(
    request: hyper::Request<Incoming>,
    port: u16,
    context: Arc<Context>,
) -> Result<hyper::Response<Full<Bytes>>, std::convert::Infallible> {
    let (parts, body) = request.into_parts();
    // Headers decide first: without a valid key nothing waits for, or reads, the body.
    let reply = match gate(&context, port, &parts.uri, &parts.headers) {
        Err(reply) => reply,
        Ok(granted) => {
            let id = granted.id.clone();
            let mut reply = match tokio::time::timeout(BODY_TIMEOUT, Limited::new(body, MAX_BODY).collect()).await {
                Err(_) => Reply::error(StatusCode::REQUEST_TIMEOUT, "body_timeout"),
                Ok(Err(_)) => Reply::error(StatusCode::PAYLOAD_TOO_LARGE, "body_too_large"),
                Ok(Ok(body)) => {
                    let body = body.to_bytes();
                    let context = context.clone();
                    let parts = parts.clone();
                    tokio::task::spawn_blocking(move || route(&context, &granted, &parts.method, &parts.uri, &parts.headers, &body))
                        .await
                        .unwrap_or_else(|_| Reply::error(StatusCode::INTERNAL_SERVER_ERROR, "internal_error"))
                }
            };
            reply.key = Some(id);
            reply
        }
    };
    context.audit.record(&Entry {
        at: artcraft_launcher_native::now(),
        key: reply.key.clone(),
        method: parts.method.as_str().chars().take(16).collect(),
        path: Audit::clean_path(parts.uri.path()),
        status: reply.status.as_u16(),
        reason: reply.reason.clone(),
        request_id: reply.request_id.clone(),
    });
    let mut response = hyper::Response::new(Full::new(Bytes::from(reply.body.to_string())));
    *response.status_mut() = reply.status;
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    if reply.status == StatusCode::UNAUTHORIZED {
        headers.insert(WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
    }
    Ok(response)
}

pub(crate) struct Reply {
    pub(crate) status: StatusCode,
    pub(crate) body: Value,
    reason: String,
    key: Option<String>,
    request_id: Option<String>,
}

impl Reply {
    fn ok(status: StatusCode, body: Value) -> Self {
        Self { status, body, reason: "ok".into(), key: None, request_id: None }
    }
    fn error(status: StatusCode, reason: &str) -> Self {
        Self { status, body: json!({"error": reason}), reason: reason.into(), key: None, request_id: None }
    }
    fn detail(status: StatusCode, reason: &str, detail: impl Into<Value>) -> Self {
        Self { body: json!({"error": reason, "detail": detail.into()}), ..Self::error(status, reason) }
    }
}

/// Host, browser origin and key, from the headers alone.
fn gate(context: &Context, port: u16, uri: &hyper::Uri, headers: &HeaderMap) -> Result<Granted, Reply> {
    // 1. DNS rebinding: a page on another name that resolves here still sends its own Host.
    let allowed = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    let hosts: Vec<_> = headers.get_all(HOST).iter().collect();
    let host_ok = hosts.len() == 1 && hosts[0].to_str().is_ok_and(|host| allowed.iter().any(|allowed| allowed.eq_ignore_ascii_case(host)));
    let authority_ok = uri.authority().is_none_or(|authority| allowed.iter().any(|allowed| allowed.eq_ignore_ascii_case(authority.as_str())));
    if !host_ok || !authority_ok {
        return Err(Reply::error(StatusCode::MISDIRECTED_REQUEST, "host_not_allowed"));
    }
    // 2. Browsers announce web pages; agents and scripts do not. No CORS headers are ever sent.
    let fetch_site = headers.get("sec-fetch-site");
    if headers.contains_key(ORIGIN) || fetch_site.is_some_and(|site| site != "none") {
        return Err(Reply::error(StatusCode::FORBIDDEN, "browser_origin_refused"));
    }
    // 3. Key.
    headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| context.keys.authorize(value))
        .ok_or_else(|| Reply::error(StatusCode::UNAUTHORIZED, "invalid_key"))
}

fn route(context: &Context, granted: &Granted, method: &Method, uri: &hyper::Uri, headers: &HeaderMap, body: &[u8]) -> Reply {
    let path = uri.path();
    let segments: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let read = |reply: &dyn Fn() -> Reply| {
        if granted.permissions.contains(&Permission::Read) { reply() } else { Reply::detail(StatusCode::FORBIDDEN, "permission_missing", "read") }
    };
    match (method, segments.as_slice()) {
        (&Method::GET, ["v1", "catalog"]) => read(&|| Reply::ok(StatusCode::OK, json!({"apps": search(uri.query())}))),
        (&Method::GET, ["v1", "apps", id]) => read(&|| match catalog().iter().find(|app| app["id"] == *id) {
            Some(app) => Reply::ok(StatusCode::OK, app.clone()),
            None => Reply::error(StatusCode::NOT_FOUND, "unknown_app"),
        }),
        (&Method::GET, ["v1", "inventory"]) => read(&|| inventory(context)),
        (&Method::GET, ["v1", "ai"]) => read(&|| ai_inventory(context, None)),
        (&Method::POST, ["v1", "ai", "requests"]) => queue_ai(context, granted, headers, body),
        (_, ["v1", "ai", "requests"]) => Reply::error(StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed"),
        (&Method::GET, ["v1", "ai", id]) => read(&|| ai_inventory(context, Some(id))),
        (&Method::GET, ["v1", "requests", id]) => read(&|| {
            // Only an id: results also hold `<id>:<app>` outcomes, which are not requests.
            if id.is_empty() || id.len() > 64 || !id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-') {
                return Reply::error(StatusCode::NOT_FOUND, "unknown_request");
            }
            status(context, id)
        }),
        (&Method::POST, ["v1", "requests"]) => queue(context, granted, headers, body),
        (&Method::GET, ["v1", "launcher-update"]) => read(&|| match context.updates.as_deref() {
            None => Reply::error(StatusCode::SERVICE_UNAVAILABLE, "launcher_update_unavailable"),
            Some(control) => match control.state() {
                Ok(update) => Reply::ok(StatusCode::OK, json!({"launcher_update": update})),
                Err(error) => Reply::detail(StatusCode::INTERNAL_SERVER_ERROR, "internal_error", error),
            },
        }),
        (&Method::POST, ["v1", "launcher-update", step @ ("check" | "install")]) => {
            // Its own permission: `update` (the apps) says nothing about replacing and restarting the launcher.
            if !granted.permissions.contains(&Permission::LauncherUpdate) {
                return Reply::detail(StatusCode::FORBIDDEN, "permission_missing", "launcher_update");
            }
            // Nothing from the caller reaches the update: no version, address or file.
            if !body.is_empty() {
                return Reply::error(StatusCode::BAD_REQUEST, "invalid_body");
            }
            launcher_update(context, &|control| if *step == "check" { control.check() } else { control.install() })
        }
        (
            _,
            ["v1", "catalog"]
            | ["v1", "apps", _]
            | ["v1", "inventory"]
            | ["v1", "ai"]
            | ["v1", "ai", _]
            | ["v1", "requests"]
            | ["v1", "requests", _]
            | ["v1", "launcher-update"]
            | ["v1", "launcher-update", "check" | "install"],
        ) => Reply::error(StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed"),
        _ => Reply::error(StatusCode::NOT_FOUND, "not_found"),
    }
}

fn catalog() -> &'static [Value] {
    static CATALOG: OnceLock<Vec<Value>> = OnceLock::new();
    // The cards in use: the built-in ones with the signed file's changes and new cards (#81), as the window shows them.
    CATALOG.get_or_init(artcraft_launcher_core::curated::snapshot_values)
}

fn search(query: Option<&str>) -> Vec<Value> {
    let needle = query
        .and_then(|query| tauri::Url::parse(&format!("http://localhost/?{query}")).ok())
        .and_then(|url| url.query_pairs().find(|(name, _)| name == "q").map(|(_, value)| value.to_lowercase()))
        .unwrap_or_default();
    catalog()
        .iter()
        .filter(|app| {
            needle.is_empty()
                || ["id", "name", "description"].iter().any(|field| app[field].as_str().is_some_and(|text| text.to_lowercase().contains(&needle)))
        })
        .map(|app| {
            let fields = ["id", "name", "category", "description", "license", "stars", "website", "repo", "alternatives"];
            Value::Object(fields.iter().filter_map(|field| Some((field.to_string(), app.get(*field)?.clone()))).collect())
        })
        .collect()
}

fn snapshot(context: &Context) -> Option<(Snapshot, bool)> {
    let snapshot = automation::published_snapshot_in(&context.bridge)?;
    let stale = artcraft_launcher_native::now().abs_diff(snapshot.updated_at) > STALE_AFTER;
    Some((snapshot, stale))
}

fn inventory(context: &Context) -> Reply {
    let Some((snapshot, stale)) = snapshot(context) else { return Reply::error(StatusCode::SERVICE_UNAVAILABLE, "launcher_unavailable") };
    let mut body = serde_json::to_value(snapshot).unwrap_or_default();
    body["stale"] = json!(stale);
    Reply::ok(StatusCode::OK, body)
}

/// Runs one step of the launcher's own update and tells what happened, not what was hoped: `202` only when this very call
/// started the work, `409` otherwise (`launcher_update_failed` with the launcher's own code, or `launcher_update_busy` when it was
/// already under way or waiting), and `500` when the launcher could not even be asked.
fn launcher_update(context: &Context, step: &dyn Fn(&dyn UpdateControl) -> Result<Step, String>) -> Reply {
    let Some(control) = context.updates.as_deref() else { return Reply::error(StatusCode::SERVICE_UNAVAILABLE, "launcher_update_unavailable") };
    let Step { update, started } = match step(control) {
        Ok(step) => step,
        Err(error) => return Reply::detail(StatusCode::INTERNAL_SERVER_ERROR, "internal_error", error),
    };
    let body = json!({"launcher_update": &update, "completed": false});
    if started {
        return Reply::ok(StatusCode::ACCEPTED, body);
    }
    let (reason, detail) = match update.status.as_str() {
        "error" => ("launcher_update_failed", update.error.clone().unwrap_or_default()),
        other => ("launcher_update_busy", other.to_owned()),
    };
    Reply {
        status: StatusCode::CONFLICT,
        body: json!({"launcher_update": &update, "completed": false, "error": reason, "detail": detail}),
        ..Reply::error(StatusCode::CONFLICT, reason)
    }
}

fn ai_inventory(context: &Context, entry_id: Option<&str>) -> Reply {
    if let Some(id) = entry_id
        && artcraft_launcher_core::ai_catalog::entry(id).is_none()
    {
        return Reply::error(StatusCode::NOT_FOUND, "unknown_ai_entry");
    }
    let Some((snapshot, stale)) = snapshot(context) else { return Reply::error(StatusCode::SERVICE_UNAVAILABLE, "launcher_unavailable") };
    let entries: Vec<_> = match entry_id {
        Some(id) => snapshot.ai.into_iter().filter(|item| item.id == id).collect(),
        None => snapshot.ai,
    };
    Reply::ok(StatusCode::OK, json!({"entries": entries, "stale": stale}))
}

fn status(context: &Context, id: &str) -> Reply {
    let Some((snapshot, stale)) = snapshot(context) else { return Reply::error(StatusCode::SERVICE_UNAVAILABLE, "launcher_unavailable") };
    if let Some(state) = snapshot.results.get(id) {
        let prefix = format!("{id}:");
        let outcomes: serde_json::Map<String, Value> =
            snapshot.results.iter().filter(|(key, _)| key.starts_with(&prefix)).map(|(key, value)| (key.clone(), json!(value))).collect();
        return Reply::ok(StatusCode::OK, json!({"state": state, "stale": stale, "outcomes": outcomes}));
    }
    if context.issued.lock().unwrap_or_else(PoisonError::into_inner).contains(id) {
        return Reply::ok(StatusCode::OK, json!({"state": "awaiting launcher or explicit UI approval", "stale": stale}));
    }
    Reply::error(StatusCode::NOT_FOUND, "unknown_request")
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Action {
    operation: Operation,
    apps: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AiAction {
    operation: Operation,
    entry: String,
    scope: InstallScope,
    #[serde(default)]
    tools: Vec<AiTool>,
    #[serde(default)]
    project: Option<String>,
}

fn needed(operation: &Operation, permissions: &BTreeSet<Permission>) -> Result<(), &'static str> {
    let has = |permission| permissions.contains(&permission);
    match operation {
        Operation::Install if has(Permission::Install) => Ok(()),
        Operation::Install => Err("install"),
        Operation::Update | Operation::UpdateAll if has(Permission::Update) => Ok(()),
        Operation::Update | Operation::UpdateAll => Err("update"),
        Operation::Remove if has(Permission::Remove) => Ok(()),
        Operation::Remove => Err("remove"),
        Operation::Cancel if has(Permission::Install) || has(Permission::Update) || has(Permission::Remove) => Ok(()),
        Operation::Cancel => Err("install, update or remove"),
        Operation::Open => Err("open is not available through the API"),
    }
}

fn queue(context: &Context, granted: &Granted, headers: &HeaderMap, body: &[u8]) -> Reply {
    let json_body = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.split(';').next().is_some_and(|media| media.trim().eq_ignore_ascii_case("application/json")));
    if !json_body {
        return Reply::error(StatusCode::UNSUPPORTED_MEDIA_TYPE, "json_required");
    }
    let Ok(action) = serde_json::from_slice::<Action>(body) else { return Reply::error(StatusCode::BAD_REQUEST, "invalid_body") };
    if let Err(permission) = needed(&action.operation, &granted.permissions) {
        return Reply::detail(StatusCode::FORBIDDEN, "permission_missing", permission);
    }
    // From here on, exactly what `request_action` in tools/mcp_catalogo.py does.
    let Some((snapshot, stale)) = snapshot(context) else { return Reply::error(StatusCode::SERVICE_UNAVAILABLE, "launcher_unavailable_or_stale") };
    if stale {
        return Reply::error(StatusCode::SERVICE_UNAVAILABLE, "launcher_unavailable_or_stale");
    }
    let id = match random_id() {
        Ok(id) => id,
        Err(error) => return Reply::detail(StatusCode::INTERNAL_SERVER_ERROR, "internal_error", error),
    };
    let request = Request { id: id.clone(), operation: action.operation, apps: action.apps };
    if let Err(error) = request.validate_state(&snapshot) {
        return Reply::detail(StatusCode::CONFLICT, "invalid_native_state", error);
    }
    match automation::queue_in(&context.bridge, &request) {
        Ok(()) => {
            context.issued.lock().unwrap_or_else(PoisonError::into_inner).insert(id.clone());
            let mut reply =
                Reply::ok(StatusCode::ACCEPTED, json!({"request_id": id, "state": "queued; explicit UI approval required", "completed": false}));
            reply.request_id = Some(id);
            reply
        }
        Err(QueueError::Busy) => Reply::error(StatusCode::CONFLICT, "approval_queue_busy"),
        Err(QueueError::Unavailable(error)) => Reply::detail(StatusCode::SERVICE_UNAVAILABLE, "launcher_unavailable", error),
    }
}

fn queue_ai(context: &Context, granted: &Granted, headers: &HeaderMap, body: &[u8]) -> Reply {
    let json_body = headers
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.split(';').next().is_some_and(|media| media.trim().eq_ignore_ascii_case("application/json")));
    if !json_body {
        return Reply::error(StatusCode::UNSUPPORTED_MEDIA_TYPE, "json_required");
    }
    let Ok(action) = serde_json::from_slice::<AiAction>(body) else { return Reply::error(StatusCode::BAD_REQUEST, "invalid_body") };
    if let Err(permission) = needed(&action.operation, &granted.permissions) {
        return Reply::detail(StatusCode::FORBIDDEN, "permission_missing", permission);
    }
    let Some((_, stale)) = snapshot(context) else { return Reply::error(StatusCode::SERVICE_UNAVAILABLE, "launcher_unavailable_or_stale") };
    if stale {
        return Reply::error(StatusCode::SERVICE_UNAVAILABLE, "launcher_unavailable_or_stale");
    }
    let id = match random_id() {
        Ok(id) => id,
        Err(error) => return Reply::detail(StatusCode::INTERNAL_SERVER_ERROR, "internal_error", error),
    };
    let request = AiRequest {
        id: id.clone(),
        operation: action.operation,
        entry: action.entry,
        scope: action.scope,
        tools: action.tools,
        project: action.project,
    };
    let ai_roots = match &context.ai_roots {
        Ok(roots) => roots,
        Err(error) => return Reply::detail(StatusCode::SERVICE_UNAVAILABLE, "ai_roots_unavailable", error.clone()),
    };
    if let Err(error) = ai_roots.validate_request(&request) {
        return Reply::detail(StatusCode::CONFLICT, "invalid_ai_request", error);
    }
    match automation::queue_ai_in(&context.bridge, &request) {
        Ok(()) => {
            context.issued.lock().unwrap_or_else(PoisonError::into_inner).insert(id.clone());
            let mut reply =
                Reply::ok(StatusCode::ACCEPTED, json!({"request_id": id, "state": "queued; explicit UI approval required", "completed": false}));
            reply.request_id = Some(id);
            reply
        }
        Err(QueueError::Busy) => Reply::error(StatusCode::CONFLICT, "approval_queue_busy"),
        Err(QueueError::Unavailable(error)) => Reply::detail(StatusCode::SERVICE_UNAVAILABLE, "launcher_unavailable", error),
    }
}

fn random_id() -> Result<String, String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::super::keys::{Keys, Permission, tests::MemoryStore};
    use super::*;
    use std::io::{Read, Write};

    /// Stands in for the launcher with its real rule: a step starts only from a state that is not busy, and then leaves `after`.
    struct FakeUpdater {
        current: Mutex<LauncherUpdate>,
        after_check: (&'static str, Option<&'static str>),
        after_install: (&'static str, Option<&'static str>),
        calls: Mutex<Vec<&'static str>>,
    }

    impl FakeUpdater {
        fn new(start: &str, after_check: (&'static str, Option<&'static str>), after_install: (&'static str, Option<&'static str>)) -> Arc<Self> {
            let current = LauncherUpdate { current: "0.25.0".into(), status: start.into(), ..Default::default() };
            Arc::new(Self { current: Mutex::new(current), after_check, after_install, calls: Mutex::default() })
        }
        fn step(&self, name: &'static str, (status, error): (&'static str, Option<&'static str>)) -> Result<Step, String> {
            self.calls.lock().unwrap().push(name);
            let mut current = self.current.lock().unwrap();
            let busy = ["checking", "downloading", "ready", "restart_pending", "restarting"].contains(&current.status.as_str());
            if busy {
                return Ok(Step { update: current.clone(), started: false });
            }
            current.status = status.into();
            current.error = error.map(str::to_owned);
            Ok(Step { update: current.clone(), started: status == "checking" || status == "downloading" })
        }
    }

    impl UpdateControl for FakeUpdater {
        fn state(&self) -> Result<LauncherUpdate, String> {
            Ok(self.current.lock().unwrap().clone())
        }
        fn check(&self) -> Result<Step, String> {
            self.step("check", self.after_check)
        }
        fn install(&self) -> Result<Step, String> {
            self.step("install", self.after_install)
        }
    }

    struct Fixture {
        updater: Arc<FakeUpdater>,
        updater_key: String,
        update_key: String,
        dir: tempfile::TempDir,
        keys: Arc<Keys>,
        server: Server,
        read: String,
        install: String,
    }

    impl Fixture {
        fn new() -> Self {
            Self::with_updater(FakeUpdater::new("idle", ("checking", None), ("downloading", None)))
        }

        fn with_updater(updater: Arc<FakeUpdater>) -> Self {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path().canonicalize().unwrap();
            let bridge = root.join("bridge");
            let home = root.join("home");
            let config = home.join(".config");
            let project = home.join("progetto");
            let state = root.join("state");
            for folder in [&bridge, &home, &config, &project, &state] {
                std::fs::create_dir_all(folder).unwrap();
            }
            let ai_roots = artcraft_launcher_native::ai_automation::AiAutomationRoots::new(home, config, state, root.clone(), root.clone()).unwrap();
            let ai = ai_roots.status(None, None).unwrap();
            assert!(!ai.is_empty(), "snapshot AI inventory must be populated");
            let snapshot = Snapshot {
                updated_at: artcraft_launcher_native::now(),
                apps: vec![artcraft_launcher_core::automation::InventoryEntry {
                    id: "handy".into(),
                    detected: true,
                    compatible: true,
                    installable: true,
                    ..Default::default()
                }],
                results: Default::default(),
                launcher_update: Some(artcraft_launcher_core::automation::LauncherUpdate {
                    current: "0.22.0".into(),
                    status: "error".into(),
                    error: Some("check_failed".into()),
                    releases_url: None,
                    available_version: None,
                    last_check: Some(artcraft_launcher_core::automation::UpdateCheck {
                        outcome: "failed".into(),
                        reason: Some("network".into()),
                        at: artcraft_launcher_native::now(),
                    }),
                }),
                ai,
            };
            std::fs::write(bridge.join("snapshot.json"), serde_json::to_vec(&snapshot).unwrap()).unwrap();
            let api = root.join("local-api");
            std::fs::create_dir(&api).unwrap();
            let keys = Arc::new(Keys::new(api.join("keys.json"), Box::new(Arc::new(MemoryStore::default()))));
            let (_, read) = keys.create("reader", BTreeSet::from([Permission::Read])).unwrap();
            let (_, install) = keys.create("installer", BTreeSet::from([Permission::Install])).unwrap();
            let (_, updater_key) = keys.create("updater", BTreeSet::from([Permission::LauncherUpdate])).unwrap();
            // A key made before `launcher_update` existed: it can update apps, and must not gain the launcher.
            let (_, update_key) = keys.create("old-updater", BTreeSet::from([Permission::Update])).unwrap();
            let audit = Arc::new(Audit::new(&api));
            let control: Arc<dyn UpdateControl> = updater.clone();
            let server = Server::start(0, Arc::new(Context::new(keys.clone(), audit, bridge, Ok(ai_roots), Some(control)))).unwrap();
            Self { updater, updater_key, update_key, dir, keys, server, read, install }
        }

        fn host(&self) -> String {
            format!("127.0.0.1:{}", self.server.address().port())
        }

        /// A raw client, so tests can send the Host and Origin a browser or attacker would.
        fn send(&self, method: &str, path: &str, host: &str, key: Option<&str>, headers: &[(&str, &str)], body: &str) -> (u16, String) {
            let mut request = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nContent-Length: {}\r\n", body.len());
            if let Some(key) = key {
                request.push_str(&format!("Authorization: Bearer {key}\r\n"));
            }
            for (name, value) in headers {
                request.push_str(&format!("{name}: {value}\r\n"));
            }
            request.push_str("\r\n");
            request.push_str(body);
            let mut stream = std::net::TcpStream::connect(self.server.address()).unwrap();
            stream.write_all(request.as_bytes()).unwrap();
            let mut response = String::new();
            stream.read_to_string(&mut response).unwrap();
            assert!(!response.to_ascii_lowercase().contains("access-control-allow"), "no CORS header, ever: {response}");
            let status = response.split(' ').nth(1).unwrap().parse().unwrap();
            (status, response)
        }

        fn get(&self, path: &str, key: Option<&str>, headers: &[(&str, &str)]) -> (u16, String) {
            self.send("GET", path, &self.host(), key, headers, "")
        }

        fn post(&self, key: &str, operation: &str) -> (u16, String) {
            let body = format!("{{\"operation\":\"{operation}\",\"apps\":[\"handy\"]}}");
            self.send("POST", "/v1/requests", &self.host(), Some(key), &[("Content-Type", "application/json")], &body)
        }
    }

    #[test]
    fn an_agent_reading_the_inventory_sees_that_the_launcher_update_check_failed() {
        let fixture = Fixture::new();
        let (status, response) = fixture.get("/v1/inventory", Some(&fixture.read), &[]);
        assert_eq!(status, 200);
        let body: serde_json::Value = serde_json::from_str(response.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        let update = &body["launcher_update"];
        assert_eq!(update["status"], "error");
        assert_eq!(update["last_check"]["outcome"], "failed");
        assert_eq!(update["last_check"]["reason"], "network");
        assert!(update["last_check"]["at"].as_i64().unwrap() > 0);
    }

    fn json_of(response: &str) -> serde_json::Value {
        serde_json::from_str(response.split("\r\n\r\n").nth(1).unwrap()).unwrap()
    }

    #[test]
    fn an_agent_can_check_and_install_the_launcher_update_without_the_window() {
        let fixture = Fixture::new();
        let post = |key: &str, step: &str| fixture.send("POST", &format!("/v1/launcher-update/{step}"), &fixture.host(), Some(key), &[], "");
        let (status, response) = post(&fixture.updater_key, "check");
        assert_eq!(status, 202, "{response}");
        let body = json_of(&response);
        assert_eq!(body["launcher_update"]["status"], "checking");
        // Started is not finished: the answer says so.
        assert_eq!(body["completed"], false);
        // While the check runs, an install is not started; once it has found the update, it is.
        assert_eq!(post(&fixture.updater_key, "install").0, 409);
        fixture.updater.current.lock().unwrap().status = "available".into();
        let (status, response) = post(&fixture.updater_key, "install");
        assert_eq!(status, 202, "{response}");
        assert_eq!(json_of(&response)["launcher_update"]["status"], "downloading");
        assert_eq!(*fixture.updater.calls.lock().unwrap(), ["check", "install", "install"]);
        // The live state, for polling.
        let (status, response) = fixture.get("/v1/launcher-update", Some(&fixture.read), &[]);
        assert_eq!(status, 200);
        assert_eq!(json_of(&response)["launcher_update"]["status"], "downloading");
    }

    #[test]
    fn the_launcher_update_answers_honestly_when_nothing_started() {
        // (state before, what a check leaves, what an install leaves, step, expected status, error, detail)
        let cases = [
            // No update was found before: nothing to install.
            ("idle", ("checking", None), ("error", Some("update_unavailable")), "install", 409, "launcher_update_failed", "update_unavailable"),
            // A build that does not take signed updates.
            (
                "idle",
                ("error", Some("installation_unsupported")),
                ("error", Some("installation_unsupported")),
                "check",
                409,
                "launcher_update_failed",
                "installation_unsupported",
            ),
            // Already under way or waiting: this request started nothing, so it is not a 202.
            ("checking", ("checking", None), ("downloading", None), "check", 409, "launcher_update_busy", "checking"),
            ("downloading", ("checking", None), ("downloading", None), "install", 409, "launcher_update_busy", "downloading"),
            ("restart_pending", ("checking", None), ("downloading", None), "check", 409, "launcher_update_busy", "restart_pending"),
            ("ready", ("checking", None), ("downloading", None), "install", 409, "launcher_update_busy", "ready"),
            // From a state that is not busy, the step really starts.
            ("idle", ("checking", None), ("downloading", None), "check", 202, "", ""),
            ("available", ("checking", None), ("downloading", None), "install", 202, "", ""),
        ];
        for (start, after_check, after_install, step, expected, reason, detail) in cases {
            let fixture = Fixture::with_updater(FakeUpdater::new(start, after_check, after_install));
            let (status, response) =
                fixture.send("POST", &format!("/v1/launcher-update/{step}"), &fixture.host(), Some(&fixture.updater_key), &[], "");
            let body = json_of(&response);
            assert_eq!(status, expected, "{start} {step}: {response}");
            assert_eq!(body["completed"], false);
            if expected == 409 {
                assert_eq!((body["error"].as_str(), body["detail"].as_str()), (Some(reason), Some(detail)), "{start} {step}: {response}");
            }
        }
    }

    #[test]
    fn a_launcher_that_cannot_be_asked_is_a_500_and_a_missing_updater_a_503() {
        struct Broken;
        impl UpdateControl for Broken {
            fn state(&self) -> Result<LauncherUpdate, String> {
                Err("lock poisoned".into())
            }
            fn check(&self) -> Result<Step, String> {
                Err("lock poisoned".into())
            }
            fn install(&self) -> Result<Step, String> {
                Err("lock poisoned".into())
            }
        }
        let fixture = Fixture::with_updater(FakeUpdater::new("idle", ("checking", None), ("downloading", None)));
        let broken: Arc<dyn UpdateControl> = Arc::new(Broken);
        let context = Context::new(
            fixture.keys.clone(),
            Arc::new(Audit::new(&fixture.dir.path().join("local-api"))),
            PathBuf::new(),
            Err("none".into()),
            Some(broken),
        );
        let (granted, _) = (fixture.keys.authorize(&format!("Bearer {}", fixture.updater_key)).unwrap(), ());
        let uri: hyper::Uri = "/v1/launcher-update/check".parse().unwrap();
        let reply = route(&context, &granted, &Method::POST, &uri, &HeaderMap::new(), b"");
        assert_eq!((reply.status.as_u16(), reply.body["error"].as_str()), (500, Some("internal_error")));
        let context =
            Context::new(fixture.keys.clone(), Arc::new(Audit::new(&fixture.dir.path().join("local-api"))), PathBuf::new(), Err("none".into()), None);
        assert_eq!(route(&context, &granted, &Method::POST, &uri, &HeaderMap::new(), b"").status.as_u16(), 503);
    }

    #[test]
    fn the_launcher_update_needs_its_permission_and_takes_nothing_from_the_caller() {
        let fixture = Fixture::new();
        for step in ["check", "install"] {
            let path = format!("/v1/launcher-update/{step}");
            for key in [&fixture.read, &fixture.install, &fixture.update_key] {
                let (status, response) = fixture.send("POST", &path, &fixture.host(), Some(key), &[], "");
                assert_eq!(status, 403, "{response}");
                assert!(response.contains("permission_missing") && response.contains("launcher_update"), "{response}");
            }
            assert_eq!(fixture.send("POST", &path, &fixture.host(), None, &[], "").0, 401);
            // No version, address or file from the agent.
            let headers = [("Content-Type", "application/json")];
            let body = r#"{"version":"9.9.9","url":"https://evil.example/launcher.deb"}"#;
            assert_eq!(fixture.send("POST", &path, &fixture.host(), Some(&fixture.updater_key), &headers, body).0, 400);
            assert_eq!(fixture.send("GET", &path, &fixture.host(), Some(&fixture.updater_key), &[], "").0, 405);
        }
        assert!(fixture.updater.calls.lock().unwrap().is_empty(), "a refused request must not reach the updater");
        assert_eq!(fixture.get("/v1/launcher-update", Some(&fixture.install), &[]).0, 403);
    }

    #[test]
    fn requests_without_a_valid_key_are_refused() {
        let fixture = Fixture::new();
        assert_eq!(fixture.get("/v1/catalog", None, &[]).0, 401);
        let (head, last) = fixture.read.split_at(fixture.read.len() - 1);
        let wrong = format!("{head}{}", if last == "0" { "1" } else { "0" });
        assert_eq!(fixture.get("/v1/catalog", Some(&wrong), &[]).0, 401);
        let (status, body) = fixture.get("/v1/catalog?q=handy", Some(&fixture.read), &[]);
        assert_eq!(status, 200);
        assert!(body.contains("\"id\":\"handy\""));
    }

    #[test]
    fn a_foreign_host_is_refused_even_with_a_valid_key() {
        let fixture = Fixture::new();
        let port = fixture.server.address().port();
        for host in [format!("evil.example:{port}"), "127.0.0.1:1".into(), format!("127.0.0.1.evil.example:{port}")] {
            assert_eq!(fixture.send("GET", "/v1/catalog", &host, Some(&fixture.read), &[], "").0, 421, "{host}");
        }
        assert_eq!(fixture.send("GET", "/v1/catalog", &format!("LOCALHOST:{port}"), Some(&fixture.read), &[], "").0, 200);
    }

    #[test]
    fn browser_requests_are_refused_even_with_a_valid_key() {
        let fixture = Fixture::new();
        for header in [("Origin", "https://evil.example"), ("Origin", "null"), ("Sec-Fetch-Site", "cross-site"), ("Sec-Fetch-Site", "same-site")] {
            let (status, body) = fixture.get("/v1/catalog", Some(&fixture.read), &[header]);
            assert_eq!(status, 403, "{header:?}");
            assert!(body.contains("browser_origin_refused"));
        }
        assert_eq!(fixture.get("/v1/catalog", Some(&fixture.read), &[("Sec-Fetch-Site", "none")]).0, 200);
        assert_eq!(fixture.send("OPTIONS", "/v1/requests", &fixture.host(), None, &[("Origin", "https://evil.example")], "").0, 403);
        assert_eq!(fixture.send("OPTIONS", "/v1/requests", &fixture.host(), Some(&fixture.read), &[], "").0, 405);
    }

    #[test]
    fn without_a_key_the_body_is_never_awaited() {
        let fixture = Fixture::new();
        // Announce a body and never send it: the refusal must not wait for it.
        let request = format!("POST /v1/requests HTTP/1.1\r\nHost: {}\r\nContent-Length: 8000\r\n\r\n", fixture.host());
        let mut stream = std::net::TcpStream::connect(fixture.server.address()).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        let mut response = [0u8; 12];
        stream.read_exact(&mut response).unwrap();
        assert_eq!(&response, b"HTTP/1.1 401");
    }

    #[test]
    fn each_action_needs_its_permission_and_goes_through_the_bridge() {
        let fixture = Fixture::new();
        let (status, body) = fixture.post(&fixture.read, "install");
        assert_eq!(status, 403);
        assert!(body.contains("permission_missing"));
        assert_eq!(fixture.get("/v1/catalog", Some(&fixture.install), &[]).0, 403);
        assert_eq!(fixture.post(&fixture.install, "remove").0, 403);
        assert_eq!(fixture.post(&fixture.install, "open").0, 403);
        let (status, body) = fixture.post(&fixture.install, "install");
        assert_eq!(status, 202, "{body}");
        let bridge = fixture.dir.path().join("bridge");
        let queued = artcraft_launcher_native::automation::take_request_in(&bridge).unwrap();
        assert!(body.contains(&queued.id));
        assert_eq!(queued.operation, Operation::Install);
        // The native checks still apply: an app the inventory does not know is refused.
        let unknown = "{\"operation\":\"install\",\"apps\":[\"not-an-app\"]}";
        let headers = [("Content-Type", "application/json")];
        assert_eq!(fixture.send("POST", "/v1/requests", &fixture.host(), Some(&fixture.install), &headers, unknown).0, 409);
        assert_eq!(fixture.send("POST", "/v1/requests", &fixture.host(), Some(&fixture.install), &[], unknown).0, 415);
    }

    #[test]
    fn the_server_only_listens_on_loopback() {
        let fixture = Fixture::new();
        let address = fixture.server.address();
        assert!(address.ip().is_loopback(), "{address}");
        // The machine's own network address, found without sending a packet (TEST-NET-1).
        let probe = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
        if probe.connect("192.0.2.1:9").is_ok()
            && let Ok(local) = probe.local_addr()
            && !local.ip().is_loopback()
            && !local.ip().is_unspecified()
        {
            let outside = SocketAddr::new(local.ip(), address.port());
            assert!(std::net::TcpStream::connect_timeout(&outside, Duration::from_secs(2)).is_err(), "reachable on {outside}");
        }
    }

    #[test]
    fn a_revoked_key_is_refused_and_no_key_reaches_a_file() {
        let fixture = Fixture::new();
        assert_eq!(fixture.get("/v1/inventory", Some(&fixture.read), &[]).0, 200);
        let id = fixture.keys.list().into_iter().find(|key| key.name == "reader").unwrap().id;
        fixture.keys.revoke(&id).unwrap();
        assert_eq!(fixture.get("/v1/inventory", Some(&fixture.read), &[]).0, 401);
        // A key pasted into a URL is not logged either.
        fixture.get(&format!("/v1/apps/{}", fixture.install), Some(&fixture.install), &[]);
        for key in [&fixture.read, &fixture.install] {
            let secret = key.rsplit('_').next().unwrap();
            let mut folders = vec![fixture.dir.path().to_path_buf()];
            while let Some(folder) = folders.pop() {
                for entry in std::fs::read_dir(folder).unwrap() {
                    let path = entry.unwrap().path();
                    if path.is_dir() {
                        folders.push(path);
                    } else {
                        assert!(!String::from_utf8_lossy(&std::fs::read(&path).unwrap()).contains(secret), "{}", path.display());
                    }
                }
            }
        }
        let logged = std::fs::read_to_string(fixture.dir.path().join("local-api/audit.jsonl")).unwrap();
        assert!(logged.contains(&id), "actions are recorded with the key id");
    }

    #[test]
    fn ai_endpoints_enforce_permissions_schema_and_bridge_queue() {
        let fixture = Fixture::new();
        let headers = [("Content-Type", "application/json")];
        // Read AI status requires Permission::Read.
        assert_eq!(fixture.get("/v1/ai", Some(&fixture.install), &[]).0, 403);
        let (status, body) = fixture.get("/v1/ai/ai-modelcontextprotocol--servers", Some(&fixture.read), &[]);
        assert_eq!(status, 200, "{body}");
        assert!(body.contains("\"state\":\"not_installed\""));
        assert_eq!(fixture.get("/v1/ai/ai-unknown--entry", Some(&fixture.read), &[]).0, 404);

        // Queueing AI actions requires the matching permission, rejects secrets/unknown fields, and writes ai-request.json.
        let install_body = r#"{"operation":"install","entry":"ai-modelcontextprotocol--servers","scope":"global","tools":["claude-code"]}"#;
        assert_eq!(fixture.send("POST", "/v1/ai/requests", &fixture.host(), Some(&fixture.read), &headers, install_body).0, 403);
        let with_secret =
            r#"{"operation":"install","entry":"ai-modelcontextprotocol--servers","scope":"global","tools":["claude-code"],"secrets":{"K":"v"}}"#;
        assert_eq!(fixture.send("POST", "/v1/ai/requests", &fixture.host(), Some(&fixture.install), &headers, with_secret).0, 400);
        let bad_entry = r#"{"operation":"install","entry":"ai-missing--x","scope":"global","tools":["claude-code"]}"#;
        assert_eq!(fixture.send("POST", "/v1/ai/requests", &fixture.host(), Some(&fixture.install), &headers, bad_entry).0, 409);

        // Paths outside the profile home / automation roots (such as /etc) are refused BEFORE 202 and never queued.
        let outside_etc =
            r#"{"operation":"install","entry":"ai-modelcontextprotocol--servers","scope":"project","tools":["claude-code"],"project":"/etc"}"#;
        let (etc_status, etc_body) = fixture.send("POST", "/v1/ai/requests", &fixture.host(), Some(&fixture.install), &headers, outside_etc);
        assert_eq!(etc_status, 409, "{etc_body}");
        let bridge = fixture.dir.path().canonicalize().unwrap().join("bridge");
        assert!(!bridge.join("ai-request.json").exists(), "/etc must never be queued");

        // A project inside the profile home and automation roots is accepted and queued.
        let valid_proj = fixture.dir.path().canonicalize().unwrap().join("home/progetto");
        let proj_body = serde_json::json!({
            "operation": "install",
            "entry": "ai-modelcontextprotocol--servers",
            "scope": "project",
            "tools": ["claude-code"],
            "project": valid_proj.to_string_lossy(),
        })
        .to_string();
        let (p_status, p_body) = fixture.send("POST", "/v1/ai/requests", &fixture.host(), Some(&fixture.install), &headers, &proj_body);
        assert_eq!(p_status, 202, "{p_body}");
        assert!(artcraft_launcher_native::automation::take_ai_request_in(&bridge).is_some());

        let (status, body) = fixture.send("POST", "/v1/ai/requests", &fixture.host(), Some(&fixture.install), &headers, install_body);
        assert_eq!(status, 202, "{body}");
        let queued = artcraft_launcher_native::automation::take_ai_request_in(&bridge).unwrap();
        assert!(body.contains(&queued.id));
        assert_eq!(queued.operation, Operation::Install);
        assert_eq!(queued.entry, "ai-modelcontextprotocol--servers");
        assert_eq!(queued.tools, vec![AiTool::ClaudeCode]);
    }
}
