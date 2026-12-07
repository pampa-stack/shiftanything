//! Profile-local favorites. No installer or backend command is reachable from this store.
use std::{collections::BTreeSet, io::Read, path::PathBuf};

const MAX_FILE: u64 = 65_536;

pub struct Favorites {
    path: PathBuf,
    ids: BTreeSet<String>,
}

impl Favorites {
    pub fn load(profile: &std::path::Path) -> Result<Self, String> {
        let path = profile.join("favorites.json");
        let ids = match std::fs::symlink_metadata(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => BTreeSet::new(),
            Err(error) => return Err(error.to_string()),
            Ok(metadata) => {
                if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > MAX_FILE {
                    return Err("Invalid favorites file".into());
                }
                let mut bytes = Vec::new();
                std::fs::File::open(&path)
                    .map_err(|error| error.to_string())?
                    .take(MAX_FILE + 1)
                    .read_to_end(&mut bytes)
                    .map_err(|error| error.to_string())?;
                if bytes.len() as u64 > MAX_FILE {
                    return Err("Favorites file is too large".into());
                }
                let ids: BTreeSet<String> = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
                // An id the app does not know now stays, unseen: a card that came from the signed file is a favorite
                // again as soon as the file is there. Only well-formed ids are kept.
                ids.into_iter().filter(|id| known(id) || artcraft_launcher_core::shift_catalog::id_ok(id)).collect()
            }
        };
        Ok(Self { path, ids })
    }

    pub fn ids(&self) -> &BTreeSet<String> {
        &self.ids
    }

    pub fn set(&mut self, id: String, favorite: bool) -> Result<BTreeSet<String>, String> {
        // A favorite whose card is not here today (it came from the signed file and the file is missing) can be taken off.
        if favorite && !known(&id) {
            return Err("Unknown curated app".into());
        }
        let mut ids = self.ids.clone();
        if favorite {
            ids.insert(id);
        } else {
            ids.remove(&id);
        }
        let bytes = serde_json::to_vec(&ids).map_err(|error| error.to_string())?;
        if bytes.len() as u64 > MAX_FILE {
            return Err("Too many favorites".into());
        }
        artcraft_launcher_native::paths::write_atomic(&self.path, &bytes)?;
        self.ids = ids;
        Ok(self.ids.clone())
    }
}

/// An app of the catalog, an entry of the AI section (#115) or a creator (#212): all can be saved as favorites.
fn known(id: &str) -> bool {
    artcraft_launcher_core::curated::apps().iter().any(|app| app.id == id)
        || artcraft_launcher_core::ai_catalog::entry(id).is_some()
        || artcraft_launcher_core::creator::entry(id).is_some()
}

#[cfg(test)]
mod tests {
    #[test]
    fn favorites_survive_restart_and_remain_in_their_profile() -> Result<(), String> {
        let first = tempfile::tempdir().map_err(|error| error.to_string())?;
        let second = tempfile::tempdir().map_err(|error| error.to_string())?;
        let mut store = super::Favorites::load(first.path())?;
        store.set("handy".into(), true)?;
        assert!(super::Favorites::load(first.path())?.ids().contains("handy"));
        assert!(super::Favorites::load(second.path())?.ids().is_empty());
        assert!(store.set("unknown-app".into(), true).is_err());
        assert!(store.set("unknown-app".into(), false).is_ok(), "an id that is not known can still be taken off");
        assert_eq!(super::Favorites::load(first.path())?.ids().len(), 1);
        std::fs::write(first.path().join("favorites.json"), r#"["handy","card-from-the-file","Bad Id!"]"#).map_err(|error| error.to_string())?;
        let kept: Vec<_> = super::Favorites::load(first.path())?.ids().iter().cloned().collect();
        assert_eq!(kept, ["card-from-the-file", "handy"], "a favorite whose card is not here today stays; a malformed id does not");
        store.set("handy".into(), false)?;
        assert!(super::Favorites::load(first.path())?.ids().is_empty());
        // An AI entry is saved and survives a restart like an app; an id that looks like one but is not in the catalog is refused.
        let ai = artcraft_launcher_core::ai_catalog::catalog()?.entries[0].id.clone();
        store.set(ai.clone(), true)?;
        assert!(super::Favorites::load(first.path())?.ids().contains(&ai));
        assert!(store.set("ai-nobody--nothing".into(), true).is_err());
        // A Creator entry (#212) is saved and survives a restart; an unknown creator id is refused.
        let creator = artcraft_launcher_core::creator::catalog()?.entries[0].id.clone();
        store.set(creator.clone(), true)?;
        assert!(super::Favorites::load(first.path())?.ids().contains(&creator));
        assert!(store.set("creator-nessuno-qui".into(), true).is_err());
        store.set(creator.clone(), false)?;
        assert!(!super::Favorites::load(first.path())?.ids().contains(&creator));
        Ok(())
    }
}
