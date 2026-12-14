//! Typed lifecycle adapter. The core approval contract and native installer remain authoritative.
use crate::app_restart::{self, OpenBundles};
use artcraft_launcher_core::mac_consent::Question;
use artcraft_launcher_core::{
    CraftApp, Os, PackageKind, Platform,
    ai_install::AiRequest,
    automation::{InventoryEntry, LauncherUpdate, Operation, Request, Snapshot as Inventory},
    curated::{NAPS2, UMI_OCR, verified_linux_appimage},
    platform::{pick_asset_for_update_from, pick_asset_with},
    protocol::{
        Backend, BackendOptions, CANCELLED, Command, Event, INSTALL_CANCELLED, InstallLocations, JobPhase, LatestRelease, PERMISSION_DECLINED,
    },
    release::{Asset, Release},
    status::Installed,
};
use artcraft_launcher_native::{
    NativeBackend,
    ai_automation::{AiAutomationRoots, AiOutcome},
    automation, install,
    mac_consent::CONSENT_REQUIRED,
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const UPDATE_CHECK_INTERVAL: Duration = Duration::from_secs(15 * 60);

pub struct NativeState {
    backend: NativeBackend,
    detected: BTreeMap<String, Option<Installed>>,
    latest: BTreeMap<String, LatestRelease>,
    installable: BTreeMap<String, bool>,
    jobs: BTreeMap<String, JobPhase>,
    results: BTreeMap<String, String>,
    active: BTreeMap<String, String>,
    cancellations: BTreeMap<String, String>,
    pending: Option<Request>,
    pending_from_ui: bool,
    pending_open: OpenBundles,
    deciding: bool,
    pending_ai: Option<AiRequest>,
    deciding_ai: bool,
    reopen_after_update: BTreeSet<String>,
    reopening: BTreeSet<String>,
    open_after_install: BTreeSet<String>,
    /// Kept while an install waits for the person's consent: open (or reopen) it after the yes.
    open_after_consent: BTreeSet<String>,
    next_request: u64,
    last_update_check: Instant,
    initial_detection_complete: bool,
    initial_release_check_complete: bool,
    /// When GitHub's request limit ends, as the last release check reported it: the releases it could not read are asked again then.
    github_limit_until: Option<i64>,
    restarting: bool,
    enabled: bool,
    isolated: bool,
    pub diagnostics: PathBuf,
    pub favorites: crate::favorites::Favorites,
}

#[derive(Serialize)]
pub struct Progress {
    phase: String,
    done: Option<u64>,
    total: Option<u64>,
}

#[derive(Serialize)]
struct ReleaseAsset {
    tag: String,
    version: String,
    published_at: Option<i64>,
    bytes: u64,
}

/// Why an offered app has no «Installa» right now, from what this run has observed: a code the page turns into a sentence.
/// The page never deduces one; an app with no code here shows no reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Blocked {
    /// The latest release could not be read (offline, rate limit, unreadable answer).
    ReleaseUnreadable,
    /// The project has published no release.
    NoRelease,
    /// The latest release has no package this launcher can install for this system.
    NoPackage,
    /// The app goes by an automatic check bound to another release tag than the latest.
    ReleaseNotChecked,
    /// The app goes by an automatic check bound to the latest tag, but the release does not carry the exact file approved
    /// (the name or the published hash differs).
    CheckedFileGone,
    /// The app installs through Flatpak, which cannot do it here now.
    FlatpakUnavailable,
    SnapdMissing,
    SnapdUnavailable,
    SnapConflictingInstall,
    SnapHostRequired,
    /// GitHub's hourly request limit (60 without login) stopped the read of the latest release: it is asked again by itself
    /// when the limit ends.
    GithubLimit,
}

/// The reason for one offered app that is not installable: `latest` is what the release check found (`None` before it
/// answered), `compatible` whether the release has a package for it, `checked_tag` the release tag its automatic check is bound to, if it has one,
/// `flatpak` whether it installs through Flatpak (and whether that can).
fn blocked_by(latest: Option<&LatestRelease>, compatible: bool, checked_tag: Option<&str>, flatpak: Option<bool>, limited: bool) -> Option<Blocked> {
    if let Some(can) = flatpak {
        return (!can).then_some(Blocked::FlatpakUnavailable);
    }
    match latest? {
        LatestRelease::Failed(why) if limited || why.to_lowercase().contains("request limit") => Some(Blocked::GithubLimit),
        LatestRelease::Failed(_) => Some(Blocked::ReleaseUnreadable),
        LatestRelease::None => Some(Blocked::NoRelease),
        LatestRelease::Found(_) if compatible => None,
        LatestRelease::Found(release) => Some(match checked_tag {
            Some(tag) if tag != release.tag => Blocked::ReleaseNotChecked,
            Some(_) => Blocked::CheckedFileGone,
            None => Blocked::NoPackage,
        }),
    }
}

#[derive(Serialize)]
pub struct Snapshot {
    platform: Option<Platform>,
    detected: BTreeMap<String, Option<Installed>>,
    lifecycle_enabled: bool,
    isolated_profile: bool,
    inventory: Inventory,
    release_assets: BTreeMap<String, ReleaseAsset>,
    verified_installs: &'static BTreeSet<String>,
    offered_installs: &'static BTreeSet<String>,
    catalog: &'static artcraft_launcher_core::shift_catalog::CatalogInfo,
    install_checks_pending: BTreeSet<String>,
    /// Why an app has no «Installa» here, as the code the page turns into a sentence (see `catalog_list::reasons`).
    install_reasons: &'static BTreeMap<String, artcraft_launcher_core::auto_check::NotOffered>,
    /// Why an offered app is not installable now (see [`Blocked`]); apps in `install_reasons` or still being checked are not here.
    install_blocked: BTreeMap<String, Blocked>,
    pending: Option<Request>,
    pending_ai: Option<AiRequest>,
    /// An install waiting for the person's yes or no.
    consent: Option<Question>,
    offer_open_after_install: bool,
    open_for_update: Vec<String>,
    quitting_for_update: bool,
    progress: BTreeMap<String, Progress>,
    favorites: std::collections::BTreeSet<String>,
}

/// Completed package cycles, distinct from today's package availability. The list is the one built
/// into the app or a newer signed one chosen at start-up (see `catalog_list`).
fn verified_installs(platform: Option<Platform>) -> &'static BTreeSet<String> {
    crate::catalog_list::verified(platform)
}

/// Offered «Installa» on this system (#208): proven, or passed the automatic check. The button is
/// the same for both and no label tells them apart; `verified_installs` stays proven-only for the
/// status text that says so.
fn offered_installs(platform: Option<Platform>) -> &'static BTreeSet<String> {
    crate::catalog_list::offered(platform)
}

fn compatible_asset<'a>(app: &CraftApp, platform: Platform, release: &'a Release) -> Option<&'a Asset> {
    compatible_asset_with(app, platform, release, &artcraft_launcher_core::auto_check::active())
}

/// [`compatible_asset`] against the automatic checks in `auto`, for a caller (a test) that keeps its own.
fn compatible_asset_with<'a>(
    app: &CraftApp,
    platform: Platform,
    release: &'a Release,
    auto: &artcraft_launcher_core::auto_check::AutoChecked,
) -> Option<&'a Asset> {
    compatible_asset_inner(app, platform, release, false, None, auto)
}

/// Whether the session offers «Installa» for a new copy of `app` now (#208): offered on this
/// system — proven, or named by the automatic checks in `auto` — and a package of `release`
/// the launcher takes for it. The inventory's new-install rule.
fn session_installable(
    proven: &std::collections::BTreeSet<String>,
    app: &CraftApp,
    platform: Platform,
    release: &Release,
    auto: &artcraft_launcher_core::auto_check::AutoChecked,
) -> bool {
    let offered = proven.contains(app.id)
        || artcraft_launcher_core::mac_consent::offered(platform).any(|id| id == app.id)
        || artcraft_launcher_core::auto_check::names(platform)
            .is_some_and(|(system, arch)| artcraft_launcher_core::auto_check::ids(auto, system, arch).contains(app.id));
    offered && compatible_asset_with(app, platform, release, auto).is_some()
}

/// An installed copy of a checked app whose newer version nobody checked (#208) gets no update, and
/// says so with the page's own «no verified package yet» note, never silently.
fn note_unchecked_update(entry: &mut InventoryEntry, unchecked: bool) {
    if !unchecked || !entry.installed {
        return;
    }
    if entry.installed_version.as_ref().zip(entry.latest_version.as_ref()).is_some_and(|(old, new)| old != new) {
        entry.newer_without_package = std::mem::replace(&mut entry.latest_version, entry.installed_version.clone());
    }
}

/// [`compatible_asset`] for a copy that is already installed (#204): the offer gate does not apply.
fn compatible_asset_for_installed<'a>(
    app: &CraftApp,
    platform: Platform,
    release: &'a Release,
    version: Option<&artcraft_launcher_core::version::Version>,
) -> Option<&'a Asset> {
    compatible_asset_inner(app, platform, release, true, version, &artcraft_launcher_core::auto_check::active())
}

