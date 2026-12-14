//! Closed launcher operations: no commands, arguments, paths or URLs supplied by agents.
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Install,
    Update,
    Open,
    Remove,
    UpdateAll,
    Cancel,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub id: String,
    pub operation: Operation,
    pub apps: Vec<String>,
}
impl Request {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() || self.id.len() > 64 || !self.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err("invalid request identity".into());
        }
        if self.apps.is_empty() || self.apps.len() > 32 || (self.operation != Operation::UpdateAll && self.apps.len() != 1) {
            return Err("invalid app count".into());
        }
        let mut ids = std::collections::HashSet::new();
        for id in &self.apps {
            let entry = crate::curated::bundled().iter().find(|a| &a.id == id).ok_or("unknown curated app")?;
            let has_recipe = crate::CraftApp::by_id(id)
                .is_some_and(|native| entry.repo.trim_end_matches('/') == format!("https://github.com/{}", native.repo))
                || crate::flathub::approved_catalog_identity(entry)
                || crate::flathub::catalog_flatpak_id(entry).is_some();
            if !ids.insert(id) || !has_recipe {
                return Err("unapproved recipe identity".into());
            }
        }
        Ok(())
    }
}
impl InventoryEntry {
    /// Says that the installed system package is one the launcher leaves alone (#161) and that it can't be
    /// removed through the launcher. Every inventory built from detected copies calls this.
    pub fn note_left_alone(&mut self, installed: Option<&crate::Installed>) {
        if let Some(why) = installed.and_then(|copy| copy.left_alone.as_ref()) {
            self.left_alone = Some(why.code().to_string());
            self.can_remove = Some(false);
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct InventoryEntry {
    pub id: String,
    pub detected: bool,
    pub installed: bool,
    pub compatible: bool,
    pub installable: bool,
    pub update_available: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_open: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_remove: Option<bool>,
    pub installed_version: Option<String>,
    pub latest_version: Option<String>,
    /// The newer release `latest_version` stands in for, when that one has no package the
    /// launcher takes on this system (#105).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newer_without_package: Option<String>,
    /// Version whose compatible package has no published SHA-256.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_without_checksum: Option<String>,
    /// Why the launcher leaves the installed system package alone (#161): `system_sources` (a software
    /// source offers that version) or `origin_unknown`. Such a copy is never updated, replaced or removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_alone: Option<String>,
    /// The version the verified package cycle of this app ran on, against the version its card shows now (#385, #387; information only,
    /// the app stays verified): `current`, `earlier` (tested on `proven`) or `unknown`.
    /// Absent when the app has no verified cycle here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified_proof: Option<crate::verified_versions::Proof>,
    pub job: Option<String>,
}
impl Request {
    pub fn validate_state(&self, snapshot: &Snapshot) -> Result<(), String> {
        self.validate()?;
        for id in &self.apps {
            let app = snapshot.apps.iter().find(|entry| &entry.id == id).ok_or("app not in native inventory")?;
            if !app.detected || (app.job.is_some() && self.operation != Operation::Cancel) {
                return Err("native state unavailable or app busy".into());
            }
            let allowed = match self.operation {
                Operation::Install => !app.installed && app.compatible && app.installable,
                Operation::Update | Operation::UpdateAll => app.installed && app.compatible && app.installable && app.update_available,
                Operation::Open => app.installed && app.can_open.unwrap_or(true),
                Operation::Remove => app.installed && app.can_remove.unwrap_or(true),
                Operation::Cancel => app.job.is_some(),
            };
            if !allowed {
                return Err(format!("operation {:?} is unavailable for {id} in its current native state", self.operation));
            }
        }
        Ok(())
    }
}

/// The outcome of the launcher's own last check for a newer version. Codes only: no text from the network, no addresses.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct UpdateCheck {
    /// `up_to_date` (the check worked, nothing new), `available` (it worked, a newer version exists) or `failed`.
    pub outcome: String,
    /// Only for `failed`: `network`, `server`, `release`, `manual` or `other`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Unix seconds when the check finished.
    pub at: i64,
}

/// What an agent may know about the launcher's own update, the same state the window shows.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct LauncherUpdate {
    pub current: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Only with the error `manual_update_needed` (this copy cannot update itself): the releases page to download the new version from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub releases_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub available_version: Option<String>,
    /// Absent until the first check ends (and for builds that do not check at all).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_check: Option<UpdateCheck>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Snapshot {
    pub updated_at: i64,
    pub apps: Vec<InventoryEntry>,
    pub results: std::collections::BTreeMap<String, String>,
    /// Older files and the egui launcher have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launcher_update: Option<LauncherUpdate>,
    /// AI catalog entries' live status and recorded installs (#223). Absent when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ai: Vec<crate::ai_install::AiInventoryEntry>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(operation: Operation) -> Request {
        Request { id: "test-request".into(), operation, apps: vec!["handy".into()] }
    }
    fn inventory() -> Snapshot {
        Snapshot {
            apps: vec![InventoryEntry { id: "handy".into(), detected: true, compatible: true, installable: true, ..Default::default() }],
            ..Default::default()
        }
    }
    #[test]
    fn flathub_copies_can_open_without_ownership_but_cannot_be_removed() {
        for id in crate::flathub::IDS.into_iter().chain(crate::flathub::catalog_ids()) {
            let open = Request { id: "web-test".into(), operation: Operation::Open, apps: vec![id.into()] };
            let remove = Request { operation: Operation::Remove, ..open.clone() };
            let mut snapshot = Snapshot {
                apps: vec![InventoryEntry {
                    id: id.into(),
                    detected: true,
                    installed: true,
                    can_open: Some(true),
                    can_remove: Some(false),
                    ..Default::default()
                }],
                ..Default::default()
            };
            assert!(open.validate_state(&snapshot).is_ok());
            assert!(remove.validate_state(&snapshot).is_err());
            snapshot.apps[0].can_remove = Some(true);
            assert!(remove.validate_state(&snapshot).is_ok());
        }
    }
    /// #161: an agent can open a system package the launcher leaves alone, but not install over it,
    /// update or remove it; the inventory built from the detected copy says why.
    #[test]
    fn a_system_package_left_alone_can_be_opened_but_not_updated_or_removed() {
        let copy = crate::Installed {
            version: crate::version::parse("2.0.1"),
            source: crate::InstallSource::Deb,
            location: "/usr/bin/handy".into(),
            package: Some("handy".into()),
            externally_managed: true,
            origin: None,
            installation: None,
            left_alone: Some(crate::LeftAlone::FromSources { origin: "noble/universe · archive.ubuntu.com".into() }),
        };
        let mut entry =
            InventoryEntry { id: "handy".into(), detected: true, installed: true, compatible: true, installable: false, ..Default::default() };
        entry.note_left_alone(Some(&copy));
        assert_eq!(entry.left_alone.as_deref(), Some("system_sources"));
        let snapshot = Snapshot { apps: vec![entry.clone()], ..Default::default() };
        assert!(request(Operation::Open).validate_state(&snapshot).is_ok());
        for operation in [Operation::Install, Operation::Update, Operation::UpdateAll, Operation::Remove] {
            let label = format!("{operation:?}");
            assert!(request(operation).validate_state(&snapshot).is_err(), "{label}");
        }
        // A copy the launcher manages leaves the entry as it was: it can be removed.
        let mut managed = InventoryEntry { id: "handy".into(), detected: true, installed: true, ..Default::default() };
        managed.note_left_alone(Some(&crate::Installed { left_alone: None, externally_managed: false, ..copy }));
        assert_eq!((managed.left_alone, managed.can_remove), (None, None));
    }

