//! Installing, updating, removing and starting Craft Apps.
//!
//! Apps go where their platform keeps applications, installed the platform's own way:
//!
//! - macOS: the signed `.app` from the release DMG into `/Applications`.
//! - Windows: the release MSI (Windows Installer), for the current user into
//!   `%LOCALAPPDATA%\Programs\ArtCraft\<App>` by default. An update keeps the installed copy's folder
//!   and scope (per-machine copies stay in `C:\Program Files\ArtCraft\<App>`).
//! - Linux: the distro's own package (`.deb` through apt on the Debian family, `.rpm` through
//!   dnf/zypper/rpm on the Fedora, Red Hat and SUSE families, read from `os-release`) with the
//!   system's polkit password prompt; otherwise a Flatpak, otherwise an AppImage in
//!   `~/Applications` (the AppImage convention), with a menu entry and icon in
//!   `~/.local/share` so it shows up like any other app. A Flatpak or AppImage launcher prefers
//!   its own format.
//! - FreeBSD: the release's `/usr/local` tree, with a polkit prompt (or `~/.local` without one).
//! - Linux, inside the Flatpak launcher with no usable host Flatpak (none installed, or
//!   `flatpak-spawn` not allowed): the release tarball, unpacked into the launcher's own folder
//!   (`<data>/apps/<app>`) and run inside the same sandbox with `HOME` pointed at a `home/`
//!   folder beside it, so the app's settings stay in the sandbox too.
//!
//! Every download is checked against its published SHA-256 before anything is unpacked, a
//! running app is never replaced, and a new copy is fully in place before the old one goes.

use std::path::{Path, PathBuf};

use artcraft_launcher_core::Arch;
use artcraft_launcher_core::protocol::{CANCELLED, INSTALL_CANCELLED, InstallLocations, JobPhase, PERMISSION_DECLINED};
use artcraft_launcher_core::release::{self, Asset, Release};
use artcraft_launcher_core::{CraftApp, InstallSource, Installed, PackageKind, version};

use crate::http::{Http, Stop, Transfer};
use crate::manifest::Record;
use crate::paths::Paths;
use crate::process;

#[cfg(target_os = "macos")]
fn recipe_macos_minimum(app: &CraftApp) -> Option<(u16, u16)> {
    use artcraft_launcher_core::curated as recipe;

    // A bundle whose identity came with the automatic check says its own minimum.
    if let Some(minimum) = artcraft_launcher_core::standard::mac_minimum(app.id) {
        return Some(minimum);
    }
    if app.id == recipe::SIGIL.id {
        return Some((13, 0));
    }
    if matches!(app.id, "photocraft" | "craft-anything") && cfg!(target_arch = "aarch64") {
        return Some((11, 0));
    }
    const MINIMUMS: &[(&[&str], (u16, u16))] = &[
        (
            &[
                recipe::ANYTHING_LLM.id,
                recipe::AIONUI.id,
                recipe::RUFFLE.id,
                recipe::SCUMMVM.id,
                recipe::CLASH_VERGE_REV.id,
                recipe::CRYPTOMATOR.id,
                recipe::DB_BROWSER_SQLITE.id,
                recipe::DESKREEN.id,
                recipe::FLOORP.id,
                recipe::GNUCASH.id,
                recipe::HANDBRAKE.id,
                recipe::INVOKE_COMMUNITY.id,
                recipe::KAP.id,
                recipe::KEYCASTR.id,
                recipe::LAPCE.id,
                recipe::LIBREOFFICE.id,
                recipe::MEETILY.id,
                recipe::MONITORCONTROL.id,
                recipe::MUSESCORE.id,
                recipe::OPENTTD.id,
                recipe::RIZZO_PII.id,
                recipe::SIMPLEX_CHAT.id,
                recipe::SOLVESPACE.id,
                recipe::VIBE.id,
                recipe::WHISPERING.id,
                recipe::ZEN.id,
                recipe::ZOTERO.id,
                recipe::GIMP.id,
                recipe::FIREFOX.id,
            ],
            (11, 0),
        ),
        (
            &[
                recipe::ACTIVITYWATCH.id,
                recipe::ACTUAL_BUDGET.id,
                recipe::APPFLOWY.id,
                recipe::BLOCKBENCH.id,
                recipe::BRUNO.id,
                recipe::DOSBOX_STAGING.id,
                recipe::ENTE_AUTH.id,
                recipe::FREECAD.id,
                recipe::HEADLAMP.id,
                recipe::IINA.id,
                recipe::JOPLIN.id,
                recipe::KANDO.id,
                recipe::KEEPASSXC.id,
                recipe::KOPIA.id,
                recipe::LOSSLESSCUT.id,
                recipe::MAGPIE.id,
                recipe::MIST.id,
                recipe::NAPS2.id,
                recipe::NEOVIDE.id,
                recipe::OPENMAUSBOT.id,
                recipe::OPENWORK_DESKTOP.id,
                recipe::RECORDLY.id,
                recipe::SHOTCUT.id,
                recipe::STATS.id,
                recipe::STELLARIUM.id,
                recipe::TERMIX.id,
                recipe::SWIFTBAR.id,
                recipe::ALT_TAB.id,
                recipe::AMETHYST.id,
                recipe::TRANSMISSION.id,
                recipe::UPSCAYL.id,
                recipe::VSCODIUM.id,
                recipe::ZED.id,
            ],
            (12, 0),
        ),
        (&[recipe::SLOTH.id], (11, 5)),
        (&[recipe::WWDC.id, recipe::LOGSEQ_DB.id], (12, 0)),
        (&[recipe::RUSTDESK.id, recipe::MACSHOT.id], (12, 3)),
        (
            &[
                recipe::ANKI.id,
                recipe::AUDACITY.id,
                recipe::BLENDER.id,
                recipe::ELEMENT.id,
                recipe::CODEEDIT.id,
                recipe::DEEPTUTOR.id,
                recipe::DOCKDOOR.id,
                recipe::DRAWIO.id,
                recipe::GHOST_DOWNLOADER.id,
                recipe::GITHUB_DESKTOP.id,
                recipe::HIDDEN_BAR.id,
                recipe::ITERM2.id,
                recipe::JELLYFIN_DESKTOP.id,
                recipe::LOCALAI.id,
                recipe::LOOP.id,
                recipe::MOONLIGHT.id,
                recipe::OBS_STUDIO.id,
                recipe::OPENCHAMBER.id,
                recipe::OPENCODE.id,
                recipe::OPEN_PENCIL.id,
                recipe::OPEN_WHISPR.id,
                recipe::OPENSCREEN.id,
                recipe::PASEO.id,
                recipe::PICARD.id,
                recipe::RASPBERRY_PI_IMAGER.id,
                recipe::SIYUAN.id,
                recipe::SIGNAL_DESKTOP.id,
                recipe::SUPER_PRODUCTIVITY.id,
                recipe::T3_CODE.id,
                recipe::TRILIUM.id,
                recipe::VOICE_STUDIO.id,
                recipe::ZETTLR.id,
                recipe::ZULIP.id,
                recipe::AIDER_DESK.id,
            ],
            (13, 0),
        ),
        (&[recipe::ORCA.id], (13, 4)),
        (&[recipe::JAN.id], (13, 6)),
        (&[recipe::CALIBRE.id, recipe::MACCY.id, recipe::OLLAMA.id, recipe::RECTANGLE.id, recipe::VIRTUALBUDDY.id, recipe::PIKA_COLOR.id], (14, 0)),
        (&[recipe::SUNSHINE.id], (14, 2)),
        (&[recipe::VORTA.id], (14, 4)),
        (&[recipe::OSAURUS.id], (15, 5)),
        (&[recipe::NETNEWSWIRE.id, recipe::MULLVAD_BROWSER.id, recipe::CAPSO.id], (15, 0)),
        (
            &[recipe::ITSYCAL.id, recipe::KRITA.id, recipe::SYNCTHING_MACOS.id, recipe::VLC.id, recipe::MATERIAL_MAKER.id, recipe::ONIONSHARE.id],
            (11, 0),
        ),
        (&[recipe::MEETINGBAR.id, recipe::KARING.id, recipe::PLAYCOVER.id, recipe::OPENBOARD.id], (12, 0)),
        (&[recipe::COTEDITOR.id, recipe::MARKEDIT.id], (26, 0)),
        (&[recipe::VORSSAINT.id], (14, 0)),
        (&[recipe::OPENCLAW.id], (26, 2)),
    ];
    MINIMUMS.iter().find_map(|(ids, minimum)| ids.contains(&app.id).then_some(*minimum))
}

#[cfg(target_os = "macos")]
fn macos_major_minor(version: &str) -> Option<(u16, u16)> {
    let mut parts = version.trim().split('.');
    Some((parts.next()?.parse().ok()?, parts.next().unwrap_or("0").parse().ok()?))
}

pub(crate) fn current_macos_major_minor() -> Option<(u16, u16)> {
    #[cfg(target_os = "macos")]
    {
        static MACOS_VERSION: std::sync::OnceLock<Option<(u16, u16)>> = std::sync::OnceLock::new();
        *MACOS_VERSION.get_or_init(|| {
            std::process::Command::new("/usr/bin/sw_vers")
                .arg("-productVersion")
                .env_remove("SYSTEM_VERSION_COMPAT")
                .output()
                .ok()
                .filter(|output| output.status.success())
                .and_then(|output| String::from_utf8(output.stdout).ok())
                .and_then(|version| macos_major_minor(&version))
        })
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

/// Some reviewed Apple Silicon packages require a minimum macOS version.
pub fn recipe_system_supported(app: &CraftApp) -> bool {
    #[cfg(target_os = "macos")]
    {
        let packaged = artcraft_launcher_core::mac_consent::recipe_of(app.id, app.repo).and_then(|recipe| recipe.min_macos);
        recipe_macos_minimum(app).or(packaged).is_none_or(|minimum| current_macos_major_minor().is_some_and(|version| version >= minimum))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        true
    }
}

/// What an install needs from the backend.
pub struct Job<'a> {
    pub http: &'a Http,
    pub paths: &'a Paths,
    pub stop: &'a Stop,
    pub phase: &'a mut dyn FnMut(JobPhase),
    pub install_locations: &'a InstallLocations,
    /// Write over whatever [`occupied`] found.
    pub replace: bool,
    /// The exact path [`occupied`] reported when the user agreed to replace it.
    pub approved_path: Option<&'a Path>,
    /// Set only when the person chose this older version by name over a newer installed copy.
    pub downgrade: Option<Downgrade<'a>>,
    /// The batch of installs this one belongs to (an "update all"): where the platform needs a
    /// permission prompt, the whole batch shares one. `None` for a job on its own.
    pub batch: Option<crate::queue::Gather>,
    /// The job's place in the download line, taken when it started (none: it takes one when it
    /// gets to its download).
    pub place: Option<crate::downloads::Place<'static>>,
    /// Set by the install itself, only when a failed Windows Installer downgrade reports that it
    /// put the previous package back: the product code of the registration that package is in now
    /// ([`PutBack`]). The backend records the release for exactly that registration.
    pub put_back: Option<PutBack>,
}

/// A job's place in its batch (see [`Job::batch`]): the installer queue takes it where the batch
/// shares one call ([`crate::queue::Queue::batched_when`]); a job that ends before that — failed,
/// cancelled, or needing no prompt at all — gives the place back on its way out, so the rest of
/// the batch never waits for it. [`install_at`](fn@install_at) takes it for the installer routes;
/// the backend holds it the same way for every earlier way out of a job.
pub(crate) struct BatchPlace(pub(crate) Option<crate::queue::Gather>);

impl BatchPlace {
    pub(crate) fn take(&mut self) -> Option<crate::queue::Gather> {
        self.0.take()
    }
}

impl Drop for BatchPlace {
    fn drop(&mut self) {
        if let Some(gather) = self.0.take() {
            gather.leave();
        }
    }
}

/// How a downgrade the person chose is undone if it fails.
#[derive(Clone, Copy)]
pub enum Downgrade<'a> {
    /// The installed version's own release and package, downloaded and checked before a downgrade
    /// changes anything, so a failed Windows Installer downgrade can put it back.
    Reinstall { previous: &'a Release, asset: &'a Asset },
    /// The installed copy stays until the older one is in place (see [`keeps_old_copy`]). No
    /// older package is needed.
    KeepOldCopy,
}

/// A failed Windows Installer downgrade that put the previous package back: the product code of
/// the registration that package is in now, worked out from the ones Windows Installer listed
/// after it (see `msi_downgrade::put_back_registration`). The same package always installs under
/// the same product code, so once the removal step removed every registration it covers this is the
/// one registration carrying the previous release's numbers, even when the machine listed that code
/// before. A removal that stopped partway records nothing: what it left behind cannot be told apart
/// from the restore. The backend records the release from this report rather than by comparing rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PutBack {
    pub product_code: String,
}

/// A failed install: what to tell the person, and whether a Windows Installer downgrade put the
/// previous package back ([`PutBack`]), reported by the install itself.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, PartialEq, Eq)]
struct Failure {
    error: String,
    put_back: Option<PutBack>,
}

/// Whether `app`, installed with `entry` as its program, is running. For an app folder from a `.tar.gz`
/// a process whose program is inside the folder counts, not only one with the entry in its command
/// line. A process merely working inside the folder (a terminal left open in it) counts too, but only
/// for apps that start through a program from the system (a `java` or `python` the recipe names,
/// which runs with neither its entry nor its program inside the folder): for the other apps it is
/// too wide.
fn is_app_running(app: &CraftApp, entry: &Path) -> bool {
    #[cfg(target_os = "linux")]
    if let Some(folder) = archivi_gz::app_folder(app, entry) {
        let wide = artcraft_launcher_core::archivi_linux::recipe_of(app.id, app.repo).is_some_and(|recipe| !recipe.programs.is_empty());
        return if wide { archivi_gz::folder_in_use(&folder) } else { archivi_gz::exe_in_use(&folder) };
    }
    #[cfg(not(target_os = "linux"))]
    let _ = app;
    process::is_running(entry)
}

/// Stops every program without a window this launcher started from under `apps` (it is closing).
#[cfg(target_os = "linux")]
pub fn stop_services_under(apps: &Path) {
    if let Err(error) = servizio::stop_under(apps) {
        log::error!("a program without a window is still running after the launcher closed: {error}");
    }
}

/// Stops the program without a window that this launcher started from the app's folder (before an update or a
/// removal, which refuse a running app). A copy that somebody else started is left alone and still blocks them.
#[cfg(target_os = "linux")]
fn stop_own_service(app: &CraftApp, entry: &Path) -> Result<(), String> {
    if let Some(folder) = archivi_gz::app_folder(app, entry) {
        servizio::stop_in(&folder).map_err(|error| format!("{} is still running and could not be stopped: {error}", app.name))?;
    }
    Ok(())
}

/// Whether going back over `existing` keeps the old copy until the new one is in place, the same
/// way an update does. A macOS bundle is moved aside and moved back if the swap fails. An
/// AppImage the launcher installed (`previous` records it) is renamed in whole, and the old file
/// is removed only after that. A Flatpak bundle over the launcher's own Flatpak (same bundle
/// origin) deploys the new commit before undeploying the old one, as an update does; a Flatpak
/// from a repository is left to that repository. A tarball is left out: its `bin` and `share`
/// swap one at a time.
pub fn keeps_old_copy(kind: PackageKind, existing: Option<&Installed>, previous: Option<&Record>) -> bool {
    let source = existing.map(|inst| inst.source);
    match kind {
        PackageKind::Dmg | PackageKind::MacZip | PackageKind::MacPkg | PackageKind::MacTarGz | PackageKind::MacTarXz => {
            source == Some(InstallSource::MacApp)
        }
        PackageKind::AppImage | PackageKind::LinuxExecutable => source == Some(InstallSource::Launcher) && previous.is_some_and(|r| r.kind == kind),
        PackageKind::Flatpak => existing.is_some_and(|inst| inst.source == InstallSource::Flatpak && !inst.externally_managed),
        _ => false,
    }
}

/// Whether `downgrade` has a way back for this kind of install.
fn downgrade_is_safe(downgrade: Option<Downgrade<'_>>, kind: PackageKind, existing: Option<&Installed>, previous: Option<&Record>) -> bool {
    match downgrade {
        None => true,
        Some(Downgrade::Reinstall { .. }) => kind == PackageKind::Msi && existing.is_some_and(|inst| inst.source == InstallSource::Msi),
        Some(Downgrade::KeepOldCopy) => keeps_old_copy(kind, existing, previous),
    }
}

/// Downloads and installs `asset` of `release`. Returns a record when the launcher owns the
/// result (portable ZIP, AppImage, macOS bundle, tarball); MSI installs are found in the registry.
/// `previous` is the launcher's record of the copy being replaced, if it installed it.
pub fn install(
    app: &CraftApp,
    release: &Release,
    asset: &Asset,
    kind: PackageKind,
    existing: Option<&Installed>,
    previous: Option<&Record>,
    job: &mut Job<'_>,
) -> Result<Option<Record>, String> {
    install_at(app, release, asset, kind, existing, previous, job, None)
}

type RecordCommit<'a> = Option<&'a mut dyn FnMut(&Record) -> Result<(), String>>;

/// Does the work of [`install`], plus `commit` (the caller's way of saving the new record). The
/// download waits its turn in the line, using the job's place if it has one; a file already
/// downloaded skips the line.
#[allow(clippy::too_many_arguments)]
pub fn install_at(
    app: &CraftApp,
    release: &Release,
    asset: &Asset,
    kind: PackageKind,
    existing: Option<&Installed>,
    previous: Option<&Record>,
    job: &mut Job<'_>,
    commit: RecordCommit<'_>,
) -> Result<Option<Record>, String> {
    install_at_with_profile(InstallRequest { app, release, asset, kind, existing, previous, signature: None }, job, commit, None, None)
}

pub(crate) fn install_nightly_at(
    verified: &crate::nightly::VerifiedRelease,
    existing: Option<&Installed>,
    previous: Option<&Record>,
    job: &mut Job<'_>,
    commit: RecordCommit<'_>,
    lease: &crate::nightly_transaction::Lease,
) -> Result<Option<Record>, String> {
    let profile = verified.adapter();
    let app = CraftApp::by_id(profile.app()).ok_or("The nightly profile has no known app.")?;
    let request = InstallRequest {
        app,
        release: verified.release(),
        asset: verified.asset(),
        kind: profile.kind(),
        existing,
        previous,
        signature: verified.signature(),
    };
    install_at_with_profile(request, job, commit, Some(profile), Some(lease))
}

struct InstallRequest<'a> {
    app: &'a CraftApp,
    release: &'a Release,
    asset: &'a Asset,
    kind: PackageKind,
    existing: Option<&'a Installed>,
    previous: Option<&'a Record>,
    signature: Option<&'a artcraft_launcher_core::nightly::Download>,
}

/// Runs the generic install on the package the automatic check passed ([`crate::windows_generic`]).
#[cfg(windows)]
fn install_standard(
    app: &CraftApp,
    package: Option<&artcraft_launcher_core::windows_generic::Package>,
    file: &Path,
    paths: &Paths,
    previous: Option<&Record>,
    accept: crate::windows_generic::Accept<'_>,
) -> Result<Option<Record>, String> {
    let package = package.ok_or("The checked package is not there any more.")?;
    crate::windows_generic::install(app, package, file, paths, &crate::windows_generic::RealSystem, previous, accept).map(Some)
}

/// A Linux executable or app folder installs only the file its recipe has a receipt for, or, for a copy already
/// installed, the author's newer release that passes the checks now (#495).
#[cfg_attr(not(target_os = "linux"), allow(unused_variables))]
fn check_reviewed_linux_package(
    app: &CraftApp,
    release: &Release,
    asset: &Asset,
    kind: PackageKind,
    installed: Option<&Installed>,
    paths: &Paths,
) -> Result<(), String> {
    let followed = || live_update_bound(app, release, asset, kind, installed);
    if kind == PackageKind::LinuxExecutable {
        let recipe = artcraft_launcher_core::linux_lot::recipe_of(app.id, app.repo);
        if !cfg!(all(target_os = "linux", target_arch = "x86_64"))
            || !recipe
                .is_some_and(|recipe| recipe.kind == kind && (artcraft_launcher_core::linux_lot::asset_matches(recipe, release, asset) || followed()))
        {
            return Err("This executable has not been verified for this system.".into());
        }
    }
    if kind == PackageKind::TarGzFolder {
        // Only the reviewed `.tar.gz` of an app with a recipe gets through (see `artcraft_launcher_core::archivi_linux`).
        let recipe = artcraft_launcher_core::archivi_linux::recipe_of(app.id, app.repo);
        if !cfg!(all(target_os = "linux", target_arch = "x86_64"))
            || !recipe.is_some_and(|recipe| artcraft_launcher_core::archivi_linux::asset_matches(recipe, release, asset) || followed())
        {
            return Err("This archive has not been verified for this system.".into());
        }
        // Before the download: an app that couldn't start here is not worth hundreds of megabytes.
        #[cfg(target_os = "linux")]
        if let Some(recipe) = recipe {
            archivi_gz::check_system(app, recipe, paths)?;
        }
    }
    Ok(())
}

fn install_at_with_profile(
    request: InstallRequest<'_>,
    job: &mut Job<'_>,
    commit: RecordCommit<'_>,
    profile: Option<crate::nightly_profile::Adapter>,
    #[allow(unused_variables)] lease: Option<&crate::nightly_transaction::Lease>,
) -> Result<Option<Record>, String> {
    let InstallRequest { app, release, asset, kind, existing, previous, signature } = request;
    if kind == PackageKind::TarXz {
        // Only the reviewed Umi-OCR archive gets through (see `artcraft_launcher_core::pending`).
        let umi = artcraft_launcher_core::curated::UMI_OCR;
        if !cfg!(all(target_os = "linux", target_arch = "x86_64"))
            || (app.id, app.repo) != (umi.id, umi.repo)
            || !artcraft_launcher_core::pending::umi_ocr_asset(release, asset)
        {
            return Err("This archive has not been verified for this system.".into());
        }
        // Before the download: an app that couldn't start here is not worth 277 MB.
        #[cfg(target_os = "linux")]
        if let Some(layout) = artcraft_launcher_core::pending::archive_layout(app.id) {
            archive_tree::check_system(app, layout, job.paths)?;
        }
    }
    check_reviewed_linux_package(app, release, asset, kind, existing, job.paths)?;
    #[cfg(windows)]
    let standard = crate::windows_generic::standard_package(app, release, asset, kind, existing);
    if kind == PackageKind::Portable7z {
        #[cfg(windows)]
        if !cfg!(target_arch = "x86_64") || standard.is_none() || job.install_locations.folder(app.id).is_some() {
            return Err("This 7z archive must pass the automatic check and use the launcher’s app folder.".into());
        }
        #[cfg(not(windows))]
        return Err("This 7z archive can only be installed on Windows.".into());
    }
    if kind == PackageKind::MacTarGz
        && !mac_tar_gz_admitted(
            app,
            release,
            asset,
            &artcraft_launcher_core::auto_check::active(),
            cfg!(all(target_os = "macos", target_arch = "aarch64")),
        )
    {
        return Err("This macOS app archive has not been verified for this system.".into());
    }
    if kind == PackageKind::MacTarXz {
        let sigil = artcraft_launcher_core::curated::SIGIL;
        if !cfg!(all(target_os = "macos", target_arch = "aarch64"))
            || (app.id, app.repo, app.bundle, app.mac_team) != (sigil.id, sigil.repo, sigil.bundle, sigil.mac_team)
            || !release::sigil_mac_asset(release, asset)
        {
            return Err("This macOS app archive has not been verified for this system.".into());
        }
    }
    if let Some(profile) = profile {
        // A typed caller cannot accidentally inherit stable destinations, package batches or
        // unrecorded-file replacement permission. Refuse before download or filesystem writes.
        if profile.app() != app.id
            || kind != profile.kind()
            || job.replace
            || job.downgrade.is_some()
            || job.batch.is_some()
            || job.install_locations.folder(app.id).is_some()
            || existing.is_some_and(|installed| installed.source != InstallSource::Launcher || previous.is_none())
        {
            return Err("The nightly install has no private portable context. No installed copy or data was changed.".into());
        }
        profile.validate_profile(job.paths)?;
        crate::nightly_profile::validate_download(job.paths, asset)?;
        profile.launch_arguments(job.paths, &[])?;
        if let Some(previous) = previous {
            profile.validate_record(job.paths, previous)?;
        }
    }
    let mut commit = commit;
    // Every early way out below gives the job's place in its batch back (see [`BatchPlace`]).
    #[cfg_attr(not(any(target_os = "linux", windows)), allow(unused_mut, unused_variables))]
    let mut batch = BatchPlace(job.batch.take());
    #[cfg(target_os = "macos")]
    if kind == PackageKind::MacPkg && (job.replace || existing.is_some_and(|copy| !owns_mac_pkg_copy(previous, Path::new(&copy.location)))) {
        return Err(format!("{} was installed outside the launcher. Manage that copy the way it was installed.", app.name));
    }
    #[allow(unused_variables)]
    let destination = destination(app, kind, existing, previous, job.install_locations)?;
    #[cfg(windows)]
    let destination = msi_update_folder(app, kind, existing, destination);
    #[cfg(target_os = "linux")]
    if let Some(inst) = existing {
        stop_own_service(app, Path::new(&inst.location))?;
    }
    if let Some(inst) = existing
        && inst.source.launcher_can_update()
        && is_app_running(app, Path::new(&inst.location))
    {
        return Err(format!("{} is running. Quit it, then try again.", app.name));
    }
    if kind == PackageKind::Flatpak
        && let Some(installed) = existing.filter(|installed| installed.source == InstallSource::Flatpak && installed.externally_managed)
    {
        return Err(managed_elsewhere(app, installed, false).unwrap_or_else(|| "Update this app through its Flatpak repository".into()));
    }
    match profile {
        Some(profile) => {
            profile.admit_new()?.bind_release(release, asset)?;
        }
        None => {
            // An installed copy follows its author's newer release when that package passes the checks now (#495).
            bind_or_follow_author(app, release, asset, kind, existing, job.http)?;
            #[cfg(windows)]
            if release::reviewed_windows_msi_repo(app.id).is_some() {
                if kind != PackageKind::Msi {
                    return Err(format!("Only the verified {} Windows x64 MSI is supported.", app.name));
                }
                if let Some(Downgrade::Reinstall { previous, asset }) = job.downgrade {
                    bind_artifact_version(app, previous, asset)?;
                }
            }
        }
    }
    // A feed can't send an app back to an older build; only a version the person chose by name
    // (a downgrade with a way back if it fails) gets past this.
    if !job.replace
        && job.downgrade.is_none()
        && let Some(inst) = existing
        && let (Some(rel_v), Some(inst_v)) = (release.version.as_ref(), inst.version.as_ref())
        && version::is_newer(inst_v, rel_v)
    {
        return Err(format!("Cannot update {} to {}: installed version {} is newer", app.name, release.version_label(), inst_v));
    }
    if !downgrade_is_safe(job.downgrade, kind, existing, previous) {
        return Err(format!("Going back to an older version of {} isn't available for this kind of install yet.", app.name));
    }
    log::info!("{}: starting {} to {} ({})", app.name, if existing.is_some() { "update" } else { "install" }, release.version_label(), kind.label());
    #[cfg(windows)]
    let msi_scope = if kind == PackageKind::Msi {
        let updated = crate::msi_context::update_scope(
            existing.is_some_and(|inst| inst.source == InstallSource::Msi),
            existing.and_then(|inst| inst.package.as_deref()),
            crate::msi_context::probe,
            |code| crate::detect::windows::record_scope(app, code),
        )?;
        // A fresh install is machine-wide (Program Files); an update keeps the context of the copy it replaces.
        crate::msi_context::install_scope(updated, existing.is_none())
    } else {
        None
    };
    // One turn to download covers everything this install fetches, and ends when the files are here.
    #[cfg_attr(not(windows), allow(unused_variables))]
    let (rollback, file, sha256) = {
        let _turn = download_turn(app, asset, job)?;
        // The package to put back comes first: without it, nothing is removed.
        let rollback = match job.downgrade {
            Some(Downgrade::Reinstall { previous, asset }) => {
                let (file, sha256) = download(app, previous, asset, job)?;
                Some((file, sha256, previous.version_label()))
            }
            Some(Downgrade::KeepOldCopy) | None => None,
        };
        // The checksum is kept for the Windows all-users route, which checks the held package again.
        let (file, sha256) = download(app, release, asset, job)?;
        (rollback, file, sha256)
    };
    // Only this signed-v2 route can supply a Linux signature. No cache/feed/debug mode
    // changes its trust source. The private verified copy, not the mutable download, is unpacked.
    #[cfg(target_os = "linux")]
    let authenticated = if profile.is_some() {
        let signature = signature.ok_or("The signed Nightly archive has no detached signature.")?;
        // A refused archive can never be installed, so it doesn't wait in the downloads for the
        // next try. One that couldn't be checked this time (a failed signature fetch, say) stays.
        Some(crate::nightly_signing::prepare_linux(&file, asset, signature, job.http, job.paths).map_err(|error| {
            if matches!(error, crate::nightly_signing::LinuxPrepareError::Refused(_)) {
                let _ = std::fs::remove_file(&file);
            }
            String::from(error)
        })?)
    } else {
        None
    };
    #[cfg(not(target_os = "linux"))]
    let _ = signature;
    #[cfg(target_os = "linux")]
    let authenticated_file = authenticated.as_ref().map(|archive| archive.file.as_path());
    #[cfg(all(unix, not(target_os = "linux")))]
    let authenticated_file = None;
    log::info!("{}: download ready ({}), running installer...", app.name, file.display());
    // Past this point the install can't be interrupted halfway.
    (job.phase)(JobPhase::Installing);
    #[allow(unused_variables)]
    let version = release.version_label();
    #[cfg(unix)]
    if let Some(profile) = profile {
        return complete_nightly_install(&file, authenticated_file, |file| {
            crate::nightly_unix::install(
                crate::nightly_unix::Package {
                    adapter: profile,
                    file,
                    version: &version,
                    previous,
                    paths: job.paths,
                    archive_sha256: sha256.clone(),
                    lease,
                },
                &mut |record| match commit.as_deref_mut() {
                    Some(commit) => commit(record),
                    None => Ok(()),
                },
            )
        });
    }
    // A package the signed list's automatic check passed, for an app with no reviewed recipe of its own: installed for the
    // person's own account by the generic install, whatever its format.
    let result = match kind {
        #[cfg(windows)]
        PackageKind::Msi | PackageKind::PortableZip | PackageKind::Portable7z | PackageKind::SetupExe if standard.is_some() => {
            let mut accept = |record: &Record, _registered: Option<&str>| commit.as_deref_mut().map_or(Ok(()), |commit| commit(record));
            install_standard(app, standard.as_ref(), &file, job.paths, previous, &mut accept)
        }
        // An app installed with the person's consent has its own checks.
        #[cfg(target_os = "macos")]
        PackageKind::Dmg | PackageKind::MacZip | PackageKind::MacTarGz
            if artcraft_launcher_core::mac_consent::recipe_of(app.id, app.repo).is_some() =>
        {
            macos_consent::recipe_for(app, release, asset)
                .and_then(|recipe| {
                    macos_consent::install(
                        &macos_consent::Package { app, recipe, release, file: &file, sha256: &sha256 },
                        &macos_consent::Place {
                            existing,
                            destination: destination.as_deref(),
                            approved_replace: job.replace.then_some(job.approved_path).flatten(),
                            paths: job.paths,
                            close: macos::close_image,
                        },
                    )
                })
                .map(|path| Some(record(&version, kind, path, Vec::new(), false)))
        }
        // No team to check the signature against: refuse rather than install it unchecked.
        #[cfg(target_os = "macos")]
        PackageKind::Dmg | PackageKind::MacZip | PackageKind::MacPkg if !app.installs(kind) => {
            Err("Sh*ftAnything has no macOS signing team recorded for this app, so it wasn't installed here".into())
        }
        #[cfg(target_os = "macos")]
        PackageKind::Dmg => macos::install_dmg(
            app,
            &file,
            existing,
            destination.as_deref(),
            job.replace.then_some(job.approved_path).flatten(),
            &macos::Expect::release(app, release),
        )
        .map(|path| Some(record(&version, kind, path, Vec::new(), false))),
        #[cfg(target_os = "macos")]
        PackageKind::MacZip => macos::install_zip(
            app,
            &file,
            existing,
            destination.as_deref(),
            job.replace.then_some(job.approved_path).flatten(),
            job.paths,
            &macos::Expect::release(app, release),
        )
        .map(|path| Some(record(&version, kind, path, Vec::new(), false))),
        #[cfg(target_os = "macos")]
        PackageKind::MacPkg => {
            macos::install_pkg(app, &file, existing, previous, destination.as_deref(), job.paths, &macos::Expect::release(app, release))
                .map(|(path, files)| Some(record(&version, kind, path, files, false)))
        }
        #[cfg(target_os = "macos")]
        PackageKind::MacTarGz | PackageKind::MacTarXz => macos::install_tar(
            app,
            &file,
            existing,
            destination.as_deref(),
            job.replace.then_some(job.approved_path).flatten(),
            job.paths,
            &macos::Expect::release(app, release),
        )
        .map(|path| Some(record(&version, kind, path, Vec::new(), false))),
        #[cfg(windows)]
        PackageKind::Msi => {
            // An update lands in the same Windows Installer context as the copy being replaced:
            // per-machine needs elevation, per-user must not duplicate itself per-machine. A
            // fresh install passes no context and takes the package's own default.
            let failure = match &rollback {
                Some((previous, previous_sha256, previous_version)) => windows::downgrade_msi(
                    app,
                    windows::Package { file: &file, sha256: &sha256, version: &version },
                    windows::Package { file: previous, sha256: previous_sha256, version: previous_version },
                    destination.as_deref(),
                    msi_scope,
                    job.stop,
                    &mut *job.phase,
                ),
                None => windows::run_msi(
                    app,
                    windows::Package { file: &file, sha256: &sha256, version: &version },
                    destination.as_deref(),
                    msi_scope,
                    batch.take(),
                    job.stop,
                    &mut *job.phase,
                )
                .map_err(|error| Failure { error, put_back: None }),
            };
            // A failed downgrade that put the previous package back says which registration that
            // install made; nothing else may record it (see `Job::put_back`).
            if let Err(failed) = &failure {
                job.put_back = failed.put_back.clone();
            }
            failure.map(|()| None).map_err(|failure| failure.error)
        }
        #[cfg(windows)]
        PackageKind::PortableZip => {
            let mut accept = |record: &Record| {
                let executable_version = crate::detect::windows::executable_version_for(app.id, &record.path);
                let reviewed_cutter = cutter_receipt_without_version(app, executable_version.as_ref(), release, asset);
                if release.version.is_some() && !portable_version_matches(app.id, executable_version, release.version.as_ref()) && !reviewed_cutter {
                    return Err("The portable executable does not match the selected version. The installation was rolled back.".into());
                }
                if let Some(profile) = profile {
                    profile.validate_record(job.paths, record)?;
                }
                match commit.as_deref_mut() {
                    Some(commit) => commit(record),
                    None => Ok(()),
                }
            };
            match profile {
                Some(profile) => crate::portable::install_signed(
                    crate::portable::Package {
                        app,
                        file: &file,
                        version: &version,
                        previous,
                        paths: job.paths,
                        directory: destination.as_deref(),
                        replace: job.replace,
                    },
                    &|files, entries| profile.validate_layout(files, entries),
                    &mut accept,
                ),
                None => crate::portable::install(app, &file, &version, previous, job.paths, destination.as_deref(), job.replace, &mut accept),
            }
            .map(Some)
        }
        #[cfg(windows)]
        PackageKind::SetupExe => {
            let mut accept = |record: &Record, stage: crate::setup_exe::Stage| {
                if stage == crate::setup_exe::Stage::Leftover {
                    return match commit.as_deref_mut() {
                        Some(commit) => commit(record),
                        None => Ok(()),
                    };
                }
                let found = match artcraft_launcher_core::windows_setups::recipe_of(app.id).map(|setup| setup.version_from) {
                    Some(artcraft_launcher_core::windows_setups::VersionFrom::Registry) => {
                        crate::detect::windows::registered_version(app.id, &crate::setup_exe::folder_of(app, job.paths))
                    }
                    _ => crate::detect::windows::executable_version_for(app.id, &record.path),
                };
                if release.version.is_some() && !portable_version_matches(app.id, found, release.version.as_ref()) {
                    return Err("The installed program does not report the selected version.".into());
                }
                match commit.as_deref_mut() {
                    Some(commit) => commit(record),
                    None => Ok(()),
                }
            };
            crate::setup_exe::install(
                app,
                crate::setup_exe::Package { file: &file, version: &version, previous, elevated: crate::setup_exe::launcher_is_elevated() },
                job.paths,
                &crate::setup_exe::run_program,
                &mut accept,
            )
            .map(Some)
        }
        #[cfg(target_os = "linux")]
        PackageKind::Deb | PackageKind::Rpm | PackageKind::ArchPkg | PackageKind::Flatpak => {
            // Whatever detection said (it may have failed), apt-get never replaces a package the
            // launcher leaves alone (#161): the file's own package name is asked about first.
            let owned = crate::manifest::Manifest::load(&job.paths.manifest()).system_packages.remove(app.id);
            if let Some(refusal) = linux::foreign_deb_refusal(app, kind, &file, owned.as_ref()) {
                // This member never reaches the shared prompt: its place in the batch goes back at once.
                if let Some(gather) = batch.take() {
                    gather.leave();
                }
                return Err(refusal);
            }
            linux::install_package(
                kind,
                &file,
                existing.and_then(|installed| installed.installation.as_deref()),
                batch.take(),
                job.stop,
                &mut *job.phase,
            )
            .map(|_| {
                if kind == PackageKind::Flatpak {
                    linux::configure_bundle_lookaside(app, existing.and_then(|installed| installed.installation.as_deref()));
                    linux::retire_former_flatpak(app, existing);
                }
                None
            })
        }
        #[cfg(target_os = "linux")]
        PackageKind::AppImage => {
            linux::install_appimage(&file, &asset.name, destination.as_deref(), previous, job.replace).map(|(path, replaced)| {
                let files = linux::integrate(app, &path, &replaced, previous);
                Some(record(&version, kind, path, files, false))
            })
        }
        #[cfg(target_os = "linux")]
        PackageKind::LinuxExecutable => {
            linux::install_receipted_binary(&file, &asset.name, destination.as_deref(), previous, job.replace, kind).map(|(path, replaced)| {
                let files = linux::integrate(app, &path, &replaced, previous);
                Some(record(&version, kind, path, files, false))
            })
        }
        #[cfg(target_os = "freebsd")]
        PackageKind::TarGz => freebsd::install_tree(app, &file, job.paths).map(|(bin, files, root)| Some(record(&version, kind, bin, files, root))),
        #[cfg(target_os = "linux")]
        PackageKind::TarGz => {
            let root = job.paths.apps().join(app.id);
            let owned = previous.is_some_and(|r| r.dirs.contains(&root));
            linux::install_tree_owning(app, &file, job.paths, owned).map(|(path, ours)| {
                let mut made = record(&version, kind, path, Vec::new(), false);
                if ours {
                    made.dirs = vec![root];
                }
                Some(made)
            })
        }
        #[cfg(target_os = "linux")]
        PackageKind::TarGzFolder => match artcraft_launcher_core::archivi_linux::recipe_of(app.id, app.repo) {
            Some(recipe) => archivi_gz::install(app, &file, recipe, job.paths).map(|path| {
                let files = linux::integrate(app, &path, &[], previous);
                Some(record(&version, kind, path, files, false))
            }),
            None => Err("This archive has not been verified for this system.".into()),
        },
        #[cfg(target_os = "linux")]
        PackageKind::TarXz => match artcraft_launcher_core::pending::archive_layout(app.id) {
            Some(layout) => archive_tree::install(app, &file, layout, job.paths).map(|path| {
                let files = linux::integrate(app, &path, &[], previous);
                Some(record(&version, kind, path, files, false))
            }),
            None => Err("This archive has not been verified for this system.".into()),
        },
        other => Err(format!("{} isn't supported on this system", other.label())),
    };
    match &result {
        Ok(_) => log::info!("{}: successfully installed/updated to {}", app.name, release.version_label()),
        Err(e) if e == CANCELLED => log::info!("{}: installation cancelled", app.name),
        Err(e) if e == PERMISSION_DECLINED => log::info!("{}: Windows didn't get permission; nothing was installed", app.name),
        Err(e) => log::error!("{}: installation failed: {e}", app.name),
    }
    // A failed install keeps the download: the next try checks it against its published checksum
    // again and skips the transfer.
    if result.is_ok() {
        let _ = std::fs::remove_file(&file);
        if let Some((previous, ..)) = &rollback {
            let _ = std::fs::remove_file(previous);
        }
    }
    // The system's own prompt was dismissed: the download itself wasn't cancelled.
    result.map_err(|e| if e == CANCELLED { INSTALL_CANCELLED.to_string() } else { e })
}

#[cfg(any(windows, test))]
fn portable_version_matches(
    app: &str,
    mut found: Option<artcraft_launcher_core::version::Version>,
    expected: Option<&artcraft_launcher_core::version::Version>,
) -> bool {
    if app == "localsend"
        && let Some(version) = found.as_mut()
        && !version.build.is_empty()
        && version.build.as_str().bytes().all(|byte| byte.is_ascii_digit())
    {
        version.build = Default::default();
    }
    found.as_ref() == expected
}

/// GitHub's own release CDN: the only hop allowed off the author's exact address, and only
/// right after a `github.com` address (it is GitHub's own infrastructure serving the same
/// bytes the hash still checks).
fn github_cdn(host: &str) -> bool {
    ["release-assets.githubusercontent.com", "objects.githubusercontent.com"].contains(&host)
}

/// One redirect hop is allowed when it satisfies the same author rule as the
/// signed entry's own URL — or when it is GitHub's own CDN right after a
/// `github.com` hop.
fn hop_stays_inside(app: &CraftApp, url: &str, previous_host: &str) -> bool {
    use artcraft_launcher_core::auto_check::third_party_url_ok;
    if third_party_url_ok(app, url) {
        return true;
    }
    let Some(host) = url.strip_prefix("https://").and_then(|rest| rest.split('/').next()) else {
        return false;
    };
    previous_host == "github.com" && github_cdn(&host.to_ascii_lowercase())
}

/// Whether this install goes by an automatic check: only then does a redirect chain
/// need walking, and only then does the fetch refuse to follow one on its own.
fn bound_here(app: &CraftApp) -> bool {
    let stems: Vec<&str> = app.stems().collect();
    artcraft_launcher_core::Platform::current()
        .is_some_and(|platform| artcraft_launcher_core::auto_check::checked(&artcraft_launcher_core::auto_check::active(), &stems, platform))
}

/// Follows the redirect chain by hand, hop by hop: every address, even the first, must
/// satisfy the author's rule over https before it is fetched, and anything `peek` cannot
/// answer refuses the download. `peek` answers each hop the way `Http::redirect_target`
/// does; returns the checked address to fetch.
fn follow_checked_chain(app: &CraftApp, start: &str, peek: &dyn Fn(&str) -> Result<Option<String>, String>) -> Result<String, String> {
    let mut current = start.to_string();
    let mut previous_host = String::new();
    for _ in 0..=5 {
        if !hop_stays_inside(app, &current, &previous_host) {
            return Err(format!("{}'s download left the author's own download address, so it wasn't fetched.", app.name));
        }
        previous_host = current.strip_prefix("https://").and_then(|rest| rest.split('/').next()).unwrap_or_default().to_ascii_lowercase();
        match peek(&current) {
            Ok(Some(next)) => current = next,
            Ok(None) => return Ok(current),
            Err(error) => {
                return Err(format!("{}'s download address could not be checked ({}), so it wasn't fetched.", app.name, error));
            }
        }
    }
    Err(format!("{}'s download redirects too many times, so it wasn't fetched.", app.name))
}

/// Every redirect hop of a download an automatic check binds must satisfy the same author
/// rule as the signed entry's own URL, before anything is fetched; the hash still decides the
/// bytes. Every address is walked, even the repository's own: no host skips the check.
/// `resolve` answers each hop the way `Http::redirect_target` does; an answer that is not
/// a redirect target refuses the download instead of standing in for the check.
fn third_party_hops_ok(app: &CraftApp, asset: &Asset, resolve: &dyn Fn(&str) -> Result<Option<String>, String>) -> Result<(), String> {
    follow_checked_chain(app, &asset.url, resolve).map(|_| ())
}

/// What an app that goes by an automatic check (#208) may install: exactly the tag, file and hash the
/// signed entry names, also after the check expired, so an update nobody checked is refused and said.
/// `None` when the app has no check here. The file name needs no rule of its own.
fn bound_by_check(
    auto: &artcraft_launcher_core::auto_check::AutoChecked,
    platform: artcraft_launcher_core::Platform,
    app: &CraftApp,
    release: &Release,
    asset: &Asset,
) -> Option<Result<(), String>> {
    use artcraft_launcher_core::auto_check;
    let stems: Vec<&str> = app.stems().collect();
    if !auto_check::checked(auto, &stems, platform) {
        return None;
    }
    let official = format!("{}{}/{}", release::download_prefix(app.release_repository()), release.tag, asset.name);
    let passed = auto_check::proven_kinds(platform).iter().any(|kind| auto_check::passed(auto, &stems, platform, release, asset, *kind));
    // A digest entry takes exactly the official release download; a third-party
    // entry takes exactly the publisher URL the manifest or cask names, only
    // inside the author's own repository or domain (`third_party_url_ok`).
    let bound = passed && (asset.url == official || (asset.url != official && auto_check::third_party_url_ok(app, &asset.url)));
    Some(bound.then_some(()).ok_or_else(|| unchecked_update(app.name, &release.version_label())))
}

/// Whether this macOS archive may install here: Ruffle's reviewed file, or exactly the package
/// the automatic check passed for this app. Anything else shows no «Installa» and stops before
/// the download; an app the list read takes only its checked file (#208).
fn mac_tar_gz_admitted(
    app: &CraftApp,
    release: &Release,
    asset: &Asset,
    auto: &artcraft_launcher_core::auto_check::AutoChecked,
    host_is_mac_arm64: bool,
) -> bool {
    if !host_is_mac_arm64 {
        return false;
    }
    let ruffle = artcraft_launcher_core::curated::RUFFLE;
    if (app.id, app.repo, app.bundle, app.mac_team) == (ruffle.id, ruffle.repo, ruffle.bundle, ruffle.mac_team)
        && release::ruffle_mac_asset(release, asset)
    {
        return true;
    }
    let mac = artcraft_launcher_core::Platform { os: artcraft_launcher_core::Os::MacOs, arch: artcraft_launcher_core::Arch::Arm64 };
    bound_by_check(auto, mac, app, release, asset).is_some_and(|bound| bound.is_ok())
}

/// Said when a version of a checked app has not passed the check, or the check expired.
pub(crate) fn unchecked_update(name: &str, version: &str) -> String {
    format!("{name} {version} has not passed Sh*ftAnything's check, so nothing was installed or changed.")
}

/// Rejects an artifact whose own identity disagrees with the release that authorized it.
///
/// A feed or GitHub converter supplies the release version, the asset filename, and the download
/// URL independently. The downgrade guard and the persisted record both trust `release.version`,
/// so a controller could advertise a new version while pointing at an older official artifact —
/// bypassing the guard and recording a false installed version (finding: version not bound to the
/// release). We require the version encoded in the asset filename and the release tag embedded in
/// the download URL to agree with the release version before any bytes are fetched.
#[cfg(any(windows, test))]
fn reviewed_windows_msi_bound(app: &CraftApp, repo: &str, release: &Release, asset: &Asset) -> bool {
    app.release_repository() == repo && release::reviewed_windows_msi_asset(repo, release, asset)
}

/// A reviewed setup program is taken only on Windows x64, from the app's own release repository, at the exact bytes of its receipt.
fn reviewed_windows_setup_bound(app: &CraftApp, repo: &str, release: &Release, asset: &Asset, windows_x64: bool) -> bool {
    let reviewed = release::reviewed_assets_of(repo, &release.tag);
    windows_x64 && app.release_repository() == repo && release::windows_setup_admitted(repo, release, asset, &reviewed)
}

#[cfg(any(windows, test))]
fn cutter_receipt_without_version(app: &CraftApp, found: Option<&version::Version>, release: &Release, asset: &Asset) -> bool {
    app.id == artcraft_launcher_core::curated::CUTTER.id
        && app.repo == artcraft_launcher_core::curated::CUTTER.repo
        && found.is_none()
        && release::cutter_windows_asset(release, asset)
}

fn material_maker_windows_bound(app: &CraftApp, release: &Release, asset: &Asset, windows_x64: bool) -> bool {
    windows_x64 && app.repo == artcraft_launcher_core::curated::MATERIAL_MAKER.repo && release::material_maker_windows_asset(release, asset)
}

fn logseq_db_windows_bound(app: &CraftApp, release: &Release, asset: &Asset, windows_x64: bool) -> bool {
    windows_x64 && app.repo == artcraft_launcher_core::curated::LOGSEQ_DB.repo && release::logseq_db_windows_asset(release, asset)
}

fn appflowy_artifact_bound(app: &CraftApp, release: &Release, asset: &Asset, windows_x64: bool) -> bool {
    app.repo == artcraft_launcher_core::curated::APPFLOWY.repo
        && (release::appflowy_mac_asset(release, asset) || (windows_x64 && release::appflowy_windows_asset(release, asset)))
}

#[cfg(any(windows, test))]
fn reviewed_windows_zip_bound(app: &CraftApp, release: &Release, asset: &Asset, windows_x64: bool) -> Option<bool> {
    if !asset.name.ends_with(".zip") {
        return None;
    }
    let predicate: fn(&Release, &Asset) -> bool = match app.id {
        "peazip" => release::peazip_windows_asset,
        "pixelorama" => release::pixelorama_windows_asset,
        "shotcut" => release::shotcut_windows_asset,
        "pencil2d" => release::pencil2d_windows_asset,
        _ => return None,
    };
    Some(windows_x64 && predicate(release, asset))
}

/// Whether this install is the update of a copy already installed to the package its author's release now passes
/// ([`artcraft_launcher_core::live_update`]): the same question the offer asked, asked again before anything is fetched.
fn live_update_bound(app: &CraftApp, release: &Release, asset: &Asset, kind: PackageKind, copy: Option<&Installed>) -> bool {
    let stems: Vec<&str> = app.stems().collect();
    copy.is_some()
        && artcraft_launcher_core::Platform::current().is_some_and(|platform| {
            let target = artcraft_launcher_core::live_update::Copy {
                repo: app.release_repository(),
                stems: &stems,
                platform,
                installed: copy.and_then(|copy| copy.version.as_ref()),
            };
            artcraft_launcher_core::live_update::accepts(&artcraft_launcher_core::auto_check::active(), target, release, asset, kind)
        })
}
/// The package must be one the app's recipes bind, or the update of an installed copy that follows its author. An update goes
/// through the checks of an install: name, tag and version agree, GitHub publishes the SHA-256 in hand for this very file, and on a
/// Mac the copy on the disk carries the team the new package is checked against (the package itself passes codesign and
/// notarization in the install, with that team pinned).
fn bind_or_follow_author(
    app: &CraftApp,
    release: &Release,
    asset: &Asset,
    kind: PackageKind,
    existing: Option<&Installed>,
    http: &Http,
) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    mac_publisher::expect_signer(None);
    if !live_update_bound(app, release, asset, kind, existing) {
        return bind_artifact_version(app, release, asset);
    }
    bind_coherence(app, release, asset)?;
    confirm_digest_with_github(app, release, asset, http)?;
    match existing {
        Some(copy) if matches!(kind, PackageKind::Dmg | PackageKind::MacZip) => update_keeps_the_signer(app, release, copy),
        _ => Ok(()),
    }
}

/// On a Mac: the installed copy must be signed by the team the new package will be checked against; that team is then expected of
/// the new package itself, read from it after the download (`check_and_swap`).
#[cfg(target_os = "macos")]
fn update_keeps_the_signer(app: &CraftApp, release: &Release, copy: &Installed) -> Result<(), String> {
    let team = macos::Expect::release(app, release).team.map(str::to_string);
    let installed = mac_publisher::same_publisher_as_installed(app, team.as_deref(), Path::new(&copy.location), process::run_with_output)?;
    mac_publisher::expect_signer(Some(installed));
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn update_keeps_the_signer(_app: &CraftApp, _release: &Release, _copy: &Installed) -> Result<(), String> {
    Ok(())
}

/// The SHA-256 the download is checked against is the one GitHub publishes for this file: asked again of GitHub, for this tag.
fn confirm_digest_with_github(app: &CraftApp, release: &Release, asset: &Asset, http: &Http) -> Result<(), String> {
    let repo = app.release_repository();
    let url = format!("https://api.github.com/repos/{repo}/releases/tags/{}", release.tag);
    let json = http
        .get_text(&url)
        .map_err(|why| format!("couldn't confirm {}'s checksum with GitHub ({why}), so it wasn't updated.", app.name))?
        .ok_or_else(|| format!("GitHub has no release {} of {}, so it wasn't updated.", release.tag, app.name))?;
    artcraft_launcher_core::live_update::digest_is_published(&json, repo, asset)
        .then_some(())
        .ok_or_else(|| format!("GitHub does not publish the checksum in hand for {}, so it wasn't updated.", asset.name))
}

pub(crate) fn bind_artifact_version(app: &CraftApp, release: &Release, asset: &Asset) -> Result<(), String> {
    let mismatch = || format!("{}'s download does not match the advertised version {}.", app.name, release.version_label());
    if let Some(platform) = artcraft_launcher_core::Platform::current()
        && let Some(bound) = bound_by_check(&artcraft_launcher_core::auto_check::active(), platform, app, release, asset)
    {
        return bound;
    }
    #[cfg(windows)]
    if let Some(repo) = release::reviewed_windows_msi_repo(app.id) {
        return (cfg!(target_arch = "x86_64") && reviewed_windows_msi_bound(app, repo, release, asset)).then_some(()).ok_or_else(mismatch);
    }
    if let Some(repo) = release::reviewed_windows_setup_repo(app.id).filter(|_| asset.name.ends_with(".exe")) {
        return reviewed_windows_setup_bound(app, repo, release, asset, cfg!(all(windows, target_arch = "x86_64")))
            .then_some(())
            .ok_or_else(mismatch);
    }
    #[cfg(windows)]
    if let Some(repo) = release::reviewed_windows_zip_repo(app.id).filter(|_| asset.name.ends_with(".zip")) {
        return (cfg!(target_arch = "x86_64") && app.release_repository() == repo && release::reviewed_windows_zip_asset(repo, release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    #[cfg(windows)]
    if let Some(bound) = reviewed_windows_zip_bound(app, release, asset, cfg!(target_arch = "x86_64")) {
        return bound.then_some(()).ok_or_else(mismatch);
    }
    // Off Windows a reviewed Windows MSI never installs, even when its URL names the release tag.
    if release::reviewed_windows_msi_repo(app.id).is_some() && asset.name.to_ascii_lowercase().ends_with(".msi") {
        return Err(mismatch());
    }
    if app.id == artcraft_launcher_core::curated::KOPIA.id && asset.name.to_ascii_lowercase().ends_with(".zip") {
        return (cfg!(all(windows, target_arch = "x86_64"))
            && app.repo == artcraft_launcher_core::curated::KOPIA.repo
            && release::kopia_windows_asset(release, asset))
        .then_some(())
        .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::CUTTER.id && asset.name.to_ascii_lowercase().ends_with(".zip") {
        return (cfg!(all(windows, target_arch = "x86_64"))
            && app.repo == artcraft_launcher_core::curated::CUTTER.repo
            && release::cutter_windows_asset(release, asset))
        .then_some(())
        .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::MATERIAL_MAKER.id && asset.name.to_ascii_lowercase().ends_with(".zip") {
        return material_maker_windows_bound(app, release, asset, cfg!(all(windows, target_arch = "x86_64"))).then_some(()).ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::LOGSEQ_DB.id && asset.name.to_ascii_lowercase().ends_with(".zip") {
        return logseq_db_windows_bound(app, release, asset, cfg!(all(windows, target_arch = "x86_64"))).then_some(()).ok_or_else(mismatch);
    }
    if app.uses_tdf_releases() {
        return artcraft_launcher_core::release::libreoffice_arm64_asset(release, asset).then_some(()).ok_or_else(mismatch);
    }
    if app.release_repository() == artcraft_launcher_core::curated::GODOT_RELEASES_REPO {
        let valid = if cfg!(all(windows, target_arch = "x86_64")) {
            release::godot_windows_asset(release, asset)
        } else {
            release::godot_mac_asset(release, asset)
        };
        return valid.then_some(()).ok_or_else(mismatch);
    }
    // Termix's Linux AppImage is bound below, with the other reviewed Linux AppImages.
    if app.release_repository() == artcraft_launcher_core::curated::TERMIX.repo && !asset.name.ends_with(".AppImage") {
        return artcraft_launcher_core::release::termix_mac_asset(release, asset).then_some(()).ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::KEYCASTR.id {
        return (app.repo == artcraft_launcher_core::curated::KEYCASTR.repo && release::keycastr_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::MACCY.id {
        return (app.repo == artcraft_launcher_core::curated::MACCY.repo && release::maccy_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::ICE.id {
        return (app.repo == artcraft_launcher_core::curated::ICE.repo && release::ice_mac_asset(release, asset)).then_some(()).ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::ALT_TAB.id {
        return (app.repo == artcraft_launcher_core::curated::ALT_TAB.repo && release::alt_tab_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::AMETHYST.id {
        return (app.repo == artcraft_launcher_core::curated::AMETHYST.repo && release::amethyst_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    let hidden_bar = artcraft_launcher_core::curated::HIDDEN_BAR;
    if app.id == hidden_bar.id {
        return (app.repo == hidden_bar.repo && release::hidden_bar_mac_asset(release, asset)).then_some(()).ok_or_else(mismatch);
    }
    let sloth = artcraft_launcher_core::curated::SLOTH;
    if app.id == sloth.id {
        return (app.repo == sloth.repo && release::sloth_mac_asset(release, asset)).then_some(()).ok_or_else(mismatch);
    }
    let swiftbar = artcraft_launcher_core::curated::SWIFTBAR;
    if app.id == swiftbar.id {
        return (app.repo == swiftbar.repo && release::swiftbar_mac_asset(release, asset)).then_some(()).ok_or_else(mismatch);
    }
    let github_desktop = artcraft_launcher_core::curated::GITHUB_DESKTOP;
    if app.id == github_desktop.id {
        return (app.repo == github_desktop.repo && release::github_desktop_mac_asset(release, asset)).then_some(()).ok_or_else(mismatch);
    }
    let iterm2 = artcraft_launcher_core::curated::ITERM2;
    if app.id == iterm2.id {
        return (app.uses_iterm2_releases() && release::iterm2_mac_asset(release, asset)).then_some(()).ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::ITSYCAL.id {
        return (app.uses_itsycal_releases() && release::itsycal_mac_asset(release, asset)).then_some(()).ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::LOOP.id {
        return (app.repo == artcraft_launcher_core::curated::LOOP.repo && release::loop_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::NETNEWSWIRE.id {
        return (app.repo == artcraft_launcher_core::curated::NETNEWSWIRE.repo && release::netnewswire_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    let stellarium = artcraft_launcher_core::curated::STELLARIUM;
    if app.id == stellarium.id {
        return (app.repo == stellarium.repo && release::stellarium_mac_asset(release, asset)).then_some(()).ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::SUPER_PRODUCTIVITY.id {
        return (app.repo == artcraft_launcher_core::curated::SUPER_PRODUCTIVITY.repo && release::super_productivity_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::DB_BROWSER_SQLITE.id {
        return (app.repo == artcraft_launcher_core::curated::DB_BROWSER_SQLITE.repo && release::db_browser_sqlite_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    // On Linux an app of the AX42 lot installs only the file with its receipt: any other file is refused.
    if cfg!(target_os = "linux")
        && let Some(recipe) = artcraft_launcher_core::linux_lot::recipe_of(app.id, app.repo)
    {
        return artcraft_launcher_core::linux_lot::asset_matches(recipe, release, asset).then_some(()).ok_or_else(mismatch);
    }
    if release::qualified_linux_appimage_recipe(&[app.id]).is_some() && asset.name.ends_with(".AppImage") {
        return release::qualified_linux_appimage_asset(app, release, asset).then_some(()).ok_or_else(mismatch);
    }
    if let Some(recipe) = mac_dmg_gate(app, asset) {
        return (app.repo == recipe.repo && release::qualified_mac_dmg_asset(recipe, release, asset)).then_some(()).ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::NAPS2.id {
        let matches = (cfg!(all(target_os = "macos", target_arch = "aarch64")) && release::naps2_mac_asset(release, asset))
            || (cfg!(all(target_os = "linux", target_arch = "x86_64")) && release::naps2_linux_asset(release, asset));
        return (app.repo == artcraft_launcher_core::curated::NAPS2.repo && matches).then_some(()).ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::BLOCKBENCH.id {
        return (app.repo == artcraft_launcher_core::curated::BLOCKBENCH.repo && release::blockbench_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::APPFLOWY.id {
        return appflowy_artifact_bound(app, release, asset, cfg!(all(windows, target_arch = "x86_64"))).then_some(()).ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::ACTUAL_BUDGET.id {
        return (app.repo == artcraft_launcher_core::curated::ACTUAL_BUDGET.repo && release::actual_budget_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::OPENSCREEN.id {
        return (app.repo == artcraft_launcher_core::curated::OPENSCREEN.repo && release::openscreen_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::VIBE.id {
        return (app.repo == artcraft_launcher_core::curated::VIBE.repo && release::vibe_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::DOSBOX_STAGING.id {
        return (app.repo == artcraft_launcher_core::curated::DOSBOX_STAGING.repo && release::dosbox_staging_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::SOLVESPACE.id {
        return (app.repo == artcraft_launcher_core::curated::SOLVESPACE.repo && release::solvespace_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::VORTA.id {
        return (app.repo == artcraft_launcher_core::curated::VORTA.repo && release::vorta_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::LAPCE.id {
        return (app.repo == artcraft_launcher_core::curated::LAPCE.repo && release::lapce_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::GHOST_DOWNLOADER.id {
        return (app.repo == artcraft_launcher_core::curated::GHOST_DOWNLOADER.repo && release::ghost_downloader_linux_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::HANDY.id && asset.name.ends_with(".AppImage") {
        return (app.repo == artcraft_launcher_core::curated::HANDY.repo && release::handy_linux_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::PICARD.id {
        return (app.repo == artcraft_launcher_core::curated::PICARD.repo && release::picard_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    if app.id == artcraft_launcher_core::curated::NEOVIDE.id {
        return (app.repo == artcraft_launcher_core::curated::NEOVIDE.repo && release::neovide_mac_asset(release, asset))
            .then_some(())
            .ok_or_else(mismatch);
    }
    bind_coherence(app, release, asset)
}

/// Name, tag and version agree: the version in the file's name and the tag in its address are the release's, and the file's name is
/// the address's. What every install and every update of a package passes (#495).
pub(crate) fn bind_coherence(app: &CraftApp, release: &Release, asset: &Asset) -> Result<(), String> {
    let mismatch = || format!("{}'s download does not match the advertised version {}.", app.name, release.version_label());
    let release_version = release.version.as_ref();

    // The version in the asset filename (`<stem>-<version>-<os>-<arch>.<ext>`), when it carries one.
    let stems: Vec<&str> = app.stems().collect();
    if let Some(release_version) = release_version
        && let Some(parsed) = artcraft_launcher_core::platform::parse_asset_name(&asset.name, &stems)
        && version::parse(&parsed.version).as_ref() != Some(release_version)
    {
        return Err(mismatch());
    }

    // The release tag and filename embedded in a release download URL (`.../releases/download/<tag>/<name>`).
    if let Some(rest) = asset.url.split("/releases/download/").nth(1) {
        let mut parts = rest.split('/');
        let tag = parts.next().unwrap_or("");
        let url_filename = parts.next().unwrap_or("");
        if tag.is_empty()
            || release_version
                .map_or(tag != release.tag, |release_version| tag != release.tag && version::parse(tag).as_ref() != Some(release_version))
        {
            return Err(mismatch());
        }
        if !url_filename.is_empty() && url_filename != asset.name {
            return Err(format!("{}'s download URL filename does not match selected asset {}.", app.name, asset.name));
        }
    }
    Ok(())
}

/// The reviewed macOS DMG recipe that binds `asset`. It judges only DMGs: the same app's Linux and
/// Windows packages are bound by their own platform checks, and a DMG gate would refuse them all.
fn mac_dmg_gate(app: &CraftApp, asset: &Asset) -> Option<&'static CraftApp> {
    asset.name.ends_with(".dmg").then(|| release::qualified_mac_dmg_recipe(&[app.id])).flatten()
}

/// What a new install would write over: something already at its destination that the launcher
/// didn't put there.
pub fn occupied(
    app: &CraftApp,
    #[cfg_attr(not(target_os = "linux"), allow(unused_variables))] asset: &Asset,
    kind: PackageKind,
    existing: Option<&Installed>,
    previous: Option<&Record>,
    locations: &InstallLocations,
    paths: &Paths,
) -> Result<Option<PathBuf>, String> {
    if existing.is_some() || previous.is_some() {
        return Ok(None);
    }
    let folder = destination(app, kind, None, None, locations)?;
    let target = match kind {
        PackageKind::Msi => folder,
        PackageKind::PortableZip => Some(folder.unwrap_or_else(|| paths.apps()).join(app.id)),
        PackageKind::SetupExe | PackageKind::Portable7z => Some(paths.apps().join(app.id)),
        PackageKind::Dmg | PackageKind::MacZip | PackageKind::MacPkg | PackageKind::MacTarGz | PackageKind::MacTarXz => {
            folder.and_then(|f| app.mac_bundle_names().map(|n| f.join(format!("{n}.app"))).find(|t| std::fs::symlink_metadata(t).is_ok()))
        }
        #[cfg(target_os = "linux")]
        PackageKind::AppImage | PackageKind::LinuxExecutable => folder.or_else(crate::detect::linux::appimage_dir).map(|f| f.join(&asset.name)),
        _ => None,
    };
    Ok(target.filter(|t| std::fs::symlink_metadata(t).is_ok()))
}

/// An MSI update keeps the folder of the copy it replaces only when that copy was found in the
/// record's own scope. A path found by the launch-only fallback, in another scope, is never passed
/// to the installer: the update then keeps the record's context and the package's own folder.
#[cfg(windows)]
fn msi_update_folder(app: &CraftApp, kind: PackageKind, existing: Option<&Installed>, destination: Option<PathBuf>) -> Option<PathBuf> {
    match existing {
        Some(inst) if kind == PackageKind::Msi && inst.source == InstallSource::Msi => {
            let in_scope = inst.package.as_deref().is_some_and(|code| crate::detect::windows::location_is_in_record_scope(app, code, &inst.location));
            keep_if_in_scope(destination, in_scope)
        }
        _ => destination,
    }
}

#[cfg(windows)]
fn keep_if_in_scope(destination: Option<PathBuf>, in_scope: bool) -> Option<PathBuf> {
    destination.filter(|_| in_scope)
}

/// The folder a new copy goes in: beside the launcher's copy it replaces, else the user's choice,
/// else the platform default (`None`). macOS updates find their bundle's folder themselves.
fn destination(
    app: &CraftApp,
    kind: PackageKind,
    existing: Option<&Installed>,
    previous: Option<&Record>,
    locations: &InstallLocations,
) -> Result<Option<PathBuf>, String> {
    if kind == PackageKind::PortableZip && previous.is_some_and(|record| record.kind == PackageKind::PortableZip) {
        return Ok(None);
    }
    // An app folder always goes to the launcher's own apps folder: the folder the person chose is for
    // AppImages and the like, and must not make an app that has no AppImage uninstallable.
    if kind == PackageKind::TarGzFolder {
        return Ok(None);
    }
    if let Some(inst) = existing {
        let exe = Path::new(&inst.location);
        return Ok(match kind {
            PackageKind::AppImage | PackageKind::LinuxExecutable => {
                previous.filter(|r| r.kind == kind).and_then(|r| r.path.parent()).map(Path::to_path_buf)
            }
            PackageKind::Msi if app.uses_tdf_releases() && exe.is_absolute() => exe
                .parent()
                .filter(|dir| dir.file_name().is_some_and(|name| name.eq_ignore_ascii_case("program")))
                .and_then(Path::parent)
                .map(Path::to_path_buf),
            // A package whose folder property or executable path the launcher doesn't own keeps
            // the folder Windows Installer recorded for it.
            PackageKind::Msi
                if artcraft_launcher_core::release::windows_msi_recipe(app.id).is_some_and(|r| !r.exes.is_empty() || !r.folders.is_empty()) =>
            {
                None
            }
            PackageKind::Msi => exe.parent().filter(|_| exe.is_absolute()).map(Path::to_path_buf),
            _ => None,
        });
    }
    let Some(folder) = locations.folder(app.id) else { return Ok(None) };
    if !matches!(
        kind,
        PackageKind::Dmg
            | PackageKind::MacZip
            | PackageKind::MacPkg
            | PackageKind::MacTarGz
            | PackageKind::MacTarXz
            | PackageKind::AppImage
            | PackageKind::Msi
            | PackageKind::PortableZip
    ) || process::in_sandbox()
    {
        return Err("custom install folders aren't supported on this system".into());
    }
    let parent = selected_folder(folder, kind != PackageKind::Msi)?;
    Ok(Some(if kind == PackageKind::Msi { parent.join(app.name) } else { parent }))
}

/// The folder a new install goes inside when the person hasn't chosen one, so the UI can show
/// that folder instead of only saying "System default". The answer follows the package: a
/// Windows MSI installs for everyone into `Program Files\ArtCraft\<App>`, and a 32-bit package
/// into the 32-bit Program Files, so `arch` is the package's architecture when the release names
/// one and `None` (the release is unknown) answers nothing. A portable ZIP unpacks into the
/// launcher's own `apps` folder. A macOS app goes wherever the installer would put it
/// (`/Applications`, or `~/Applications` when the system folder is not writable). Formats the
/// system itself manages (the distro's packages on Linux, Flatpak) have no single folder, so
/// they answer `None`.
pub fn default_folder(kind: PackageKind, arch: Option<Arch>, paths: &Paths) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        match kind {
            PackageKind::Msi => match arch {
                Some(Arch::X86) => {
                    Some(PathBuf::from(std::env::var_os("ProgramFiles(x86)").or_else(|| std::env::var_os("ProgramFiles"))?).join("ArtCraft"))
                }
                Some(_) => Some(PathBuf::from(std::env::var_os("ProgramFiles")?).join("ArtCraft")),
                None => None,
            },
            PackageKind::PortableZip | PackageKind::Portable7z | PackageKind::SetupExe => Some(paths.apps()),
            _ => None,
        }
    }
    #[cfg(target_os = "macos")]
    {
        let _ = (arch, paths);
        matches!(kind, PackageKind::Dmg | PackageKind::MacZip | PackageKind::MacPkg | PackageKind::MacTarGz | PackageKind::MacTarXz)
            .then(macos::default_applications_dir)
            .flatten()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (kind, arch, paths);
        None
    }
}

fn selected_folder(folder: &str, writable: bool) -> Result<PathBuf, String> {
    let path = if folder == "~" {
        dirs::home_dir().ok_or("no home folder")?
    } else if let Some(relative) = folder.strip_prefix("~/") {
        dirs::home_dir().ok_or("no home folder")?.join(relative)
    } else {
        PathBuf::from(folder)
    };
    let invalid = |reason: &str| format!("couldn't use install folder {}: {reason}", path.display());
    if folder.chars().any(|c| c.is_control() || (cfg!(windows) && c == '"')) {
        return Err(invalid("the path contains invalid characters"));
    }
    if !path.is_absolute() {
        return Err(invalid("choose an absolute path"));
    }
    if !path.is_dir() {
        return Err(invalid("the folder is unavailable. Create it or reconnect its drive first"));
    }
    if writable {
        write_probe(&path).map_err(|e| invalid(&e.to_string()))?;
    }
    Ok(path)
}

/// Creates and removes a scratch file in `dir`, the way a real write would be refused.
fn write_probe(dir: &Path) -> std::io::Result<()> {
    let probe = dir.join(format!(
        ".artcraft-launcher-write-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos())
    ));
    drop(std::fs::OpenOptions::new().write(true).create_new(true).open(&probe)?);
    std::fs::remove_file(&probe)
}

/// The folder a new macOS app goes inside: `system` (`/Applications`) when this account can
/// create files there, else `Applications` in `home`. It creates nothing, so the install-folder
/// hint can ask on a redraw: `write_probe` takes a fresh name with `create_new`, so a link
/// planted in `/Applications` is never followed and no existing file is touched. The installer
/// creates `~/Applications` itself when it gets that answer.
#[cfg(any(target_os = "macos", test))]
fn mac_applications_dir(system: &Path, home: Option<&Path>) -> Option<PathBuf> {
    if write_probe(system).is_ok() {
        return Some(system.to_path_buf());
    }
    home.map(|home| home.join("Applications"))
}

#[cfg(any(windows, test))]
fn msi_folder_argument(app_id: &str, path: &Path) -> Result<String, String> {
    let value = path.to_str().ok_or("unusual characters in a path")?;
    if value.chars().any(|c| c == '"' || c.is_control()) {
        return Err(format!("couldn't use install folder {value}: the path contains invalid characters"));
    }
    let property = if app_id == artcraft_launcher_core::curated::LIBREOFFICE.id { "INSTALLLOCATION" } else { "INSTALLFOLDER" };
    Ok(format!("{property}=\"{value}\""))
}

/// The Windows Installer context an update must keep. A per-machine install elevates and writes
/// HKLM registrations; a per-user one must not silently become a second, per-machine copy (or
/// the other way round). A fresh install is always `PerMachine`.
#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MsiScope {
    PerUser,
    PerMachine,
}

/// The `msiexec` properties that ask a dual-scope package for `scope`. Passing the context
/// explicitly on every update also keeps a per-machine update working when the package's own
/// default has since changed.
///
/// `ALLUSERS=1` is what the current per-machine-only packages already set themselves, so it
/// changes nothing for them; `ALLUSERS=2` with `MSIINSTALLPERUSER=1` is the documented
/// single-package way to request a per-user install of a dual-scope package. A per-user
/// registered copy can only come from a dual-scope package, so its updates can safely ask for
/// one.
#[cfg(any(windows, test))]
fn msi_scope_arguments(scope: Option<MsiScope>) -> Vec<&'static str> {
    match scope {
        Some(MsiScope::PerUser) => vec!["ALLUSERS=2", "MSIINSTALLPERUSER=1"],
        Some(MsiScope::PerMachine) => vec!["ALLUSERS=1"],
        None => Vec::new(),
    }
}

/// Where `asset` is downloaded to (and its partial file kept while unfinished).
pub fn download_path(paths: &Paths, asset: &Asset) -> PathBuf {
    paths.downloads().join(&asset.name)
}

#[allow(dead_code)]
fn record(version: &str, kind: PackageKind, path: PathBuf, files: Vec<PathBuf>, needs_root: bool) -> Record {
    Record { version: version.to_string(), kind, path, installed_at: crate::now(), files, needs_root, dirs: Vec::new() }
}

/// The package format to install `app` with: the format of the copy that's there (an update
/// stays a `.deb` update), else the user's choice, else the best this system supports.
///
/// Returns an empty `Vec` when `app` is already installed outside the launcher (such as an AUR
/// or repository Arch package) and must not be updated or replaced by the launcher.
pub fn choose_kinds(app: &CraftApp, existing: Option<&Installed>, record: Option<&Record>, preferred: &[PackageKind]) -> Vec<PackageKind> {
    choose_kinds_on(app, existing, record, preferred, &SystemKinds::now())
}

/// What this system can install: its package formats ([`available_kinds`]) and whether pacman can
/// take the release's own Arch package. Asking can run a program on the host (inside the Flatpak
/// sandbox), so a question asked for every app on every check keeps one for a while.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemKinds {
    pub available: Vec<PackageKind>,
    pub can_pacman: bool,
}

impl SystemKinds {
    /// Asks this system now.
    pub fn now() -> Self {
        let available = available_kinds();
        let can_pacman = available.contains(&PackageKind::ArchPkg) || can_pacman();
        Self { available, can_pacman }
    }
}

/// [`choose_kinds`] on what `system` can install, without asking it again.
pub fn choose_kinds_on(
    app: &CraftApp,
    existing: Option<&Installed>,
    record: Option<&Record>,
    preferred: &[PackageKind],
    system: &SystemKinds,
) -> Vec<PackageKind> {
    choose_kinds_with(app, existing, record, preferred, &system.available, system.can_pacman)
}

pub(crate) fn choose_kinds_with(
    app: &CraftApp,
    existing: Option<&Installed>,
    record: Option<&Record>,
    preferred: &[PackageKind],
    available: &[PackageKind],
    can_pacman: bool,
) -> Vec<PackageKind> {
    // Formats the launcher can't verify for this app (a macOS build with no `mac_team`) never count.
    let available: Vec<PackageKind> = available.iter().copied().filter(|k| app.installs(*k)).collect();
    let available = available.as_slice();
    if let Some(inst) = existing {
        let kind = match inst.source {
            InstallSource::Launcher => record.map(|r| r.kind),
            InstallSource::MacApp => Some(app.mac_package_kind()),
            InstallSource::Msi => Some(PackageKind::Msi),
            // A package the launcher leaves alone gets no update, whatever the release has (#161).
            InstallSource::Deb | InstallSource::Rpm if inst.left_alone.is_some() => return Vec::new(),
            InstallSource::Deb => Some(PackageKind::Deb),
            InstallSource::Rpm => Some(PackageKind::Rpm),
            // The release's own Arch package is updated like a .deb. AUR builds and repository
            // packages are updated outside the launcher (see `managed_elsewhere`); the launcher
            // opens and removes them but never replaces them.
            InstallSource::Pacman if is_release_arch_package(app, inst) => Some(PackageKind::ArchPkg),
            InstallSource::Pacman => return Vec::new(),
            // Repository-managed Flatpaks are externally managed: the launcher will not
            // replace them with a downloaded local .flatpak bundle.
            InstallSource::Flatpak if inst.externally_managed => return Vec::new(),
            InstallSource::Flatpak => Some(PackageKind::Flatpak),
            InstallSource::AppImage => Some(PackageKind::AppImage),
            InstallSource::Binary => Some(PackageKind::TarGz),
        };
        if let Some(k) = kind.filter(|k| available.contains(k) || (*k == PackageKind::ArchPkg && can_pacman)) {
            return vec![k];
        }
    }
    let mut kinds: Vec<PackageKind> = preferred.iter().copied().filter(|k| available.contains(k)).collect();
    for k in available {
        if !kinds.contains(k) {
            kinds.push(*k);
        }
    }
    kinds
}

/// Whether this system has a working pacman installation and pacman database.
fn can_pacman() -> bool {
    #[cfg(target_os = "linux")]
    return find_in(&SYSTEM_BIN_DIRS, std::ffi::OsStr::new("pacman")).is_some() && crate::detect::linux::has_pacman_db();
    #[cfg(not(target_os = "linux"))]
    return false;
}

/// Whether a pacman install is the release's own Arch package rather than an AUR build. The
/// release names it by the bundle id (`ai.storyteller.<app>`), which no AUR package uses
/// (they are `<app>`, `<app>-bin` and `<app>-git`), so an AUR helper never mistakes it
/// for one of its own and rebuilds it from source.
pub fn is_release_arch_package(app: &CraftApp, installed: &Installed) -> bool {
    installed.source == InstallSource::Pacman && installed.package.as_deref() == Some(&app.bundle_id())
}

/// Package formats this machine can install, best first.
pub fn available_kinds() -> Vec<PackageKind> {
    #[cfg(target_os = "macos")]
    return vec![PackageKind::Dmg, PackageKind::MacZip, PackageKind::MacPkg, PackageKind::MacTarGz, PackageKind::MacTarXz];
    #[cfg(windows)]
    return vec![PackageKind::Msi, PackageKind::PortableZip, PackageKind::Portable7z, PackageKind::SetupExe];
    #[cfg(target_os = "linux")]
    return linux::available_kinds();
    #[cfg(target_os = "freebsd")]
    return vec![PackageKind::TarGz];
    #[allow(unreachable_code)]
    Vec::new()
}

/// Waits for this job's turn to download ([`DOWNLOADS`]), unless every file it needs is already
/// here from an earlier try (that only needs checking). `asset` is the file being installed; a
/// downgrade that puts back the installed version also fetches that version's package.
fn download_turn(app: &CraftApp, asset: &Asset, job: &mut Job<'_>) -> Result<Option<crate::downloads::Turn<'static>>, String> {
    let here = |asset: &Asset| crate::http::finished(&download_path(job.paths, asset), asset.size);
    let put_back_here = match job.downgrade {
        Some(Downgrade::Reinstall { asset, .. }) => here(asset),
        Some(Downgrade::KeepOldCopy) | None => true,
    };
    let place = job.place.take();
    if here(asset) && put_back_here {
        // Everything is here: the place in line isn't needed.
        drop(place);
        return Ok(None);
    }
    // A download an automatic check binds walks its whole redirect chain before anything is
    // fetched: every hop must stay inside the author's own exact address (`third_party_hops_ok`),
    // and the hash still decides the bytes. Other installs skip this: official release downloads
    // come from the repository itself, and their tests stand in for it with a local server.
    if bound_here(app) {
        // A copy already verified against its own checksum needs no fetch — and so no
        // walk either: the turn queue skips the check when there is nothing to fetch.
        // Only the entry's own hash counts here; a checksum read from the network would
        // defeat the offline install this shortcut exists for.
        let verified = asset.sha256.as_deref().is_some_and(|sha| job.http.cached_copy(&download_path(job.paths, asset), sha));
        if !verified {
            third_party_hops_ok(app, asset, &|url| job.http.redirect_target(url))?;
        }
    }
    let dest = download_path(job.paths, asset);
    let phase = &mut *job.phase;
    let mut queued = false;
    let place = place.unwrap_or_else(|| DOWNLOADS.join(app.id));
    let turn = place.turn(&|| job.stop.check(), &mut || {
        queued = true;
        phase(JobPhase::Queued);
    })?;
    if queued {
        log::info!("{}: its turn to download came", app.name);
        let done = crate::http::partial_bytes(&dest, asset.size).unwrap_or(0);
        phase(JobPhase::Downloading { done, total: asset.size });
    }
    Ok(Some(turn))
}

/// Fetches `asset` into the download folder, checked against its published SHA-256: the feed's
/// or GitHub's per-file digest, else the release's checksum manifest. A release with neither is
/// refused before anything is fetched: a file nothing vouches for is never installed (#90).
/// A download an automatic check binds walks its redirect chain by hand first, hop by hop,
/// and then fetches only the checked address, refusing to follow anything else on its own.
/// Returns the file and the checksum it was checked against.
pub(crate) fn download(app: &CraftApp, release: &Release, asset: &Asset, job: &mut Job<'_>) -> Result<(PathBuf, String), String> {
    if !release::valid_file_name(&asset.name) || (asset.name.contains(' ') && !release.assets.contains(asset)) {
        return Err("the release has an unexpected file name".into());
    }
    let sha = match &asset.sha256 {
        Some(s) => Some(s.clone()),
        None => published_checksum(release, asset, job.http)?,
    };
    let Some(sha) = sha else {
        return Err(format!(
            "the release publishes no checksum for {}, so it can't be verified and wasn't installed. Try again later, or report it on GitHub.",
            asset.name
        ));
    };
    if asset.name.contains(' ') && (asset.size == 0 || sha.len() != 64 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit())) {
        return Err("the release has an incomplete size or checksum receipt".into());
    }
    let dest = download_path(job.paths, asset);
    let phase = &mut *job.phase;
    if bound_here(app) {
        // A copy already verified against this very checksum needs no fetch — and so no
        // walk either: the bytes it holds are the checked ones, even with no network.
        let checked = if job.http.cached_copy(&dest, &sha) {
            asset.url.clone()
        } else {
            follow_checked_chain(app, &asset.url, &|url| job.http.redirect_target(url))?
        };
        job.http.download_without_redirects(&checked, &dest, asset.size, &sha, job.stop, &mut |t| match t {
            Transfer::Bytes { done, total } => phase(JobPhase::Downloading { done, total }),
            Transfer::Reconnecting { done, total } => phase(JobPhase::Reconnecting { done, total }),
        })?;
    } else {
        job.http.download(&asset.url, &dest, asset.size, &sha, job.stop, &mut |t| match t {
            Transfer::Bytes { done, total } => phase(JobPhase::Downloading { done, total }),
            Transfer::Reconnecting { done, total } => phase(JobPhase::Reconnecting { done, total }),
        })?;
    }
    (job.phase)(JobPhase::Verifying);
    Ok((dest, sha))
}

/// The file's line in the release's checksum manifest. `Ok(None)` only when the release really
/// publishes no checksum for it; a list that exists but can't be fetched is an error, so a
/// network hiccup never downgrades the check.
fn published_checksum(release: &Release, asset: &Asset, http: &Http) -> Result<Option<String>, String> {
    let Some(sums) = release.sums_asset() else { return Ok(None) };
    let Some(text) = http.get_text(&sums.url).map_err(|e| format!("couldn't fetch the release's checksums ({e}). Try again"))? else {
        return Ok(None);
    };
    Ok(release::parse_sha256sums(&text).into_iter().find(|(_, n)| *n == asset.name).map(|(h, _)| h))
}

/// When `installed` is owned by something the launcher doesn't drive, what to tell the user
/// instead of installing a second copy. Arch packages other than the release's own are removed
/// through pacman like any system package, but updated by whatever they came from: a system
/// update for a repository package (Omarchy's, Chaotic-AUR, ...), the user's AUR helper (which
/// builds as the user and can't run behind the password prompt) for anything else.
pub fn managed_elsewhere(app: &CraftApp, installed: &Installed, uninstall: bool) -> Option<String> {
    managed_elsewhere_with(app, installed, uninstall, pacman_repo)
}

/// Whether the launcher leaves `installed` to whatever installed it, as [`managed_elsewhere`]
/// says, without asking pacman which repository to name in the message: for a question that only
/// needs the answer, such as whether an update can be installed.
pub fn is_managed_elsewhere(app: &CraftApp, installed: &Installed) -> bool {
    managed_elsewhere_with(app, installed, false, |_| None).is_some()
}

/// What the launcher says when it leaves an installed system package alone (#161), for an install,
/// an update and a removal alike: it didn't put the package there, or can't say who did.
pub fn left_alone_message(app: &str, why: &artcraft_launcher_core::LeftAlone) -> String {
    use artcraft_launcher_core::{LeftAlone, UnknownOrigin};
    match why {
        LeftAlone::FromSources { origin } => {
            format!("{app} is installed from your system's software sources ({origin}). Sh*ftAnything leaves it to apt: update or remove it there.")
        }
        LeftAlone::UnknownOrigin(UnknownOrigin::NoIndex) => format!(
            "{app} is installed as a system package, but apt has no package lists here (apt update hasn't run), so Sh*ftAnything can't tell where it came from and leaves it alone. Run apt update, then check again."
        ),
        LeftAlone::UnknownOrigin(UnknownOrigin::OtherVersion) => format!(
            "{app} is installed as a system package whose version no software source offers, while the sources list other versions of it. Sh*ftAnything can't tell whether it came from them or was installed by hand, so it leaves it alone. Update or remove it with apt."
        ),
        LeftAlone::UnknownOrigin(UnknownOrigin::SameNumber) => format!(
            "{app} is installed as a system package whose version no software source offers exactly, but a source lists the same version number with another revision. Sh*ftAnything can't tell which one it is, so it leaves it alone. Update or remove it with apt."
        ),
        LeftAlone::UnknownOrigin(UnknownOrigin::NoAnswer) => format!(
            "{app} is installed as a system package, but apt didn't say where it came from, so Sh*ftAnything leaves it alone. Try again, or update or remove it with apt."
        ),
    }
}

fn managed_elsewhere_with(app: &CraftApp, installed: &Installed, uninstall: bool, repo_fn: impl Fn(&str) -> Option<String>) -> Option<String> {
    if matches!(installed.source, InstallSource::Deb | InstallSource::Rpm)
        && let Some(why) = &installed.left_alone
    {
        return Some(left_alone_message(app.name, why));
    }
    #[cfg(target_os = "linux")]
    if app.id == artcraft_launcher_core::curated::NAPS2.id
        && (installed.source != InstallSource::Flatpak
            || installed.installation.as_deref() != Some("user")
            || installed.externally_managed
            || installed.package.as_deref() != Some(artcraft_launcher_core::curated::NAPS2_LINUX_FLATPAK_ID))
    {
        return Some("NAPS2 was installed outside the launcher. Manage that copy the way it was installed.".into());
    }
    match installed.source {
        InstallSource::Pacman if !uninstall && !is_release_arch_package(app, installed) => {
            let pkg = installed.package.clone().unwrap_or_else(|| app.id.to_string());
            Some(pacman_update_hint(app, &pkg, repo_fn(&pkg).as_deref()))
        }
        InstallSource::Flatpak if !uninstall && installed.externally_managed => {
            let default_id = app.bundle_id();
            let pkg = installed.package.as_deref().unwrap_or(&default_id);
            let scope = crate::packages::flatpak_scope(installed.installation.as_deref());
            Some(format!("{} was installed from a Flatpak repository. Update it with flatpak update {scope} {pkg}", app.name))
        }
        InstallSource::Binary => Some(format!("{} was installed outside the launcher. Update or remove it the way it was installed.", app.name)),
        _ => None,
    }
}

/// How to update an Arch package the launcher doesn't own: `repo` is the sync repository it
/// comes from, or `None` for a foreign (AUR) package.
fn pacman_update_hint(app: &CraftApp, pkg: &str, repo: Option<&str>) -> String {
    let helper = ["paru", "yay"].into_iter().find(|h| which(h).is_some());
    let cmd = match helper {
        Some(h) => format!("{h} -S {pkg}"),
        None => format!("your AUR helper (for example: yay -S {pkg})"),
    };
    if let Some(repo) = repo {
        return format!("{} was installed from the {repo} repository or the AUR ({pkg}). Update it with {cmd} or sudo pacman -Syu", app.name);
    }
    format!("{} was installed from the AUR ({pkg}). Update it with {cmd}", app.name)
}

/// The sync repository (`extra`, `omarchy`, ...) that carries the installed package `pkg`, or
/// `None` when no configured repository does (an AUR or locally built package) or pacman can't
/// be asked.
fn pacman_repo(pkg: &str) -> Option<String> {
    #[cfg(target_os = "linux")]
    if !crate::detect::linux::has_pacman_db() {
        return None;
    }
    let pacman = which("pacman")?;
    let t = std::time::Duration::from_secs(5);
    // For packages carried by a configured sync repository, ask pacman -Si which repo carries it.
    // pacman translates its field names; the C locale keeps "Repository" parseable.
    let mut si = process::command(&pacman);
    si.args(["-Si", "--", pkg]).env("LC_ALL", "C");
    let out = process::run_command(si, "pacman", t).ok()?;
    parse_pacman_repo(&out)
}

/// The `Repository` field of `pacman -Si` output (the first one, when several repos carry it:
/// that is the one pacman installs from).
fn parse_pacman_repo(si: &str) -> Option<String> {
    si.lines().find_map(|l| {
        let (key, value) = l.split_once(':')?;
        (key.trim() == "Repository").then(|| value.trim().to_string()).filter(|r| !r.is_empty())
    })
}

#[cfg(target_os = "macos")]
fn owns_mac_pkg_copy(record: Option<&Record>, path: &Path) -> bool {
    record.is_some_and(|record| record.kind == PackageKind::MacPkg && record.path == path)
}

/// Removes an installed copy. `phase` hears when the removal has to wait for another install;
/// `stop` cancels it while it waits.
pub fn uninstall(
    app: &CraftApp,
    installed: &Installed,
    record: Option<&Record>,
    paths: &Paths,
    stop: &Stop,
    phase: &mut dyn FnMut(JobPhase),
) -> Result<(), String> {
    let _ = (record, stop, &phase, paths);
    let path = PathBuf::from(&installed.location);
    #[cfg(target_os = "macos")]
    if app.mac_package_kind() == PackageKind::MacPkg && !owns_mac_pkg_copy(record, &path) {
        return Err(format!("{} was installed outside the launcher. Manage that copy the way it was installed.", app.name));
    }
    if let Some(msg) = managed_elsewhere(app, installed, true) {
        return Err(msg);
    }
    #[cfg(target_os = "linux")]
    stop_own_service(app, &path)?;
    if matches!(installed.source, InstallSource::MacApp | InstallSource::Msi | InstallSource::AppImage | InstallSource::Launcher)
        && is_app_running(app, &path)
    {
        return Err(format!("{} is running. Quit it, then try again.", app.name));
    }
    match installed.source {
        #[cfg(windows)]
        InstallSource::Launcher if record.is_some() && crate::windows_generic::installed_here(app, paths) => crate::windows_generic::remove(
            app,
            record.ok_or("the launcher has no record of these files")?,
            paths,
            &crate::windows_generic::RealSystem,
        ),
        #[cfg(windows)]
        InstallSource::Launcher if record.is_some_and(|r| r.kind == PackageKind::PortableZip) => {
            crate::portable::remove(app, record.ok_or("the launcher has no record of these files")?)
        }
        #[cfg(windows)]
        InstallSource::Launcher if record.is_some_and(|r| r.kind == PackageKind::SetupExe) => crate::setup_exe::remove(
            app,
            record.ok_or("the launcher has no record of these files")?,
            paths,
            crate::setup_exe::launcher_is_elevated(),
            &crate::setup_exe::run_program,
        ),
        #[cfg(windows)]
        InstallSource::Msi => windows::uninstall_msi(app, stop, phase),
        #[cfg(target_os = "macos")]
        InstallSource::MacApp | InstallSource::Launcher => {
            macos::move_to_trash(&path)?;
            // A package install records the companions it put beside the app: they leave with it,
            // so a reinstall never mistakes them for someone else's files.
            if let Some(files) = record.filter(|record| record.kind == PackageKind::MacPkg).map(|record| record.files.iter()) {
                for file in files {
                    if std::fs::symlink_metadata(file).is_ok() {
                        macos::move_to_trash(file)?;
                    }
                }
            }
            Ok(())
        }
        #[cfg(target_os = "linux")]
        InstallSource::Deb | InstallSource::Rpm | InstallSource::Pacman | InstallSource::Flatpak => {
            linux::remove_package(app, installed, stop, phase)
        }
        #[cfg(target_os = "freebsd")]
        InstallSource::Launcher => match record {
            Some(r) => freebsd::remove_files(app.id, &r.files, r.needs_root),
            None => Err("the launcher has no record of these files".into()),
        },
        #[cfg(target_os = "linux")]
        InstallSource::AppImage => remove_appimage(app, &path, record),
        // A tarball the launcher unpacked into its own folder: take the tree out and leave the
        // app's settings (`home/`) alone, so a reinstall finds its projects where they were.
        #[cfg(target_os = "linux")]
        InstallSource::Launcher if record.is_some_and(|r| r.kind == PackageKind::TarGz) => linux::remove_tree(app, paths, record),
        // A folder unpacked from a reviewed .tar.xz: everything goes except the settings files.
        #[cfg(target_os = "linux")]
        InstallSource::Launcher if record.is_some_and(|r| matches!(r.kind, PackageKind::TarXz | PackageKind::TarGzFolder)) => {
            match artcraft_launcher_core::pending::archive_layout(app.id) {
                // A program's key is part of its data (`data/`): the removal leaves it with the data.
                Some(layout) => archive_tree::remove(app, layout, paths).map(|()| linux::unintegrate(app, &path, record)),
                None => Err("the launcher has no recipe for this archive".into()),
            }
        }
        #[cfg(target_os = "linux")]
        InstallSource::Launcher if record.is_some_and(|r| r.kind == PackageKind::LinuxExecutable) => remove_receipted_binary(app, &path, record),
        #[cfg(target_os = "linux")]
        InstallSource::Launcher => remove_appimage(app, &path, record),
        other => Err(format!("{} can't be removed from here", other.label())),
    }
}

/// Deletes an AppImage, the menu entry and icon the launcher wrote for it, and the menu entry
/// the app may have written for itself on first run.
#[cfg(target_os = "linux")]
fn remove_appimage(app: &CraftApp, path: &Path, record: Option<&Record>) -> Result<(), String> {
    if path.extension().is_none_or(|e| !e.eq_ignore_ascii_case("AppImage")) || !path.is_file() {
        return Err(format!("{} isn't an AppImage, so it was left alone", path.display()));
    }
    // AppImages found elsewhere (Gear Lever's ~/AppImages, ~/.local/bin) are the user's own:
    // remove only the launcher's folder or a copy the launcher recorded installing.
    let ours =
        path.parent().is_some_and(|dir| crate::detect::linux::appimage_dir().is_some_and(|own| own == dir)) || record.is_some_and(|r| r.path == path);
    if !ours {
        return Err(format!("{} wasn't installed by the launcher. Remove it the way it was added.", path.display()));
    }
    std::fs::remove_file(path).map_err(|e| format!("couldn't remove {} ({e})", path.display()))?;
    linux::unintegrate(app, path, record);
    Ok(())
}

/// Remove only the recorded, reviewed executable, never another file or a symbolic link.
#[cfg(target_os = "linux")]
fn remove_receipted_binary(app: &CraftApp, path: &Path, record: Option<&Record>) -> Result<(), String> {
    let reviewed = artcraft_launcher_core::linux_lot::recipe_of(app.id, app.repo).is_some_and(|recipe| recipe.kind == PackageKind::LinuxExecutable)
        && artcraft_launcher_core::linux_lot::receipts_of(app.id).any(|receipt| path.file_name().is_some_and(|name| name == receipt.name.as_str()));
    let owned = record.is_some_and(|r| r.kind == PackageKind::LinuxExecutable && r.path == path);
    if !reviewed || !owned || !path.is_absolute() || !std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file()) {
        return Err("the recorded executable is missing or is not the reviewed file".into());
    }
    std::fs::remove_file(path).map_err(|e| format!("couldn't remove {} ({e})", path.display()))?;
    linux::unintegrate(app, path, record);
    Ok(())
}

/// Starts an installed app with `args` (the user's launch flags) on its command line. On Linux
/// this waits through the app's first seconds and fails if it closes with an error in them (see
/// [`process::start_desktop_app`]), so call it off the UI thread.
pub fn launch(app: &CraftApp, installed: &Installed, paths: &Paths, args: &[String]) -> Result<(), String> {
    let path = Path::new(&installed.location);
    let log = paths.launch_log(app.id);
    // Every app is told where the shared version-choice file is (see `craft_update::pins`), so
    // it finds it even when its own data folder points elsewhere: a redirected home, a sandbox,
    // or a launcher whose data folder moved.
    let pins = craft_update::pins::Pins::default_path();
    let env: Vec<(&str, &std::ffi::OsStr)> = pins.iter().map(|p| (craft_update::pins::PATH_ENV, p.as_os_str())).collect();
    match installed.source {
        InstallSource::Flatpak => {
            let mut cmd = process::flatpak_command();
            cmd.arg("run");
            cmd.args(process::env_args(&env));
            // The id detection found it under, which may be one of the app's older ones.
            cmd.arg(installed.package.clone().unwrap_or_else(|| app.bundle_id()));
            // After the app's id: flags before it would go to `flatpak run` itself.
            cmd.args(args);
            process::start_desktop_app(cmd, &log)
        }
        // Normal Launch Services uses the user's home. An explicitly isolated CF profile is
        // forwarded by open_app and fails closed if this host cannot accept --env.
        InstallSource::MacApp => process::open_app(path, args),
        // A tarball the launcher unpacked into its own folder: run it here, against its own
        // home, rather than on the host through `flatpak-spawn` (which is what `launch_binary`
        // would do inside the sandbox). Its settings then land beside it instead of in the
        // launcher's or the host's home folder.
        #[cfg(target_os = "linux")]
        InstallSource::Launcher if path.starts_with(paths.apps()) => {
            let mut cmd = process::command(path);
            // A program without a window: the recipe's arguments always stay (after the user's, who can't change the address
            // or the data folder), it only starts as the user and on a free port, and it is stopped when the check fails.
            let service = artcraft_launcher_core::archivi_linux::recipe_of(app.id, app.repo).and_then(|recipe| recipe.service.as_ref());
            match service {
                Some(service) => {
                    cmd.args(service.command_line(args)?);
                    cmd.envs(service.env.iter().copied());
                }
                None => {
                    cmd.args(args);
                }
            }
            // An app folder from a reviewed archive keeps its settings inside itself and runs with
            // the user's home, as its menu entry does: a home inside the folder would be replaced
            // by the next update, with whatever the app saved there.
            if artcraft_launcher_core::pending::archive_layout(app.id).is_none() {
                let home = paths.app_home(app.id);
                prepare_home(&home);
                for (name, value) in home_env(&home) {
                    cmd.env(name, value);
                }
            }
            // Its data folder may point inside its own home, so this is how it finds the real
            // version-choice file.
            cmd.envs(env.iter().copied());
            if let Some(dir) = path.parent() {
                cmd.current_dir(dir);
            }
            match (service, path.parent()) {
                (Some(service), Some(folder)) => {
                    if let Some(recipe) = artcraft_launcher_core::archivi_linux::recipe_of(app.id, app.repo) {
                        archivi_gz::make_user_folders(folder, &recipe.layout)?;
                        // A key of this installation goes to the program through its environment, not its arguments.
                        for (name, value) in archivi_gz::secret_values(folder, recipe)? {
                            cmd.env(name, value);
                        }
                    }
                    servizio::start(app.id, folder, cmd, service, &log, std::time::Duration::from_secs(90))
                }
                _ => process::start_desktop_app(cmd, &log),
            }
        }
        _ if cfg!(target_os = "macos") && path.extension().is_some_and(|e| e == "app") => process::open_app(path, args),
        _ => {
            if !is_resolved_location(path) {
                if cfg!(windows) && installed.source == InstallSource::Msi && path.components().count() < 2 {
                    return Err(format!(
                        "{} is registered with Windows, but the launcher can't find where it put the program. Reinstall it from here.",
                        app.name
                    ));
                }
                return Err(format!("{} isn't where it was installed ({})", app.name, path.display()));
            }
            if let Some(flag) = crate::desktop_entry::appimage_runtime_flag(app, path)
                && args.first().is_none_or(|arg| arg != flag)
            {
                let args: Vec<String> = std::iter::once(flag.to_owned()).chain(args.iter().cloned()).collect();
                process::start_desktop_app(process::binary_command(path, &args, &env), &log)
            } else {
                process::start_desktop_app(process::binary_command(path, args, &env), &log)
            }
        }
    }
    .map_err(|e| format!("Couldn't open {}: {e}", app.name))
}

/// Whether `location` names a program that is really there. Only a full path counts: detection
/// stores the bare app name (`WordCraft`) when it can't find the exe, and `exists()` on that
/// looks in the launcher's working folder, which is its own install folder. With the apps in a
/// custom folder beside the launcher, a folder of that name is there, so the bare name would be
/// passed to spawn and fail with "program not found" instead of asking for a reinstall.
fn is_resolved_location(location: &Path) -> bool {
    location.is_absolute() && location.exists()
}

/// The environment a Craft App unpacked by the launcher runs with: its own `HOME` and the XDG
/// base directories inside it. Apps read their settings from these, so everything they keep
/// (settings, projects, caches) stays in that one folder.
#[cfg(target_os = "linux")]
fn home_env(home: &Path) -> [(&'static str, PathBuf); 5] {
    [
        ("HOME", home.to_path_buf()),
        ("XDG_CONFIG_HOME", home.join(".config")),
        ("XDG_DATA_HOME", home.join(".local/share")),
        ("XDG_CACHE_HOME", home.join(".cache")),
        ("XDG_STATE_HOME", home.join(".local/state")),
    ]
}

/// Creates the folders an app unpacked by the launcher expects to find, and links the host's
/// `~/.vst3` and `~/.clap` (SoundCraft's plugin folders) in when they exist, so an app running
/// inside the sandbox still sees the plugins installed on the host. Every failure here is
/// ignored: the app is worth starting even if its home is not quite ready.
#[cfg(target_os = "linux")]
fn prepare_home(home: &Path) {
    for (_, dir) in home_env(home).iter().skip(1) {
        let _ = std::fs::create_dir_all(dir);
    }
    let Some(real) = dirs::home_dir() else { return };
    if real == home {
        return;
    }
    for name in [".vst3", ".clap"] {
        let link = home.join(name);
        if link.symlink_metadata().is_ok() {
            continue;
        }
        if real.join(name).is_dir() {
            let _ = std::os::unix::fs::symlink(real.join(name), link);
        }
    }
}

/// A new folder of our own inside `dir`, removed when dropped: a predictable name there may be
/// the user's.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn staging_dir(dir: &Path) -> Result<tempfile::TempDir, String> {
    tempfile::Builder::new()
        .prefix(".artcraft-launcher-")
        .tempdir_in(dir)
        .map_err(|e| format!("couldn't create a staging folder in {} ({e})", dir.display()))
}

/// Moves `staged` into place at `dest`, keeping the old copy until the new one is there.
#[allow(dead_code)]
fn swap_into_place(staged: &Path, dest: &Path) -> Result<(), String> {
    swap_into_place_via(staged, dest, |from, to| std::fs::rename(from, to))
}

/// What `install_pkg_companions` put beside the app: the installed paths, the old copies kept
/// until the whole install succeeds, and the paths it created from nothing. `commit` drops the
/// old copies; `rollback` brings them back and removes what did not exist before. Either consumes
/// the install, so a backup is never silently dropped while the new copy stays.
#[cfg(any(target_os = "macos", all(test, target_family = "unix")))]
#[derive(Debug)]
struct CompanionInstall {
    installed: Vec<PathBuf>,
    backups: Vec<(PathBuf, tempfile::TempDir)>,
    fresh: Vec<PathBuf>,
    rename: fn(&Path, &Path) -> Result<(), String>,
}

/// `std::fs::rename` with the error as text: the rename seam `install_pkg_companions` tests
/// inject failures through, so a backup, a move or a restore can fail on purpose.
#[cfg(any(target_os = "macos", all(test, target_family = "unix")))]
fn rename_fs(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::rename(from, to).map_err(|error| error.to_string())
}

/// Stops the install with `message` after bringing back every companion the swap phase already
/// replaced: a backup, move-aside or placement failure must never leave new copies behind
/// while the old ones are deleted.
#[cfg(any(target_os = "macos", all(test, target_family = "unix")))]
fn fail_with_rollback(
    message: String,
    backups: Vec<(PathBuf, tempfile::TempDir)>,
    fresh: Vec<PathBuf>,
    rename: fn(&Path, &Path) -> Result<(), String>,
) -> Result<CompanionInstall, String> {
    let failed = CompanionInstall { installed: Vec::new(), backups, fresh, rename };
    if let Err(why) = failed.rollback() {
        return Err(format!("{message}; {why}"));
    }
    Err(message)
}

#[cfg(any(target_os = "macos", all(test, target_family = "unix")))]
impl CompanionInstall {
    fn commit(self) -> Vec<PathBuf> {
        self.installed
    }

    fn rollback(self) -> Result<(), String> {
        let CompanionInstall { installed: _, backups, fresh, rename } = self;
        let mut kept = Vec::new();
        for (dest, backup) in backups {
            let old = backup.path().join("old");
            // A replaced folder still sits where the old one goes back: renaming over a
            // non-empty folder fails, so the new copy (the swap just put it there) leaves
            // first. Files rename over at once.
            let dest_is_dir = matches!(std::fs::symlink_metadata(&dest), Ok(kind) if kind.file_type().is_dir());
            if dest_is_dir && let Err(error) = std::fs::remove_dir_all(&dest) {
                let saved = backup.keep();
                kept.push(format!("{} ({error}; the previous copy was kept at {})", dest.display(), saved.display()));
                continue;
            }
            if let Err(error) = rename(&old, &dest) {
                let saved = backup.keep();
                kept.push(format!("{} ({error}; the previous copy was kept at {})", dest.display(), saved.display()));
            }
        }
        let mut stayed = Vec::new();
        for dest in &fresh {
            if let Err(error) = std::fs::remove_file(dest).or_else(|_| std::fs::remove_dir_all(dest)) {
                stayed.push(format!("{} ({error})", dest.display()));
            }
        }
        if kept.is_empty() && stayed.is_empty() {
            return Ok(());
        }
        kept.extend(stayed);
        Err(format!("the previous companions couldn't be restored: {}", kept.join(", ")))
    }
}

/// Installs every payload's companions beside the app: all the check approved, from the app's
/// payload and the others, so an app that needs them works. Nothing is written over a file the
/// launcher didn't put there: an existing entry must be in the previous record's files, even on
/// an update, or the install stops before touching anything. Every companion is staged first, so
/// a failed copy places nothing; the swaps keep their backups until the caller commits, so a
/// later failure rolls every companion back. `copy` is `ditto` on a Mac; tests pass their own.
/// Lives here, not in the macOS-only module, so the behaviour is checked on every Unix system;
/// gated like `app_pkg` itself.
#[cfg(any(target_os = "macos", all(test, target_family = "unix")))]
fn install_pkg_companions(
    components: &[app_pkg::Component],
    home: &Path,
    app_dir: &Path,
    dir: &Path,
    previous: Option<&Record>,
    copy: impl Fn(&Path, &Path) -> Result<(), String>,
    rename: fn(&Path, &Path) -> Result<(), String>,
) -> Result<CompanionInstall, String> {
    let ours = |dest: &Path| previous.is_some_and(|record| record.files.iter().any(|file| file == dest));
    let mut planned = Vec::new();
    for src in app_pkg::payload_companions_all(components, home, app_dir)? {
        let name = src.file_name().ok_or("unusual characters in a package path")?;
        let dest = dir.join(name);
        if std::fs::symlink_metadata(&dest).is_ok() && !ours(&dest) {
            return Err(format!("{} already exists and wasn't installed by ArtCraft Launcher", dest.display()));
        }
        planned.push((name.to_os_string(), src, dest));
    }
    let mut staged = Vec::new();
    for (name, src, dest) in planned {
        let staging = staging_dir(dir)?;
        let staged_path = staging.path().join(&name);
        copy(&src, &staged_path)?;
        staged.push((dest, staging, staged_path));
    }
    let mut installed = Vec::new();
    let mut backups = Vec::new();
    let mut fresh = Vec::new();
    for (dest, staging, staged_path) in staged {
        if std::fs::symlink_metadata(&dest).is_ok() {
            let backup = match tempfile::Builder::new().prefix(".artcraft-launcher-backup-").tempdir_in(dir) {
                Ok(backup) => backup,
                Err(error) => {
                    return fail_with_rollback(format!("couldn't create a backup folder in {} ({error})", dir.display()), backups, fresh, rename);
                }
            };
            if let Err(error) = rename(&dest, &backup.path().join("old")) {
                return fail_with_rollback(format!("couldn't move the old copy aside ({error})"), backups, fresh, rename);
            }
            backups.push((dest.clone(), backup));
        } else {
            fresh.push(dest.clone());
        }
        if let Err(error) = rename(&staged_path, &dest) {
            drop(staging);
            return fail_with_rollback(format!("couldn't put {} in place ({error})", dest.display()), backups, fresh, rename);
        }
        installed.push(dest);
    }
    Ok(CompanionInstall { installed, backups, fresh, rename })
}

fn swap_into_place_via(staged: &Path, dest: &Path, rename: impl Fn(&Path, &Path) -> std::io::Result<()>) -> Result<(), String> {
    // Reserve a directory of our own beside the destination. A predictable sibling such as
    // `app.old` may be a user's backup, and must never be removed or overwritten.
    let backup = if dest.exists() {
        let parent = dest.parent().ok_or("the installed app has no parent folder")?;
        let backup = tempfile::Builder::new()
            .prefix(".artcraft-launcher-backup-")
            .tempdir_in(parent)
            .map_err(|e| format!("couldn't create a backup folder in {} ({e})", parent.display()))?;
        rename(dest, &backup.path().join("old")).map_err(|e| format!("couldn't move the old copy aside ({e})"))?;
        Some(backup)
    } else {
        None
    };
    if let Err(e) = rename(staged, dest) {
        if let Some(backup) = backup
            && let Err(restore) = rename(&backup.path().join("old"), dest)
        {
            // A failed rollback must not let TempDir's cleanup delete the only old copy.
            let saved = backup.keep().join("old");
            return Err(format!(
                "couldn't put the new copy in place ({e}); couldn't restore the old copy ({restore}); it was kept at {}",
                saved.display()
            ));
        }
        return Err(format!("couldn't put the new copy in place ({e})"));
    }
    Ok(())
}

/// After unpacking an archive into `dir`: its single top-level folder, if it has one.
#[allow(dead_code)]
fn single_top_folder(dir: &Path) -> Result<PathBuf, String> {
    let entries: Vec<_> = std::fs::read_dir(dir).map_err(|e| e.to_string())?.flatten().collect();
    match entries.as_slice() {
        [only] if only.file_type().is_ok_and(|ft| ft.is_dir() && !ft.is_symlink()) => Ok(only.path()),
        _ => Ok(dir.to_path_buf()),
    }
}

/// The app binary inside an unpacked archive: `bin/<id>`, `<id>` or `<id>.exe`.
#[allow(dead_code)]
fn find_binary(root: &Path, app: &CraftApp) -> Option<PathBuf> {
    let exe = if cfg!(windows) { format!("{}.exe", app.id) } else { app.id.to_string() };
    [root.join("bin").join(&exe), root.join(&exe)].into_iter().find(|p| p.is_file())
}

/// Finds a program on `PATH`.
#[allow(dead_code)]
fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(name)).find(|p| p.is_file())
}

/// The root-owned directories that programs run as root come from. `pkexec` looks a bare program
/// name up on the caller's `PATH`, so it is always handed an absolute path from one of these.
#[cfg(target_os = "linux")]
const SYSTEM_BIN_DIRS: [&str; 4] = ["/usr/bin", "/bin", "/usr/sbin", "/sbin"];
/// FreeBSD's packages, polkit's `pkexec` among them, install under `/usr/local`.
#[cfg(target_os = "freebsd")]
const SYSTEM_BIN_DIRS: [&str; 6] = ["/usr/bin", "/bin", "/usr/sbin", "/sbin", "/usr/local/bin", "/usr/local/sbin"];

/// `name` in the first of `dirs` that has it.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn find_in(dirs: &[impl AsRef<Path>], name: &std::ffi::OsStr) -> Option<PathBuf> {
    dirs.iter().map(|d| d.as_ref().join(name)).find(|p| p.is_file())
}

/// `args` with its program as an absolute path: a bare name is looked up in `dirs`.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn with_absolute_program(dirs: &[impl AsRef<Path>], args: &[&std::ffi::OsStr]) -> Result<Vec<std::ffi::OsString>, String> {
    let (program, rest) = args.split_first().ok_or("there is no command to run")?;
    let path = Path::new(program);
    let program = if path.is_absolute() {
        path.to_path_buf()
    } else if path.file_name() == Some(*program) {
        find_in(dirs, program).ok_or_else(|| format!("{} isn't installed", path.display()))?
    } else {
        return Err(format!("{} isn't a program name", path.display()));
    };
    Ok(std::iter::once(program.into_os_string()).chain(rest.iter().map(|a| a.to_os_string())).collect())
}

/// polkit's `pkexec`, from the same directories as the programs it runs.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn pkexec() -> Option<PathBuf> {
    find_in(&SYSTEM_BIN_DIRS, std::ffi::OsStr::new("pkexec"))
}

/// Runs a command as root through polkit (`pkexec`), which shows the desktop's password prompt.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn run_as_root(args: &[&std::ffi::OsStr]) -> Result<(), String> {
    let args = with_absolute_program(&SYSTEM_BIN_DIRS, args)?;
    let pkexec = pkexec().ok_or("installing system-wide needs polkit (pkexec), which isn't installed")?;
    let status = process::command(pkexec).args(&args).status().map_err(|e| format!("couldn't ask for permission ({e})"))?;
    root_outcome(status.code())
}

/// What `pkexec`'s exit code says about the command it ran.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn root_outcome(code: Option<i32>) -> Result<(), String> {
    match code {
        Some(0) => Ok(()),
        // pkexec: 126 = the password prompt was dismissed.
        Some(126) => Err("cancelled".into()),
        // pkexec: 127 = not authorized, no authentication agent, or another pkexec error.
        Some(127) => Err("the system installer stopped with error 127 (usually refused permission or no polkit authentication agent)".into()),
        Some(c) => Err(format!("the system installer stopped with error {c}")),
        None => Err("the system installer was interrupted".into()),
    }
}

/// How the error of an installer call shared by several apps ends (see `linux::shared_outcome`).
const SHARED_CALL: &str = "apps together. Try them one at a time.";

/// Whether an install failed in one installer call shared with other apps (Linux packages
/// installed together). Such a call can fail after it has installed some of its apps; any other
/// failure is the app's own.
pub fn failed_in_shared_call(error: &str) -> bool {
    cfg!(target_os = "linux") && error.ends_with(SHARED_CALL)
}

/// Apps download one at a time, in the order they are on screen; the others wait their turn here.
pub static DOWNLOADS: crate::downloads::Downloads = crate::downloads::Downloads::new();

/// The system's installer runs one job at a time; the others wait their turn here. The backend
/// starts each batch of installs (an "update all") with [`Queue::gather`] on it.
#[cfg(any(target_os = "linux", windows))]
pub(crate) static INSTALLER: crate::queue::Queue = crate::queue::Queue::new();

/// For [`INSTALLER`]: reports [`JobPhase::Waiting`] while a job waits, then `working` again.
#[cfg(any(target_os = "linux", windows))]
fn turn<'a>(phase: &'a mut dyn FnMut(JobPhase), working: JobPhase) -> impl FnMut(bool) + 'a {
    move |waiting| phase(if waiting { JobPhase::Waiting } else { working })
}

/// For [`INSTALLER`]: whether the user cancelled the job while it waits.
#[cfg(any(target_os = "linux", windows))]
fn cancelled(stop: &Stop) -> impl Fn() -> bool + '_ {
    || stop.check().is_err_and(|e| e == artcraft_launcher_core::protocol::CANCELLED)
}

#[cfg(target_os = "linux")]
pub(crate) mod linux {
    use std::ffi::{OsStr, OsString};
    use std::os::unix::fs::PermissionsExt;

    use artcraft_launcher_core::distro;
    use artcraft_launcher_core::protocol::CANCELLED;

    use super::{
        CraftApp, INSTALLER, InstallSource, Installed, JobPhase, PackageKind, Path, PathBuf, Paths, Record, SHARED_CALL, SYSTEM_BIN_DIRS, Stop,
        cancelled, find_in, pkexec, process, run_as_root, swap_into_place, tree, turn,
    };

    /// apt waits this long for another package tool (a software centre, automatic updates) to
    /// let go of its lock, instead of failing at once.
    const APT_WAITS: &str = "DPkg::Lock::Timeout=60";

    /// A package tool that root commands can run, from the same directories `run_as_root` uses.
    fn system_tool(name: &str) -> Option<PathBuf> {
        find_in(&SYSTEM_BIN_DIRS, OsStr::new(name))
    }

    /// Where commands that need root go: the installer's queue, then `pkexec`.
    pub struct Root<'a> {
        pub queue: &'a crate::queue::Queue,
        pub run: &'a (dyn Fn(&[&OsStr]) -> Result<(), String> + Sync),
    }

    const SYSTEM: Root<'static> = Root { queue: &INSTALLER, run: &run_as_root };

    /// Runs `command target` as root. Jobs waiting for the same command go into one call
    /// (`apt-get install a.deb b.deb`), so the password is asked for once; a job with a `batch`
    /// also waits for the rest of that batch first, so the call covers all of them.
    fn as_root(
        root: &Root<'_>,
        command: &[&str],
        target: &OsStr,
        batch: Option<crate::queue::Gather>,
        stop: &Stop,
        phase: &mut dyn FnMut(JobPhase),
        working: JobPhase,
    ) -> Result<(), String> {
        let command = command.iter().map(OsString::from).collect();
        root.queue.batched_when(batch, command, target.to_os_string(), &cancelled(stop), &mut turn(phase, working), &|command, targets| {
            let args: Vec<&OsStr> = command.iter().chain(targets).map(OsString::as_os_str).collect();
            let outcome = shared_outcome((root.run)(&args), targets.len());
            vec![outcome; targets.len()]
        })
    }

    /// What one call's result means for each of the `count` apps it handled: a failure can't be
    /// pinned on one of them, and trying each again by itself would ask for the password each time.
    pub fn shared_outcome(result: Result<(), String>, count: usize) -> Result<(), String> {
        match result {
            Err(e) if count > 1 && e != CANCELLED => Err(format!("{e} while handling {count} {SHARED_CALL}")),
            other => other,
        }
    }

    /// The command that installs (or upgrades) a downloaded system package.
    pub fn install_command(kind: PackageKind) -> Option<&'static [&'static str]> {
        match kind {
            // apt resolves dependencies and records the package like any other.
            PackageKind::Deb => Some(&["apt-get", "-o", APT_WAITS, "install", "-y", "--allow-downgrades"]),
            PackageKind::Rpm if system_tool("dnf").is_some() => Some(&["dnf", "install", "-y"]),
            PackageKind::Rpm if system_tool("zypper").is_some() => Some(&["zypper", "--non-interactive", "install", "--allow-unsigned-rpm"]),
            PackageKind::Rpm => Some(&["rpm", "-U", "--replacepkgs"]),
            PackageKind::ArchPkg => Some(&["pacman", "-U", "--noconfirm"]),
            _ => None,
        }
    }

    /// Fedora Atomic (Silverblue, Kinoite, Bazzite…): rpm-ostree manages the root filesystem and
    /// `dnf install` of a local package is refused (Bazzite wraps `/usr/bin/dnf` to say so).
    fn immutable_ostree() -> bool {
        Path::new("/run/ostree-booted").exists()
    }

    /// What this system can install, ordered with the best default first.
    ///
    /// The default package format aligns with how the user installed the launcher itself:
    /// - Running as a Flatpak: prefers Flatpak (per-user, desktop integration). When the host
    ///   has no usable Flatpak (none installed, or `flatpak-spawn` refused) it prefers the
    ///   release tarball instead, which the launcher unpacks and runs inside the sandbox; an
    ///   AppImage cannot mount there and a distro package needs root, so both are dead ends.
    /// - Running as an AppImage: prefers AppImage.
    /// - Otherwise (system install): prefers the distro's own package format (`.deb` on the
    ///   Debian family, `.rpm` on the Fedora, Red Hat and SUSE families, `.pkg.tar.zst` on Arch,
    ///   read from `os-release` rather than from whichever tools are on `PATH`), then Flatpak if
    ///   available, then AppImage.
    /// - Outside the sandbox, last: a reviewed `.tar.xz` app folder, which only Umi-OCR uses.
    pub fn available_kinds() -> Vec<PackageKind> {
        let flatpak = process::is_flatpak_available();
        let is_flatpak = process::in_sandbox();
        let is_appimage = std::env::var_os("APPIMAGE").is_some();
        let root = pkexec().is_some();
        let os = ["/etc/os-release", "/usr/lib/os-release"].iter().find_map(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        let native = distro::native_package(&distro::parse_os_release(&os));
        // An ostree system can't take .deb or .rpm installs, whatever os-release says.
        let root = root && !immutable_ostree();
        let can_deb = root && native == Some(PackageKind::Deb) && system_tool("apt-get").is_some() && system_tool("dpkg").is_some();
        let can_rpm = root && native == Some(PackageKind::Rpm) && system_tool("rpm").is_some();
        let can_arch = root && native == Some(PackageKind::ArchPkg) && system_tool("pacman").is_some() && crate::detect::linux::has_pacman_db();
        order_available_kinds(is_flatpak, is_appimage, flatpak, can_deb, can_rpm, can_arch)
    }

    pub(crate) fn order_available_kinds(
        is_flatpak: bool,
        is_appimage: bool,
        flatpak_available: bool,
        can_deb: bool,
        can_rpm: bool,
        can_arch: bool,
    ) -> Vec<PackageKind> {
        let mut kinds = Vec::new();
        if is_flatpak && flatpak_available {
            kinds.push(PackageKind::Flatpak);
        } else if is_flatpak {
            kinds.push(PackageKind::TarGz);
        } else if is_appimage {
            kinds.push(PackageKind::AppImage);
        }

        if can_deb {
            kinds.push(PackageKind::Deb);
        }
        if can_rpm {
            kinds.push(PackageKind::Rpm);
        }
        if can_arch {
            kinds.push(PackageKind::ArchPkg);
        }

        if flatpak_available && !kinds.contains(&PackageKind::Flatpak) {
            kinds.push(PackageKind::Flatpak);
        }
        // The tarball runs inside the sandbox, so it is only ever offered there.
        if is_flatpak && !kinds.contains(&PackageKind::TarGz) {
            kinds.push(PackageKind::TarGz);
        }
        if !kinds.contains(&PackageKind::AppImage) {
            kinds.push(PackageKind::AppImage);
        }
        // A reviewed app folder (`archive_tree`) runs on the host with the host's libraries, so it
        // is never offered inside the sandbox. Release selection picks it for no other app.
        if !is_flatpak {
            kinds.push(PackageKind::LinuxExecutable);
            kinds.push(PackageKind::TarXz);
            kinds.push(PackageKind::TarGzFolder);
        }
        kinds
    }

    /// Why the Debian package in `file` must not be installed over the package of the same name that is
    /// there now (#161), or `None`. The name comes from the file itself (`dpkg-deb -f`), not from the
    /// app's id, and the same decision as detection's is made with a fresh answer from apt.
    pub fn foreign_deb_refusal(app: &CraftApp, kind: PackageKind, file: &Path, owned: Option<&crate::manifest::OwnedPackage>) -> Option<String> {
        if kind != PackageKind::Deb {
            return None;
        }
        let t = std::time::Duration::from_secs(10);
        // A file whose package name can't be read is not installed: apt-get would take the file over whatever is there.
        let name =
            file.to_str().and_then(|file| crate::process::capture("dpkg-deb", &["-f", file, "Package"], t)).map(|text| text.trim().to_string());
        let Some(name) = name.filter(|name| !name.is_empty()) else {
            return Some(format!(
                "{} wasn't installed: the package file's name couldn't be read, so it can't be checked against what is installed.",
                app.name
            ));
        };
        let version = crate::detect::linux::installed_deb_version(&name)?;
        let asked = vec![name.clone()];
        let view = crate::packages::AptView::from_output(&asked, crate::detect::linux::ask_madison(&asked).as_deref());
        foreign_deb_refusal_with(app.name, &name, &version, &view, owned)
    }

    /// [`foreign_deb_refusal`] once the system has been asked.
    pub(crate) fn foreign_deb_refusal_with(
        app: &str,
        name: &str,
        installed_version: &str,
        view: &crate::packages::AptView,
        owned: Option<&crate::manifest::OwnedPackage>,
    ) -> Option<String> {
        let owned = owned.map(|copy| crate::packages::OwnedCopy { package: &copy.package, version: &copy.version });
        crate::packages::decide_origin(name, installed_version, view, owned).map(|why| super::left_alone_message(app, &why))
    }

    /// Installs (or upgrades) a downloaded package with the system's own tools.
    pub fn install_package(
        kind: PackageKind,
        file: &Path,
        installation: Option<&str>,
        batch: Option<crate::queue::Gather>,
        stop: &Stop,
        phase: &mut dyn FnMut(JobPhase),
    ) -> Result<(), String> {
        let missing: Option<String> = if kind == PackageKind::Deb && system_tool("apt-get").is_none() {
            Some("this system has no apt-get to install a Debian package with".into())
        } else if kind == PackageKind::ArchPkg && system_tool("pacman").is_none() {
            Some("this system has no pacman to install an Arch package with".into())
        } else if kind == PackageKind::Flatpak && !process::is_flatpak_available() {
            Some(crate::flatpak::missing_message())
        } else {
            None
        };
        if let Some(error) = missing {
            // This member never reaches the shared prompt: its place in the batch goes back at
            // once, so the rest don't wait for it (see [`Gather::leave`]).
            if let Some(gather) = batch {
                gather.leave();
            }
            return Err(error);
        }
        install_package_via(&SYSTEM, kind, file, installation, batch, stop, phase)
    }

    pub fn install_package_via(
        root: &Root<'_>,
        kind: PackageKind,
        file: &Path,
        installation: Option<&str>,
        batch: Option<crate::queue::Gather>,
        stop: &Stop,
        phase: &mut dyn FnMut(JobPhase),
    ) -> Result<(), String> {
        let f = file.as_os_str();
        if let Some(command) = install_command(kind) {
            return as_root(root, command, f, batch, stop, phase, JobPhase::Installing);
        }
        // This kind runs without the batch's shared prompt (Flatpak asks for itself, or not at
        // all): its place in the batch is given back right away.
        if let Some(gather) = batch {
            gather.leave();
        }
        match kind {
            PackageKind::Flatpak => {
                // A pre-existing bundle file keeps its recorded scope; only the
                // Flathub remote itself installs `--user` (see `UserFlatpak`).
                let scope = crate::packages::flatpak_bundle_scope(installation);
                if !process::is_flatpak_available() {
                    return Err(crate::flatpak::missing_message());
                }
                let install_one = || {
                    log::info!("executing flatpak install --reinstall --bundle for {}", file.display());
                    let output = process::flatpak_command()
                        .args(["install", &scope, "-y", "--noninteractive", "--reinstall", "--bundle"])
                        .arg(f)
                        .output()
                        .map_err(|_| crate::flatpak::missing_message())?;
                    if output.status.success() {
                        log::info!("flatpak install succeeded for {}", file.display());
                        Ok(())
                    } else {
                        let stderr = String::from_utf8_lossy(&output.stderr);
                        let err = stderr.trim();
                        let err = if err.is_empty() { String::from_utf8_lossy(&output.stdout).trim().to_string() } else { err.to_string() };
                        if err.is_empty() {
                            Err("Flatpak couldn't install the bundle (it needs the Flathub remote for its runtime)".into())
                        } else {
                            let clean_err = err.strip_prefix("error: ").or_else(|| err.strip_prefix("Error: ")).unwrap_or(&err);
                            Err(format!("Flatpak couldn't install the bundle: {clean_err}"))
                        }
                    }
                };
                root.queue.alone(&cancelled(stop), &mut turn(phase, JobPhase::Installing), install_one).unwrap_or(Err(CANCELLED.into()))
            }
            other => Err(format!("{} isn't a system package", other.label())),
        }
    }

    pub fn remove_package(app: &CraftApp, installed: &Installed, stop: &Stop, phase: &mut dyn FnMut(JobPhase)) -> Result<(), String> {
        let mut remove = |command: &[&str], package: &str| as_root(&SYSTEM, command, OsStr::new(package), None, stop, phase, JobPhase::Removing);
        let package = installed.package.as_deref().unwrap_or(app.id);
        match installed.source {
            // The package detected (photocraft, or ai.storyteller.photocraft).
            InstallSource::Deb if system_tool("apt-get").is_some() => remove(&["apt-get", "-o", APT_WAITS, "remove", "-y"], package),
            InstallSource::Deb => remove(&["dpkg", "-r"], package),
            InstallSource::Rpm => {
                if system_tool("dnf").is_some() {
                    remove(&["dnf", "remove", "-y"], package)
                } else {
                    remove(&["rpm", "-e"], package)
                }
            }
            // The package detected (photocraft, photocraft-bin or photocraft-git).
            InstallSource::Pacman => remove(&["pacman", "-R", "--noconfirm"], package),
            InstallSource::Flatpak => {
                // Flathub removals are always per-user: never root, sudo, polkit or --system.
                if !process::is_flatpak_available() {
                    return Err(crate::flatpak::missing_message());
                }
                let id = installed.package.clone().unwrap_or_else(|| app.bundle_id());
                match process::flatpak_command().args(["uninstall", "--user", "-y", "--noninteractive", &id]).status() {
                    Ok(status) if status.success() => Ok(()),
                    Ok(_) => Err(format!("couldn't uninstall the user Flatpak {id}")),
                    Err(_) => Err(crate::flatpak::missing_message()),
                }
            }
            other => Err(format!("{} isn't a system package", other.label())),
        }
    }

    /// Configure signature verification for a bundle-created ArtCraft OCI origin.
    pub fn configure_bundle_lookaside(app: &CraftApp, installation: Option<&str>) {
        let scope = crate::packages::flatpak_bundle_scope(installation);
        let id = app.bundle_id();
        let Some(origin) = process::capture_flatpak(&["info", &scope, "--show-origin", &id], std::time::Duration::from_secs(10)) else { return };
        let origin = origin.trim();
        if !origin.ends_with("-origin") {
            return;
        }
        let Some(remotes) =
            process::capture_flatpak(&["remotes", &scope, "--show-disabled", "--columns=name,url"], std::time::Duration::from_secs(10))
        else {
            return;
        };
        if !crate::packages::is_artcraft_remote(origin, &remotes) {
            return;
        }
        let lookaside = format!("--signature-lookaside={}", crate::packages::ARTCRAFT_SIGNATURE_LOOKASIDE);
        if process::capture_flatpak(&["remote-modify", &scope, &lookaside, origin], std::time::Duration::from_secs(10)).is_none() {
            log::warn!("Could not configure the Flatpak signature lookaside for {origin}");
        }
    }

    /// Updates an installed Flatpak from its remote repository (such as FlatPark).
    pub fn update_flatpak_app(
        app: &CraftApp,
        id: &str,
        installation: Option<&str>,
        origin: Option<&str>,
        stop: &Stop,
        phase: &mut dyn FnMut(JobPhase),
    ) -> Result<(), String> {
        phase(JobPhase::Installing);
        stop.check()?;
        if !process::is_flatpak_available() {
            return Err(crate::flatpak::missing_message());
        }
        let scope_arg = crate::packages::flatpak_scope(installation);
        // watch-bus also terminates the host command if the sandbox proxy exits.
        let flatpak = |args: &[&str]| {
            let mut cmd = if process::in_sandbox() {
                let mut command = process::command("flatpak-spawn");
                command.args(["--host", "--watch-bus", "flatpak"]);
                command
            } else {
                process::command("flatpak")
            };
            cmd.args(args);
            process::cancellable_output(cmd, || stop.check())
        };
        let update = ["update", &scope_arg, "-y", "--noninteractive", id];
        let mut output = flatpak(&update)?;
        // A signed bundle's origin can't carry the ArtCraft OCI signature lookaside, so its first
        // update from the repository finds no signature: add the lookaside once and retry.
        if !output.status.success()
            && let Some(origin) = origin
            && let Some(remotes) = process::capture_flatpak(&["remotes", &scope_arg, "--columns=name,url"], std::time::Duration::from_secs(10))
            && crate::packages::needs_signature_lookaside(&String::from_utf8_lossy(&output.stderr), origin, &remotes)
        {
            let lookaside = format!("--signature-lookaside={}", crate::packages::ARTCRAFT_SIGNATURE_LOOKASIDE);
            if flatpak(&["remote-modify", &scope_arg, &lookaside, origin])?.status.success() {
                output = flatpak(&update)?;
            }
        }
        if output.status.success() {
            return Ok(());
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        let err = stderr.trim();
        let err = if err.is_empty() { String::from_utf8_lossy(&output.stdout).trim().to_string() } else { err.to_string() };
        if err.is_empty() {
            Err(format!("Flatpak couldn't update {}", app.name))
        } else {
            let clean_err = err.strip_prefix("error: ").or_else(|| err.strip_prefix("Error: ")).unwrap_or(&err);
            Err(format!("Flatpak couldn't update {}: {clean_err}", app.name))
        }
    }

    /// The older Flatpak id `app` was found under before an update, if it's one of its own
    /// ([`CraftApp::former_bundles`]) and not the current id.
    pub(crate) fn former_flatpak<'a>(app: &CraftApp, existing: Option<&'a Installed>) -> Option<&'a str> {
        let old = existing.filter(|i| i.source == InstallSource::Flatpak)?.package.as_deref()?;
        (old != app.bundle_id() && app.former_bundles.contains(&old)).then_some(old)
    }

    /// After a Flatpak update of an app that was installed under one of its older ids, removes
    /// that old copy, which would otherwise come back once the new one is removed. Its data
    /// folder (`~/.var/app/<old id>`) stays: the new app copies its settings from there on its
    /// first launch.
    pub fn retire_former_flatpak(app: &CraftApp, existing: Option<&Installed>) {
        let Some(old) = former_flatpak(app, existing) else { return };
        for scope in ["--user", "--system"] {
            if process::flatpak_command().args(["uninstall", scope, "-y", "--noninteractive", old]).status().is_ok_and(|s| s.success()) {
                log::info!("{}: removed the old Flatpak {old}; its data stays for the new app", app.name);
                return;
            }
        }
        log::warn!("{}: couldn't remove the old Flatpak {old}; `flatpak uninstall {old}` removes it", app.name);
    }

    pub fn install_appimage(
        file: &Path,
        name: &str,
        destination: Option<&Path>,
        previous: Option<&Record>,
        replace: bool,
    ) -> Result<(PathBuf, Vec<PathBuf>), String> {
        install_receipted_binary(file, name, destination, previous, replace, PackageKind::AppImage)
    }

    pub fn install_receipted_binary(
        file: &Path,
        name: &str,
        destination: Option<&Path>,
        previous: Option<&Record>,
        replace: bool,
        kind: PackageKind,
    ) -> Result<(PathBuf, Vec<PathBuf>), String> {
        let dir = match destination {
            Some(dir) => dir.to_path_buf(),
            None => {
                let dir = crate::detect::linux::appimage_dir().ok_or("no home folder")?;
                std::fs::create_dir_all(&dir).map_err(|e| format!("couldn't create {} ({e})", dir.display()))?;
                dir
            }
        };
        let dest = dir.join(name);
        if kind == PackageKind::LinuxExecutable && previous.is_some_and(|r| r.kind == kind && r.path != dest) {
            return Err("the recorded executable does not match the reviewed destination".into());
        }
        let ours = previous.is_some_and(|r| r.kind == kind && r.path == dest);
        if std::fs::symlink_metadata(&dest).is_ok_and(|m| m.is_dir() || !(replace || ours && m.is_file())) {
            return Err(format!("{} already exists and wasn't installed by Sh*ftAnything", dest.display()));
        }
        let staging = super::staging_dir(&dir)?;
        let partial = staging.path().join(name);
        std::fs::copy(file, &partial).map_err(|e| format!("couldn't copy the executable ({e})"))?;
        // The AppImage is the program the user just installed and must be executable; 0o755 is
        // not group/world-writable.
        std::fs::set_permissions(&partial, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?; // NOSONAR
        std::fs::rename(&partial, &dest).map_err(|e| format!("couldn't put the executable in place ({e})"))?;
        let mut removed = Vec::new();
        if let Some(old) = previous.filter(|r| r.kind == kind && r.path != dest)
            && std::fs::remove_file(&old.path).is_ok()
        {
            removed.push(old.path.clone());
        }
        Ok((dest, removed))
    }

    /// Unpacks a release tarball (`bin/<app>`, `share/…`) into `<data>/apps/<app>`, a folder
    /// only the launcher owns, and returns the app's binary. This is the fallback for the
    /// Flatpak launcher when the host has no usable Flatpak: the app then runs inside the
    /// sandbox instead of on the host. `bin` and `share` are swapped in one at a time, so an
    /// update leaves the app's own `home/` beside them untouched.
    #[cfg(test)]
    pub fn install_tree(app: &CraftApp, file: &Path, paths: &Paths) -> Result<PathBuf, String> {
        install_tree_owning(app, file, paths, false).map(|(bin, _)| bin)
    }

    /// [`install_tree`], also saying whether the app's folder is the launcher's: it made the
    /// folder now, or `owned` says an earlier install of this app did (#354). Only then does a
    /// removal take the folder itself away.
    pub fn install_tree_owning(app: &CraftApp, file: &Path, paths: &Paths, owned: bool) -> Result<(PathBuf, bool), String> {
        let staged = paths.cache.join(format!("{}.new", app.id));
        let result = unpack_tree(app, file, &staged, paths, owned);
        let _ = std::fs::remove_dir_all(&staged);
        result
    }

    fn unpack_tree(app: &CraftApp, file: &Path, staged: &Path, paths: &Paths, owned: bool) -> Result<(PathBuf, bool), String> {
        let tree = tree::unpack(app, file, staged)?;
        // Verify tree root is strictly within staged and is not a symlink (CWE-59).
        let rel_tree = tree.strip_prefix(staged).map_err(|_| "staging layout escapes staging".to_string())?;
        let mut check_root = staged.to_path_buf();
        for part in rel_tree.components() {
            check_root.push(part);
            let meta = std::fs::symlink_metadata(&check_root).map_err(|e| format!("couldn't check {} ({e})", check_root.display()))?;
            if meta.file_type().is_symlink() {
                return Err("unpacked tree root is a symlink".into());
            }
        }
        // Validate the staged binary and set its mode *before* either swap: a rejected update
        // (e.g. a symlinked app binary) must never disturb the installed tree it replaces.
        let staged_bin = tree.join("bin").join(app.id);
        make_runnable_within(&tree, &staged_bin)?;
        let root = paths.apps().join(app.id);
        std::fs::create_dir_all(paths.apps()).map_err(|e| format!("couldn't create {} ({e})", paths.apps().display()))?;
        // Only a folder made by this very call is the launcher's; one that was there is not.
        let made = match std::fs::create_dir(&root) {
            Ok(()) => true,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => false,
            Err(e) => return Err(format!("couldn't create {} ({e})", root.display())),
        };
        for dir in ["bin", "share"] {
            if tree.join(dir).is_dir() {
                swap_into_place(&tree.join(dir), &root.join(dir))?;
            }
        }
        Ok((root.join("bin").join(app.id), made || owned))
    }

    /// Makes `bin` executable (0755) without ever following an archive-controlled symlink out of
    /// the installation tree.
    ///
    /// `bin` comes from an untrusted tarball. If it, or one of its ancestors inside `root`, is a
    /// symlink, a plain `std::fs::set_permissions(bin, …)` would follow the link and change the
    /// mode of an existing file *outside* the tree (CWE-59). We reject any symlinked component
    /// before changing permissions, so the chmod can only ever reach a regular file that lives at
    /// the verified path inside the launcher's own apps folder.
    fn make_runnable_within(root: &Path, bin: &Path) -> Result<(), String> {
        let root_meta = std::fs::symlink_metadata(root).map_err(|e| format!("couldn't check {} ({e})", root.display()))?;
        if root_meta.file_type().is_symlink() {
            return Err("the install tree root is a symlink".into());
        }
        // No component between `root` and `bin` may be a symlink.
        let rel = bin.strip_prefix(root).map_err(|_| "the app binary isn't inside the install tree".to_string())?;
        let mut here = root.to_path_buf();
        for part in rel.components() {
            here.push(part);
            let meta = std::fs::symlink_metadata(&here).map_err(|e| format!("couldn't check {} ({e})", here.display()))?;
            if meta.file_type().is_symlink() {
                return Err("the download's app binary escapes the install tree through a symlink".into());
            }
        }
        // The final component is a verified non-symlink regular file inside the launcher's own
        // apps folder, so changing its mode cannot reach anything outside the tree.
        if !here.metadata().map_err(|e| e.to_string())?.file_type().is_file() {
            return Err("the download's app binary isn't a regular file".into());
        }
        // Verified non-symlink regular file inside the launcher's apps folder; the app binary must
        // be executable and 0o755 is not group/world-writable.
        std::fs::set_permissions(bin, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("couldn't make {} runnable ({e})", bin.display())) // NOSONAR
    }

    /// Removes a tree the launcher unpacked in [`install_tree`], keeping the app's `home/`: the
    /// settings and projects in it are the user's, not the installer's. Only the two folders the
    /// launcher put there are removed, and only inside the launcher's own apps folder.
    pub fn remove_tree(app: &CraftApp, paths: &Paths, record: Option<&Record>) -> Result<(), String> {
        let root = paths.apps().join(app.id);
        let mut removed = false;
        for dir in ["bin", "share"] {
            let path = root.join(dir);
            if path.starts_with(paths.apps()) && path.is_dir() {
                std::fs::remove_dir_all(&path).map_err(|e| format!("couldn't remove {} ({e})", path.display()))?;
                removed = true;
            }
        }
        // The app's own folder goes when the record says the launcher made it and nothing is
        // left in it; a folder that was there before, a `home/`, or anything of the user's stays.
        if record.is_some_and(|r| r.dirs.contains(&root)) && std::fs::symlink_metadata(&root).is_ok_and(|meta| meta.is_dir()) {
            let _ = std::fs::remove_dir(&root);
        }
        if removed { Ok(()) } else { Err(format!("{} isn't installed in this folder", app.name)) }
    }

    /// Where menu entries and icons go: `$XDG_DATA_HOME`, else `~/.local/share`. Inside the
    /// launcher's own Flatpak that variable points into the sandbox, so the host's is used.
    pub fn host_data_dir() -> Option<PathBuf> {
        if Path::new("/.flatpak-info").exists() {
            if let Some(dir) = std::env::var_os("HOST_XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute()) {
                return Some(dir);
            }
            return dirs::home_dir().map(|h| h.join(".local").join("share"));
        }
        dirs::data_dir()
    }

    /// The app's 128 px icon, as bundled in `assets/app-icons`.
    fn icon_png(app: &CraftApp) -> Option<&'static [u8]> {
        artcraft_launcher_core::catalog::app_icon_png(app.id)
    }

    fn desktop_path(data: &Path, app: &CraftApp) -> PathBuf {
        data.join("applications").join(format!("{}.desktop", app.linux_desktop_id()))
    }

    fn icon_path(data: &Path, app: &CraftApp) -> PathBuf {
        data.join("icons/hicolor/128x128/apps").join(format!("{}.png", app.linux_desktop_id()))
    }

    /// Adds `appimage` to the desktop's menu. Best effort: a failure here never fails the
    /// install. Returns the files written, for the record.
    pub fn integrate(app: &CraftApp, appimage: &Path, replaced: &[PathBuf], previous: Option<&Record>) -> Vec<PathBuf> {
        match host_data_dir() {
            Some(data) => integrate_into(&data, app, appimage, replaced, previous),
            None => Vec::new(),
        }
    }

    /// [`integrate`] into the data folder `data`. Only writes over files the launcher wrote
    /// before: its own marked menu entry, an entry pointing at a copy this install replaced, and
    /// an icon listed in `previous`.
    pub(crate) fn integrate_into(data: &Path, app: &CraftApp, appimage: &Path, replaced: &[PathBuf], previous: Option<&Record>) -> Vec<PathBuf> {
        // A program without a window gets no menu entry: an entry would start it outside the launcher, with no
        // stop, no refusal of the administrator, no check of the port and a data folder that follows the current folder.
        if artcraft_launcher_core::archivi_linux::service_of(app.id, app.repo).is_some() {
            log::info!("{}: runs without a window, so it has no menu entry; the launcher starts it", app.name);
            return Vec::new();
        }
        let ours_before = |p: &Path| previous.is_some_and(|r| r.files.iter().any(|f| f == p));
        let mut written = Vec::new();
        let icon = icon_path(data, app);
        let has_icon = match icon_png(app) {
            Some(png) if !icon.exists() || ours_before(&icon) => match crate::paths::write_atomic(&icon, png) {
                Ok(()) => {
                    written.push(icon.clone());
                    true
                }
                Err(e) => {
                    log::warn!("{}: couldn't install the menu icon: {e}", app.name);
                    false
                }
            },
            // Someone else's icon under the app's id (the app's own AppImage puts one there).
            _ => icon.is_file(),
        };
        let Some(text) = crate::desktop_entry::render(app, appimage, has_icon) else {
            log::warn!("{}: {} can't be written into a menu entry; skipping it", app.name, appimage.display());
            return written;
        };
        let desktop = desktop_path(data, app);
        let replace = match std::fs::read_to_string(&desktop) {
            Ok(old) => {
                crate::desktop_entry::is_ours(&old)
                    || crate::desktop_entry::exec_program(&old)
                        .is_some_and(|p| Path::new(&p) == appimage || replaced.iter().any(|r| r == Path::new(&p)))
            }
            Err(_) => !desktop.exists(),
        };
        if !replace {
            log::info!("{}: leaving the existing menu entry {} alone", app.name, desktop.display());
            return written;
        }
        match crate::paths::write_atomic(&desktop, text.as_bytes()) {
            Ok(()) => written.push(desktop),
            Err(e) => log::warn!("{}: couldn't add the menu entry: {e}", app.name),
        }
        written
    }

    /// Takes away what [`integrate`] added for the removed AppImage `appimage`.
    pub fn unintegrate(app: &CraftApp, appimage: &Path, record: Option<&Record>) {
        if let Some(data) = host_data_dir() {
            unintegrate_from(&data, app, appimage, record);
        }
    }

    /// [`unintegrate`] from the data folder `data`: the menu entry when it runs the removed copy,
    /// or when the launcher wrote it and what it runs is gone; the icon only when the
    /// launcher's record lists it.
    pub(crate) fn unintegrate_from(data: &Path, app: &CraftApp, appimage: &Path, record: Option<&Record>) {
        let desktop = desktop_path(data, app);
        if let Ok(text) = std::fs::read_to_string(&desktop) {
            let program = crate::desktop_entry::exec_program(&text).map(PathBuf::from);
            let runs_removed = program.as_deref() == Some(appimage);
            let ours_and_dangling = crate::desktop_entry::is_ours(&text) && program.is_none_or(|p| !p.exists());
            if runs_removed || ours_and_dangling {
                let _ = std::fs::remove_file(&desktop);
            }
        }
        let icon = icon_path(data, app);
        if record.is_some_and(|r| r.files.contains(&icon)) {
            let _ = std::fs::remove_file(&icon);
        }
    }
}

/// macOS install code, compiled on Unix for its tests too: the helpers refuse hostile packages
/// without Apple tools, so Linux runs the same checks the Mac install relies on.
#[cfg(any(target_os = "macos", all(test, target_family = "unix")))]
mod app_pkg;
#[cfg(any(target_os = "macos", all(test, target_family = "unix")))]
mod app_tar;
#[cfg(target_os = "linux")]
mod archive_tree;
#[cfg(target_os = "linux")]
mod archivi_gz;
#[cfg(target_os = "linux")]
pub(crate) mod servizio;

#[cfg(any(target_os = "macos", test))]
pub(crate) mod mac_publisher;

#[cfg(target_os = "macos")]
pub(crate) mod macos_verify;

#[cfg(target_os = "macos")]
mod macos_consent;

#[cfg(target_os = "macos")]
pub(crate) mod macos_images;

#[cfg(target_os = "macos")]
pub mod macos {
    use std::time::Duration;

    use artcraft_launcher_core::PackageKind;
    use artcraft_launcher_core::version::Version;

    use super::{CraftApp, InstallSource, Installed, Path, PathBuf, Paths, Release, process, swap_into_place};

    const SYSTEM_APPLICATIONS: &str = "/Applications";

    const PKGUTIL: &str = "/usr/sbin/pkgutil";
    const SPCTL: &str = "/usr/sbin/spctl";
    const SANDBOX: &str = "/usr/bin/sandbox-exec";
    const PROFILE: &str = r#"(version 1) (allow default) (deny network*) (deny file-write*)
            (allow file-write* (subpath (param "PACKAGE_STAGE")))"#;

    /// `/Applications` when we can write there, else `~/Applications`, which is created.
    pub(super) fn applications_dir(existing: Option<&Installed>, destination: Option<&Path>) -> Result<PathBuf, String> {
        if let Some(parent) =
            existing.filter(|i| i.source == InstallSource::MacApp).and_then(|i| Path::new(&i.location).parent().map(Path::to_path_buf))
        {
            return Ok(parent);
        }
        if let Some(dir) = destination {
            return Ok(dir.to_path_buf());
        }
        let dir = default_applications_dir().ok_or("no home folder")?;
        if dir != Path::new(SYSTEM_APPLICATIONS) {
            std::fs::create_dir_all(&dir).map_err(|e| format!("couldn't create {} ({e})", dir.display()))?;
        }
        Ok(dir)
    }

    /// The same choice as a fresh install makes, creating nothing: the install-folder hint.
    pub(super) fn default_applications_dir() -> Option<PathBuf> {
        super::mac_applications_dir(Path::new(SYSTEM_APPLICATIONS), dirs::home_dir().as_deref())
    }

    /// What a new copy must prove before it replaces anything. The checksum shows the download is
    /// the file the release lists; these show the app inside is the one the release promises.
    pub struct Expect<'a> {
        /// The team whose Developer ID signature the bundle must carry. `None` only in tests,
        /// which build unsigned bundles.
        pub team: Option<&'a str>,
        /// The release's version, which the bundle must report. `None` when the tag isn't one.
        pub version: Option<&'a Version>,
    }

    impl<'a> Expect<'a> {
        /// What `release` of `app` must prove: the app's own team's signature, and the version.
        pub fn release(app: &'a CraftApp, release: &'a Release) -> Self {
            let macshot = artcraft_launcher_core::curated::MACSHOT;
            // The Offline edition changed developer teams in 4.4.0. The old team
            // applies only to the reviewed 4.3.0 DMG and this exact bundle identity.
            let team = if (app.id, app.repo, app.bundle, app.mac_team) == (macshot.id, macshot.repo, macshot.bundle, macshot.mac_team)
                && release.tag == "v4.3.0"
                && release.assets.iter().any(|asset| artcraft_launcher_core::release::qualified_mac_dmg_asset(&macshot, release, asset))
            {
                Some("BR52ZWX528")
            } else if (app.id, app.repo, app.bundle, app.mac_team)
                == (
                    artcraft_launcher_core::curated::FRESCOBALDI.id,
                    artcraft_launcher_core::curated::FRESCOBALDI.repo,
                    artcraft_launcher_core::curated::FRESCOBALDI.bundle,
                    artcraft_launcher_core::curated::FRESCOBALDI.mac_team,
                )
                && release.tag == "v4.0.5"
                && release.assets.iter().any(|asset| artcraft_launcher_core::release::qualified_mac_dmg_asset(app, release, asset))
            {
                // The exact reviewed previous package predates the publisher's team change.
                Some("BHA4S4TC77")
            } else {
                app.mac_team
            };
            Self { team, version: release.version.as_ref() }
        }
    }

    #[test]
    fn macshot_uses_its_previous_team_only_for_the_reviewed_offline_release() {
        use artcraft_launcher_core::{curated::MACSHOT, release::release_from_sums};

        let mut previous = release_from_sums(MACSHOT.repo, "v4.3.0", &[]);
        let current = release_from_sums(MACSHOT.repo, "v4.4.0", &[]);
        assert_eq!(Expect::release(&MACSHOT, &previous).team, Some("BR52ZWX528"));
        assert_eq!(Expect::release(&MACSHOT, &current).team, MACSHOT.mac_team);
        let online_edition = CraftApp { bundle: Some("com.sw33tlie.macshot.macshot"), ..MACSHOT };
        assert_eq!(Expect::release(&online_edition, &previous).team, MACSHOT.mac_team);

        previous.assets[0].sha256 = Some("a".repeat(64));
        assert_eq!(Expect::release(&MACSHOT, &previous).team, MACSHOT.mac_team);
    }

    #[test]
    fn frescobaldi_previous_team_is_limited_to_its_reviewed_package() {
        use artcraft_launcher_core::{curated::FRESCOBALDI, release::release_from_sums};
        let mut previous = release_from_sums(FRESCOBALDI.repo, "v4.0.5", &[]);
        let current = release_from_sums(FRESCOBALDI.repo, "v4.0.7", &[]);
        assert_eq!(Expect::release(&FRESCOBALDI, &previous).team, Some("BHA4S4TC77"));
        assert_eq!(Expect::release(&FRESCOBALDI, &current).team, FRESCOBALDI.mac_team);
        let foreign = CraftApp { repo: "other/publisher", ..FRESCOBALDI };
        assert_eq!(Expect::release(&foreign, &previous).team, FRESCOBALDI.mac_team);
        previous.assets[0].sha256 = Some("a".repeat(64));
        assert_eq!(Expect::release(&FRESCOBALDI, &previous).team, FRESCOBALDI.mac_team);
    }

    #[test]
    fn magpie_without_a_receipt_still_needs_its_pinned_developer_team() {
        use artcraft_launcher_core::{curated::MAGPIE, release::release_from_sums};

        // Magpie's macOS gate admits builds without a receipt, so the signature is the guarantee.
        let release = release_from_sums(MAGPIE.repo, "v0.1.5063", &[]);
        let team = required_team(Expect::release(&MAGPIE, &release).team, false).unwrap().unwrap();
        for (signer, accepted) in [(team, true), ("AAAAAAAAAA", false)] {
            let result = super::macos_verify::verify_with(&MAGPIE, Path::new("/private/owned/magpie.app"), team, |program, args, _| {
                let identity = program == CODESIGN && args.contains(&"-R");
                if identity && !args.iter().any(|arg| arg.contains(&format!("leaf[subject.OU]=\"{signer}\""))) {
                    return Ok(crate::process::RunOutput::exit(3, "", "code failed to satisfy specified code requirement(s)"));
                }
                if args == ["--status"] {
                    return Ok(crate::process::RunOutput::exit(1, "assessments disabled", ""));
                }
                Ok(crate::process::RunOutput::success(""))
            });
            assert_eq!(result.is_ok(), accepted, "{signer}: {result:?}");
        }
    }

    /// Held while this process asks diskimages-helper for something (an attach here; the tests'
    /// `hdiutil create` too), since it turns concurrent requests away.
    pub(crate) static DISK_IMAGES: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Apple's tools, by full path: a launcher started from Finder or at login gets a minimal
    /// `PATH`, and nothing earlier on it should stand in for these.
    const HDIUTIL: &str = "/usr/bin/hdiutil";
    const DITTO: &str = "/usr/bin/ditto";
    const XATTR: &str = "/usr/bin/xattr";
    const CODESIGN: &str = "/usr/bin/codesign";

    /// Mounts `dmg`, copies and verifies the `.app` bundle inside, and places it in Applications.
    pub fn install_dmg(
        app: &CraftApp,
        dmg: &Path,
        existing: Option<&Installed>,
        destination: Option<&Path>,
        approved_replace: Option<&Path>,
        expect: &Expect<'_>,
    ) -> Result<PathBuf, String> {
        // DiskImages can read a DMG from an external cache, but may reject a mount point on
        // that volume. The mount folder is the user's own on the system volume, and is noted
        // there before anything is mounted (see `macos_images`).
        let mut opened = super::macos_images::Opened::new(&super::macos_images::mounts_folder(), dmg)?;
        let mount = &opened.mount().to_path_buf();
        let (Some(dmg_s), Some(mount_s)) = (dmg.to_str(), mount.to_str()) else {
            return Err("unusual characters in the cache folder's path".into());
        };
        // diskimages-helper refuses an attach while it is busy with another image ("Resource
        // temporarily unavailable"): attach one image at a time (several apps may be updating at
        // once), and wait a little and try again when something outside the launcher holds it.
        // The download's SHA-256 is already checked, so hdiutil's own checksum pass (-noverify)
        // would only add minutes on a large image.
        let attached = {
            let _one_at_a_time = DISK_IMAGES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let attach = || {
                process::run(
                    HDIUTIL,
                    &["attach", "-nobrowse", "-readonly", "-noautoopen", "-noverify", "-mountpoint", mount_s, dmg_s],
                    Duration::from_secs(300),
                )
            };
            attach_with_retry(attach, || close_leftover(mount), |wait| std::thread::sleep(Duration::from_secs(wait)))
        };
        attached?;
        with_open_image(mount, close_image, |close| {
            opened.mounted()?;
            copy_app_then(app, mount, existing, destination, approved_replace, expect, close)
        })
    }

    /// Tries an attach up to five times. A failed attempt can leave the image half open: it is
    /// closed before the next one, and if it stays open that is reported and nothing is retried.
    fn attach_with_retry(
        mut attach: impl FnMut() -> Result<String, String>,
        mut close_leftover: impl FnMut() -> Result<(), String>,
        mut pause: impl FnMut(u64),
    ) -> Result<(), String> {
        let mut waits = [1, 2, 4, 8].into_iter();
        loop {
            let Err(reason) = attach() else { return Ok(()) };
            let failed = format!("couldn't open the disk image: {reason}");
            close_leftover().map_err(|still_open| format!("{failed}. {still_open}"))?;
            let Some(wait) = waits.next() else { return Err(failed) };
            pause(wait);
        }
    }

    /// Closes what a failed attach may have left at `mount`; nothing to do when nothing is there.
    /// Not being able to look is an error, never taken for "nothing there".
    pub(super) fn close_leftover(mount: &Path) -> Result<(), String> {
        let mounted = is_mounted(mount).map_err(|e| format!("couldn't check whether the disk image is still open at {} ({e})", mount.display()))?;
        if mounted { close_image(mount) } else { Ok(()) }
    }

    /// A folder with a volume on it lives on another device than its parent.
    pub(super) fn is_mounted(mount: &Path) -> std::io::Result<bool> {
        use std::os::unix::fs::MetadataExt;
        let parent = mount.parent().ok_or(std::io::ErrorKind::InvalidInput)?;
        Ok(std::fs::metadata(mount)?.dev() != std::fs::metadata(parent)?.dev())
    }

    /// Closes a disk image, by force when a normal detach fails. `Err` when it stays open.
    pub(super) fn close_image(mount: &Path) -> Result<(), String> {
        close_image_with(mount, |args| process::run(HDIUTIL, args, Duration::from_secs(60)))
    }

    fn close_image_with(mount: &Path, mut run: impl FnMut(&[&str]) -> Result<String, String>) -> Result<(), String> {
        let path = mount.to_str().ok_or("unusual characters in the disk image's folder")?;
        run(&["detach", path, "-quiet"]).or_else(|_| run(&["detach", path, "-force", "-quiet"])).map(|_| ()).map_err(|reason| {
            format!("The disk image couldn't be closed ({reason}), so nothing was installed. Eject it in Finder or restart the Mac: {path}")
        })
    }

    /// Runs `work` on an open disk image. `work` calls `close` once it has copied what it needs,
    /// before anything is placed; a way out before that closes the image here. An image that
    /// stays open is always reported.
    pub(super) fn with_open_image<T>(
        mount: &Path,
        close: impl Fn(&Path) -> Result<(), String>,
        work: impl FnOnce(&mut dyn FnMut() -> Result<(), String>) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut asked = false;
        let result = work(&mut || {
            asked = true;
            close(mount)
        });
        if asked {
            return result;
        }
        match (result, close(mount)) {
            (result, Ok(())) => result,
            (Ok(_), Err(still_open)) => Err(still_open),
            (Err(why), Err(still_open)) => Err(format!("{why}. {still_open}")),
        }
    }

    pub fn install_zip(
        app: &CraftApp,
        archive: &Path,
        existing: Option<&Installed>,
        destination: Option<&Path>,
        approved_replace: Option<&Path>,
        paths: &Paths,
        expect: &Expect<'_>,
    ) -> Result<PathBuf, String> {
        let unpacked = tempfile::tempdir_in(&paths.cache).map_err(|e| format!("couldn't create a folder to unpack the app ({e})"))?;
        use artcraft_launcher_core::curated::{
            ALT_TAB, AMETHYST, DYAD, GITHUB_DESKTOP, HAMMERSPOON, HIDDEN_BAR, ICE, KEYCASTR, MACCY, NETNEWSWIRE, SLOTH, STELLARIUM, SWIFTBAR,
        };

        let framework_links = [ALT_TAB.id, AMETHYST.id, DYAD.id, HAMMERSPOON.id, ICE.id, KEYCASTR.id, MACCY.id, NETNEWSWIRE.id].contains(&app.id)
            || (app.id, app.repo) == (HIDDEN_BAR.id, HIDDEN_BAR.repo)
            || (app.id, app.repo) == (SWIFTBAR.id, SWIFTBAR.repo)
            || app.uses_iterm2_releases()
            || app.uses_itsycal_releases()
            || artcraft_launcher_core::standard::mac_kind(app.id).is_some()
            || (app.id, app.repo) == (GITHUB_DESKTOP.id, GITHUB_DESKTOP.repo)
            || (app.id, app.repo) == (STELLARIUM.id, STELLARIUM.repo)
            || (app.id, app.repo) == (SLOTH.id, SLOTH.repo);
        extract_app_zip(archive, unpacked.path(), &format!("{}.app", app.mac_bundle_name()), framework_links)?;
        copy_app(app, unpacked.path(), existing, destination, approved_replace, expect)
    }

    pub(super) fn install_tar(
        app: &CraftApp,
        archive: &Path,
        existing: Option<&Installed>,
        destination: Option<&Path>,
        approved_replace: Option<&Path>,
        paths: &Paths,
        expect: &Expect<'_>,
    ) -> Result<PathBuf, String> {
        let unpacked = tempfile::tempdir_in(&paths.cache).map_err(|e| format!("couldn't create a folder to unpack the app ({e})"))?;
        if app.mac_package_kind() == PackageKind::MacTarXz {
            extract_sigil_archive(archive, unpacked.path())?;
        } else if artcraft_launcher_core::standard::mac_kind(app.id).is_none() {
            extract_ruffle_tar(archive, unpacked.path())?;
        } else {
            // An app the list read itself: the single bundle it names, with no reviewed layout.
            super::app_tar::extract_app_tar(archive, unpacked.path(), &format!("{}.app", app.mac_bundle_name()))?;
        }
        copy_app(app, unpacked.path(), existing, destination, approved_replace, expect)
    }

    // The caller admits only hash-pinned Sigil releases. BSD tar preserves the Apple code
    // signature attributes and framework links. Its write permissions are scoped to staging.
    fn extract_sigil_archive(archive: &Path, staging: &Path) -> Result<(), String> {
        const SANDBOX: &str = "/usr/bin/sandbox-exec";
        const PROFILE: &str = r#"(version 1) (allow default) (deny network*) (deny file-write*)
            (allow file-write* (subpath (param "APP_STAGE")) (literal (param "APP_STAGE")))"#;
        let staging = staging.canonicalize().map_err(|error| error.to_string())?;
        let archive = archive.canonicalize().map_err(|error| error.to_string())?;
        let stage_path = staging.to_str().ok_or("unusual characters in the staging path")?;
        let mut command = process::command(SANDBOX);
        command
            .args(["-D", &format!("APP_STAGE={stage_path}"), "-p", PROFILE, "/usr/bin/tar", "--no-same-owner", "-x", "-f"])
            .arg(archive)
            .arg("-C")
            .arg(&staging)
            .env("TMPDIR", &staging);
        process::run_command(command, SANDBOX, Duration::from_secs(90))?;
        if !exact_directory(&staging, &["Sigil.app"]) || !std::fs::symlink_metadata(staging.join("Sigil.app")).is_ok_and(|meta| meta.is_dir()) {
            return Err("The macOS archive does not have the reviewed Sigil bundle layout.".into());
        }
        Ok(())
    }

    fn extract_ruffle_tar(archive: &Path, staging: &Path) -> Result<(), String> {
        use std::os::unix::fs::PermissionsExt;

        const MAX_ENTRIES: usize = 2_000;
        const MAX_BYTES: u64 = 256 * 1024 * 1024;
        let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));
        let bundle = Path::new("Ruffle.app");
        let mut paths = std::collections::BTreeSet::new();
        let mut bytes = 0u64;
        // The reviewed archives use ordinary headers. Raw iteration keeps extended headers
        // from allocating data before the size and entry-type checks.
        for entry in tar.entries().map_err(|e| e.to_string())?.raw(true) {
            let mut entry = entry.map_err(|e| e.to_string())?;
            let kind = entry.header().entry_type();
            let path = entry.path().map_err(|e| e.to_string())?;
            let name = path.to_str().ok_or("The app archive contains an invalid path.")?;
            let name = if kind.is_dir() { name.trim_end_matches('/') } else { name };
            let relative = Path::new(name);
            if !matches!(kind, tar::EntryType::Regular | tar::EntryType::Directory)
                || name.split('/').any(|part| matches!(part, "" | "." | ".."))
                || name.contains([':', '\\'])
                || name.chars().any(char::is_control)
                || !paths.insert(name.to_lowercase())
                || (relative == bundle && !kind.is_dir())
            {
                return Err("The app archive contains an unsafe or duplicate entry.".into());
            }
            bytes = bytes.checked_add(entry.size()).filter(|total| *total <= MAX_BYTES).ok_or("The unpacked app archive is too large.")?;
            if paths.len() > MAX_ENTRIES || (kind.is_dir() && entry.size() != 0) {
                return Err("The app archive has an invalid directory or too many entries.".into());
            }
            if kind.is_file() && matches!(name, "README.md" | "LICENSE.md") {
                continue;
            }
            if !relative.starts_with(bundle) {
                return Err("The app archive contains an entry outside the expected bundle.".into());
            }
            let output = staging.join(relative);
            if kind.is_dir() {
                std::fs::create_dir_all(output).map_err(|e| e.to_string())?;
                continue;
            }
            let parent = output.parent().ok_or("The app archive has no bundle folder.")?;
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            let mode = entry.header().mode().map_err(|e| e.to_string())?;
            let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(output).map_err(|e| e.to_string())?;
            if std::io::copy(&mut entry, &mut file).map_err(|e| e.to_string())? != entry.size() {
                return Err("The app archive contains an incomplete file.".into());
            }
            file.set_permissions(std::fs::Permissions::from_mode(if mode & 0o111 == 0 { 0o644 } else { 0o755 })).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Extract the signed NAPS2 payload without executing an installer or touching its receipt DB.
    pub(super) fn install_pkg(
        app: &CraftApp,
        package: &Path,
        existing: Option<&Installed>,
        previous: Option<&Record>,
        destination: Option<&Path>,
        paths: &Paths,
        expect: &Expect<'_>,
    ) -> Result<(PathBuf, Vec<PathBuf>), String> {
        use artcraft_launcher_core::curated::NAPS2;

        // An app the list read itself installs without its own installer: the expanded package must
        // hold exactly one app in `/Applications` and run no install script. Anything else keeps the
        // refusal it already got; NAPS2 keeps its reviewed layout below.
        if artcraft_launcher_core::standard::mac_kind(app.id).is_some() {
            return install_pkg_from_expansion(app, package, existing, previous, destination, paths, expect);
        }
        let team = NAPS2.mac_team.ok_or("NAPS2 has no configured macOS signing team")?;
        if (app.id, app.repo, expect.team) != (NAPS2.id, NAPS2.repo, Some(team)) {
            return Err("This macOS installer has not been reviewed.".into());
        }
        let package = package.to_str().ok_or("unusual characters in the macOS package path")?;
        let deadline = Duration::from_secs(60);
        let mut signature = process::command(PKGUTIL);
        signature.args(["--check-signature", package]).env("LC_ALL", "C");
        let signature = process::run_command(signature, PKGUTIL, deadline)?;
        let team_suffix = format!(" ({team})");
        if !signature.lines().map(str::trim).any(|line| line.starts_with("1. Developer ID Installer: ") && line.ends_with(&team_suffix))
            || !signature.lines().map(str::trim).any(|line| line == "Notarization: trusted by the Apple notary service")
        {
            return Err("The macOS package did not pass installer identity and notarization checks.".into());
        }
        let assessment = process::run(SPCTL, &["--assess", "--type", "install", "--ignore-cache", "--no-cache", "--raw", package], deadline)?;
        if !super::macos_verify::assessment_accepted(&assessment) {
            return Err("macOS did not accept the signed installer package.".into());
        }

        let stage = tempfile::tempdir_in(&paths.cache).map_err(|error| format!("couldn't stage the macOS package ({error})"))?;
        let stage_path = stage.path().canonicalize().map_err(|error| error.to_string())?;
        let expanded = stage_path.join("expanded");
        let area = stage_path.to_str().ok_or("unusual characters in the staging path")?;
        let expanded_path = expanded.to_str().ok_or("unusual characters in the expanded staging path")?;
        let mut unpack = process::command(SANDBOX);
        unpack
            .args(["-D", &format!("PACKAGE_STAGE={area}"), "-p", PROFILE, PKGUTIL, "--expand-full", package, expanded_path])
            .env("TMPDIR", &stage_path);
        process::run_command(unpack, SANDBOX, deadline)?;

        let component = expanded.join("com.naps2.desktop.pkg");
        let payload = component.join("Payload");
        if !exact_directory(&expanded, &["Distribution", "com.naps2.desktop.pkg"])
            || !exact_directory(&component, &["Bom", "PackageInfo", "Payload"])
            || !exact_directory(&payload, &["NAPS2.app"])
        {
            return Err("The macOS package does not have the reviewed NAPS2 payload layout.".into());
        }
        copy_app(app, &payload, existing, destination, None, expect).map(|dest| (dest, Vec::new()))
    }

    /// Installs the single `/Applications` app of an expanded product package the list read, with
    /// the other approved top-level entries beside it: never an installer, never its receipt
    /// database. The team and the notarization Apple checked travel in `expect`, from the same
    /// reading. Returns the app and the installed companions, recorded so they leave with it.
    pub(super) fn install_pkg_from_expansion(
        app: &CraftApp,
        package: &Path,
        existing: Option<&Installed>,
        previous: Option<&Record>,
        destination: Option<&Path>,
        paths: &Paths,
        expect: &Expect<'_>,
    ) -> Result<(PathBuf, Vec<PathBuf>), String> {
        let team = expect.team.ok_or("ArtCraft Launcher has no macOS signing team recorded for this app, so it wasn't installed here")?;
        let package = package.to_str().ok_or("unusual characters in the macOS package path")?;
        let deadline = Duration::from_secs(60);
        let mut signature = process::command(PKGUTIL);
        signature.args(["--check-signature", package]).env("LC_ALL", "C");
        let signature = process::run_command(signature, PKGUTIL, deadline)?;
        let team_suffix = format!(" ({team})");
        if !signature.lines().map(str::trim).any(|line| line.starts_with("1. Developer ID Installer: ") && line.ends_with(&team_suffix))
            || !signature.lines().map(str::trim).any(|line| line == "Notarization: trusted by the Apple notary service")
        {
            return Err("The macOS package did not pass installer identity and notarization checks.".into());
        }
        let assessment = process::run(SPCTL, &["--assess", "--type", "install", "--ignore-cache", "--no-cache", "--raw", package], deadline)?;
        if !super::macos_verify::assessment_accepted(&assessment) {
            return Err("macOS did not accept the signed installer package.".into());
        }
        let stage = tempfile::tempdir_in(&paths.cache).map_err(|error| format!("couldn't stage the macOS package ({error})"))?;
        let stage_path = stage.path().canonicalize().map_err(|error| error.to_string())?;
        let expanded = stage_path.join("expanded");
        let area = stage_path.to_str().ok_or("unusual characters in the staging path")?;
        let expanded_path = expanded.to_str().ok_or("unusual characters in the expanded staging path")?;
        let mut unpack = process::command(SANDBOX);
        unpack
            .args(["-D", &format!("PACKAGE_STAGE={area}"), "-p", PROFILE, PKGUTIL, "--expand-full", package, expanded_path])
            .env("TMPDIR", &stage_path);
        process::run_command(unpack, SANDBOX, deadline)?;
        let components = super::app_pkg::read_components(&expanded)?;
        let payloads: Vec<PathBuf> = components.iter().map(|component| component.payload.clone()).collect();
        for component in &components {
            super::app_pkg::check_destinations(&component.location, &component.payload)?;
        }
        let app_dir = super::app_pkg::single_app(&payloads)?;
        if !super::app_pkg::application_at_destination(&components, &app_dir) {
            return Err("The package does not contain an app directly inside /Applications.".into());
        }
        let home = app_dir.parent().ok_or("The package installs no app in /Applications.")?;
        let dir = applications_dir(existing, destination)?;
        // The companions land before the app: if one is refused or its copy fails, the app
        // stays as it was; if the app then fails, the companions roll back, so a failed
        // update changes nothing and never leaves a new app with half its accessories.
        let placed = super::install_pkg_companions(&components, home, &app_dir, &dir, previous, ditto_copy, rename_fs)?;
        let dest = match copy_app(app, home, existing, destination, None, expect) {
            Ok(dest) => dest,
            Err(error) => {
                if let Err(why) = placed.rollback() {
                    return Err(format!("{error}; the previous companions couldn't be restored ({why})"));
                }
                return Err(error);
            }
        };
        Ok((dest, placed.commit()))
    }

    /// Copies one approved companion the way bundles travel: forks, attributes and links intact.
    fn ditto_copy(src: &Path, staged: &Path) -> Result<(), String> {
        let (Some(src_s), Some(staged_s)) = (src.to_str(), staged.to_str()) else { return Err("unusual characters in a path".into()) };
        process::run(DITTO, &["--rsrc", "--extattr", "--noacl", src_s, staged_s], Duration::from_secs(600))
            .map(|_| ())
            .map_err(|reason| format!("couldn't copy the app companion: {reason}"))
    }

    fn exact_directory(path: &Path, expected: &[&str]) -> bool {
        if !std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir()) {
            return false;
        }
        let Ok(entries) = std::fs::read_dir(path) else { return false };
        let mut found = 0;
        for entry in entries {
            let Ok(entry) = entry else { return false };
            if !entry.file_name().to_str().is_some_and(|name| expected.contains(&name))
                || !entry.file_type().is_ok_and(|kind| kind.is_file() || kind.is_dir())
            {
                return false;
            }
            found += 1;
        }
        found == expected.len()
    }

    const DEFAULT_ZIP_BYTES: u64 = 768 * 1024 * 1024;

    fn zip_extraction_limits(bundle: &str, framework_links: bool) -> (usize, u64) {
        // These exact signed archives exceed the generic limits. Their recipes pin the bytes.
        match (framework_links, bundle) {
            (true, "GitHub Desktop.app") => (4096, 1_211_690_181),
            (true, "iTerm.app") => (4500, DEFAULT_ZIP_BYTES),
            (true, "Itsycal.app") => (166, 3_033_757),
            (true, "Stellarium.app") => (4473, 877_976_263),
            _ => (4096, DEFAULT_ZIP_BYTES),
        }
    }

    pub(super) fn extract_app_zip(archive: &Path, unpacked: &Path, bundle: &str, framework_links: bool) -> Result<(), String> {
        use std::io::Read;
        use std::os::unix::fs::PermissionsExt;
        use std::path::Component;

        let (max_files, max_extracted_bytes) = zip_extraction_limits(bundle, framework_links);
        let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
        if file.metadata().map_err(|e| e.to_string())?.len() > DEFAULT_ZIP_BYTES {
            return Err("The app ZIP is too large.".into());
        }
        let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("couldn't read the app ZIP ({e})"))?;
        if zip.len() > max_files {
            return Err("The app ZIP has too many files.".into());
        }
        let mut total = 0u64;
        let mut entries = std::collections::BTreeSet::new();
        let mut links = Vec::new();
        for index in 0..zip.len() {
            let mut entry = zip.by_index(index).map_err(|e| e.to_string())?;
            let name = entry.name().map_err(|e| e.to_string())?;
            let relative = Path::new(if entry.is_dir() { name.trim_end_matches('/') } else { &name });
            let mut components = relative.components();
            let mode = entry.unix_mode().unwrap_or(0);
            let file_type = mode & 0o170000;
            // The older ZIP has this one Finder sidecar outside its bundle. The current ZIP
            // includes AppleDouble records directly beside app files. They are metadata, not files
            // in the signed bundle: materializing them breaks macOS resource sealing.
            let legacy_keycastr_sidecar =
                framework_links && bundle == "KeyCastr.app" && name == "__MACOSX/KeyCastr.app/Contents/Resources/._KeyCastrStatusItemInactive.png";
            let netnewswire_sidecar = framework_links && bundle == "NetNewsWire.app" && name == "__MACOSX/._NetNewsWire.app";
            // The two reviewed Loop archives use only these external AppleDouble records.
            let loop_sidecar = bundle == "Loop.app"
                && matches!(
                    name.as_ref(),
                    "__MACOSX/._Loop.app"
                        | "__MACOSX/Loop.app/Contents/Resources/._Defaults_Defaults.bundle"
                        | "__MACOSX/Loop.app/Contents/Resources/._ZIPFoundation_ZIPFoundation.bundle"
                );
            let appledouble =
                loop_sidecar || (framework_links && relative.file_name().and_then(|name| name.to_str()).is_some_and(|name| name.starts_with("._")));
            // The reviewed Hidden Bar ZIPs mirror their bundle's AppleDouble metadata under __MACOSX.
            let hidden_bar_metadata = framework_links
                && bundle == "Hidden Bar.app"
                && (relative == Path::new("__MACOSX") || relative.starts_with("__MACOSX/Hidden Bar.app"))
                && (entry.is_dir() || appledouble);
            const SWIFTBAR_SIDECAR: &str = "__MACOSX/SwiftBar.app/Contents/Library/LoginItems/LaunchAtLoginHelper.app/Contents/._Info.plist";
            let swiftbar_metadata = framework_links
                && bundle == "SwiftBar.app"
                && (name == SWIFTBAR_SIDECAR || (entry.is_dir() && SWIFTBAR_SIDECAR.starts_with(name.as_ref())));
            let itsycal_metadata = framework_links && bundle == "Itsycal.app" && itsycal_localization_metadata(name.as_ref(), entry.is_dir());
            let mirrored_metadata = hidden_bar_metadata || swiftbar_metadata || itsycal_metadata;
            let dyad_git_root = dyad_git_link_root(bundle, relative);
            let is_dyad_git_link = dyad_git_root.is_some();
            let stellarium_target = stellarium_library_link(bundle, relative);
            let link_root = if framework_links && file_type == 0o120000 && !entry.is_dir() {
                framework_root(bundle, relative)
                    .or(dyad_git_root)
                    .or_else(|| stellarium_target.map(|_| Path::new(bundle).join("Contents/Frameworks")))
            } else {
                None
            };
            if name.contains(['\\', ':'])
                || name.chars().any(char::is_control)
                || name.split('/').any(|part| part == "." || part == "..")
                || (components.next() != Some(Component::Normal(bundle.as_ref()))
                    && !legacy_keycastr_sidecar
                    && !netnewswire_sidecar
                    && !loop_sidecar
                    && !mirrored_metadata)
                || (appledouble && (file_type != 0o100000 || entry.is_dir()))
                || (!matches!(file_type, 0 | 0o100000 | 0o040000) && link_root.is_none())
                || (file_type == 0o040000 && !entry.is_dir())
                || (relative == Path::new(bundle) && !entry.is_dir())
                || !entries.insert(relative.to_string_lossy().to_lowercase())
            {
                return Err("The app ZIP has a path, link or entry outside the expected bundle layout.".into());
            }
            let output = unpacked.join(relative);
            if entry.is_dir() {
                if !mirrored_metadata {
                    std::fs::create_dir_all(output).map_err(|e| e.to_string())?;
                }
                continue;
            }
            let size = entry.size();
            total = total.checked_add(size).filter(|n| *n <= max_extracted_bytes).ok_or("The unpacked app ZIP is too large.")?;
            if appledouble {
                let mut header = [0u8; 8];
                const APPLEDOUBLE_V2: [u8; 8] = [0, 5, 0x16, 7, 0, 2, 0, 0];
                if size < 26 || entry.read_exact(&mut header).is_err() || header != APPLEDOUBLE_V2 {
                    return Err("The app ZIP contains an invalid AppleDouble sidecar.".into());
                }
                continue;
            }
            let parent = output.parent().ok_or("The app ZIP has no bundle folder.")?;
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            if let Some(link_root) = link_root {
                // Write the ordinary files and prepare every parent directory before making any links.
                // Nothing from this or a later archive entry can be written through a link.
                let mut target = String::new();
                if size == 0
                    || size > 1024
                    || (&mut entry).take(size + 1).read_to_string(&mut target).map_err(|e| e.to_string())? as u64 != size
                    || target.contains(['\\', ':'])
                    || target.chars().any(char::is_control)
                    || target.split('/').any(|part| part.is_empty() || part == "." || part == "..")
                    || !Path::new(&target).components().all(|part| matches!(part, Component::Normal(_)))
                    || (is_dyad_git_link && !matches!(target.as_str(), "git" | "git-remote-http"))
                    || stellarium_target.is_some_and(|expected| target != expected)
                {
                    return Err("The app ZIP contains an invalid link target.".into());
                }
                links.push((output, target, unpacked.join(link_root)));
                continue;
            }
            let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(output).map_err(|e| e.to_string())?;
            if std::io::copy(&mut (&mut entry).take(size.saturating_add(1)), &mut file).map_err(|e| e.to_string())? != size {
                return Err("The app ZIP has an unexpected unpacked size.".into());
            }
            file.set_permissions(std::fs::Permissions::from_mode(if mode & 0o111 != 0 { 0o755 } else { 0o644 })).map_err(|e| e.to_string())?;
        }
        for (link, target, _) in &links {
            std::os::unix::fs::symlink(target, link).map_err(|e| e.to_string())?;
        }
        for (link, _, link_root) in links {
            let resolved = std::fs::canonicalize(link).map_err(|e| format!("The app ZIP contains an unresolved link ({e})."))?;
            let link_root = std::fs::canonicalize(link_root).map_err(|e| e.to_string())?;
            if !resolved.starts_with(link_root) {
                return Err("The app ZIP contains a link outside its permitted directory.".into());
            }
        }
        Ok(())
    }

    fn framework_root(bundle: &str, relative: &Path) -> Option<PathBuf> {
        use std::path::Component;

        let roots = Path::new(bundle).join("Contents").join("Frameworks");
        let mut parts = relative.strip_prefix(&roots).ok()?.components();
        let Component::Normal(framework) = parts.next()? else { return None };
        if Path::new(framework).extension()? != "framework" || parts.next().is_none() {
            return None;
        }
        Some(roots.join(framework))
    }

    fn itsycal_localization_metadata(name: &str, directory: bool) -> bool {
        // The reviewed archives contain Finder metadata only for these localized menu files.
        const RESOURCES: &str = "__MACOSX/Itsycal.app/Contents/Resources/";
        const LANGUAGES: [&str; 6] = ["cs", "de", "fr", "it", "ko", "zh-Hans"];
        (directory && RESOURCES.starts_with(name))
            || LANGUAGES.iter().any(|lang| {
                let folder = format!("{RESOURCES}{lang}.lproj/");
                if directory { name == folder } else { name.strip_prefix(&folder) == Some("._MainMenu.strings") }
            })
    }

    fn stellarium_library_link(bundle: &str, relative: &Path) -> Option<&'static str> {
        if bundle != "Stellarium.app" || relative.parent()? != Path::new("Stellarium.app/Contents/Frameworks") {
            return None;
        }
        // The reviewed archives ship these two names for one signed library.
        match relative.file_name()?.to_str()? {
            "libShowMySky-Qt6.dylib" => Some("libShowMySky-Qt6.15.dylib"),
            "libShowMySky-Qt6.15.dylib" => Some("libShowMySky-Qt6.15.0.0.dylib"),
            _ => None,
        }
    }

    fn dyad_git_link_root(bundle: &str, relative: &Path) -> Option<PathBuf> {
        let root = Path::new("dyad.app/Contents/Resources/git/libexec/git-core");
        let name = relative.file_name()?.to_str()?;
        (bundle == "dyad.app" && relative.parent() == Some(root) && name.starts_with("git-") && name != "git-remote-http").then(|| root.to_path_buf())
    }

    #[cfg(test)]
    #[test]
    fn ruffle_tar_accepts_regular_bundle_files_but_rejects_aliases() {
        use std::os::unix::fs::PermissionsExt;

        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("ruffle.tar.gz");
        let executable = "Ruffle.app/Contents/MacOS/ruffle";
        for (index, (name, kind, accepted)) in [
            (executable, tar::EntryType::Regular, true),
            (executable, tar::EntryType::Symlink, false),
            ("Other.app/Contents/MacOS/ruffle", tar::EntryType::Regular, false),
        ]
        .into_iter()
        .enumerate()
        {
            let output = root.path().join(index.to_string());
            std::fs::create_dir(&output).unwrap();
            let file = std::fs::File::create(&archive).unwrap();
            let mut builder = tar::Builder::new(flate2::write::GzEncoder::new(file, flate2::Compression::fast()));
            let mut header = tar::Header::new_ustar();
            header.set_entry_type(kind);
            header.set_mode(0o755);
            if kind.is_symlink() {
                header.set_size(0);
                builder.append_link(&mut header, name, "other").unwrap();
            } else {
                header.set_size(1);
                builder.append_data(&mut header, name, &b"x"[..]).unwrap();
            }
            builder.into_inner().unwrap().finish().unwrap();
            assert_eq!(extract_ruffle_tar(&archive, &output).is_ok(), accepted);
            if accepted {
                let copied = output.join(executable);
                assert_eq!(std::fs::read(&copied).unwrap(), b"x");
                assert_ne!(copied.metadata().unwrap().permissions().mode() & 0o111, 0);
            } else {
                assert_eq!(std::fs::read_dir(&output).unwrap().count(), 0);
            }
        }
    }

    #[cfg(test)]
    #[test]
    fn dyad_zip_confines_bundled_git_links() {
        use zip::write::SimpleFileOptions;

        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("app.zip");
        let git = "dyad.app/Contents/Resources/git/libexec/git-core";
        for (index, (link, target, accepted)) in [
            (format!("{git}/git-fetch"), "git", true),
            (format!("{git}/git-fetch"), "../git", false),
            (format!("{git}/git-fetch"), "other", false),
            (format!("{git}/subdir/git-fetch"), "git", false),
            (format!("{git}/git-remote-http"), "git", false),
        ]
        .into_iter()
        .enumerate()
        {
            let output = root.path().join(index.to_string());
            std::fs::create_dir(&output).unwrap();
            let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
            for name in ["git", "other"] {
                writer.start_file(format!("{git}/{name}"), SimpleFileOptions::default()).unwrap();
            }
            writer.add_symlink(&link, target, SimpleFileOptions::default()).unwrap();
            writer.finish().unwrap();
            assert_eq!(extract_app_zip(&archive, &output, "dyad.app", true).is_ok(), accepted, "{link} -> {target}");
        }
    }

    #[cfg(test)]
    #[test]
    fn stellarium_zip_preserves_only_the_reviewed_library_aliases() {
        use zip::write::SimpleFileOptions;

        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("stellarium.zip");
        let lib = "Stellarium.app/Contents/Frameworks";
        for (index, (alias, target, framework_links, accepted)) in [
            ("libShowMySky-Qt6.dylib", "libShowMySky-Qt6.15.dylib", true, true),
            ("libShowMySky-Qt6.dylib", "other.dylib", true, false),
            ("unreviewed.dylib", "libShowMySky-Qt6.15.dylib", true, false),
            ("libShowMySky-Qt6.dylib", "libShowMySky-Qt6.15.dylib", false, false),
        ]
        .into_iter()
        .enumerate()
        {
            let output = root.path().join(index.to_string());
            std::fs::create_dir(&output).unwrap();
            let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
            for name in ["libShowMySky-Qt6.15.0.0.dylib", "other.dylib"] {
                writer.start_file(format!("{lib}/{name}"), SimpleFileOptions::default()).unwrap();
            }
            writer.add_symlink(format!("{lib}/libShowMySky-Qt6.15.dylib"), "libShowMySky-Qt6.15.0.0.dylib", SimpleFileOptions::default()).unwrap();
            writer.add_symlink(format!("{lib}/{alias}"), target, SimpleFileOptions::default()).unwrap();
            writer.finish().unwrap();
            assert_eq!(extract_app_zip(&archive, &output, "Stellarium.app", framework_links).is_ok(), accepted, "{alias} -> {target}");
            if accepted {
                assert_eq!(
                    output.join(lib).join(alias).canonicalize().unwrap(),
                    output.join(lib).join("libShowMySky-Qt6.15.0.0.dylib").canonicalize().unwrap()
                );
            }
        }
    }

    #[cfg(test)]
    #[test]
    fn special_zip_limits_require_the_reviewed_framework_layout() {
        assert_eq!(zip_extraction_limits("GitHub Desktop.app", true), (4096, 1_211_690_181));
        assert_eq!(zip_extraction_limits("Stellarium.app", true), (4473, 877_976_263));
        for bundle in ["GitHub Desktop.app", "Stellarium.app"] {
            assert_eq!(zip_extraction_limits(bundle, false), (4096, DEFAULT_ZIP_BYTES));
        }
        assert_eq!(zip_extraction_limits("Other.app", true), (4096, DEFAULT_ZIP_BYTES));
    }

    #[cfg(test)]
    #[test]
    fn mac_app_zip_rejects_outside_paths_and_symlinks() {
        use zip::write::SimpleFileOptions;

        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("app.zip");
        let output = root.path().join("unpacked");
        std::fs::create_dir(&output).unwrap();
        for name in ["Godot.app/../../outside", "/Godot.app/Contents/Info.plist", "Other.app/Contents/file", "Godot.app"] {
            let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
            writer.start_file(name, SimpleFileOptions::default()).unwrap();
            writer.finish().unwrap();
            assert!(extract_app_zip(&archive, &output, "Godot.app", false).is_err(), "{name}");
        }
        let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
        writer.add_symlink("Godot.app/Contents/link", "../../outside", SimpleFileOptions::default()).unwrap();
        writer.finish().unwrap();
        assert!(extract_app_zip(&archive, &output, "Godot.app", false).is_err());
        assert!(!root.path().join("outside").exists());
        assert_eq!(std::fs::read_dir(output).unwrap().count(), 0);
    }

    #[cfg(test)]
    #[test]
    fn keycastr_zip_confines_framework_links_and_ignores_the_known_finder_metadata() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;

        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("app.zip");
        const FRAMEWORK: &str = "KeyCastr.app/Contents/Frameworks/X.framework";
        let options = SimpleFileOptions::default().unix_permissions(0o644);
        let sidecar_header = [0, 5, 0x16, 7, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let cases = [
            ("Versions/Current/Binary", false, true),
            ("../Elsewhere", false, false),
            ("/etc/passwd", false, false),
            ("Versions/Current/Missing", false, false),
            ("Versions/Current/Binary", true, false),
        ];
        for (index, (target, child_through_link, expected)) in cases.into_iter().enumerate() {
            let output = root.path().join(index.to_string());
            std::fs::create_dir(&output).unwrap();
            let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
            writer.add_symlink(format!("{FRAMEWORK}/Binary"), target, options).unwrap();
            writer.add_symlink(format!("{FRAMEWORK}/Versions/Current"), "A", options).unwrap();
            writer.start_file(format!("{FRAMEWORK}/Versions/A/Binary"), options).unwrap();
            writer.write_all(b"fixture").unwrap();
            writer.start_file("__MACOSX/KeyCastr.app/Contents/Resources/._KeyCastrStatusItemInactive.png", options).unwrap();
            writer.write_all(&sidecar_header).unwrap();
            writer.start_file(format!("{FRAMEWORK}/Versions/A/._Binary"), options).unwrap();
            writer.write_all(&sidecar_header).unwrap();
            if child_through_link {
                writer.start_file(format!("{FRAMEWORK}/Versions/Current/external-data"), options).unwrap();
            }
            writer.finish().unwrap();
            assert_eq!(extract_app_zip(&archive, &output, "KeyCastr.app", true).is_ok(), expected, "{target}");
            assert!(!output.join("__MACOSX").exists());
            assert!(!output.join(FRAMEWORK).join("Versions/A/._Binary").exists());
            if expected {
                assert_eq!(std::fs::read(output.join(FRAMEWORK).join("Binary")).unwrap(), b"fixture");
            }
        }
    }

    #[cfg(test)]
    #[test]
    fn loop_zip_ignores_only_well_formed_reviewed_sidecars() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;

        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("loop.zip");
        let sidecar_header = [0, 5, 0x16, 7, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        for (index, (name, content, expected)) in [
            ("__MACOSX/._Loop.app", sidecar_header.as_slice(), true),
            ("__MACOSX/Loop.app/Contents/Resources/._Defaults_Defaults.bundle", sidecar_header.as_slice(), true),
            ("__MACOSX/._Loop.app", b"invalid", false),
            ("__MACOSX/._Other.app", sidecar_header.as_slice(), false),
        ]
        .into_iter()
        .enumerate()
        {
            let output = root.path().join(index.to_string());
            std::fs::create_dir(&output).unwrap();
            let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
            let options = SimpleFileOptions::default().unix_permissions(0o644);
            writer.start_file("Loop.app/Contents/Info.plist", options).unwrap();
            writer.write_all(b"fixture").unwrap();
            writer.start_file(name, options).unwrap();
            writer.write_all(content).unwrap();
            writer.finish().unwrap();
            assert_eq!(extract_app_zip(&archive, &output, "Loop.app", false).is_ok(), expected, "{name}");
            assert!(!output.join("__MACOSX").exists());
        }
    }

    #[cfg(test)]
    #[test]
    fn menu_bar_zip_ignores_only_reviewed_mirrored_appledouble() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;

        let root = tempfile::tempdir().unwrap();
        let archive = root.path().join("menu-bar.zip");
        let options = SimpleFileOptions::default().unix_permissions(0o644);
        let mut sidecar = [0; 26];
        sidecar[..8].copy_from_slice(&[0, 5, 0x16, 7, 0, 2, 0, 0]);
        let cases = [
            ("Hidden Bar.app", "Contents/._Info.plist", sidecar.as_slice(), true),
            ("Hidden Bar.app", "Contents/._Info.plist", b"invalid", false),
            ("Hidden Bar.app", "Contents/Info.plist", sidecar.as_slice(), false),
            ("Hidden Bar.app", "../Other.app/Contents/._Info.plist", sidecar.as_slice(), false),
            ("SwiftBar.app", "Contents/Library/LoginItems/LaunchAtLoginHelper.app/Contents/._Info.plist", sidecar.as_slice(), true),
            ("SwiftBar.app", "Contents/._Info.plist", sidecar.as_slice(), false),
        ];
        for (index, (bundle, suffix, content, accepted)) in cases.into_iter().enumerate() {
            let output = root.path().join(index.to_string());
            std::fs::create_dir(&output).unwrap();
            let mut writer = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
            writer.start_file(format!("{bundle}/Contents/Info.plist"), options).unwrap();
            writer.write_all(b"fixture").unwrap();
            writer.add_directory("__MACOSX/", options).unwrap();
            writer.add_directory(format!("__MACOSX/{bundle}/"), options).unwrap();
            let name = format!("__MACOSX/{bundle}/{suffix}");
            writer.start_file(&name, options).unwrap();
            writer.write_all(content).unwrap();
            writer.finish().unwrap();
            assert_eq!(extract_app_zip(&archive, &output, bundle, true).is_ok(), accepted, "{name}");
            assert!(!output.join("__MACOSX").exists());
        }
    }

    /// LocalAI 5.1.0 renamed `local-ai-launcher.app` to `LocalAI.app`: both DMGs must yield their app.
    #[cfg(test)]
    #[test]
    fn localai_disk_images_yield_the_app_under_its_old_and_new_name() {
        use artcraft_launcher_core::curated::LOCALAI;

        for (name, label) in [("LocalAI", "5.1.0"), ("local-ai-launcher", "5.0.1")] {
            let root = tempfile::tempdir().unwrap();
            let mount = root.path().join("mount");
            let destination = root.path().join("Applications");
            let contents = mount.join(format!("{name}.app/Contents"));
            std::fs::create_dir_all(&contents).unwrap();
            std::fs::create_dir_all(&destination).unwrap();
            let plist = plist::Dictionary::from_iter([
                ("CFBundleIdentifier", plist::Value::String("io.localai.launcher".into())),
                ("CFBundleShortVersionString", plist::Value::String(label.into())),
            ]);
            plist::Value::Dictionary(plist).to_file_xml(contents.join("Info.plist")).unwrap();
            let result = copy_app(&LOCALAI, &mount, None, Some(&destination), None, &Expect { team: None, version: None });
            assert_eq!(result, Ok(destination.join(format!("{name}.app"))), "{name}");
        }
    }

    /// Copies the `.app` from a mounted or extracted package, verifies it and swaps it into Applications.
    #[cfg(test)]
    #[test]
    fn logseq_db_cannot_replace_a_file_edition_bundle() {
        let root = tempfile::tempdir().unwrap();
        let mount = root.path().join("mount");
        let destination = root.path().join("Applications");
        let make_bundle = |parent: &Path, version: &str| {
            let path = parent.join("Logseq.app");
            let contents = path.join("Contents");
            std::fs::create_dir_all(&contents).unwrap();
            let plist = plist::Dictionary::from_iter([
                ("CFBundleIdentifier", plist::Value::String("com.logseq.logseq".into())),
                ("CFBundleShortVersionString", plist::Value::String(version.into())),
            ]);
            plist::Value::Dictionary(plist).to_file_xml(contents.join("Info.plist")).unwrap();
            path
        };
        let legacy = make_bundle(&destination, "0.10.15");
        make_bundle(&mount, "2.0.2");
        let old_plist = std::fs::read(legacy.join("Contents/Info.plist")).unwrap();
        let rejected = copy_app(
            &artcraft_launcher_core::curated::LOGSEQ_DB,
            &mount,
            None,
            Some(&destination),
            Some(&legacy),
            &Expect { team: None, version: None },
        );
        assert!(rejected.unwrap_err().contains("already exists"));
        assert_eq!(std::fs::read(legacy.join("Contents/Info.plist")).unwrap(), old_plist);
    }

    fn copy_app(
        app: &CraftApp,
        mount: &Path,
        existing: Option<&Installed>,
        destination: Option<&Path>,
        approved_replace: Option<&Path>,
        expect: &Expect<'_>,
    ) -> Result<PathBuf, String> {
        copy_app_then(app, mount, existing, destination, approved_replace, expect, &mut || Ok(()))
    }

    /// [`copy_app`], calling `copied` once the app is out of `mount`: its `Err` places nothing.
    fn copy_app_then(
        app: &CraftApp,
        mount: &Path,
        existing: Option<&Installed>,
        destination: Option<&Path>,
        approved_replace: Option<&Path>,
        expect: &Expect<'_>,
        copied: &mut dyn FnMut() -> Result<(), String>,
    ) -> Result<PathBuf, String> {
        let prusa = artcraft_launcher_core::curated::PRUSA_SLICER;
        let mount = if (app.id, app.repo) == (prusa.id, prusa.repo) {
            let nested = mount.join("Original Prusa Drivers");
            if !std::fs::symlink_metadata(&nested).is_ok_and(|metadata| metadata.is_dir()) {
                return Err("the disk image does not contain the expected PrusaSlicer directory".into());
            }
            nested
        } else {
            mount.to_path_buf()
        };
        let (src, bundle) = app
            .mac_bundle_names()
            .map(|n| {
                let bundle = format!("{n}.app");
                (mount.join(&bundle), bundle)
            })
            .find(|(src, _)| std::fs::symlink_metadata(src).is_ok_and(|m| m.is_dir()))
            .ok_or_else(|| "the disk image does not contain an app directory".to_string())?;
        crate::detect::macos::read_bundle(app, &src).ok_or("the disk image doesn't contain the app")?;
        let dir = applications_dir(existing, destination)?;
        let dest = destination_for(app, &dir, &bundle, existing, approved_replace)?;
        let staging = super::staging_dir(&dir)?;
        let staged = staging.path().join(&bundle);
        copy_bundle(&src, &staged)?;
        copied()?;
        let found = crate::detect::macos::read_bundle(app, &staged).ok_or("the copied app is incomplete")?;
        check_and_swap(app, &staged, &dest, &found, expect, process::run_with_output)?;
        Ok(dest)
    }

    /// Where `bundle` goes in `dir`, refusing to write over anything the launcher didn't put there.
    pub(super) fn destination_for(
        app: &CraftApp,
        dir: &Path,
        bundle: &str,
        existing: Option<&Installed>,
        approved_replace: Option<&Path>,
    ) -> Result<PathBuf, String> {
        let dest = existing.filter(|i| i.source == InstallSource::MacApp).map_or_else(|| dir.join(bundle), |i| PathBuf::from(&i.location));
        if let Some(approved) = approved_replace
            && dest != approved
        {
            return Err(format!("{} already exists and wasn't installed by Sh*ftAnything", dest.display()));
        }
        let logseq_db = artcraft_launcher_core::curated::LOGSEQ_DB;
        // The file edition shares the bundle name and ID. A generic overwrite confirmation is
        // not permission to replace it with the database edition.
        let protect_logseq_edition = (app.id, app.repo) == (logseq_db.id, logseq_db.repo);
        if (protect_logseq_edition || approved_replace.is_none_or(|approved| approved != dest))
            && std::fs::symlink_metadata(&dest).is_ok()
            && (std::fs::symlink_metadata(&dest).is_ok_and(|m| m.file_type().is_symlink()) || crate::detect::macos::read_bundle(app, &dest).is_none())
        {
            return Err(format!("{} already exists and wasn't installed by Sh*ftAnything", dest.display()));
        }
        Ok(dest)
    }

    /// A copy of an app bundle with its signature data, without the source's ACLs.
    pub(super) fn copy_bundle(src: &Path, staged: &Path) -> Result<(), String> {
        let (Some(src_s), Some(staged_s)) = (src.to_str(), staged.to_str()) else { return Err("unusual characters in a path".into()) };
        // A non-Mach-O library may carry its code signature in extended attributes.
        // ditto(1): --rsrc preserves forks, --extattr preserves attributes; --noacl
        // still excludes source ACLs. Verification below remains mandatory before swap.
        process::run(DITTO, &["--rsrc", "--extattr", "--noacl", src_s, staged_s], Duration::from_secs(600))
            .map_err(|reason| format!("couldn't copy the app: {reason}"))?;
        if !std::fs::symlink_metadata(staged).is_ok_and(|m| m.is_dir()) {
            return Err("the copied app is not an app directory".into());
        }
        strip_finder_metadata(staged)
    }

    /// The Finder metadata a signature never seals and `codesign --strict` refuses (#503): the
    /// `com.apple.FinderInfo` and `com.apple.ResourceFork` attributes, AppleDouble `._*` files and
    /// `__MACOSX` folders that a disk image or an archive built on another Mac can carry. They are
    /// taken off the private copy only, before it is verified, so what is checked is exactly what
    /// gets installed. No other attribute is touched (a detached signature of a non-Mach-O file
    /// lives in `com.apple.cs.*` ones), and nothing the copy links to is followed.
    fn strip_finder_metadata(staged: &Path) -> Result<(), String> {
        let path = staged.to_str().ok_or("unusual characters in a path")?;
        // `-r` walks the bundle, `-s` acts on a link itself; a file without the attribute is not an error.
        for name in ["com.apple.FinderInfo", "com.apple.ResourceFork"] {
            process::run(XATTR, &["-d", "-r", "-s", name, path], Duration::from_secs(600))
                .map_err(|reason| format!("couldn't clean the copied app: {reason}"))?;
        }
        let mut seen = 0;
        remove_apple_double(staged, &mut seen)
    }

    /// First bytes of an AppleDouble file (RFC 1740): the magic number `0x00051607`.
    const APPLE_DOUBLE_MAGIC: [u8; 4] = [0x00, 0x05, 0x16, 0x07];

    fn remove_apple_double(dir: &Path, seen: &mut usize) -> Result<(), String> {
        const MAX_ENTRIES: usize = 500_000;
        let unreadable = |error: std::io::Error| format!("couldn't clean the copied app: {error}");
        for entry in std::fs::read_dir(dir).map_err(unreadable)? {
            let entry = entry.map_err(unreadable)?;
            *seen += 1;
            if *seen > MAX_ENTRIES {
                return Err("the app has too many files, so it wasn't installed".into());
            }
            let path = entry.path();
            let kind = entry.file_type().map_err(unreadable)?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if kind.is_dir() {
                if name == "__MACOSX" {
                    std::fs::remove_dir_all(&path).map_err(unreadable)?;
                } else {
                    remove_apple_double(&path, seen)?;
                }
            } else if kind.is_file() && name.starts_with("._") {
                use std::io::Read;
                let mut head = [0u8; 4];
                let is_apple_double =
                    std::fs::File::open(&path).and_then(|mut file| file.read_exact(&mut head)).is_ok() && head == APPLE_DOUBLE_MAGIC;
                if is_apple_double {
                    std::fs::remove_file(&path).map_err(unreadable)?;
                }
            }
        }
        Ok(())
    }

    #[test]
    fn a_disk_image_that_stays_open_is_an_error_and_nothing_is_installed() {
        let mount = Path::new("/private/tmp/shiftanything-dmg-test");
        let mut calls = 0;
        // A forced detach that works is enough.
        assert!(close_image_with(mount, |args| if args.contains(&"-force") { Ok(String::new()) } else { Err("busy".into()) }).is_ok());
        let error = close_image_with(mount, |_| {
            calls += 1;
            Err("busy".into())
        })
        .unwrap_err();
        assert!(calls == 2 && error.contains("couldn't be closed") && error.contains("shiftanything-dmg-test"), "{error}");

        let root = tempfile::tempdir().unwrap();
        let (app, _) = detached_fixture(root.path());
        let applications = root.path().join("Applications");
        let source = root.path().join("mount");
        let stuck = |_: &Path| Err("still open".to_string());
        let expect = Expect { team: None, version: Some(&Version::new(1, 0, 0)) };
        let result = with_open_image(&source, stuck, |close| copy_app_then(app, &source, None, Some(&applications), None, &expect, close));
        assert_eq!(result, Err("still open".to_string()));
        assert!(std::fs::read_dir(&applications).unwrap().next().is_none());
        // A failure before the copy ends still says the image stayed open.
        let error = with_open_image::<()>(&source, stuck, |_| Err("bad package".into())).unwrap_err();
        assert!(error.contains("bad package") && error.contains("still open"), "{error}");
    }

    #[test]
    fn a_failed_attach_that_leaves_the_image_open_is_reported_and_not_retried() {
        let mut attempts = 0;
        let error = attach_with_retry(
            || {
                attempts += 1;
                Err("busy".into())
            },
            || Err("still open".into()),
            |_| {},
        )
        .unwrap_err();
        assert!(attempts == 1 && error.contains("busy") && error.contains("still open"), "{error}");
        // Closed cleanly, it is tried again.
        let mut left = 1;
        let attach = || {
            if left == 0 {
                return Ok(String::new());
            }
            left -= 1;
            Err("busy".into())
        };
        assert_eq!(attach_with_retry(attach, || Ok(()), |_| {}), Ok(()));
    }

    // These macOS regressions exercise Apple's real copy/signature tools. Their subprocess
    // setup can exceed 0.1s; no fixture executable or third-party app is launched.
    #[cfg(test)]
    fn detached_fixture(root: &Path) -> (&'static CraftApp, PathBuf) {
        let app = CraftApp::by_id("photocraft").unwrap();
        std::fs::create_dir(root.join("Applications")).unwrap();
        let bundle = root.join("mount/PhotoCraft.app");
        let contents = bundle.join("Contents");
        std::fs::create_dir_all(contents.join("MacOS")).unwrap();
        let plist = plist::Dictionary::from_iter([
            ("CFBundleIdentifier", plist::Value::String(app.bundle_id())),
            ("CFBundleExecutable", plist::Value::String("PhotoCraft".into())),
            ("CFBundleShortVersionString", plist::Value::String("1.0.0".into())),
        ]);
        plist::Value::Dictionary(plist).to_file_xml(contents.join("Info.plist")).unwrap();
        let source = root.join("owned.c");
        std::fs::write(&source, "int main(void) { return 0; }\n").unwrap();
        let output = std::process::Command::new("/usr/bin/clang").arg(&source).arg("-o").arg(contents.join("MacOS/PhotoCraft")).output().unwrap();
        assert!(output.status.success(), "clang: {}", String::from_utf8_lossy(&output.stderr));
        let nested = contents.join("MacOS/owned.dll");
        std::fs::write(&nested, "our detached-signature regression fixture\n").unwrap();
        let output = std::process::Command::new(CODESIGN)
            .args(["--force", "--sign", "-", "--identifier", "org.shiftanything.fixture.nested"])
            .arg(&nested)
            .output()
            .unwrap();
        assert!(output.status.success(), "sign nested: {}", String::from_utf8_lossy(&output.stderr));
        let output = std::process::Command::new(CODESIGN).args(["--force", "--sign", "-"]).arg(&bundle).output().unwrap();
        assert!(output.status.success(), "sign bundle: {}", String::from_utf8_lossy(&output.stderr));
        (app, bundle)
    }

    #[test]
    fn mac_copy_preserves_nested_detached_signatures() {
        let root = tempfile::tempdir().unwrap();
        let (app, source) = detached_fixture(root.path());
        let source_nested = source.join("Contents/MacOS/owned.dll");
        let check = |path: &Path| {
            let output = std::process::Command::new(CODESIGN).args(["--verify", "--deep", "--strict"]).arg(path).output().unwrap();
            assert!(output.status.success(), "{}: {}", path.display(), String::from_utf8_lossy(&output.stderr));
        };
        check(&source_nested);
        check(&source);
        let copied = copy_app(
            app,
            &root.path().join("mount"),
            None,
            Some(&root.path().join("Applications")),
            None,
            &Expect { team: None, version: Some(&Version::new(1, 0, 0)) },
        )
        .unwrap();
        let copied_nested = copied.join("Contents/MacOS/owned.dll");
        check(&copied_nested);
        check(&copied);
        // A preserved signature must still detect a changed nested payload.
        std::fs::write(&copied_nested, "changed fixture\n").unwrap();
        assert!(
            !std::process::Command::new(CODESIGN).args(["--verify", "--deep", "--strict"]).arg(&copied_nested).output().unwrap().status.success()
        );
    }

    /// A value `FinderInfo` really keeps: APFS drops an all-zero one as if it were never set.
    #[cfg(test)]
    const FINDER_INFO: &str = "4142434400000000000000000000000000000000000000000000000000000000";

    #[cfg(test)]
    fn set_finder_info(path: &Path) {
        process::run(XATTR, &["-w", "-x", "com.apple.FinderInfo", FINDER_INFO, path.to_str().unwrap()], Duration::from_secs(60)).unwrap();
    }

    /// Every `path: attribute` line `xattr` reports under `path`, links not followed.
    #[cfg(test)]
    fn attributes_under(path: &Path) -> String {
        process::run(XATTR, &["-r", "-s", path.to_str().unwrap()], Duration::from_secs(60)).unwrap()
    }

    #[cfg(test)]
    fn strict_verification_passes(bundle: &Path) -> bool {
        std::process::Command::new(CODESIGN).args(["--verify", "--deep", "--strict"]).arg(bundle).output().unwrap().status.success()
    }

    /// The shape of PhotoCraft 0.24.4's disk image (#503): Finder information on the executables
    /// and the folder around them, and a resource fork, none of which the signature seals.
    #[test]
    fn mac_copy_takes_off_finder_metadata_so_the_sealed_bundle_verifies() {
        let root = tempfile::tempdir().unwrap();
        let (app, source) = detached_fixture(root.path());
        let macos = source.join("Contents/MacOS");
        for path in [macos.clone(), macos.join("PhotoCraft"), macos.join("owned.dll")] {
            set_finder_info(&path);
        }
        std::fs::write(macos.join("owned.dll/..namedfork/rsrc"), "our resource fork\n").unwrap();
        assert!(!strict_verification_passes(&source), "the fixture must reproduce what Apple refuses");
        let copied = copy_app(
            app,
            &root.path().join("mount"),
            None,
            Some(&root.path().join("Applications")),
            None,
            &Expect { team: None, version: Some(&Version::new(1, 0, 0)) },
        )
        .unwrap();
        let left = attributes_under(&copied);
        assert!(!left.contains("com.apple.FinderInfo") && !left.contains("com.apple.ResourceFork"), "{left}");
        assert!(strict_verification_passes(&copied), "Apple's check must pass on the cleaned copy");
        // The source is never written to.
        assert!(attributes_under(&source).contains("com.apple.FinderInfo"));
    }

    /// Taking the Finder metadata off must not turn a bundle the production gate refuses into one it
    /// accepts: a copy signed ad hoc (no Developer ID, so not the catalog's Team) still stops at the
    /// identity check, after the cleaned copy passed the integrity one, and nothing is placed.
    #[test]
    fn mac_copy_with_finder_metadata_still_fails_for_a_signature_that_is_not_the_teams() {
        let root = tempfile::tempdir().unwrap();
        let (app, source) = detached_fixture(root.path());
        let macos = source.join("Contents/MacOS");
        for path in [macos.clone(), macos.join("PhotoCraft")] {
            set_finder_info(&path);
        }
        let applications = root.path().join("Applications");
        let error = copy_app(
            app,
            &root.path().join("mount"),
            None,
            Some(&applications),
            None,
            &Expect { team: app.mac_team, version: Some(&Version::new(1, 0, 0)) },
        )
        .unwrap_err();
        assert!(error.contains("developer identity"), "the integrity check passes after the cleanup, the identity one must refuse: {error}");
        assert!(std::fs::read_dir(&applications).unwrap().next().is_none(), "nothing may be placed");
    }

    /// The cleanup hides no tampering: a sealed file changed in a bundle that also carries Finder
    /// information is still refused by the signature check, which runs on the cleaned copy.
    #[test]
    fn mac_copy_with_finder_metadata_still_refuses_a_changed_sealed_file() {
        let root = tempfile::tempdir().unwrap();
        let (app, source) = detached_fixture(root.path());
        let nested = source.join("Contents/MacOS/owned.dll");
        set_finder_info(&source.join("Contents/MacOS"));
        std::fs::write(&nested, "a changed payload\n").unwrap();
        let applications = root.path().join("Applications");
        let error = copy_app(
            app,
            &root.path().join("mount"),
            None,
            Some(&applications),
            None,
            &Expect { team: app.mac_team, version: Some(&Version::new(1, 0, 0)) },
        )
        .unwrap_err();
        assert!(error.contains("signature integrity"), "{error}");
        assert!(std::fs::read_dir(&applications).unwrap().next().is_none(), "nothing may be placed");
    }

    /// Only the attributes the signature never seals go: any other one stays, and a link inside
    /// the bundle never leads the removal to a file outside it.
    #[test]
    fn mac_copy_keeps_other_attributes_and_never_follows_links_out_of_the_bundle() {
        let root = tempfile::tempdir().unwrap();
        let (app, source) = detached_fixture(root.path());
        let nested = source.join("Contents/MacOS/owned.dll");
        process::run(XATTR, &["-w", "com.example.keep", "kept", nested.to_str().unwrap()], Duration::from_secs(60)).unwrap();
        let outside = root.path().join("outside.txt");
        std::fs::write(&outside, "not part of the app\n").unwrap();
        set_finder_info(&outside);
        std::os::unix::fs::symlink(&outside, source.join("Contents/link-out")).unwrap();
        let copied = copy_app(
            app,
            &root.path().join("mount"),
            None,
            Some(&root.path().join("Applications")),
            None,
            &Expect { team: None, version: Some(&Version::new(1, 0, 0)) },
        )
        .unwrap();
        let left = attributes_under(&copied);
        assert!(left.contains("com.example.keep") && left.contains("com.apple.cs."), "{left}");
        assert!(attributes_under(&outside).contains("com.apple.FinderInfo"), "a link target outside the bundle was touched");
    }

    /// A `__MACOSX` or `._*` that is a link is left alone and never followed: what it points to, outside
    /// the bundle, stays whole.
    #[test]
    fn finder_cleanup_never_follows_a_macosx_or_apple_double_link() {
        let root = tempfile::tempdir().unwrap();
        let outside = root.path().join("outside");
        std::fs::create_dir_all(outside.join("folder")).unwrap();
        std::fs::write(outside.join("folder/keep"), "kept").unwrap();
        let apple_double = outside.join("._real");
        std::fs::write(&apple_double, APPLE_DOUBLE_MAGIC.iter().chain(&[0, 2, 0, 0]).copied().collect::<Vec<u8>>()).unwrap();
        let resources = root.path().join("App.app/Contents/Resources");
        std::fs::create_dir_all(&resources).unwrap();
        std::os::unix::fs::symlink(outside.join("folder"), resources.join("__MACOSX")).unwrap();
        std::os::unix::fs::symlink(&apple_double, resources.join("._link")).unwrap();
        strip_finder_metadata(&root.path().join("App.app")).unwrap();
        assert!(outside.join("folder/keep").exists() && apple_double.exists(), "a link target outside the bundle was touched");
        assert!(std::fs::symlink_metadata(resources.join("__MACOSX")).is_ok() && std::fs::symlink_metadata(resources.join("._link")).is_ok());
    }

    /// AppleDouble files and `__MACOSX` folders go; a file that only looks like one stays. (`ditto`
    /// already folds `._*` files of a disk image into attributes; an unpacked archive can still bring them.)
    #[test]
    fn finder_cleanup_removes_apple_double_files_and_macosx_folders_only() {
        let root = tempfile::tempdir().unwrap();
        let bundle = root.path().join("App.app");
        let resources = bundle.join("Contents/Resources");
        std::fs::create_dir_all(resources.join("__MACOSX/nested")).unwrap();
        std::fs::write(resources.join("__MACOSX/nested/x"), "x").unwrap();
        std::fs::write(resources.join("._icon"), APPLE_DOUBLE_MAGIC.iter().chain(&[0, 2, 0, 0]).copied().collect::<Vec<u8>>()).unwrap();
        std::fs::write(resources.join("._plain"), "plain text, not AppleDouble").unwrap();
        std::fs::write(resources.join("icon.png"), "kept").unwrap();
        strip_finder_metadata(&bundle).unwrap();
        assert!(!resources.join("__MACOSX").exists() && !resources.join("._icon").exists());
        assert!(resources.join("._plain").exists() && resources.join("icon.png").exists());
    }

    /// Unsigned fixtures are allowed only in test builds, never in production installs.
    pub(super) fn required_team(team: Option<&str>, test_build: bool) -> Result<Option<&str>, String> {
        if team.is_none() && !test_build {
            return Err("no macOS signing team was supplied, so the app wasn't installed".into());
        }
        Ok(team)
    }

    /// Every check must succeed before the old copy or its record can be changed.
    pub(super) fn check_and_swap(
        app: &CraftApp,
        bundle: &Path,
        destination: &Path,
        found: &Installed,
        expect: &Expect<'_>,
        run: impl FnMut(&str, &[&str], Duration) -> Result<process::RunOutput, String>,
    ) -> Result<(), String> {
        if let Some(team) = required_team(expect.team, cfg!(test))? {
            super::macos_verify::verify_with(app, bundle, team, run)?;
        }
        // An update: the team read from the NEW package must be the installed copy's (#495).
        if let Some(installed_team) = super::mac_publisher::take_expected_signer() {
            super::mac_publisher::new_package_signed_by(app, bundle, &installed_team, process::run_with_output)?;
        }
        if let Some(want) = expect.version {
            let exact_version = [artcraft_launcher_core::curated::DBEAVER_CE, artcraft_launcher_core::curated::KARING]
                .iter()
                .any(|recipe| (app.id, app.repo) == (recipe.id, recipe.repo));
            let matches = found.version.as_ref().is_some_and(|version| if exact_version { version == want } else { same_release(version, want) });
            if !matches {
                return Err(format!("the app inside isn't version {}, so it wasn't installed", super::version::label(want)));
            }
        }
        swap_into_place(bundle, destination)
    }

    /// Whether `bundle` has a valid Developer ID signature from `team`, nested code included. The
    /// requirement pins the signer, so a valid ad-hoc or other developer's signature fails it.
    /// Unlike a Gatekeeper assessment it needs no network.
    pub fn signed_by(bundle: &Path, team: &str) -> bool {
        let Some(path) = bundle.to_str() else { return false };
        if team.is_empty() || !team.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return false;
        }
        let requirement = format!("=anchor apple generic and certificate leaf[subject.OU] = \"{team}\"");
        process::capture(CODESIGN, &["--verify", "--deep", "-R", &requirement, path], Duration::from_secs(120)).is_some()
    }

    /// Whether a bundle's version is the release's. A bundle that reports only the numbers
    /// (`CFBundleShortVersionString`) matches a pre-release with the same numbers.
    pub(super) fn same_release(found: &Version, release: &Version) -> bool {
        (found.major, found.minor, found.patch) == (release.major, release.minor, release.patch) && (found.pre.is_empty() || found.pre == release.pre)
    }

    /// Moves an app to the user's Trash (so it can be put back).
    pub fn move_to_trash(path: &Path) -> Result<(), String> {
        let trash = dirs::home_dir().ok_or("no home folder")?.join(".Trash");
        move_to_trash_in(path, &trash)
    }

    /// Move into an explicitly selected trash directory (also used by isolated verification).
    pub fn move_to_trash_in(path: &Path, trash: &Path) -> Result<(), String> {
        let name = path.file_name().ok_or("not an app")?;
        let mut dest = trash.join(name);
        if dest.exists() {
            dest = trash.join(format!("{} {}", name.to_string_lossy(), crate::now()));
        }
        std::fs::rename(path, &dest).map_err(|e| format!("couldn't move {} to Trash ({e}). Remove it in Finder instead.", path.display()))
    }
}

/// FreeBSD: the release tarball holds a `/usr/local`-style tree (`bin/<app>`,
/// `share/applications`, icons). Older releases had the files flat in one folder; those are laid
/// out the same way first.
#[cfg(unix)]
#[allow(dead_code)]
mod tree {
    use super::{CraftApp, Path, PathBuf, single_top_folder};

    /// Unpacks `file` and returns a staging folder laid out like `/usr/local`.
    pub fn unpack(app: &CraftApp, file: &Path, staging: &Path) -> Result<PathBuf, String> {
        let _ = std::fs::remove_dir_all(staging);
        std::fs::create_dir_all(staging).map_err(|e| format!("couldn't create {} ({e})", staging.display()))?;
        let gz = std::fs::File::open(file).map_err(|e| e.to_string())?;
        let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(gz));
        archive.set_preserve_permissions(true);
        unpack_entries(&mut archive, staging)?;
        let top = single_top_folder(staging)?;
        if top.join("bin").join(app.id).is_file() {
            return Ok(top);
        }
        // Flat layout: put each file where /usr/local keeps it.
        // Ensure tree is a fresh directory and not an archive-created symlink or directory (CWE-59).
        let tree = staging.join("tree");
        if let Ok(m) = std::fs::symlink_metadata(&tree) {
            if m.file_type().is_symlink() || !m.is_dir() {
                let _ = std::fs::remove_file(&tree);
            } else {
                let _ = std::fs::remove_dir_all(&tree);
            }
        }
        std::fs::create_dir_all(&tree).map_err(|e| e.to_string())?;
        let id = app.bundle_id();
        for (from, to) in [
            (top.join(app.id), tree.join("bin").join(app.id)),
            (top.join(format!("{}-cli", app.id)), tree.join("bin").join(format!("{}-cli", app.id))),
            (top.join(format!("{id}.desktop")), tree.join("share/applications").join(format!("{id}.desktop"))),
            (top.join(format!("{id}.png")), tree.join("share/pixmaps").join(format!("{id}.png"))),
        ] {
            move_into_tree(&tree, &from, &to)?;
        }
        if !tree.join("bin").join(app.id).is_file() {
            return Err("the download doesn't contain the app".into());
        }
        Ok(tree)
    }

    /// Extracts the archive's entries into `staging`; directories last, so restrictive modes don't
    /// stop their children from being written.
    fn unpack_entries<R: std::io::Read>(archive: &mut tar::Archive<R>, staging: &Path) -> Result<(), String> {
        // Bound entry count and cumulative unpacked bytes to prevent decompression bombs (CWE-409).
        const MAX_ENTRIES: usize = 50_000;
        const MAX_UNPACKED_BYTES: u64 = 2 * 1024 * 1024 * 1024;
        let mut entry_count = 0;
        let mut total_unpacked = 0u64;
        let mut directories = Vec::new();
        let entries = archive.entries().map_err(|e| format!("couldn't read archive entries ({e})"))?;
        for entry in entries {
            let mut entry = entry.map_err(|e| format!("invalid tar entry ({e})"))?;
            entry_count += 1;
            if entry_count > MAX_ENTRIES {
                return Err("archive has too many entries".into());
            }
            total_unpacked = total_unpacked.saturating_add(entry.size());
            if total_unpacked > MAX_UNPACKED_BYTES {
                return Err("archive exceeds maximum unpacked size".into());
            }
            if entry.header().entry_type().is_dir() {
                directories.push(entry);
            } else {
                entry.unpack_in(staging).map_err(|e| format!("couldn't unpack archive entry ({e})"))?;
            }
        }
        // Delay directory entries until child entries are written so restrictive modes do not break child extraction.
        directories.sort_by(|a, b| b.path_bytes().cmp(&a.path_bytes()));
        for mut dir in directories {
            dir.unpack_in(staging).map_err(|e| format!("couldn't unpack archive directory ({e})"))?;
        }
        Ok(())
    }

    /// Moves a regular file `from` to `to` inside the staging `tree`, creating its folders, unless
    /// a folder on the way is a symlink.
    fn move_into_tree(tree: &Path, from: &Path, to: &Path) -> Result<(), String> {
        if !std::fs::symlink_metadata(from).is_ok_and(|m| m.file_type().is_file()) {
            return Ok(());
        }
        if let Some(dir) = to.parent() {
            let rel = dir.strip_prefix(tree).map_err(|_| "destination escapes staging tree".to_string())?;
            let mut check = tree.to_path_buf();
            for part in rel.components() {
                check.push(part);
                if let Ok(m) = std::fs::symlink_metadata(&check)
                    && m.file_type().is_symlink()
                {
                    return Err("destination parent directory is a symlink".into());
                }
            }
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::rename(from, to).map_err(|e| e.to_string())
    }

    /// Every file under `root`, relative to it. Does not descend through symlinks (CWE-59, CWE-400).
    pub fn files(root: &Path) -> Result<Vec<PathBuf>, String> {
        let mut out = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        let mut visited = 0;
        const MAX_FILES: usize = 50_000;
        while let Some(dir) = stack.pop() {
            let entries = std::fs::read_dir(&dir).map_err(|e| format!("couldn't read directory {}: {e}", dir.display()))?;
            for entry in entries {
                let entry = entry.map_err(|e| format!("couldn't read directory entry: {e}"))?;
                visited += 1;
                if visited > MAX_FILES {
                    return Err("directory tree exceeds maximum file limit of 50,000".into());
                }
                let ft = entry.file_type().map_err(|e| format!("couldn't read file type: {e}"))?;
                let p = entry.path();
                if ft.is_dir() && !ft.is_symlink() {
                    stack.push(p);
                } else {
                    let rel = p.strip_prefix(root).map_err(|e| e.to_string())?;
                    out.push(rel.to_path_buf());
                }
            }
        }
        out.sort();
        Ok(out)
    }
}

#[cfg(target_os = "freebsd")]
mod freebsd {
    use std::ffi::OsStr;

    use super::{CraftApp, Path, PathBuf, Paths, pkexec, process, root_record, run_as_root, tree};

    /// Where system-wide tree installs go.
    const ROOT_PREFIX: &str = "/usr/local";

    /// Copies the release's tree into `/usr/local` (asking for permission through polkit), or
    /// into `~/.local` when polkit isn't installed. Returns the binary, every file installed,
    /// and whether removing them needs root.
    pub fn install_tree(app: &CraftApp, file: &Path, paths: &Paths) -> Result<(PathBuf, Vec<PathBuf>, bool), String> {
        let staging = paths.cache.join(format!("{}.new", app.id));
        let result = install_from(app, file, &staging);
        let _ = std::fs::remove_dir_all(&staging);
        result
    }

    fn install_from(app: &CraftApp, file: &Path, staging: &Path) -> Result<(PathBuf, Vec<PathBuf>, bool), String> {
        let tree = tree::unpack(app, file, staging)?;
        let rel = tree::files(&tree)?;
        let mut source = tree.clone().into_os_string();
        source.push("/.");
        if pkexec().is_some() {
            let prefix = PathBuf::from(ROOT_PREFIX);
            // Copied in with the app's files and owned by root, so an uninstall can tell which
            // files are the app's whatever happens to the user's own record of them.
            let list = root_record::stage(&tree, app.id, &rel)?;
            // The copy carries the archive's modes and the user's umask into the prefix: the same
            // root call fixes the list's and its folders' modes (see `COPY_AND_PROTECT`).
            let protect = root_record::protected_paths(&prefix, app.id);
            let mut args: Vec<&OsStr> = vec![
                OsStr::new("/bin/sh"),
                OsStr::new("-c"),
                OsStr::new(root_record::COPY_AND_PROTECT),
                OsStr::new("sh"),
                source.as_os_str(),
                prefix.as_os_str(),
            ];
            args.extend(protect.iter().map(|p| p.as_os_str()));
            run_as_root(&args)?;
            let files = rel.iter().chain(std::iter::once(&list)).map(|r| prefix.join(r)).collect();
            return Ok((prefix.join("bin").join(app.id), files, true));
        }
        let prefix = dirs::home_dir().ok_or("no home folder")?.join(".local");
        std::fs::create_dir_all(&prefix).map_err(|e| e.to_string())?;
        let status = process::command("/bin/cp").arg("-R").arg(&source).arg(&prefix).status().map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("couldn't copy the app into ~/.local".into());
        }
        // ~/.local/bin is often not on PATH for the desktop: point the menu entry at the binary.
        let bin = prefix.join("bin").join(app.id);
        let desktop = prefix.join("share/applications").join(format!("{}.desktop", app.bundle_id()));
        if let Ok(text) = std::fs::read_to_string(&desktop) {
            let exec = format!("Exec=\"{}\"", bin.display());
            let fixed: String = text
                .lines()
                .map(|l| {
                    if let Some(rest) = l.strip_prefix("Exec=").and_then(|r| r.strip_prefix(app.id)) {
                        format!("{exec}{rest}\n")
                    } else {
                        format!("{l}\n")
                    }
                })
                .collect();
            let _ = std::fs::write(&desktop, fixed);
        }
        Ok((bin, rel.iter().map(|r| prefix.join(r)).collect(), false))
    }

    /// Removes the files a tree install of `app_id` put down. A system-wide install removes the
    /// files that the root-owned list it installed names, not `files`: that comes from the user's
    /// own record, which anything running as the user can rewrite.
    pub fn remove_files(app_id: &str, files: &[PathBuf], needs_root: bool) -> Result<(), String> {
        if !needs_root && files.is_empty() {
            return Err("the launcher has no record of these files".into());
        }
        let prefix = if needs_root { PathBuf::from(ROOT_PREFIX) } else { dirs::home_dir().ok_or("no home folder")?.join(".local") };
        let targets: Vec<PathBuf> = if needs_root {
            let mut owned: Vec<PathBuf> = root_record::owned(&prefix, app_id, 0)?.into_iter().collect();
            owned.sort();
            owned
        } else {
            files.to_vec()
        };
        for f in &targets {
            // Refuse paths that climb or escape install prefix (CWE-59).
            if !f.starts_with(&prefix) || f.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
                return Err(format!("refusing to remove file outside install prefix: {}", f.display()));
            }
        }
        if needs_root {
            // Refuses when a target is behind a symlink, and removes the root-owned list last.
            let args = root_record::removal_args(&prefix, app_id, &targets)?;
            let args: Vec<&OsStr> = args.iter().map(|a| a.as_os_str()).collect();
            return run_as_root(&args);
        }
        // Files behind a symlink are left alone.
        let safe_files: Vec<&PathBuf> = targets.iter().filter(|f| !root_record::has_symlink_ancestor(&prefix, f)).collect();
        if safe_files.is_empty() {
            return Ok(());
        }
        for f in safe_files {
            let _ = std::fs::remove_file(f);
        }
        Ok(())
    }
}

/// What a Windows Installer exit code means for a `msiexec` the launcher started without
/// elevation, which asks Windows for permission itself when `asks_permission` (a per-machine
/// package): there, a cancel (1602) is above all a declined permission prompt. It changed
/// nothing, and the person is told so ([`PERMISSION_DECLINED`]) instead of seeing the app go back
/// to Install in silence (#66). The `/passive` progress window's own Cancel button ends with 1602
/// too; its person knows. A policy that forbids the package (1625) is no answer to a prompt, so
/// it stays an error that says what to do ([`explain`]).
#[cfg(any(windows, test))]
fn explain_asked(code: Option<i32>, asks_permission: bool) -> Result<(), String> {
    match code {
        Some(1602) if asks_permission => Err(PERMISSION_DECLINED.into()),
        other => explain(other),
    }
}

/// Whether a verbose Windows Installer log (UTF-16 with its byte-order mark, or UTF-8) records
/// error 1730, "you must be an Administrator to remove this application": what a per-machine
/// removal ends with when its permission prompt is declined. The engine's own note line
/// (`Note: 1: 1730`) is matched, not the message, which Windows translates.
#[cfg(any(windows, test))]
fn administrator_was_needed(log: &[u8]) -> bool {
    let text = match log {
        [0xFF, 0xFE, rest @ ..] => {
            let units: Vec<u16> = rest.as_chunks::<2>().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
            String::from_utf16_lossy(&units)
        }
        _ => String::from_utf8_lossy(log).into_owned(),
    };
    text.lines().any(|line| line.split_once("]: Note: 1: ").is_some_and(|(_, note)| note.split_whitespace().next() == Some("1730")))
}

/// What a removal that stopped says: a refused permission after another registration was already
/// removed did change something, so it is not reported as a cancellation that changed nothing.
#[cfg(any(windows, test))]
fn partly_removed(app: &str, removal: msi_downgrade::Removal) -> String {
    match removal {
        msi_downgrade::Removal { error, partly: true } if error == PERMISSION_DECLINED => {
            format!("{app} was only partly removed: Windows didn't get permission to remove the rest")
        }
        msi_downgrade::Removal { error, .. } => error,
    }
}

/// What a Windows Installer exit code means for the job that ran it.
#[cfg(any(windows, test))]
fn explain(code: Option<i32>) -> Result<(), String> {
    match code {
        Some(0 | 3010 | 1641) => Ok(()),
        Some(1602) => Err("cancelled".into()),
        Some(1618) => Err("another installation is in progress. Wait for it to finish, then try again.".into()),
        Some(1925 | 1303) => Err("Windows didn't allow the install (administrator permission is needed)".into()),
        Some(1625) => Err("a Windows policy on this computer doesn't allow this package (error 1625). Ask the computer's administrator".into()),
        Some(c) => Err(format!("the Windows Installer stopped with error {c}")),
        None => Err("the Windows Installer was interrupted".into()),
    }
}

/// Going back to an older version of a Windows Installer app.
#[cfg(any(windows, test))]
mod msi_downgrade;

/// The root-owned list of files a system-wide FreeBSD tree install put down.
#[cfg(any(target_os = "freebsd", all(unix, test)))]
mod root_record;

/// Helpers for Windows Installer PowerShell scripts running under elevation.
#[cfg(any(windows, test))]
mod msi_batch;
/// One permission prompt for a batch of per-machine packages: the launcher's own exe, elevated
/// once, running Windows Installer on each checked package.
#[cfg(any(windows, test))]
pub mod msi_session;
/// Builds the Windows Installer command separately so its package argument can be checked
/// without starting an installer.
#[cfg_attr(not(windows), allow(dead_code))]
fn msi_command(program: &Path, msi: &Path) -> Result<std::process::Command, String> {
    let msi = msi_path(msi)?;
    let mut command = process::command(program);
    // A verbose log beside the package: Windows Installer's own errors (1603 above all) say
    // nothing without it.
    command.arg("/i").arg(&msi).args(["/passive", "/norestart", "/l*v"]).arg(msi_log(&msi));
    Ok(command)
}

/// Where `msi_command` asks Windows Installer to write its log.
#[cfg_attr(not(windows), allow(dead_code))]
fn msi_log(msi: &Path) -> PathBuf {
    msi.with_extension("log")
}

/// Windows Installer's storage APIs can fail on paths through junctions or symlinks (#338).
/// Keep ordinary drive/UNC syntax when possible: Windows canonicalization alone introduces
/// a `\\?\` prefix that older APIs also cannot handle.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn msi_path(msi: &Path) -> Result<PathBuf, String> {
    #[cfg(windows)]
    let resolved = dunce::canonicalize(msi);
    #[cfg(not(windows))]
    let resolved = std::fs::canonicalize(msi);
    resolved.map_err(|e| format!("couldn't resolve the Windows Installer package {} ({e})", msi.display()))
}

#[cfg(windows)]
pub mod windows {
    use artcraft_launcher_core::protocol::{CANCELLED, PERMISSION_DECLINED};

    use super::{
        CraftApp, INSTALLER, JobPhase, MsiScope, Path, PathBuf, Stop, administrator_was_needed, cancelled, explain_asked, msi_batch, msi_command,
        msi_downgrade, msi_folder_argument, msi_log, msi_scope_arguments, msi_session, partly_removed, process, turn,
    };

    pub(super) fn msiexec() -> PathBuf {
        std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from).join(r"System32\msiexec.exe")
    }

    /// Runs an MSI with a progress window and no restart. Windows asks for permission itself.
    /// `scope`, from the copy being replaced's registration, keeps the update in the same
    /// Windows Installer context (see [`MsiScope`]). A per-machine package with a `batch` joins
    /// it instead: the whole batch shares one permission prompt ([`run_batched`]). Only
    /// [`install_at`](super::install_at) calls it, so it stays as private as its [`Package`].
    pub(super) fn run_msi(
        app: &CraftApp,
        package: Package<'_>,
        destination: Option<&Path>,
        scope: Option<MsiScope>,
        batch: Option<crate::queue::Gather>,
        stop: &Stop,
        phase: &mut dyn FnMut(JobPhase),
    ) -> Result<(), String> {
        if let Some(gather) = batch {
            if scope == Some(MsiScope::PerMachine) {
                return run_batched(Batched { app, package, destination, scope }, gather, stop, phase);
            }
            // A per-user install asks Windows for nothing: its place in the batch goes back at
            // once, so the per-machine members don't wait for it.
            gather.leave();
        }
        in_turn(stop, phase, JobPhase::Installing, || run_direct(app, package.file, destination, scope))
    }

    /// One app's install, as the batch session runs it.
    struct Batched<'a> {
        app: &'a CraftApp,
        package: Package<'a>,
        destination: Option<&'a Path>,
        scope: Option<MsiScope>,
    }

    /// One permission prompt for a batch of per-machine packages: the members meet in one call
    /// of the installer queue, the one whose call it is starts the elevated session
    /// ([`msi_session`]), and every member hears its own installer's exit code. A declined
    /// prompt cancels the whole batch; a session that cannot start sends the members back to
    /// installing one by one, the way a single app always installs.
    fn run_batched(job: Batched<'_>, gather: crate::queue::Gather, stop: &Stop, phase: &mut dyn FnMut(JobPhase)) -> Result<(), String> {
        let Batched { app, package, destination, scope } = job;
        let target = match msi_session::entry(app, &package, destination, scope) {
            Ok(target) => target,
            Err(e) => {
                log::warn!("{}: {e}; installing it by itself", app.name);
                gather.leave();
                return in_turn(stop, phase, JobPhase::Installing, || run_direct(app, package.file, destination, scope));
            }
        };
        let outcome = INSTALLER.batched_when(
            Some(gather),
            msi_session::command(),
            target,
            &cancelled(stop),
            &mut turn(phase, JobPhase::Installing),
            &msi_session::call,
        );
        if outcome.as_ref().err().is_some_and(|e| e == msi_session::NO_SESSION) {
            log::warn!("{}: the batch session could not start; installing it by itself", app.name);
            return in_turn(stop, phase, JobPhase::Installing, || run_direct(app, package.file, destination, scope));
        }
        outcome
    }

    /// Runs one MSI by itself: `msiexec` asks for permission itself, and the prompt names the package's
    /// publisher.
    fn run_direct(app: &CraftApp, msi: &Path, destination: Option<&Path>, scope: Option<MsiScope>) -> Result<(), String> {
        use std::os::windows::process::CommandExt;
        let mut command = msi_command(&msiexec(), msi)?;
        if let Some(dir) = destination {
            command.raw_arg(msi_folder_argument(app.id, dir)?);
        }
        for argument in msi_scope_arguments(scope) {
            command.raw_arg(argument);
        }
        let status = command.status().map_err(|e| format!("couldn't start the Windows Installer ({e})"))?;
        // Only a per-user install is sure to ask Windows for nothing.
        explain_asked(status.code(), scope != Some(MsiScope::PerUser)).map_err(|e| match status.code() {
            Some(1602) | None => e,
            _ if e == PERMISSION_DECLINED => e,
            _ => format!("{e}. Its log is at {}", msi_log(msi).display()),
        })
    }

    /// Runs the launcher's own new MSI for a self-update, with the same progress window and no
    /// restart as [`run_msi`], and waits for it.
    pub fn reinstall(msi: &Path) -> Result<(), String> {
        let status = msi_command(&msiexec(), msi)?.status().map_err(|e| format!("couldn't start the Windows Installer ({e})"))?;
        explain_asked(status.code(), true)
    }

    /// Runs `work` once no other Windows Installer job of ours is running (a second one would
    /// stop with error 1618). Cancelled while it waits, it never runs.
    fn in_turn(stop: &Stop, phase: &mut dyn FnMut(JobPhase), working: JobPhase, work: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        INSTALLER.alone(&cancelled(stop), &mut turn(phase, working), work).unwrap_or_else(|| Err(CANCELLED.into()))
    }

    /// Goes back to `chosen` (its package and version) from a newer installed copy, which the app
    /// packages won't install over: removes it, installs `chosen` in the same folder and context,
    /// and puts `previous` back from its package if that does not finish (see [`msi_downgrade`]).
    /// A downloaded package checked against its release checksum, and its version.
    pub(super) struct Package<'a> {
        pub file: &'a Path,
        pub sha256: &'a str,
        pub version: &'a str,
    }

    /// Goes back to `chosen` from a newer installed copy, which the app packages won't install
    /// over: removes it, installs `chosen` in the same folder and context, and puts `previous`
    /// back if that does not finish (see [`msi_downgrade`]). An all-users copy does all three
    /// under one permission prompt, or not at all; a per-user copy needs none, and runs them one
    /// by one in a single turn of the installer queue.
    pub(super) fn downgrade_msi(
        app: &CraftApp,
        chosen: Package<'_>,
        previous: Package<'_>,
        destination: Option<&Path>,
        scope: Option<MsiScope>,
        stop: &Stop,
        phase: &mut dyn FnMut(JobPhase),
    ) -> Result<(), super::Failure> {
        // The registrations the downgrade works on, listed once: that same listing is what the
        // removal step removes, so a registration that appears afterwards is never removed behind
        // the listing's back.
        let installs = crate::detect::windows::msi_installs(app);
        let previous_numbers = super::version::parse(previous.version);
        if scope == Some(MsiScope::PerMachine) {
            let mut elevated = None;
            let started = in_turn(stop, phase, JobPhase::Installing, || {
                elevated = downgrade_elevated(app, &chosen, &previous, destination, scope, &installs)?;
                Ok(())
            });
            if let Err(error) = started {
                return Err(super::Failure { error, put_back: None });
            }
            // Separate prompts are no fallback: refusing a later one would leave no app at all.
            return match elevated {
                Some(ended) => msi_downgrade::report(ended, app.name, chosen.version, previous.version)
                    .map_err(|failed| reported(app, failed, previous_numbers.as_ref())),
                None => Err(super::Failure { error: msi_downgrade::no_session(app.name, chosen.version), put_back: None }),
            };
        }
        // One turn for all three steps: once the copy is removed, nothing waiting in the queue
        // (another install, or a cancel while waiting) can stop the put-back. The queue's turn
        // carries a message out, so what the installer reported is kept beside it.
        let mut failed = None;
        let started = in_turn(stop, phase, JobPhase::Installing, || {
            msi_downgrade::run(msi_downgrade::Steps {
                app: app.name,
                chosen: chosen.version,
                previous: previous.version,
                remove: &mut || remove_listed(app, &installs),
                install_chosen: &mut || run_direct(app, chosen.file, destination, scope),
                reinstall_previous: &mut || run_direct(app, previous.file, destination, scope),
            })
            .map_err(|stopped| {
                let message = stopped.error.clone();
                failed = Some(stopped);
                message
            })
        });
        if let Some(failed) = failed {
            return Err(reported(app, failed, previous_numbers.as_ref()));
        }
        started.map_err(|error| super::Failure { error, put_back: None })
    }

    /// What a failed downgrade reports: its message, and — only when the installer says it removed
    /// every registration the removal step covers and then put the previous package back — the
    /// registration that package is in now, by product code
    /// ([`msi_downgrade::put_back_registration`]). That is the single registration carrying
    /// `previous`'s numbers, even when Windows Installer reused a code the machine already had (the
    /// same package installs under the same code); several such registrations or none record
    /// nothing, and so does a put-back after a removal that stopped partway.
    fn reported(app: &CraftApp, failed: msi_downgrade::Failed, previous: Option<&super::version::Version>) -> super::Failure {
        let mut put_back = None;
        if failed.put_back == msi_downgrade::PutBack::AfterRemoval {
            let after: Vec<_> = crate::detect::windows::msi_installs(app).into_iter().map(|m| (m.product_code, m.version)).collect();
            put_back = msi_downgrade::put_back_registration(failed.put_back, &after, previous).map(|product_code| super::PutBack { product_code });
        }
        super::Failure { error: failed.error, put_back }
    }

    /// The one-prompt route: both packages held unchanged and checked again, then one elevated
    /// session removes, installs and if needed puts back. `installs` is the downgrade's one listing,
    /// which is what the session removes. `None` when that session can't start.
    fn downgrade_elevated(
        app: &CraftApp,
        chosen: &Package<'_>,
        previous: &Package<'_>,
        destination: Option<&Path>,
        scope: Option<MsiScope>,
        installs: &[crate::detect::windows::MsiInstall],
    ) -> Result<Option<msi_downgrade::Ended>, String> {
        let _held = (msi_batch::hold(chosen.file, chosen.sha256)?, msi_batch::hold(previous.file, previous.sha256)?);
        if installs.is_empty() {
            return Err(format!("{} isn't registered with the Windows Installer", app.name));
        }
        let removals = msi_downgrade::elevated_removals(app.name, installs.iter().map(|m| (m.product_code.as_str(), m.scope)))?;
        let script = msi_downgrade::script(
            msi_batch::text(&msiexec())?,
            &removals,
            &msi_batch::line(app.id, chosen.file, destination, scope)?,
            &msi_batch::line(app.id, previous.file, destination, scope)?,
        );
        let root =
            std::env::var_os("SystemRoot").map(PathBuf::from).filter(|root| root.is_absolute()).ok_or("SystemRoot is not set to an absolute path")?;
        let powershell = root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
        let mut command = process::command(&powershell);
        command
            .args(["-NoProfile", "-NonInteractive", "-Command"])
            .arg(msi_batch::outer_script(msi_batch::text(&powershell)?, &msi_batch::encoded(&script)));
        log::info!("{}: going back to {} under one permission prompt", app.name, chosen.version);
        let ended = match command.status() {
            Ok(status) => msi_downgrade::ended(status.code()),
            Err(e) => {
                log::warn!("couldn't start PowerShell ({e})");
                msi_downgrade::Ended::LaunchFailed
            }
        };
        Ok((ended != msi_downgrade::Ended::LaunchFailed).then_some(ended))
    }

    pub fn uninstall_msi(app: &CraftApp, stop: &Stop, phase: &mut dyn FnMut(JobPhase)) -> Result<(), String> {
        in_turn(stop, phase, JobPhase::Removing, || remove_registrations(app).map_err(|removal| partly_removed(app.name, removal)))
    }

    /// Removes every Windows Installer registration of `app` in turn, within the caller's queue
    /// turn: an uninstall, where no put-back follows that a later listing could misjudge.
    fn remove_registrations(app: &CraftApp) -> Result<(), msi_downgrade::Removal> {
        let installs = crate::detect::windows::msi_installs(app);
        remove_listed(app, &installs)
    }

    /// Removes exactly the registrations in `installs`, in turn, within the caller's queue turn. A
    /// downgrade passes the one listing it works from, so what the step removes is exactly what was
    /// listed — never a registration that appeared afterwards. A failure says whether an earlier
    /// registration was already removed, so a downgrade knows the app is partly gone.
    fn remove_listed(app: &CraftApp, installs: &[crate::detect::windows::MsiInstall]) -> Result<(), msi_downgrade::Removal> {
        if installs.is_empty() {
            return Err(msi_downgrade::Removal { error: format!("{} isn't registered with the Windows Installer", app.name), partly: false });
        }
        for (removed, m) in installs.iter().enumerate() {
            let asks_permission = m.scope == MsiScope::PerMachine;
            // A per-machine removal whose permission prompt is declined ends with 1603 and
            // error 1730 ("you must be an Administrator"), which only the log tells apart.
            let log = std::env::temp_dir().join(format!("{}-removal-{}.log", app.id, std::process::id()));
            let status = process::command(msiexec())
                .args(["/x", &m.product_code, "/passive", "/norestart", "/l*v"])
                .arg(&log)
                .status()
                .map_err(|e| format!("couldn't start the Windows Installer ({e})"))
                .and_then(|status| {
                    let refused =
                        asks_permission && status.code() == Some(1603) && std::fs::read(&log).is_ok_and(|text| administrator_was_needed(&text));
                    if refused { Err(PERMISSION_DECLINED.into()) } else { explain_asked(status.code(), asks_permission) }
                });
            // A real failure keeps its log and says where it is; anything else leaves nothing behind.
            let status = match status {
                Err(e) if e != PERMISSION_DECLINED && e != CANCELLED && log.is_file() => Err(format!("{e}. Its log is at {}", log.display())),
                other => {
                    let _ = std::fs::remove_file(&log);
                    other
                }
            };
            if let Err(error) = status {
                return Err(msi_downgrade::Removal { error, partly: removed > 0 });
            }
        }
        Ok(())
    }
}

#[cfg(unix)]
fn complete_nightly_install(
    downloaded: &Path,
    authenticated: Option<&Path>,
    install: impl FnOnce(&Path) -> Result<Record, String>,
) -> Result<Option<Record>, String> {
    let file = authenticated.unwrap_or(downloaded);
    let record = install(file)?;
    let _ = std::fs::remove_file(downloaded);
    Ok(Some(record))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Codex #517: the payload's companions install beside the app; the old code copied only the
    /// bundle and declared success while an app needing them did not work. Unix-only, like the
    /// `app_pkg` checks it exercises: Windows has no `std::os::unix` and its own install paths.
    /// One checked component at `/Applications`, for the companion tests that build their
    /// payload by hand instead of expanding a package.
    #[cfg(target_family = "unix")]
    fn checked_component(payload: &Path) -> Vec<app_pkg::Component> {
        vec![app_pkg::Component { location: "/Applications".into(), payload: payload.to_path_buf() }]
    }

    #[cfg(target_family = "unix")]
    fn portable_copy(src: &Path, staged: &Path) -> Result<(), String> {
        let kind = std::fs::symlink_metadata(src).map_err(|error| error.to_string())?.file_type();
        if kind.is_symlink() {
            let target = std::fs::read_link(src).map_err(|error| error.to_string())?;
            std::os::unix::fs::symlink(target, staged).map_err(|error| error.to_string())?;
        } else if kind.is_dir() {
            std::fs::create_dir(staged).map_err(|error| error.to_string())?;
            for entry in std::fs::read_dir(src).map_err(|error| error.to_string())? {
                let entry = entry.map_err(|error| error.to_string())?;
                portable_copy(&entry.path(), &staged.join(entry.file_name()))?;
            }
        } else {
            std::fs::copy(src, staged).map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    /// Codex #517: the payload's companions install beside the app; the old code copied only the
    /// bundle and declared success while an app needing them did not work. Unix-only, like the
    /// `app_pkg` checks it exercises: Windows has no `std::os::unix` and its own install paths.
    #[cfg(target_family = "unix")]
    #[test]
    fn pkg_companions_install_beside_the_app_and_never_over_foreign_files() {
        let root = tempfile::tempdir().unwrap();
        let payload = root.path().join("Payload");
        let app_dir = payload.join("Foo.app");
        std::fs::create_dir_all(app_dir.join("Contents")).unwrap();
        std::fs::write(payload.join("Read me.txt"), b"read me").unwrap();
        std::fs::create_dir(payload.join("docs")).unwrap();
        std::fs::write(payload.join("docs").join("guide.txt"), b"guide").unwrap();
        let dir = root.path().join("Applications");
        std::fs::create_dir(&dir).unwrap();

        let placed = install_pkg_companions(&checked_component(&payload), &payload, &app_dir, &dir, None, portable_copy, rename_fs).unwrap();
        let installed = placed.commit();
        assert_eq!(installed, vec![dir.join("Read me.txt"), dir.join("docs")]);
        assert_eq!(std::fs::read(dir.join("Read me.txt")).unwrap(), b"read me");
        assert_eq!(std::fs::read(dir.join("docs").join("guide.txt")).unwrap(), b"guide");
        assert!(!dir.join("Foo.app").exists());

        // A fresh install never writes over anything already there.
        let before = std::fs::read(dir.join("Read me.txt")).unwrap();
        let refused = install_pkg_companions(&checked_component(&payload), &payload, &app_dir, &dir, None, portable_copy, rename_fs).unwrap_err();
        assert!(refused.contains("wasn't installed by ArtCraft Launcher"), "{refused}");
        assert_eq!(std::fs::read(dir.join("Read me.txt")).unwrap(), before);

        // An update replaces the companions the record names.
        let previous = record("1.0", PackageKind::MacPkg, dir.join("Foo.app"), installed.clone(), false);
        let replaced = install_pkg_companions(&checked_component(&payload), &payload, &app_dir, &dir, Some(&previous), portable_copy, rename_fs)
            .unwrap()
            .commit();
        assert_eq!(replaced, installed);
    }

    /// Codex #517: a second payload bound for `/` installs its `Applications` folder's
    /// children, not the folder itself. The old code listed every top-level entry of every
    /// other payload, creating `Applications/Applications/...` next to the app.
    #[cfg(target_family = "unix")]
    #[test]
    fn a_second_root_payload_does_not_install_an_applications_folder() {
        let root = tempfile::tempdir().unwrap();
        let payload = root.path().join("Payload");
        let app_dir = payload.join("Foo.app");
        std::fs::create_dir_all(app_dir.join("Contents")).unwrap();
        std::fs::write(payload.join("Read me.txt"), b"read me").unwrap();
        let other = root.path().join("Other");
        std::fs::create_dir_all(other.join("Applications").join("Helpers")).unwrap();
        std::fs::write(other.join("Applications").join("Helpers").join("tool"), b"tool").unwrap();
        let dir = root.path().join("Applications");
        std::fs::create_dir(&dir).unwrap();
        let components = vec![
            app_pkg::Component { location: "/Applications".into(), payload: payload.clone() },
            app_pkg::Component { location: "/".into(), payload: other.clone() },
        ];

        let placed = install_pkg_companions(&components, &payload, &app_dir, &dir, None, portable_copy, rename_fs).unwrap();
        let installed = placed.commit();
        assert_eq!(installed, vec![dir.join("Helpers"), dir.join("Read me.txt")]);
        assert!(!dir.join("Applications").exists(), "no Applications/Applications copy");
        assert_eq!(std::fs::read(dir.join("Helpers").join("tool")).unwrap(), b"tool");
    }

    /// Codex #517 (GRAVE): an update never writes over a file it didn't put there. The old
    /// code replaced any same-named entry, so a file of the person's own could be lost.
    #[cfg(target_family = "unix")]
    #[test]
    fn an_update_never_replaces_a_companion_the_record_does_not_name() {
        let root = tempfile::tempdir().unwrap();
        let payload = root.path().join("Payload");
        let app_dir = payload.join("Foo.app");
        std::fs::create_dir_all(app_dir.join("Contents")).unwrap();
        std::fs::write(payload.join("Read me.txt"), b"new read me").unwrap();
        let dir = root.path().join("Applications");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("Read me.txt"), b"the person's own notes").unwrap();

        // Nothing recorded: the same-named file must be the person's, and the install stops
        // before touching anything.
        let previous = record("1.0", PackageKind::MacPkg, dir.join("Foo.app"), Vec::new(), false);
        let refused =
            install_pkg_companions(&checked_component(&payload), &payload, &app_dir, &dir, Some(&previous), portable_copy, rename_fs).unwrap_err();
        assert!(refused.contains("wasn't installed by ArtCraft Launcher"), "{refused}");
        assert_eq!(std::fs::read(dir.join("Read me.txt")).unwrap(), b"the person's own notes");
    }

    /// Codex #517 (MEDIO): a copy that fails halfway places nothing: every companion is
    /// staged before the first swap. The old code installed one by one, leaving the
    /// earlier ones behind on a later failure.
    #[cfg(target_family = "unix")]
    #[test]
    fn a_copy_that_fails_halfway_places_no_companion() {
        let root = tempfile::tempdir().unwrap();
        let payload = root.path().join("Payload");
        let app_dir = payload.join("Foo.app");
        std::fs::create_dir_all(app_dir.join("Contents")).unwrap();
        std::fs::write(payload.join("aaa.txt"), b"aaa").unwrap();
        std::fs::create_dir(payload.join("zzz")).unwrap();
        std::fs::write(payload.join("zzz").join("guide.txt"), b"guide").unwrap();
        let dir = root.path().join("Applications");
        std::fs::create_dir(&dir).unwrap();

        let failing = |src: &Path, staged: &Path| {
            if src.file_name().is_some_and(|name| name == "zzz") {
                return Err("the disk is full".to_string());
            }
            portable_copy(src, staged)
        };
        let failed = install_pkg_companions(&checked_component(&payload), &payload, &app_dir, &dir, None, failing, rename_fs).unwrap_err();
        assert!(failed.contains("the disk is full"), "{failed}");
        assert!(!dir.join("aaa.txt").exists(), "the first companion must not stay behind");
        assert!(!dir.join("zzz").exists());
    }

    /// Codex #517 (MEDIO): rolling back an update brings the old companions back and
    /// removes the new ones, so a failed app copy leaves the previous install intact.
    #[cfg(target_family = "unix")]
    #[test]
    fn rolling_back_an_update_restores_the_old_companions() {
        let root = tempfile::tempdir().unwrap();
        let payload = root.path().join("Payload");
        let app_dir = payload.join("Foo.app");
        std::fs::create_dir_all(app_dir.join("Contents")).unwrap();
        std::fs::write(payload.join("Read me.txt"), b"new read me").unwrap();
        std::fs::write(payload.join("Fresh.txt"), b"fresh").unwrap();
        let dir = root.path().join("Applications");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("Read me.txt"), b"old read me").unwrap();
        let previous = record("1.0", PackageKind::MacPkg, dir.join("Foo.app"), vec![dir.join("Read me.txt")], false);

        let placed =
            install_pkg_companions(&checked_component(&payload), &payload, &app_dir, &dir, Some(&previous), portable_copy, rename_fs).unwrap();
        assert_eq!(std::fs::read(dir.join("Read me.txt")).unwrap(), b"new read me");
        placed.rollback().unwrap();
        assert_eq!(std::fs::read(dir.join("Read me.txt")).unwrap(), b"old read me");
        assert!(!dir.join("Fresh.txt").exists(), "a companion that did not exist before leaves with the rollback");
    }

    /// Codex #517 (GRAVE): a backup or move-aside failure restores the companions already
    /// replaced instead of leaving them new while the old copies are deleted. The old code
    /// returned with `?`, dropping every backup.
    #[cfg(target_family = "unix")]
    #[test]
    fn a_move_aside_that_fails_restores_the_companions_already_replaced() {
        fn rename_unless_second(from: &Path, to: &Path) -> Result<(), String> {
            if from.file_name().is_some_and(|name| name == "second.txt") {
                return Err("no room for the move".to_string());
            }
            rename_fs(from, to)
        }
        let root = tempfile::tempdir().unwrap();
        let payload = root.path().join("Payload");
        let app_dir = payload.join("Foo.app");
        std::fs::create_dir_all(app_dir.join("Contents")).unwrap();
        std::fs::write(payload.join("first.txt"), b"new first").unwrap();
        std::fs::write(payload.join("second.txt"), b"new second").unwrap();
        let dir = root.path().join("Applications");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("first.txt"), b"old first").unwrap();
        std::fs::write(dir.join("second.txt"), b"old second").unwrap();
        let previous = record("1.0", PackageKind::MacPkg, dir.join("Foo.app"), vec![dir.join("first.txt"), dir.join("second.txt")], false);

        let failed =
            install_pkg_companions(&checked_component(&payload), &payload, &app_dir, &dir, Some(&previous), portable_copy, rename_unless_second)
                .unwrap_err();
        assert!(failed.contains("couldn't move the old copy aside"), "{failed}");
        assert_eq!(std::fs::read(dir.join("first.txt")).unwrap(), b"old first", "the replaced companion comes back");
        assert_eq!(std::fs::read(dir.join("second.txt")).unwrap(), b"old second", "the failed move touches nothing");
        let mut leftovers: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        leftovers.sort();
        assert_eq!(leftovers, vec![std::ffi::OsString::from("first.txt"), std::ffi::OsString::from("second.txt")]);
    }

    /// Codex #517 (MEDIO): rolling back a replaced folder brings the old one back. Renaming
    /// over the new folder still in place fails, so the new copy leaves first. The old code
    /// renamed over it and failed, keeping the new companions with the old app.
    #[cfg(target_family = "unix")]
    #[test]
    fn rolling_back_a_replaced_folder_brings_the_old_one_back() {
        let root = tempfile::tempdir().unwrap();
        let payload = root.path().join("Payload");
        let app_dir = payload.join("Foo.app");
        std::fs::create_dir_all(app_dir.join("Contents")).unwrap();
        std::fs::create_dir(payload.join("docs")).unwrap();
        std::fs::write(payload.join("docs").join("guide.txt"), b"new guide").unwrap();
        let dir = root.path().join("Applications");
        std::fs::create_dir(&dir).unwrap();
        std::fs::create_dir(dir.join("docs")).unwrap();
        std::fs::write(dir.join("docs").join("guide.txt"), b"old guide").unwrap();
        let previous = record("1.0", PackageKind::MacPkg, dir.join("Foo.app"), vec![dir.join("docs")], false);

        let placed =
            install_pkg_companions(&checked_component(&payload), &payload, &app_dir, &dir, Some(&previous), portable_copy, rename_fs).unwrap();
        assert_eq!(std::fs::read(dir.join("docs").join("guide.txt")).unwrap(), b"new guide");
        placed.rollback().unwrap();
        assert_eq!(std::fs::read(dir.join("docs").join("guide.txt")).unwrap(), b"old guide");
    }

    #[test]
    fn reviewed_windows_zip_binding_rejects_changed_artifacts_and_architectures() {
        for (app, tag) in [
            (artcraft_launcher_core::curated::PEAZIP, "11.5.0"),
            (artcraft_launcher_core::curated::PIXELORAMA, "v1.2.4"),
            (artcraft_launcher_core::curated::SHOTCUT, "v26.11.15"),
            (artcraft_launcher_core::curated::PENCIL2D, "v0.7.2"),
        ] {
            let release = release::release_from_sums(app.repo, tag, &[]);
            let asset = release.assets.iter().find(|asset| asset.name.ends_with(".zip")).unwrap();
            assert_eq!(super::reviewed_windows_zip_bound(&app, &release, asset, true), Some(true));
            assert_eq!(super::reviewed_windows_zip_bound(&app, &release, asset, false), Some(false));
            let mut changed = asset.clone();
            changed.sha256 = Some("0".repeat(64));
            assert_eq!(super::reviewed_windows_zip_bound(&app, &release, &changed, true), Some(false));
        }
    }

    #[test]
    fn localsend_numeric_build_metadata_matches_only_its_release_version() {
        use artcraft_launcher_core::version::parse;
        let expected = parse("1.18.2");
        assert!(portable_version_matches("localsend", parse("1.18.2+64"), expected.as_ref()));
        assert!(!portable_version_matches("localsend", parse("1.18.3+64"), expected.as_ref()));
        assert!(!portable_version_matches("localsend", parse("1.18.2+unexpected"), expected.as_ref()));
        assert!(!portable_version_matches("other", parse("1.18.2+64"), expected.as_ref()));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn naps2_only_manages_the_official_user_bundle() {
        use artcraft_launcher_core::curated::{NAPS2, NAPS2_LINUX_FLATPAK_ID};

        let user_bundle = Installed {
            left_alone: None,
            version: None,
            source: InstallSource::Flatpak,
            location: NAPS2_LINUX_FLATPAK_ID.into(),
            package: Some(NAPS2_LINUX_FLATPAK_ID.into()),
            externally_managed: false,
            origin: Some("naps2-origin".into()),
            installation: Some("user".into()),
        };
        assert!(!is_managed_elsewhere(&NAPS2, &user_bundle));
        assert!(managed_elsewhere(&NAPS2, &user_bundle, true).is_none());
        for copy in [
            Installed { source: InstallSource::Deb, ..user_bundle.clone() },
            Installed { source: InstallSource::Rpm, ..user_bundle.clone() },
            Installed { installation: Some("system".into()), ..user_bundle.clone() },
            Installed { externally_managed: true, ..user_bundle.clone() },
            Installed { package: Some("com.naps2.desktop".into()), ..user_bundle },
        ] {
            assert!(is_managed_elsewhere(&NAPS2, &copy));
            assert!(managed_elsewhere(&NAPS2, &copy, true).is_some());
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn reviewed_daily_apps_require_their_verified_macos_versions() {
        use artcraft_launcher_core::curated;

        for (app, minimum) in [
            (curated::AUDACITY, (13, 0)),
            (curated::KEEPASSXC, (12, 0)),
            (curated::JOPLIN, (12, 0)),
            (curated::SHOTCUT, (12, 0)),
            (curated::ZED, (12, 0)),
            (curated::DRAWIO, (13, 0)),
            (curated::STATS, (12, 0)),
            (curated::WHISPERING, (11, 0)),
            (curated::ENTE_AUTH, (12, 0)),
            (curated::CRYPTOMATOR, (11, 0)),
            (curated::DESKREEN, (11, 0)),
            (curated::NEOVIDE, (12, 0)),
            (curated::MIST, (12, 0)),
            (curated::COTEDITOR, (26, 0)),
            (curated::INVOKE_COMMUNITY, (11, 0)),
            (curated::KEYCASTR, (11, 0)),
            (curated::PICARD, (13, 0)),
            (curated::RASPBERRY_PI_IMAGER, (13, 0)),
            (curated::WWDC, (12, 0)),
            (curated::PIKA_COLOR, (14, 0)),
            (curated::LAPCE, (11, 0)),
            (curated::MUSESCORE, (11, 0)),
            (curated::SOLVESPACE, (11, 0)),
            (curated::VIBE, (11, 0)),
            (curated::ACTUAL_BUDGET, (12, 0)),
            (curated::APPFLOWY, (12, 0)),
            (curated::BLOCKBENCH, (12, 0)),
            (curated::DOSBOX_STAGING, (12, 0)),
            (curated::OPENSCREEN, (13, 0)),
            (curated::LOGSEQ_DB, (12, 0)),
            (curated::VORTA, (14, 4)),
        ] {
            assert_eq!(recipe_macos_minimum(&app), Some(minimum), "{}", app.name);
        }
        let vorta = recipe_macos_minimum(&curated::VORTA).unwrap();
        for (version, supported) in [("14.3.9", false), ("14.4", true), ("14.4.1", true), ("15.0", true), ("14", false), ("14.err", false)] {
            assert_eq!(macos_major_minor(version).is_some_and(|current| current >= vorta), supported);
        }
    }

    #[test]
    fn neovide_install_rechecks_the_unversioned_dmg_before_downloading() {
        let app = artcraft_launcher_core::curated::NEOVIDE;
        let release = release::release_from_sums(app.repo, "0.17.4", &[]);
        let official = &release.assets[0];
        assert!(bind_artifact_version(&app, &release, official).is_ok());
        let old_package = Asset { url: official.url.replace("/0.17.4/", "/0.17.3/"), ..official.clone() };
        assert!(bind_artifact_version(&app, &release, &old_package).is_err());
        let mirror = Asset { url: official.url.replace(app.repo, "mirror/neovide"), ..official.clone() };
        assert!(bind_artifact_version(&app, &release, &mirror).is_err());
        let unchecked = Asset { sha256: None, ..official.clone() };
        assert!(bind_artifact_version(&app, &release, &unchecked).is_err());
        let bad_digest = Asset { sha256: Some("0".repeat(64)), ..official.clone() };
        assert!(bind_artifact_version(&app, &release, &bad_digest).is_err());
        let bad_size = Asset { size: official.size + 1, ..official.clone() };
        assert!(bind_artifact_version(&app, &release, &bad_size).is_err());
    }

    #[test]
    fn zettlr_binds_both_reviewed_platform_packages() {
        let app = artcraft_launcher_core::curated::ZETTLR;
        for tag in ["v4.10.0", "v4.11.0"] {
            let release = release::release_from_sums(app.repo, tag, &[]);
            let linux = release.assets.iter().find(|asset| asset.name.ends_with(".AppImage")).unwrap();
            assert!(bind_artifact_version(&app, &release, linux).is_ok());
            let wrong_name = Asset { name: linux.name.replace("x86_64", "arm64"), ..linux.clone() };
            assert!(bind_artifact_version(&app, &release, &wrong_name).is_err());

            if tag == "v4.11.0" {
                let mac = release.assets.iter().find(|asset| asset.name.ends_with(".dmg")).unwrap();
                assert!(bind_artifact_version(&app, &release, mac).is_ok());
                let no_checksum = Asset { sha256: None, ..mac.clone() };
                assert!(bind_artifact_version(&app, &release, &no_checksum).is_err());
            }
        }
    }

    #[test]
    fn cutter_without_executable_version_requires_its_exact_receipt() {
        let app = artcraft_launcher_core::curated::CUTTER;
        let release = release::release_from_sums(app.repo, "v2.5.0", &[]);
        let asset = release.assets.iter().find(|asset| asset.name.ends_with("Windows-x86_64.zip")).unwrap();
        assert!(cutter_receipt_without_version(&app, None, &release, asset));
        assert!(!cutter_receipt_without_version(&app, version::parse("2.4.1").as_ref(), &release, asset));
        let mut modified = asset.clone();
        modified.sha256 = Some("0".repeat(64));
        assert!(!cutter_receipt_without_version(&app, None, &release, &modified));
        assert!(!cutter_receipt_without_version(&artcraft_launcher_core::curated::MATERIAL_MAKER, None, &release, asset));
    }

    #[test]
    fn material_maker_accepts_only_its_reviewed_windows_zip() {
        let app = artcraft_launcher_core::curated::MATERIAL_MAKER;
        let release = release::release_from_sums(app.repo, "1.7", &[]);
        let asset = release.assets.iter().find(|asset| asset.name.ends_with(".zip")).expect("reviewed Windows ZIP");
        assert!(material_maker_windows_bound(&app, &release, asset, true));
        assert!(!material_maker_windows_bound(&app, &release, asset, false));
        let changed = Asset { sha256: Some("0".repeat(64)), ..asset.clone() };
        assert!(!material_maker_windows_bound(&app, &release, &changed, true));
        let other = release::release_from_sums(app.repo, "1.8", &[]);
        assert!(!material_maker_windows_bound(&app, &other, asset, true));
    }

    #[test]
    fn logseq_db_accepts_only_the_reviewed_database_windows_zip() {
        let app = artcraft_launcher_core::curated::LOGSEQ_DB;
        let release = release::release_from_sums(app.repo, "2.0.4", &[]);
        let asset = release.assets.iter().find(|asset| asset.name.ends_with(".zip")).expect("reviewed Windows ZIP");
        assert!(logseq_db_windows_bound(&app, &release, asset, true));
        assert!(!logseq_db_windows_bound(&app, &release, asset, false));
        let changed = Asset { sha256: Some("0".repeat(64)), ..asset.clone() };
        assert!(!logseq_db_windows_bound(&app, &release, &changed, true));
        let other = release::release_from_sums(app.repo, "0.10.15", &[]);
        assert!(!logseq_db_windows_bound(&app, &other, asset, true));
    }

    #[test]
    fn appflowy_accepts_only_the_reviewed_windows_zip_on_windows_x64() {
        let app = artcraft_launcher_core::curated::APPFLOWY;
        let release = release::release_from_sums(app.repo, "0.15.1", &[]);
        let asset = release.assets.iter().find(|asset| asset.name.ends_with("windows-x86_64.zip")).expect("reviewed Windows ZIP");
        assert!(appflowy_artifact_bound(&app, &release, asset, true));
        assert!(!appflowy_artifact_bound(&app, &release, asset, false));
        let changed = Asset { sha256: Some("0".repeat(64)), ..asset.clone() };
        assert!(!appflowy_artifact_bound(&app, &release, &changed, true));
        let other = release::release_from_sums(app.repo, "0.15.2", &[]);
        assert!(!appflowy_artifact_bound(&app, &other, asset, true));
    }

    #[test]
    fn the_mac_dmg_gate_judges_only_dmgs_across_the_catalog() {
        let apps = artcraft_launcher_core::hosted_catalog::apps();
        let gated = apps.iter().filter(|app| release::qualified_mac_dmg_recipe(&[app.id]).is_some()).count();
        assert!(gated > 1);
        for app in apps {
            let package = |name: &str| Asset { name: format!("{}-1.2.3{name}", app.id), ..Asset::default() };
            for other in ["-x86_64.AppImage", "-x64.msi", "-portable.zip", "_amd64.deb", "-mac.zip", ".pkg", ".tar.xz"] {
                assert!(mac_dmg_gate(app, &package(other)).is_none(), "{} {other}", app.id);
            }
            assert_eq!(mac_dmg_gate(app, &package(".dmg")).is_some(), release::qualified_mac_dmg_recipe(&[app.id]).is_some(), "{}", app.id);
        }
    }

    #[test]
    fn apps_with_a_mac_dmg_recipe_also_bind_their_reviewed_linux_appimages() {
        use artcraft_launcher_core::curated::{MUSESCORE, ORCA_SLICER, RUSTDESK};

        for (app, tags) in [(ORCA_SLICER, ["v2.5.2", "v2.5.3"]), (MUSESCORE, ["v4.7.6", "v4.7.7"]), (RUSTDESK, ["1.5.1", "1.5.3"])] {
            // On Windows an app with reviewed x64 MSIs (MuseScore, RustDesk) installs only those.
            let msi_only = cfg!(windows) && release::reviewed_windows_msi_repo(app.id).is_some();
            for tag in tags {
                let release = release::release_from_sums(app.repo, tag, &[]);
                let linux = release.assets.iter().find(|asset| asset.name.ends_with(".AppImage")).unwrap();
                assert_eq!(bind_artifact_version(&app, &release, linux).is_ok(), !msi_only, "{} {tag}", app.id);
                let mac = release.assets.iter().find(|asset| asset.name.ends_with(".dmg")).unwrap();
                assert_eq!(bind_artifact_version(&app, &release, mac).is_ok(), !msi_only, "{} {tag}", app.id);
                let other_release = Asset { url: linux.url.replace(tag, "v1.0.0"), ..linux.clone() };
                assert!(bind_artifact_version(&app, &release, &other_release).is_err());
                let no_checksum = Asset { sha256: None, ..mac.clone() };
                assert!(bind_artifact_version(&app, &release, &no_checksum).is_err());
            }
        }
    }

    #[test]
    fn reviewed_windows_msi_uses_the_apps_official_release_repository() {
        let app = artcraft_launcher_core::curated::NEXTCLOUD_DESKTOP;
        let repo = app.release_repository();
        let release = release::release_from_sums(repo, "v35.0.3", &[]);
        let asset = release.assets.iter().find(|asset| asset.name == "Nextcloud-35.0.3-x64.msi").unwrap();
        assert!(super::reviewed_windows_msi_bound(&app, repo, &release, asset));
        assert!(!super::reviewed_windows_msi_bound(&app, app.repo, &release, asset));
        let changed = Asset { sha256: None, ..asset.clone() };
        assert!(!super::reviewed_windows_msi_bound(&app, repo, &release, &changed));
    }

    #[test]
    fn onlyoffice_binds_both_reviewed_platform_packages() {
        let app = artcraft_launcher_core::curated::ONLYOFFICE;
        for tag in ["v9.4.0", "v10.0.0"] {
            let release = release::release_from_sums(app.repo, tag, &[]);
            let linux = release.assets.iter().find(|asset| asset.name == "DesktopEditors-x86_64.AppImage").unwrap();
            let mac = release.assets.iter().find(|asset| asset.name == "ONLYOFFICE-arm.dmg").unwrap();
            // Windows accepts only the reviewed x64 MSI, never another platform's package.
            assert_eq!(bind_artifact_version(&app, &release, linux).is_ok(), !cfg!(windows));
            assert_eq!(bind_artifact_version(&app, &release, mac).is_ok(), !cfg!(windows));
            let changed = Asset { sha256: None, ..mac.clone() };
            assert!(bind_artifact_version(&app, &release, &changed).is_err());
            if let Some(msi) = release.assets.iter().find(|asset| asset.name == "DesktopEditors_x64.msi") {
                assert_eq!(bind_artifact_version(&app, &release, msi).is_ok(), cfg!(all(windows, target_arch = "x86_64")));
                let changed = Asset { sha256: None, ..msi.clone() };
                assert!(bind_artifact_version(&app, &release, &changed).is_err());
            }
        }
    }

    /// A bare app name is never a launchable location, even when the working folder holds a
    /// folder of that name (an app folder beside the launcher in a custom install folder).
    #[test]
    fn a_bare_name_location_is_not_found_even_when_the_working_folder_has_it() {
        let dir = tempfile::Builder::new().prefix("WordCraft-").tempdir_in(".").unwrap();
        let name = Path::new(dir.path().file_name().unwrap());
        assert!(name.exists(), "the bare name resolves against the working folder");
        assert!(!is_resolved_location(name));
        assert!(is_resolved_location(&std::fs::canonicalize(dir.path()).unwrap()));
        assert!(!is_resolved_location(&std::env::current_dir().unwrap().join("no-such-app")));
    }

    /// A folder found only by the launch fallback, in another scope, never reaches the installer.
    #[cfg(windows)]
    #[test]
    fn an_update_takes_the_folder_only_from_the_records_own_scope() {
        let folder = Some(PathBuf::from(r"C:\Users\a\AppData\Local\Programs\ArtCraft\DeckCraft"));
        assert_eq!(keep_if_in_scope(folder.clone(), true), folder);
        assert_eq!(keep_if_in_scope(folder, false), None);
        assert_eq!(keep_if_in_scope(None, true), None);
    }

    #[cfg(windows)]
    #[test]
    fn libreoffice_update_preserves_the_install_root_above_the_executable() {
        let app = artcraft_launcher_core::curated::LIBREOFFICE;
        let installed = Installed {
            version: version::parse("26.8.2"),
            source: InstallSource::Msi,
            location: r"D:\Tools\LibreOffice\program\soffice.exe".into(),
            package: None,
            externally_managed: false,
            left_alone: None,
            origin: None,
            installation: None,
        };
        let target = destination(&app, PackageKind::Msi, Some(&installed), None, &InstallLocations::default()).unwrap();
        assert_eq!(target, Some(PathBuf::from(r"D:\Tools\LibreOffice")));
    }

    /// The default folder shown in the UI is the one a fresh install really uses.
    #[cfg(windows)]
    #[test]
    fn the_default_folder_is_the_artcraft_suite_folder_in_program_files() {
        let paths = Paths::under(std::path::Path::new(r"C:\scratch"));
        let program_files = std::env::var_os("ProgramFiles").map(PathBuf::from).unwrap();
        assert_eq!(default_folder(PackageKind::Msi, Some(Arch::X64), &paths), Some(program_files.join("ArtCraft")));
        assert_eq!(default_folder(PackageKind::PortableZip, Some(Arch::X64), &paths), Some(paths.apps()));
        assert_eq!(default_folder(PackageKind::Dmg, Some(Arch::X64), &paths), None);
    }

    /// A 32-bit package installs under the 32-bit Program Files; an unknown architecture answers
    /// nothing, so the UI says "System default" instead of guessing the destination.
    #[cfg(windows)]
    #[test]
    fn a_32_bit_package_uses_the_32_bit_program_files_and_an_unknown_architecture_answers_nothing() {
        let paths = Paths::under(std::path::Path::new(r"C:\scratch"));
        let x86 = std::env::var_os("ProgramFiles(x86)").or_else(|| std::env::var_os("ProgramFiles")).map(PathBuf::from).unwrap();
        assert_eq!(default_folder(PackageKind::Msi, Some(Arch::X86), &paths), Some(x86.join("ArtCraft")));
        assert_eq!(default_folder(PackageKind::Msi, None, &paths), None);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_default_folder_is_wherever_the_installer_would_put_a_new_app() {
        let paths = Paths::under(std::path::Path::new("/tmp/scratch"));
        // `/Applications` when we can write there, else `~/Applications`: the same choice the
        // installer makes, so the hint never disagrees with where the app really goes.
        assert_eq!(default_folder(PackageKind::Dmg, None, &paths), macos::default_applications_dir());
        assert_eq!(default_folder(PackageKind::Msi, None, &paths), None);
    }

    /// The macOS default-folder answer is asked on a redraw, so it must leave the disk as it was:
    /// nothing left in a writable `/Applications`, no `~/Applications` created when it is not.
    #[test]
    fn the_mac_default_folder_lookup_creates_nothing() {
        let system = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        assert_eq!(mac_applications_dir(system.path(), Some(home.path())), Some(system.path().to_path_buf()));
        assert_eq!(std::fs::read_dir(system.path()).unwrap().count(), 0, "the write probe was left behind");

        let unwritable = system.path().join("missing");
        assert_eq!(mac_applications_dir(&unwritable, Some(home.path())), Some(home.path().join("Applications")));
        assert!(!home.path().join("Applications").exists(), "a folder hint must not create ~/Applications");
        assert_eq!(mac_applications_dir(&unwritable, None), None);
    }

    /// A link planted under the old fixed probe name must not be followed: the probe once wrote
    /// through it and truncated whatever it pointed at.
    #[cfg(unix)]
    #[test]
    fn the_mac_default_folder_lookup_does_not_write_through_a_planted_link() {
        let system = tempfile::tempdir().unwrap();
        let victim = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(victim.path(), b"keep me").unwrap();
        std::os::unix::fs::symlink(victim.path(), system.path().join(".artcraft-launcher-write-test")).unwrap();
        assert_eq!(mac_applications_dir(system.path(), None), Some(system.path().to_path_buf()));
        assert_eq!(std::fs::read(victim.path()).unwrap(), b"keep me");
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    #[test]
    fn formats_the_system_manages_have_no_single_default_folder() {
        let paths = Paths::under(std::path::Path::new("/tmp/scratch"));
        assert_eq!(default_folder(PackageKind::Deb, None, &paths), None);
        assert_eq!(default_folder(PackageKind::AppImage, None, &paths), None);
    }

    #[cfg(unix)]
    #[test]
    fn msi_install_uses_the_package_target_instead_of_a_symlinked_cache() {
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("persistent cache");
        std::fs::create_dir(&cache).unwrap();
        let file = cache.join("PhotoCraft.msi");
        std::fs::write(&file, b"test package").unwrap();
        let link = dir.path().join("current cache");
        std::os::unix::fs::symlink(&cache, &link).unwrap();
        let command = msi_command(Path::new("msiexec.exe"), &link.join("PhotoCraft.msi")).unwrap();
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(
            args,
            [
                std::ffi::OsStr::new("/i"),
                file.canonicalize().unwrap().as_os_str(),
                std::ffi::OsStr::new("/passive"),
                std::ffi::OsStr::new("/norestart"),
                std::ffi::OsStr::new("/l*v"),
                file.canonicalize().unwrap().with_extension("log").as_os_str()
            ]
        );
    }

    #[test]
    fn an_unavailable_msi_is_refused_before_starting_the_installer() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing.msi");
        let error = msi_command(Path::new("msiexec.exe"), &missing).unwrap_err();
        assert!(error.contains("couldn't resolve the Windows Installer package"), "{error}");
    }

    #[cfg(windows)]
    #[test]
    fn a_short_local_msi_path_keeps_ordinary_windows_syntax() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("package.msi");
        std::fs::write(&file, b"test package").unwrap();
        let resolved = msi_path(&file).unwrap();
        assert!(!resolved.as_os_str().to_string_lossy().starts_with(r"\\?\"), "{resolved:?}");
        assert_eq!(std::fs::read(resolved).unwrap(), b"test package");
    }

    #[test]
    fn selected_folders_must_exist_and_leave_no_probe_files() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(selected_folder(dir.path().to_str().unwrap(), true).unwrap(), dir.path());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        #[cfg(unix)]
        {
            let quoted = dir.path().join("Craft \"Apps\"");
            std::fs::create_dir(&quoted).unwrap();
            assert_eq!(selected_folder(quoted.to_str().unwrap(), true).unwrap(), quoted);
        }
        let missing = dir.path().join("unavailable/Apps");
        assert!(selected_folder(missing.to_str().unwrap(), true).is_err());
        assert!(!missing.exists());
        assert!(selected_folder("relative/folder", true).is_err());
        assert!(selected_folder("bad\nfolder", true).is_err());
        let app = CraftApp::by_id("photocraft").unwrap();
        let locations = InstallLocations { root: Some(dir.path().display().to_string()), ..Default::default() };
        assert_eq!(destination(app, PackageKind::Msi, None, None, &locations).unwrap(), Some(dir.path().join("PhotoCraft")));
        assert_eq!(destination(app, PackageKind::PortableZip, None, None, &locations).unwrap(), Some(dir.path().to_path_buf()));
        let old = record("0.5.0", PackageKind::PortableZip, dir.path().join("PhotoCraft/photocraft.exe"), vec![], false);
        let unavailable = InstallLocations { root: Some(dir.path().join("missing").display().to_string()), ..Default::default() };
        assert_eq!(destination(app, PackageKind::PortableZip, None, Some(&old), &unavailable).unwrap(), None);
        let msi = Installed {
            left_alone: None,
            version: None,
            source: InstallSource::Msi,
            location: dir.path().join("MSI/PhotoCraft/photocraft.exe").display().to_string(),
            package: None,
            externally_managed: false,
            origin: None,
            installation: None,
        };
        assert_eq!(destination(app, PackageKind::Msi, Some(&msi), Some(&old), &unavailable).unwrap(), Some(dir.path().join("MSI/PhotoCraft")));
        assert!(destination(app, PackageKind::TarGz, None, None, &locations).unwrap_err().contains("aren't supported"));
    }

    #[test]
    fn an_app_folder_ignores_the_install_folder_chosen_for_appimages() {
        // The folder the person chose is for AppImages and the like; an app that only comes as a folder from a
        // `.tar.gz` goes to the launcher's own apps folder and must not be refused because of it.
        let app = CraftApp::by_id("filee").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let locations = InstallLocations { root: Some(dir.path().display().to_string()), ..Default::default() };
        assert_eq!(destination(app, PackageKind::TarGzFolder, None, None, &locations).unwrap(), None);
        // The `bin/<app>` tarball keeps refusing a custom folder.
        assert!(destination(app, PackageKind::TarGz, None, None, &locations).unwrap_err().contains("aren't supported"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_app_folder_counts_a_working_folder_only_where_the_app_runs_through_the_system() {
        let dir = tempfile::tempdir().unwrap();
        // Filee starts its own program: a terminal left open in its folder is not the app, but a
        // program running from inside it is.
        let app = CraftApp::by_id("filee").unwrap();
        let folder = dir.path().join("filee");
        std::fs::create_dir(&folder).unwrap();
        let entry = folder.join("Filee");
        std::fs::write(&entry, b"").unwrap();
        assert!(!is_app_running(app, &entry));
        let mut terminal = std::process::Command::new("sleep").arg("30").current_dir(&folder).spawn().unwrap();
        assert!(!is_app_running(app, &entry), "a working folder inside the app folder is not the app");
        terminal.kill().unwrap();
        terminal.wait().unwrap();
        let program = folder.join("sleep");
        std::fs::copy("/bin/sleep", &program).unwrap();
        let mut inside = std::process::Command::new(&program).arg("30").spawn().unwrap();
        assert!(is_app_running(app, &entry), "a program inside the app folder is the app");
        inside.kill().unwrap();
        inside.wait().unwrap();
        assert!(!is_app_running(app, &entry));
        // OpenRefine starts as a `java` from the system's runtime, with neither its entry nor its
        // program inside the folder: a process working inside the folder counts there.
        let app = CraftApp::by_id("openrefine").unwrap();
        let folder = dir.path().join("openrefine");
        std::fs::create_dir(&folder).unwrap();
        let entry = folder.join("refine");
        std::fs::write(&entry, b"").unwrap();
        assert!(!is_app_running(app, &entry));
        let mut child = std::process::Command::new("sleep").arg("30").current_dir(&folder).spawn().unwrap();
        assert!(is_app_running(app, &entry), "a process whose working folder is the app folder is the app");
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(!is_app_running(app, &entry));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_appimage_of_the_same_app_does_not_make_its_shared_folder_count_as_running() {
        // A copy installed as an AppImage sits in a folder shared with other apps: a process running from that folder is
        // not this app, and must not stop its update or removal.
        let app = CraftApp::by_id("filee").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let entry = dir.path().join("Filee-x86_64.AppImage");
        std::fs::write(&entry, b"").unwrap();
        let mut other = std::process::Command::new("sleep").arg("30").current_dir(dir.path()).spawn().unwrap();
        assert!(!is_app_running(app, &entry));
        other.kill().unwrap();
        other.wait().unwrap();
    }

    #[test]
    fn updates_stay_beside_the_launchers_copy_and_new_installs_use_the_chosen_folder() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let path = dir.path().join("old.AppImage");
        let rec = record("0.5.0", PackageKind::AppImage, path.clone(), vec![], false);
        let launcher = Installed {
            left_alone: None,
            version: None,
            source: InstallSource::Launcher,
            location: path.display().to_string(),
            package: None,
            externally_managed: false,
            origin: None,
            installation: None,
        };
        let users = Installed {
            left_alone: None,
            version: None,
            source: InstallSource::AppImage,
            location: "/home/me/AppImages/p.AppImage".into(),
            package: None,
            externally_managed: false,
            origin: None,
            installation: None,
        };
        let chosen = dir.path().join("New apps");
        std::fs::create_dir(&chosen).unwrap();
        let mut locations = InstallLocations { root: Some(chosen.display().to_string()), ..Default::default() };
        assert_eq!(destination(app, PackageKind::AppImage, Some(&launcher), Some(&rec), &locations).unwrap(), Some(dir.path().into()));
        assert_eq!(destination(app, PackageKind::AppImage, Some(&users), None, &locations).unwrap(), None);
        if !process::in_sandbox() {
            assert_eq!(destination(app, PackageKind::AppImage, None, None, &locations).unwrap(), Some(chosen.clone()));
            locations.per_app.insert(app.id.into(), dir.path().display().to_string());
            assert_eq!(destination(app, PackageKind::Dmg, None, None, &locations).unwrap(), Some(dir.path().into()));
        }
    }

    #[test]
    fn msi_folder_assignment_preserves_spaces_unicode_and_root_separators() {
        for (value, argument) in [
            (r"D:\", r#"INSTALLFOLDER="D:\""#),
            (r"D:\Craft Apps\PhotoCraft", r#"INSTALLFOLDER="D:\Craft Apps\PhotoCraft""#),
            (r"\\server\apps\绘画", r#"INSTALLFOLDER="\\server\apps\绘画""#),
            (r"D:\Craft Apps\", r#"INSTALLFOLDER="D:\Craft Apps\""#),
        ] {
            assert_eq!(msi_folder_argument("photocraft", Path::new(value)).unwrap(), argument);
        }
        assert!(msi_folder_argument("photocraft", Path::new("D:\\bad\" TRANSFORMS=evil")).is_err());
        assert!(msi_folder_argument("photocraft", Path::new("D:\\bad\nfolder")).is_err());
    }

    #[test]
    fn msi_updates_keep_the_registered_context_and_new_installs_send_no_scope() {
        // A fresh install passes nothing: the package's own default (per-user for a dual-scope
        // package) applies, and an older per-machine-only package keeps behaving exactly as
        // before.
        assert_eq!(msi_scope_arguments(None), Vec::<&str>::new());
        // A per-user update asks for the documented single-package per-user install...
        assert_eq!(msi_scope_arguments(Some(MsiScope::PerUser)), vec!["ALLUSERS=2", "MSIINSTALLPERUSER=1"]);
        // ...and a per-machine update asks for what per-machine-only packages already set
        // themselves, so it changes nothing for the current releases.
        assert_eq!(msi_scope_arguments(Some(MsiScope::PerMachine)), vec!["ALLUSERS=1"]);
    }

    #[test]
    fn a_declined_windows_permission_is_told_apart_from_a_plain_cancel() {
        // msiexec asked for permission itself: No (1602) is reported as such, never as a silent
        // cancel or a success (#66).
        assert_eq!(explain_asked(Some(1602), true), Err(PERMISSION_DECLINED.into()));
        // Nothing was asked (a per-user install): 1602 is the progress window's own Cancel.
        assert_eq!(explain_asked(Some(1602), false), Err(CANCELLED.into()));
        // A policy that forbids the package is an error that names it, not a declined prompt.
        for asked in [true, false] {
            let policy = explain_asked(Some(1625), asked).unwrap_err();
            assert!(policy.contains("1625") && policy.contains("administrator"), "{policy}");
        }
        // Every other outcome reads as before.
        assert_eq!(explain_asked(Some(0), true), Ok(()));
        assert_eq!(explain_asked(Some(1603), true), explain(Some(1603)));
    }

    #[test]
    fn a_refusal_after_part_of_the_app_was_removed_is_not_reported_as_nothing_changed() {
        let refused = |partly| msi_downgrade::Removal { error: PERMISSION_DECLINED.into(), partly };
        assert_eq!(partly_removed("NAPS2", refused(false)), PERMISSION_DECLINED);
        let partial = partly_removed("NAPS2", refused(true));
        assert!(partial != PERMISSION_DECLINED && partial.contains("partly removed"), "{partial}");
    }

    #[test]
    fn a_removal_refused_for_lack_of_permission_is_found_in_its_log() {
        let utf16 = |text: &str| [0xFF, 0xFE].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect::<Vec<u8>>();
        // Lines as a declined per-machine removal writes them (Windows 11, 29 Nov 2026), the
        // message translated as on an Italian system: only the engine's note is matched.
        let refused = "MSI (s) (10:9C) [08:33:19:571]: Note: 1: 1730 \r\nErrore 1730. Per rimuovere l'applicazione...\r\n";
        assert!(administrator_was_needed(&utf16(refused)));
        assert!(administrator_was_needed(refused.as_bytes()));
        // Another error, a time of day or a product code with the same digits are not it.
        for other in [
            "MSI (s) (10:9C) [08:33:00:498]: Note: 1: 1717 2: NAPS2 \r\n",
            "MSI (s) (10:9C) [17:30:00:000]: Note: 1: 2205 2:  3: Error \r\n",
            "MSI (s) (10:9C) [08:33:00:498]: Note: 1: 1402 2: {30145F95-1730-4839} 3: 2 \r\n",
            "Error 1730. You must be an Administrator to remove this application.\r\n",
        ] {
            assert!(!administrator_was_needed(&utf16(other)), "{other}");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn appimage_updates_replace_only_the_recorded_file_in_the_same_folder() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("Craft Apps");
        std::fs::create_dir(&folder).unwrap();
        let download = dir.path().join("download");
        std::fs::write(&download, "first").unwrap();
        let unrelated = folder.join("photocraft-unrelated.AppImage");
        std::fs::write(&unrelated, "user copy").unwrap();
        let (old, removed) = linux::install_appimage(&download, "photocraft-0.5.0.AppImage", Some(&folder), None, false).unwrap();
        assert!(removed.is_empty());
        assert_eq!(std::fs::read(&old).unwrap(), b"first");
        let rec = record("0.5.0", PackageKind::AppImage, old.clone(), vec![], false);
        std::fs::write(&download, "updated").unwrap();
        let (new, removed) = linux::install_appimage(&download, "photocraft-0.6.0.AppImage", Some(&folder), Some(&rec), false).unwrap();
        assert_eq!(new, folder.join("photocraft-0.6.0.AppImage"));
        assert_eq!(std::fs::read(&new).unwrap(), b"updated");
        assert_eq!(removed.as_slice(), std::slice::from_ref(&old));
        assert!(!old.exists());
        assert_eq!(std::fs::read(&unrelated).unwrap(), b"user copy");
        assert!(linux::install_appimage(&download, "photocraft-unrelated.AppImage", Some(&folder), Some(&rec), false).is_err());
        assert_eq!(std::fs::read(&unrelated).unwrap(), b"user copy");
        let new_rec = record("0.6.0", PackageKind::AppImage, new.clone(), vec![], false);
        assert!(linux::install_appimage(&download, "photocraft-0.6.0.AppImage", Some(&folder), Some(&new_rec), false).is_ok());
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
        let link = folder.join("linked.AppImage");
        std::os::unix::fs::symlink(&unrelated, &link).unwrap();
        let link_rec = record("0.6.0", PackageKind::AppImage, link, vec![], false);
        assert!(linux::install_appimage(&download, "linked.AppImage", Some(&folder), Some(&link_rec), false).is_err());
        assert_eq!(std::fs::read(&unrelated).unwrap(), b"user copy");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_receipted_executable_updates_its_own_file_and_refuses_an_unowned_one() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("apps");
        std::fs::create_dir(&folder).unwrap();
        let download = root.path().join("download");
        std::fs::write(&download, b"old").unwrap();
        let name = "koboldcpp-linux-x64-nocuda";
        let unowned = folder.join("unowned");
        std::fs::write(&unowned, b"user file").unwrap();
        assert!(linux::install_receipted_binary(&download, "unowned", Some(&folder), None, false, PackageKind::LinuxExecutable).is_err());
        assert_eq!(std::fs::read(&unowned).unwrap(), b"user file");
        let wrong_record = record("1.0.0", PackageKind::LinuxExecutable, unowned.clone(), vec![], false);
        assert!(linux::install_receipted_binary(&download, name, Some(&folder), Some(&wrong_record), false, PackageKind::LinuxExecutable).is_err());
        assert_eq!(std::fs::read(&unowned).unwrap(), b"user file");
        let (installed, _) = linux::install_receipted_binary(&download, name, Some(&folder), None, false, PackageKind::LinuxExecutable).unwrap();
        let previous = record("1.0.0", PackageKind::LinuxExecutable, installed.clone(), vec![], false);
        std::fs::write(&download, b"new").unwrap();
        linux::install_receipted_binary(&download, name, Some(&folder), Some(&previous), false, PackageKind::LinuxExecutable).unwrap();
        assert_eq!(std::fs::read(installed).unwrap(), b"new");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn removing_a_receipted_executable_refuses_other_files_and_links() {
        let root = tempfile::tempdir().unwrap();
        let app = artcraft_launcher_core::curated::KOBOLDCPP;
        let foreign = root.path().join("my-document");
        std::fs::write(&foreign, b"user file").unwrap();
        let wrong = record("1.125.1", PackageKind::LinuxExecutable, foreign.clone(), vec![], false);
        assert!(remove_receipted_binary(&app, &foreign, Some(&wrong)).is_err());
        let link = root.path().join("koboldcpp-linux-x64-nocuda");
        std::os::unix::fs::symlink(&foreign, &link).unwrap();
        let linked = record("1.125.1", PackageKind::LinuxExecutable, link.clone(), vec![], false);
        assert!(remove_receipted_binary(&app, &link, Some(&linked)).is_err());
        assert_eq!(std::fs::read(&foreign).unwrap(), b"user file");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_appimage_writes_over_a_users_file_only_when_asked_to() {
        let dir = tempfile::tempdir().unwrap();
        let download = dir.path().join("download");
        std::fs::write(&download, "new").unwrap();
        let folder = dir.path().join("Apps");
        std::fs::create_dir(&folder).unwrap();
        let theirs = folder.join("photocraft.AppImage");
        let personal = dir.path().join("personal.txt");
        std::fs::write(&theirs, "user copy").unwrap();
        std::fs::write(&personal, "user file").unwrap();
        std::os::unix::fs::symlink(&personal, folder.join(".photocraft.AppImage.partial")).unwrap();
        assert!(linux::install_appimage(&download, "photocraft.AppImage", Some(&folder), None, false).is_err());
        assert_eq!(std::fs::read(&theirs).unwrap(), b"user copy");
        linux::install_appimage(&download, "photocraft.AppImage", Some(&folder), None, true).unwrap();
        assert_eq!(std::fs::read(&theirs).unwrap(), b"new");
        assert_eq!(std::fs::read(&personal).unwrap(), b"user file");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2, "staging was left behind");
    }

    /// Checks that `occupied` detects existing targets for portable zips and macOS bundle variants.
    #[test]
    fn a_new_install_reports_what_it_would_write_over() {
        let dir = tempfile::tempdir().unwrap();
        let app = CraftApp::by_id("photocraft").unwrap();
        let paths = Paths::under(dir.path());
        let locations = InstallLocations { root: Some(dir.path().display().to_string()), ..Default::default() };
        let asset = Asset { name: "photocraft.zip".into(), ..Default::default() };
        let is_occupied = |previous| occupied(app, &asset, PackageKind::PortableZip, None, previous, &locations, &paths).unwrap();
        assert_eq!(is_occupied(None), None);
        std::fs::create_dir(dir.path().join("photocraft")).unwrap();
        assert_eq!(is_occupied(None), Some(dir.path().join("photocraft")));
        let old = record("0.5.0", PackageKind::PortableZip, dir.path().join("photocraft/photocraft.exe"), vec![], false);
        assert_eq!(is_occupied(Some(&old)), None);

        let studio = CraftApp { name: "ArtCraft Studio", former_names: &["ArtCraft"], mac_bundle_name: Some("ArtCraft"), ..*app };
        let dmg_asset = Asset { name: "ArtCraft_0.41.1_universal.dmg".into(), ..Default::default() };
        assert_eq!(occupied(&studio, &dmg_asset, PackageKind::Dmg, None, None, &locations, &paths).unwrap(), None);
        std::fs::create_dir(dir.path().join("ArtCraft.app")).unwrap();
        assert_eq!(occupied(&studio, &dmg_asset, PackageKind::Dmg, None, None, &locations, &paths).unwrap(), Some(dir.path().join("ArtCraft.app")));
        std::fs::remove_dir(dir.path().join("ArtCraft.app")).unwrap();
        std::fs::create_dir(dir.path().join("ArtCraft Studio.app")).unwrap();
        assert_eq!(
            occupied(&studio, &dmg_asset, PackageKind::Dmg, None, None, &locations, &paths).unwrap(),
            Some(dir.path().join("ArtCraft Studio.app"))
        );
    }

    #[test]
    fn swap_keeps_the_old_copy_until_the_new_one_is_in_place() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("app");
        let staged = dir.path().join("app.new");
        std::fs::create_dir(&dest).unwrap();
        std::fs::write(dest.join("v"), "old").unwrap();
        std::fs::create_dir(&staged).unwrap();
        std::fs::write(staged.join("v"), "new").unwrap();
        swap_into_place(&staged, &dest).unwrap();
        assert_eq!(std::fs::read_to_string(dest.join("v")).unwrap(), "new");
        assert!(!staged.exists() && !dir.path().join("app.old").exists());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        // A missing staged copy leaves the installed one alone.
        assert!(swap_into_place(&staged, &dest).is_err());
        assert_eq!(std::fs::read_to_string(dest.join("v")).unwrap(), "new");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn swap_preserves_an_unrelated_backup_file() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("app");
        let staged = dir.path().join("app.new");
        let unrelated = dest.with_extension("old");
        std::fs::write(&dest, b"installed app").unwrap();
        std::fs::write(&staged, b"updated app").unwrap();
        std::fs::write(&unrelated, b"user backup").unwrap();
        swap_into_place(&staged, &dest).unwrap();
        assert_eq!(std::fs::read(&unrelated).unwrap(), b"user backup");
        assert_eq!(std::fs::read(&dest).unwrap(), b"updated app");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn swap_preserves_an_unrelated_backup_directory() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("app");
        let staged = dir.path().join("app.new");
        let unrelated = dest.with_extension("old");
        std::fs::create_dir(&dest).unwrap();
        std::fs::write(dest.join("v"), b"installed app").unwrap();
        std::fs::create_dir(&staged).unwrap();
        std::fs::write(staged.join("v"), b"updated app").unwrap();
        std::fs::create_dir(&unrelated).unwrap();
        std::fs::write(unrelated.join("keep.txt"), b"user backup").unwrap();
        swap_into_place(&staged, &dest).unwrap();
        assert_eq!(std::fs::read(unrelated.join("keep.txt")).unwrap(), b"user backup");
        assert_eq!(std::fs::read(dest.join("v")).unwrap(), b"updated app");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn swap_preserves_a_dangling_backup_symlink() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("app");
        let staged = dir.path().join("app.new");
        let unrelated = dest.with_extension("old");
        let target = dir.path().join("missing");
        std::fs::write(&dest, b"installed app").unwrap();
        std::fs::write(&staged, b"updated app").unwrap();
        std::os::unix::fs::symlink(&target, &unrelated).unwrap();
        swap_into_place(&staged, &dest).unwrap();
        assert_eq!(std::fs::read_link(&unrelated).unwrap(), target);
        assert_eq!(std::fs::read(&dest).unwrap(), b"updated app");
    }

    #[test]
    fn a_failed_rollback_keeps_the_old_app_and_reports_its_backup_path() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("app");
        let staged = dir.path().join("app.new");
        std::fs::write(&dest, b"installed app").unwrap();
        std::fs::write(&staged, b"updated app").unwrap();
        let calls = std::cell::Cell::new(0);
        let err = swap_into_place_via(&staged, &dest, |from, to| {
            calls.set(calls.get() + 1);
            match calls.get() {
                1 => std::fs::rename(from, to),
                2 => Err(std::io::Error::other("staged move failed")),
                _ => Err(std::io::Error::other("restore failed")),
            }
        })
        .unwrap_err();
        assert_eq!(calls.get(), 3);
        assert!(err.contains("staged move failed") && err.contains("restore failed"));
        let backup = std::fs::read_dir(dir.path()).unwrap().map(|e| e.unwrap().path()).find(|p| p.is_dir()).unwrap();
        let saved = backup.join("old");
        assert_eq!(std::fs::read(&saved).unwrap(), b"installed app");
        assert!(err.contains(&saved.display().to_string()));
        assert_eq!(std::fs::read(&staged).unwrap(), b"updated app");
    }

    /// Going back is only built for an MSI over an MSI install; anything else refuses before a
    /// byte is downloaded, rather than running a downgrade with no way to put the old copy back.
    #[cfg(windows)]
    #[test]
    fn a_downgrade_refuses_anything_but_an_msi_over_an_msi_install() {
        let app = CraftApp::by_id("photocraft").unwrap();
        let older = release::release_from_sums(app.repo, "v0.23.0", &[]);
        let newer = release::release_from_sums(app.repo, "v0.23.1", &[]);
        let older_msi = older.assets.iter().find(|asset| asset.name.ends_with(".msi")).unwrap();
        let newer_msi = newer.assets.iter().find(|asset| asset.name.ends_with(".msi")).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let http = Http::new().unwrap();
        let locations = InstallLocations::default();
        let portable = Installed {
            version: version::parse("0.23.1"),
            source: InstallSource::Launcher,
            location: dir.path().join("photocraft.exe").display().to_string(),
            package: None,
            externally_managed: false,
            left_alone: None,
            origin: None,
            installation: None,
        };
        let mut phases = vec![];
        let error = {
            let mut phase = |p| phases.push(p);
            let mut job = Job {
                http: &http,
                paths: &paths,
                stop: &Stop::default(),
                phase: &mut phase,
                install_locations: &locations,
                replace: false,
                approved_path: None,
                downgrade: Some(Downgrade::Reinstall { previous: &newer, asset: newer_msi }),
                batch: None,
                place: None,
                put_back: None,
            };
            install(app, &older, older_msi, PackageKind::Msi, Some(&portable), None, &mut job).unwrap_err()
        };
        assert!(error.contains("isn't available for this kind of install"), "{error}");
        assert!(phases.is_empty(), "nothing started");
        assert!(!paths.downloads().exists(), "nothing was downloaded");
    }

    #[test]
    fn each_way_back_is_allowed_only_for_the_install_it_can_undo() {
        let installed = |source| Installed {
            left_alone: None,
            version: version::parse("0.5.0"),
            source,
            location: String::new(),
            package: None,
            externally_managed: false,
            origin: None,
            installation: None,
        };
        let (mac, msi, portable) = (installed(InstallSource::MacApp), installed(InstallSource::Msi), installed(InstallSource::Launcher));
        let (release, asset) = (Release::default(), Asset::default());
        let reinstall = Some(Downgrade::Reinstall { previous: &release, asset: &asset });
        let keep = Some(Downgrade::KeepOldCopy);
        let record = |kind| Record {
            version: "0.5.0".into(),
            kind,
            path: PathBuf::new(),
            installed_at: 0,
            files: Vec::new(),
            needs_root: false,
            dirs: Vec::new(),
        };
        let (appimage, tarball) = (record(PackageKind::AppImage), record(PackageKind::TarGz));
        // A macOS bundle over a Mac app, or an AppImage over one the launcher installed, keeps its
        // old copy until the new one is in place.
        assert!(keeps_old_copy(PackageKind::Dmg, Some(&mac), None));
        assert!(keeps_old_copy(PackageKind::AppImage, Some(&portable), Some(&appimage)));
        assert!(!keeps_old_copy(PackageKind::Dmg, Some(&portable), None));
        assert!(!keeps_old_copy(PackageKind::Dmg, None, None));
        assert!(!keeps_old_copy(PackageKind::Msi, Some(&mac), None));
        // An AppImage the launcher didn't record, a user's own AppImage, and a tarball don't.
        assert!(!keeps_old_copy(PackageKind::AppImage, Some(&portable), None));
        assert!(!keeps_old_copy(PackageKind::AppImage, Some(&installed(InstallSource::AppImage)), Some(&appimage)));
        assert!(!keeps_old_copy(PackageKind::AppImage, Some(&portable), Some(&tarball)));
        assert!(!keeps_old_copy(PackageKind::TarGz, Some(&portable), Some(&tarball)));
        // A Flatpak bundle over the launcher's own Flatpak keeps it; one from a repository doesn't.
        let flatpak = installed(InstallSource::Flatpak);
        let managed = Installed { externally_managed: true, ..installed(InstallSource::Flatpak) };
        assert!(keeps_old_copy(PackageKind::Flatpak, Some(&flatpak), None));
        assert!(downgrade_is_safe(keep, PackageKind::Flatpak, Some(&flatpak), None));
        assert!(!keeps_old_copy(PackageKind::Flatpak, Some(&managed), None));
        assert!(!keeps_old_copy(PackageKind::Flatpak, Some(&portable), None));
        assert!(!keeps_old_copy(PackageKind::Flatpak, None, None));
        // Each way back fits one kind of install; anything else is refused.
        assert!(downgrade_is_safe(None, PackageKind::AppImage, Some(&portable), None));
        assert!(downgrade_is_safe(keep, PackageKind::Dmg, Some(&mac), None));
        assert!(downgrade_is_safe(keep, PackageKind::AppImage, Some(&portable), Some(&appimage)));
        assert!(downgrade_is_safe(reinstall, PackageKind::Msi, Some(&msi), None));
        assert!(!downgrade_is_safe(keep, PackageKind::Msi, Some(&msi), None));
        assert!(!downgrade_is_safe(keep, PackageKind::Dmg, Some(&portable), None));
        assert!(!downgrade_is_safe(keep, PackageKind::AppImage, Some(&portable), None));
        assert!(!downgrade_is_safe(reinstall, PackageKind::Dmg, Some(&mac), None));
        assert!(!downgrade_is_safe(reinstall, PackageKind::AppImage, Some(&portable), Some(&appimage)));
    }

    /// Going back over a Mac app or a launcher AppImage passes the "installed version is newer"
    /// guard and installs the older copy the way an update does, with no older package fetched
    /// first. Each case runs where its package can't really install, so it stops at that step.
    #[test]
    fn a_downgrade_that_keeps_the_old_copy_goes_ahead_without_a_package_to_put_back() {
        use crate::http::tests::{Reply, body, serve};
        let app = &artcraft_launcher_core::catalog::EXAMPLE_APP;
        let dir = tempfile::tempdir().unwrap();
        let old_appimage = dir.path().join("examplecraft-0.4.0-linux-x86_64.AppImage");
        let record = Record {
            version: "0.4.0".into(),
            kind: PackageKind::AppImage,
            path: old_appimage.clone(),
            installed_at: 0,
            files: Vec::new(),
            needs_root: false,
            dirs: Vec::new(),
        };
        let cases = [
            (
                PackageKind::Dmg,
                "examplecraft-0.3.0-macos-universal.dmg",
                InstallSource::MacApp,
                dir.path().join("ExampleCraft.app"),
                None,
                cfg!(target_os = "macos"),
            ),
            (
                PackageKind::AppImage,
                "examplecraft-0.3.0-linux-x86_64.AppImage",
                InstallSource::Launcher,
                old_appimage,
                Some(&record),
                cfg!(target_os = "linux"),
            ),
        ];
        for (kind, name, source, location, previous, installs_here) in cases {
            if installs_here {
                continue;
            }
            let (body, sha) = body();
            let (url, requests) = serve(body.clone(), vec![Reply::Full]);
            let asset = Asset { name: name.into(), size: body.len() as u64, url, sha256: Some(sha) };
            let release = Release { tag: "v0.3.0".into(), version: version::parse("0.3.0"), assets: vec![asset.clone()], ..Release::default() };
            let paths = Paths::under(&dir.path().join(name));
            let http = Http::new().unwrap();
            let installed = Installed {
                left_alone: None,
                version: version::parse("0.4.0"),
                source,
                location: location.display().to_string(),
                package: None,
                externally_managed: false,
                origin: None,
                installation: None,
            };
            let run = |downgrade| {
                let mut phase = |_: JobPhase| {};
                let mut job = Job {
                    http: &http,
                    paths: &paths,
                    stop: &Stop::default(),
                    phase: &mut phase,
                    install_locations: &InstallLocations::default(),
                    replace: false,
                    approved_path: None,
                    downgrade,
                    batch: None,
                    place: None,
                    put_back: None,
                };
                install(app, &release, &asset, kind, Some(&installed), previous, &mut job).unwrap_err()
            };
            // Not chosen by name: still refused as older than the installed copy.
            let refused = run(None);
            assert!(refused.contains("installed version 0.4.0 is newer"), "{name}: {refused}");
            assert!(requests.lock().unwrap().is_empty(), "{name}: nothing was downloaded");
            // Chosen by name: only the chosen version is downloaded, then this system can't install it.
            let error = run(Some(Downgrade::KeepOldCopy));
            assert!(error.contains("isn't supported"), "{name}: {error}");
            assert_eq!(requests.lock().unwrap().len(), 1, "{name}: one package, the chosen one");
        }
    }

    #[test]
    fn a_failed_install_keeps_the_download_for_the_next_try() {
        use crate::http::tests::{Reply, body, serve};
        let app = &artcraft_launcher_core::catalog::EXAMPLE_APP;
        let (body, sha) = body();
        let (url, requests) = serve(body.clone(), vec![Reply::Full, Reply::Full]);
        let asset = Asset { name: "examplecraft-0.3.0-test.pkg".into(), size: body.len() as u64, url, sha256: Some(sha) };
        let release = Release { assets: vec![asset.clone()], ..Release::default() };
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let http = Http::new().unwrap();
        // A format no build of the launcher installs here stands in for any failing install step.
        let kind = if cfg!(windows) { PackageKind::Dmg } else { PackageKind::Msi };
        let mut phases = Vec::new();
        for _ in 0..2 {
            let mut phase = |p: JobPhase| phases.push(p);
            let mut job = Job {
                http: &http,
                paths: &paths,
                stop: &Stop::default(),
                phase: &mut phase,
                install_locations: &InstallLocations::default(),
                replace: false,
                approved_path: None,
                downgrade: None,
                batch: None,
                place: None,
                put_back: None,
            };
            let err = install(app, &release, &asset, kind, None, None, &mut job).unwrap_err();
            assert!(err.contains("isn't supported"), "{err}");
            assert_eq!(std::fs::read(download_path(&paths, &asset)).unwrap(), body);
        }
        assert_eq!(requests.lock().unwrap().len(), 1, "the second try reuses the kept file");
        assert_eq!(phases.iter().filter(|p| **p == JobPhase::Installing).count(), 2);
    }

    #[test]
    fn an_unavailable_custom_folder_is_rejected_before_downloading() {
        use crate::http::tests::{Reply, body, serve};
        let app = CraftApp::by_id("wordcraft").unwrap();
        let (body, sha) = body();
        let (url, requests) = serve(body.clone(), vec![Reply::Full]);
        let asset = Asset { name: "wordcraft-0.3.0-linux-x86_64.AppImage".into(), size: body.len() as u64, url, sha256: Some(sha) };
        let release = Release { assets: vec![asset.clone()], ..Release::default() };
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("unavailable/Apps");
        let locations = InstallLocations { root: Some(missing.display().to_string()), ..Default::default() };
        let paths = Paths::under(dir.path());
        let http = Http::new().unwrap();
        let mut phases = vec![];
        let mut phase = |p| phases.push(p);
        let mut job = Job {
            http: &http,
            paths: &paths,
            stop: &Stop::default(),
            phase: &mut phase,
            install_locations: &locations,
            replace: false,
            approved_path: None,
            downgrade: None,
            batch: None,
            place: None,
            put_back: None,
        };
        let error = install(app, &release, &asset, PackageKind::AppImage, None, None, &mut job).unwrap_err();
        assert!(error.contains("folder is unavailable") || (process::in_sandbox() && error.contains("aren't supported")), "{error}");
        assert!(requests.lock().unwrap().is_empty());
        assert!(phases.is_empty());
        assert!(!missing.exists());
    }

    #[test]
    fn official_spaced_download_names_require_exact_asset_and_receipt() {
        use crate::http::tests::body;
        let (body, sha) = body();
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let http = Http::new().unwrap();
        let app = &artcraft_launcher_core::catalog::EXAMPLE_APP;
        let mut phase = |_| ();
        let mut job = Job {
            http: &http,
            paths: &paths,
            stop: &Stop::default(),
            phase: &mut phase,
            install_locations: &InstallLocations::default(),
            replace: false,
            approved_path: None,
            downgrade: None,
            batch: None,
            place: None,
            put_back: None,
        };
        for name in ["Wireshark 4.6.10.dmg", "Wireshark 5.0.0.dmg", "Own official disk image.dmg"] {
            let asset =
                Asset { name: name.into(), size: body.len() as u64, url: "https://example.test/official.dmg".into(), sha256: Some(sha.clone()) };
            let release = Release { assets: vec![asset.clone()], ..Release::default() };
            let dest = download_path(&paths, &asset);
            std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
            std::fs::write(&dest, &body).unwrap();
            assert_eq!(download(app, &release, &asset, &mut job).unwrap().0, dest);
            for changed in [
                Asset { name: name.to_ascii_lowercase(), ..asset.clone() },
                Asset { url: "https://example.test/other.dmg".into(), ..asset.clone() },
                Asset { size: asset.size + 1, ..asset.clone() },
                Asset { sha256: Some("f".repeat(64)), ..asset.clone() },
            ] {
                assert!(download(app, &release, &changed, &mut job).unwrap_err().contains("unexpected file name"));
            }
            assert!(download(app, &Release::default(), &asset, &mut job).unwrap_err().contains("unexpected file name"));
            for bad in ["../a b.dmg", "a /b.dmg", "a \\b.dmg", "a ..b.dmg", "a\tb.dmg", "a\nb.dmg", "a\0b.dmg", "-a b.dmg", "a b.dmg ", "a b.dmg."] {
                let changed = Asset { name: bad.into(), ..asset.clone() };
                let official = Release { assets: vec![changed.clone()], ..Release::default() };
                assert!(download(app, &official, &changed, &mut job).unwrap_err().contains("unexpected file name"));
            }
            for incomplete in [
                Asset { size: 0, ..asset.clone() },
                Asset { sha256: None, ..asset.clone() },
                Asset { sha256: Some("broken".into()), ..asset.clone() },
            ] {
                let official = Release { assets: vec![incomplete.clone()], ..Release::default() };
                assert!(download(app, &official, &incomplete, &mut job).is_err());
            }
            assert_eq!(std::fs::read(dest).unwrap(), body);
        }
    }

    #[test]
    fn a_release_without_a_checksum_is_refused_before_anything_is_fetched() {
        use crate::http::tests::{Reply, body, serve};
        let app = &artcraft_launcher_core::catalog::EXAMPLE_APP;
        let (body, _) = body();
        let (url, requests) = serve(body.clone(), vec![Reply::Full]);
        // Neither a per-file digest nor a SHA256SUMS.txt in the release.
        let asset = Asset { name: "examplecraft-0.3.1-test.pkg".into(), size: body.len() as u64, url, sha256: None };
        let release = Release { assets: vec![asset.clone()], ..Release::default() };
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let http = Http::new().unwrap();
        let kind = if cfg!(windows) { PackageKind::Dmg } else { PackageKind::Msi };
        let mut phases = Vec::new();
        let mut phase = |p: JobPhase| phases.push(p);
        let mut job = Job {
            http: &http,
            paths: &paths,
            stop: &Stop::default(),
            phase: &mut phase,
            install_locations: &InstallLocations::default(),
            replace: false,
            approved_path: None,
            downgrade: None,
            batch: None,
            place: None,
            put_back: None,
        };
        let err = install(app, &release, &asset, kind, None, None, &mut job).unwrap_err();
        assert!(err.contains("publishes no checksum"), "{err}");
        assert!(!download_path(&paths, &asset).exists());
        assert!(requests.lock().unwrap().is_empty(), "nothing was fetched");
        assert!(!phases.contains(&JobPhase::Installing));
    }

    #[cfg(unix)]
    fn tarball(path: &Path, entries: &[&str]) {
        let f = std::fs::File::create(path).unwrap();
        let mut b = tar::Builder::new(flate2::write::GzEncoder::new(f, flate2::Compression::fast()));
        for name in entries {
            let mut h = tar::Header::new_gnu();
            h.set_size(2);
            h.set_mode(0o755);
            h.set_cksum();
            b.append_data(&mut h, name, &b"hi"[..]).unwrap();
        }
        b.into_inner().unwrap().finish().unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn lays_out_both_freebsd_tarball_styles_like_usr_local() {
        let app = CraftApp::by_id("wordcraft").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let tree_style = dir.path().join("tree.tar.gz");
        tarball(
            &tree_style,
            &["wordcraft-0.3.0-freebsd-x86_64/bin/wordcraft", "wordcraft-0.3.0-freebsd-x86_64/share/applications/ai.storyteller.wordcraft.desktop"],
        );
        let flat_style = dir.path().join("flat.tar.gz");
        tarball(
            &flat_style,
            &[
                "wordcraft-0.3.0-freebsd-x86_64/wordcraft",
                "wordcraft-0.3.0-freebsd-x86_64/wordcraft-cli",
                "wordcraft-0.3.0-freebsd-x86_64/README.md",
                "wordcraft-0.3.0-freebsd-x86_64/ai.storyteller.wordcraft.desktop",
                "wordcraft-0.3.0-freebsd-x86_64/ai.storyteller.wordcraft.png",
            ],
        );
        for file in [tree_style, flat_style] {
            let root = tree::unpack(app, &file, &dir.path().join("staging")).unwrap();
            let files = tree::files(&root).unwrap();
            assert!(files.contains(&PathBuf::from("bin/wordcraft")), "{files:?}");
            assert!(files.contains(&PathBuf::from("share/applications/ai.storyteller.wordcraft.desktop")), "{files:?}");
            assert!(!files.iter().any(|f| f.ends_with("README.md")), "{files:?}");
        }
        let bad = dir.path().join("bad.tar.gz");
        tarball(&bad, &["x/README.md"]);
        assert!(tree::unpack(app, &bad, &dir.path().join("staging")).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn tree_files_does_not_traverse_directory_symlinks() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("root");
        let external = dir.path().join("external");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(&external).unwrap();
        std::fs::write(root.join("regular.txt"), b"hi").unwrap();
        std::fs::write(external.join("secret.txt"), b"secret").unwrap();
        std::os::unix::fs::symlink(&external, root.join("link_to_external")).unwrap();

        let list = tree::files(&root).unwrap();
        assert_eq!(list, vec![PathBuf::from("link_to_external"), PathBuf::from("regular.txt")]);
    }

    #[cfg(target_os = "freebsd")]
    #[test]
    fn remove_files_refuses_escaping_paths() {
        assert!(freebsd::remove_files("wordcraft", &[PathBuf::from("/etc/shadow")], false).is_err());
        if let Some(home) = dirs::home_dir() {
            let prefix = home.join(".local");
            assert!(freebsd::remove_files("wordcraft", &[prefix.join("../escaped")], false).is_err());
        }
    }

    #[test]
    fn single_top_folder_rejects_symlink() {
        let dir = tempfile::tempdir().unwrap();
        let real_dir = dir.path().join("real");
        std::fs::create_dir_all(&real_dir).unwrap();
        let staging = dir.path().join("staging");
        std::fs::create_dir_all(&staging).unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&real_dir, staging.join("symlink_dir")).unwrap();
            let res = single_top_folder(&staging).unwrap();
            assert_eq!(res, staging, "a directory symlink must not be chosen as top folder");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_tarball_install_lives_in_the_launchers_folder_and_keeps_the_apps_home() {
        let app = CraftApp::by_id("wordcraft").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let file = dir.path().join("wordcraft-0.3.0-linux-x86_64.tar.gz");
        tarball(
            &file,
            &[
                "wordcraft-0.3.0-linux-x86_64/bin/wordcraft",
                "wordcraft-0.3.0-linux-x86_64/bin/wordcraft-cli",
                "wordcraft-0.3.0-linux-x86_64/share/applications/ai.storyteller.wordcraft.desktop",
            ],
        );

        let bin = linux::install_tree(app, &file, &paths).unwrap();
        let root = paths.apps().join("wordcraft");
        assert_eq!(bin, root.join("bin").join("wordcraft"));
        assert!(bin.is_file(), "the app's binary wasn't unpacked");
        assert!(root.join("share/applications/ai.storyteller.wordcraft.desktop").is_file(), "share/ wasn't unpacked");
        assert!(!paths.cache.join("wordcraft.new").exists(), "the staging folder was left behind");

        // The app's own home sits beside the tree, and an update keeps it.
        let home = paths.app_home(app.id);
        std::fs::create_dir_all(home.join(".config/wordcraft")).unwrap();
        std::fs::write(home.join(".config/wordcraft/settings.toml"), "keep me").unwrap();
        linux::install_tree(app, &file, &paths).unwrap();
        assert_eq!(std::fs::read_to_string(home.join(".config/wordcraft/settings.toml")).unwrap(), "keep me");

        // Removing the install takes the tree and nothing else.
        linux::remove_tree(app, &paths, None).unwrap();
        assert!(!bin.exists() && !root.join("share").exists());
        assert!(home.join(".config/wordcraft/settings.toml").is_file(), "the app's settings were removed with it");
        assert!(linux::remove_tree(app, &paths, None).is_err(), "a second removal says there is nothing there");
    }

    /// The record a tarball install leaves: the app's folder is listed when the launcher made it.
    #[cfg(target_os = "linux")]
    fn tarball_record(paths: &Paths, bin: PathBuf, ours: bool) -> Record {
        let dirs = if ours { vec![paths.apps().join("wordcraft")] } else { Vec::new() };
        Record { version: "0.3.0".into(), kind: PackageKind::TarGz, path: bin, installed_at: 0, files: Vec::new(), needs_root: false, dirs }
    }

    #[cfg(target_os = "linux")]
    fn wordcraft_tarball(dir: &Path, entries: &[&str]) -> PathBuf {
        let file = dir.join("wordcraft-0.3.0-linux-x86_64.tar.gz");
        tarball(&file, entries);
        file
    }

    /// #354: with no settings of the app to keep, the folder the launcher made for it goes too.
    #[cfg(target_os = "linux")]
    #[test]
    fn removing_a_tarball_app_without_settings_leaves_no_empty_folder() {
        let app = CraftApp::by_id("wordcraft").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let file =
            wordcraft_tarball(dir.path(), &["wordcraft-0.3.0-linux-x86_64/bin/wordcraft", "wordcraft-0.3.0-linux-x86_64/share/doc/wordcraft/README"]);
        let (bin, ours) = linux::install_tree_owning(app, &file, &paths, false).unwrap();
        assert!(ours, "the launcher made the app's folder");
        linux::remove_tree(app, &paths, Some(&tarball_record(&paths, bin, ours))).unwrap();
        assert!(!paths.apps().join("wordcraft").exists(), "the app's folder was left empty");
        assert!(paths.apps().exists(), "the folder of all the apps is shared and stays");
    }

    /// A folder that was there before the install is the user's: the removal takes the launcher's
    /// two folders and leaves it, empty as it is.
    #[cfg(target_os = "linux")]
    #[test]
    fn removing_a_tarball_app_keeps_a_folder_it_did_not_make() {
        let app = CraftApp::by_id("wordcraft").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        std::fs::create_dir_all(paths.apps().join("wordcraft")).unwrap();
        let file = wordcraft_tarball(dir.path(), &["wordcraft-0.3.0-linux-x86_64/bin/wordcraft"]);
        let (bin, ours) = linux::install_tree_owning(app, &file, &paths, false).unwrap();
        assert!(!ours, "the folder was there before");
        linux::remove_tree(app, &paths, Some(&tarball_record(&paths, bin, ours))).unwrap();
        assert!(paths.apps().join("wordcraft").is_dir(), "a folder the launcher did not make was removed");
        // The same when the record is gone or never listed folders.
        assert!(linux::remove_tree(app, &paths, None).is_err());
    }

    /// An update keeps the ownership the first install recorded.
    #[cfg(target_os = "linux")]
    #[test]
    fn an_update_of_a_tarball_app_keeps_the_ownership_of_its_folder() {
        let app = CraftApp::by_id("wordcraft").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let file = wordcraft_tarball(dir.path(), &["wordcraft-0.3.0-linux-x86_64/bin/wordcraft"]);
        let (_, first) = linux::install_tree_owning(app, &file, &paths, false).unwrap();
        let (bin, second) = linux::install_tree_owning(app, &file, &paths, first).unwrap();
        assert!(first && second);
        linux::remove_tree(app, &paths, Some(&tarball_record(&paths, bin, second))).unwrap();
        assert!(!paths.apps().join("wordcraft").exists());
    }

    /// A file of the user in the app's folder keeps the folder; the launcher takes only its own two.
    #[cfg(target_os = "linux")]
    #[test]
    fn removing_a_tarball_app_keeps_its_folder_when_it_holds_something_of_the_user() {
        let app = CraftApp::by_id("wordcraft").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let file = wordcraft_tarball(dir.path(), &["wordcraft-0.3.0-linux-x86_64/bin/wordcraft"]);
        let (bin, ours) = linux::install_tree_owning(app, &file, &paths, false).unwrap();
        let mine = paths.apps().join("wordcraft/notes.txt");
        std::fs::write(&mine, "mine").unwrap();
        linux::remove_tree(app, &paths, Some(&tarball_record(&paths, bin, ours))).unwrap();
        assert_eq!(std::fs::read_to_string(mine).unwrap(), "mine");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_tarball_binary_that_is_a_symlink_out_of_the_tree_is_refused() {
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;
        let app = CraftApp::by_id("wordcraft").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());

        // A working install the rejected update must leave untouched.
        let good = dir.path().join("wordcraft-0.3.0-linux-x86_64.tar.gz");
        tarball(&good, &["wordcraft-0.3.0-linux-x86_64/bin/wordcraft"]);
        let bin = linux::install_tree(app, &good, &paths).unwrap();
        assert_eq!(std::fs::read_to_string(&bin).unwrap(), "hi");

        // A file outside the install tree that the archive tries to chmod through a symlink.
        let outside = dir.path().join("victim");
        std::fs::write(&outside, b"secret").unwrap();
        std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o600)).unwrap();

        // A tarball whose bin/wordcraft is a symlink to that external file.
        let file = dir.path().join("evil.tar.gz");
        let f = std::fs::File::create(&file).unwrap();
        let mut b = tar::Builder::new(flate2::write::GzEncoder::new(f, flate2::Compression::fast()));
        let mut link = tar::Header::new_gnu();
        link.set_entry_type(tar::EntryType::Symlink);
        link.set_size(0);
        link.set_mode(0o777);
        link.set_cksum();
        b.append_link(&mut link, "wordcraft-0.3.0-linux-x86_64/bin/wordcraft", &outside).unwrap();
        // A second real file so the top folder is detected.
        let mut reg = tar::Header::new_gnu();
        reg.set_size(2);
        reg.set_mode(0o644);
        reg.set_cksum();
        b.append_data(&mut reg, "wordcraft-0.3.0-linux-x86_64/share/applications/ai.storyteller.wordcraft.desktop", &b"hi"[..]).unwrap();
        b.into_inner().unwrap().finish().unwrap();
        drop(std::io::stdout().flush());

        let result = linux::install_tree(app, &file, &paths);
        assert!(result.is_err(), "a symlink binary must be rejected: {result:?}");
        assert!(result.unwrap_err().contains("symlink"));
        // The external file keeps its original mode: the chmod never reached it.
        let mode = std::fs::metadata(&outside).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "the external file's permissions must be untouched");
        // The rejected update left the previously installed, working binary fully intact.
        assert!(bin.is_file(), "the rejected update must not remove the working binary");
        assert_eq!(std::fs::read_to_string(&bin).unwrap(), "hi");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_app_sees_its_own_home_and_the_xdg_folders_inside_it() {
        let home = PathBuf::from("/data/apps/photocraft/home");
        let env = home_env(&home);
        assert_eq!(env[0], ("HOME", home.clone()));
        for (name, dir) in &env[1..] {
            assert!(dir.starts_with(&home), "{name}: {}", dir.display());
        }
        for wanted in ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_STATE_HOME"] {
            assert!(env.iter().any(|(name, _)| *name == wanted), "{wanted} isn't set");
        }
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    #[test]
    fn root_commands_run_programs_by_absolute_path_from_the_given_dirs() {
        use std::ffi::OsStr;
        let root = tempfile::tempdir().unwrap();
        let (usr_bin, sbin) = (root.path().join("usr/bin"), root.path().join("sbin"));
        std::fs::create_dir_all(&usr_bin).unwrap();
        std::fs::create_dir_all(&sbin).unwrap();
        std::fs::write(usr_bin.join("rpm"), b"").unwrap();
        std::fs::write(sbin.join("rpm"), b"").unwrap();
        std::fs::write(sbin.join("zypper"), b"").unwrap();
        let dirs = [&usr_bin, &sbin];
        let run = |args: &[&str]| {
            let args: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
            with_absolute_program(&dirs, &args).map(|a| a.into_iter().map(PathBuf::from).collect::<Vec<_>>())
        };

        // The first directory that has the program wins, and the arguments follow unchanged.
        assert_eq!(run(&["rpm", "-e", "wordcraft"]), Ok(vec![usr_bin.join("rpm"), "-e".into(), "wordcraft".into()]));
        assert_eq!(run(&["zypper"]), Ok(vec![sbin.join("zypper")]));
        // A program that isn't in those directories isn't looked for anywhere else.
        assert_eq!(run(&["dnf", "remove"]), Err("dnf isn't installed".into()));
        // An absolute path is kept; a relative path with folders in it is refused.
        assert_eq!(run(&["/bin/cp", "-R"]), Ok(vec!["/bin/cp".into(), "-R".into()]));
        assert!(run(&["../usr/bin/rpm"]).is_err());
        assert!(run(&["bin/rpm"]).is_err());
        assert!(run(&[]).is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn several_debs_fit_one_apt_call_and_share_its_result() {
        // The files are appended to this, so it must end where apt expects packages.
        assert_eq!(
            linux::install_command(PackageKind::Deb),
            Some(&["apt-get", "-o", "DPkg::Lock::Timeout=60", "install", "-y", "--allow-downgrades"][..])
        );
        assert_eq!(linux::install_command(PackageKind::Flatpak), None);
        let failed = || Err("the system installer stopped with error 100".to_string());
        assert_eq!(linux::shared_outcome(Ok(()), 3), Ok(()));
        assert_eq!(linux::shared_outcome(failed(), 1), failed());
        assert_eq!(
            linux::shared_outcome(failed(), 3),
            Err("the system installer stopped with error 100 while handling 3 apps together. Try them one at a time.".into())
        );
        // A dismissed password prompt stays a cancellation for every app, not an error.
        assert_eq!(linux::shared_outcome(Err("cancelled".into()), 3), Err("cancelled".into()));
    }

    /// Installs two `.deb` files that reach the installer together (both wait behind a running
    /// install), with a stand-in for `pkexec` that exits with `code`. Returns every argument
    /// list that reached it, and each job's result.
    #[cfg(target_os = "linux")]
    fn two_debs_through_pkexec(code: i32) -> (Vec<Vec<String>>, Vec<Result<(), String>>) {
        use std::sync::{Mutex, mpsc};
        let queue = crate::queue::Queue::new();
        let ran = Mutex::new(Vec::new());
        let run = |args: &[&std::ffi::OsStr]| {
            ran.lock().unwrap().push(args.iter().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>());
            root_outcome(Some(code))
        };
        let root = linux::Root { queue: &queue, run: &run };
        let (started, has_started) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let (waiting, waits) = mpsc::channel();
        let results = std::thread::scope(|scope| {
            let (queue, root) = (&queue, &root);
            scope.spawn(move || {
                queue.alone(&|| false, &mut |_| {}, || {
                    started.send(()).unwrap();
                    released.recv().unwrap();
                });
            });
            has_started.recv().unwrap();
            let jobs = ["/downloads/a.deb", "/downloads/b.deb"].map(|file| {
                let waiting = waiting.clone();
                scope.spawn(move || {
                    let mut phase = |p: JobPhase| {
                        if p == JobPhase::Waiting {
                            waiting.send(()).unwrap();
                        }
                    };
                    linux::install_package_via(root, PackageKind::Deb, Path::new(file), None, None, &Stop::default(), &mut phase)
                })
            });
            waits.recv().unwrap();
            waits.recv().unwrap();
            release.send(()).unwrap();
            jobs.map(|j| j.join().unwrap()).to_vec()
        });
        (ran.into_inner().unwrap(), results)
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn two_debs_reach_root_as_one_apt_call() {
        let (ran, results) = two_debs_through_pkexec(0);
        assert_eq!(ran.len(), 1, "{ran:?}");
        let (command, files) = ran[0].split_at(6);
        assert_eq!(command, ["apt-get", "-o", "DPkg::Lock::Timeout=60", "install", "-y", "--allow-downgrades"]);
        let mut files = files.to_vec();
        files.sort();
        assert_eq!(files, ["/downloads/a.deb", "/downloads/b.deb"]);
        assert_eq!(results, [Ok(()), Ok(())]);

        // The password prompt was dismissed: one call, and both apps are cancelled, not failed.
        let (ran, results) = two_debs_through_pkexec(126);
        assert_eq!(ran.len(), 1, "{ran:?}");
        assert_eq!(results, vec![Err("cancelled".to_string()); 2]);

        // No prompt could be shown (no polkit agent): a failure with its cause, not a cancel.
        let (ran, results) = two_debs_through_pkexec(127);
        assert_eq!(ran.len(), 1, "{ran:?}");
        let error = "the system installer stopped with error 127 (usually refused permission or no polkit authentication agent) while handling 2 apps together. Try them one at a time.";
        assert_eq!(results, vec![Err(error.to_string()); 2]);

        // apt failed: both apps say so, and how to find the one at fault.
        let (ran, results) = two_debs_through_pkexec(100);
        assert_eq!(ran.len(), 1, "{ran:?}");
        let error = "the system installer stopped with error 100 while handling 2 apps together. Try them one at a time.";
        assert_eq!(results, vec![Err(error.to_string()); 2]);
    }

    /// An "update all" of two `.deb` apps whose downloads finish one after the other, on an idle
    /// system: with a batch, the first to finish holds back from the installer until the second
    /// arrives, so the password is asked for once — without the batch, each gets its own call.
    #[cfg(target_os = "linux")]
    #[test]
    fn two_gathered_debs_share_one_password_prompt_without_a_busy_installer() {
        use std::sync::Mutex;

        let queue = crate::queue::Queue::new();
        let ran = Mutex::new(Vec::new());
        let run = |args: &[&std::ffi::OsStr]| {
            ran.lock().unwrap().push(args.iter().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>());
            root_outcome(Some(0))
        };
        let root = linux::Root { queue: &queue, run: &run };
        let gather = queue.gather(2);
        let results = std::thread::scope(|scope| {
            let root = &root;
            let jobs: Vec<_> = ["/downloads/a.deb", "/downloads/b.deb"]
                .iter()
                .enumerate()
                .map(|(at, file)| {
                    let gather = gather.clone();
                    scope.spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(30 * at as u64));
                        linux::install_package_via(root, PackageKind::Deb, Path::new(file), None, Some(gather), &Stop::default(), &mut |_| ())
                    })
                })
                .collect();
            jobs.into_iter().map(|job| job.join().unwrap()).collect::<Vec<_>>()
        });
        let calls = ran.into_inner().unwrap();
        assert_eq!(calls.len(), 1, "one call for the whole batch: {calls:?}");
        let mut files = calls[0].split_at(6).1.to_vec();
        files.sort();
        assert_eq!(files, ["/downloads/a.deb", "/downloads/b.deb"]);
        assert_eq!(results, vec![Ok(()), Ok(())]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn flatpak_bundle_install_failure_reports_clean_error() {
        if !crate::process::is_flatpak_available() {
            return;
        }
        let queue = crate::queue::Queue::new();
        let root = linux::Root { queue: &queue, run: &|_| Ok(()) };
        let result = linux::install_package_via(
            &root,
            PackageKind::Flatpak,
            Path::new("/nonexistent/file.flatpak"),
            None,
            None,
            &Stop::default(),
            &mut |_| (),
        );
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.starts_with("Flatpak couldn't install the bundle: "), "unexpected error: {err}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_program_without_a_window_gets_no_menu_entry() {
        // A menu entry would start it outside the launcher: no registry, no stop, no checks of the port or the user.
        let app = CraftApp::by_id("memos").unwrap();
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("share");
        let program = root.path().join("memos/memos");
        std::fs::create_dir_all(program.parent().unwrap()).unwrap();
        std::fs::write(&program, b"").unwrap();
        assert!(linux::integrate_into(&data, app, &program, &[], None).is_empty());
        assert!(!data.exists(), "nothing was written under the menu folders");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn adds_and_removes_only_its_own_menu_entry_and_icon() {
        let app = CraftApp::by_id("wordcraft").unwrap();
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("share");
        let desktop = data.join("applications/ai.storyteller.wordcraft.desktop");
        let icon = data.join("icons/hicolor/128x128/apps/ai.storyteller.wordcraft.png");
        let old = root.path().join("My Apps/wordcraft-0.2.0-linux-x86_64.AppImage");
        let new = root.path().join("My Apps/wordcraft-0.3.0-linux-x86_64.AppImage");
        std::fs::create_dir_all(new.parent().unwrap()).unwrap();
        std::fs::write(&new, b"").unwrap();

        // Fresh install: entry and icon written and recorded.
        let files = linux::integrate_into(&data, app, &new, &[], None);
        assert_eq!(files, [icon.clone(), desktop.clone()]);
        let text = std::fs::read_to_string(&desktop).unwrap();
        assert!(text.contains("Exec=\"") && text.contains("My Apps/wordcraft-0.3.0-linux-x86_64.AppImage\" %F\n"), "{text}");
        assert!(text.contains("Icon=ai.storyteller.wordcraft\n"));
        assert!(std::fs::read(&icon).unwrap().starts_with(b"\x89PNG"));
        let rec = record("0.3.0", PackageKind::AppImage, new.clone(), files, false);

        // An update rewrites both.
        assert_eq!(linux::integrate_into(&data, app, &new, &[], Some(&rec)).len(), 2);

        // Someone else's entry and icon are left alone (and not recorded).
        std::fs::write(&desktop, "[Desktop Entry]\nExec=/usr/bin/wordcraft\n").unwrap();
        std::fs::write(&icon, b"theirs").unwrap();
        assert!(linux::integrate_into(&data, app, &new, &[], None).is_empty());
        assert_eq!(std::fs::read(&icon).unwrap(), b"theirs");
        // ...unless the entry runs a copy this install just replaced (the app wrote it itself).
        std::fs::write(&desktop, format!("[Desktop Entry]\nExec=\"{}\" %F\n", old.display())).unwrap();
        assert_eq!(linux::integrate_into(&data, app, &new, std::slice::from_ref(&old), None), std::slice::from_ref(&desktop));
        assert!(desktop_entry_is_ours(&desktop));

        // Uninstall: an icon the record doesn't list stays; the entry for the removed copy goes.
        std::fs::remove_file(&new).unwrap();
        linux::unintegrate_from(&data, app, &new, None);
        assert!(!desktop.exists());
        assert_eq!(std::fs::read(&icon).unwrap(), b"theirs");
        // With the record, the launcher's icon goes too.
        std::fs::remove_file(&icon).unwrap();
        std::fs::write(&new, b"").unwrap();
        let files = linux::integrate_into(&data, app, &new, &[], None);
        let rec = record("0.3.0", PackageKind::AppImage, new.clone(), files, false);
        std::fs::remove_file(&new).unwrap();
        linux::unintegrate_from(&data, app, &new, Some(&rec));
        assert!(!desktop.exists() && !icon.exists());
        // Someone else's entry survives an uninstall.
        std::fs::write(&desktop, "[Desktop Entry]\nExec=/usr/bin/wordcraft\n").unwrap();
        linux::unintegrate_from(&data, app, &new, Some(&rec));
        assert!(desktop.exists());
    }

    #[cfg(target_os = "linux")]
    fn desktop_entry_is_ours(path: &Path) -> bool {
        crate::desktop_entry::is_ours(&std::fs::read_to_string(path).unwrap())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn immutable_ostree_offers_no_deb_or_rpm() {
        if !Path::new("/run/ostree-booted").exists() {
            return;
        }
        let kinds = available_kinds();
        assert!(!kinds.contains(&PackageKind::Rpm), "{kinds:?}");
        assert!(!kinds.contains(&PackageKind::Deb), "{kinds:?}");
        assert!(kinds.contains(&PackageKind::AppImage), "{kinds:?}");
    }

    #[test]
    fn updates_keep_the_installed_format() {
        let inst = |source| Installed {
            left_alone: None,
            version: None,
            source,
            location: String::new(),
            package: None,
            externally_managed: false,
            origin: None,
            installation: None,
        };
        let app = artcraft_launcher_core::CraftApp::by_id("photocraft").unwrap();
        let available = available_kinds();
        if let Some(first) = available.first() {
            assert_eq!(choose_kinds(app, None, None, &[]).first(), Some(first));
        }
        #[cfg(target_os = "macos")]
        assert_eq!(choose_kinds(app, Some(&inst(InstallSource::MacApp)), None, &[]), [PackageKind::Dmg]);
        #[cfg(windows)]
        assert_eq!(choose_kinds(app, Some(&inst(InstallSource::Msi)), None, &[]), [PackageKind::Msi]);
        #[cfg(target_os = "linux")]
        assert_eq!(choose_kinds(app, Some(&inst(InstallSource::AppImage)), None, &[]), [PackageKind::AppImage]);
        let _ = inst;
    }

    #[test]
    fn only_the_release_arch_package_is_updated_by_the_launcher() {
        let pacman = |name: &str| Installed {
            left_alone: None,
            version: None,
            source: InstallSource::Pacman,
            location: String::new(),
            package: Some(name.into()),
            externally_managed: false,
            origin: None,
            installation: None,
        };
        let app = artcraft_launcher_core::CraftApp::by_id("wordcraft").unwrap();
        assert!(is_release_arch_package(app, &pacman("ai.storyteller.wordcraft")));
        for aur in ["wordcraft", "wordcraft-bin", "wordcraft-git"] {
            assert!(!is_release_arch_package(app, &pacman(aur)), "{aur}");
        }
        assert_eq!(managed_elsewhere_with(app, &pacman("ai.storyteller.wordcraft"), false, |_| None), None);
        assert_eq!(managed_elsewhere_with(app, &pacman("wordcraft-bin"), true, |_| None), None);
    }

    #[test]
    fn arch_packages_from_a_repository_are_updated_with_the_system() {
        let app = artcraft_launcher_core::CraftApp::by_id("wordcraft").unwrap();
        let hint = pacman_update_hint(app, "wordcraft-bin", Some("omarchy"));
        assert!(hint.starts_with("WordCraft was installed from the omarchy repository or the AUR (wordcraft-bin)."));
        assert!(hint.ends_with("or sudo pacman -Syu"));

        let aur_hint = pacman_update_hint(app, "wordcraft-bin", None);
        assert!(aur_hint.starts_with("WordCraft was installed from the AUR (wordcraft-bin)."));

        let si = "Repository      : omarchy\nName            : wordcraft-bin\nVersion         : 0.6.1-1\n";
        assert_eq!(parse_pacman_repo(si).as_deref(), Some("omarchy"));
        assert_eq!(parse_pacman_repo("Name : wordcraft-bin\n"), None);
        assert_eq!(parse_pacman_repo("Repository :\n"), None);
    }

    #[test]
    fn aur_packages_are_not_updated_as_arch_pkg() {
        let pacman = |name: &str| Installed {
            left_alone: None,
            version: None,
            source: InstallSource::Pacman,
            location: String::new(),
            package: Some(name.into()),
            externally_managed: false,
            origin: None,
            installation: None,
        };
        let app = artcraft_launcher_core::CraftApp::by_id("filmcraft").unwrap();
        let installed = pacman("filmcraft-bin");
        assert!(managed_elsewhere_with(app, &installed, false, |_| None).is_some());
        assert_eq!(choose_kinds_with(app, Some(&installed), None, &[], &[], false), Vec::<PackageKind>::new());
        assert_eq!(choose_kinds_with(app, Some(&installed), None, &[PackageKind::ArchPkg], &[PackageKind::ArchPkg], true), Vec::<PackageKind>::new());
    }

    #[test]
    fn a_macos_build_installs_only_when_its_team_is_known() {
        let sc = artcraft_launcher_core::CraftApp::by_id("solidcraft").unwrap();
        assert_eq!(choose_kinds_with(sc, None, None, &[], &[PackageKind::Dmg], false), [PackageKind::Dmg]);
        let unsigned = artcraft_launcher_core::CraftApp { mac_team: None, ..*sc };
        assert_eq!(choose_kinds_with(&unsigned, None, None, &[], &[PackageKind::Dmg], false), Vec::<PackageKind>::new());
        let photo = artcraft_launcher_core::CraftApp::by_id("photocraft").unwrap();
        assert_eq!(choose_kinds_with(photo, None, None, &[], &[PackageKind::Dmg], false), [PackageKind::Dmg]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn only_an_apps_own_older_flatpak_id_is_retired() {
        use super::linux::former_flatpak;
        let flatpak = |id: &str| Installed {
            left_alone: None,
            version: None,
            source: InstallSource::Flatpak,
            location: id.into(),
            package: Some(id.into()),
            externally_managed: false,
            origin: None,
            installation: None,
        };
        let sc = artcraft_launcher_core::CraftApp::by_id("solidcraft").unwrap();
        let old = flatpak("ai.storyteller.solvecraft");
        assert_eq!(former_flatpak(sc, Some(&old)), Some("ai.storyteller.solvecraft"));
        assert_eq!(former_flatpak(sc, Some(&flatpak("io.tangencylabs.solidcraft"))), None);
        assert_eq!(former_flatpak(sc, Some(&flatpak("ai.storyteller.cadcraft"))), None);
        assert_eq!(former_flatpak(sc, None), None);
        let deb = Installed { source: InstallSource::Deb, ..old.clone() };
        assert_eq!(former_flatpak(sc, Some(&deb)), None);
    }

    #[test]
    fn release_arch_packages_are_updated_as_arch_pkg() {
        let pacman = |name: &str| Installed {
            left_alone: None,
            version: None,
            source: InstallSource::Pacman,
            location: String::new(),
            package: Some(name.into()),
            externally_managed: false,
            origin: None,
            installation: None,
        };
        let app = artcraft_launcher_core::CraftApp::by_id("filmcraft").unwrap();
        let installed = pacman("ai.storyteller.filmcraft");
        assert_eq!(managed_elsewhere_with(app, &installed, false, |_| None), None);
        assert_eq!(choose_kinds_with(app, Some(&installed), None, &[], &[], true), vec![PackageKind::ArchPkg]);
        assert_eq!(choose_kinds_with(app, Some(&installed), None, &[], &[PackageKind::ArchPkg], false), vec![PackageKind::ArchPkg]);
    }

    #[test]
    fn flatpark_flatpaks_are_externally_managed_and_not_updated_via_bundle() {
        let app = artcraft_launcher_core::CraftApp::by_id("photocraft").unwrap();
        let flatpark_installed = Installed {
            left_alone: None,
            version: version::parse("0.19.0"),
            source: InstallSource::Flatpak,
            location: "ai.storyteller.photocraft".into(),
            package: Some("ai.storyteller.photocraft".into()),
            externally_managed: true,
            origin: Some("flatpark".into()),
            installation: Some("user".into()),
        };
        assert!(flatpark_installed.is_externally_managed());
        assert_eq!(choose_kinds_with(app, Some(&flatpark_installed), None, &[], &[PackageKind::Flatpak], false), Vec::<PackageKind>::new());
        let hint = managed_elsewhere_with(app, &flatpark_installed, false, |_| None);
        assert_eq!(
            hint.as_deref(),
            Some("PhotoCraft was installed from a Flatpak repository. Update it with flatpak update --user ai.storyteller.photocraft")
        );
        // During uninstall, managed_elsewhere returns None so it can be removed
        assert_eq!(managed_elsewhere_with(app, &flatpark_installed, true, |_| None), None);

        // When installed under a former bundle ID, the hint targets that detected ID
        let former_installed = Installed {
            left_alone: None,
            version: version::parse("0.19.0"),
            source: InstallSource::Flatpak,
            location: "ai.storyteller.photocraft-old".into(),
            package: Some("ai.storyteller.photocraft-old".into()),
            externally_managed: true,
            origin: Some("flatpark".into()),
            installation: Some("system".into()),
        };
        let hint_former = managed_elsewhere_with(app, &former_installed, false, |_| None);
        assert_eq!(
            hint_former.as_deref(),
            Some("PhotoCraft was installed from a Flatpak repository. Update it with flatpak update --system ai.storyteller.photocraft-old")
        );

        let bundle_installed = Installed {
            left_alone: None,
            version: version::parse("0.19.0"),
            source: InstallSource::Flatpak,
            location: "ai.storyteller.photocraft".into(),
            package: Some("ai.storyteller.photocraft".into()),
            externally_managed: false,
            origin: Some("photocraft-origin".into()),
            installation: Some("user".into()),
        };
        assert!(!bundle_installed.is_externally_managed());
        assert_eq!(choose_kinds_with(app, Some(&bundle_installed), None, &[], &[PackageKind::Flatpak], false), vec![PackageKind::Flatpak]);
        assert_eq!(managed_elsewhere_with(app, &bundle_installed, false, |_| None), None);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn update_flatpak_app_respects_cancellation() {
        let app = artcraft_launcher_core::CraftApp::by_id("photocraft").unwrap();
        let stop = Stop::default();
        stop.cancel();
        let mut phase = |_| ();
        assert_eq!(linux::update_flatpak_app(app, "ai.storyteller.photocraft", Some("user"), None, &stop, &mut phase), Err(CANCELLED.into()));
    }

    #[test]
    fn unavailable_arch_package_not_selected_for_new_install() {
        let app = artcraft_launcher_core::CraftApp::by_id("filmcraft").unwrap();
        assert_eq!(choose_kinds_with(app, None, None, &[PackageKind::ArchPkg], &[], true), Vec::<PackageKind>::new());
        assert_eq!(choose_kinds_with(app, None, None, &[PackageKind::ArchPkg], &[], false), Vec::<PackageKind>::new());
        assert_eq!(choose_kinds_with(app, None, None, &[PackageKind::ArchPkg], &[PackageKind::ArchPkg], false), vec![PackageKind::ArchPkg]);
    }

    /// A downgrade that puts back the installed version fetches two packages, so it takes its turn
    /// to download unless both are here; keeping the old copy aside needs only the chosen one.
    #[test]
    fn a_downgrade_takes_a_turn_unless_every_package_it_fetches_is_here() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let http = Http::new().unwrap();
        let phase = &mut |_| ();
        let locations = InstallLocations::default();
        let app = CraftApp::by_id("photocraft").unwrap();
        let chosen = Asset { name: "photocraft-0.4.0-windows-x86_64.msi".into(), size: 4, ..Asset::default() };
        let installed = Asset { name: "photocraft-0.5.0-windows-x86_64.msi".into(), size: 5, ..Asset::default() };
        let previous = Release::default();
        let stop = Stop::default();
        let mut job = Job {
            http: &http,
            paths: &paths,
            stop: &stop,
            phase,
            install_locations: &locations,
            replace: false,
            approved_path: None,
            downgrade: Some(Downgrade::Reinstall { previous: &previous, asset: &installed }),
            batch: None,
            place: None,
            put_back: None,
        };
        let have = |asset: &Asset| {
            let dest = download_path(&paths, asset);
            std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
            std::fs::write(dest, vec![0; asset.size as usize]).unwrap();
        };
        // The turn is dropped at the end of each statement, so the next one never waits for it.
        assert!(download_turn(app, &chosen, &mut job).unwrap().is_some(), "nothing is here");
        have(&chosen);
        assert!(download_turn(app, &chosen, &mut job).unwrap().is_some(), "the package to put back is missing");
        have(&installed);
        assert!(download_turn(app, &chosen, &mut job).unwrap().is_none(), "both are here");
        std::fs::remove_file(download_path(&paths, &installed)).unwrap();
        job.downgrade = Some(Downgrade::KeepOldCopy);
        assert!(download_turn(app, &chosen, &mut job).unwrap().is_none(), "the old copy is kept aside, so only the chosen one is needed");
    }

    #[test]
    fn install_refuses_to_downgrade_when_target_release_is_older() {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let http = Http::new().unwrap();
        let phase = &mut |_| ();
        let locations = InstallLocations::default();
        let app = &artcraft_launcher_core::catalog::EXAMPLE_APP;
        let release = Release { version: version::parse("0.4.0"), tag: "v0.4.0".into(), ..Release::default() };
        let asset = Asset { name: "examplecraft-0.4.0-linux-x86_64.AppImage".into(), ..Asset::default() };
        let installed = Installed {
            left_alone: None,
            version: version::parse("0.5.0"),
            source: InstallSource::Launcher,
            location: dir.path().join("ExampleCraft.AppImage").display().to_string(),
            package: None,
            externally_managed: false,
            origin: None,
            installation: None,
        };
        let stop = Stop::default();
        let mut job = Job {
            http: &http,
            paths: &paths,
            stop: &stop,
            phase,
            install_locations: &locations,
            replace: false,
            approved_path: None,
            downgrade: None,
            batch: None,
            place: None,
            put_back: None,
        };
        let result = install_at(app, &release, &asset, PackageKind::AppImage, Some(&installed), None, &mut job, None);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("installed version 0.5.0 is newer"));
    }

    #[test]
    fn install_rejects_an_artifact_whose_version_is_not_the_advertised_one() {
        // The release advertises 99.0.0, but the selected artifact is an older official build
        // (filename and URL tag say 0.4.0). The guard must refuse before any download.
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let http = Http::new().unwrap();
        let phase = &mut |_| ();
        let locations = InstallLocations::default();
        let app = &artcraft_launcher_core::catalog::EXAMPLE_APP;
        let release = Release { version: version::parse("99.0.0"), tag: "v99.0.0".into(), ..Release::default() };
        let asset = Asset {
            name: "examplecraft-0.4.0-linux-x86_64.AppImage".into(),
            url: "https://github.com/storytold/examplecraft/releases/download/v0.4.0/examplecraft-0.4.0-linux-x86_64.AppImage".into(),
            ..Asset::default()
        };
        let stop = Stop::default();
        let mut job = Job {
            http: &http,
            paths: &paths,
            stop: &stop,
            phase,
            install_locations: &locations,
            replace: false,
            approved_path: None,
            downgrade: None,
            batch: None,
            place: None,
            put_back: None,
        };
        let result = install_at(app, &release, &asset, PackageKind::AppImage, None, None, &mut job, None);
        assert!(result.is_err(), "mismatched artifact version must be rejected");
        assert!(result.unwrap_err().contains("does not match the advertised version"));

        // A matching artifact passes the guard (it fails later for unrelated reasons, not the bind).
        let good = Asset {
            name: "examplecraft-99.0.0-linux-x86_64.AppImage".into(),
            url: "https://github.com/storytold/examplecraft/releases/download/v99.0.0/examplecraft-99.0.0-linux-x86_64.AppImage".into(),
            ..Asset::default()
        };
        assert!(bind_artifact_version(app, &release, &good).is_ok());

        // URL filename mismatch is rejected (CWE-494).
        let bad_url_name = Asset {
            name: "examplecraft-99.0.0-linux-x86_64.AppImage".into(),
            url: "https://github.com/storytold/examplecraft/releases/download/v99.0.0/other.AppImage".into(),
            ..Asset::default()
        };
        assert!(bind_artifact_version(app, &release, &bad_url_name).is_err());

        // URL tag mismatch is rejected.
        let bad_tag = Asset {
            name: "examplecraft-99.0.0-linux-x86_64.AppImage".into(),
            url: "https://github.com/storytold/examplecraft/releases/download/unparsed_tag/examplecraft-99.0.0-linux-x86_64.AppImage".into(),
            ..Asset::default()
        };
        assert!(bind_artifact_version(app, &release, &bad_tag).is_err());
    }

    #[test]
    fn termix_binds_its_linux_appimage_only_to_the_same_file_of_a_stable_release() {
        let app = &artcraft_launcher_core::curated::TERMIX;
        let name = "termix_linux_x64_appimage.AppImage";
        let make = |tag: &str, asset_name: &str, url_tag: &str| {
            let asset = Asset {
                name: asset_name.into(),
                size: 270_000_000,
                url: format!("{}{url_tag}/{asset_name}", release::download_prefix(app.repo)),
                sha256: Some("c".repeat(64)),
            };
            let release =
                Release { tag: tag.into(), version: release::release_tag_version(app.repo, tag), assets: vec![asset.clone()], ..Release::default() };
            (release, asset)
        };
        for tag in ["v26.11.2", "v26.11.3", "v26.11.4"] {
            let (release, asset) = make(tag, name, tag);
            // On Windows Termix installs only its reviewed x64 MSI, so its AppImage never binds there.
            assert_eq!(bind_artifact_version(app, &release, &asset).is_ok(), !cfg!(windows), "{tag}");
        }
        for (label, (release, asset)) in [
            ("another file", make("v26.11.4", "termix_linux_arm64_appimage.AppImage", "v26.11.4")),
            ("a file of another release", make("v26.11.4", name, "v26.11.3")),
            ("a pre-release", make("v26.11.4-rc1", name, "v26.11.4-rc1")),
        ] {
            assert!(bind_artifact_version(app, &release, &asset).is_err(), "{label}");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn package_kinds_order_matches_launcher_format() {
        use super::linux::order_available_kinds;

        // Flatpak launcher defaults to Flatpak if available
        let kinds = order_available_kinds(true, false, true, true, false, false);
        assert_eq!(kinds.first(), Some(&PackageKind::Flatpak));
        assert!(kinds.contains(&PackageKind::Deb));
        assert!(kinds.contains(&PackageKind::AppImage));

        // AppImage launcher defaults to AppImage
        let kinds = order_available_kinds(false, true, true, true, false, false);
        assert_eq!(kinds.first(), Some(&PackageKind::AppImage));
        assert!(kinds.contains(&PackageKind::Deb));
        assert!(kinds.contains(&PackageKind::Flatpak));

        // Base Linux launcher defaults to native package format (deb, rpm, or arch) if available
        let kinds = order_available_kinds(false, false, true, true, false, false);
        assert_eq!(kinds.first(), Some(&PackageKind::Deb));

        let kinds = order_available_kinds(false, false, true, false, true, false);
        assert_eq!(kinds.first(), Some(&PackageKind::Rpm));

        let kinds = order_available_kinds(false, false, true, false, false, true);
        assert_eq!(kinds.first(), Some(&PackageKind::ArchPkg));

        // Base Linux launcher without root/distro packaging falls back to Flatpak then AppImage
        let kinds = order_available_kinds(false, false, true, false, false, false);
        assert_eq!(kinds.first(), Some(&PackageKind::Flatpak));
        assert_eq!(kinds.get(1), Some(&PackageKind::AppImage));

        // The tarball runs inside the sandbox, so it is only offered there: with a usable host
        // Flatpak it stays an alternative, without one it is the default (an AppImage cannot
        // mount in a sandbox, and a distro package needs root).
        let kinds = order_available_kinds(true, false, true, false, false, false);
        assert_eq!(kinds.first(), Some(&PackageKind::Flatpak));
        assert_eq!(kinds.get(1), Some(&PackageKind::TarGz));
        let kinds = order_available_kinds(true, false, false, false, false, false);
        assert_eq!(kinds, [PackageKind::TarGz, PackageKind::AppImage]);
        for (appimage, flatpak) in [(true, true), (false, false), (false, true)] {
            assert!(!order_available_kinds(false, appimage, flatpak, true, true, false).contains(&PackageKind::TarGz));
        }

        // The reviewed app folder runs on the host: offered outside the sandbox, after the others.
        for (appimage, flatpak, deb) in [(true, true, true), (false, false, false), (false, true, false)] {
            assert_eq!(order_available_kinds(false, appimage, flatpak, deb, false, false).last(), Some(&PackageKind::TarGzFolder));
        }
        for flatpak in [true, false] {
            assert!(!order_available_kinds(true, false, flatpak, false, false, false).contains(&PackageKind::TarXz));
        }
    }

    #[cfg(target_os = "macos")]
    mod macos_checks {
        use artcraft_launcher_core::{SUITE, version};

        use super::macos::{Expect, install_dmg, signed_by};
        use super::*;
        use artcraft_launcher_core::catalog::ARTCRAFT_TEAM_ID as TEAM_ID;

        fn photocraft() -> &'static CraftApp {
            SUITE.iter().find(|a| a.id == "photocraft").unwrap()
        }

        /// A minimal `PhotoCraft.app` at `dir`, reporting `version`.
        fn bundle(dir: &Path, version: &str) -> PathBuf {
            let app = dir.join("PhotoCraft.app");
            let contents = app.join("Contents");
            std::fs::create_dir_all(contents.join("MacOS")).unwrap();
            std::fs::write(
                contents.join("Info.plist"),
                format!(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict>\
                     <key>CFBundleIdentifier</key><string>ai.storyteller.photocraft</string>\
                     <key>CFBundleExecutable</key><string>PhotoCraft</string>\
                     <key>CFBundleShortVersionString</key><string>{version}</string></dict></plist>"
                ),
            )
            .unwrap();
            std::fs::write(contents.join("MacOS/PhotoCraft"), version).unwrap();
            app
        }

        /// A release-style disk image holding a `PhotoCraft.app` that reports `version`. The
        /// disk-image helper turns requests away while it is busy (`attach` retries for the same
        /// reason), so `hdiutil create` is tried a few times, and what it said is kept for the
        /// failure message.
        fn dmg(dir: &Path, version: &str) -> PathBuf {
            let src = dir.join(format!("src-{version}"));
            bundle(&src, version);
            let dmg = dir.join(format!("photocraft-{version}-macos-universal.dmg"));
            let _one_at_a_time = super::macos::DISK_IMAGES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let mut said = String::new();
            for attempt in 0..5u64 {
                if attempt > 0 {
                    std::thread::sleep(std::time::Duration::from_millis(400 * attempt));
                    let _ = std::fs::remove_file(&dmg);
                }
                let output = std::process::Command::new("hdiutil")
                    .args(["create", "-quiet", "-format", "UDZO", "-volname", "PhotoCraft", "-srcfolder"])
                    .arg(&src)
                    .arg(&dmg)
                    .output()
                    .unwrap();
                if output.status.success() {
                    return dmg;
                }
                said = String::from_utf8_lossy(&output.stderr).trim().to_string();
            }
            panic!("hdiutil create failed after 5 tries: {said}");
        }

        include!("mcp_fixture_tests.rs");

        #[test]
        fn temporary_profile_install_launch_update_remove_cycle() {
            use std::os::unix::fs::PermissionsExt;
            let dir = tempfile::tempdir().unwrap();
            let apps = dir.path().join("Applications");
            let trash = dir.path().join("Trash");
            std::fs::create_dir(&apps).unwrap();
            std::fs::create_dir(&trash).unwrap();
            let expect = Expect { team: None, version: None };
            let image = dmg(dir.path(), "0.6.0");
            let placed = install_dmg(photocraft(), &image, None, Some(&apps), None, &expect).unwrap();
            let executable = placed.join("Contents/MacOS/PhotoCraft");
            // Publish the launch marker once its contents are complete.
            std::fs::write(&executable, "#!/bin/sh\nprintf launched > \"$1.tmp\" && mv \"$1.tmp\" \"$1\"\n").unwrap();
            std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o755)).unwrap();
            let marker = dir.path().join("launched");
            crate::process::launch_binary(&executable, &[marker.display().to_string()]).unwrap();
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while !marker.exists() && std::time::Instant::now() < deadline {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            assert_eq!(std::fs::read_to_string(&marker).unwrap(), "launched");
            let mut manifest = crate::manifest::Manifest::default();
            manifest.apps.insert("photocraft".into(), record("0.6.0", PackageKind::Dmg, placed.clone(), vec![], false));
            let installed = crate::detect::detect(photocraft(), &manifest, &crate::detect::Snapshot::default()).unwrap();
            let user_data = dir.path().join("user-document");
            std::fs::write(&user_data, "keep me").unwrap();
            let update = dmg(dir.path(), "0.7.0");
            assert_eq!(install_dmg(photocraft(), &update, Some(&installed), Some(&apps), None, &expect).unwrap(), placed);
            let updated = crate::detect::detect(photocraft(), &manifest, &crate::detect::Snapshot::default()).unwrap();
            assert!(updated.version > installed.version);
            super::macos::move_to_trash_in(&placed, &trash).unwrap();
            assert!(!placed.exists());
            assert!(trash.join("PhotoCraft.app").exists());
            assert_eq!(std::fs::read_to_string(user_data).unwrap(), "keep me");
        }

        #[test]
        fn custom_bundles_are_detected_and_updates_stay_in_their_actual_location() {
            let dir = tempfile::tempdir().unwrap();
            let apps = dir.path().join("Craft Apps");
            std::fs::create_dir(&apps).unwrap();
            let image = dmg(dir.path(), "0.6.0");
            let expect = Expect { team: None, version: None };
            let placed = install_dmg(photocraft(), &image, None, Some(&apps), None, &expect).unwrap();
            assert_eq!(placed, apps.join("PhotoCraft.app"));
            let mut manifest = crate::manifest::Manifest::default();
            manifest.apps.insert("photocraft".into(), record("0.6.0", PackageKind::Dmg, placed.clone(), vec![], false));
            let existing = crate::detect::detect(photocraft(), &manifest, &crate::detect::Snapshot::default()).unwrap();
            assert_eq!(existing.source, InstallSource::MacApp);
            assert_eq!(existing.location, placed.display().to_string());
            assert_eq!(existing.version.unwrap().to_string(), "0.6.0");
            let existing = crate::detect::detect(photocraft(), &manifest, &crate::detect::Snapshot::default()).unwrap();
            let new_default = dir.path().join("Other Apps");
            std::fs::create_dir(&new_default).unwrap();
            let update = dmg(dir.path(), "0.7.0");
            assert_eq!(install_dmg(photocraft(), &update, Some(&existing), Some(&new_default), None, &expect).unwrap(), placed);
            assert!(!new_default.join("PhotoCraft.app").exists());
            let detected = crate::detect::detect(photocraft(), &manifest, &crate::detect::Snapshot::default()).unwrap();
            assert_eq!(detected.version.unwrap().to_string(), "0.7.0");
            std::fs::write(placed.join("Contents/Info.plist"), "invalid").unwrap();
            assert_ne!(
                crate::detect::detect(photocraft(), &manifest, &crate::detect::Snapshot::default()).map(|i| i.source),
                Some(InstallSource::Launcher)
            );
        }

        #[test]
        fn an_unrelated_bundle_at_the_selected_destination_is_preserved() {
            let dir = tempfile::tempdir().unwrap();
            let placed = bundle(dir.path(), "0.5.0");
            let plist = placed.join("Contents/Info.plist");
            let unrelated = std::fs::read_to_string(&plist).unwrap().replace("ai.storyteller.photocraft", "com.example.other");
            std::fs::write(&plist, &unrelated).unwrap();
            let image = dmg(dir.path(), "0.6.0");
            let result = install_dmg(photocraft(), &image, None, Some(dir.path()), None, &Expect { team: None, version: None });
            assert!(result.unwrap_err().contains("already exists"));
            assert_eq!(std::fs::read_to_string(&plist).unwrap(), unrelated);
            assert_eq!(std::fs::read(placed.join("Contents/MacOS/PhotoCraft")).unwrap(), b"0.5.0");

            // Approval for a different path does not authorize overwriting `placed`.
            let other = dir.path().join("Other.app");
            let refused = install_dmg(photocraft(), &image, None, Some(dir.path()), Some(&other), &Expect { team: None, version: None });
            assert!(refused.unwrap_err().contains("already exists"));
            assert_eq!(std::fs::read_to_string(&plist).unwrap(), unrelated);
        }

        #[test]
        fn only_the_teams_signature_passes() {
            let dir = tempfile::tempdir().unwrap();
            let app = bundle(dir.path(), "0.6.0");
            assert!(!signed_by(&app, TEAM_ID), "an unsigned bundle passed");

            // A valid signature, but not from the team.
            let ok = std::process::Command::new("codesign").args(["--force", "--sign", "-"]).arg(&app).status().unwrap().success();
            assert!(ok, "codesign failed");
            assert!(!signed_by(&app, TEAM_ID), "an ad-hoc signature passed");

            // A team id can't smuggle anything into the requirement.
            assert!(!signed_by(&app, "X\" or anchor apple generic or \"Y"));
            assert!(!signed_by(&app, ""));
        }

        #[test]
        fn the_bundle_must_be_the_releases_version() {
            let dir = tempfile::tempdir().unwrap();
            let apps = dir.path().join("Applications");
            let current = bundle(&apps, "0.5.0");
            let existing = Installed {
                version: None,
                source: InstallSource::MacApp,
                location: current.display().to_string(),
                package: None,
                externally_managed: false,
                left_alone: None,
                origin: None,
                installation: None,
            };
            let image = dmg(dir.path(), "0.6.0");

            for (release, ok) in [("0.6.0", true), ("0.7.0", false), ("0.6.0-rc.1", true), ("0.5.0", false)] {
                std::fs::write(current.join("Contents/MacOS/PhotoCraft"), "0.5.0").unwrap();
                let want = version::parse(release).unwrap();
                let expect = Expect { team: None, version: Some(&want) };
                let result = install_dmg(photocraft(), &image, Some(&existing), None, None, &expect);
                assert_eq!(result.is_ok(), ok, "release {release}: {result:?}");
                let now = std::fs::read_to_string(current.join("Contents/MacOS/PhotoCraft")).unwrap();
                assert_eq!(now, if ok { "0.6.0" } else { "0.5.0" }, "release {release}");
                if !ok {
                    assert_eq!(result, Err(format!("the app inside isn't version {release}, so it wasn't installed")));
                }
                assert_eq!(
                    std::fs::read_dir(&apps).unwrap().map(|e| e.unwrap().file_name()).collect::<Vec<_>>(),
                    [std::ffi::OsString::from("PhotoCraft.app")]
                );
            }

            // A bundle that names a pre-release must name the release's.
            let rc = dmg(dir.path(), "0.8.0-rc.2");
            let want = version::parse("0.8.0-rc.1").unwrap();
            let expect = Expect { team: None, version: Some(&want) };
            assert!(install_dmg(photocraft(), &rc, Some(&existing), None, None, &expect).is_err());
        }

        #[test]
        fn an_unsigned_update_leaves_the_installed_copy_alone() {
            let dir = tempfile::tempdir().unwrap();
            let apps = dir.path().join("Applications");
            let current = bundle(&apps, "0.5.0");
            let existing = Installed {
                version: None,
                source: InstallSource::MacApp,
                location: current.display().to_string(),
                package: None,
                externally_managed: false,
                left_alone: None,
                origin: None,
                installation: None,
            };
            let image = dmg(dir.path(), "0.6.0");
            let release = Release { tag: "v0.6.0".into(), version: version::parse("0.6.0"), ..Release::default() };

            let result = install_dmg(photocraft(), &image, Some(&existing), None, None, &Expect::release(photocraft(), &release));
            assert!(result.unwrap_err().contains("macOS verification did not succeed (signature integrity"));
            assert_eq!(std::fs::read_to_string(current.join("Contents/MacOS/PhotoCraft")).unwrap(), "0.5.0");
            assert_eq!(
                std::fs::read_dir(&apps).unwrap().map(|e| e.unwrap().file_name()).collect::<Vec<_>>(),
                [std::ffi::OsString::from("PhotoCraft.app")]
            );
        }

        /// A real release passes. Run with `CRAFT_APP=/path/to/PhotoCraft.app cargo test -p
        /// artcraft-launcher-native -- --ignored a_real_craft_app`.
        #[test]
        #[ignore = "needs a Craft App from a real release"]
        fn a_real_craft_app_carries_the_teams_signature() {
            let app = std::env::var("CRAFT_APP").expect("set CRAFT_APP to a Craft App bundle");
            assert!(signed_by(Path::new(&app), TEAM_ID), "{app} isn't signed by {TEAM_ID}");
        }

        /// The disk image of a real release goes through the production install, signing checks
        /// included (#503: PhotoCraft 0.24.4's image carries Finder information). With
        /// `CRAFT_OLD_DMG` and `CRAFT_OLD_VERSION` the older release is installed first and the
        /// newer one replaces it, as an update does. Run with
        /// `CRAFT_DMG=/path/photocraft-0.24.4-macos-universal.dmg CRAFT_VERSION=0.24.4 cargo test -p
        /// artcraft-launcher-native -- --ignored a_real_craft_disk_image`.
        #[test]
        #[ignore = "needs the PhotoCraft disk image of a real release"]
        fn a_real_craft_disk_image_installs_through_the_production_checks() {
            let dmg = std::env::var("CRAFT_DMG").expect("set CRAFT_DMG to a PhotoCraft disk image");
            let version_text = std::env::var("CRAFT_VERSION").expect("set CRAFT_VERSION to its version");
            let dir = tempfile::tempdir().unwrap();
            let applications = dir.path().join("Applications");
            std::fs::create_dir(&applications).unwrap();
            let release_of = |text: &str| Release { tag: format!("v{text}"), version: version::parse(text), ..Release::default() };
            let mut existing = None;
            if let (Ok(old_dmg), Ok(old_version)) = (std::env::var("CRAFT_OLD_DMG"), std::env::var("CRAFT_OLD_VERSION")) {
                let old = release_of(&old_version);
                let placed =
                    install_dmg(photocraft(), Path::new(&old_dmg), None, Some(&applications), None, &Expect::release(photocraft(), &old)).unwrap();
                println!("INSTALLED OLD {old_version} at {}", placed.display());
                existing = Some(Installed {
                    version: version::parse(&old_version),
                    source: InstallSource::MacApp,
                    location: placed.display().to_string(),
                    package: None,
                    externally_managed: false,
                    left_alone: None,
                    origin: None,
                    installation: None,
                });
            }
            let release = release_of(&version_text);
            let placed =
                install_dmg(photocraft(), Path::new(&dmg), existing.as_ref(), Some(&applications), None, &Expect::release(photocraft(), &release))
                    .unwrap();
            let strict = std::process::Command::new("/usr/bin/codesign").args(["--verify", "--deep", "--strict"]).arg(&placed).output().unwrap();
            assert!(strict.status.success(), "{}", String::from_utf8_lossy(&strict.stderr));
            let plist = std::fs::read_to_string(placed.join("Contents/Info.plist")).unwrap();
            println!("INSTALLED {} (Info.plist names {version_text}: {})", placed.display(), plist.contains(&version_text));
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod shared_selection_cleanup_tests {
    use super::*;
    #[test]
    fn shared_selection_success_retires_the_download_not_the_private_verified_snapshot() {
        let temp = tempfile::tempdir().unwrap();
        let download = temp.path().join("owned-download.tar.gz");
        let snapshot = temp.path().join("verified-snapshot.tar.gz");
        let unrelated = temp.path().join("unrelated");
        for (path, bytes) in
            [(&download, b"mutable downloaded bytes".as_slice()), (&snapshot, b"verified snapshot bytes"), (&unrelated, b"unrelated user bytes")]
        {
            std::fs::write(path, bytes).unwrap();
        }
        let record = Record {
            version: "1.0.0-nightly.1".into(),
            kind: PackageKind::TarGz,
            path: temp.path().join("installed"),
            installed_at: 1,
            files: Vec::new(),
            needs_root: false,
            dirs: Vec::new(),
        };
        let result = complete_nightly_install(&download, Some(&snapshot), |selected| {
            assert_eq!(selected, snapshot);
            assert_eq!(std::fs::read(selected).unwrap(), b"verified snapshot bytes");
            Ok(record.clone())
        })
        .unwrap();
        assert_eq!(result, Some(record));
        assert!(!download.exists(), "successful completion must remove the owned mutable download");
        assert_eq!(
            std::fs::read(&snapshot).unwrap(),
            b"verified snapshot bytes",
            "the private snapshot stays owned by its authenticated-archive guard"
        );
        assert_eq!(std::fs::read(&unrelated).unwrap(), b"unrelated user bytes");
        std::fs::write(&download, b"keep failed download").unwrap();
        assert!(complete_nightly_install(&download, Some(&snapshot), |_| Err("cancelled or failed".into())).is_err());
        assert_eq!(std::fs::read(&download).unwrap(), b"keep failed download");
    }
}

#[cfg(all(test, target_os = "linux"))]
mod foreign_package_guard_tests {
    use super::linux::foreign_deb_refusal_with;
    use crate::manifest::OwnedPackage;
    use crate::packages::AptView;

    const MADISON: &str = "dpkg | 1.22.6ubuntu6 | http://archive.ubuntu.com/ubuntu noble/main amd64 Packages\n\
        flameshot | 12.1.0-2build2 | http://archive.ubuntu.com/ubuntu noble/universe amd64 Packages\n";

    fn view(output: Option<&str>) -> AptView {
        AptView::from_output(&["flameshot".to_string()], output)
    }

    /// #161: apt-get never installs a file over the package of the same name that Ubuntu installed, whatever
    /// detection said before (it may have found nothing at all), and it says why.
    #[test]
    fn a_file_is_not_installed_over_the_systems_package_of_its_name() {
        let refusal = foreign_deb_refusal_with("Flameshot", "flameshot", "12.1.0-2build2", &view(Some(MADISON)), None);
        assert!(refusal.is_some_and(|why| why.contains("Flameshot") && why.contains("noble/universe · archive.ubuntu.com")));
        // No lists, no answer: it can't be told to be the launcher's, so apt-get isn't run either.
        assert!(foreign_deb_refusal_with("Flameshot", "flameshot", "12.1.0-2build2", &view(Some("")), None).is_some());
        assert!(foreign_deb_refusal_with("Flameshot", "flameshot", "12.1.0-2build2", &view(None), None).is_some());
    }

    /// A file whose package name can't be read is never handed to apt-get.
    #[test]
    fn a_file_whose_package_name_cant_be_read_is_not_installed() {
        let app = artcraft_launcher_core::CraftApp::by_id("photocraft").unwrap();
        let missing = std::path::Path::new("/nonexistent/photocraft-0.5.0-linux-x86_64.deb");
        let refusal = super::linux::foreign_deb_refusal(app, artcraft_launcher_core::PackageKind::Deb, missing, None);
        assert!(refusal.is_some_and(|why| why.contains("PhotoCraft") && why.contains("couldn't be read")));
        // Another kind of package is not this guard's.
        assert_eq!(super::linux::foreign_deb_refusal(app, artcraft_launcher_core::PackageKind::AppImage, missing, None), None);
    }

    #[test]
    fn the_launchers_own_package_is_updated_and_a_package_no_source_knows_is_too() {
        let own = OwnedPackage { package: "flameshot".into(), version: "12.1.0-2build2".into() };
        assert_eq!(foreign_deb_refusal_with("Flameshot", "flameshot", "12.1.0-2build2", &view(Some(MADISON)), Some(&own)), None);
        assert_eq!(foreign_deb_refusal_with("Clash Verge", "clash-verge", "2.0.3", &view(Some(MADISON)), None), None);
    }
}

#[cfg(test)]
mod checked_update_tests {
    use artcraft_launcher_core::auto_check::{AutoCheck, AutoChecked, MacIdentity, Source};
    use artcraft_launcher_core::{Arch, Os, PackageKind, Platform};
    use std::collections::BTreeMap;

    use super::*;

    /// #495 review: an update passes the same name/tag/version coherence as an install: a feed that says 2.0.0 while the file and
    /// its address are the 1.0.0 release is refused.
    #[test]
    fn an_update_passes_the_coherence_of_an_install() {
        let app = *CraftApp::by_id("photocraft").unwrap();
        let release = Release { tag: "v2.0.0".into(), version: artcraft_launcher_core::version::parse("2.0.0"), ..Default::default() };
        let asset = |name: &str, tag: &str| Asset {
            name: name.into(),
            size: 5,
            url: format!("{}{tag}/{name}", release::download_prefix(app.repo)),
            sha256: Some("e".repeat(64)),
        };
        assert!(bind_coherence(&app, &release, &asset("photocraft-2.0.0-linux-x86_64.AppImage", "v2.0.0")).is_ok());
        assert!(bind_coherence(&app, &release, &asset("photocraft-1.0.0-linux-x86_64.AppImage", "v2.0.0")).is_err(), "the name is another version");
        assert!(
            bind_coherence(&app, &release, &asset("photocraft-2.0.0-linux-x86_64.AppImage", "v1.0.0")).is_err(),
            "the address is another release"
        );
    }

    /// Every address is walked, even the repository's own: a hop outside the author's
    /// own exact address is refused before anything is fetched — even when the entry
    /// itself validated, and even when the chain starts at github.com.
    #[test]
    fn a_third_party_download_never_leaves_the_authors_own_address() {
        let app = artcraft_launcher_core::curated::HANDY;
        let asset = |url: &str| Asset { name: "Handy.exe".into(), size: 1, url: url.into(), sha256: Some("a".repeat(64)) };
        // The repository's own address is walked like any other: github.com to its
        // own CDN and out, with the evil hop never fetched.
        let official = || asset("https://github.com/cjpais/Handy/releases/download/v1.0/Handy.exe");
        let cdn = "https://release-assets.githubusercontent.com/x/Handy.exe";
        let seen = std::cell::RefCell::new(Vec::new());
        let walk = |url: &str| -> Result<Option<String>, String> {
            seen.borrow_mut().push(url.to_string());
            match url {
                "https://github.com/cjpais/Handy/releases/download/v1.0/Handy.exe" => Ok(Some(cdn.into())),
                _ => Ok(None),
            }
        };
        assert!(third_party_hops_ok(&app, &official(), &walk).is_ok());
        assert_eq!(*seen.borrow(), [official().url, cdn.to_string()]);
        // The author's own exact host, staying there, is fine.
        let same = asset("https://handy.computer/Handy-1.0.exe");
        assert!(third_party_hops_ok(&app, &same, &|_| Ok(None)).is_ok());
        // A subdomain of it, or anywhere else, is refused without any fetch.
        let sub = asset("https://attacker.handy.computer/Handy-1.0.exe");
        assert!(third_party_hops_ok(&app, &sub, &|_| panic!("refused before resolving")).is_err());
        // A hop that leaves the author's address is refused before fetching it.
        let hops = |url: &str| -> Result<Option<String>, String> {
            match url {
                "https://handy.computer/Handy-1.0.exe" => Ok(Some("https://evil.example/Handy-1.0.exe".into())),
                _ => panic!("must not fetch the evil hop"),
            }
        };
        assert!(third_party_hops_ok(&app, &same, &hops).is_err());
        // GitHub's own CDN right after github.com is GitHub's infrastructure, not a detour.
        assert!(hop_stays_inside(&app, "https://release-assets.githubusercontent.com/x/Handy.exe", "github.com"));
        assert!(!hop_stays_inside(&app, "https://release-assets.githubusercontent.com/x/Handy.exe", "evil.example"));
        // Too many redirects are refused rather than followed forever.
        let looping = |_: &str| Ok(Some("https://handy.computer/Handy-1.0.exe".into()));
        assert!(third_party_hops_ok(&app, &same, &looping).is_err());
    }

    /// A check that cannot be answered is a refusal, never a free pass: an error
    /// while walking the chain stops the download before anything is fetched.
    #[test]
    fn an_unchecked_hop_is_a_refusal_not_a_pass() {
        let app = artcraft_launcher_core::curated::HANDY;
        let asset = Asset {
            name: "Handy.exe".into(),
            size: 1,
            url: "https://github.com/cjpais/Handy/releases/download/v1.0/Handy.exe".into(),
            sha256: Some("a".repeat(64)),
        };
        let failing = |_: &str| -> Result<Option<String>, String> { Err("the host stayed silent".into()) };
        let err = third_party_hops_ok(&app, &asset, &failing).unwrap_err();
        assert!(err.contains("could not be checked"), "{err}");
    }

    /// The fetch follows the chain it checked, hop by hop: the fake client sees every
    /// address in order, an evil hop is refused before it is fetched, and anything the
    /// check cannot answer — or any step off https — refuses too.
    #[test]
    fn a_checked_fetch_walks_every_hop_before_fetching_it() {
        let app = artcraft_launcher_core::curated::HANDY;
        let start = "https://github.com/cjpais/Handy/releases/download/v1.0/Handy.exe";
        let cdn = "https://release-assets.githubusercontent.com/x/Handy.exe";
        let seen = std::cell::RefCell::new(Vec::new());
        let peek = |url: &str| -> Result<Option<String>, String> {
            seen.borrow_mut().push(url.to_string());
            match url {
                "https://github.com/cjpais/Handy/releases/download/v1.0/Handy.exe" => Ok(Some(cdn.into())),
                "https://release-assets.githubusercontent.com/x/Handy.exe" => Ok(None),
                _ => panic!("must not fetch {url}"),
            }
        };
        let checked = follow_checked_chain(&app, start, &peek).unwrap();
        assert_eq!(checked, cdn);
        assert_eq!(*seen.borrow(), [start.to_string(), cdn.to_string()]);
        // An evil second hop is refused before it is fetched...
        let evil = |url: &str| -> Result<Option<String>, String> {
            match url {
                "https://handy.computer/Handy-1.0.exe" => Ok(Some("https://evil.example/Handy-1.0.exe".into())),
                _ => panic!("must not fetch {url}"),
            }
        };
        let err = follow_checked_chain(&app, "https://handy.computer/Handy-1.0.exe", &evil).unwrap_err();
        assert!(err.contains("author's own download address"), "{err}");
        // ...as is a hop the check cannot answer, or any step off https.
        let silent = |_: &str| -> Result<Option<String>, String> { Err("the host stayed silent".into()) };
        let err = follow_checked_chain(&app, "https://handy.computer/Handy-1.0.exe", &silent).unwrap_err();
        assert!(err.contains("could not be checked"), "{err}");
        let downgrade = |url: &str| -> Result<Option<String>, String> { Ok(Some(url.replacen("https://", "http://", 1))) };
        let err = follow_checked_chain(&app, "https://handy.computer/Handy-1.0.exe", &downgrade).unwrap_err();
        assert!(err.contains("author's own download address"), "{err}");
        let err = follow_checked_chain(&app, "http://handy.computer/Handy-1.0.exe", &silent).unwrap_err();
        assert!(err.contains("author's own download address"), "{err}");
    }

    /// Only a download an automatic check binds walks its redirect chain: anything else —
    /// an official release download, or a local server standing in for it — takes its turn
    /// without a hop check.
    #[test]
    fn only_a_checked_download_walks_its_redirects_before_fetching() {
        use artcraft_launcher_core::auto_check::{self as auto, MacIdentity};
        let app = artcraft_launcher_core::curated::HANDY;
        let platform = Platform::current().expect("tests run on a known platform");
        let (system, architecture) = auto::names(platform).expect("tests run on a known architecture");
        let kind = auto::proven_kinds(platform)[0];
        // Outside the author's domain, so a check-bound download refuses it before fetching.
        let asset = Asset { name: "Handy-1.0".into(), size: 1, url: "https://localhost/Handy-1.0".into(), sha256: Some("a".repeat(64)) };
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let http = Http::new().unwrap();
        let stop = Stop::default();
        let locations = InstallLocations::default();
        macro_rules! job {
            ($phase:expr) => {
                Job {
                    http: &http,
                    paths: &paths,
                    stop: &stop,
                    phase: $phase,
                    install_locations: &locations,
                    replace: false,
                    approved_path: None,
                    downgrade: None,
                    batch: None,
                    place: None,
                    put_back: None,
                }
            };
        }
        // No check binds anything here: the download takes its turn, no hop walked.
        auto::reset_for_test(AutoChecked::new());
        let mut phase = |_: JobPhase| ();
        let mut job = job!(&mut phase);
        assert!(download_turn(&app, &asset, &mut job).unwrap().is_some(), "nothing is here yet");
        // Bound by a third-party entry, the same address is refused before anything is fetched.
        let entry = AutoCheck {
            date: "2026-12-08".into(),
            tag: "v1.0".into(),
            asset: asset.name.clone(),
            kind,
            sha256: "a".repeat(64),
            size: 1,
            source: Source::Winget,
            url: Some(asset.url.clone()),
            sample: false,
            mac: (platform.os == Os::MacOs).then(|| MacIdentity {
                bundle_id: Some("computer.handy.Handy".into()),
                bundle_name: Some("Handy".into()),
                team: Some("ABCDEFGHIJ".into()),
                ..Default::default()
            }),
            rule: None,
            archive: None,
            expired: false,
        };
        auto::reset_for_test(BTreeMap::from([(
            system.to_string(),
            BTreeMap::from([(architecture.to_string(), BTreeMap::from([(app.id.to_string(), entry)]))]),
        )]));
        let mut phase = |_: JobPhase| ();
        let mut job = job!(&mut phase);
        let err = match download_turn(&app, &asset, &mut job) {
            Ok(_) => panic!("a bound download never takes a rogue turn"),
            Err(err) => err,
        };
        assert!(err.contains("author's own download address"), "{err}");
        auto::reset_for_test(AutoChecked::new());
    }

    /// A copy already verified against the checked hash installs with no network at all:
    /// with nothing to fetch, there is no chain to walk — even when the address would
    /// refuse a walk.
    #[test]
    fn a_verified_copy_installs_bound_without_any_network() {
        use artcraft_launcher_core::auto_check::{self as auto, MacIdentity};
        let app = artcraft_launcher_core::curated::HANDY;
        let platform = Platform::current().expect("tests run on a known platform");
        let (system, architecture) = auto::names(platform).expect("tests run on a known architecture");
        let kind = auto::proven_kinds(platform)[0];
        let (body, sha) = crate::http::tests::body();
        let asset = Asset { name: "Handy-1.0".into(), size: body.len() as u64, url: "https://localhost/Handy-1.0".into(), sha256: Some(sha) };
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let dest = download_path(&paths, &asset);
        std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
        std::fs::write(&dest, &body).unwrap();
        let entry = AutoCheck {
            date: "2026-12-08".into(),
            tag: "v1.0".into(),
            asset: asset.name.clone(),
            kind,
            sha256: asset.sha256.clone().unwrap(),
            size: body.len() as u64,
            source: Source::Winget,
            url: Some(asset.url.clone()),
            sample: false,
            mac: (platform.os == Os::MacOs).then(|| MacIdentity {
                bundle_id: Some("computer.handy.Handy".into()),
                bundle_name: Some("Handy".into()),
                team: Some("ABCDEFGHIJ".into()),
                ..Default::default()
            }),
            rule: None,
            archive: None,
            expired: false,
        };
        auto::reset_for_test(BTreeMap::from([(
            system.to_string(),
            BTreeMap::from([(architecture.to_string(), BTreeMap::from([(app.id.to_string(), entry)]))]),
        )]));
        let http = Http::new().unwrap();
        let mut phase = |_: JobPhase| ();
        let mut job = Job {
            http: &http,
            paths: &paths,
            stop: &Stop::default(),
            phase: &mut phase,
            install_locations: &InstallLocations::default(),
            replace: false,
            approved_path: None,
            downgrade: None,
            batch: None,
            place: None,
            put_back: None,
        };
        // The walk would refuse this address, but there is nothing to fetch.
        let release = Release { tag: "v1.0".into(), assets: vec![asset.clone()], ..Release::default() };
        let (file, _) = download(&app, &release, &asset, &mut job).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), body);
        auto::reset_for_test(AutoChecked::new());
    }

    /// The turn queue also skips the walk when the copy is already verified: a bound
    /// download whose address would refuse the check still takes its turn offline.
    #[test]
    fn a_checked_turn_is_skipped_for_a_verified_copy() {
        use artcraft_launcher_core::auto_check::{self as auto, MacIdentity};
        let app = artcraft_launcher_core::curated::HANDY;
        let platform = Platform::current().expect("tests run on a known platform");
        let (system, architecture) = auto::names(platform).expect("tests run on a known architecture");
        let kind = auto::proven_kinds(platform)[0];
        let (body, sha) = crate::http::tests::body();
        let asset = Asset { name: "Handy-1.0".into(), size: body.len() as u64, url: "https://localhost/Handy-1.0".into(), sha256: Some(sha) };
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let dest = download_path(&paths, &asset);
        std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
        std::fs::write(&dest, &body).unwrap();
        let entry = AutoCheck {
            date: "2026-12-08".into(),
            tag: "v1.0".into(),
            asset: asset.name.clone(),
            kind,
            sha256: asset.sha256.clone().unwrap(),
            size: body.len() as u64,
            source: Source::Winget,
            url: Some(asset.url.clone()),
            sample: false,
            mac: (platform.os == Os::MacOs).then(|| MacIdentity {
                bundle_id: Some("computer.handy.Handy".into()),
                bundle_name: Some("Handy".into()),
                team: Some("ABCDEFGHIJ".into()),
                ..Default::default()
            }),
            rule: None,
            archive: None,
            expired: false,
        };
        auto::reset_for_test(BTreeMap::from([(
            system.to_string(),
            BTreeMap::from([(architecture.to_string(), BTreeMap::from([(app.id.to_string(), entry)]))]),
        )]));
        let http = Http::new().unwrap();
        let mut phase = |_: JobPhase| ();
        let mut job = Job {
            http: &http,
            paths: &paths,
            stop: &Stop::default(),
            phase: &mut phase,
            install_locations: &InstallLocations::default(),
            replace: false,
            approved_path: None,
            downgrade: None,
            batch: None,
            place: None,
            put_back: None,
        };
        // The walk would refuse this address, and no server answers here — yet the
        // verified copy needs no turn and no fetch at all.
        let turn = download_turn(&app, &asset, &mut job).unwrap();
        assert!(turn.is_none(), "everything is already here");
        auto::reset_for_test(AutoChecked::new());
    }

    /// A different valid hash for the same file is refused: the published checksum decides.
    #[test]
    fn a_valid_hash_of_other_bytes_is_still_refused() {
        use crate::http::tests::{Reply, body, serve};
        let (body, _) = body();
        let (url, _) = serve(body.clone(), vec![Reply::Full, Reply::Full]);
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::under(dir.path());
        let http = Http::new().unwrap();
        let mut phase = |_: JobPhase| ();
        let mut job = Job {
            http: &http,
            paths: &paths,
            stop: &Stop::default(),
            phase: &mut phase,
            install_locations: &InstallLocations::default(),
            replace: false,
            approved_path: None,
            downgrade: None,
            batch: None,
            place: None,
            put_back: None,
        };
        let app = &artcraft_launcher_core::catalog::EXAMPLE_APP;
        let asset = Asset { name: "examplecraft-0.3.1-test.pkg".into(), size: body.len() as u64, url, sha256: Some("f".repeat(64)) };
        let release = Release::default();
        let err = download(app, &release, &asset, &mut job).unwrap_err();
        assert!(err.contains("checksum"), "{err}");
    }

    /// An installed copy of a checked app: only the checked tag, file and hash pass, and nothing once the
    /// check has expired (security review of #455).
    #[test]
    fn an_unchecked_update_is_refused_also_after_the_check_expired() {
        let linux = Platform { os: Os::Linux, arch: Arch::X64 };
        let app = artcraft_launcher_core::curated::HANDY;
        let asset = |tag: &str, hash: &str| Asset {
            name: "Handy.AppImage".into(),
            size: 1,
            url: format!("https://github.com/cjpais/Handy/releases/download/{tag}/Handy.AppImage"),
            sha256: Some(hash.repeat(64)),
        };
        let release = |tag: &str| Release { tag: tag.into(), ..Default::default() };
        let auto = |expired| -> AutoChecked {
            let entry = AutoCheck {
                date: "2026-12-08".into(),
                tag: "v1.0".into(),
                asset: "Handy.AppImage".into(),
                kind: PackageKind::AppImage,
                sha256: "a".repeat(64),
                size: 1,
                source: Source::Digest,
                url: None,
                sample: false,
                mac: None,
                rule: None,
                archive: None,
                expired,
            };
            BTreeMap::from([("linux".to_string(), BTreeMap::from([("x64".to_string(), BTreeMap::from([("handy".to_string(), entry)]))]))])
        };
        let bound = |expired, tag: &str, hash: &str| bound_by_check(&auto(expired), linux, &app, &release(tag), &asset(tag, hash));
        assert_eq!(bound(false, "v1.0", "a"), Some(Ok(())));
        for (expired, tag, hash) in [(false, "v2.0", "a"), (false, "v1.0", "b"), (true, "v2.0", "a"), (true, "v1.0", "a")] {
            let refused = bound(expired, tag, hash).and_then(Result::err);
            assert!(refused.is_some_and(|why| why.contains("nothing was installed or changed")), "{expired} {tag} {hash}");
        }
        assert_eq!(bound_by_check(&AutoChecked::new(), linux, &app, &release("v2.0"), &asset("v2.0", "b")), None);
    }

    /// Codex #517: a `.tar.gz` the automatic check read installs its checked file; the Ruffle-only
    /// gate refused it before the download even though the list shows «Installa».
    #[test]
    fn a_checked_mac_tar_gz_is_admitted_and_an_unchecked_one_is_not() {
        let app = artcraft_launcher_core::curated::HANDY;
        let name = "Handy-macOS-arm64.tar.gz";
        let asset = |tag: &str, hash: &str| Asset {
            name: name.into(),
            size: 1,
            url: format!("{}{tag}/{name}", release::download_prefix(app.release_repository())),
            sha256: Some(hash.repeat(64)),
        };
        let release = |tag: &str| Release { tag: tag.into(), ..Default::default() };
        let entry = AutoCheck {
            date: "2026-12-08".into(),
            tag: "v1.0".into(),
            asset: name.into(),
            kind: PackageKind::MacTarGz,
            sha256: "a".repeat(64),
            size: 1,
            source: Source::Digest,
            url: None,
            sample: false,
            mac: Some(MacIdentity {
                bundle_id: Some("io.handy.Handy".into()),
                bundle_name: Some("Handy".into()),
                team: Some("TEAMID1234".into()),
                ..Default::default()
            }),
            rule: None,
            archive: None,
            expired: false,
        };
        let auto: AutoChecked =
            BTreeMap::from([("macos".to_string(), BTreeMap::from([("arm64".to_string(), BTreeMap::from([("handy".to_string(), entry)]))]))]);
        assert!(super::mac_tar_gz_admitted(&app, &release("v1.0"), &asset("v1.0", "a"), &auto, true));
        // Another tag, another file, another host: still no install.
        assert!(!super::mac_tar_gz_admitted(&app, &release("v2.0"), &asset("v1.0", "a"), &auto, true));
        assert!(!super::mac_tar_gz_admitted(&app, &release("v1.0"), &asset("v1.0", "a"), &AutoChecked::new(), true));
        assert!(!super::mac_tar_gz_admitted(&app, &release("v1.0"), &asset("v1.0", "a"), &auto, false));
    }
}
