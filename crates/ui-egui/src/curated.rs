//! Curated discovery delegates every managed action to the existing native UI flow.
use crate::LauncherUi;
use artcraft_launcher_core::agent_control::{AgentControl, AgentEntry, Label, best_label};
use artcraft_launcher_core::curated;

#[derive(Default)]
pub(crate) struct Catalog {
    search: String,
    pub(crate) level: String,
    author: String,
    category: String,
    sort: String,
    pub(crate) detail: Option<String>,
}
impl LauncherUi {
    pub(crate) fn curated_page(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().interact_size.y = 24.0;
                ui.spacing_mut().button_padding.y = 4.0;
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.set_width(194.0);
                egui::ScrollArea::vertical().id_salt("catalog-categories").max_height(ui.available_height()).show(ui, |ui| {
                    if ui.selectable_label(self.curated.category.is_empty(), tl!("All apps")).clicked() {
                        self.curated.category.clear();
                    }
                    for (id, label) in CATEGORIES {
                        let count = curated::apps().iter().filter(|app| app.category == *id).count();
                        if ui.selectable_label(self.curated.category == *id, format!("{} ({count})", crate::i18n::t(label))).clicked() {
                            self.curated.category = id.to_string();
                        }
                    }
                });
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                self.curated_contents(ui);
            });
        });
    }

    fn curated_contents(&mut self, ui: &mut egui::Ui) {
        let t = crate::theme::Tokens::get(ui.ctx());
        let all = curated::apps();
        ui.heading(if self.page == crate::Page::Favorites { tl!("Favorites") } else { tl!("All apps") });
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            for (value, label) in [("", tl!("All")), ("base", tl!("Basic")), ("avanz", tl!("Advanced"))] {
                ui.selectable_value(&mut self.curated.level, value.to_string(), label);
            }
            for (id, label, field, values) in [
                (
                    "curated-author",
                    tl!("Publisher"),
                    &mut self.curated.author,
                    all.iter().map(|a| a.author.as_str()).collect::<std::collections::BTreeSet<_>>(),
                ),
                ("curated-category", tl!("Category"), &mut self.curated.category, all.iter().map(|a| a.category.as_str()).collect()),
            ] {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(label).size(10.0).color(t.muted));
                    let category_label = |value: &str| {
                        CATEGORIES
                            .iter()
                            .find(|(key, _)| *key == value)
                            .map_or_else(|| value.to_string(), |(_, label)| crate::i18n::t(label).to_string())
                    };
                    let selected = if field.is_empty() {
                        tl!("All").to_string()
                    } else if id == "curated-category" {
                        category_label(field)
                    } else {
                        field.clone()
                    };
                    craft_ui::ComboBox::from_id_salt(id)
                        .selected_text(selected)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(field, String::new(), tl!("All"));
                            for value in values {
                                let display = if id == "curated-category" { category_label(value) } else { value.to_string() };
                                ui.selectable_value(field, value.to_string(), display);
                            }
                        })
                        .response
                        .accessible_name(label);
                });
            }
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(tl!("Sort")).size(10.0).color(t.muted));
                craft_ui::ComboBox::from_id_salt("catalog-sort")
                    .selected_text(match self.curated.sort.as_str() {
                        "stars" => tl!("GitHub stars"),
                        "name" => tl!("Name"),
                        "latest" => tl!("Latest release"),
                        _ => tl!("Featured"),
                    })
                    .show_ui(ui, |ui| {
                        for (value, label) in
                            [("", tl!("Featured")), ("name", tl!("Name")), ("stars", tl!("GitHub stars")), ("latest", tl!("Latest release"))]
                        {
                            ui.selectable_value(&mut self.curated.sort, value.to_string(), label);
                        }
                    })
                    .response
                    .accessible_name(tl!("Sort"));
            });
            if ui.button(tl!("Reset filters")).clicked() {
                self.curated = Catalog::default();
            }
        });
        let q = self.curated.search.to_lowercase();
        let mut apps: Vec<_> = all
            .iter()
            .filter(|a| {
                (self.page != crate::Page::Favorites || self.settings.favorites.contains(&a.id))
                    && (self.curated.level.is_empty() || a.level == self.curated.level)
                    && (self.curated.author.is_empty() || a.author == self.curated.author)
                    && (self.curated.category.is_empty() || a.category == self.curated.category)
                    && format!("{} {} {} {} {} {}", a.name, a.author, a.category, a.description.en, a.description.it, a.alternatives.join(" "))
                        .to_lowercase()
                        .contains(&q)
            })
            .collect();
        match self.curated.sort.as_str() {
            "stars" => apps.sort_by_key(|a| std::cmp::Reverse(a.stars.as_ref().map_or(0, |s| s.count))),
            "name" => apps.sort_by_key(|a| a.name.to_lowercase()),
            "latest" => apps.sort_by_key(|a| std::cmp::Reverse(a.release.as_ref().map(|release| release.date.as_str()))),
            _ => {}
        }
        ui.label(format!("{} · {}", if self.page == crate::Page::Favorites { tl!("Favorites") } else { tl!("Catalog") }, apps.len()));
        egui::ScrollArea::vertical().show(ui, |ui| {
            if self.settings.view == crate::settings::ViewMode::Table {
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    egui::Grid::new("curated-table").striped(true).min_col_width(85.0).max_col_width(160.0).show(ui, |ui| {
                        for title in [tl!("Name"), tl!("Publisher"), tl!("Agent control"), tl!("License"), tl!("Popularity"), tl!("App details")] {
                            ui.strong(title);
                        }
                        ui.end_row();
                        for app in &apps {
                            if ui.is_rect_visible(egui::Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), 48.0))) {
                                self.catalog_media(app);
                            }
                            ui.horizontal(|ui| {
                                self.favorite_button(ui, app);
                                if let Some(icon) = self.picture_source(&app.id, "catalog-logo").or_else(|| crate::icons::app(&app.id)) {
                                    ui.add(egui::Image::new(icon).fit_to_exact_size(egui::vec2(28.0, 28.0)).alt_text(format!("{} logo", app.name)));
                                }
                                if ui.button(&app.name).clicked() {
                                    self.curated.detail = Some(app.id.clone());
                                }
                            });
                            ui.label(&app.author);
                            agent_control(ui, app, false, TABLE_AGENT_WIDTH);
                            ui.hyperlink_to(&app.license, &app.license_url);
                            ui.horizontal(|ui| {
                                if let Some(stars) = &app.stars {
                                    let count = if stars.count >= 1000 {
                                        format!("★ {:.1}k", stars.count as f64 / 1000.0)
                                    } else {
                                        format!("★ {}", stars.count)
                                    };
                                    ui.hyperlink_to(egui::RichText::new(count).color(egui::Color32::from_rgb(187, 143, 45)), &stars.source)
                                        .on_hover_text(&stars.date);
                                } else if let Some(popularity) = &app.popularity {
                                    ui.hyperlink_to(popularity.label(), &popularity.page).on_hover_text(&popularity.date);
                                } else {
                                    ui.label("—");
                                }
                                ui.hyperlink_to(if app.repo.starts_with("https://github.com/") { "GitHub" } else { tl!("Source code") }, &app.repo);
                            });
                            ui.horizontal(|ui| {
                                self.curated_action(ui, app, 112.0);
                                if ui.button(tl!("App details")).accessible_name(format!("{} · {}", tl!("App details"), app.name)).clicked() {
                                    self.curated.detail = Some(app.id.clone());
                                }
                            });
                            ui.end_row();
                        }
                    });
                });
                if apps.is_empty() {
                    ui.label(tl!("No apps match"));
                }
                return;
            }
            let columns = (ui.available_width() / 350.0).floor().max(1.0) as usize;
            let width = ((ui.available_width() - (columns - 1) as f32 * ui.spacing().item_spacing.x) / columns as f32 - 28.0).max(80.0);
            for row in apps.chunks(columns) {
                ui.horizontal_top(|ui| {
                    for app in row {
                        egui::Frame::new().stroke(t.hairline()).inner_margin(14).show(ui, |ui| {
                            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                                ui.set_width(width);
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                self.curated_card(ui, app, width);
                            });
                        });
                    }
                });
            }
            if apps.is_empty() {
                ui.label(tl!("No apps match"));
            }
        });
    }
    pub(crate) fn curated_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(tl!("Check for updates")).clicked() {
                self.check_now_from_ui();
            }
            crate::bar::view_toggle(ui, &mut self.settings.view, [tl!("Show apps as cards"), tl!("Show apps as a table")]);
            ui.add(egui::TextEdit::singleline(&mut self.curated.search).hint_text(tl!("Search apps")).desired_width(230.0))
                .accessible_name(tl!("Search apps"));
        });
    }

    pub(crate) fn catalog_media(&mut self, app: &curated::App) {
        let key = (app.id.clone(), "catalog-logo".into());
        if let std::collections::hash_map::Entry::Vacant(entry) = self.pictures.entry(key) {
            entry.insert(crate::details::Picture::Loading);
            self.act_command(artcraft_launcher_core::protocol::Command::FetchCatalogMedia { app: app.id.clone() });
        }
    }

    fn curated_card(&mut self, ui: &mut egui::Ui, app: &curated::App, width: f32) {
        let t = crate::theme::Tokens::get(ui.ctx());
        ui.style_mut().override_font_id = Some(egui::FontId::proportional(12.0));
        if ui.is_rect_visible(egui::Rect::from_min_size(ui.cursor().min, egui::vec2(width, 380.0))) {
            self.catalog_media(app);
        }
        ui.horizontal_top(|ui| {
            let icon = self.picture_source(&app.id, "catalog-logo").or_else(|| crate::icons::app(&app.id));
            if let Some(icon) = icon {
                ui.add(egui::Image::new(icon).fit_to_exact_size(egui::vec2(40.0, 40.0)).alt_text(format!("{} logo", app.name)));
            }
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(&app.name).font(egui::FontId::new(18.0, crate::theme::display())));
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&app.author).size(11.0).color(t.muted));
                    if let Some(stars) = &app.stars {
                        let label =
                            if stars.count >= 1000 { format!("★ {:.1}k", stars.count as f64 / 1000.0) } else { format!("★ {}", stars.count) };
                        ui.hyperlink_to(egui::RichText::new(label).size(11.0).color(egui::Color32::from_rgb(187, 143, 45)), &stars.source)
                            .on_hover_text(&stars.date);
                    } else if let Some(popularity) = &app.popularity
                        && popularity.kind == "flathub_installs"
                    {
                        ui.hyperlink_to(popularity.label(), &popularity.page).on_hover_text(format!("{}\n{}", popularity.date, popularity.source));
                    }
                    ui.hyperlink_to(if app.repo.starts_with("https://github.com/") { "GitHub" } else { tl!("Source code") }, &app.repo);
                });
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                self.favorite_button(ui, app);
            });
        });
        ui.add(egui::Label::new(if crate::i18n::current().code() == "it" { &app.description.it } else { &app.description.en }).truncate());
        let size = egui::vec2(width, 134.0);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        ui.painter().rect_filled(rect, 4.0, t.sunken);
        if let Some(source) = self.picture_source(&app.id, "catalog-shot-0") {
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Center)), |ui| {
                ui.add(egui::Image::new(source).fit_to_exact_size(size).alt_text(format!("{} preview", app.name)));
            });
        } else {
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, tl!("Preview unavailable"), egui::FontId::proportional(12.0), t.muted);
        }
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{} · {}", tl!("App details"), app.name)));
        if response.clicked() {
            self.curated.detail = Some(app.id.clone());
        }
        // This layout places the first item at the right edge.
        let platforms: Vec<_> = [
            ("linux", "Linux", egui::include_image!("../../../assets/shiftanything/linux.png")),
            ("windows", "Windows", egui::include_image!("../../../assets/shiftanything/windows.png")),
            ("macos", "macOS", egui::include_image!("../../../assets/shiftanything/macos.svg")),
        ]
        .into_iter()
        .filter_map(|(platform, label, image)| app.platform_source(platform).map(|source| (label, image, source)))
        .collect();
        let mut label_below = false;
        ui.horizontal(|ui| {
            ui.label(match app.delivery.as_str() {
                _ if self.repo_only(app) => tl!("Repository"),
                "self-hosted" => tl!("Self-hosted"),
                "web" => tl!("Browser app"),
                _ => tl!("Desktop app"),
            });
            ui.hyperlink_to(&app.license, &app.license_url);
            // The label gets what the platform icons leave; on a narrow card next to a long licence that is too
            // little, and the label goes on the line below instead of under the icons.
            let icons = platforms.len() as f32 * (PLATFORM_ICON + ui.spacing().item_spacing.x);
            let room = ui.available_width() - icons - ui.spacing().item_spacing.x;
            // A short label stays on the row when it fits whole; a long one needs at least a table column's width.
            let needed = agent_words(app, true).map_or(0.0, |words| {
                egui::WidgetText::from(words).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Body).size().x
            });
            if room >= needed.min(TABLE_AGENT_WIDTH) {
                agent_control(ui, app, true, room);
            } else {
                label_below = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for (label, image, source) in &platforms {
                    ui.add(egui::Image::new(image.clone()).fit_to_exact_size(egui::vec2(PLATFORM_ICON, PLATFORM_ICON)).alt_text(*label))
                        .on_hover_text(format!("{label}\n{source}"));
                }
            });
        });
        if label_below {
            ui.horizontal(|ui| agent_control(ui, app, true, ui.available_width()));
        }
        if !app.alternatives.is_empty() {
            ui.label(format!("{} · {}", tl!("Alternative to"), app.alternatives.join(", ")));
        }
        ui.columns(2, |columns| {
            columns[0].label(egui::RichText::new(tl!("Last update")).color(t.muted).size(10.0));
            columns[1].label(egui::RichText::new(tl!("Download size")).color(t.muted).size(10.0));
            if let Some(release) = &app.release {
                columns[0].hyperlink_to(format!("{} · {}", release.date, release.version), &release.source);
            } else {
                columns[0].label("—");
            }
            let os = self.platform.map(|p| match p.os {
                artcraft_launcher_core::Os::MacOs => "macos",
                artcraft_launcher_core::Os::Windows => "windows",
                artcraft_launcher_core::Os::Linux => "linux",
                artcraft_launcher_core::Os::FreeBsd => "freebsd",
            });
            if let Some(size) = app.download_size(os) {
                let platform = match size.platform {
                    "macos" => "macOS",
                    "windows" => "Windows",
                    "linux" => "Linux",
                    "freebsd" => "FreeBSD",
                    other => other,
                };
                let range =
                    size.maximum.filter(|max| *max != size.minimum).map(|max| format!("–{:.1}", max as f64 / 1_000_000.0)).unwrap_or_default();
                let channel = size.manager.map(|manager| format!(" / {manager}")).unwrap_or_default();
                columns[1].hyperlink_to(format!("{:.1}{range} MB · {platform}{channel}", size.minimum as f64 / 1_000_000.0), size.source);
            } else {
                columns[1].label("—");
            }
        });
        ui.horizontal(|ui| {
            let action_width = (width - ui.spacing().item_spacing.x) / 2.0;
            self.curated_action(ui, app, action_width);
            if ui.add_sized([action_width, crate::theme::CONTROL_H], egui::Button::new(tl!("App details"))).clicked() {
                self.curated.detail = Some(app.id.clone());
            }
        });
    }

    /// A card that is only a repository on this system (`delivery: "repo"`, or this system in `repo_on`).
    fn repo_only(&self, app: &curated::App) -> bool {
        app.delivery == "repo" || self.platform.is_some_and(|platform| app.is_repo_on(platform.os))
    }

    fn curated_action(&mut self, ui: &mut egui::Ui, app: &curated::App, width: f32) {
        if self.repo_only(app) && app.repo.starts_with("https://") {
            // Nothing to install here: the card opens the repository, never "Install".
            let label = tl!("Open repository");
            if ui.add_sized([width, crate::theme::CONTROL_H], egui::Button::new(label)).accessible_name(format!("{label} · {}", app.name)).clicked()
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(&app.repo));
            }
            return;
        }
        if app.delivery == "web" && app.website.starts_with("https://") {
            let label = tl!("Open in browser");
            if ui.add_sized([width, crate::theme::CONTROL_H], egui::Button::new(label)).accessible_name(format!("{label} · {}", app.name)).clicked()
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(&app.website));
            }
            return;
        }
        let entry = self
            .entries
            .iter()
            .find(|entry| entry.app.id == app.id && app.repo.trim_end_matches('/') == format!("https://github.com/{}", entry.app.repo))
            .cloned();
        let unsupported = self.platform.is_some_and(|platform| app.explicitly_unsupported_on(platform.os));
        let missing_recipe = entry.as_ref().is_none_or(|entry| {
            entry.installed.is_none()
                && self.platform.is_some_and(|platform| {
                    let stems: Vec<_> = entry.app.stems().collect();
                    !artcraft_launcher_core::platform::offered_on(entry.app.id, &stems, platform)
                })
        });
        if unsupported || missing_recipe {
            let reason = if unsupported {
                tl!("Not supported on this device")
            } else if app.delivery == "self-hosted" {
                tl!("Self-hosted")
            } else {
                tl!("Recipe to integrate")
            };
            let label = if unsupported { format!("🔒 {} · {reason}", tl!("Install")) } else { reason.to_string() };
            ui.add_enabled_ui(false, |ui| {
                ui.add_sized([width, crate::theme::CONTROL_H], egui::Button::new(&label).wrap())
                    .accessible_name(format!("{label} · {}", app.name))
                    .on_disabled_hover_text(reason);
            });
        } else if let Some(entry) = entry {
            let status = entry.status(self.platform, self.caps.manage_apps);
            self.catalog_action(ui, &entry, &status, width);
        }
    }

    fn favorite_button(&mut self, ui: &mut egui::Ui, app: &curated::App) {
        let selected = self.settings.favorites.contains(&app.id);
        let image = if selected {
            egui::include_image!("../../../assets/ui-icons/heart-filled.svg")
        } else {
            egui::include_image!("../../../assets/ui-icons/heart-outline.svg")
        };
        let label = format!("{} · {}", if selected { tl!("Remove from favorites") } else { tl!("Add to favorites") }, app.name);
        let response = ui
            .add(
                egui::Button::image(egui::Image::new(image).fit_to_exact_size(egui::vec2(16.0, 16.0)).tint(ui.visuals().text_color()))
                    .min_size(egui::vec2(28.0, 28.0))
                    .selected(selected),
            )
            .accessible_name(&label)
            .on_hover_text(&label);
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_toggled(if selected { egui::accesskit::Toggled::True } else { egui::accesskit::Toggled::False })
        });
        if response.clicked() && !self.settings.favorites.remove(&app.id) {
            self.settings.favorites.insert(app.id.clone());
        }
    }

    pub(crate) fn curated_details(&mut self, ctx: &egui::Context) {
        let Some(id) = self.curated.detail.clone() else { return };
        let Some(app) = curated::apps().iter().find(|app| app.id == id) else {
            self.curated.detail = None;
            return;
        };
        let mut open = true;
        egui::Window::new(&app.name).open(&mut open).default_width(680.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(ctx.content_rect().height() * 0.75).show(ui, |ui| {
                self.curated_card(ui, app, ui.available_width());
                ui.hyperlink_to(tl!("Website"), &app.website);
                for index in 1..app.screenshots.len() {
                    if let Some(source) = self.picture_source(&id, &format!("catalog-shot-{index}")) {
                        ui.add(egui::Image::new(source).max_width(ui.available_width()).alt_text(format!("{} {}", app.name, index + 1)));
                    }
                }
                ui.hyperlink_to(tl!("Media source"), app.media_source.as_str().unwrap_or(&app.repo));
                if self
                    .entries
                    .iter()
                    .any(|entry| entry.app.id == id && app.repo.trim_end_matches('/') == format!("https://github.com/{}", entry.app.repo))
                    && ui.button(tl!("Manage app")).clicked()
                {
                    self.detail = Some(id.clone());
                    self.curated.detail = None;
                }
            });
        });
        if !open || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.curated.detail = None;
        }
    }
}

