//! Local API (#14): off by default, loopback only, keys in the system keyring. Actions go through
//! the same bridge and checks as the scoped catalog MCP and still need approval in the window.
mod audit;
mod keys;
mod server;

use keys::{KeyInfo, Keys, Permission, SystemKeyring};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

pub const PORT: u16 = 47615;
const RECENT: usize = 10;

#[derive(Default, Serialize, Deserialize)]
struct Settings {
    enabled: bool,
}

pub struct LocalApi {
    profile_root: PathBuf,
    directory: PathBuf,
    keys: Arc<Keys>,
    audit: Arc<audit::Audit>,
    server: Mutex<Option<server::Server>>,
    error: Mutex<Option<String>>,
    lifecycle: bool,
    isolated: bool,
    updates: Mutex<Option<Arc<dyn server::UpdateControl>>>,
}

pub use server::{Step, UpdateControl};

#[derive(Serialize)]
pub struct View {
    available: bool,
    enabled: bool,
    address: Option<String>,
    error: Option<String>,
    keys: Vec<KeyInfo>,
    recent: Vec<audit::Entry>,
}

#[derive(Serialize)]
pub struct Created {
    key: String,
    info: KeyInfo,
}

impl LocalApi {
    pub fn new(root: &Path, lifecycle: bool, isolated: bool) -> Result<Self, String> {
        let directory = root.join("local-api");
        if std::fs::symlink_metadata(&directory).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
            return Err("local API directory is a symlink".into());
        }
        std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700)).map_err(|error| error.to_string())?;
        }
        Ok(Self {
            profile_root: root.to_path_buf(),
            keys: Arc::new(Keys::new(directory.join("keys.json"), Box::new(SystemKeyring))),
            audit: Arc::new(audit::Audit::new(&directory)),
            directory,
            server: Mutex::default(),
            error: Mutex::default(),
            lifecycle,
            isolated,
            updates: Mutex::default(),
        })
    }

    /// Gives the server the launcher's own update, once the window exists. Without it those requests answer 503.
    pub fn attach_updates(&self, control: Arc<dyn UpdateControl>) {
        *self.updates.lock().unwrap_or_else(PoisonError::into_inner) = Some(control);
    }

    fn settings(&self) -> Settings {
        std::fs::read(self.directory.join("settings.json")).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
    }

    /// Starts the server when it is switched on and not running. A failure (busy port, keyring)
    /// is shown and retried later; it never switches the API off.
    pub fn ensure(&self) {
        if !self.lifecycle || !self.settings().enabled {
            return;
        }
        let mut server = self.server.lock().unwrap_or_else(PoisonError::into_inner);
        if server.is_some() {
            return;
        }
        let started = self.keys.load().and_then(|()| {
            let bridge = artcraft_launcher_native::automation::directory()?;
            let ai_roots = crate::ai_install::automation_roots(self.isolated, &self.profile_root);
            server::Server::start(
                PORT,
                Arc::new(server::Context::new(
                    self.keys.clone(),
                    self.audit.clone(),
                    bridge,
                    ai_roots,
                    self.updates.lock().unwrap_or_else(PoisonError::into_inner).clone(),
                )),
            )
        });
        let mut error = self.error.lock().unwrap_or_else(PoisonError::into_inner);
        match started {
            Ok(started) => {
                eprintln!("Local API listening on {}", started.address());
                *server = Some(started);
                *error = None;
            }
            Err(message) => *error = Some(message),
        }
    }

    /// Stops and joins the server, so a relaunched process can bind the port again.
    pub fn stop(&self) {
        drop(self.server.lock().unwrap_or_else(PoisonError::into_inner).take());
    }

    fn set_enabled(&self, enabled: bool) -> Result<(), String> {
        if !self.lifecycle {
            return Err("The local API requires an active lifecycle profile".into());
        }
        let bytes = serde_json::to_vec(&Settings { enabled }).map_err(|error| error.to_string())?;
        artcraft_launcher_native::paths::write_atomic(&self.directory.join("settings.json"), &bytes)?;
        if enabled {
            self.ensure();
        } else {
            self.stop();
            *self.error.lock().unwrap_or_else(PoisonError::into_inner) = None;
        }
        Ok(())
    }

    fn view(&self) -> View {
        View {
            available: self.lifecycle,
            enabled: self.settings().enabled,
            address: self.server.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|server| format!("http://{}", server.address())),
            error: self.error.lock().unwrap_or_else(PoisonError::into_inner).clone(),
            keys: self.keys.list(),
            recent: self.audit.recent(RECENT),
        }
    }
}

// Commands run off the main thread: the keyring may wait on a system prompt.
async fn blocking<T: Send + 'static>(api: &Arc<LocalApi>, work: impl FnOnce(&LocalApi) -> Result<T, String> + Send + 'static) -> Result<T, String> {
    let api = api.clone();
    tauri::async_runtime::spawn_blocking(move || work(&api)).await.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn local_api_state(api: tauri::State<'_, Arc<LocalApi>>) -> Result<View, String> {
    blocking(&api, |api| {
        api.ensure();
        Ok(api.view())
    })
    .await
}

#[tauri::command]
pub async fn local_api_set_enabled(enabled: bool, api: tauri::State<'_, Arc<LocalApi>>) -> Result<View, String> {
    blocking(&api, move |api| {
        api.set_enabled(enabled)?;
        Ok(api.view())
    })
    .await
}

#[tauri::command]
pub async fn local_api_create_key(name: String, permissions: BTreeSet<Permission>, api: tauri::State<'_, Arc<LocalApi>>) -> Result<Created, String> {
    blocking(&api, move |api| {
        let (info, key) = api.keys.create(&name, permissions)?;
        Ok(Created { key, info })
    })
    .await
}

#[tauri::command]
pub async fn local_api_revoke_key(id: String, api: tauri::State<'_, Arc<LocalApi>>) -> Result<View, String> {
    blocking(&api, move |api| {
        api.keys.revoke(&id)?;
        Ok(api.view())
    })
    .await
}