fn compatible_asset_inner<'a>(
    app: &CraftApp,
    platform: Platform,
    release: &'a Release,
    installed: bool,
    version: Option<&artcraft_launcher_core::version::Version>,
    auto: &artcraft_launcher_core::auto_check::AutoChecked,
) -> Option<&'a Asset> {
    let allowed: &[PackageKind] = match platform.os {
        Os::Linux if (app.id, app.repo) == (NAPS2.id, NAPS2.repo) => &[PackageKind::Flatpak],
        Os::Linux if (app.id, app.repo) == (UMI_OCR.id, UMI_OCR.repo) => &[PackageKind::TarXz],
        Os::Linux if artcraft_launcher_core::archivi_linux::recipe_of(app.id, app.repo).is_some() => &[PackageKind::TarGzFolder],
        Os::Linux
            if platform.arch == artcraft_launcher_core::Arch::X64
                && artcraft_launcher_core::linux_lot::recipe_of(app.id, app.repo).is_some_and(|recipe| recipe.kind == PackageKind::Deb) =>
        {
            &[PackageKind::Deb]
        }
        // Passed the automatic check (#208): an AppImage needs nothing written for the app.
        Os::Linux if artcraft_launcher_core::auto_check::checked(auto, &app.stems().collect::<Vec<_>>(), platform) => &[PackageKind::AppImage],
        Os::Linux if verified_linux_appimage(app, platform) => &[PackageKind::AppImage],
        // An installed copy follows its author (#495): any format an update follows on Linux; the update itself asks for the recipe.
        Os::Linux if installed => &[PackageKind::AppImage, PackageKind::TarGzFolder, PackageKind::Deb],
        Os::Linux => return None,
        _ => platform.download_kinds(),
    };
    let stems: Vec<_> = app.stems().collect();
    let kinds: Vec<_> = allowed.iter().copied().filter(|kind| app.installs(*kind)).collect();
    if !artcraft_launcher_native::install::recipe_system_supported(app) {
        return None;
    }
    // A copy that is already installed keeps its updates where the app is no longer offered (#204);
    // a new install goes through `pick_asset`, which itself applies the offer rule: proven here, or
    // the exact package that passed the automatic check of this run (#208). Without either, nothing.
    if installed {
        pick_asset_for_update_from(release, &stems, platform, &kinds, version).map(|(asset, _)| asset)
    } else {
        pick_asset_with(release, &stems, platform, &kinds, auto).map(|(asset, _)| asset)
    }
}

impl NativeState {
    pub fn catalog_media(&self) -> artcraft_launcher_native::screenshots::CatalogMedia {
        self.backend.catalog_media()
    }

    pub fn creator_media(&self) -> artcraft_launcher_native::screenshots::CreatorMedia {
        self.backend.creator_media()
    }

    /// Called once by the app's start, never by [`NativeState::new`]: it acts on the Mac's own
    /// mounted volumes, which a test must not touch.
    pub fn close_images_left_open(&self) {
        if self.enabled {
            self.backend.close_images_left_open();
        }
    }

    pub fn lifecycle_enabled(&self) -> bool {
        self.enabled
    }

    pub fn isolated_profile(&self) -> bool {
        self.isolated
    }

    pub fn new(root: PathBuf, enabled: bool, isolated: bool) -> Result<Self, String> {
        let mut backend = if isolated {
            #[cfg(target_os = "linux")]
            let backend = NativeBackend::new_isolated_linux_profile(&root.join("home"), || {})?;
            #[cfg(not(target_os = "linux"))]
            let backend = NativeBackend::new_isolated_macos_profile(|| {})?;
            backend
        } else {
            NativeBackend::new(|| {})
        };
        if isolated && enabled {
            let applications = root.join("home/Applications");
            if let Err(error) = std::fs::create_dir(&applications)
                && error.kind() != std::io::ErrorKind::AlreadyExists
            {
                return Err(error.to_string());
            }
            let metadata = std::fs::symlink_metadata(&applications).map_err(|error| error.to_string())?;
            if !metadata.is_dir() || metadata.file_type().is_symlink() {
                return Err("The isolated Applications directory must be a real directory".into());
            }
            backend.send(Command::Configure(BackendOptions {
                install_locations: InstallLocations { root: Some(root.join("home/Applications").display().to_string()), ..Default::default() },
                simultaneous_downloads: 1,
                ..Default::default()
            }));
        }
        // A question from an earlier run isn't shown out of the blue.
        if enabled {
            backend.forget_consent_questions();
        }
        backend.send(Command::Detect);
        if enabled {
            backend.send(Command::CheckForUpdates { force: false });
        }
        Ok(Self {
            backend,
            detected: BTreeMap::new(),
            latest: BTreeMap::new(),
            installable: BTreeMap::new(),
            jobs: BTreeMap::new(),
            results: BTreeMap::new(),
            active: BTreeMap::new(),
            cancellations: BTreeMap::new(),
            pending: None,
            pending_from_ui: false,
            pending_open: OpenBundles::new(),
            deciding: false,
            pending_ai: None,
            deciding_ai: false,
            reopen_after_update: BTreeSet::new(),
            reopening: BTreeSet::new(),
            open_after_install: BTreeSet::new(),
            open_after_consent: BTreeSet::new(),
            next_request: 0,
            last_update_check: Instant::now(),
            initial_detection_complete: false,
            initial_release_check_complete: false,
            github_limit_until: None,
            restarting: false,
            enabled,
            isolated,
            favorites: crate::favorites::Favorites::load(&root)?,
            diagnostics: root,
        })
    }

    fn poll(&mut self) {
        for event in self.backend.poll() {
            match event {
                Event::Detected { app, installed } => {
                    self.detected.insert(app, installed);
                }
                Event::Latest { app, latest, .. } => {
                    self.latest.insert(app, latest);
                }
                Event::Installable { app, installable } => {
                    self.installable.insert(app, installable);
                }
                // Stable detection publishes its MCP state after the installed-app scan.
                Event::Mcp { .. } => self.initial_detection_complete = true,
                Event::CheckFinished { rate_limited_until, .. } => {
                    self.initial_release_check_complete = true;
                    self.github_limit_until = rate_limited_until;
                }
                Event::Progress { app, phase } => {
                    self.jobs.insert(app, phase);
                }
                Event::JobFinished { app, result } => {
                    if self.reopening.remove(&app) {
                        let message = match result {
                            Ok(_) => "completed: app updated and reopened".into(),
                            Err(error) => format!("updated; could not reopen: {error}"),
                        };
                        self.results.insert(format!("app:{app}"), message);
                        continue;
                    }
                    if result.as_ref().is_err_and(|error| error.ends_with(CONSENT_REQUIRED))
                        && (self.open_after_install.contains(&app) || self.reopen_after_update.contains(&app))
                    {
                        self.open_after_consent.insert(app.clone());
                    }
                    let reopen = self.reopen_after_update.remove(&app) && result.is_ok();
                    let launch = self.open_after_install.remove(&app) && result.is_ok();
                    self.finish_job(&app, result);
                    if reopen || launch {
                        match self.open_installed_bundle(&app) {
                            Ok(()) if reopen => {
                                self.reopening.insert(app);
                            }
                            Err(error) => {
                                let verb = if reopen { "updated; could not reopen" } else { "installed; could not open" };
                                self.results.insert(format!("app:{app}"), format!("{verb}: {error}"));
                            }
                            Ok(()) => {}
                        }
                    }
                }
                Event::Notice { app, result } => {
                    self.reopen_after_update.remove(&app);
                    self.open_after_install.remove(&app);
                    self.finish_job(&app, result);
                }
                Event::Occupied { app, .. } | Event::GoBackFallback { app, .. } => {
                    // This proof never consents to overwriting an unrelated destination or downgrading.
                    self.reopen_after_update.remove(&app);
                    self.open_after_install.remove(&app);
                    self.record_job_end(&app, "rejected: destination or version requires additional consent".into(), false);
                }
                _ => {}
            }
        }
        while self.results.len() > 256 {
            self.results.pop_first();
        }
    }

    fn finish_job(&mut self, app: &str, result: Result<String, String>) {
        let stopped = stopped(&result);
        self.record_job_end(app, job_message(result), stopped);
    }

    fn record_job_end(&mut self, app: &str, message: String, stopped: bool) {
        self.jobs.remove(app);
        if let Some(id) = self.active.remove(app) {
            self.results.insert(format!("{id}:{app}"), message.clone());
        }
        if let Some(id) = self.cancellations.remove(app) {
            let outcome = if stopped { "completed: operation cancelled" } else { "failed: native operation ended without confirming cancellation" };
            self.results.insert(format!("{id}:{app}"), outcome.into());
        }
        self.results.insert(format!("app:{app}"), message.clone());
        println!("NATIVE {app}: {message}");
    }

    fn open_installed_bundle(&mut self, app: &str) -> Result<(), String> {
        let bundle = self.detected.get(app).and_then(Option::as_ref).map(|entry| Path::new(&entry.location));
        if bundle.is_none_or(|path| !path.is_dir() || path.extension().is_none_or(|ext| !ext.eq_ignore_ascii_case("app"))) {
            return Err("No macOS app bundle was detected after installation".into());
        }
        let request = Request { id: "open-after-install".into(), operation: Operation::Open, apps: vec![app.into()] };
        self.validate(&request)?;
        self.backend.send(Command::Launch { app: app.into(), args: vec![] });
        Ok(())
    }