const CATEGORIES: &[(&str, &str)] = &[
    ("ufficio", "Office and PDF"),
    ("foto", "Photo and images"),
    ("design", "Design and 3D"),
    ("video", "Audio, video and animation"),
    ("voce", "Voice and meetings"),
    ("comm", "Communication"),
    ("sviluppo", "Coding and agents"),
    ("re", "Reverse engineering"),
    ("agenti", "AI assistants"),
    ("sic", "Defensive security"),
    ("infra", "Monitoring"),
    ("sistema", "System and files"),
    ("rete", "Networking"),
    ("vpn", "VPN and remote access"),
    ("dati", "Data and analytics"),
    ("backup", "Backup and recovery"),
    ("contabilita", "Accounting and invoicing"),
    ("crm", "CRM and ERP"),
    ("marketing", "Marketing and campaigns"),
    ("ecommerce", "E-commerce"),
    ("progetti", "Projects and tasks"),
    ("note", "Notes and wikis"),
    ("architettura", "Architecture, CAD and BIM"),
    ("gis", "Mapping and GIS"),
    ("accessibilita", "Accessibility and reading"),
    ("didattica", "Education and science"),
];

/// The words on a card for one label. A community MCP names its stars and its licence, so a company
/// sees GPL or AGPL before it installs anything.
fn agent_label_text(label: Label<'_>, short_mcp: bool) -> String {
    match label {
        Label::Mcp if short_mcp => "MCP".to_owned(),
        Label::Mcp => tl!("MCP available").to_owned(),
        Label::CommunityMcp { stars, license } => {
            format!("{} · ★ {stars} · {}", tl!("Community MCP"), license.unwrap_or(tl!("License not stated")))
        }
        Label::Cli => tl!("CLI control").to_owned(),
        Label::Api => tl!("API control").to_owned(),
    }
}

