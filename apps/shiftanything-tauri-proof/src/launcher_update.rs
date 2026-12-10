//! Publisher-signed updates of the launcher itself. Catalog app updates are separate.
#[cfg(target_os = "linux")]
mod deb;
#[cfg(signed_updates)]
mod signed;

use crate::session::NativeState;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State, Wry};

const EVENT: &str = "shift-launcher-update";
pub(crate) const RESTART_EXIT_CODE: i32 = 75;
/// The error of a copy that cannot take an update by itself (no update file for its key, or a signature it does not trust):
/// the window and the agents say «download the new version» and give `RELEASES_URL`.
pub(crate) const MANUAL_UPDATE: &str = "manual_update_needed";
/// Where the new version is downloaded from. Fixed in the code, never read from the network.
pub(crate) const RELEASES_URL: &str = "https://github.com/pampa-stack/shiftanything/releases";

/// Why a check did not work: `code` is the launcher's error (`check_failed`, `release_invalid`, `channel_invalid`) and
/// `reason` the word the window and the agents get (`network`, `server`, `release`, `manual`, `other`).
#[cfg(signed_updates)]
pub(crate) struct CheckError {
    pub(crate) code: &'static str,
    pub(crate) reason: &'static str,
}

pub(crate) fn check_packaged_channel() -> Result<(), &'static str> {
    #[cfg(signed_updates)]
    return signed::check_packaged_channel();
    #[cfg(not(signed_updates))]
    Err("installation_unsupported")
}

/// The root half of a Linux update, run by `pkexec` as `shiftanything --install-update-deb <package> <sha256> <version>`.
#[cfg(target_os = "linux")]
pub(crate) fn install_update_deb(source: &std::path::Path, sha256: &str, version: &str) -> Result<(), &'static str> {
    deb::run_elevated(source, sha256, version)
}

/// The exit code the root half uses for `error`, when it has one of its own (see `deb::dedicated_exit_code`).
#[cfg(target_os = "linux")]
pub(crate) fn elevated_exit_code(error: &str) -> Option<i32> {
    deb::dedicated_exit_code(error)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Idle,
    #[cfg(any(signed_updates, test))]
    Checking,
    #[cfg(any(signed_updates, test))]
    Available,
    #[cfg(any(signed_updates, test))]
    Downloading,
    Ready,
    RestartPending,
    #[cfg(any(signed_updates, test))]
    Restarting,
    Error,
}

/// What a finished check changes: how it went (`outcome`, `reason`) and where the launcher stands (`status`, `error`).
/// The one place that turns the check's result into those words, so a test can read it.
#[cfg(signed_updates)]
fn check_result<T>(result: &Result<Option<T>, CheckError>) -> (&'static str, Option<&'static str>, Status, Option<&'static str>) {
    match result {
        Ok(Some(_)) => ("available", None, Status::Available, None),
        Ok(None) => ("up_to_date", None, Status::Idle, None),
        Err(error) => ("failed", Some(error.reason), Status::Error, Some(error.code)),
    }
}

impl Status {
    /// A check, a download or a restart is under way or waiting: a new request gets the state as it is.
    /// Where updates are not signed (Windows without `windows-lifecycle`) nothing starts a check or a download, so those states do not exist
    /// (the build would otherwise carry four states that nothing constructs, and `clippy -D warnings` refuses it).
    fn is_busy(&self) -> bool {
        #[cfg(any(signed_updates, test))]
        if matches!(self, Status::Checking | Status::Downloading | Status::Restarting) {
            return true;
        }
        matches!(self, Status::Ready | Status::RestartPending)
    }

    /// The word `serde` writes for it, the same one the window and the agents read.
    fn code(&self) -> &'static str {
        match self {
            Status::Idle => "idle",
            #[cfg(any(signed_updates, test))]
            Status::Checking => "checking",
            #[cfg(any(signed_updates, test))]
            Status::Available => "available",
            #[cfg(any(signed_updates, test))]
            Status::Downloading => "downloading",
            Status::Ready => "ready",
            Status::RestartPending => "restart_pending",
            #[cfg(any(signed_updates, test))]
            Status::Restarting => "restarting",
            Status::Error => "error",
        }
    }
}

