//! API keys: generated here, kept only in the system keyring, listed on disk without secrets.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use subtle::ConstantTimeEq;

/// Keyring service under which every key is stored, one entry per key id.
pub const SERVICE: &str = "ShiftAnything local API";
const PREFIX: &str = "sfa_";
const ID_BYTES: usize = 8;
const SECRET_BYTES: usize = 32;
const MAX_NAME: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    Read,
    Install,
    Update,
    Remove,
    /// Updates the launcher itself and restarts it. Separate from `Update` (the apps), so keys made before it do not gain it.
    LauncherUpdate,
}

/// Where secrets live. The desktop uses the system keyring; tests use memory.
pub trait SecretStore: Send + Sync {
    fn set(&self, id: &str, value: &str) -> Result<(), String>;
    fn get(&self, id: &str) -> Result<Option<String>, String>;
    fn delete(&self, id: &str) -> Result<(), String>;
}

/// macOS Keychain, Windows Credential Manager or the freedesktop Secret Service.
pub struct SystemKeyring;

impl SecretStore for SystemKeyring {
    fn set(&self, id: &str, value: &str) -> Result<(), String> {
        keyring::Entry::new(SERVICE, id).and_then(|entry| entry.set_password(value)).map_err(keyring_error)
    }
    fn get(&self, id: &str) -> Result<Option<String>, String> {
        match keyring::Entry::new(SERVICE, id).and_then(|entry| entry.get_password()) {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(keyring_error(error)),
        }
    }
    fn delete(&self, id: &str) -> Result<(), String> {
        match keyring::Entry::new(SERVICE, id).and_then(|entry| entry.delete_credential()) {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(keyring_error(error)),
        }
    }
}

// keyring errors describe the store, never the secret.
fn keyring_error(error: keyring::Error) -> String {
    format!("System keyring unavailable: {error}")
}

/// What the window lists. No secret.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeyInfo {
    pub id: String,
    pub name: String,
    pub permissions: BTreeSet<Permission>,
    pub created_at: i64,
}

/// What the keyring holds for one key. Its permissions are the ones enforced.
#[derive(Serialize, Deserialize)]
struct Stored {
    secret: String,
    permissions: BTreeSet<Permission>,
}

/// A key that passed the check: its id and the permissions the keyring grants.
#[derive(Debug)]
pub struct Granted {
    pub id: String,
    pub permissions: BTreeSet<Permission>,
}

pub struct Keys {
    list: PathBuf,
    store: Box<dyn SecretStore>,
    cache: Mutex<HashMap<String, Stored>>,
    lock: Mutex<()>,
}

impl Keys {
    pub fn new(list: PathBuf, store: Box<dyn SecretStore>) -> Self {
        Self { list, store, cache: Mutex::default(), lock: Mutex::default() }
    }

    pub fn list(&self) -> Vec<KeyInfo> {
        std::fs::read(&self.list).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
    }

    fn save(&self, keys: &[KeyInfo]) -> Result<(), String> {
        artcraft_launcher_native::paths::write_atomic(&self.list, &serde_json::to_vec_pretty(keys).map_err(|error| error.to_string())?)
    }