/// One line per entry that has a label, for the hover text: what it is, when it was checked, and the
/// repository of a community MCP. A community MCP below the star threshold is in the catalog but not here.
fn agent_entry_line(entry: &AgentEntry) -> Option<String> {
    let mut line = format!("{} · {}", agent_label_text(entry.label()?, false), entry.verified_at());
    if let Some(repo) = entry.repo() {
        line.push_str(" · ");
        line.push_str(repo);
    }
    Some(line)
}

/// How an AI agent can control the app. Not checked and nothing found read differently; the label
/// and link come from the best entry (official MCP, community MCP from 5 stars, CLI, API) and every entry with a label is in the hover text.
/// A label with stars and a licence is long: it wraps inside a width of its own, so it does not widen the
/// table column or push the platform icons off a card (`short_mcp` is the card, `width` the room it has).
fn agent_control(ui: &mut egui::Ui, app: &curated::App, short_mcp: bool, width: f32) {
    let Some(words) = agent_words(app, short_mcp) else {
        // No label (only a community MCP under 5 stars): an empty cell, so a table row keeps its columns.
        ui.allocate_space(egui::Vec2::ZERO);
        return;
    };
    match app.agent_control() {
        AgentControl::Unchecked => {
            ui.label(words);
        }
        AgentControl::NoneFound(found) => {
            wrapped_link(ui, width, words, &found.source).on_hover_text(&found.verified_at);
        }
        AgentControl::Found(entries) => {
            if let Some((best, _)) = best_label(entries) {
                let hover = entries.iter().filter_map(agent_entry_line).collect::<Vec<_>>().join("\n");
                wrapped_link(ui, width, words, best.source()).on_hover_text(hover);
            }
        }
    }
}