#[derive(Clone, Serialize)]
struct Available {
    version: String,
    notes: String,
}

/// How the last finished check went. It stays through downloads and restarts, and the next check replaces it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct LastCheck {
    /// `up_to_date`, `available` or `failed`.
    outcome: &'static str,
    /// Only for `failed`: `network`, `server`, `release`, `manual` or `other`.
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'static str>,
    /// Unix seconds.
    at: i64,
}

#[derive(Clone, Serialize)]
pub(crate) struct Snapshot {
    current: String,
    available: Option<Available>,
    status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<&'static str>,
    /// Absent until a check ends. `error` alone could not tell «the check failed» from «never checked».
    #[serde(skip_serializing_if = "Option::is_none")]
    last_check: Option<LastCheck>,
    /// Only with the error `manual_update_needed`: the page where the new version is downloaded.
    #[serde(skip_serializing_if = "Option::is_none")]
    releases_url: Option<&'static str>,
}

impl Snapshot {
    #[cfg(any(signed_updates, test))]
    fn record_check(&mut self, outcome: &'static str, reason: Option<&'static str>, at: i64) {
        self.last_check = Some(LastCheck { outcome, reason, at });
    }

    /// The same state, for the agents' inventory.
    fn for_agents(&self) -> artcraft_launcher_core::automation::LauncherUpdate {
        artcraft_launcher_core::automation::LauncherUpdate {
            current: self.current.clone(),
            status: self.status.code().to_owned(),
            error: self.error.map(str::to_owned),
            releases_url: self.releases_url.map(str::to_owned),
            available_version: self.available.as_ref().map(|available| available.version.clone()),
            last_check: self.last_check.as_ref().map(|check| artcraft_launcher_core::automation::UpdateCheck {
                outcome: check.outcome.to_owned(),
                reason: check.reason.map(str::to_owned),
                at: check.at,
            }),
        }
    }
}

struct Inner {
    snapshot: Snapshot,
    #[cfg(signed_updates)]
    pending: Option<tauri_plugin_updater::Update>,
    #[cfg(signed_updates)]
    staged: Option<signed::Staged>,
}

/// The page to download the new version from, given with the one error that needs it and with no other.
fn releases_link(error: Option<&str>) -> Option<&'static str> {
    (error == Some(MANUAL_UPDATE)).then_some(RELEASES_URL)
}

impl Inner {
    fn change(&mut self, app: &AppHandle, status: Status, error: Option<&'static str>) -> Snapshot {
        self.snapshot.status = status;
        self.snapshot.error = error;
        self.snapshot.releases_url = releases_link(error);
        let snapshot = self.snapshot.clone();
        let _ = app.emit(EVENT, &snapshot);
        snapshot
    }
}

pub(crate) struct LauncherUpdater {
    inner: Mutex<Inner>,
    #[cfg(signed_updates)]
    channel: Result<signed::Channel, &'static str>,
}

pub(crate) fn configure(context: &mut tauri::Context<Wry>, isolated: bool) -> LauncherUpdater {
    #[cfg(signed_updates)]
    let channel = signed::configure(context, isolated);
    #[cfg(not(signed_updates))]
    let _ = isolated;
    LauncherUpdater {
        inner: Mutex::new(Inner {
            snapshot: Snapshot {
                current: context.package_info().version.to_string(),
                available: None,
                status: Status::Idle,
                error: None,
                last_check: None,
                releases_url: None,
            },
            #[cfg(signed_updates)]
            pending: None,
            #[cfg(signed_updates)]
            staged: None,
        }),
        #[cfg(signed_updates)]
        channel,
    }
}