    /// Returns the full key once. Only the keyring keeps it afterwards.
    pub fn create(&self, name: &str, permissions: BTreeSet<Permission>) -> Result<(KeyInfo, String), String> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME || name.chars().any(char::is_control) {
            return Err(format!("Key name must be 1 to {MAX_NAME} characters"));
        }
        if permissions.is_empty() {
            return Err("Choose at least one permission".into());
        }
        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut keys = self.list();
        let id = random_hex(ID_BYTES)?;
        let secret = random_hex(SECRET_BYTES)?;
        let stored =
            serde_json::to_string(&Stored { secret: secret.clone(), permissions: permissions.clone() }).map_err(|error| error.to_string())?;
        self.store.set(&id, &stored)?;
        self.cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(id.clone(), Stored { secret: secret.clone(), permissions: permissions.clone() });
        let info = KeyInfo { id: id.clone(), name: name.into(), permissions, created_at: artcraft_launcher_native::now() };
        keys.push(info.clone());
        if let Err(error) = self.save(&keys) {
            // Never leave a usable secret that the window cannot list or revoke.
            self.cache.lock().unwrap_or_else(PoisonError::into_inner).remove(&id);
            let _ = self.store.delete(&id);
            return Err(error);
        }
        Ok((info, format!("{PREFIX}{id}_{secret}")))
    }

    pub fn revoke(&self, id: &str) -> Result<(), String> {
        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        self.cache.lock().unwrap_or_else(PoisonError::into_inner).remove(id);
        let mut keys = self.list();
        let before = keys.len();
        keys.retain(|key| key.id != id);
        if keys.len() == before {
            return Err("Unknown key".into());
        }
        // Memory and list first: an unlisted key never passes, even if the keyring does not answer.
        self.save(&keys)?;
        self.store.delete(id)
    }

    /// Reads every listed key from the keyring once, when the API is switched on, so that no
    /// request ever waits on the keyring (or on a prompt the system shows for it).
    pub fn load(&self) -> Result<(), String> {
        // Held while reading: a key created meanwhile is listed and cached after this, not lost.
        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut loaded = HashMap::new();
        for key in self.list() {
            if let Some(value) = self.store.get(&key.id)?
                && let Ok(stored) = serde_json::from_str::<Stored>(&value)
            {
                loaded.insert(key.id, stored);
            }
        }
        *self.cache.lock().unwrap_or_else(PoisonError::into_inner) = loaded;
        Ok(())
    }

    /// Checks an `Authorization` header value against keys loaded from the keyring. A key must
    /// also still be listed for this profile. Never touches the keyring itself.
    pub fn authorize(&self, header: &str) -> Option<Granted> {
        let (id, secret) = parse(header.strip_prefix("Bearer ")?)?;
        if !self.list().iter().any(|key| key.id == id) {
            return None;
        }
        let cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        let stored = cache.get(id)?;
        bool::from(stored.secret.as_bytes().ct_eq(secret.as_bytes())).then(|| Granted { id: id.into(), permissions: stored.permissions.clone() })
    }
}

fn parse(key: &str) -> Option<(&str, &str)> {
    let (id, secret) = key.strip_prefix(PREFIX)?.split_once('_')?;
    let hex = |value: &str, bytes: usize| value.len() == bytes * 2 && value.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
    (hex(id, ID_BYTES) && hex(secret, SECRET_BYTES)).then_some((id, secret))
}

/// True when a text holds something shaped like a key, so logs can drop it.
pub fn looks_like_key(text: &str) -> bool {
    text.contains(PREFIX)
}