    fn inventory(&self, launcher_update: Option<LauncherUpdate>) -> Inventory {
        let platform = self.backend.platform();
        let verified = offered_installs(platform);
        let mut apps: Vec<_> = artcraft_launcher_core::standard::apps()
            .iter()
            .map(|app| {
                let installed = self.detected.get(app.id).and_then(Option::as_ref);
                let release = match self.latest.get(app.id) {
                    Some(LatestRelease::Found(release)) => Some(release),
                    _ => None,
                };
                let has_asset = platform
                    .zip(release)
                    .and_then(|(platform, release)| {
                        if installed.is_some() {
                            compatible_asset_for_installed(app, platform, release, installed.and_then(|copy| copy.version.as_ref()))
                        } else {
                            compatible_asset(app, platform, release)
                        }
                    })
                    .is_some();
                let naps2_linux = app.id == NAPS2.id && platform.is_some_and(|platform| platform.os == Os::Linux);
                // An installed copy follows its author (#495): whether its newer release has a package is asked below
                // (`has_asset`, then the backend's own plan), not whether the app is on a list.
                let installable = self.enabled
                    && (verified.contains(app.id)
                        || installed.is_some()
                        || (installed.is_none()
                            && platform.zip(release).is_some_and(|(platform, release)| {
                                session_installable(
                                    verified_installs(Some(platform)),
                                    app,
                                    platform,
                                    release,
                                    &artcraft_launcher_core::auto_check::active(),
                                )
                            })))
                    && has_asset
                    && installed.is_none_or(|_| self.installable.get(app.id) == Some(&true))
                    && (!naps2_linux || artcraft_launcher_native::process::is_flatpak_available());
                let update_available = installable
                    && installed.zip(release).is_some_and(|(installed, release)| {
                        !installed.externally_managed
                            && installed
                                .version
                                .as_ref()
                                .zip(release.version.as_ref())
                                .is_some_and(|(old, new)| artcraft_launcher_core::version::is_update(new, old))
                    });
                let mut entry = InventoryEntry {
                    id: app.id.into(),
                    detected: self.detected.contains_key(app.id),
                    installed: installed.is_some(),
                    compatible: has_asset,
                    installable,
                    update_available,
                    can_open: None,
                    can_remove: naps2_linux.then(|| installed.is_some_and(|copy| install::managed_elsewhere(app, copy, true).is_none())),
                    installed_version: installed.and_then(|entry| entry.version.as_ref()).map(artcraft_launcher_core::version::label),
                    latest_version: release.and_then(|entry| entry.version.as_ref()).map(artcraft_launcher_core::version::label),
                    newer_without_package: release.and_then(|entry| entry.newer_without_package.as_deref().map(str::to_string)),
                    update_without_checksum: release.and_then(|entry| entry.update_without_checksum.as_deref().map(str::to_string)),
                    left_alone: None,
                    verified_proof: None,
                    job: self.jobs.get(app.id).map(|phase| format!("{phase:?}")),
                };
                entry.note_left_alone(installed);
                let bound = platform.is_some_and(|platform| {
                    artcraft_launcher_core::auto_check::checked(
                        &artcraft_launcher_core::auto_check::active(),
                        &app.stems().collect::<Vec<_>>(),
                        platform,
                    )
                });
                note_unchecked_update(&mut entry, bound && !has_asset);
                entry
            })
            .collect();
        for id in artcraft_launcher_core::flathub::IDS {
            let Some(state) = self.backend.flatpak_status(id) else { continue };
            insert_repository_entry(
                &mut apps,
                InventoryEntry {
                    id: id.into(),
                    detected: self.detected.contains_key(id),
                    installed: state.installed.is_some(),
                    compatible: true,
                    installable: self.enabled && verified.contains(id) && state.installable,
                    update_available: self.enabled && verified.contains(id) && state.update_available,
                    can_open: Some(state.can_open),
                    can_remove: Some(state.can_remove),
                    installed_version: state.installed_version_label,
                    latest_version: None,
                    newer_without_package: None,
                    update_without_checksum: None,
                    left_alone: None,
                    verified_proof: None,
                    job: self.jobs.get(id).map(|phase| format!("{phase:?}")),
                },
            );
        }
        if platform.is_some_and(artcraft_launcher_core::snap::supported) {
            for (id, _) in artcraft_launcher_core::snap::recipes() {
                if self.backend.flatpak_status(id).is_some() {
                    continue;
                }
                let state = self.backend.snap_status(id);
                let installed = state.as_ref().is_some_and(|state| state.installed.is_some());
                let installable = self.enabled && state.as_ref().is_some_and(|state| state.unavailable.is_none()) && !installed;
                insert_repository_entry(
                    &mut apps,
                    InventoryEntry {
                        id: id.into(),
                        detected: state.is_some(),
                        installed,
                        compatible: true,
                        installable,
                        can_open: Some(installed),
                        can_remove: Some(installed),
                        installed_version: state.and_then(|state| state.version_label),
                        job: self.jobs.get(id).map(|phase| format!("{phase:?}")),
                        ..Default::default()
                    },
                );
            }
        }
        // What the verified cycle proves against the card's version now (#385).
        let proofs = crate::catalog_list::proofs(platform);
        for entry in &mut apps {
            entry.verified_proof = proofs.get(&entry.id).cloned();
        }
        let ai = crate::ai_install::automation_roots(self.isolated, &self.diagnostics).and_then(|roots| roots.status(None, None)).unwrap_or_default();
        Inventory { updated_at: self.backend.now(), apps, results: self.results.clone(), launcher_update, ai }
    }

    fn validate(&self, request: &Request) -> Result<(), String> {
        if !self.enabled {
            return Err("Read-only proof".into());
        }
        validate_ui_request(request, &self.inventory(None))?;
        if request.operation == Operation::Cancel && self.cancellations.contains_key(&request.apps[0]) {
            return Err("Cancellation already requested".into());
        }
        if self.isolated
            && request.operation == Operation::Open
            && request.apps.iter().any(|id| id == "handy")
            && std::path::Path::new("/tmp/com_pais_handy_si.sock").exists()
        {
            return Err("Handy already has a single-instance socket; personal instance will not be contacted".into());
        }
        Ok(())
    }

    pub fn check_updates(&mut self) -> Result<(), String> {
        if !self.enabled {
            return Err("Native lifecycle is disabled in this profile".into());
        }
        self.last_update_check = Instant::now();
        self.backend.send(Command::Detect);
        self.backend.send(Command::CheckForUpdates { force: true });
        Ok(())
    }