pub(crate) fn start(app: &AppHandle) -> tauri::Result<()> {
    #[cfg(signed_updates)]
    if app.state::<LauncherUpdater>().channel.is_ok() {
        app.plugin(tauri_plugin_updater::Builder::new().build())?;
        let _ = check(app);
        let handle = app.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(3600));
                let _ = check(&handle);
            }
        });
    }
    #[cfg(not(signed_updates))]
    let _ = app;
    Ok(())
}

impl LauncherUpdater {
    /// The state for `/v1/inventory` and the MCP `get_inventory`. A poisoned lock tells nothing rather than something wrong.
    pub(crate) fn agent_view(&self) -> Option<artcraft_launcher_core::automation::LauncherUpdate> {
        self.inner.lock().ok().map(|inner| inner.snapshot.for_agents())
    }
}

#[tauri::command]
pub(crate) fn launcher_update_state(state: State<'_, LauncherUpdater>) -> Result<Snapshot, String> {
    Ok(state.inner.lock().map_err(|e| e.to_string())?.snapshot.clone())
}

#[tauri::command]
pub(crate) fn launcher_update_check(app: AppHandle) -> Result<Snapshot, String> {
    check(&app).map(|(snapshot, _)| snapshot)
}

/// The state after the call and whether this call started the work: a check or a download already under way, or a restart
/// waiting, is not started by it (`false`), and neither is a refusal that leaves the launcher in `error`.
fn check(app: &AppHandle) -> Result<(Snapshot, bool), String> {
    let state = app.state::<LauncherUpdater>();
    let mut inner = state.inner.lock().map_err(|e| e.to_string())?;
    if inner.snapshot.status.is_busy() {
        return Ok((inner.snapshot.clone(), false));
    }
    inner.snapshot.available = None;
    #[cfg(not(signed_updates))]
    return Ok((inner.change(app, Status::Error, Some("installation_unsupported")), false));
    #[cfg(signed_updates)]
    {
        let channel = match &state.channel {
            Ok(channel) => channel.clone(),
            Err(error) => return Ok((inner.change(app, Status::Error, Some(error)), false)),
        };
        inner.pending = None;
        let snapshot = inner.change(app, Status::Checking, None);
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            let result = signed::check(&handle, channel).await;
            let state = handle.state::<LauncherUpdater>();
            if let Ok(mut inner) = state.inner.lock() {
                let (outcome, reason, status, error) = check_result(&result);
                inner.snapshot.record_check(outcome, reason, artcraft_launcher_native::now());
                if let Ok(Some(update)) = result {
                    inner.snapshot.available = Some(Available {
                        version: update.version.clone(),
                        notes: update.body.as_deref().unwrap_or_default().chars().take(4_000).collect(),
                    });
                    inner.pending = Some(update);
                }
                inner.change(&handle, status, error);
            }
        });
        Ok((snapshot, true))
    }
}

#[tauri::command]
pub(crate) fn launcher_update_install(app: AppHandle) -> Result<Snapshot, String> {
    install(&app).map(|(snapshot, _)| snapshot)
}

/// What the local API runs: the very functions the window's buttons run, so the signed check and the signed install are one path.
pub(crate) struct ForAgents(pub(crate) AppHandle);

impl crate::local_api::UpdateControl for ForAgents {
    fn state(&self) -> Result<artcraft_launcher_core::automation::LauncherUpdate, String> {
        Ok(self.0.state::<LauncherUpdater>().inner.lock().map_err(|e| e.to_string())?.snapshot.for_agents())
    }
    fn check(&self) -> Result<crate::local_api::Step, String> {
        check(&self.0).map(|(snapshot, started)| crate::local_api::Step { update: snapshot.for_agents(), started })
    }
    fn install(&self) -> Result<crate::local_api::Step, String> {
        install(&self.0).map(|(snapshot, started)| crate::local_api::Step { update: snapshot.for_agents(), started })
    }
}