fn random_hex(bytes: usize) -> Result<String, String> {
    let mut buffer = vec![0u8; bytes];
    getrandom::fill(&mut buffer).map_err(|error| error.to_string())?;
    Ok(buffer.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[derive(Default)]
    pub(crate) struct MemoryStore(pub(crate) Mutex<HashMap<String, String>>);
    impl SecretStore for std::sync::Arc<MemoryStore> {
        fn set(&self, id: &str, value: &str) -> Result<(), String> {
            self.0.lock().unwrap().insert(id.into(), value.into());
            Ok(())
        }
        fn get(&self, id: &str) -> Result<Option<String>, String> {
            Ok(self.0.lock().unwrap().get(id).cloned())
        }
        fn delete(&self, id: &str) -> Result<(), String> {
            self.0.lock().unwrap().remove(id);
            Ok(())
        }
    }

    fn keys() -> (tempfile::TempDir, Keys, std::sync::Arc<MemoryStore>) {
        let dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(MemoryStore::default());
        let keys = Keys::new(dir.path().join("keys.json"), Box::new(store.clone()));
        (dir, keys, store)
    }

    #[test]
    fn a_created_key_is_granted_its_keyring_permissions_until_revoked() {
        let (_dir, keys, _store) = keys();
        let (info, key) = keys.create("agent", BTreeSet::from([Permission::Read])).unwrap();
        let granted = keys.authorize(&format!("Bearer {key}")).unwrap();
        assert_eq!(granted.id, info.id);
        assert_eq!(granted.permissions, BTreeSet::from([Permission::Read]));
        keys.revoke(&info.id).unwrap();
        assert!(keys.authorize(&format!("Bearer {key}")).is_none());
    }

    #[test]
    fn wrong_malformed_or_unlisted_keys_are_refused() {
        let (_dir, keys, store) = keys();
        let (info, key) = keys.create("agent", BTreeSet::from([Permission::Install])).unwrap();
        let mut wrong = key.clone();
        let last = if wrong.ends_with('0') { '1' } else { '0' };
        wrong.pop();
        wrong.push(last);
        for header in [format!("Bearer {wrong}"), key.clone(), "Bearer ".into(), "Bearer sfa_".into(), "Basic abc".into()] {
            assert!(keys.authorize(&header).is_none(), "{header} must be refused");
        }
        // A secret planted in the keyring is not enough: the key must also be listed.
        let planted = serde_json::to_string(&Stored { secret: "a".repeat(64), permissions: BTreeSet::from([Permission::Remove]) }).unwrap();
        store.0.lock().unwrap().insert("00000000000000ff".into(), planted);
        keys.load().unwrap();
        assert!(keys.authorize(&format!("Bearer sfa_00000000000000ff_{}", "a".repeat(64))).is_none());
        // Permissions edited in the listing on disk grant nothing: the keyring copy decides.
        let mut listed = keys.list();
        listed[0].permissions.insert(Permission::Remove);
        keys.save(&listed).unwrap();
        keys.load().unwrap();
        assert_eq!(keys.authorize(&format!("Bearer {key}")).unwrap().permissions, BTreeSet::from([Permission::Install]));
        assert_eq!(info.permissions, BTreeSet::from([Permission::Install]));
    }

    #[test]
    fn keys_survive_a_restart_only_through_the_keyring() {
        let (dir, keys, store) = keys();
        let (_info, key) = keys.create("agent", BTreeSet::from([Permission::Read])).unwrap();
        let restarted = Keys::new(dir.path().join("keys.json"), Box::new(store.clone()));
        assert!(restarted.authorize(&format!("Bearer {key}")).is_none(), "nothing is read before the API is switched on");
        restarted.load().unwrap();
        assert!(restarted.authorize(&format!("Bearer {key}")).is_some());
        store.0.lock().unwrap().clear();
        restarted.load().unwrap();
        assert!(restarted.authorize(&format!("Bearer {key}")).is_none());
    }

    #[test]
    fn a_key_dropped_from_the_listing_is_refused_even_while_cached() {
        let (_dir, keys, _store) = keys();
        let (_info, key) = keys.create("agent", BTreeSet::from([Permission::Read])).unwrap();
        keys.save(&[]).unwrap();
        assert!(keys.authorize(&format!("Bearer {key}")).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn revoking_stops_a_key_even_when_the_listing_cannot_be_written() {
        use std::os::unix::fs::PermissionsExt;
        let (dir, keys, _store) = keys();
        let (info, key) = keys.create("agent", BTreeSet::from([Permission::Read])).unwrap();
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o500)).unwrap();
        let probe = std::fs::File::create(dir.path().join(".probe")).is_ok();
        assert!(!probe, "mode 0500 did not deny writes; run this test as an unprivileged user");
        assert!(keys.revoke(&info.id).is_err());
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(keys.list().iter().any(|listed| listed.id == info.id), "the failed write left the listing as it was");
        assert!(keys.authorize(&format!("Bearer {key}")).is_none());
    }

    #[test]
    fn the_secret_never_reaches_the_disk() {
        let (dir, keys, store) = keys();
        let (_info, key) = keys.create("agent", BTreeSet::from([Permission::Read])).unwrap();
        let secret = key.rsplit('_').next().unwrap();
        assert!(store.0.lock().unwrap().values().any(|value| value.contains(secret)));
        for entry in std::fs::read_dir(dir.path()).unwrap() {
            let bytes = std::fs::read(entry.unwrap().path()).unwrap();
            assert!(!String::from_utf8_lossy(&bytes).contains(secret));
        }
    }

    #[test]
    fn names_and_permissions_are_required() {
        let (_dir, keys, _store) = keys();
        assert!(keys.create(" ", BTreeSet::from([Permission::Read])).is_err());
        assert!(keys.create("agent", BTreeSet::new()).is_err());
        assert!(keys.create(&"x".repeat(65), BTreeSet::from([Permission::Read])).is_err());
    }
}