    pub fn snapshot(&mut self, launcher_update: Option<LauncherUpdate>) -> Snapshot {
        self.poll();
        if self.enabled && !self.restarting {
            if self.pending.is_none()
                && self.pending_ai.is_none()
                && self.jobs.is_empty()
                && self.last_update_check.elapsed() >= UPDATE_CHECK_INTERVAL
            {
                self.last_update_check = Instant::now();
                self.backend.send(Command::CheckForUpdates { force: false });
            } else if self.github_limit_until.is_some_and(|until| until <= artcraft_launcher_native::now())
                && self.pending.is_none()
                && self.jobs.is_empty()
            {
                // GitHub's limit has ended: the releases it stopped are read again now, not at the next quarter of an hour.
                self.github_limit_until = None;
                self.last_update_check = Instant::now();
                self.backend.send(Command::CheckForUpdates { force: false });
            }
            self.poll_automation_bridge();
        }
        let inventory = self.inventory(launcher_update);
        if self.enabled {
            automation::publish(&inventory);
        }
        let platform = self.backend.platform();
        let verified = offered_installs(platform);
        let reasons = crate::catalog_list::reasons(platform);
        let install_checks_pending = if self.enabled {
            inventory
                .apps
                .iter()
                .filter(|app| verified.contains(&app.id) && !app.installed && !reasons.contains_key(&app.id))
                .filter(|app| {
                    let detecting = !self.initial_detection_complete && !app.detected;
                    let checking_release = !self.initial_release_check_complete
                        && !self.latest.contains_key(&app.id)
                        && self.backend.flatpak_status(&app.id).is_none()
                        && artcraft_launcher_core::snap::recipe(&app.id).is_none();
                    detecting || checking_release
                })
                .map(|app| app.id.clone())
                .collect()
        } else {
            BTreeSet::new()
        };
        let limited = self.github_limit_until.is_some_and(|until| until > artcraft_launcher_native::now());
        let install_blocked: BTreeMap<String, Blocked> = if self.enabled {
            inventory
                .apps
                .iter()
                .filter(|app| verified.contains(&app.id) && !app.installed && !app.installable && app.job.is_none())
                .filter(|app| !reasons.contains_key(&app.id) && !install_checks_pending.contains(&app.id))
                .filter_map(|app| {
                    use artcraft_launcher_native::snap::Unavailable;
                    if let Some(state) = self.backend.snap_status(&app.id) {
                        let why = match state.unavailable? {
                            Unavailable::Missing => Blocked::SnapdMissing,
                            Unavailable::Daemon => Blocked::SnapdUnavailable,
                            Unavailable::ConflictingInstall => Blocked::SnapConflictingInstall,
                            Unavailable::Host => Blocked::SnapHostRequired,
                        };
                        return Some((app.id.clone(), why));
                    }
                    let stems: Vec<&str> = artcraft_launcher_core::standard::apps()
                        .iter()
                        .find(|card| card.id == app.id)
                        .map(|card| card.stems().collect())
                        .unwrap_or_else(|| vec![app.id.as_str()]);
                    let auto = artcraft_launcher_core::auto_check::active();
                    let checked_tag = platform.and_then(|platform| artcraft_launcher_core::auto_check::checked_tag(&auto, &stems, platform));
                    let naps2_without_flatpak = app.id == NAPS2.id
                        && platform.is_some_and(|platform| platform.os == Os::Linux)
                        && !artcraft_launcher_native::process::is_flatpak_available();
                    let flatpak = self.backend.flatpak_status(&app.id).map(|state| state.installable).or(naps2_without_flatpak.then_some(false));
                    blocked_by(self.latest.get(&app.id), app.compatible, checked_tag, flatpak, limited).map(|why| (app.id.clone(), why))
                })
                .collect()
        } else {
            BTreeMap::new()
        };
        let release_assets = artcraft_launcher_core::standard::apps()
            .iter()
            .filter_map(|app| {
                let LatestRelease::Found(release) = self.latest.get(app.id)? else { return None };
                let copy = self.detected.get(app.id).and_then(Option::as_ref);
                let asset = if let Some(copy) = copy {
                    compatible_asset_for_installed(app, platform?, release, copy.version.as_ref())?
                } else {
                    compatible_asset(app, platform?, release)?
                };
                let metadata = ReleaseAsset {
                    tag: release.tag.clone(),
                    version: release.version_label(),
                    published_at: release.published_at,
                    bytes: asset.size,
                };
                Some((app.id.to_string(), metadata))
            })
            .collect();
        Snapshot {
            platform,
            release_assets,
            verified_installs: verified_installs(platform),
            offered_installs: verified,
            catalog: crate::catalog_list::info(),
            install_checks_pending,
            install_reasons: reasons,
            install_blocked,
            detected: self.detected.clone(),
            lifecycle_enabled: self.enabled,
            isolated_profile: self.isolated,
            inventory,
            pending: self.pending.clone(),
            pending_ai: self.pending_ai.clone(),
            consent: self.enabled.then(|| self.backend.consent_questions().into_iter().next()).flatten(),
            offer_open_after_install: self.pending.as_ref().is_some_and(|request| can_open_after_install(request, self.pending_from_ui, platform)),
            open_for_update: self.pending_open.keys().cloned().collect(),
            quitting_for_update: self.deciding && !self.pending_open.is_empty(),
            favorites: self.favorites.ids().clone(),
            progress: self
                .jobs
                .iter()
                .map(|(id, phase)| {
                    let (phase, done, total) = if self.cancellations.contains_key(id) {
                        ("cancelling", None, None)
                    } else {
                        match phase {
                            JobPhase::Downloading { done, total } => ("downloading", Some(*done), Some(*total)),
                            JobPhase::Reconnecting { done, total } => ("reconnecting", Some(*done), Some(*total)),
                            JobPhase::Verifying => ("verifying", None, None),
                            JobPhase::Queued => ("queued", None, None),
                            JobPhase::Waiting => ("waiting", None, None),
                            JobPhase::Installing => ("installing", None, None),
                            JobPhase::Removing => ("removing", None, None),
                        }
                    };
                    (id.clone(), Progress { phase: phase.to_string(), done, total })
                })
                .collect(),
        }
    }

    fn poll_automation_bridge(&mut self) {
        // While a consent question is on screen, no agent request takes its place under the person's click.
        if self.pending.is_some() || self.pending_ai.is_some() || !self.backend.consent_questions().is_empty() {
            return;
        }
        if let Some(request) = automation::take_request() {
            let outcome = if self.results.contains_key(&request.id) {
                Err("request already processed".into())
            } else {
                request.validate().and_then(|()| self.validate(&request))
            };
            let id = request.id.clone();
            if let Err(error) = outcome.and_then(|()| self.set_pending(request, false)) {
                self.results.insert(id, format!("rejected: {error}"));
            }
            return;
        }
        if let Some(ai_request) = automation::take_ai_request() {
            let id = ai_request.id.clone();
            let outcome = if self.results.contains_key(&id) {
                Err("request already processed".into())
            } else {
                crate::ai_install::automation_roots(self.isolated, &self.diagnostics).and_then(|roots| roots.validate_request(&ai_request))
            };
            match outcome {
                Ok(()) => {
                    self.results.insert(id, "awaiting approval".into());
                    self.pending_ai = Some(ai_request);
                }
                Err(error) => {
                    self.results.insert(id, format!("rejected: {error}"));
                }
            }
        }
    }

    /// The person's answer in the window. Agents have no way to give it: the automation bridge
    /// carries only operation requests.
    pub fn decide_consent(&mut self, app: &str, sha256: &str, approve: bool) -> Result<(), String> {
        self.poll();
        if !self.enabled || self.restarting {
            return Err("Read-only proof".into());
        }
        if !self.backend.answer_consent(app, sha256, approve)? {
            return Err("No question about this package is waiting".into());
        }
        let open = self.open_after_consent.remove(app);
        if !approve {
            self.results.insert(format!("app:{app}"), "rejected: you did not agree, so nothing was installed".into());
            return Ok(());
        }
        if open {
            self.open_after_install.insert(app.into());
        }
        self.jobs.insert(app.into(), JobPhase::Queued);
        self.results.remove(&format!("app:{app}"));
        let installed = self.detected.get(app).is_some_and(Option::is_some);
        self.backend.send(Command::InstallExpected { apps: vec![app.into()], installed });
        Ok(())
    }

    pub fn begin_ai_decision(&mut self, id: &str, approve: bool) -> Result<Option<(AiRequest, AiAutomationRoots)>, String> {
        if !self.enabled {
            return Err("Read-only proof".into());
        }
        if self.deciding_ai {
            return Err("The pending AI request is already being processed".into());
        }
        let Some(request) = self.pending_ai.as_ref().filter(|req| req.id == id).cloned() else {
            return Err("Unknown pending AI request".into());
        };
        if !approve {
            self.pending_ai = None;
            self.results.insert(request.id, "rejected".into());
            automation::publish(&self.inventory(None));
            return Ok(None);
        }
        self.deciding_ai = true;
        let roots = match crate::ai_install::automation_roots(self.isolated, &self.diagnostics) {
            Ok(roots) => roots,
            Err(error) => {
                self.deciding_ai = false;
                self.pending_ai = None;
                self.results.insert(request.id, format!("rejected: {error}"));
                automation::publish(&self.inventory(None));
                return Err(error);
            }
        };
        if let Err(error) = roots.validate_request(&request) {
            self.deciding_ai = false;
            self.pending_ai = None;
            self.results.insert(request.id, format!("rejected: {error}"));
            automation::publish(&self.inventory(None));
            return Err(error);
        }
        Ok(Some((request, roots)))
    }

    pub fn finish_ai_decision(&mut self, id: &str, entry: &str, result: Result<AiOutcome, String>) -> Result<(), String> {
        self.pending_ai = None;
        self.deciding_ai = false;
        let out = match result {
            Ok(outcome) => {
                self.results.insert(id.to_owned(), outcome.state.clone());
                self.results.insert(format!("{id}:{entry}"), outcome.state);
                Ok(())
            }
            Err(error) => {
                let msg = format!("failed: {error}");
                self.results.insert(id.to_owned(), msg.clone());
                self.results.insert(format!("{id}:{entry}"), msg);
                Err(error)
            }
        };
        if self.enabled {
            automation::publish(&self.inventory(None));
        }
        out
    }

    pub fn request(&mut self, operation: Operation, apps: Vec<String>) -> Result<Request, String> {
        if self.restarting {
            return Err("Sh*ftAnything is restarting".into());
        }
        self.poll();
        if self.pending.is_some() || self.pending_ai.is_some() {
            return Err("Another request awaits approval".into());
        }
        self.next_request = self.next_request.checked_add(1).ok_or("Request limit reached")?;
        let request = Request { id: format!("ui-{}", self.next_request), operation, apps };
        self.validate(&request)?;
        self.set_pending(request.clone(), true)?;
        Ok(request)
    }

    fn set_pending(&mut self, request: Request, from_ui: bool) -> Result<(), String> {
        let open = if matches!(request.operation, Operation::Update | Operation::UpdateAll) {
            let apps = request.apps.iter().filter_map(|id| {
                let installed = self.detected.get(id)?.as_ref()?;
                Some((id.as_str(), installed.location.as_str()))
            });
            app_restart::detect(apps)?
        } else {
            OpenBundles::new()
        };
        self.results.insert(request.id.clone(), "awaiting approval".into());
        self.pending = Some(request);
        self.pending_open = open;
        self.pending_from_ui = from_ui;
        Ok(())
    }

    pub fn begin_decision(&mut self, id: &str, approve: bool) -> Result<OpenBundles, String> {
        self.poll();
        let request = self.pending.as_ref().filter(|request| request.id == id).ok_or("Unknown pending request")?;
        if self.deciding {
            return Err("The pending request is already being processed".into());
        }
        self.deciding = true;
        if !approve {
            return Ok(OpenBundles::new());
        }
        let current = self.validate(request).and_then(|()| {
            for (id, approved_path) in &self.pending_open {
                let current = self.detected.get(id).and_then(Option::as_ref).and_then(|entry| Path::new(&entry.location).canonicalize().ok());
                if current.as_deref() != Some(Path::new(approved_path)) {
                    return Err("The app location changed. Check for updates again.".into());
                }
            }
            Ok(self.pending_open.clone())
        });
        if let Err(error) = &current {
            self.deciding = false;
            self.pending = None;
            self.pending_open.clear();
            self.pending_from_ui = false;
            self.results.insert(id.into(), format!("rejected: {error}"));
        }
        current
    }