fn install(app: &AppHandle) -> Result<(Snapshot, bool), String> {
    let app = app.clone();
    let state = app.state::<LauncherUpdater>();
    let mut inner = state.inner.lock().map_err(|e| e.to_string())?;
    if inner.snapshot.status.is_busy() {
        return Ok((inner.snapshot.clone(), false));
    }
    #[cfg(not(signed_updates))]
    return Ok((inner.change(&app, Status::Error, Some("installation_unsupported")), false));
    #[cfg(signed_updates)]
    {
        let Some(update) = inner.pending.take() else {
            if matches!(inner.snapshot.status, Status::Error) {
                return Ok((inner.snapshot.clone(), false));
            }
            return Ok((inner.change(&app, Status::Error, Some("update_unavailable")), false));
        };
        let snapshot = inner.change(&app, Status::Downloading, None);
        let handle = app.clone();
        tauri::async_runtime::spawn(async move {
            let result = signed::install(update).await;
            let state = handle.state::<LauncherUpdater>();
            let Ok(mut inner) = state.inner.lock() else {
                return;
            };
            match result {
                Ok(staged) => inner.staged = Some(staged),
                Err(error) => {
                    inner.snapshot.available = None;
                    inner.change(&handle, Status::Error, Some(error));
                    return;
                }
            }
            inner.change(&handle, Status::RestartPending, None);
            drop(inner);
            restart_when_idle(handle);
        });
        Ok((snapshot, true))
    }
}

#[tauri::command]
pub(crate) fn launcher_update_restart(app: AppHandle) -> Result<Snapshot, String> {
    let state = app.state::<LauncherUpdater>();
    let mut inner = state.inner.lock().map_err(|error| error.to_string())?;
    if !matches!(inner.snapshot.status, Status::Ready) {
        return Ok(inner.snapshot.clone());
    }
    let snapshot = inner.change(&app, Status::RestartPending, None);
    drop(inner);
    restart_when_idle(app);
    Ok(snapshot)
}

