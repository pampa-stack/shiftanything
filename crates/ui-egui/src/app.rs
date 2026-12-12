//! [`LauncherUi`]: state, event handling and the page layout.

use std::time::Duration;

use artcraft_launcher_core::protocol::{
    Backend, BackendOptions, CANCELLED, Capabilities, Command, Event, INSTALL_CANCELLED, JobPhase, LatestRelease, McpAgents, PAUSED,
    PERMISSION_DECLINED, Source, is_paused,
};
use artcraft_launcher_core::release::Release;
use artcraft_launcher_core::status::AppStatus;
use artcraft_launcher_core::{Arch, PackageKind, Platform};

use crate::i18n::set_current;
use crate::model::AppEntry;
use crate::motion;
use crate::settings::{Filter, Settings, SortKey, ViewMode};
use crate::theme::{self, Tokens};

/// Who draws the window's title bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TitleBar {
    /// Nothing to draw: the OS draws one, or there's no window (the web build).
    #[default]
    Native,
    /// The window has no OS title bar: the header is the title bar (drag it to move the window,
    /// double-click to maximize), with minimize, maximize and close at its right end, and the
    /// window's edges resize it.
    Custom,
    /// macOS: the header runs under a transparent title bar, with the traffic lights at its left.
    MacOs,
}

/// What only the shell can do. Every method has a do-nothing default (the web build).
pub trait Host {
    /// Who draws the title bar.
    fn title_bar(&self) -> TitleBar {
        TitleBar::Native
    }
    /// Shows a system notification.
    fn notify(&mut self, _title: &str, _body: &str) {}
    /// A tray (menu bar) icon exists, so closing the window can keep the launcher running.
    fn has_tray(&self) -> bool {
        false
    }
    /// The OS has desktops (macOS Spaces) the window can be shown on, so the "show on the current
    /// desktop" setting applies.
    fn has_desktops(&self) -> bool {
        false
    }
    /// `Some(enabled)` where starting at login is supported.
    fn login_item(&self) -> Option<bool> {
        None
    }
    fn set_login_item(&mut self, _on: bool) -> Result<(), String> {
        Err("not supported here".into())
    }
    /// The OS asks for fewer animations (Windows' "Animation effects" switched off, macOS'
    /// "Reduce motion"). Asked about once a second while the window draws, so it must be quick.
    fn reduce_motion(&self) -> bool {
        false
    }
    fn pick_folder(&mut self, _initial: Option<&str>) -> Option<String> {
        None
    }
    /// The folder a new install of this format goes inside when the person hasn't chosen one, so
    /// the install-folder field can show that folder instead of only saying "System default".
    /// `arch` is the package's architecture when the release names one. `None` when this host
    /// has no single answer (the web build; formats the system manages).
    fn default_install_folder(&mut self, _kind: PackageKind, _arch: Option<Arch>) -> Option<String> {
        None
    }
    /// The URL to open when Discord is clicked. Defaults to the web link.
    fn discord_url(&self) -> &'static str {
        artcraft_launcher_core::catalog::DISCORD_URL
    }
    /// Quit the launcher for real (not just hide to the tray).
    fn quit(&mut self) {}
    fn automation_connection(&self) -> Result<bool, String> {
        Err("Desktop connection unavailable".into())
    }
    fn automation_configuration(&self) -> Result<String, String> {
        Err("MCP connection is available in the desktop launcher".into())
    }
    fn automation_request(&mut self) -> Option<artcraft_launcher_core::automation::Request> {
        None
    }
    fn automation_ai_request(&mut self) -> Option<artcraft_launcher_core::ai_install::AiRequest> {
        None
    }
    fn automation_ai_inventory(&mut self) -> Vec<artcraft_launcher_core::ai_install::AiInventoryEntry> {
        Vec::new()
    }
    fn automation_ai_validate(&self, request: &artcraft_launcher_core::ai_install::AiRequest) -> Result<(), String> {
        request.validate()
    }
    fn automation_ai_execute(&mut self, _request: &artcraft_launcher_core::ai_install::AiRequest) -> Result<String, String> {
        Err("AI automation is available in the desktop launcher".into())
    }
    fn automation_publish(&mut self, _snapshot: &artcraft_launcher_core::automation::Snapshot) {}
}

/// The launcher's pages, switched by the toggle at the start of the toolbar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    /// The Craft App Suite.
    #[default]
    Apps,
    Catalog,
    Favorites,
    /// Craft Font Manager (desktop only).
    Fonts,
    Shifter,
    Kits,
}

pub(crate) struct Toast {
    pub text: String,
    pub error: bool,
    pub until: f64,
}