    #[test]
    fn operations_require_the_expected_native_state() {
        let mut state = inventory();
        assert!(request(Operation::Install).validate_state(&state).is_ok());
        for operation in [Operation::Update, Operation::UpdateAll, Operation::Open, Operation::Remove, Operation::Cancel] {
            assert!(request(operation).validate_state(&state).is_err());
        }
        state.apps[0].compatible = false;
        assert!(request(Operation::Install).validate_state(&state).is_err());
        state.apps[0].compatible = true;
        state.apps[0].installed = true;
        assert!(request(Operation::Install).validate_state(&state).is_err());
        assert!(request(Operation::Open).validate_state(&state).is_ok());
        assert!(request(Operation::Remove).validate_state(&state).is_ok());
        assert!(request(Operation::Update).validate_state(&state).is_err());
        state.apps[0].update_available = true;
        for operation in [Operation::Update, Operation::UpdateAll] {
            assert!(request(operation).validate_state(&state).is_ok());
        }
        state.apps[0].job = Some("Downloading".into());
        assert!(request(Operation::Update).validate_state(&state).is_err());
        assert!(request(Operation::Cancel).validate_state(&state).is_ok());
        state.apps[0].detected = false;
        assert!(request(Operation::Cancel).validate_state(&state).is_err());
    }
    #[test]
    fn approval_revalidates_state_and_rejects_unknown_inputs() {
        let mut state = inventory();
        let mut req = request(Operation::Install);
        assert!(req.validate_state(&state).is_ok());
        state.apps[0].installed = true;
        assert!(req.validate_state(&state).is_err());
        req.apps = vec!["unknown-app".into()];
        assert!(req.validate_state(&state).is_err());
        req.apps = vec!["handy".into(), "handy".into()];
        req.operation = Operation::UpdateAll;
        assert!(req.validate().is_err());
        assert!(serde_json::from_str::<Request>(r#"{"id":"test","operation":"shell","apps":["handy"]}"#).is_err());
        assert!(serde_json::from_str::<Request>(r#"{"id":"test","operation":"open","apps":["handy"],"command":"echo"}"#).is_err());
    }
    #[test]
    fn the_launcher_update_state_reaches_agents_and_old_files_still_read() {
        let state = LauncherUpdate {
            current: "0.22.0".into(),
            status: "error".into(),
            error: Some("check_failed".into()),
            releases_url: None,
            available_version: None,
            last_check: Some(UpdateCheck { outcome: "failed".into(), reason: Some("network".into()), at: 1_700_000_000 }),
        };
        let written = serde_json::to_value(Snapshot { launcher_update: Some(state.clone()), ..Default::default() }).unwrap();
        assert_eq!(written["launcher_update"]["last_check"]["outcome"], "failed");
        assert_eq!(written["launcher_update"]["last_check"]["reason"], "network");
        assert_eq!(serde_json::from_value::<Snapshot>(written).unwrap().launcher_update, Some(state));
        // A snapshot from before this field, and one from a launcher that does not report it.
        let old: Snapshot = serde_json::from_str(r#"{"updated_at":1,"apps":[],"results":{}}"#).unwrap();
        assert!(old.launcher_update.is_none());
        assert!(serde_json::to_value(old).unwrap().get("launcher_update").is_none());
        // A check that worked has no reason.
        let worked = serde_json::to_value(UpdateCheck { outcome: "up_to_date".into(), reason: None, at: 5 }).unwrap();
        assert!(worked.get("reason").is_none());
    }
}
