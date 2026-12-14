//! The Italian UI footer, in its own test binary: the UI language is process-wide, so it can't share one
//! with the English UI tests. `ARTCRAFT_LAUNCHER_SNAPSHOTS=<dir>` also saves screenshots (run with
//! `-- --test-threads=1`, see `ui.rs`).

use std::cell::Cell;
use std::rc::Rc;

use artcraft_launcher_core::protocol::{Backend, Capabilities, Command, Event, LatestRelease, Origin, Source};
use artcraft_launcher_core::release::{Asset, Release};
use artcraft_launcher_core::status::InstallSource;
use artcraft_launcher_core::{Arch, Installed, Os, Platform, SUITE, version};
use artcraft_launcher_ui_egui::settings::ViewMode;
use artcraft_launcher_ui_egui::{Host, LauncherUi, Settings};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

const NOW: i64 = 1_791_500_000;

struct Fake {
    events: Vec<Event>,
    clock: Rc<Cell<i64>>,
}

impl Backend for Fake {
    fn send(&mut self, _command: Command) {}
    fn poll(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities { manage_apps: true, reveal_label: "Show in Finder", self_update: true, desktop_shortcuts: false }
    }
    fn platform(&self) -> Option<Platform> {
        Some(Platform { os: Os::MacOs, arch: Arch::Arm64 })
    }
    fn now(&self) -> i64 {
        self.clock.get()
    }
}

struct NoHost;
impl Host for NoHost {}

fn release(id: &str, v: &str, at: i64) -> Release {
    let name = format!("{id}-{v}-macos-universal.dmg");
    Release {
        tag: format!("v{v}"),
        version: version::parse(v),
        name: format!("v{v}"),
        published_at: Some(at),
        html_url: format!("https://github.com/storytold/{id}/releases/tag/v{v}"),
        notes: String::new(),
        prerelease: false,
        newer_without_package: None,
        update_without_checksum: None,
        assets: vec![Asset {
            name: name.clone(),
            size: 150 << 20,
            url: format!("https://github.com/storytold/{id}/releases/download/v{v}/{name}"),
            sha256: None,
        }],
    }
}

fn events(checked_at: i64) -> Vec<Event> {
    let mut ev = Vec::new();
    for (i, app) in SUITE.iter().enumerate() {
        let latest = LatestRelease::Found(release(app.id, "0.5.0", NOW - 40 * 86_400 - i as i64 * 600));
        ev.push(Event::Latest { app: app.id.into(), latest, from: Origin::ArtCraftApi });
        let installed = matches!(app.id, "photocraft" | "lightcraft").then(|| Installed {
            left_alone: None,
            version: version::parse(if app.id == "photocraft" { "0.4.1" } else { "0.5.0" }),
            source: InstallSource::MacApp,
            location: format!("/Applications/{}.app", app.name),
            package: None,
            externally_managed: false,
            origin: None,
            installation: None,
        });
        ev.push(Event::Detected { app: app.id.into(), installed });
    }
    ev.push(Event::Latest { app: "wordcraft".into(), latest: LatestRelease::Found(release("wordcraft", "0.5.0", NOW)), from: Origin::GitHub });
    ev.push(Event::CheckFinished { at: checked_at, source: Source::Feed, rate_limited_until: None });
    ev
}

fn harness(view: ViewMode, language: &str, checked_at: i64) -> Harness<'static, Option<LauncherUi>> {
    artcraft_launcher_ui_egui::i18n::set_test_lang(artcraft_launcher_ui_egui::i18n::Lang::EN);
    let mut backend = Some(Fake { events: events(checked_at), clock: Rc::new(Cell::new(NOW)) });
    let settings = Settings {
        view,
        notify: false,
        language: language.into(),
        theme: artcraft_launcher_ui_egui::theme::ThemeChoice::Dark,
        ..Settings::default()
    };
    Harness::builder().with_size(egui::vec2(1180.0, 900.0)).with_theme(egui::Theme::Dark).build_ui_state(
        move |ui, state: &mut Option<LauncherUi>| {
            if state.is_none()
                && let Some(b) = backend.take()
            {
                let mut launcher = LauncherUi::new(ui.ctx(), Box::new(b), settings.clone());
                // These scenarios exercise management; discovery has separate catalog coverage.
                launcher.set_page(artcraft_launcher_ui_egui::Page::Apps);
                *state = Some(launcher);
            }
            if let Some(l) = state.as_mut() {
                l.logic(&ui.ctx().clone(), &mut NoHost);
                l.ui(ui, &mut NoHost);
            }
        },
        None,
    )
}

fn snapshot(h: &mut Harness<'_, Option<LauncherUi>>, name: &str) {
    let Some(dir) = std::env::var_os("ARTCRAFT_LAUNCHER_SNAPSHOTS") else { return };
    let img = h.render().unwrap();
    img.save(std::path::Path::new(&dir).join(format!("{name}.png"))).unwrap();
}

/// The line at the bottom left of the window: when the last check ran and which services answered.
fn footer(h: &Harness<'_, Option<LauncherUi>>, start: &str) -> String {
    let node = h.get_by_label_contains(start);
    node.accesskit_node().label().or_else(|| node.accesskit_node().value()).unwrap_or_default()
}

// One test: the UI language is process-wide.
#[test]
fn the_italian_footer_is_italian_and_names_the_services_that_answered() {
    let mut it = harness(ViewMode::Grid, "it", NOW - 180);
    it.run_steps(8);
    snapshot(&mut it, "footer-it-dark");
    let italian = footer(&it, "Controllato");
    // Every word of the sentence is translated; only the service names stay as they are.
    for english in ["Checked", "using", " ago", " and "] {
        assert!(!italian.contains(english), "{english:?} left in English: {italian:?}");
    }
    // Both services that answered are named, with the same names the English footer uses.
    assert!(italian.contains("ArtCraft API"), "{italian:?}");
    assert!(italian.contains("GitHub"), "{italian:?}");

    let mut en = harness(ViewMode::Grid, "en", NOW - 180);
    en.run_steps(8);
    snapshot(&mut en, "footer-en-dark");
    let english = footer(&en, "Checked");
    assert!(english.contains("ArtCraft API") && english.contains("GitHub"), "{english:?}");

    // Every way the time is written leaves no English behind: minutes, hours, yesterday, days and
    // a date with its month.
    for ago in [90, 3 * 3600, 30 * 3600, 5 * 86_400, 60 * 86_400] {
        let mut h = harness(ViewMode::Grid, "it", NOW - ago);
        h.run_steps(8);
        let line = footer(&h, "Controllato");
        let english = [
            "Checked",
            "using",
            "min ago",
            "h ago",
            "day ago",
            "days ago",
            "yesterday",
            "just now",
            "Jan",
            "Feb",
            "Mar",
            "Apr",
            "May",
            "Jun",
            "Jul",
            "Aug",
            "Sep",
            "Oct",
            "Nov",
            "Dec",
        ];
        for word in english {
            assert!(!line.contains(word), "{word:?} left in English {ago} s after the check: {line:?}");
        }
    }
}