/// One user action collected while a UI pass draws, sent once when the pass finishes.
///
/// egui 0.37 may run `App::ui` (and therefore `LauncherUi::ui`) several times for one visible
/// frame after `request_discard`. Keeping the side effect out of the widget handler and comparing
/// it with what this frame already sent makes the same click idempotent across those passes, while
/// a new click in the next frame is still delivered.
///
/// The payload is not a widget identity: two different controls in one pass may legitimately ask
/// for the same command (for example the update button on a card and the launcher-update banner).
/// The queue is drained in draw order and equal actions are counted, so a repeated pass can only
/// repeat the actions it already produced, never collapse two distinct intents into one.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum UiAction {
    Command(Command),
    NightlyCommand(Command),
    NightlyConsent(bool),
    /// [`Command::Launch`] with the app's launch flags, plus one launch-count increment.
    Launch(String),
    /// Re-run the manual update check, clearing the auto-update back-off.
    CheckNow,
    /// A message a UI interaction asked to show.
    Toast {
        text: String,
        error: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Dialog {
    Notes(String),
    ConfirmUninstall(String),
    InstallKit(Vec<String>),
    UnlockVersion {
        app: String,
        tag: String,
    },
    Install {
        app: String,
        folder: String,
    },
    Replace {
        app: String,
        path: String,
    },
    /// Going back to `chosen` can only put `fallback` back if it fails (see
    /// [`Event::GoBackFallback`](artcraft_launcher_core::protocol::Event::GoBackFallback)).
    GoBackFallback {
        app: String,
        installed: String,
        chosen: String,
        fallback: String,
    },
    Settings,
    ConnectAgent,
    LauncherUpdate(artcraft_launcher_core::Release),
    Versions(String),
    LaunchFlags {
        app: String,
        flags: String,
    },
}

impl Dialog {
    /// What sets this dialog apart from the others, for egui's memory: each one keeps its own
    /// size there, so a small prompt never opens at the height of the last dialog shown (#88).
    pub(crate) fn key(&self) -> (&'static str, &str) {
        match self {
            Dialog::Notes(id) => ("notes", id),
            Dialog::ConfirmUninstall(id) => ("uninstall", id),
            Dialog::InstallKit(_) => ("install-kit", ""),
            Dialog::UnlockVersion { app, .. } => ("unlock-version", app),
            Dialog::Install { app, .. } => ("install", app),
            Dialog::Replace { app, .. } => ("replace", app),
            Dialog::GoBackFallback { app, .. } => ("go-back-fallback", app),
            Dialog::Settings => ("settings", ""),
            Dialog::ConnectAgent => ("connect-agent", ""),
            Dialog::LauncherUpdate(r) => ("launcher-update", &r.tag),
            Dialog::Versions(id) => ("versions", id),
            Dialog::LaunchFlags { app, .. } => ("launch-flags", app),
        }
    }
}

pub struct LauncherUi {
    pub(crate) backend: Box<dyn Backend>,
    pub settings: Settings,
    pub(crate) entries: Vec<AppEntry>,
    pub(crate) nightly: crate::nightly::NightlyState,
    /// AI agents: the gateway switch and the MCP clients.
    pub(crate) mcp_agents: McpAgents,
    /// Whether we've asked for MCP state since the settings dialog last opened (reset when it closes).
    pub(crate) mcp_requested: bool,
    /// The MCP client just added here, which only loads the entry when it starts: Settings offers
    /// to restart it until that is done or the entry is removed.
    pub(crate) mcp_restart_offer: Option<artcraft_launcher_core::protocol::McpClient>,
    pub(crate) caps: Capabilities,
    pub(crate) platform: Option<Platform>,
    pub(crate) checking: bool,
    pub(crate) last_source: Option<Source>,
    pub(crate) rate_limited_until: Option<i64>,
    pub(crate) launcher_update: Option<Release>,
    pub(crate) version_lists: std::collections::HashMap<String, Result<Vec<Release>, String>>,
    pub(crate) version_requests: std::collections::HashSet<String>,
    /// While the Choose version dialog is open: its app and the choice it had before, put back
    /// unless the dialog's Install keeps the new one.
    pub(crate) version_before: Option<(String, artcraft_launcher_core::protocol::VersionTrack)>,
    /// The `InstallChosen` last sent for an app, while its job runs or its download is paused, so
    /// Resume asks for the same release by name again rather than the track's.
    pub(crate) chosen_installs: std::collections::HashMap<String, Command>,
    /// The launcher's own update, while it downloads and installs.
    pub(crate) launcher_job: Option<artcraft_launcher_core::protocol::JobPhase>,
    /// The new launcher is in place: quit so it can start.
    restart_requested: bool,
    /// Announcements from the signed notices file, listed in the header's bell until dismissed.
    pub(crate) announcements: Vec<artcraft_launcher_core::notices::Notice>,
    /// The bell's panel is open.
    pub(crate) bell_open: bool,
    /// Announcements that were unread when the panel opened: they keep a dot while it is open.
    pub(crate) bell_new: std::collections::BTreeSet<String>,
    /// Alerts from the signed notices file, shown as popups until acknowledged.
    pub(crate) alerts: Vec<artcraft_launcher_core::notices::Notice>,
    pub(crate) automation_format: artcraft_launcher_core::mcp_config::McpConfigFormat,
    pub(crate) automation_connection: Option<Result<bool, String>>,
    pub(crate) automation_config: Option<Result<String, String>>,
    pub(crate) automation_pending: Option<artcraft_launcher_core::automation::Request>,
    pub(crate) automation_ai_pending: Option<artcraft_launcher_core::ai_install::AiRequest>,
    pub(crate) automation_expected: std::collections::HashMap<String, bool>,
    pub(crate) automation_links: std::collections::HashMap<String, Vec<String>>,
    pub(crate) automation_results: std::collections::BTreeMap<String, String>,
    pub(crate) curated: crate::curated::Catalog,
    pub(crate) comparison: crate::shifter::Comparison,
    pub(crate) kits: crate::kits::WorkKits,
    pub(crate) search: String,
    pub(crate) toasts: Vec<Toast>,
    pub(crate) dialog: Option<Dialog>,
    /// Release-note text scale for this session, independent of the main UI zoom.
    pub(crate) notes_zoom: f32,
    /// The app whose details drawer is open (or closing: see `detail_shown`).
    pub(crate) detail: Option<String>,
    /// The app the drawer is drawn for: it outlives `detail` while the drawer slides out.
    pub(crate) detail_shown: Option<String>,
    /// Which screenshot the drawer shows.
    pub(crate) detail_shot: usize,
    /// The screenshot is enlarged over the whole window.
    pub(crate) detail_zoom: bool,
    /// The details pictures the backend has sent (or been asked for), by app and picture key.
    pub(crate) pictures: std::collections::HashMap<(String, String), crate::details::Picture>,
    started: bool,
    applied_theme: Option<theme::ThemeChoice>,
    /// The OS asks for fewer animations: what the host last said, and the context's time to ask
    /// it again at.
    pub(crate) reduce_motion: bool,
    motion_recheck: f64,
    /// What the context's styles were last set for.
    applied_motion: Option<bool>,
    /// Fonts registered with `set_fonts` only exist from the next frame on; drawing with the named
    /// weights before then would abort.
    fonts_ready: bool,
    /// The CJK language whose system font is installed, if any.
    /// Set when such a language comes into use, then kept for the session.
    pub(crate) cjk_font: Option<crate::i18n::Lang>,
    sent_options: Option<BackendOptions>,
    /// The apps on screen in their order, as last told to the backend (queued downloads go in it).
    sent_order: Vec<&'static str>,
    /// Unix seconds of the last look at what's installed (startup counts).
    last_detect: i64,
    /// Whether the window had focus last frame, to re-check when the user comes back to it.
    was_focused: bool,
    /// Versions of apps or the launcher already queued for auto-update during this session,
    /// preventing repeated install loops if an update fails or is in progress.
    pub(crate) auto_update_attempted: std::collections::BTreeSet<(String, String)>,
    /// The URL or deep link to open when Discord is clicked.
    pub(crate) discord_url: &'static str,
    pub(crate) page: Page,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fonts: crate::fonts::FontsTab,
    /// UI actions drawn in this pass, not sent yet.
    pub(crate) pending: Vec<UiAction>,
    /// The `egui::Context::cumulative_frame_nr` those actions belong to.
    frame: Option<u64>,
    /// UI actions this visible frame has already sent, so a discarded pass cannot repeat them.
    flushed: Vec<UiAction>,
    /// Toasts created from logic (which may run with an old input time) or the UI. Their expiry is
    /// fixed when the next `ui` pass actually shows them.
    pending_toasts: Vec<(String, bool)>,
    /// While the user drags a pin handle: dragged catalog id and the pinned order at drag start
    /// (so Escape can restore it after live mid-drag reorders).
    pub(crate) pin_dragging: Option<(String, Vec<String>)>,
}

/// The language to draw in: the preference, or English where it needs a CJK font the system
/// doesn't have (Settings says so), rather than boxes for every character. The only place the
/// CJK font gets loaded: when such a language is selected, or Auto resolves to it.
pub(crate) fn effective_lang(pref: &str) -> crate::i18n::Lang {
    let lang = crate::i18n::Lang::from_pref(pref);
    if lang.needs_cjk_font() && !theme::cjk_font_available(lang) { crate::i18n::Lang::EN } else { lang }
}

/// The language this frame may draw: a CJK preference only once its own face is installed in the
/// context, never merely because the system has one. Callers draw with the result, so a language
/// whose font becomes active only next pass cannot ask this pass for a missing glyph.
pub(crate) fn drawable_lang(pref: &str, installed: Option<crate::i18n::Lang>) -> crate::i18n::Lang {
    let lang = crate::i18n::Lang::from_pref(pref);
    if lang.needs_cjk_font() && installed != Some(lang) { crate::i18n::Lang::EN } else { lang }
}

/// How often to look again at what's installed, to notice apps installed or removed outside
/// the launcher. A detection pass lists packages and reads a few files: cheap, but not free.
const RESCAN_EVERY: i64 = 5 * 60;
/// Coming back to the window re-checks, but not more often than this.
const RESCAN_ON_FOCUS_AFTER: i64 = 30;

/// A periodic update check is due `every` seconds after the last one. The saved time is
/// hostile (an edited `app.ron`, a clock that ran fast and was later corrected): a time in
/// the future or a corrupted `i64::MIN` never postpones the check (#774).
fn update_check_due(last: Option<i64>, now: i64, every: i64) -> bool {
    last.is_none_or(|t| t > now || now.saturating_sub(t) >= every)
}

impl LauncherUi {
    /// Builds the UI shell around `backend`: installs the bundled fonts and an available system
    /// CJK face when the effective language needs it, plus image loaders; snapshots capabilities and
    /// platform, and migrates the settings in memory. It does not save the migrated settings or
    /// send `Configure`; [`Self::logic`] sends the configuration and the shell owns persistence.
    /// `fonts_ready` starts false, so the first `ui` pass is a gate that draws nothing and flushes
    /// any action queued before it.
    pub fn new(ctx: &egui::Context, backend: Box<dyn Backend>, settings: Settings) -> Self {
        let lang = effective_lang(&settings.language);
        let cjk_font = lang.needs_cjk_font().then_some(lang);
        theme::install_fonts(ctx, cjk_font);
        egui_extras::install_image_loaders(ctx);
        let caps = backend.capabilities();
        let platform = backend.platform();
        let mut settings = settings;
        settings.migrate();
        let nightly = crate::nightly::NightlyState::new(backend.nightly_context(), platform);
        Self {
            backend,
            settings,
            nightly,
            entries: artcraft_launcher_core::hosted_catalog::apps()
                .iter()
                .filter(|a| platform.is_none_or(|p| a.runs_on(p.os)))
                .map(AppEntry::new)
                .collect(),
            mcp_agents: McpAgents::default(),
            mcp_requested: false,
            mcp_restart_offer: None,
            caps,
            platform,
            checking: false,
            last_source: None,
            rate_limited_until: None,
            launcher_update: None,
            version_lists: std::collections::HashMap::new(),
            version_requests: std::collections::HashSet::new(),
            version_before: None,
            chosen_installs: std::collections::HashMap::new(),
            launcher_job: None,
            restart_requested: false,
            announcements: Vec::new(),
            bell_open: false,
            bell_new: std::collections::BTreeSet::new(),
            alerts: Vec::new(),
            automation_format: artcraft_launcher_core::mcp_config::McpConfigFormat::Json,
            automation_connection: None,
            automation_config: None,
            automation_pending: None,
            automation_ai_pending: None,
            automation_expected: std::collections::HashMap::new(),
            automation_links: std::collections::HashMap::new(),
            automation_results: std::collections::BTreeMap::new(),
            curated: crate::curated::Catalog::default(),
            comparison: crate::shifter::Comparison::default(),
            kits: crate::kits::WorkKits::default(),
            search: String::new(),
            toasts: Vec::new(),
            dialog: None,
            notes_zoom: 1.0,
            detail: None,
            detail_shown: None,
            detail_shot: 0,
            detail_zoom: false,
            pictures: std::collections::HashMap::new(),
            started: false,
            applied_theme: None,
            reduce_motion: false,
            motion_recheck: 0.0,
            applied_motion: None,
            fonts_ready: false,
            cjk_font,
            sent_options: None,
            sent_order: Vec::new(),
            last_detect: 0,
            was_focused: true,
            auto_update_attempted: std::collections::BTreeSet::new(),
            discord_url: artcraft_launcher_core::catalog::DISCORD_URL,
            page: Page::Catalog,
            #[cfg(not(target_arch = "wasm32"))]
            fonts: crate::fonts::FontsTab::new(),
            pending: Vec::new(),
            frame: None,
            flushed: Vec::new(),
            pending_toasts: Vec::new(),
            pin_dragging: None,
        }
    }

    /// Moves the UI to another window's context: fonts, image loaders, the theme and the animation
    /// timings belong to a context, and toasts and the next look at the OS's animation setting are
    /// timed on its clock.
    pub fn attach(&mut self, ctx: &egui::Context) {
        theme::install_fonts(ctx, self.cjk_font);
        egui_extras::install_image_loaders(ctx);
        self.fonts_ready = false;
        self.applied_theme = None;
        self.applied_motion = None;
        self.motion_recheck = 0.0;
        self.toasts.clear();
        // Actions belong to the old context's frame; messages waiting to be shown do not.
        self.pending.clear();
        self.frame = None;
        self.flushed.clear();
    }

    /// Input on its way to egui (the shell's `raw_input_hook`): with fewer animations asked for,
    /// a mouse wheel scrolls at once instead of gliding.
    pub fn raw_input(&self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        if self.reduce_motion {
            motion::unsmooth_wheel(ctx, raw);
        }
    }

    /// Installed apps with an update waiting (the tray shows the count). Hidden apps are left out,
    /// so the badge matches the Updates list.
    pub fn update_count(&self) -> usize {
        self.entries.iter().filter(|e| self.in_filter(e, Filter::Updates)).count()
    }

    /// Something is downloading or installing, the launcher's own update included: quitting now
    /// would cut it short.
    pub fn busy(&self) -> bool {
        self.backend.has_active_jobs() || self.nightly.busy() || self.launcher_job.is_some() || self.entries.iter().any(|e| e.job.is_some())
    }

    /// Looks for updates now (the tray's "Check for Updates").
    pub fn check_now(&mut self) {
        self.auto_update_attempted.clear();
        self.backend.send(Command::CheckForUpdates { force: true });
        self.backend.send(Command::Detect);
        self.last_detect = self.backend.now();
    }

    pub(crate) fn send(&mut self, command: Command) {
        self.backend.send(command);
    }

    /// The toolbar's check button. The side effects run once, when the pass flushes.
    pub(crate) fn check_now_from_ui(&mut self) {
        self.act(UiAction::CheckNow);
    }

    /// Queues one user action. Distinct controls may queue equal payloads in the same pass; the
    /// per-frame duplicate check happens in [`Self::flush_actions`] when the draw order is known.
    pub(crate) fn act(&mut self, action: UiAction) {
        self.pending.push(action);
    }

    /// Queues a backend command at this pass's action boundary. [`Self::flush_actions`] delivers it
    /// once per visible frame; equal commands queued by distinct controls in one pass are separate
    /// intents and are both kept.
    pub(crate) fn act_command(&mut self, command: Command) {
        self.act(UiAction::Command(command));
    }

    /// Starts a visible frame: only a completed `run_ui` advances the frame number, so all discarded
    /// passes of one frame share a `flushed` list.
    fn begin_ui_frame(&mut self, ctx: &egui::Context) {
        let frame = ctx.cumulative_frame_nr();
        if self.frame != Some(frame) {
            self.frame = Some(frame);
            self.flushed.clear();
        }
    }

    /// Sends the actions collected by this pass, exactly once per visible frame.
    ///
    /// Actions are compared by their `rank` among equal actions in this pass: the first Install in
    /// a pass is the first Install that frame, the second is the second. A re-run pass produces the
    /// same ranks in the same draw order, so anything at or below the number already sent is a
    /// repeat; a genuinely new second intent of the same kind still gets its own rank and is sent.
    fn flush_actions(&mut self) {
        let pending = std::mem::take(&mut self.pending);
        for (index, action) in pending.iter().enumerate() {
            let rank = pending[..index].iter().filter(|earlier| *earlier == action).count();
            let already_sent = self.flushed.iter().filter(|sent| *sent == action).count();
            if rank < already_sent {
                // This action belongs to an earlier pass of the same visible frame.
                continue;
            }
            match action {
                UiAction::Command(command) => {
                    let command = self.automation_guarded_command(command.clone());
                    self.backend.send(command);
                }
                UiAction::NightlyCommand(command) => self.nightly.send(command.clone(), self.settings.nightly_enabled),
                UiAction::NightlyConsent(enabled) => {
                    self.settings.nightly_enabled = *enabled;
                    self.nightly.consent_open = false;
                    if *enabled {
                        self.nightly.active = true;
                    }
                    self.nightly.configure(&self.settings);
                }
                UiAction::Launch(id) => {
                    let flags = self.settings.launch_flags.get(id).map_or("", String::as_str);
                    // The dialog only saves flags that split, but the settings file can be edited by hand.
                    let Ok(args) = artcraft_launcher_core::args::split(flags) else {
                        let name = self.entry(id).map_or(id.as_str(), |e| e.app.name).to_string();
                        let text = crate::i18n::fmt(tl!("{name} wasn't opened: a quote in its launch options isn't closed."), &[("name", &name)]);
                        self.queue_toast(text, true);
                        self.flushed.push(action.clone());
                        continue;
                    };
                    let opened = self.settings.launches.entry(id.clone()).or_insert(0);
                    *opened = opened.saturating_add(1);
                    self.backend.send(Command::Launch { app: id.clone(), args });
                }
                UiAction::CheckNow => {
                    self.auto_update_attempted.clear();
                    self.backend.send(Command::CheckForUpdates { force: true });
                    self.backend.send(Command::Detect);
                    self.last_detect = self.backend.now();
                }
                UiAction::Toast { text, error } => self.queue_toast(text.clone(), *error),
            }
            self.flushed.push(action.clone());
        }
    }

    /// Queues a message for the next pass that can actually draw. Its age is deliberately not
    /// part of the queue: a job that finished while the window was hidden is still news when the
    /// window first opens, so the countdown starts on display (see [`Self::draw_toasts`]).
    fn queue_toast(&mut self, text: String, error: bool) {
        self.pending_toasts.push((text, error));
        if self.pending_toasts.len() > 4 {
            self.pending_toasts.remove(0);
        }
    }

    /// Queues a programmatic message made outside the UI action boundary (logic, tray work). It is
    /// shown by the next pass that can draw, and its expiry starts then; a UI interaction must use
    /// [`Self::toast_from_ui`] so a discarded pass cannot queue it twice.
    pub(crate) fn toast(&mut self, text: impl Into<String>, error: bool) {
        self.queue_toast(text.into(), error);
    }

    /// A toast caused by a UI interaction: guarded by the same per-frame action boundary as
    /// installs and launches, so a discarded pass cannot show it twice.
    pub(crate) fn toast_from_ui(&mut self, text: impl Into<String>, error: bool) {
        self.act(UiAction::Toast { text: text.into(), error });
    }

    pub(crate) fn entry(&self, id: &str) -> Option<&AppEntry> {
        self.entries.iter().find(|e| e.app.id == id)
    }

    fn entry_mut(&mut self, id: &str) -> Option<&mut AppEntry> {
        self.entries.iter_mut().find(|e| e.app.id == id)
    }

    /// Sends the backend the settings it needs and, when it changed, the order of the apps on
    /// screen. Runs every frame; only changes are sent.
    pub(crate) fn configure(&mut self) {
        let options = BackendOptions {
            kinds: self.settings.preferred_kinds.clone(),
            prereleases: self.settings.prereleases,
            nightly_enabled: false, // The stable backend never acquires nightly consent.
            versions: self.settings.versions.clone(),
            launcher_version: self.settings.launcher_version.clone(),
            simultaneous_downloads: self.settings.simultaneous_downloads,
            install_locations: self.settings.install_locations.clone(),
        };
        if self.sent_options.as_ref() != Some(&options) {
            self.backend.send(Command::Configure(options.clone()));
            self.sent_options = Some(options);
        }
        // Only the apps on screen: the backend puts any other app after them, in suite order.
        let order = self.visible_ids();
        if order != self.sent_order {
            self.backend.send(Command::DownloadOrder(order.iter().map(|id| id.to_string()).collect()));
            self.sent_order = order;
        }
    }

    /// What the card says before the click when the checked package comes from a
    /// manifest with a machine scope: Windows will ask for administrator
    /// permission to install, and to remove. `None` for anything else.
    pub(crate) fn machine_scope_warnings(&self, entry: &AppEntry) -> Option<(String, String)> {
        let current = self.platform.filter(|p| p.os == artcraft_launcher_core::Os::Windows && p.arch == Arch::X64)?;
        let stems: Vec<&str> = entry.app.stems().collect();
        let asked = artcraft_launcher_core::auto_check::entry_of(&artcraft_launcher_core::auto_check::active(), &stems, current)
            .filter(|entry| !entry.expired)
            .is_some_and(artcraft_launcher_core::auto_check::machine_scope);
        asked.then(|| {
            (
                crate::fmt(tl!("Windows will ask for administrator permission to install {name}."), &[("name", entry.app.name)]),
                crate::fmt(tl!("Removing {name} will ask Windows for administrator permission too."), &[("name", entry.app.name)]),
            )
        })
    }

    pub(crate) fn custom_install_folders(&self) -> bool {
        self.caps.manage_apps
            && self.platform.is_some_and(|p| {
                matches!(p.os, artcraft_launcher_core::Os::Windows | artcraft_launcher_core::Os::MacOs | artcraft_launcher_core::Os::Linux)
            })
            && !crate::settings::is_flatpak_sandbox()
    }

    pub(crate) fn request_versions(&mut self, id: &str) {
        if !self.version_lists.contains_key(id) && self.version_requests.insert(id.to_string()) {
            self.act_command(Command::ListVersions { app: id.to_string() });
        }
    }

    pub(crate) fn open_versions(&mut self, id: &str) {
        self.version_lists.remove(id);
        self.version_requests.remove(id);
        self.version_before = Some((id.to_string(), self.settings.versions.get(id).cloned().unwrap_or_default()));
        self.dialog = Some(Dialog::Versions(id.to_string()));
        self.request_versions(id);
    }

    /// Asks to install `id`. On a host that supports custom folders and for an app that is not
    /// installed, it opens the folder dialog and sends nothing until that is confirmed; otherwise
    /// it queues `Install` immediately, including for an already installed app (update/reinstall).
    pub(crate) fn install_app(&mut self, id: &str) {
        if !self.custom_install_folders() || self.entry(id).is_some_and(|e| e.installed.is_some()) {
            self.act_command(Command::Install { app: id.to_string() });
            return;
        }
        self.dialog =
            Some(Dialog::Install { app: id.to_string(), folder: self.settings.install_locations.per_app.get(id).cloned().unwrap_or_default() });
    }

    /// Installs the release `tag` the person picked by name ([`Command::InstallChosen`]), and keeps
    /// the request so Resume repeats it.
    pub(crate) fn install_chosen(&mut self, id: &str, tag: String, fallback: Option<String>) {
        let command = Command::InstallChosen { app: id.to_string(), tag, fallback };
        self.chosen_installs.insert(id.to_string(), command.clone());
        self.act_command(command);
    }

    /// Resumes `id`'s paused download: as the request by name that started it, else as an install.
    pub(crate) fn resume_app(&mut self, id: &str) {
        match self.chosen_installs.get(id).cloned() {
            Some(command) => self.act_command(command),
            None => self.install_app(id),
        }
    }

    /// Non-drawing work: runs every frame and also while the window is hidden in the tray.
    pub fn logic(&mut self, ctx: &egui::Context, host: &mut dyn Host) {
        // Messages made here (toasts, alerts) are drawn later, so use the language the UI can
        // actually show: English where the system has no CJK face for the preference.
        set_current(effective_lang(&self.settings.language));
        self.configure();
        self.nightly.logic(&self.settings);
        // A kept version's card notes a newer release; that needs the app's published list.
        self.request_pinned_lists();
        if !self.started {
            self.started = true;
            self.backend.send(Command::CheckForUpdates { force: false });
        }
        let now = self.backend.now();
        if self.last_detect == 0 {
            // The backend looks once at startup by itself.
            self.last_detect = now;
        }
        let focused = ctx.input(|i| i.viewport().focused).unwrap_or(true);
        let came_back = focused && !self.was_focused && now.saturating_sub(self.last_detect) >= RESCAN_ON_FOCUS_AFTER;
        self.was_focused = focused;
        if came_back || now.saturating_sub(self.last_detect) >= RESCAN_EVERY {
            self.last_detect = now;
            self.backend.send(Command::Detect);
        }
        if let Some(every) = self.settings.check_every.seconds()
            && !self.checking
            && update_check_due(self.settings.last_check, now, every)
        {
            self.backend.send(Command::CheckForUpdates { force: false });
        }
        let mut changed = false;
        for event in self.backend.poll() {
            changed |= self.handle(event);
        }
        if changed {
            self.announce_updates(host);
            if self.settings.auto_update {
                self.trigger_auto_updates();
            }
        }
        if self.restart_requested {
            // The helper is waiting for this process to exit before it starts the new launcher.
            self.restart_requested = false;
            host.quit();
        }
        // Wake up now and then for scheduled checks, even in the tray.
        ctx.request_repaint_after(Duration::from_secs(60));
    }

    /// Returns whether app state changed.
    fn handle(&mut self, event: Event) -> bool {
        match event {
            Event::CatalogUpdated => {
                for app in artcraft_launcher_core::hosted_catalog::apps().iter().filter(|a| self.platform.is_none_or(|p| a.runs_on(p.os))) {
                    if let Some(entry) = self.entries.iter_mut().find(|e| e.app.id == app.id) {
                        entry.app = app;
                    } else {
                        self.entries.push(AppEntry::new(app));
                    }
                }
                self.entries.sort_by_key(|entry| artcraft_launcher_core::hosted_catalog::apps().iter().position(|app| app.id == entry.app.id));
                self.backend.send(Command::Detect);
                true
            }
            Event::Latest { app, latest, from } => {
                self.on_latest(app, latest, from);
                true
            }
            Event::Versions { app, result } => {
                self.version_requests.remove(&app);
                self.version_lists.insert(app, result);
                false
            }
            Event::Screenshot { app, key, result } => {
                self.pictures.insert((app, key), crate::details::Picture::from_result(result));
                true
            }
            Event::Detected { app, installed } => {
                if let Some(e) = self.entry_mut(&app) {
                    e.installed = installed;
                    e.detected = true;
                }
                true
            }
            Event::Progress { app, phase } => {
                self.on_progress(app, phase);
                false
            }
            Event::LauncherRestarting => {
                self.restart_requested = true;
                false
            }
            Event::Notices { announcements, alerts } => {
                let current = announcements.iter().chain(&alerts).map(|n| n.id.as_str()).collect();
                self.settings.forget_notices_not_in(&current);
                self.announcements = announcements;
                self.alerts = alerts;
                false
            }
            Event::Paused { app, download } => {
                if let Some(e) = self.entry_mut(&app) {
                    e.paused = download;
                }
                false
            }
            Event::ReadyToInstall { app, ready } => {
                if let Some(e) = self.entry_mut(&app) {
                    e.ready = ready;
                }
                false
            }
            // Can turn an update on or off, so updates are announced (or started) again.
            Event::Installable { app, installable } => {
                if let Some(e) = self.entry_mut(&app) {
                    e.installable = Some(installable);
                }
                true
            }
            Event::Occupied { app, path } => {
                self.dialog = Some(Dialog::Replace { app, path });
                false
            }
            Event::GoBackFallback { app, installed, chosen, fallback } => {
                self.dialog = Some(Dialog::GoBackFallback { app, installed, chosen, fallback });
                false
            }
            Event::JobFinished { app, result } => {
                self.on_job_finished(app, result);
                true
            }
            Event::Notice { result, .. } => {
                self.on_notice(result);
                true
            }
            Event::NightlyStatus { .. } => false, // Nightly metadata never changes Stable scheduling or presentation.
            Event::LauncherUpdate(r) => self.on_launcher_update(r),
            Event::CheckStarted => {
                self.checking = true;
                false
            }
            Event::CheckFinished { at, source, rate_limited_until } => {
                self.checking = false;
                self.settings.last_check = Some(at);
                self.last_source = Some(source);
                self.rate_limited_until = rate_limited_until;
                true
            }
            Event::Mcp { agents } => {
                self.mcp_agents = agents;
                false
            }
            Event::McpError { message } => {
                // A failed MCP write (e.g. a full disk or an unreadable config) is surfaced so the
                // user knows their toggle did not take effect.
                self.toast(message, true);
                false
            }
        }
    }

    // A failed check keeps the release we already know about (and where it came from).
    fn on_latest(&mut self, app: String, latest: LatestRelease, from: artcraft_launcher_core::protocol::Origin) {
        if let Some(e) = self.entry_mut(&app)
            && !(matches!(latest, LatestRelease::Failed(_)) && matches!(e.latest, Some(LatestRelease::Found(_))))
        {
            e.latest = Some(latest);
            e.origin = Some(from);
        }
    }

    // Routes a job phase to the launcher's own slot or to the app card it belongs to.
    fn on_progress(&mut self, app: String, phase: JobPhase) {
        if app == artcraft_launcher_core::catalog::LAUNCHER_ID {
            self.launcher_job = Some(phase);
            if matches!(self.dialog, Some(Dialog::LauncherUpdate(_))) {
                self.dialog = None;
            }
        } else if let Some(e) = self.entry_mut(&app) {
            e.job = Some(phase);
        }
    }

    /// The words every startup failure carries on the control channel (see
    /// `artcraft_launcher_native::process::CLOSED_AT_STARTUP`): the card looks for them to
    /// explain a launch that died during the startup watch (#289).
    const CLOSED_AT_STARTUP_MARK: &str = "closed right after it started";

    /// Summarizes a job's end as a toast; cancellations have their own messages.
    fn on_job_finished(&mut self, app: String, result: Result<String, String>) {
        self.automation_expected.remove(&app);
        let requests = self.automation_links.remove(&app).unwrap_or_default();
        let outcome = match &result {
            Ok(message) => format!("completed: {message}"),
            Err(error) => format!("error: {error}"),
        };
        self.automation_results.insert(format!("app:{app}"), outcome.clone());
        for request in requests {
            self.automation_results.insert(format!("{request}:{app}"), outcome.clone());
        }
        let launcher = app == artcraft_launcher_core::catalog::LAUNCHER_ID;
        // What the job was doing when it ended says what a cancellation called off.
        let last = if launcher { self.launcher_job.take() } else { self.entry(&app).and_then(|e| e.job) };
        if let Some(e) = self.entry_mut(&app) {
            e.job = None;
        }
        let kept = self.entry(&app).is_some_and(|e| e.ready);
        // A paused job is resumed by the same request, so the request is kept: every pause
        // outcome, the connection-caused one included (is_paused), not just the plain PAUSED.
        if !matches!(&result, Err(e) if is_paused(e)) {
            self.chosen_installs.remove(&app);
        }
        match result {
            // Preserve the backend's evidence, including a service's address. A launch
            // request or a running process does not prove that a window appeared.
            Ok(msg) => self.toast(msg, false),
            // The paused card says it all.
            Err(e) if e == PAUSED => {}
            // An app that died during the startup watch failed to open: said plainly with
            // the app's own last words, never as a sent request (#289).
            Err(e) if e.contains(Self::CLOSED_AT_STARTUP_MARK) => {
                let name = self.entry(&app).map(|e| e.app.name.to_string()).unwrap_or(app);
                self.toast(crate::i18n::fmt(tl!("{app} closed right after it started: {details}"), &[("app", &name), ("details", &e)]), true);
            }
            Err(e) if e == CANCELLED && launcher => self.toast(tl!("Update cancelled"), false),
            // An install's own cancellations end as INSTALL_CANCELLED, so past the
            // download this is a removal called off while it waited for the installer.
            Err(e) if e == CANCELLED && matches!(last, Some(JobPhase::Waiting | JobPhase::Removing)) => {
                self.toast(tl!("Uninstall cancelled"), false);
            }
            Err(e) if e == CANCELLED => self.toast(tl!("Download cancelled"), false),
            Err(e) if e == INSTALL_CANCELLED && kept => {
                self.toast(tl!("Install cancelled. The download is kept for the next try."), false);
            }
            Err(e) if e == INSTALL_CANCELLED => self.toast(tl!("Install cancelled"), false),
            // Windows didn't get permission: said plainly, so nobody thinks the change went in (#66).
            Err(e) if e == PERMISSION_DECLINED => self.toast(tl!("Cancelled: Windows didn't get permission. Nothing was changed."), true),
            // The Replace dialog, or the question about going back, says it all.
            Err(_) if matches!(&self.dialog, Some(Dialog::Replace { app: a, .. } | Dialog::GoBackFallback { app: a, .. }) if *a == app) => {}
            Err(e) => self.toast(e, true),
        }
    }

    /// Toast for a side action that never owned the app's job phase (desktop shortcut, etc.).
    fn on_notice(&mut self, result: Result<String, String>) {
        match result {
            Ok(msg) => self.toast(msg, false),
            Err(e) => self.toast(e, true),
        }
    }

    /// Offers the launcher's own update once per new version, unless automatic updates install it.
    fn on_launcher_update(&mut self, r: Release) -> bool {
        // Whether the launcher can replace itself is only known once an update is found.
        self.caps = self.backend.capabilities();
        let fresh = self.launcher_update.as_ref().is_none_or(|cur| cur.version != r.version);
        self.launcher_update = Some(r.clone());
        let automatic = self.settings.auto_update && self.caps.self_update;
        if fresh && !automatic && self.dialog.is_none() && self.launcher_job.is_none() {
            self.dialog = Some(Dialog::LauncherUpdate(r));
        }
        fresh
    }

    /// One notification per new version of an installed app.
    fn announce_updates(&mut self, host: &mut dyn Host) {
        let mut fresh = Vec::new();
        for e in &self.entries {
            if !self.in_filter(e, Filter::Updates) {
                continue;
            }
            let Some(v) = e.latest_label() else { continue };
            if self.settings.notified.get(e.app.id) != Some(&v) {
                fresh.push((e.app.id, e.app.name, v));
            }
        }
        if fresh.is_empty() {
            return;
        }
        if self.settings.notify {
            let (title, body) = match fresh.as_slice() {
                [(_, name, v)] => {
                    let body: String = tl!("Open Sh*ftAnything to update.").to_string();
                    (crate::i18n::fmt(tl!("{name} {v} is available"), &[("name", name), ("v", v)]), body)
                }
                many => {
                    let body: String = many.iter().map(|(_, n, v)| format!("{n} {v}")).collect::<Vec<_>>().join(", ");
                    (crate::i18n::fmt(tl!("{count} updates are available"), &[("count", &many.len().to_string())]), body)
                }
            };
            host.notify(&title, &body);
        }
        for (id, _, version) in fresh {
            self.settings.notified.insert(id.to_string(), version);
        }
    }

    /// The user closed the window and it went away in the tray. The first time, a notification
    /// says so, with where to find it and how to quit: a window that vanishes with nothing to show
    /// for it looks hung (#45, #215).
    pub fn hidden_to_tray(&mut self, host: &mut dyn Host) {
        if self.settings.tray_hint_shown {
            return;
        }
        self.settings.tray_hint_shown = true;
        host.notify(
            tl!("Sh*ftAnything is still running"),
            tl!("It's in the tray: open it or quit it from the tray icon, or turn this off in the settings."),
        );
    }

    /// When auto-updates are enabled, automatically downloads and installs pending updates.
    pub(crate) fn trigger_auto_updates(&mut self) {
        if !self.caps.manage_apps || !self.settings.auto_update {
            return;
        }
        let to_update: Vec<(String, String)> = self
            .entries
            .iter()
            .filter(|e| self.in_filter(e, Filter::Updates) && e.job.is_none() && !e.ready)
            .filter_map(|e| {
                let v = e.latest_label()?;
                if self.auto_update_attempted.contains(&(e.app.id.to_string(), v.clone())) { None } else { Some((e.app.id.to_string(), v)) }
            })
            .collect();
        if self.settings.updates_batched() && !to_update.is_empty() {
            log::info!("auto-update: queuing {} updates together behind one prompt", to_update.len());
            for (id, version) in &to_update {
                self.auto_update_attempted.insert((id.clone(), version.clone()));
            }
            self.send(Command::InstallAll { apps: to_update.into_iter().map(|(id, _)| id).collect() });
        } else {
            for (id, version) in to_update {
                log::info!("auto-update: queuing update for {id} to {version}");
                self.auto_update_attempted.insert((id.clone(), version));
                self.send(Command::Install { app: id });
            }
        }
        if self.caps.self_update
            && let Some(r) = &self.launcher_update
            && self.launcher_job.is_none()
        {
            let id = artcraft_launcher_core::catalog::LAUNCHER_ID.to_string();
            let v = r.version_label();
            if !self.auto_update_attempted.contains(&(id.clone(), v.clone())) {
                log::info!("auto-update: queuing launcher self-update to {v}");
                self.auto_update_attempted.insert((id, v));
                self.send(Command::UpdateLauncher);
            }
        }
    }

    fn zoom_input(&mut self, ctx: &egui::Context) {
        use egui::gui_zoom::kb_shortcuts;
        let notes_open = matches!(self.dialog, Some(Dialog::Notes(_)));
        let (delta, zoom_in, zoom_out, reset) = ctx.input_mut(|i| {
            let delta = i.zoom_delta();
            let reset = notes_open && i.consume_shortcut(&kb_shortcuts::ZOOM_RESET);
            let zoom_in = notes_open && (i.consume_shortcut(&kb_shortcuts::ZOOM_IN) || i.consume_shortcut(&kb_shortcuts::ZOOM_IN_SECONDARY));
            let zoom_out = notes_open && i.consume_shortcut(&kb_shortcuts::ZOOM_OUT);
            (delta, zoom_in, zoom_out, reset)
        });
        let delta = if delta.is_finite() && delta > 0.0 { delta } else { 1.0 };
        if notes_open {
            let step = match (zoom_in, zoom_out) {
                (true, false) => 0.1,
                (false, true) => -0.1,
                _ => 0.0,
            };
            self.notes_zoom = if reset { 1.0 } else { ((self.notes_zoom + step) * delta).clamp(0.5, 3.0) };
        } else if delta != 1.0 {
            ctx.set_zoom_factor((ctx.zoom_factor() * delta).clamp(0.2, 5.0));
        }
    }

    /// Draws the launcher.
    pub fn ui(&mut self, ui: &mut egui::Ui, host: &mut dyn Host) {
        let ctx = ui.ctx().clone();
        self.begin_ui_frame(&ctx);
        if host.title_bar() == TitleBar::MacOs && ctx.input_mut(|i| i.consume_key(egui::Modifiers::MAC_CMD, egui::Key::M)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        // `effective_lang` only picks a CJK language once the system's font has loaded; install
        // that face now, and draw nothing until the context has switched to it.
        let lang = effective_lang(&self.settings.language);
        if lang.needs_cjk_font() && self.cjk_font != Some(lang) {
            theme::install_fonts(&ctx, Some(lang));
            self.cjk_font = Some(lang);
            self.fonts_ready = false;
        }
        if !self.fonts_ready {
            self.fonts_ready = true;
            ctx.request_repaint();
            // A click cannot have produced an action on this pass (nothing was drawn), but a queued
            // action from an earlier pass must never be lost to the early return.
            self.flush_actions();
            return;
        }
        // Set the current language only after the font gate: a face installed by `set_fonts`
        // becomes active next pass, so drawing with it in the pass that installed it would panic.
        set_current(drawable_lang(&self.settings.language, self.cjk_font));
        self.zoom_input(&ctx);
        if self.applied_theme != Some(self.settings.theme) {
            theme::apply(&ctx, self.settings.theme);
            self.applied_theme = Some(self.settings.theme);
        }
        let now = ctx.input(|i| i.time);
        if now >= self.motion_recheck {
            self.reduce_motion = host.reduce_motion();
            self.motion_recheck = now + motion::RECHECK_EVERY;
        }
        if self.applied_motion != Some(self.reduce_motion) {
            motion::apply(&ctx, self.reduce_motion);
            self.applied_motion = Some(self.reduce_motion);
        }
        self.discord_url = host.discord_url();
        let tokens = Tokens::get(&ctx);
        if self.entries.iter().any(|e| e.job.is_some()) || self.checking {
            ctx.request_repaint_after(Duration::from_millis(50));
        }

        // The bars' separator lines are the hairlines under the header and over the footer.
        egui::Panel::top("header")
            .frame(egui::Frame::new().fill(tokens.bg))
            .exact_size(crate::views::HEADER_H)
            .resizable(false)
            .show(ui, |ui| self.header(ui, host.title_bar()));
        egui::Panel::bottom("footer")
            .frame(egui::Frame::new().fill(tokens.bg).inner_margin(egui::Margin::symmetric(20, 0)))
            .exact_size(crate::views::FOOTER_H)
            .resizable(false)
            .show(ui, |ui| self.footer(ui));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(tokens.bg)).show(ui, |ui| {
            // The Pre-Release channel has its own page; Apps and Fonts belong to Stable.
            if self.nightly.active {
                #[cfg(not(target_arch = "wasm32"))]
                self.fonts.hidden();
                egui::Frame::new().inner_margin(egui::Margin { left: 20, right: 20, top: 18, bottom: 0 }).show(ui, |ui| {
                    ui.add_space(12.0);
                    self.nightly_page(ui);
                });
                return;
            }
            egui::Frame::new().inner_margin(egui::Margin { left: 20, right: 20, top: 18, bottom: 0 }).show(ui, |ui| self.toolbar(ui));
            // The panel keeps its own margins.
            #[cfg(not(target_arch = "wasm32"))]
            if self.page == Page::Fonts {
                self.fonts.ui(ui, &mut self.settings.fonts, lang.code());
                return;
            }
            #[cfg(not(target_arch = "wasm32"))]
            self.fonts.hidden();
            if self.page == Page::Kits {
                self.kits_page(ui);
                return;
            }
            if self.page == Page::Shifter {
                self.shifter_page(ui);
                return;
            }
            if matches!(self.page, Page::Catalog | Page::Favorites) {
                self.curated_page(ui);
                return;
            }
            ui.add_space(18.0);
            egui::Frame::new().inner_margin(egui::Margin::symmetric(20, 0)).show(ui, |ui| self.apps_page(ui));
        });
        self.curated_details(&ctx);
        self.details_drawer(&ctx);
        self.dialogs(&ctx, host);
        self.automation_dialog(&ctx, host);
        self.nightly_consent_modal(&ctx);
        self.flush_actions();
        self.draw_toasts(&ctx);
        if host.title_bar() == TitleBar::Custom {
            crate::widgets::window_edges(&ctx);
        }
    }

    /// The Craft App Suite as cards or a table, below the toolbar.
    fn apps_page(&mut self, ui: &mut egui::Ui) {
        let tokens = Tokens::get(ui.ctx());
        let ids: Vec<_> = self
            .visible_ids()
            .into_iter()
            .filter(|id| {
                self.entries.iter().any(|entry| {
                    entry.app.id == *id
                        && (!self.caps.manage_apps || entry.installed.is_some() || entry.job.is_some() || entry.paused.is_some() || entry.ready)
                })
            })
            .collect();
        // The table is wider than a narrow window: let it scroll sideways too.
        let scroll = match self.settings.view {
            ViewMode::Grid => egui::ScrollArea::vertical(),
            ViewMode::Table => egui::ScrollArea::both(),
        };
        scroll.auto_shrink(false).show(ui, |ui| {
            // Escape must run even when search/filter leaves no rows (grid/table skipped).
            self.clear_pin_drag_on_escape(ui);
            if ids.is_empty() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    crate::widgets::hud(ui, tl!("No apps match"), tokens.muted);
                });
            } else {
                match self.settings.view {
                    ViewMode::Grid => self.grid(ui, &ids),
                    ViewMode::Table => self.table(ui, &ids),
                }
            }
            ui.add_space(16.0);
            // The drop targets have seen this frame's pointer: a released drag ends here.
            if !ui.input(|i| i.pointer.primary_down()) {
                self.pin_dragging = None;
            }
        });
    }

    /// The page the window shows.
    pub fn page(&self) -> Page {
        self.page
    }

    pub fn set_page(&mut self, page: Page) {
        self.page = if cfg!(target_arch = "wasm32") { Page::Apps } else { page };
    }

    /// Builds the Fonts page from `options` instead of the user's fonts and font store (tests).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn use_font_options(&mut self, options: craft_font_manager::Options) {
        self.fonts = crate::fonts::FontsTab::with_options(options);
    }

    /// The Fonts page's panel, once the page has shown.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn fonts_panel(&self) -> Option<&craft_font_manager::FontsPanel> {
        self.fonts.panel()
    }

    /// Test hook for the filtered/sorted catalog ids currently shown.
    pub fn visible_ids_for_test(&self) -> Vec<&'static str> {
        self.visible_ids()
    }

    /// Test hook: start a pin drag as if the grip had just been grabbed (stores a restore snapshot).
    pub fn begin_pin_drag_for_test(&mut self, id: &str) {
        self.pin_dragging = Some((id.to_string(), self.settings.pinned.clone()));
    }

    /// Test hook: whether a pin reorder drag is in progress.
    pub fn pin_dragging_for_test(&self) -> bool {
        self.pin_dragging.is_some()
    }

    /// Test hook: set the toolbar search string without driving the text field.
    pub fn set_search_for_test(&mut self, needle: &str) {
        self.search = needle.to_string();
    }

    /// Test hook: adds a card for an app the catalog does not list (the tests' example app, #172),
    /// at `index` in the list (past the end puts it last). Does nothing if the card is already there.
    /// The launcher itself never calls it.
    #[doc(hidden)]
    pub fn add_entry_for_test(&mut self, app: &'static artcraft_launcher_core::CraftApp, index: usize) {
        if !self.entries.iter().any(|entry| entry.app.id == app.id) {
            self.entries.insert(index.min(self.entries.len()), AppEntry::new(app));
        }
    }

    /// The ids to show, filtered and sorted. Pinned apps stay first in the user's pin order;
    /// the active sort (and the grid's installed / not-installed split) applies only to the rest.
    pub(crate) fn visible_ids(&self) -> Vec<&'static str> {
        let needle = self.search.trim().to_lowercase();
        let mut list: Vec<(usize, &AppEntry)> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                self.in_filter(e, self.settings.filter)
                    && !(self.settings.hide_community_apps && e.app.kind == artcraft_launcher_core::catalog::AppKind::Community)
                    && self.platform.is_none_or(|p| e.app.runs_on(p.os))
                    && (needle.is_empty() || e.app.name.to_lowercase().contains(&needle) || e.app.tagline.to_lowercase().contains(&needle))
            })
            .collect();
        let platform = self.platform;
        let manage = self.caps.manage_apps;
        // The grid offers its own few orders (`views::grid_sort_now`); the table sorts by its columns.
        let grid = self.settings.view == ViewMode::Grid;
        let (sort, desc) = if grid { crate::views::grid_sort_now(&self.settings) } else { (self.settings.sort, self.settings.sort_descending) };
        let dir = |o: std::cmp::Ordering| if desc { o.reverse() } else { o };
        // Empty cells (not installed, no release) go last whichever way the column sorts.
        let opt = |a: Option<std::cmp::Ordering>, a_some: bool, b_some: bool| match (a_some, b_some) {
            (true, true) => dir(a.unwrap_or(std::cmp::Ordering::Equal)),
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => std::cmp::Ordering::Equal,
        };
        let installed = |e: &AppEntry| e.installed.as_ref().and_then(|i| i.version.clone());
        let latest = |e: &AppEntry| e.release().and_then(|r| r.version.clone());
        let (mut pinned, mut rest) = list.into_iter().partition::<Vec<_>, _>(|(_, e)| self.settings.is_pinned(e.app.id));
        // Keep the user's pin order, skipping ids that are not in the filtered set.
        pinned.sort_by_key(|(_, e)| self.settings.pinned.iter().position(|p| p == e.app.id).unwrap_or(usize::MAX));
        rest.sort_by(|(ia, a), (ib, b)| {
            let ord = match sort {
                SortKey::Suite => dir(ia.cmp(ib)),
                SortKey::Name => dir(a.app.name.cmp(b.app.name)),
                SortKey::Status => {
                    dir(crate::model::status_rank(&a.status(platform, manage)).cmp(&crate::model::status_rank(&b.status(platform, manage))))
                }
                SortKey::Installed => {
                    let (x, y) = (installed(a), installed(b));
                    opt(x.as_ref().zip(y.as_ref()).map(|(x, y)| x.cmp_precedence(y)), x.is_some(), y.is_some())
                }
                SortKey::Latest => {
                    let (x, y) = (latest(a), latest(b));
                    opt(x.as_ref().zip(y.as_ref()).map(|(x, y)| x.cmp_precedence(y)), x.is_some(), y.is_some())
                }
                SortKey::Frequent => {
                    let opened = |e: &AppEntry| self.settings.launches.get(e.app.id).copied().unwrap_or(0);
                    dir(opened(a).cmp(&opened(b)))
                }
                SortKey::Released => {
                    let at = |e: &AppEntry| e.release().and_then(|r| r.published_at);
                    let (x, y) = (at(a), at(b));
                    opt(x.zip(y).map(|(x, y)| x.cmp(&y)), x.is_some(), y.is_some())
                }
            };
            // Ties keep suite order.
            ord.then(ia.cmp(ib))
        });
        // The grid shows installed apps first among the unpinned set, then the rest under
        // "Not installed" (the sort holds within each group; the sort is stable).
        if grid {
            rest.sort_by_key(|(_, e)| !e.status(platform, manage).is_installed());
        }
        list = pinned;
        list.append(&mut rest);
        list.into_iter().map(|(_, e)| e.app.id).collect()
    }

    /// Opens an app with its launch flags, and counts it for "Frequently used".
    pub(crate) fn launch_app(&mut self, id: &str) {
        self.act(UiAction::Launch(id.to_string()));
    }

    /// Whether the app on screen under `id` is installed on this computer.
    pub(crate) fn is_installed(&self, id: &str) -> bool {
        self.entry(id).is_some_and(|e| e.status(self.platform, self.caps.manage_apps).is_installed())
    }

    /// The services behind the releases on screen right now. `None` until something has loaded.
    pub(crate) fn sources_label(&self) -> Option<String> {
        use artcraft_launcher_core::protocol::Origin;
        let mut api = false;
        let mut github = false;
        let mut tdf = false;
        let mut zotero = false;
        let mut blender = false;
        let mut gimp = false;
        let mut krita = false;
        let mut videolan = false;
        let mut inkscape = false;
        let mut kdenlive = false;
        let mut sourceforge = false;
        let mut wireshark = false;
        let mut iterm2 = false;
        let mut itsycal = false;
        let mut signal = false;
        let mut mozilla = false;
        let mut element = false;
        for e in &self.entries {
            if matches!(e.latest, Some(LatestRelease::Found(_) | LatestRelease::None)) {
                match e.origin {
                    Some(Origin::ArtCraftApi) => api = true,
                    Some(Origin::GitHub) => github = true,
                    Some(Origin::TheDocumentFoundation) => tdf = true,
                    Some(Origin::Zotero) => zotero = true,
                    Some(Origin::Blender) => blender = true,
                    Some(Origin::Gimp) => gimp = true,
                    Some(Origin::Krita) => krita = true,
                    Some(Origin::VideoLan) => videolan = true,
                    Some(Origin::Inkscape) => inkscape = true,
                    Some(Origin::Kdenlive | Origin::Kde) => kdenlive = true,
                    Some(Origin::SourceForge) => sourceforge = true,
                    Some(Origin::Wireshark) => wireshark = true,
                    Some(Origin::ITerm2) => iterm2 = true,
                    Some(Origin::Itsycal) => itsycal = true,
                    Some(Origin::Signal) => signal = true,
                    Some(Origin::Mozilla) => mozilla = true,
                    Some(Origin::Element) => element = true,
                    None => {}
                }
            }
        }
        [
            (api, Origin::ArtCraftApi),
            (github, Origin::GitHub),
            (tdf, Origin::TheDocumentFoundation),
            (zotero, Origin::Zotero),
            (blender, Origin::Blender),
            (gimp, Origin::Gimp),
            (krita, Origin::Krita),
            (videolan, Origin::VideoLan),
            (inkscape, Origin::Inkscape),
            (kdenlive, Origin::Kdenlive),
            (sourceforge, Origin::SourceForge),
            (wireshark, Origin::Wireshark),
            (iterm2, Origin::ITerm2),
            (itsycal, Origin::Itsycal),
            (signal, Origin::Signal),
            (mozilla, Origin::Mozilla),
            (element, Origin::Element),
        ]
        .into_iter()
        .filter(|&(present, _)| present)
        .map(|(_, origin)| origin.label().to_string())
        .reduce(|first, next| crate::i18n::fmt(tl!("{a} and {b}"), &[("a", &first), ("b", &next)]))
    }

    pub(crate) fn count(&self, filter: Filter) -> usize {
        self.entries.iter().filter(|e| self.in_filter(e, filter)).count()
    }

    /// Whether `entry` belongs in `filter`. Hidden apps stay out of every list except Hidden.
    pub(crate) fn in_filter(&self, entry: &AppEntry, filter: Filter) -> bool {
        let hidden = self.settings.hidden.contains(entry.app.id);
        let status = entry.status(self.platform, self.caps.manage_apps);
        match filter {
            Filter::Hidden => hidden,
            Filter::All => !hidden,
            Filter::Installed => !hidden && status.is_installed(),
            Filter::Updates => !hidden && status == AppStatus::UpdateAvailable,
            Filter::NotInstalled => !hidden && !status.is_installed(),
        }
    }

    /// Draws the toasts and dismisses a clicked one. Drains messages queued since the last drawing
    /// pass, starting each expiry on this pass, keeps at most four (dropping the oldest), removes
    /// expired ones, and asks for another frame while any remain; call it once per visible frame.
    fn draw_toasts(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        // Logic may have queued these while no UI ran, with an old input time. They start their
        // countdown only now, on the first pass that can actually show them.
        for (text, error) in std::mem::take(&mut self.pending_toasts) {
            self.toasts.push(Toast { text, error, until: now + if error { 8.0 } else { 4.5 } });
            if self.toasts.len() > 4 {
                self.toasts.remove(0);
            }
        }
        self.toasts.retain(|t| t.until > now);
        if self.toasts.is_empty() {
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(250));
        let t = Tokens::get(ctx);
        let anchor = egui::vec2(-20.0, -(crate::views::FOOTER_H + 12.0));
        egui::Area::new(egui::Id::unique("toasts"))
            .role(egui::Role::Alert)
            .anchor(egui::Align2::RIGHT_BOTTOM, anchor)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_max_width(380.0);
                let mut dismiss = None;
                for (i, toast) in self.toasts.iter().enumerate() {
                    let accent = if toast.error { t.bad } else { t.good };
                    let r = egui::Frame::new()
                        .fill(t.bg)
                        .stroke(egui::Stroke::new(1.0, t.line_strong))
                        .shadow(theme::shadow(&t))
                        .inner_margin(egui::Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (rect, _) = ui.allocate_exact_size(egui::vec2(6.0, 6.0), egui::Sense::hover());
                                ui.painter().rect_filled(rect, egui::CornerRadius::ZERO, accent);
                                ui.add(egui::Label::new(egui::RichText::new(crate::i18n::msg(&toast.text)).color(t.ink)).wrap());
                            });
                        });
                    if r.response.interact(egui::Sense::click()).clicked() {
                        dismiss = Some(i);
                    }
                    ui.add_space(6.0);
                }
                if let Some(i) = dismiss {
                    self.toasts.remove(i);
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use egui_kittest::Harness;

    use super::*;

    struct NoHost;
    impl Host for NoHost {}

    /// A backend that records commands and has no jobs, pictures or events.
    struct Recorder {
        sent: Rc<RefCell<Vec<Command>>>,
    }

    impl Backend for Recorder {
        /// Records the command so the test can assert what crossed the UI boundary.
        fn send(&mut self, command: Command) {
            self.sent.borrow_mut().push(command);
        }
        /// Always empty: the recorder has no events, jobs or pictures.
        fn poll(&mut self) -> Vec<Event> {
            Vec::new()
        }
        /// No install management, a neutral reveal label and no self-update, so UI paths needing them
        /// stay off.
        fn capabilities(&self) -> Capabilities {
            Capabilities { manage_apps: false, reveal_label: "Show", self_update: false, desktop_shortcuts: false }
        }
        /// Reports no platform, so the UI offers no OS-specific package format.
        fn platform(&self) -> Option<Platform> {
            None
        }
        /// A fixed zero clock; tests that need time drive their own backend.
        fn now(&self) -> i64 {
            0
        }
    }

    /// A UI and the context its fonts, theme and image loaders were installed into.
    fn launcher() -> (LauncherUi, Rc<RefCell<Vec<Command>>>, egui::Context) {
        let sent = Rc::new(RefCell::new(Vec::new()));
        let backend = Recorder { sent: sent.clone() };
        // A fixed language keeps `effective_lang` away from the machine's locale.
        let settings = Settings { language: "en".into(), notify: false, ..Settings::default() };
        let ctx = egui::Context::default();
        (LauncherUi::new(&ctx, Box::new(backend), settings), sent, ctx)
    }

    /// One `run_ui` pass at a chosen input time, exactly like the native shell's callback order.
    fn frame(launcher: &mut LauncherUi, ctx: &egui::Context, time: f64) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1180.0, 900.0))),
            time: Some(time),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| launcher.ui(ui, &mut NoHost));
        // This logic-only harness has no renderer to receive texture uploads.
        output.textures_delta.clear();
    }

    /// Counts the `Install` commands in `sent`, ignoring every other command.
    fn installs(sent: &RefCell<Vec<Command>>) -> usize {
        sent.borrow().iter().filter(|command| matches!(command, Command::Install { .. })).count()
    }

    #[test]
    fn catalog_event_adds_entries_in_suite_order_and_keeps_current_state() {
        let (mut ui, sent, _) = launcher();
        let id = ui.entries[0].app.id;
        ui.entries[0].detected = true;
        ui.entries.pop();
        ui.entries.reverse();
        assert!(ui.handle(Event::CatalogUpdated));
        assert_eq!(
            ui.entries.iter().map(|e| e.app.id).collect::<Vec<_>>(),
            artcraft_launcher_core::hosted_catalog::apps().iter().map(|a| a.id).collect::<Vec<_>>()
        );
        assert!(ui.entry(id).unwrap().detected);
        assert_eq!(sent.borrow().as_slice(), &[Command::Detect]);
    }

    /// The last screen order sent to the backend for its download queue.
    fn last_order(sent: &RefCell<Vec<Command>>) -> Option<Vec<String>> {
        sent.borrow().iter().rev().find_map(|command| match command {
            Command::DownloadOrder(order) => Some(order.clone()),
            _ => None,
        })
    }

    #[test]
    /// Hidden apps are left out of the download order, so the backend puts them after the apps on
    /// screen, in suite order.
    fn the_download_order_leaves_out_hidden_apps() {
        let (mut launcher, sent, _ctx) = launcher();
        launcher.settings.hidden.extend(["wordcraft".to_string(), "filmcraft".to_string()]);
        launcher.configure();
        let order = last_order(&sent).expect("an order is sent");
        assert_eq!(order, launcher.visible_ids());
        assert_eq!(order.len(), launcher.entries.len() - 2);
        assert!(!order.iter().any(|id| id == "wordcraft" || id == "filmcraft"), "{order:?}");
    }

    #[test]
    /// Apps a search hides are left out of the download order, and come back once it is cleared.
    fn the_download_order_follows_the_search() {
        let (mut launcher, sent, _ctx) = launcher();
        launcher.search = "photocraft".into();
        launcher.configure();
        assert_eq!(last_order(&sent).expect("an order is sent"), ["photocraft"]);
        launcher.search.clear();
        launcher.configure();
        assert_eq!(last_order(&sent).expect("an order is sent"), launcher.visible_ids());
        assert_eq!(launcher.visible_ids().len(), launcher.entries.len());
    }

    #[test]
    /// The number of downloads allowed at once reaches the backend, and settings saved before it
    /// existed allow one.
    fn simultaneous_downloads_reach_the_backend() {
        let old: Settings = serde_json::from_str(r#"{"prereleases":true}"#).unwrap();
        assert_eq!(old.simultaneous_downloads, 1);
        let (mut launcher, sent, _ctx) = launcher();
        launcher.settings.simultaneous_downloads = 3;
        launcher.configure();
        let configured = sent.borrow().iter().rev().find_map(|command| match command {
            Command::Configure(options) => Some(options.simultaneous_downloads),
            _ => None,
        });
        assert_eq!(configured, Some(3));
        launcher.settings.simultaneous_downloads = 0;
        launcher.configure();
        let configured = sent.borrow().iter().rev().find_map(|command| match command {
            Command::Configure(options) => Some(options.simultaneous_downloads),
            _ => None,
        });
        assert_eq!(configured, Some(0), "no limit is sent as 0");
    }

    /// A CJK preference is drawable only while that language's own face is installed: having the
    /// system font cached, or another script's face installed, is not enough.
    #[test]
    fn a_cjk_language_is_drawn_only_with_its_own_installed_face() {
        use crate::i18n::Lang;
        assert_eq!(drawable_lang("zh-CN", None), Lang::EN);
        assert_eq!(drawable_lang("zh-CN", Some(Lang::ZH_CN)), Lang::ZH_CN);
        assert_eq!(drawable_lang("zh-CN", Some(Lang::JA)), Lang::EN);
        assert_eq!(drawable_lang("ja", Some(Lang::ZH_CN)), Lang::EN);
        assert_eq!(drawable_lang("ja", Some(Lang::JA)), Lang::JA);
        assert_eq!(drawable_lang("fr", Some(Lang::ZH_CN)), Lang::FR);
    }

    #[test]
    /// Two controls queueing the same command in one pass are two gestures and must both reach the
    /// backend.
    fn two_distinct_intents_with_the_same_command_are_both_delivered() {
        let (mut launcher, sent, _ctx) = launcher();
        launcher.frame = Some(1);
        // Two different controls in one pass can ask for the same command (the card's Update and
        // the banner's Update, say). Their payload is equal, but they are not one gesture.
        launcher.act_command(Command::Install { app: "photocraft".into() });
        launcher.act_command(Command::Install { app: "photocraft".into() });
        launcher.flush_actions();
        assert_eq!(installs(&sent), 2, "both intents must reach the backend: {:?}", sent.borrow());
    }

    #[test]
    /// A later pass within one visible frame may add genuinely different actions without losing the
    /// earlier one.
    fn distinct_actions_in_a_later_pass_are_both_delivered() {
        let (mut launcher, sent, _ctx) = launcher();
        launcher.frame = Some(1);
        launcher.act_command(Command::Install { app: "photocraft".into() });
        launcher.flush_actions();
        // A second pass that finds two genuinely different actions must not lose either.
        launcher.act_command(Command::Install { app: "filmcraft".into() });
        launcher.act_command(Command::Cancel { app: "lightcraft".into() });
        launcher.flush_actions();
        assert_eq!(
            *sent.borrow(),
            [
                Command::Install { app: "photocraft".into() },
                Command::Install { app: "filmcraft".into() },
                Command::Cancel { app: "lightcraft".into() },
            ]
        );
    }

    #[test]
    /// A discarded second pass over the same gesture sends nothing, while the next visible frame
    /// accepts it again.
    fn a_repeated_pass_sends_nothing_but_a_new_frame_sends_again() {
        let (mut launcher, sent, _ctx) = launcher();
        launcher.frame = Some(1);
        launcher.act_command(Command::Install { app: "photocraft".into() });
        launcher.flush_actions();
        // The discarded second pass redraws the same clicked widget.
        launcher.act_command(Command::Install { app: "photocraft".into() });
        launcher.flush_actions();
        assert_eq!(installs(&sent), 1, "a second pass over the same gesture must not repeat it: {:?}", sent.borrow());
        // The next visible frame is a new gesture.
        launcher.frame = Some(2);
        launcher.flushed.clear();
        launcher.act_command(Command::Install { app: "photocraft".into() });
        launcher.flush_actions();
        assert_eq!(installs(&sent), 2, "the next frame must accept the action again: {:?}", sent.borrow());
    }

    #[test]
    /// A launch increments the persisted counter and sends one `Launch` per visible frame, not per
    /// pass.
    fn a_launch_count_is_incremented_once_per_visible_frame() {
        let (mut launcher, sent, _ctx) = launcher();
        launcher.frame = Some(1);
        launcher.act(UiAction::Launch("photocraft".into()));
        launcher.flush_actions();
        launcher.act(UiAction::Launch("photocraft".into()));
        launcher.flush_actions();
        assert_eq!(launcher.settings.launches.get("photocraft"), Some(&1));
        let launches = sent.borrow().iter().filter(|command| matches!(command, Command::Launch { .. })).count();
        assert_eq!(launches, 1, "one gesture, one launch command: {:?}", sent.borrow());
    }

    #[test]
    /// The font-gate pass flushes an action queued before it exactly once, and the following pass
    /// does not repeat it.
    fn a_pending_action_survives_the_fonts_ready_early_return_exactly_once() {
        let (mut launcher, sent, ctx) = launcher();
        // `new` installed the fonts but the first pass cannot draw with them yet.
        assert!(!launcher.fonts_ready);
        launcher.act_command(Command::Install { app: "photocraft".into() });
        frame(&mut launcher, &ctx, 0.0);
        assert_eq!(installs(&sent), 1, "the early return must flush what was already pending: {:?}", sent.borrow());
        frame(&mut launcher, &ctx, 0.25);
        assert_eq!(installs(&sent), 1, "the following pass must not repeat it: {:?}", sent.borrow());
    }

    #[test]
    /// A toast raised through the UI is queued once even when the same visible frame is drawn twice.
    fn a_ui_toast_is_shown_once_across_passes() {
        let (mut launcher, _sent, _ctx) = launcher();
        launcher.frame = Some(1);
        launcher.toast_from_ui("Finished", false);
        launcher.flush_actions();
        launcher.toast_from_ui("Finished", false);
        launcher.flush_actions();
        assert_eq!(launcher.pending_toasts.len(), 1, "a repeated pass must not queue the toast twice");
    }

    #[test]
    /// A toast made while no UI ran starts its expiry on the first pass that draws it, not at the
    /// older logic time.
    fn a_hidden_result_gets_its_expiry_from_the_pass_that_shows_it() {
        let (mut launcher, _sent, ctx) = launcher();
        // The fonts gate pass draws nothing and shows no toast.
        frame(&mut launcher, &ctx, 0.0);
        // A job finished while the window was hidden, when `logic`'s input time was old (0).
        launcher.toast("PhotoCraft updated", false);
        frame(&mut launcher, &ctx, 1000.0);
        let toast = launcher.toasts.first().expect("the first drawing pass shows the pending toast");
        assert_eq!(toast.until, 1004.5, "expiry must be relative to the drawing pass, not the old logic time");
        // Past the stale (0 + 4.5) deadline this would already be gone; it is still fresh at 1000.
        frame(&mut launcher, &ctx, 1004.6);
        assert!(launcher.toasts.is_empty(), "the toast goes at its real expiry");
    }

    #[test]
    /// Moving to a new window preserves a queued toast that has not yet been shown.
    fn attaching_a_window_keeps_messages_still_waiting_to_be_shown() {
        let (mut launcher, _sent, ctx) = launcher();
        launcher.toast("PhotoCraft updated", false);
        launcher.attach(&ctx);
        assert_eq!(launcher.pending_toasts.len(), 1, "a message from logic is not tied to the old window");
    }

    #[test]
    /// A sent request does not prove that a window appeared.
    fn a_launch_request_stays_a_request() {
        let (mut launcher, _sent, _ctx) = launcher();
        let id = launcher.entries[0].app.id.to_string();
        let message = "Launch request accepted";
        launcher.handle(Event::JobFinished { app: id.clone(), result: Ok(message.into()) });
        assert!(launcher.pending_toasts.iter().any(|(text, error)| text == message && !error));
        assert!(launcher.automation_results[&format!("app:{id}")].contains(message));
    }

    #[test]
    /// Synthetic service event, authored here: the returned address must reach the user.
    fn a_service_launch_keeps_its_address_and_windowless_status() {
        let (mut launcher, _sent, _ctx) = launcher();
        let message = "Memos is running without a window and answers on 127.0.0.1:5230";
        launcher.handle(Event::JobFinished { app: "memos".into(), result: Ok(message.into()) });
        assert!(launcher.pending_toasts.iter().any(|(text, error)| text == message && !error), "{:?}", launcher.pending_toasts);
        assert!(launcher.automation_results["app:memos"].contains(message));
    }

    #[test]
    /// A launch that died during the startup watch says it failed to open, with the app's
    /// own last words, instead of a success (#289).
    fn a_launch_that_dies_at_startup_says_it_failed_to_open() {
        let (mut launcher, _sent, _ctx) = launcher();
        let name = launcher.entries[0].app.name.to_string();
        let id = launcher.entries[0].app.id.to_string();
        let error = format!("Couldn't open {name}: it closed right after it started (exit code 1). It said:\nFATAL:sandbox");
        launcher.handle(Event::JobFinished { app: id, result: Err(error) });
        let texts: Vec<String> = launcher.pending_toasts.iter().map(|(text, error)| format!("{error}:{text}")).collect();
        assert!(texts.iter().any(|text| text.contains(&format!("{name} closed right after it started"))), "{texts:?}");
        assert!(texts.iter().any(|text| text.contains("FATAL:sandbox")), "{texts:?}");
        assert!(texts.iter().all(|text| text.starts_with("true:")), "{texts:?}");
    }

    /// A UI driven through the real toolbar → Settings → language picker path, with the test-only
    /// font seam, so the selected frame and the single font-gate pass can be inspected exactly.
    fn cjk_picker_harness() -> Harness<'static, Option<LauncherUi>> {
        picker_harness("en", 1180.0)
    }

    fn picker_harness(language: &str, width: f32) -> Harness<'static, Option<LauncherUi>> {
        picker_with_settings(Settings { language: language.into(), notify: false, ..Settings::default() }, width).0
    }

    fn picker_with_settings(settings: Settings, width: f32) -> (Harness<'static, Option<LauncherUi>>, Rc<RefCell<Vec<Command>>>) {
        let sent = Rc::new(RefCell::new(Vec::new()));
        let mut backend = Some(Recorder { sent: sent.clone() });
        let harness = Harness::builder().with_size(egui::vec2(width, 900.0)).with_theme(egui::Theme::Dark).build_ui_state(
            move |ui, state: &mut Option<LauncherUi>| {
                if state.is_none()
                    && let Some(backend) = backend.take()
                {
                    *state = Some(LauncherUi::new(ui.ctx(), Box::new(backend), settings.clone()));
                }
                if let Some(launcher) = state.as_mut() {
                    launcher.logic(&ui.ctx().clone(), &mut NoHost);
                    // The strict policy covers drawing passes only: translation is what asks the
                    // fonts for glyphs. Logic may set the current language ahead of the gate, but
                    // it draws nothing.
                    let _strict = crate::i18n::StrictCjkDrawing::on(launcher.cjk_font);
                    launcher.ui(ui, &mut NoHost);
                }
            },
            None,
        );
        (harness, sent)
    }

    #[test]
    fn expanded_catalog_categories_remain_reachable_by_keyboard() {
        use egui_kittest::kittest::Queryable;
        let mut h = picker_harness("en", 1440.0);
        h.run_steps(4);
        h.get_by_label_contains("Education and science").scroll_to_me();
        h.run_steps(4);
        let category = h.get_by_label_contains("Education and science");
        assert!(category.rect().top() >= 110.0 && category.rect().bottom() < 860.0);
        category.focus();
        h.run_steps(2);
        h.key_press(egui::Key::Space);
        h.run_steps(4);
        h.get_by_label("Stellarium");
        assert!(h.query_by_label("PhotoCraft").is_none());
        h.check_accessibility();
    }

    #[test]
    fn curated_install_distinguishes_explicit_incompatibility_from_missing_recipes() {
        use egui_kittest::kittest::{NodeT, Queryable};
        for language in ["en", "it"] {
            for (query, expected) in [
                ("Timeshift", if language == "it" { "Non supportato su questo dispositivo" } else { "Not supported on this device" }),
                ("Handy", if language == "it" { "Ricetta da integrare" } else { "Recipe to integrate" }),
                ("Meetily", if language == "it" { "Ricetta da integrare" } else { "Recipe to integrate" }),
                ("Plane Community", "Self-hosted"),
            ] {
                let mut h = picker_harness(language, 1440.0);
                h.run_steps(3);
                h.state_mut().as_mut().unwrap().platform =
                    Some(Platform { os: artcraft_launcher_core::Os::MacOs, arch: artcraft_launcher_core::Arch::X64 });
                let search = if language == "it" { "Cerca app, categoria o alternativa" } else { "Search apps" };
                h.get_by_label(search).focus();
                h.run_steps(2);
                h.get_by_label(search).type_text(query);
                h.run_steps(3);
                assert!(
                    h.query_all_by_label_contains(expected).any(|node| node.accesskit_node().is_disabled()),
                    "unavailable action must be disabled: {query} {language}"
                );
                assert!(h.query_by_label("Manage app").is_none());
                h.check_accessibility();
                if let Some(dir) = std::env::var_os("SHIFTANYTHING_SCREENSHOTS") {
                    h.render().unwrap().save(std::path::Path::new(&dir).join(format!("install-state-{query}-{language}.png"))).unwrap();
                }
            }
        }
    }

    #[test]
    fn curated_catalog_navigation_and_filters_are_accessible() {
        use egui_kittest::kittest::Queryable;
        let mut h = cjk_picker_harness();
        h.run_steps(5);
        h.get_by_label("Catalog");
        h.get_by_label("My apps");
        assert!(h.query_all_by_label("Fonts").next().is_none());
        h.get_by_label("SH*FTER");
        h.get_by_label("Settings");
        assert!(
            h.get_by_label_contains("Image editing").rect().min.y >= h.get_by_label("PhotoCraft").rect().max.y,
            "card description must be below its title"
        );
        h.get_by_label_contains("Install uses v0.23.1");
        h.check_accessibility();
        assert!(h.query_all_by_label("PromptiCraft").next().is_none());
        assert!(h.query_all_by_label("EyeCraft").next().is_none());
        assert!(h.query_all_by_label("OneshotAnything").next().is_none());
        h.get_by_label("Advanced").click_accesskit();
        h.run_steps(3);
        assert_eq!(h.state().as_ref().unwrap().curated.level, "avanz");
        h.get_by_label("Reset filters").click_accesskit();
        h.run_steps(3);
        assert!(h.state().as_ref().unwrap().curated.level.is_empty());
        if let Some(dir) = std::env::var_os("SHIFTANYTHING_SCREENSHOTS") {
            h.render().unwrap().save(std::path::Path::new(&dir).join("catalog.png")).unwrap();
            println!("Accessibility checked: Catalog, My apps, sh*fter, Settings, Advanced, Reset filters; deferred products absent");
        }
        h.get_by_label("Show apps as a table").click_accesskit();
        h.run_steps(3);
        h.get_by_label("Name");
        h.get_by_label("App details · PhotoCraft");
        assert!(h.query_by_label("PhotoCraft preview").is_none(), "table uses rows, not full preview cards");
        if let Some(dir) = std::env::var_os("SHIFTANYTHING_SCREENSHOTS") {
            h.render().unwrap().save(std::path::Path::new(&dir).join("catalog-table-en.png")).unwrap();
        }
    }

    #[test]
    fn shifter_profiles_require_explicit_selection_and_manual_mode_never_invents_coverage() {
        use egui_kittest::kittest::Queryable;
        for language in ["en", "it"] {
            let paid = if language == "it" { "Software a pagamento" } else { "Paid software" };
            let mut h = picker_harness(language, 1440.0);
            h.run_steps(5);
            assert!(h.query_all_by_label(if language == "it" { "Font" } else { "Fonts" }).next().is_none());
            let apps = h.get_by_label(if language == "it" { "Le mie app" } else { "My apps" }).rect();
            let shifter = h.get_by_label("SH*FTER").rect();
            assert!(apps.right() <= shifter.left(), "sh*fter follows My apps");
            h.get_by_label("SH*FTER").focus();
            h.run_steps(2);
            h.key_press(egui::Key::Space);
            h.run_steps(4);
            h.get_by_role_and_label(egui::accesskit::Role::TextInput, paid).click();
            h.run_steps(3);
            h.get_by_label("Adobe Photoshop").click_accesskit();
            h.run_steps(4);
            h.get_by_label(if language == "it" { "Copertura documentata" } else { "Documented coverage" });
            let feature = if language == "it" { "Riempimento generativo integrato" } else { "Built-in Generative Fill" };
            h.get_by_label(&format!("{} · {feature}", if language == "it" { "Indispensabile" } else { "Required" })).click_accesskit();
            h.run_steps(3);
            assert!(
                h.query_all_by_label_contains(if language == "it" { "Indispensabile non confermata" } else { "Required feature not confirmed" })
                    .next()
                    .is_some()
            );
            let details = h.get_by_label(if language == "it" { "Vedi scheda · PhotoCraft" } else { "App details · PhotoCraft" }).rect();
            let functions = h.get_by_label(feature).rect();
            assert!(
                functions.right() < details.left() && details.right() <= 1440.0 && details.bottom() <= 900.0,
                "functions stay on the left and result actions inside the reference viewport"
            );
            let screenshot = |h: &mut egui_kittest::Harness<'_, _>, name: &str| {
                if let Some(dir) = std::env::var_os("SHIFTANYTHING_SCREENSHOTS") {
                    h.render().unwrap().save(std::path::Path::new(&dir).join(format!("{name}-{language}.png"))).unwrap();
                }
            };
            screenshot(&mut h, "shifter");
            h.get_by_label(if language == "it" { "Fonti · PhotoCraft" } else { "Sources · PhotoCraft" }).click_accesskit();
            h.run_steps(3);
            assert!(h.query_all_by_label(if language == "it" { "Parziale" } else { "Partial" }).next().is_some());
            screenshot(&mut h, "shifter-sources");
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
            assert!(h.state().as_ref().unwrap().comparison.sources.is_none());
            h.get_by_role_and_label(egui::accesskit::Role::TextInput, paid).click();
            h.get_by_role_and_label(egui::accesskit::Role::TextInput, paid).type_text("A new product");
            h.run_steps(3);
            // Typing does not replace the explicitly selected evidence profile.
            assert!(h.query_all_by_label("Adobe Photoshop").next().is_some());
            h.get_by_label(if language == "it" { "Confronta manualmente" } else { "Compare manually" }).click_accesskit();
            h.run_steps(3);
            h.get_by_label(if language == "it" {
                "Confronto manuale. Riusa funzioni documentate o aggiungi le tue."
            } else {
                "Manual comparison. Reuse documented features or add your own."
            });
            let (add_feature, add, empty, reuse, search) = if language == "it" {
                (
                    "Aggiungi una funzione",
                    "Aggiungi",
                    "Nessuna alternativa con supporto completo documentato per almeno una delle funzioni selezionate.",
                    "Riusa una funzione documentata",
                    "Cerca app, categoria o alternativa",
                )
            } else {
                (
                    "Add a feature",
                    "Add",
                    "No alternatives have documented full support for any selected feature.",
                    "Reuse a documented feature",
                    "Search apps",
                )
            };
            h.get_by_role_and_label(egui::accesskit::Role::TextInput, add_feature).click();
            h.get_by_role_and_label(egui::accesskit::Role::TextInput, add_feature).type_text("Fixture feature");
            h.run_steps(3);
            h.get_by_label(add).click_accesskit();
            h.run_steps(3);
            h.get_by_label(empty);
            let details = if language == "it" { "Vedi scheda · PhotoCraft" } else { "App details · PhotoCraft" };
            assert!(h.query_by_label(details).is_none(), "no comparison row without positive coverage");

            h.get_by_label(reuse).click_accesskit();
            h.run_steps(3);
            let (_, layers) = artcraft_launcher_core::shifter::data().unwrap().feature("photoshop:layers").unwrap();
            h.get_by_label(&format!("Adobe Photoshop · {}", layers.name.in_language(language))).click_accesskit();
            h.run_steps(3);
            h.get_by_role_and_label(egui::accesskit::Role::TextInput, search).click();
            h.get_by_role_and_label(egui::accesskit::Role::TextInput, search).type_text("PhotoCraft");
            h.run_steps(3);
            // `custom:` has no proof for any app: it is "to verify" and stays out of the denominator (1 of 1, not 1 of 2).
            h.get_by_label(if language == "it" { "100% · 1/1 · Da verificare: 1" } else { "100% · 1/1 · To verify: 1" });
            assert!(h.query_all_by_label("—").next().is_some());
            assert!(
                h.query_by_label(if language == "it" { "Non verificato" } else { "Unverified" }).is_none(),
                "no quality label \"unverified\" any more (9 dic)"
            );
            h.get_by_label(details).click_accesskit();
            h.run_steps(3);
            assert!(h.state().as_ref().unwrap().curated.detail.as_deref() == Some("photocraft"));
        }
    }

    #[test]
    fn shifter_dropdown_scrolls_filters_aliases_and_moves_keyboard_focus() {
        use egui_kittest::kittest::{NodeT, Queryable};
        for language in ["it", "en"] {
            let mut h = picker_harness(language, 1440.0);
            h.run_steps(5);
            h.get_by_label("SH*FTER").click_accesskit();
            h.run_steps(3);
            let input = if language == "it" { "Software a pagamento" } else { "Paid software" };
            h.get_by_role_and_label(egui::accesskit::Role::TextInput, input).focus();
            h.run_steps(2);
            assert!(h.query_by_label("1Password").is_none(), "no profile pill row");
            h.key_press(egui::Key::ArrowDown);
            h.run_steps(3);
            assert!(h.get_by_label("1Password").accesskit_node().is_focused());
            for _ in 1..artcraft_launcher_core::shifter::data().unwrap().software("").len() {
                h.key_press(egui::Key::ArrowDown);
                h.run_steps(2);
            }
            h.run_steps(8);
            let last = h.get_by_label("Zoom");
            assert!(last.accesskit_node().is_focused());
            assert!(last.rect().bottom() < 900.0 && last.rect().top() > 100.0, "last suggestion scrolls inside the popup");
            if let Some(dir) = std::env::var_os("SHIFTANYTHING_SCREENSHOTS") {
                h.check_accessibility();
                h.render().unwrap().save(std::path::Path::new(&dir).join(format!("shifter-dropdown-{language}.png"))).unwrap();
            }
            h.key_press(egui::Key::Tab);
            h.run_steps(3);
            assert!(h.query_by_label("1Password").is_none(), "Tab leaves the suggestions without a focus trap");
            h.get_by_role_and_label(egui::accesskit::Role::TextInput, input).focus();
            h.run_steps(2);
            h.key_press(egui::Key::ArrowDown);
            h.run_steps(3);
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
            assert!(h.query_by_label("1Password").is_none());
            assert!(h.get_by_role_and_label(egui::accesskit::Role::TextInput, input).accesskit_node().is_focused());
            h.get_by_role_and_label(egui::accesskit::Role::TextInput, input).type_text("PHÓTOSHÓP®");
            h.run_steps(3);
            assert!(h.query_by_label("1Password").is_none());
            h.key_press(egui::Key::ArrowDown);
            h.run_steps(3);
            assert!(h.get_by_label("Adobe Photoshop").accesskit_node().is_focused());
            h.key_press(egui::Key::Enter);
            h.run_steps(3);
            h.get_by_label(if language == "it" { "Copertura documentata" } else { "Documented coverage" });
            h.get_by_role_and_label(egui::accesskit::Role::TextInput, input).click();
            h.get_by_role_and_label(egui::accesskit::Role::TextInput, input).type_text("Unknown product");
            h.run_steps(3);
            h.key_press(egui::Key::Enter);
            h.run_steps(3);
            h.get_by_label(if language == "it" {
                "Confronto manuale. Riusa funzioni documentate o aggiungi le tue."
            } else {
                "Manual comparison. Reuse documented features or add your own."
            });
        }
    }

    #[test]
    fn favorites_grid_table_details_survive_restart_without_native_actions() {
        use egui_kittest::kittest::{NodeT, Queryable};
        for language in ["it", "en"] {
            let (mut h, sent) = picker_with_settings(Settings { language: language.into(), notify: false, ..Settings::default() }, 1440.0);
            h.run_steps(5);
            let (catalog, favorites, apps, add, remove) = if language == "it" {
                ("Catalogo", "Preferiti", "Le mie app", "Aggiungi ai preferiti · Handy", "Rimuovi dai preferiti · Handy")
            } else {
                ("Catalog", "Favorites", "My apps", "Add to favorites · Handy", "Remove from favorites · Handy")
            };
            assert!(h.get_by_label(catalog).rect().right() <= h.get_by_label(favorites).rect().left());
            assert!(h.get_by_label(favorites).rect().right() <= h.get_by_label(apps).rect().left());
            h.get_by_label(add).click_accesskit();
            h.run_steps(3);
            assert!(h.state().as_ref().unwrap().settings.favorites.contains("handy"));
            assert_eq!(h.get_by_label(remove).accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
            h.get_by_label(if language == "it" { "Mostra le app in elenco" } else { "Show apps as a table" }).click_accesskit();
            h.run_steps(3);
            h.get_by_label(remove).click_accesskit();
            h.run_steps(3);
            assert!(!h.state().as_ref().unwrap().settings.favorites.contains("handy"));
            h.get_by_label(add).click_accesskit();
            h.run_steps(3);
            h.get_by_label(favorites).focus();
            h.run_steps(2);
            h.key_press(egui::Key::Space);
            h.run_steps(3);
            assert_eq!(h.state().as_ref().unwrap().page, Page::Favorites);
            assert!(h.query_by_label(if language == "it" { "Vedi scheda · PhotoCraft" } else { "App details · PhotoCraft" }).is_none());
            h.get_by_label("Handy").click_accesskit();
            h.run_steps(3);
            assert_eq!(h.state().as_ref().unwrap().curated.detail.as_deref(), Some("handy"));
            assert_eq!(h.query_all_by_label(remove).count(), 2, "catalog row and detail both expose the selected heart");
            h.query_all_by_label(remove).last().unwrap().click_accesskit();
            h.run_steps(3);
            assert!(h.state().as_ref().unwrap().settings.favorites.is_empty());
            h.get_by_label(add).click_accesskit(); // Only the open detail remains after removing the row.
            h.run_steps(3);
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
            let saved = serde_json::to_vec(&h.state().as_ref().unwrap().settings).unwrap();
            let (mut restarted, next_sent) = picker_with_settings(serde_json::from_slice(&saved).unwrap(), 1440.0);
            restarted.run_steps(5);
            restarted.get_by_label(favorites).click_accesskit();
            restarted.run_steps(3);
            restarted.get_by_label(remove);
            restarted.check_accessibility();
            if let Some(dir) = std::env::var_os("SHIFTANYTHING_SCREENSHOTS") {
                restarted.render().unwrap().save(std::path::Path::new(&dir).join(format!("favorites-{language}.png"))).unwrap();
            }
            assert!(sent.borrow().iter().chain(next_sent.borrow().iter()).all(|command| !matches!(
                command,
                Command::Install { .. }
                    | Command::InstallAll { .. }
                    | Command::InstallExpected { .. }
                    | Command::Replace { .. }
                    | Command::InstallChosen { .. }
                    | Command::Uninstall { .. }
                    | Command::Launch { .. }
                    | Command::UpdateLauncher
            )));
        }
    }

    fn assert_catalog_control_badges(h: &Harness<'_, Option<LauncherUi>>, language: &str) {
        use egui_kittest::kittest::Queryable;
        assert!(h.query_all_by_label(if language == "it" { "Controllo CLI" } else { "CLI control" }).next().is_some());
        // The label "control unverified" is gone for good (9 dic): "nothing found" is the answer for the apps with no control.
        assert!(h.query_all_by_label(if language == "it" { "Controllo non verificato" } else { "Control unverified" }).next().is_none());
        assert!(h.query_all_by_label(if language == "it" { "Nessuna API, CLI o MCP trovata" } else { "No API, CLI or MCP found" }).next().is_some());
        let platform_rects: Vec<_> = ["macOS", "Windows", "Linux"].iter().map(|label| h.query_all_by_label(label).next().unwrap().rect()).collect();
        assert!(platform_rects.windows(2).all(|pair| pair[0].right() <= pair[1].left()), "platforms read macOS, Windows, Linux from left to right");
    }

    /// On a narrow card (two columns in a window of about 920 points) a community MCP label beside a long licence
    /// left no room for the platform icons: they were drawn over the label and past the window edge. A short label
    /// that fits stays on the row, centred like the licence beside it (it used to sit about 5 points higher).
    #[test]
    fn a_narrow_card_keeps_its_label_and_platform_icons_apart_and_inside() {
        use egui_kittest::kittest::Queryable;
        let searched = |language: &str, width: f32, query: &str| {
            let mut h = picker_harness(language, width);
            h.run_steps(3);
            let search = if language == "it" { "Cerca app, categoria o alternativa" } else { "Search apps" };
            h.get_by_label(search).focus();
            h.run_steps(2);
            h.get_by_label(search).type_text(query);
            h.run_steps(4);
            h
        };
        for language in ["en", "it"] {
            for width in [920.0, 960.0, 1000.0] {
                let h = searched(language, width, "UltiMaker Cura");
                let label = h.get_by_label_contains(if language == "it" { "MCP della community" } else { "Community MCP" }).rect();
                for platform in ["macOS", "Windows", "Linux"] {
                    let icon = h.get_by_label(platform).rect();
                    assert!(!icon.intersects(label), "{language} {width}: {platform} {icon:?} over the label {label:?}");
                    assert!(icon.right() <= width, "{language} {width}: {platform} {icon:?} past the window");
                }
                let h = searched(language, width, "PhotoCraft");
                let (short, licence) = (h.get_by_label("MCP").rect(), h.get_by_label("MIT / Apache-2.0").rect());
                assert!((short.center().y - licence.center().y).abs() < 1.0, "{language} {width}: MCP {short:?} off the licence row {licence:?}");
            }
        }
    }

    #[test]
    fn catalog_and_agent_connection_render_in_both_languages() {
        use egui_kittest::kittest::Queryable;
        for (language, catalog, connect) in [("en", "Catalog", "Connect agent"), ("it", "Catalogo", "Collega agente")] {
            let mut h = picker_harness(language, 1440.0);
            h.run_steps(5);
            h.get_by_label(catalog);
            for (label, url) in [
                ("Promptica LinkedIn", "https://www.linkedin.com/company/promptica/"),
                ("Promptica Instagram", "https://www.instagram.com/promptica_ai"),
            ] {
                h.get_by_label(label).click_accesskit();
                let mut opened = false;
                for _ in 0..3 {
                    h.step();
                    opened |= h
                        .output()
                        .platform_output
                        .commands
                        .iter()
                        .any(|command| matches!(command, egui::OutputCommand::OpenUrl(open) if open.url == url));
                }
                assert!(opened, "social link must request the official URL");
            }
            h.state_mut().as_mut().unwrap().platform =
                Some(Platform { os: artcraft_launcher_core::Os::MacOs, arch: artcraft_launcher_core::Arch::Arm64 });
            if let Some(media) = std::env::var_os("SHIFTANYTHING_MEDIA_PROOF") {
                let ui = h.state_mut().as_mut().unwrap();
                for id in ["photocraft", "handy", "meetily", "rizzo-pii", "normcap", "libreoffice"] {
                    for index in ["logo", "shot-0", "shot-1"] {
                        let path = std::path::Path::new(&media).join(format!("{id}-catalog-{index}.image"));
                        if let Ok(bytes) = std::fs::read(path) {
                            ui.pictures.insert((id.into(), format!("catalog-{index}")), crate::details::Picture::from_result(Ok(bytes)));
                        }
                    }
                }
                h.run_steps(5);
            }
            h.run_steps(3);
            assert_catalog_control_badges(&h, language);
            if let Some(dir) = std::env::var_os("SHIFTANYTHING_SCREENSHOTS") {
                h.render().unwrap().save(std::path::Path::new(&dir).join(format!("catalog-{language}.png"))).unwrap();
            }
            h.get_by_label(if language == "it" { "Mostra le app in elenco" } else { "Show apps as a table" }).click_accesskit();
            h.run_steps(3);
            h.get_by_label(if language == "it" { "Popolarità" } else { "Popularity" });
            for row in h.query_all_by_label_contains(if language == "it" { "Vedi scheda ·" } else { "App details ·" }) {
                let rect = row.rect();
                if rect.center().y > 240.0 && rect.center().y < 850.0 {
                    assert!(rect.left() >= 214.0 && rect.right() <= 1432.0, "table action must fit the reference viewport: {language} {rect:?}");
                }
            }
            if let Some(dir) = std::env::var_os("SHIFTANYTHING_SCREENSHOTS") {
                h.render().unwrap().save(std::path::Path::new(&dir).join(format!("table-{language}.png"))).unwrap();
            }
            h.get_by_label(connect).click_accesskit();
            h.run_steps(3);
            assert!(matches!(h.state().as_ref().unwrap().dialog, Some(Dialog::ConnectAgent)));
            if let Some(dir) = std::env::var_os("SHIFTANYTHING_SCREENSHOTS") {
                h.render().unwrap().save(std::path::Path::new(&dir).join(format!("connect-{language}.png"))).unwrap();
            }
            if let Some(path) = std::env::var_os("SHIFTANYTHING_MCP_CONFIG_PROOF") {
                let config = std::fs::read_to_string(path).unwrap();
                h.state_mut().as_mut().unwrap().automation_config = Some(Ok(config.clone()));
                for (label, format) in [
                    ("JSON", artcraft_launcher_core::mcp_config::McpConfigFormat::Json),
                    ("VS Code", artcraft_launcher_core::mcp_config::McpConfigFormat::VsCode),
                    ("TOML", artcraft_launcher_core::mcp_config::McpConfigFormat::CodexToml),
                ] {
                    h.run_steps(3);
                    h.get_by_label(label).click_accesskit();
                    h.run_steps(3);
                    assert_eq!(h.state().as_ref().unwrap().automation_format, format);
                    let copy = if language == "it" { "Copia configurazione" } else { "Copy configuration" };
                    h.get_by_label(copy).click_accesskit();
                    let expected = artcraft_launcher_core::mcp_config::catalog_config(format, &config).unwrap();
                    let mut copied = false;
                    for _ in 0..3 {
                        h.step();
                        copied |= h
                            .output()
                            .platform_output
                            .commands
                            .iter()
                            .any(|command| matches!(command, egui::OutputCommand::CopyText(text) if text == &expected));
                    }
                    assert!(copied, "selected format must reach the clipboard");
                    if let Some(dir) = std::env::var_os("SHIFTANYTHING_SCREENSHOTS") {
                        h.render().unwrap().save(std::path::Path::new(&dir).join(format!("connect-{label}-{language}.png"))).unwrap();
                    }
                }
            }
            h.state_mut().as_mut().unwrap().caps.manage_apps = true;
            h.state_mut().as_mut().unwrap().dialog = Some(Dialog::Settings);
            h.run_steps(4);
            for url in [
                "https://promptica.it/",
                "https://www.linkedin.com/company/promptica/",
                "https://www.instagram.com/promptica_ai",
                "https://promptica.it/contatti",
            ] {
                h.get_by_label(url);
            }
            if let Some(dir) = std::env::var_os("SHIFTANYTHING_SCREENSHOTS") {
                h.render().unwrap().save(std::path::Path::new(&dir).join(format!("settings-{language}.png"))).unwrap();
            }
        }
    }

    #[test]
    fn agent_approval_rejects_changed_state_and_reports_native_outcomes() {
        use artcraft_launcher_core::automation::{Operation, Request};
        use egui_kittest::kittest::Queryable;
        let mut h = cjk_picker_harness();
        h.run_steps(5);
        let req = Request { id: "approval-test".into(), operation: Operation::Open, apps: vec!["photocraft".into()] };
        {
            let ui = h.state_mut().as_mut().unwrap();
            ui.caps.manage_apps = true;
            ui.entries[0].detected = true;
            ui.automation_pending = Some(req.clone());
        }
        h.run_steps(3);
        h.get_by_label("Approve").click_accesskit();
        h.run_steps(3);
        let ui = h.state().as_ref().unwrap();
        assert_eq!(ui.automation_results[&req.id], "rejected");
        assert!(ui.automation_links.is_empty(), "Open without an installed copy never dispatches");
        {
            let ui = h.state_mut().as_mut().unwrap();
            ui.automation_pending = Some(Request { id: "reject-test".into(), ..req.clone() });
        }
        h.run_steps(3);
        h.get_by_label("Reject").click_accesskit();
        h.run_steps(3);
        assert_eq!(h.state().as_ref().unwrap().automation_results["reject-test"], "rejected");
        let ui = h.state_mut().as_mut().unwrap();
        ui.automation_expected.insert("photocraft".into(), true);
        for _ in 0..2 {
            assert!(
                matches!(
                    ui.automation_guarded_command(Command::Install { app: "photocraft".into() }),
                    Command::InstallExpected { installed: true, .. }
                ),
                "interleaved/repeated commands retain the approved Update guard until a native outcome"
            );
        }
        ui.automation_links.insert("photocraft".into(), vec![req.id.clone(), "cancel-test".into()]);
        ui.on_job_finished("photocraft".into(), Err("cancelled".into()));
        assert_eq!(ui.automation_results["approval-test:photocraft"], "error: cancelled");
        assert_eq!(ui.automation_results["cancel-test:photocraft"], "error: cancelled");
        ui.automation_links.insert("photocraft".into(), vec!["dialog-cancel".into()]);
        ui.automation_dialog_closed(&Dialog::Install { app: "photocraft".into(), folder: String::new() });
        assert_eq!(ui.automation_results["dialog-cancel:photocraft"], "cancelled before native operation");
    }

    #[test]
    fn ai_agent_request_requires_approval_and_publishes_ai_inventory() {
        use artcraft_launcher_core::ai_install::{AiInventoryEntry, AiRequest, AiTool, AiToolState, InstallScope};
        use artcraft_launcher_core::automation::{Operation, Snapshot};
        use egui_kittest::kittest::Queryable;

        struct AiHost {
            queued: Rc<RefCell<Option<AiRequest>>>,
            executed: Rc<RefCell<Vec<String>>>,
            published: Rc<RefCell<Option<Snapshot>>>,
        }
        impl Host for AiHost {
            fn automation_ai_request(&mut self) -> Option<AiRequest> {
                self.queued.borrow_mut().take()
            }
            fn automation_ai_inventory(&mut self) -> Vec<AiInventoryEntry> {
                vec![AiInventoryEntry {
                    id: "ai-modelcontextprotocol--servers".into(),
                    kind: "mcp".into(),
                    installable: true,
                    tools: vec![AiToolState {
                        tool: AiTool::ClaudeCode,
                        scope: InstallScope::Global,
                        project: None,
                        state: if self.executed.borrow().is_empty() { "not_installed" } else { "installed" }.into(),
                        file: ".claude.json".into(),
                    }],
                    recorded: Vec::new(),
                }]
            }
            fn automation_ai_execute(&mut self, request: &AiRequest) -> Result<String, String> {
                self.executed.borrow_mut().push(request.id.clone());
                Ok(format!("completed: installed {}", request.entry))
            }
            fn automation_publish(&mut self, snapshot: &Snapshot) {
                *self.published.borrow_mut() = Some(snapshot.clone());
            }
        }

        let queued = Rc::new(RefCell::new(None));
        let executed = Rc::new(RefCell::new(Vec::new()));
        let published = Rc::new(RefCell::new(None));
        let mut host = AiHost { queued: queued.clone(), executed: executed.clone(), published: published.clone() };
        let mut h = Harness::builder().with_size(egui::vec2(1280.0, 860.0)).build_ui_state(
            move |ui, state: &mut Option<LauncherUi>| {
                let app = state.get_or_insert_with(|| {
                    let mut launcher = LauncherUi::new(
                        ui.ctx(),
                        Box::new(Recorder { sent: Rc::new(RefCell::new(Vec::new())) }),
                        Settings { language: "en".into(), ..Settings::default() },
                    );
                    launcher.caps.manage_apps = true;
                    launcher
                });
                app.logic(ui.ctx(), &mut host);
                app.ui(ui, &mut host);
            },
            None,
        );
        h.run_steps(4);
        assert!(!published.borrow().as_ref().unwrap().ai.is_empty(), "egui snapshot must publish live AI inventory");

        // 1. Queued AI request enters pending without executing; Reject does not execute.
        let req1 = AiRequest {
            id: "egui-ai-1".into(),
            operation: Operation::Install,
            entry: "ai-modelcontextprotocol--servers".into(),
            scope: InstallScope::Global,
            tools: vec![AiTool::ClaudeCode],
            project: None,
        };
        *queued.borrow_mut() = Some(req1.clone());
        h.run_steps(4);
        assert!(executed.borrow().is_empty(), "queued AI request must wait for explicit approval");
        assert_eq!(h.state().as_ref().unwrap().automation_results["egui-ai-1"], "awaiting approval");
        h.get_by_label("Reject").click_accesskit();
        h.run_steps(3);
        assert!(executed.borrow().is_empty(), "rejected AI request must not execute");
        assert_eq!(h.state().as_ref().unwrap().automation_results["egui-ai-1"], "rejected");

        // 2. Approved AI request executes via Host and updates published snapshot AI state.
        *queued.borrow_mut() = Some(AiRequest { id: "egui-ai-2".into(), ..req1 });
        h.run_steps(4);
        h.get_by_label("Approve").click_accesskit();
        h.run_steps(3);
        assert_eq!(*executed.borrow(), vec!["egui-ai-2".to_string()]);
        assert!(h.state().as_ref().unwrap().automation_results["egui-ai-2"].starts_with("completed:"));
        let snap = published.borrow().clone().unwrap();
        assert_eq!(snap.ai[0].tools[0].state, "installed");
    }

    /// Opens Settings and its language combo through visible labels, leaving the picker open for a
    /// selection.
    fn open_language_picker(h: &mut Harness<'static, Option<LauncherUi>>) {
        use egui_kittest::kittest::Queryable;
        h.get_by_label("Settings").click();
        h.run_steps(3);
        h.get_by_value("English").click();
        h.run_steps(2);
    }

    /// Clicks Simplified Chinese and checks the very frame that records it: the frame must still
    /// draw English and must not have installed a CJK face yet.
    fn select_chinese_in_its_settings_frame(h: &mut Harness<'static, Option<LauncherUi>>) {
        use crate::i18n::Lang;
        use egui_kittest::kittest::Queryable;
        h.get_by_label("Simplified Chinese").click_accesskit();
        for _ in 0..4 {
            h.step();
            let launcher = h.state().as_ref().expect("harness state");
            if launcher.settings.language == "zh-CN" {
                assert_eq!(crate::i18n::current(), Lang::EN, "the selection frame must still draw English");
                assert_eq!(launcher.cjk_font, None, "the selection frame must not install a face yet");
                assert!(!crate::i18n::drew_cjk(), "the selection frame must not draw CJK text");
                return;
            }
        }
        panic!("the picker click must select Simplified Chinese");
    }

    /// Selecting Simplified Chinese must keep the selection frame itself in English: its face is
    /// installed at the next pass's font gate, and drawing the chosen language before then asks
    /// the bundled (CJK-free) fonts for Chinese glyphs. The old `effective_lang` selector sets the
    /// current language to Chinese inside this frame and fails the strict policy.
    #[test]
    fn selecting_chinese_keeps_the_selection_frame_english_until_the_font_gate() {
        use crate::i18n::Lang;
        use egui_kittest::kittest::Queryable;

        // Available: the system "has" a Chinese face. The seam's face is the real bundled Inter,
        // which has no CJK glyphs, so the gate can install a face without faking coverage.
        {
            let _fonts = crate::theme::CjkFontOverride::available(Lang::ZH_CN);
            let mut h = cjk_picker_harness();
            h.run_steps(8);
            open_language_picker(&mut h);
            select_chinese_in_its_settings_frame(&mut h);
            let marker = crate::theme::cjk_font(Lang::ZH_CN).expect("the seam answers with the bundled face");
            let inter: &[u8] = include_bytes!("../../../assets/fonts/Inter-Variable.ttf");
            assert_eq!(marker.bytes(), inter, "the available marker must be the real Inter face, not a CJK face");

            // Exactly one gate pass: it installs the face and draws nothing. We stop here and do
            // not run the following pass, which would panic on missing Chinese glyphs in the Inter stand-in.
            h.step();
            {
                let launcher = h.state().as_ref().expect("harness state");
                assert_eq!(launcher.cjk_font, Some(Lang::ZH_CN), "the gate must install the face");
            }
            assert!(!crate::i18n::drew_cjk(), "the gate pass must not draw CJK text");
        }

        // Unavailable: no face at all, so every frame stays English and the gate installs nothing.
        {
            let _fonts = crate::theme::CjkFontOverride::unavailable(Lang::ZH_CN);
            let mut h = cjk_picker_harness();
            h.run_steps(8);
            open_language_picker(&mut h);
            select_chinese_in_its_settings_frame(&mut h);
            h.run_steps(3);
            {
                let launcher = h.state().as_ref().expect("harness state");
                assert_eq!(crate::i18n::current(), Lang::EN, "without a face, frames stay English");
                assert_eq!(launcher.cjk_font, None, "without a face, the gate installs nothing");
            }
            h.get_by_label_contains("No font for this language was found");
        }
    }

    /// The strict policy the regression relies on really rejects CJK text without its face.
    #[test]
    #[should_panic(expected = "strict CJK drawing policy")]
    fn strict_drawing_policy_rejects_cjk_text_without_its_installed_face() {
        use crate::i18n::Lang;
        let _guard = crate::i18n::StrictCjkDrawing::on(None);
        let _ = crate::i18n::tr(Lang::ZH_CN, "Settings");
    }

    const NOW: i64 = 1_791_500_000;
    const EVERY: i64 = 24 * 60 * 60;

    #[test]
    fn a_check_is_due_after_its_interval() {
        assert!(update_check_due(None, NOW, EVERY));
        assert!(!update_check_due(Some(NOW - EVERY + 1), NOW, EVERY));
        assert!(update_check_due(Some(NOW - EVERY), NOW, EVERY));
    }

    #[test]
    fn a_saved_time_in_the_future_or_at_i64_min_never_postpones_a_check() {
        // A clock that ran fast and was later corrected, or an edited `app.ron` (#774): the
        // launcher would sit in the tray for weeks; `i64::MIN` panicked the subtraction.
        assert!(update_check_due(Some(NOW + 60), NOW, EVERY));
        assert!(update_check_due(Some(i64::MAX), NOW, EVERY));
        assert!(update_check_due(Some(i64::MIN), NOW, EVERY));
    }
    #[test]
    fn shared_selection_declined_consent_never_activates_a_new_destination() {
        let (mut refused, _, _) = launcher();
        refused.pending.push(UiAction::NightlyConsent(false));
        refused.flush_actions();
        assert!(!refused.settings.nightly_enabled && !refused.nightly.active);
        let (mut accepted, _, _) = launcher();
        accepted.pending.push(UiAction::NightlyConsent(true));
        accepted.flush_actions();
        assert!(accepted.settings.nightly_enabled && accepted.nightly.active);
        let (mut retained, _, _) = launcher();
        retained.nightly.active = true;
        retained.pending.push(UiAction::NightlyConsent(false));
        retained.flush_actions();
        assert!(!retained.settings.nightly_enabled && retained.nightly.active, "OFF must not force an already open management destination away");
    }
}