    pub fn begin_restart(&mut self) -> bool {
        self.poll();
        if self.restarting
            || self.pending.is_some()
            || self.pending_ai.is_some()
            || self.deciding_ai
            || !self.jobs.is_empty()
            || !self.active.is_empty()
            || !self.reopening.is_empty()
        {
            return false;
        }
        self.restarting = true;
        true
    }

    /// Reopens the session when an update could not hand over to the new version.
    #[cfg(signed_updates)]
    pub fn cancel_restart(&mut self) {
        self.restarting = false;
    }

    pub fn decide(
        &mut self,
        id: &str,
        approve: bool,
        open_after_install: bool,
        quit_results: BTreeMap<String, Result<(), String>>,
    ) -> Result<(), String> {
        self.poll();
        let mut request = self.pending.as_ref().filter(|request| request.id == id && self.deciding).ok_or("Unknown pending request")?.clone();
        self.pending = None;
        self.deciding = false;
        let open = std::mem::take(&mut self.pending_open);
        let from_ui = std::mem::take(&mut self.pending_from_ui);
        if !approve {
            self.results.insert(request.id, "rejected".into());
            return Ok(());
        }
        if let Err(error) = self.validate(&request) {
            self.results.insert(request.id, format!("rejected: {error}"));
            return Err(error);
        }
        for app in open.keys() {
            let result = quit_results.get(app).ok_or("No quit confirmation received").and_then(|result| result.as_ref().map_err(String::as_str));
            if let Err(error) = result {
                request.apps.retain(|id| id != app);
                let result = format!("failed: {error}");
                self.results.insert(format!("{}:{app}", request.id), result.clone());
                self.results.insert(format!("app:{app}"), result);
            }
        }
        if request.apps.is_empty() {
            self.results.insert(request.id, "failed: no app closed for update".into());
            return Ok(());
        }
        let command = match request.operation {
            Operation::Install | Operation::Update | Operation::UpdateAll => {
                Command::InstallExpected { apps: request.apps.clone(), installed: request.operation != Operation::Install }
            }
            Operation::Remove => Command::Uninstall { app: request.apps[0].clone() },
            Operation::Open => Command::Launch { app: request.apps[0].clone(), args: vec![] },
            Operation::Cancel => Command::Cancel { app: request.apps[0].clone() },
        };
        if open_after_install && can_open_after_install(&request, from_ui, self.backend.platform()) {
            self.open_after_install.insert(request.apps[0].clone());
        }
        self.results.insert(request.id.clone(), "approved; native operation requested (not completed)".into());
        for id in request.apps {
            if request.operation == Operation::Cancel {
                self.open_after_install.remove(&id);
                self.reopen_after_update.remove(&id);
                self.cancellations.insert(id, request.id.clone());
                continue;
            }
            if request.operation != Operation::Open {
                self.jobs.insert(id.clone(), JobPhase::Queued);
            }
            self.results.remove(&format!("app:{id}"));
            if open.contains_key(&id) {
                self.reopen_after_update.insert(id.clone());
            }
            self.active.insert(id, request.id.clone());
        }
        println!("APPROVED {} {:?}", request.id, command);
        self.backend.send(command);
        Ok(())
    }
}

/// One inventory row per app: the verified repository takes precedence on its target platform.
fn insert_repository_entry(apps: &mut Vec<InventoryEntry>, repository: InventoryEntry) {
    if let Some(existing) = apps.iter_mut().find(|app| app.id == repository.id) {
        *existing = repository;
    } else {
        apps.push(repository);
    }
}

fn can_open_after_install(request: &Request, from_ui: bool, platform: Option<Platform>) -> bool {
    from_ui && request.operation == Operation::Install && request.apps.len() == 1 && platform.is_some_and(|target| target.os == Os::MacOs)
}

fn validate_ui_request(request: &Request, inventory: &Inventory) -> Result<(), String> {
    if request.operation != Operation::Install || request.apps.len() <= 1 {
        return request.validate_state(inventory);
    }
    let distinct = request.apps.iter().collect::<std::collections::BTreeSet<_>>();
    if distinct.len() != request.apps.len() || distinct.len() > 32 {
        return Err("Invalid install selection".into());
    }
    for app in &request.apps {
        Request { id: request.id.clone(), operation: Operation::Install, apps: vec![app.clone()] }.validate_state(inventory)?;
    }
    Ok(())
}

/// Whether a job ended without changing anything, so an agent that asked to cancel it hears that
/// the cancellation held. Windows not getting permission ends a job that way too.
fn stopped(result: &Result<String, String>) -> bool {
    result.as_ref().is_err_and(|error| error == CANCELLED || error == PERMISSION_DECLINED)
}