/// The words of an app's agent control label, or none when it has no label.
fn agent_words(app: &curated::App, short_mcp: bool) -> Option<String> {
    match app.agent_control() {
        AgentControl::Unchecked => Some(tl!("Control unverified").to_owned()),
        AgentControl::NoneFound(_) => Some(tl!("No API, CLI or MCP found").to_owned()),
        AgentControl::Found(entries) => best_label(entries).map(|(_, label)| agent_label_text(label, short_mcp)),
    }
}

/// A link at most `width` points wide whose text wraps, even inside a row that does not. It is laid out once to
/// learn its size and then placed as one widget of that size, so the row centres it like the text beside it.
fn wrapped_link(ui: &mut egui::Ui, width: f32, text: impl Into<egui::WidgetText>, url: impl ToString) -> egui::Response {
    let text = text.into();
    let size = text.clone().into_galley(ui, Some(egui::TextWrapMode::Wrap), width, egui::TextStyle::Body).size();
    // One point more than the text, so rounding does not wrap it a line earlier than measured. A left-aligned
    // layout, not `add_sized`: that one justifies the lines of a wrapped label and spreads its letters.
    ui.allocate_ui_with_layout(size + egui::vec2(1.0, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        ui.add(egui::Hyperlink::from_label_and_url(text, url))
    })
    .inner
}