fn restart_when_idle(handle: AppHandle) {
    std::thread::spawn(move || {
        let native = handle.state::<Mutex<NativeState>>();
        let state = handle.state::<LauncherUpdater>();
        loop {
            let idle = match native.lock() {
                Ok(mut native) => native.begin_restart(),
                Err(_) => {
                    if let Ok(mut inner) = state.inner.lock() {
                        inner.change(&handle, Status::Ready, Some("restart_failed"));
                    }
                    return;
                }
            };
            if idle {
                #[cfg(signed_updates)]
                {
                    let staged = match state.inner.lock() {
                        Ok(mut inner) => {
                            inner.change(&handle, Status::Restarting, None);
                            inner.staged.take()
                        }
                        Err(_) => None,
                    };
                    // macOS and Linux have already installed the update: the old process must not keep running on new files.
                    #[cfg(not(windows))]
                    let staged = staged.or(Some(signed::Staged {}));
                    let result = staged.ok_or("restart_failed").and_then(|staged| signed::finish(&handle, staged));
                    if let Err(error) = result {
                        // The setup did not start: the current version keeps running.
                        if let Ok(mut native) = native.lock() {
                            native.cancel_restart();
                        }
                        if let Ok(mut inner) = state.inner.lock() {
                            inner.snapshot.available = None;
                            inner.change(&handle, Status::Error, Some(error));
                        }
                    }
                }
                #[cfg(not(signed_updates))]
                handle.exit(RESTART_EXIT_CODE);
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(350));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> Snapshot {
        Snapshot { current: "0.22.0".into(), available: None, status: Status::Idle, error: None, last_check: None, releases_url: None }
    }

    #[test]
    fn a_check_that_found_nothing_is_not_told_like_one_that_failed() {
        let mut state = snapshot();
        // Never checked: nothing to say, which is not the same as «it worked».
        assert!(state.last_check.is_none());
        assert!(state.for_agents().last_check.is_none());

        state.record_check("up_to_date", None, 100);
        let worked = serde_json::to_value(&state).unwrap();
        assert_eq!(worked["last_check"], serde_json::json!({"outcome": "up_to_date", "at": 100}));

        state.status = Status::Error;
        state.error = Some("check_failed");
        state.record_check("failed", Some("network"), 200);
        let failed = serde_json::to_value(&state).unwrap();
        assert_eq!(failed["last_check"], serde_json::json!({"outcome": "failed", "reason": "network", "at": 200}));
        assert_ne!(worked["last_check"], failed["last_check"]);
        // The newest check replaces the older one.
        assert_eq!(state.last_check, Some(LastCheck { outcome: "failed", reason: Some("network"), at: 200 }));
    }

    #[cfg(signed_updates)]
    #[test]
    fn each_result_of_a_check_leaves_its_own_outcome_and_state() {
        let failed = |code, reason| Err(CheckError { code, reason });
        assert_eq!(check_result(&Ok(Some(()))), ("available", None, Status::Available, None));
        assert_eq!(check_result::<()>(&Ok(None)), ("up_to_date", None, Status::Idle, None));
        assert_eq!(check_result::<()>(&failed("check_failed", "network")), ("failed", Some("network"), Status::Error, Some("check_failed")));
        assert_eq!(check_result::<()>(&failed("release_invalid", "release")), ("failed", Some("release"), Status::Error, Some("release_invalid")));
        assert_eq!(check_result::<()>(&failed("channel_invalid", "other")), ("failed", Some("other"), Status::Error, Some("channel_invalid")));
    }

    /// #497: a copy that cannot update itself says so, with the page to download from, in the window's state and the agents'.
    #[test]
    fn a_copy_that_cannot_update_itself_gives_the_releases_page_to_the_window_and_to_the_agents() {
        let mut state = snapshot();
        state.status = Status::Error;
        state.error = Some(MANUAL_UPDATE);
        state.releases_url = releases_link(state.error);
        state.record_check("failed", Some("manual"), 400);
        let window = serde_json::to_value(&state).unwrap();
        assert_eq!(window["error"], "manual_update_needed");
        assert_eq!(window["releases_url"], RELEASES_URL);
        let agents = serde_json::to_value(state.for_agents()).unwrap();
        assert_eq!(agents["error"], "manual_update_needed");
        assert_eq!(agents["releases_url"], RELEASES_URL);
        assert_eq!(agents["last_check"]["reason"], "manual");
        // No other error carries a link, and a state without one has no field.
        for error in [None, Some("check_failed"), Some("release_invalid"), Some("download_or_signature_failed")] {
            assert_eq!(releases_link(error), None, "{error:?}");
        }
        assert!(serde_json::to_value(snapshot()).unwrap().get("releases_url").is_none());
        assert!(RELEASES_URL.starts_with("https://github.com/pampa-stack/shiftanything/"));
    }

    #[cfg(signed_updates)]
    #[test]
    fn a_missing_file_or_a_wrong_signature_is_a_failed_check_with_the_manual_message_not_a_silent_one() {
        let manual = Err(CheckError { code: MANUAL_UPDATE, reason: "manual" });
        assert_eq!(check_result::<()>(&manual), ("failed", Some("manual"), Status::Error, Some("manual_update_needed")));
    }

    #[test]
    fn the_agents_get_the_state_the_window_gets() {
        let mut state = snapshot();
        state.status = Status::Error;
        state.error = Some("check_failed");
        state.record_check("failed", Some("server"), 300);
        let seen = state.for_agents();
        assert_eq!((seen.current.as_str(), seen.status.as_str(), seen.error.as_deref()), ("0.22.0", "error", Some("check_failed")));
        let check = seen.last_check.unwrap();
        assert_eq!((check.outcome.as_str(), check.reason.as_deref(), check.at), ("failed", Some("server"), 300));
        // The window reads `status` as serde writes it: both sides must agree on every word.
        for status in [
            Status::Idle,
            Status::Checking,
            Status::Available,
            Status::Downloading,
            Status::Ready,
            Status::RestartPending,
            Status::Restarting,
            Status::Error,
        ] {
            let code = status.code();
            assert_eq!(serde_json::to_value(&status).unwrap(), serde_json::json!(code));
        }
    }
}