/// What a finished job reports, in the window and to agents. Windows not getting permission (#66)
/// is a cancellation with its reason, so it is neither a success nor a silent "cancelled".
fn job_message(result: Result<String, String>) -> String {
    match result {
        Ok(message) => format!("completed: {message}"),
        Err(error) if error == CANCELLED || error == INSTALL_CANCELLED => CANCELLED.into(),
        Err(error) if error == PERMISSION_DECLINED => format!("{CANCELLED}: {PERMISSION_DECLINED}"),
        Err(error) => format!("failed: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each way an offered app can still lack «Installa» has its own code, and an app whose release has not been read yet has none.
    #[test]
    fn an_offered_app_that_is_not_installable_says_what_was_observed() {
        let found = LatestRelease::Found(Release { tag: "v2".into(), ..Default::default() });
        let failed = LatestRelease::Failed("offline".into());
        assert_eq!(blocked_by(None, false, None, None, false), None, "the release check has not answered");
        assert_eq!(blocked_by(Some(&failed), false, None, None, false), Some(Blocked::ReleaseUnreadable));
        assert_eq!(blocked_by(Some(&LatestRelease::None), false, None, None, false), Some(Blocked::NoRelease));
        assert_eq!(blocked_by(Some(&found), false, None, None, false), Some(Blocked::NoPackage));
        assert_eq!(blocked_by(Some(&found), true, Some("v1"), None, false), None, "a package it takes: nothing in the way");
        assert_eq!(blocked_by(None, true, None, Some(false), false), Some(Blocked::FlatpakUnavailable));
        assert_eq!(blocked_by(Some(&found), true, None, Some(true), false), None);
    }

    /// GitHub's request limit has its own code, from the answer's words or from the limit the last check reported, so the page can say
    /// «try again later» instead of «cannot be read».
    #[test]
    fn a_release_read_stopped_by_githubs_limit_says_so() {
        let limited = LatestRelease::Failed("GitHub's request limit was reached".into());
        let offline = LatestRelease::Failed("offline".into());
        assert_eq!(blocked_by(Some(&limited), false, None, None, false), Some(Blocked::GithubLimit));
        assert_eq!(blocked_by(Some(&offline), false, None, None, true), Some(Blocked::GithubLimit), "the last check said GitHub is limiting");
        assert_eq!(blocked_by(Some(&offline), false, None, None, false), Some(Blocked::ReleaseUnreadable));
    }

    /// «Not checked yet» is said only when the latest tag is another than the checked one; with the same tag and no
    /// accepted file the check's own file is what went missing.
    #[test]
    fn a_checked_app_is_called_unchecked_only_when_the_tag_differs() {
        let found = LatestRelease::Found(Release { tag: "v2".into(), ..Default::default() });
        assert_eq!(blocked_by(Some(&found), false, Some("v1"), None, false), Some(Blocked::ReleaseNotChecked), "the check is bound to an older tag");
        assert_eq!(
            blocked_by(Some(&found), false, Some("v2"), None, false),
            Some(Blocked::CheckedFileGone),
            "the same tag, but not the approved file"
        );
        assert_eq!(
            blocked_by(Some(&found), false, None, None, false),
            Some(Blocked::NoPackage),
            "no check: only the launcher's own rules are in the way"
        );
    }
    use artcraft_launcher_core::Arch;

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[test]
    fn restart_waits_for_catalog_operations_and_reserves_the_idle_session() -> Result<(), Box<dyn std::error::Error>> {
        const PROFILE: &str = "SHIFT_TEST_RESTART_PROFILE";
        let Some(root) = std::env::var_os(PROFILE) else {
            // Exercise the real isolated backend without changing the test runner's environment.
            let profile = tempfile::tempdir()?;
            let root = profile.path().canonicalize()?;
            let home = root.join("home");
            std::fs::create_dir(&home)?;
            let mut child = std::process::Command::new(std::env::current_exe()?);
            child.args(["--exact", "session::tests::restart_waits_for_catalog_operations_and_reserves_the_idle_session"]);
            child.env(PROFILE, &root).env("HOME", &home).env("CFFIXED_USER_HOME", &home);
            for (key, directory) in
                [("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "data"), ("XDG_CACHE_HOME", "cache"), ("XDG_STATE_HOME", "state")]
            {
                std::fs::create_dir(home.join(directory))?;
                child.env(key, home.join(directory));
            }
            let output = child.output()?;
            assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            return Ok(());
        };
        let mut state = NativeState::new(root.into(), false, true)?;
        let app = "handy".to_owned();
        let id = "ui-1".to_owned();
        state.pending = Some(Request { id: id.clone(), operation: Operation::Update, apps: vec![app.clone()] });
        state.pending_open.insert(app.clone(), "/temporary/Fixture.app".into());
        assert!(!state.begin_restart(), "must wait for the consent dialog");
        assert!(state.begin_decision(&id, false)?.is_empty(), "rejection must never request a quit");
        assert!(state.begin_decision(&id, false).is_err(), "a second decision must not override the first");
        state.decide(&id, false, false, BTreeMap::new())?;
        assert!(state.pending.is_none() && state.pending_open.is_empty());
        assert_eq!(state.results.get(&id).map(String::as_str), Some("rejected"));
        for phase in
            [JobPhase::Queued, JobPhase::Downloading { done: 1, total: 2 }, JobPhase::Reconnecting { done: 1, total: 2 }, JobPhase::Installing]
        {
            state.jobs.insert(app.clone(), phase);
            assert!(!state.begin_restart(), "must wait during {phase:?}");
        }
        state.jobs.clear();
        state.active.insert(app.clone(), id);
        assert!(!state.begin_restart(), "must wait for an active native operation without progress");
        state.finish_job(&app, Err(CANCELLED.into()));
        state.reopening.insert(app.clone());
        assert!(!state.begin_restart(), "must wait for a relaunch to finish");
        state.reopening.remove(&app);
        assert!(state.begin_restart(), "cancelled jobs must release the restart");
        assert!(!state.begin_restart(), "the same restart cannot be reserved twice");
        assert_eq!(state.request(Operation::Install, vec![app]).unwrap_err(), "Sh*ftAnything is restarting");
        Ok(())
    }

    #[test]
    fn a_declined_windows_permission_reaches_agents_as_a_cancellation_with_its_reason() {
        let declined = job_message(Err(PERMISSION_DECLINED.into()));
        assert!(declined.starts_with(CANCELLED) && declined.contains(PERMISSION_DECLINED), "{declined}");
        assert!(!declined.starts_with("completed") && !declined.starts_with("failed"), "{declined}");
        // The person's own cancel and a dismissed password prompt elsewhere stay plain cancels.
        assert_eq!(job_message(Err(CANCELLED.into())), CANCELLED);
        assert_eq!(job_message(Err(INSTALL_CANCELLED.into())), CANCELLED);
        // An agent that asked to cancel while Windows was asking hears that nothing changed.
        assert!(stopped(&Err(PERMISSION_DECLINED.into())) && stopped(&Err(CANCELLED.into())));
        assert!(!stopped(&Err("failed".into())) && !stopped(&Ok("done".into())));
    }

    #[test]
    fn installation_evidence_is_scoped_to_catalog_app_and_target() {
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let windows = Platform { os: Os::Windows, arch: Arch::X64 };
        assert!(verified_installs(Some(mac)).contains("naps2"));
        assert!(verified_installs(Some(linux)).contains("naps2"));
        assert!(!verified_installs(Some(Platform { arch: Arch::Arm64, ..linux })).contains("naps2"));
        assert!(verified_installs(Some(linux)).contains("photocraft"));
        assert!(!verified_installs(Some(Platform { arch: Arch::Arm64, ..linux })).contains("photocraft"));
        assert!(verified_installs(Some(windows)).contains("photocraft"));
        // The reviewed ZIP fixtures are the exact Windows releases exercised by the package cycles.
        let windows_zips = [
            ("kopia", "v0.23.1", "KopiaUI-0.23.1-win.zip", 156_437_031, "66e1075a036e1b2446269c2a0d4d852e791a6ca0753d348cb85889f07ee04602"),
            ("cutter", "v2.5.0", "Cutter-v2.5.0-Windows-x86_64.zip", 140_530_846, "a04154a03a392dbf5886a629938582f7d23a93636fa0611c3e1c34905b197e69"),
            (
                "godot-engine",
                "4.7.2-stable",
                "Godot_v4.7.2-stable_win64.exe.zip",
                86_013_866,
                "731980f9608d61333e5baf54a2ef17210acc7a538446c0cb9969f002aca1e953",
            ),
            (
                "material-maker",
                "1.8",
                "material_maker_1_8_windows.zip",
                109_622_143,
                "4dc604a09b8f2143f429aaba42e0829a83137c4e8b0d91b79d610c542c5ee9ff",
            ),
            ("logseq-db", "2.0.4", "Logseq-win-x64-2.0.4.zip", 201_414_794, "13fc81b1f1f298a9135d67c19ca30431b88e26b88ca8becadb1bceaafcbe39d2"),
            (
                "appflowy",
                "0.15.2",
                "AppFlowy-0.15.2-windows-x86_64.zip",
                138_611_932,
                "451db0f05d635972f0fef78bf44e83c69104a9da177ad38401eeb4ec9ae19309",
            ),
            ("furnace", "v0.6.8.3", "furnace-0.6.8.3-win64.zip", 36_138_576, "040c30cb522c9446d76bf2f17995c8ad3f21b34e4984b4cca6db8e2a9bf0fd87"),
            ("kando", "v3.0.1", "Kando-win32-x64-3.0.1.zip", 188_045_333, "395b46c1a06453df754041197e8fd03a8fe926d9fcfad85dcaf0b738571bea23"),
            (
                "localsend",
                "v1.19.0",
                "LocalSend-1.19.0-windows-x86-64.zip",
                26_092_132,
                "1b131a225e30bb46c7b4ffee23577716b2d0605108aded27899375033ff69abc",
            ),
            ("freac", "v1.1.7", "freac-1.1.7-windows-x64.zip", 22_135_545, "ef45665aae6c1c0eb4c0ecd8ecc6bed24f02f3cddf6cfd72d8e5c9bc858bf110"),
            (
                "moonlight",
                "v6.2.0",
                "MoonlightPortable-x64-6.2.0.zip",
                37_242_232,
                "6f91d268b41ed5ca8066d9d7578dc403b8db190991ff48f00b1700465f8f7ebf",
            ),
            (
                "caesium",
                "v2.8.5",
                "caesium-image-compressor-2.8.5-win-portable.zip",
                30_106_368,
                "44417dfe07725e84ad8b173185d56e66def50a653e6c05216c47f7b6f6493839",
            ),
            ("pencil2d", "v0.7.2", "pencil2d-win64-v0.7.2.zip", 72_220_430, "c8d3044a0ab42b39cb2ac29c84d7d83a511dfe71d96d89a45b9c3dd82910be7c"),
            ("shotcut", "v26.11.15", "shotcut-win64-26.11.15.zip", 196_097_953, "d704c12a8ce6d1fbe1a13155578ee5cf36b749a26503500cce38d8e68f900b0d"),
            ("pixelorama", "v1.2.4", "Pixelorama-Windows-64bit.zip", 41_983_957, "8ce63c264338b88fd36527f8edb3b7f6bba614d92451efc406ef7ce45b41da85"),
            ("peazip", "11.5.0", "peazip_portable-11.5.0.WIN64.zip", 16_808_637, "b9e438e3c1b252a57407fce4abc08d3b398b25c4ad8825fd09867ba9967d5c20"),
        ];
        // Windows evidence names only apps with a reviewed x64 MSI or the proven portable ZIP.
        for id in verified_installs(Some(windows)) {
            if artcraft_launcher_core::release::reviewed_windows_msi_repo(id).is_some()
                || artcraft_launcher_core::windows_setups::recipe_of(id).is_some()
            {
                continue;
            }
            let (_, tag, name, size, digest) =
                windows_zips.iter().find(|(zip_id, ..)| id == zip_id).unwrap_or_else(|| panic!("{id} has no reviewed Windows package"));
            let app = CraftApp::by_id(id).expect("ZIP app in the catalog");
            let url = format!("https://github.com/{}/releases/download/{tag}/{name}", app.release_repository());
            let json = serde_json::json!({"tag_name": tag, "assets": [{"name": name, "size": size, "digest": format!("sha256:{digest}"), "browser_download_url": url}]});
            let release =
                artcraft_launcher_core::release::parse_github_release(&json.to_string(), app.release_repository()).expect("reviewed release");
            assert_eq!(compatible_asset(app, windows, &release).map(|asset| asset.name.as_str()), Some(*name), "{id} ZIP is not selectable");
            assert!(compatible_asset(app, Platform { arch: Arch::Arm64, ..windows }, &release).is_none(), "{id} ZIP offered on ARM64");
        }
        for (id, ..) in windows_zips {
            assert!(verified_installs(Some(windows)).contains(id), "{id} has a Windows ZIP recipe but no verified Windows cycle");
        }
        // A setup program (Inno or NSIS) is selectable only at the exact bytes of each receipt, and only on Windows x64.
        for setup in artcraft_launcher_core::windows_setups::APPS {
            assert!(verified_installs(Some(windows)).contains(setup.id), "{} has a Windows setup recipe but no verified Windows cycle", setup.id);
            let app = CraftApp::by_id(setup.id).expect("setup app in the catalog");
            for receipt in artcraft_launcher_core::windows_setups::RECEIPTS.iter().filter(|receipt| receipt.repo == setup.repo) {
                let url = format!("https://github.com/{}/releases/download/{}/{}", app.release_repository(), receipt.tag, receipt.name);
                let json = serde_json::json!({"tag_name": receipt.tag, "assets": [{"name": receipt.name, "size": receipt.size, "digest": format!("sha256:{}", receipt.sha256), "browser_download_url": url}]});
                let release =
                    artcraft_launcher_core::release::parse_github_release(&json.to_string(), app.release_repository()).expect("reviewed release");
                assert_eq!(
                    compatible_asset(app, windows, &release).map(|asset| asset.name.as_str()),
                    Some(receipt.name),
                    "{} setup is not selectable",
                    setup.id
                );
                assert!(compatible_asset(app, Platform { arch: Arch::Arm64, ..windows }, &release).is_none(), "{} setup offered on ARM64", setup.id);
            }
        }
        // And the other way round: the launcher installs a reviewed Windows MSI only for an app whose
        // whole Windows cycle passed and is in the evidence.
        for app in artcraft_launcher_core::hosted_catalog::apps() {
            if artcraft_launcher_core::release::windows_msi_recipe(app.id).is_some() {
                assert!(verified_installs(Some(windows)).contains(app.id), "{} has a Windows MSI recipe but no verified Windows cycle", app.id);
            }
        }
        assert!(verified_installs(Some(Platform { arch: Arch::Arm64, ..windows })).is_empty());
        let catalog = artcraft_launcher_core::curated::apps();
        for id in verified_installs(Some(mac)).iter().chain(verified_installs(Some(linux))).chain(verified_installs(Some(windows))) {
            assert!(catalog.iter().any(|app| &app.id == id), "verification refers to unknown app {id}");
        }
    }

    /// The Debian packages of the AX42 lot are offered on Linux x64 only, and only the file with a receipt.
    #[test]
    fn the_window_offers_a_lot_debian_package_on_linux_x64_only() {
        use artcraft_launcher_core::linux_lot::RECIPES;
        use artcraft_launcher_core::release::parse_github_release;

        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let recipe = RECIPES.iter().find(|recipe| recipe.kind == PackageKind::Deb).unwrap();
        let app = CraftApp::by_id(recipe.id).unwrap();
        let receipt = artcraft_launcher_core::linux_lot::receipts_of(recipe.id).next().unwrap();
        let release_of = |name: &str| {
            let url = format!("https://github.com/{}/releases/download/{}/{name}", recipe.repo, receipt.tag);
            let json = serde_json::json!({"tag_name": receipt.tag, "assets": [{"name": name, "size": receipt.size, "browser_download_url": url}]});
            parse_github_release(&json.to_string(), recipe.repo).unwrap()
        };
        assert_eq!(compatible_asset(app, linux, &release_of(&receipt.name)).map(|asset| asset.name.as_str()), Some(receipt.name.as_str()));
        // Not on another processor or system, and not a file without a receipt.
        for platform in [Platform { arch: Arch::Arm64, ..linux }, Platform { os: Os::Windows, arch: Arch::X64 }] {
            assert!(compatible_asset(app, platform, &release_of(&receipt.name)).is_none(), "{platform:?}");
        }
        assert!(compatible_asset(app, linux, &release_of("other_amd64.deb")).is_none());
    }

    #[test]
    fn the_window_offers_umi_ocrs_reviewed_archive_on_linux_x64_only() {
        let receipt = &artcraft_launcher_core::pending::UMI_OCR_ARCHIVES[1];
        let url = format!("https://github.com/{}/releases/download/{}/{}", UMI_OCR.repo, receipt.tag, receipt.name);
        let json =
            serde_json::json!({"tag_name": receipt.tag, "assets": [{"name": receipt.name, "size": receipt.size, "browser_download_url": url}]});
        let release = artcraft_launcher_core::release::parse_github_release(&json.to_string(), UMI_OCR.repo).unwrap();
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        assert_eq!(compatible_asset(&UMI_OCR, linux, &release).map(|asset| asset.name.as_str()), Some(receipt.name));
        for platform in
            [Platform { arch: Arch::Arm64, ..linux }, Platform { os: Os::MacOs, arch: Arch::Arm64 }, Platform { os: Os::Windows, arch: Arch::X64 }]
        {
            assert!(compatible_asset(&UMI_OCR, platform, &release).is_none(), "{platform:?}");
        }
    }

    #[test]
    fn only_a_single_macos_install_from_the_window_can_request_a_first_open() {
        let mut request = Request { id: "ui-1".into(), operation: Operation::Install, apps: vec!["kopia".into()] };
        let mac = Some(Platform { os: Os::MacOs, arch: Arch::Arm64 });
        let linux = Some(Platform { os: Os::Linux, arch: Arch::X64 });
        assert!(can_open_after_install(&request, true, mac));
        assert!(!can_open_after_install(&request, false, mac));
        assert!(!can_open_after_install(&request, true, linux));
        assert!(!can_open_after_install(&request, true, None));

        request.apps.push("handy".into());
        assert!(!can_open_after_install(&request, true, mac));
        request.apps.pop();
        request.operation = Operation::Update;
        assert!(!can_open_after_install(&request, true, mac));
    }

    #[test]
    fn repository_entry_replaces_the_asset_row_for_the_same_app() {
        let mut inventory = Inventory::default();
        let asset = InventoryEntry {
            id: "obs".into(),
            detected: true,
            installed: false,
            compatible: false,
            installable: false,
            update_available: false,
            can_open: None,
            can_remove: None,
            installed_version: None,
            latest_version: Some("33.0.3".into()),
            newer_without_package: None,
            update_without_checksum: None,
            left_alone: None,
            verified_proof: None,
            job: None,
        };
        inventory.apps.push(asset);
        insert_repository_entry(
            &mut inventory.apps,
            InventoryEntry {
                id: "obs".into(),
                detected: true,
                installed: true,
                compatible: true,
                installable: true,
                update_available: true,
                can_open: Some(true),
                can_remove: Some(true),
                installed_version: Some("33.0.2".into()),
                latest_version: None,
                newer_without_package: None,
                update_without_checksum: None,
                left_alone: None,
                verified_proof: None,
                job: None,
            },
        );
        assert_eq!(inventory.apps.len(), 1);
        let request = Request { id: "update-obs".into(), operation: Operation::Update, apps: vec!["obs".into()] };
        assert!(validate_ui_request(&request, &inventory).is_ok());
    }

    /// #208 end to end in the session: Dust3D, a real app the session takes on
    /// Linux x64 (its reviewed release, as in the test below), taken out of the
    /// proven set — today's catalog has every session-reachable Linux app
    /// already proven, so the unproven state is built by removing it. Without
    /// an automatic-check entry it is not installable; with the entry naming
    /// that exact package (tag, file, hash) it is. The entry travels the real
    /// path: `reset_for_test` -> `active` -> `session_installable`, the
    /// inventory's new-install rule.
    #[test]
    fn an_installed_copy_says_when_a_newer_version_was_not_checked() {
        let mut entry = InventoryEntry {
            id: "example".into(),
            detected: true,
            installed: true,
            compatible: false,
            installable: false,
            update_available: false,
            can_open: None,
            can_remove: None,
            installed_version: Some("1.0".into()),
            latest_version: Some("2.0".into()),
            newer_without_package: None,
            update_without_checksum: None,
            left_alone: None,
            verified_proof: None,
            job: None,
        };
        note_unchecked_update(&mut entry, false);
        assert_eq!(entry.newer_without_package, None);
        note_unchecked_update(&mut entry, true);
        assert_eq!((entry.newer_without_package.as_deref(), entry.latest_version.as_deref()), (Some("2.0"), Some("1.0")));
    }

    #[test]
    fn an_automatic_check_makes_an_unproven_app_installable_in_the_session() {
        use artcraft_launcher_core::auto_check::{AutoCheck, AutoChecked, Source};

        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let app = CraftApp::by_id("dust3d").unwrap();
        let release = artcraft_launcher_core::release::release_from_sums(app.repo, "1.1.6", &[]);
        let asset = release.assets.iter().find(|asset| asset.name.ends_with(".AppImage")).expect("the reviewed AppImage");
        let entry = AutoCheck {
            date: "2026-12-01".into(),
            tag: release.tag.clone(),
            asset: asset.name.clone(),
            kind: PackageKind::AppImage,
            sha256: asset.sha256.clone().expect("the reviewed hash"),
            size: 1,
            source: Source::Digest,
            url: None,
            scope: None,
            file_version: None,
            sample: false,
            mac: None,
            rule: None,
            archive: None,
            expired: false,
        };
        let auto: AutoChecked = std::collections::BTreeMap::from([(
            "linux".to_string(),
            std::collections::BTreeMap::from([("x64".to_string(), std::collections::BTreeMap::from([(app.id.to_string(), entry)]))]),
        )]);
        let mut unproven = verified_installs(Some(linux)).clone();
        assert!(unproven.remove(app.id), "the case starts from a proven app, removed here");
        assert!(!session_installable(&unproven, app, linux, &release, &AutoChecked::new()), "unproven and no check: not installable");
        assert!(session_installable(&unproven, app, linux, &release, &auto), "the checked package installs");
        // The inventory's own rule, against the run state the test installs.
        artcraft_launcher_core::auto_check::reset_for_test(auto);
        assert!(session_installable(&unproven, app, linux, &release, &artcraft_launcher_core::auto_check::active()));
        artcraft_launcher_core::auto_check::reset_for_test(AutoChecked::new());
        assert!(!session_installable(&unproven, app, linux, &release, &artcraft_launcher_core::auto_check::active()), "the state is reset after");
        // An installed Craft copy keeps its update where new installs are not offered (#204).
        let photo = CraftApp::by_id("photocraft").unwrap();
        let freebsd = Platform { os: Os::FreeBsd, arch: Arch::X64 };
        let tarball = Release {
            version: artcraft_launcher_core::version::parse("0.23.1"),
            tag: "v0.23.1".to_string(),
            assets: vec![Asset { name: "photocraft-0.23.1-freebsd-x86_64.tar.gz".into(), size: 1, url: "https://x/photo".into(), sha256: None }],
            ..Release::default()
        };
        assert!(compatible_asset(photo, freebsd, &tarball).is_none(), "no new install on FreeBSD");
        assert!(compatible_asset_for_installed(photo, freebsd, &tarball, None).is_some(), "an installed copy still updates");
    }

    #[test]
    fn linux_install_action_requires_an_appimage_for_the_tested_platform_and_recipe() {
        let platform = Platform { os: Os::Linux, arch: Arch::X64 };
        let photo = CraftApp::by_id("photocraft").unwrap();
        let designcraft = CraftApp::by_id("designcraft").unwrap();
        let untested = CraftApp::by_id("kopia").unwrap();
        let image = |name: &str| Release { assets: vec![Asset { name: name.into(), ..Default::default() }], ..Default::default() };
        // PhotoCraft's and DesignCraft's Linux AppImages go by receipts since #123: the reviewed releases.
        let reviewed = |app: &CraftApp, tag: &str| artcraft_launcher_core::release::release_from_sums(app.repo, tag, &[]);
        assert!(compatible_asset(photo, platform, &reviewed(photo, "v0.23.1")).is_some());
        assert!(compatible_asset(photo, platform, &image("photocraft-0.23.1-linux-x86_64.AppImage")).is_none(), "no receipt, no AppImage");
        assert!(compatible_asset(photo, platform, &image("photocraft-0.23.1-linux-aarch64.AppImage")).is_none());
        assert!(compatible_asset(photo, platform, &image("photocraft-0.23.1-linux-x86_64.deb")).is_none());
        assert!(compatible_asset(photo, Platform { arch: Arch::Arm64, ..platform }, &image("photocraft-0.23.1-linux-aarch64.AppImage")).is_none());
        assert!(compatible_asset(designcraft, platform, &reviewed(designcraft, "v0.21.1")).is_some());
        assert!(compatible_asset(untested, platform, &image("kopia-0.23.1-linux-x86_64.AppImage")).is_none());
        for (id, tag) in [("dust3d", "1.1.6"), ("invoke-community", "v1.8.5"), ("openwork-desktop", "v0.18.73"), ("rawtherapee", "5.13")] {
            let app = CraftApp::by_id(id).unwrap();
            assert!(verified_installs(Some(platform)).contains(id));
            let mut release = artcraft_launcher_core::release::release_from_sums(app.repo, tag, &[]);
            assert!(compatible_asset(app, platform, &release).is_some());
            release.assets.iter_mut().find(|asset| asset.name.ends_with(".AppImage")).unwrap().sha256 = None;
            assert!(compatible_asset(app, platform, &release).is_none());
        }
    }

    #[test]
    fn naps2_offers_only_the_reviewed_package_for_its_platform() {
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let mut release = artcraft_launcher_core::release::release_from_sums(NAPS2.repo, "v8.6.1", &[]);
        assert_eq!(compatible_asset(&NAPS2, linux, &release).unwrap().name, "naps2-8.6.1-linux-x64.flatpak");
        assert_eq!(compatible_asset(&NAPS2, mac, &release).unwrap().name, "naps2-8.6.1-mac-arm64.pkg");
        assert!(compatible_asset(&NAPS2, Platform { arch: Arch::Arm64, ..linux }, &release).is_none());
        release.assets.iter_mut().find(|asset| asset.name.ends_with(".flatpak")).unwrap().sha256 = None;
        assert!(compatible_asset(&NAPS2, linux, &release).is_none());
    }

    /// #204: an official Craft app installed on Mac Intel keeps its update there (the cycled
    /// universal image), while a fresh install is not offered.
    #[test]
    fn an_installed_official_app_keeps_its_update_on_mac_intel() {
        let intel = Platform { os: Os::MacOs, arch: Arch::X64 };
        let photo = CraftApp::by_id("photocraft").unwrap();
        let release = artcraft_launcher_core::release::release_from_sums(photo.repo, "v0.23.1", &[]);
        assert!(compatible_asset(photo, intel, &release).is_none(), "no new install on Mac Intel");
        assert!(compatible_asset_for_installed(photo, intel, &release, None).is_some(), "an installed copy still updates");
    }

    #[test]
    fn ruffle_install_offer_exposes_only_the_reviewed_apple_silicon_archive() {
        let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
        let intel = Platform { arch: Arch::X64, ..mac };
        let app = CraftApp::by_id("ruffle").unwrap();
        let release = artcraft_launcher_core::release::release_from_sums(app.repo, "v0.8.0", &[]);
        let offer = compatible_asset(app, mac, &release).unwrap();
        assert_eq!(offer.name, "ruffle-0.8.0-macos-universal.tar.gz");
        assert_eq!(offer.size, 33_797_959);
        assert!(verified_installs(Some(mac)).contains(app.id));
        assert!(!verified_installs(Some(intel)).contains(app.id));
        assert!(compatible_asset(app, intel, &release).is_none());
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[test]
    fn native_state_takes_ai_requests_publishes_live_ai_inventory_and_requires_confirmation() -> Result<(), Box<dyn std::error::Error>> {
        const PROFILE: &str = "SHIFT_TEST_AI_BRIDGE_PROFILE";
        let Some(root) = std::env::var_os(PROFILE) else {
            let profile = tempfile::tempdir()?;
            let root = profile.path().canonicalize()?;
            let home = root.join("home");
            std::fs::create_dir(&home)?;
            let mut child = std::process::Command::new(std::env::current_exe()?);
            child.args(["--exact", "session::tests::native_state_takes_ai_requests_publishes_live_ai_inventory_and_requires_confirmation"]);
            child.env(PROFILE, &root).env("HOME", &home).env("CFFIXED_USER_HOME", &home);
            for (key, directory) in
                [("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "data"), ("XDG_CACHE_HOME", "cache"), ("XDG_STATE_HOME", "state")]
            {
                std::fs::create_dir(home.join(directory))?;
                child.env(key, home.join(directory));
            }
            let output = child.output()?;
            assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            return Ok(());
        };
        use artcraft_launcher_core::ai_install::{AiTool, InstallScope};
        let root = PathBuf::from(root);
        let mut state = NativeState::new(root.clone(), true, true)?;
        let initial = state.snapshot(None);
        assert!(!initial.inventory.ai.is_empty(), "snapshot must publish real AI inventory entries");
        let bridge = automation::directory()?;
        let claude_path = root.join("home/.claude.json");

        // 1. Queue ai-request.json -> snapshot takes it into pending_ai without writing any file.
        let req1 = AiRequest {
            id: "tauri-ai-1".into(),
            operation: Operation::Install,
            entry: "ai-modelcontextprotocol--servers".into(),
            scope: InstallScope::Global,
            tools: vec![AiTool::ClaudeCode],
            project: None,
        };
        automation::queue_ai_in(&bridge, &req1).map_err(|e| format!("{e:?}"))?;
        let staged = state.snapshot(None);
        assert_eq!(staged.pending_ai.as_ref(), Some(&req1));
        assert_eq!(staged.inventory.results.get("tauri-ai-1").map(String::as_str), Some("awaiting approval"));
        assert!(!claude_path.exists(), "staging must not write before approval");

        // 2. Rejecting clears pending_ai and writes nothing.
        assert!(state.begin_ai_decision("tauri-ai-1", false)?.is_none());
        assert!(state.pending_ai.is_none());
        assert_eq!(state.results.get("tauri-ai-1").map(String::as_str), Some("rejected"));
        assert!(!claude_path.exists(), "rejection must not write");

        // 3. Approving a second queued request executes via native ai_install and publishes installed status.
        let req2 = AiRequest { id: "tauri-ai-2".into(), ..req1 };
        automation::queue_ai_in(&bridge, &req2).map_err(|e| format!("{e:?}"))?;
        let staged2 = state.snapshot(None);
        assert_eq!(staged2.pending_ai.as_ref(), Some(&req2));
        let (approved_req, roots) = state.begin_ai_decision("tauri-ai-2", true)?.ok_or("expected approved request")?;
        let outcome = roots.execute_confirmed(&approved_req);
        state.finish_ai_decision(&approved_req.id, &approved_req.entry, outcome)?;
        assert!(claude_path.is_file(), "approved install must write .claude.json");

        let published = state.snapshot(None);
        assert!(published.inventory.results.get("tauri-ai-2").is_some_and(|s| s.starts_with("completed:")));
        let entry = published.inventory.ai.iter().find(|e| e.id == "ai-modelcontextprotocol--servers").ok_or("missing entry")?;
        assert_eq!(entry.tools.iter().find(|t| t.tool == AiTool::ClaudeCode).map(|t| t.state.as_str()), Some("installed"));
        Ok(())
    }
}