/// The width of the agent control cell in the table, in points, and the least a card gives it beside the platform icons.
const TABLE_AGENT_WIDTH: f32 = 110.0;
/// The side of a platform icon on a card, in points.
const PLATFORM_ICON: f32 = 15.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// A card shows the licence of every community MCP it labels, and says so when it has none. The test compares
    /// with the same translated strings, so it holds in every language.
    #[test]
    fn a_community_mcp_label_shows_stars_and_licence() {
        for license in ["GPL-2.0", "GPL-3.0", "AGPL-3.0", "MIT"] {
            for short in [false, true] {
                let text = agent_label_text(Label::CommunityMcp { stars: 120, license: Some(license) }, short);
                assert_eq!(text, format!("{} · ★ 120 · {license}", tl!("Community MCP")));
            }
        }
        let text = agent_label_text(Label::CommunityMcp { stars: 120, license: None }, false);
        assert!(text.ends_with(tl!("License not stated")), "{text}");
        assert_ne!(tl!("Community MCP"), tl!("MCP available"));
    }

    /// An app with nothing to show still takes its cell: in a table the cells after it must not move left.
    #[test]
    fn an_app_with_no_label_keeps_the_columns_of_its_row() {
        let apps = curated::apps();
        let without = apps.iter().find(|app| matches!(app.agent_control(), AgentControl::Found(entries) if best_label(entries).is_none()));
        let with = apps.iter().find(|app| matches!(app.agent_control(), AgentControl::Found(entries) if best_label(entries).is_some()));
        let (without, with) =
            (without.expect("the catalog has an app whose only MCP is under 5 stars"), with.expect("the catalog has labelled apps"));
        let mut harness = egui_kittest::Harness::builder().with_size(egui::vec2(600.0, 300.0)).build_ui_state(
            |ui, marks: &mut Vec<f32>| {
                marks.clear();
                egui::Grid::new("table").show(ui, |ui| {
                    for app in [with, without] {
                        agent_control(ui, app, false, TABLE_AGENT_WIDTH);
                        marks.push(ui.label("next column").rect.left());
                        ui.end_row();
                    }
                });
            },
            Vec::new(),
        );
        harness.run_steps(4); // The grid learns its column widths from the frame before.
        let marks = harness.state();
        assert_eq!(marks.len(), 2);
        assert!((marks[1] - marks[0]).abs() < 0.5, "the cell after a label-less app moved: {marks:?}");
    }

    #[test]
    fn an_official_mcp_keeps_its_plain_label() {
        assert_eq!(agent_label_text(Label::Mcp, false), tl!("MCP available"));
        assert_eq!(agent_label_text(Label::Mcp, true), "MCP");
    }
}
