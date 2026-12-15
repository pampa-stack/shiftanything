//! Local desktop launcher with approved native lifecycle operations.
#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod ai_install;
mod app_restart;
mod catalog_links;
mod catalog_list;
mod discovery;
mod favorites;
mod github_stats;
mod launcher_update;
mod local_api;
mod media;
mod session;
mod shifter;
mod startup;
#[cfg(target_os = "macos")]
mod verification;
use artcraft_launcher_core::automation::{Operation, Request};
use artcraft_launcher_core::mcp_config::{McpConfigFormat, catalog_config};
use serde::{Deserialize, Serialize};
use session::NativeState;
use std::sync::Mutex;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum SocialLink {
    Website,
    Linkedin,
    Instagram,
    X,
    Discord,
    Github,
    Releases,
}
impl SocialLink {
    fn url(&self) -> &'static str {
        match self {
            Self::Website => "https://promptica.it/",
            Self::Linkedin => "https://www.linkedin.com/company/promptica/",
            Self::Instagram => "https://www.instagram.com/promptica_ai",
            Self::X => "https://x.com/Pampaeyes",
            Self::Discord => "https://discord.gg/Xrg2kksz2m",
            Self::Github => "https://github.com/pampa-stack/shiftanything",
            Self::Releases => "https://github.com/pampa-stack/shiftanything/releases",
        }
    }
}
#[tauri::command]
fn open_social_link(link: SocialLink) -> Result<(), String> {
    dispatch_social_link(link, artcraft_launcher_native::process::open)
}
#[tauri::command]
fn open_catalog_link(app_id: String, target: String) -> Result<(), String> {
    catalog_links::open(&app_id, &target)
}
fn dispatch_social_link(link: SocialLink, opener: impl FnOnce(&std::ffi::OsStr) -> Result<(), String>) -> Result<(), String> {
    opener(std::ffi::OsStr::new(link.url()))?;
    eprintln!("EXTERNAL_LINK_REQUESTED {}", link.url());
    Ok(())
}
#[tauri::command]
async fn repo_catalog() -> Result<tauri::ipc::Response, String> {
    use artcraft_launcher_core::shift_catalog::{MAX_REPO_FILE_BYTES, RELEASE_ASSET_PREFIX, REPO_ASSET_URL, verify_repo_payload};

    tauri::async_runtime::spawn_blocking(|| {
        let http = artcraft_launcher_native::http::Http::new()?;
        let file = http
            .get_release_asset(REPO_ASSET_URL, RELEASE_ASSET_PREFIX, MAX_REPO_FILE_BYTES, std::time::Duration::from_secs(20))?
            .ok_or("Repository catalog unavailable")?;
        let body = verify_repo_payload(&file).map_err(|why| format!("Repository catalog rejected: {why:?}"))?;
        Ok(tauri::ipc::Response::new(body.to_vec()))
    })
    .await
    .map_err(|why| why.to_string())?
}
#[tauri::command]
fn open_repo_link(url: String) -> Result<(), String> {
    if !artcraft_launcher_core::shift_cards::is_github_repository(&url) {
        return Err("Invalid repository link".into());
    }
    artcraft_launcher_native::process::open(std::ffi::OsStr::new(&url))
}
#[tauri::command]
fn catalog_snapshot() -> Result<serde_json::Value, String> {
    eprintln!("Native catalog requested");
    Ok(serde_json::Value::Array(artcraft_launcher_core::curated::snapshot_values()))
}
/// The AI section's entries, the programs they are compatible with and the categories (#115). Read-only, no argument.
/// A broken `ai.json` is an error the page shows in the section, never an empty list.
#[tauri::command]
fn ai_snapshot() -> Result<serde_json::Value, String> {
    use artcraft_launcher_core::ai_catalog;
    let catalog = ai_catalog::catalog().map_err(str::to_owned)?;
    Ok(serde_json::json!({
        "checked_on": catalog.checked_on,
        "entries": catalog.entries,
        "programs": ai_catalog::programs().map_err(str::to_owned)?.programs,
        "categories": ai_catalog::categories().map_err(str::to_owned)?.categories,
    }))
}
#[tauri::command]
fn discovery_data() -> Result<serde_json::Value, String> {
    discovery::data()
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum McpClient {
    Codex,
    ClaudeCode,
    Cursor,
    VsCode,
    OpenCode,
}

impl McpClient {
    fn docs(&self) -> &'static str {
        match self {
            Self::Codex => "https://developers.openai.com/codex/mcp",
            Self::ClaudeCode => "https://code.claude.com/docs/en/mcp",
            Self::Cursor => "https://cursor.com/docs/mcp",
            Self::VsCode => "https://code.visualstudio.com/docs/agent-customization/mcp-servers",
            Self::OpenCode => "https://opencode.ai/docs/mcp-servers/",
        }
    }

    fn format(&self) -> McpConfigFormat {
        match self {
            Self::Codex => McpConfigFormat::CodexToml,
            Self::ClaudeCode | Self::Cursor => McpConfigFormat::Json,
            Self::VsCode => McpConfigFormat::VsCode,
            Self::OpenCode => McpConfigFormat::OpenCode,
        }
    }
}

#[tauri::command]
fn mcp_configuration(client: McpClient, state: tauri::State<'_, Mutex<NativeState>>) -> Result<String, String> {
    if !state.lock().map_err(|error| error.to_string())?.lifecycle_enabled() {
        return Err("MCP setup requires an active lifecycle profile".into());
    }
    catalog_config(client.format(), &artcraft_launcher_native::automation::configuration()?)
}
#[tauri::command]
fn mcp_connection(state: tauri::State<'_, Mutex<NativeState>>) -> Result<bool, String> {
    if !state.lock().map_err(|error| error.to_string())?.lifecycle_enabled() {
        return Ok(false);
    }
    artcraft_launcher_native::automation::connection()
}
#[tauri::command]
fn open_mcp_docs(client: McpClient) -> Result<(), String> {
    artcraft_launcher_native::process::open(std::ffi::OsStr::new(client.docs()))
}
#[tauri::command]
fn native_snapshot(
    state: tauri::State<'_, Mutex<NativeState>>,
    updater: tauri::State<'_, launcher_update::LauncherUpdater>,
) -> Result<session::Snapshot, String> {
    // Asked before the native lock is taken, so the two locks are never held together.
    let launcher_update = updater.agent_view();
    let mut state = state.lock().map_err(|e| e.to_string())?;
    let snapshot = state.snapshot(launcher_update);
    if state.isolated_profile() {
        artcraft_launcher_native::paths::write_atomic(
            &state.diagnostics.join("native-state.json"),
            &serde_json::to_vec_pretty(&snapshot).map_err(|e| e.to_string())?,
        )?;
    }
    Ok(snapshot)
}
#[tauri::command]
fn request_native_action(operation: Operation, apps: Vec<String>, state: tauri::State<'_, Mutex<NativeState>>) -> Result<Request, String> {
    state.lock().map_err(|e| e.to_string())?.request(operation, apps)
}
#[tauri::command]
async fn decide_native_action(request_id: String, approve: bool, open_after_install: Option<bool>, app: tauri::AppHandle) -> Result<(), String> {
    let state = app.state::<Mutex<NativeState>>();
    let bundles = state.lock().map_err(|e| e.to_string())?.begin_decision(&request_id, approve)?;
    let quit_results = if bundles.is_empty() {
        Default::default()
    } else {
        let ids: Vec<_> = bundles.keys().cloned().collect();
        match tauri::async_runtime::spawn_blocking(move || app_restart::quit_for_update(&bundles)).await {
            Ok(results) => results,
            Err(error) => ids.into_iter().map(|id| (id, Err(error.to_string()))).collect(),
        }
    };
    state.lock().map_err(|e| e.to_string())?.decide(&request_id, approve, open_after_install.unwrap_or(false), quit_results)
}
#[tauri::command]
fn decide_consent(app_id: String, sha256: String, approve: bool, state: tauri::State<'_, Mutex<NativeState>>) -> Result<(), String> {
    state.lock().map_err(|e| e.to_string())?.decide_consent(&app_id, &sha256, approve)
}
#[tauri::command]
async fn decide_ai_action(request_id: String, approve: bool, app: tauri::AppHandle) -> Result<(), String> {
    let state = app.state::<Mutex<NativeState>>();
    let work = state.lock().map_err(|e| e.to_string())?.begin_ai_decision(&request_id, approve)?;
    let Some((request, roots)) = work else { return Ok(()) };
    let entry = request.entry.clone();
    let result = match tauri::async_runtime::spawn_blocking(move || roots.execute_confirmed(&request)).await {
        Ok(outcome) => outcome,
        Err(error) => Err(error.to_string()),
    };
    state.lock().map_err(|e| e.to_string())?.finish_ai_decision(&request_id, &entry, result)
}
#[tauri::command]
fn check_native_updates(state: tauri::State<'_, Mutex<NativeState>>) -> Result<(), String> {
    state.lock().map_err(|error| error.to_string())?.check_updates()
}
#[tauri::command]
fn set_favorite(app_id: String, favorite: bool, state: tauri::State<'_, Mutex<NativeState>>) -> Result<std::collections::BTreeSet<String>, String> {
    state.lock().map_err(|error| error.to_string())?.favorites.set(app_id, favorite)
}
#[derive(Deserialize, Serialize)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}
#[derive(Deserialize, Serialize)]
struct Card {
    id: String,
    rect: Rect,
    preview: Rect,
    logo_loaded: bool,
    preview_loaded: bool,
}
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Language {
    It,
    En,
}
impl Language {
    fn code(self) -> &'static str {
        match self {
            Self::It => "it",
            Self::En => "en",
        }
    }
}
#[tauri::command]
fn set_language(language: Language, state: tauri::State<'_, Mutex<NativeState>>) -> Result<(), String> {
    let state = state.lock().map_err(|error| error.to_string())?;
    artcraft_launcher_native::paths::write_atomic(&state.diagnostics.join(startup::LANGUAGE_FILE), language.code().as_bytes())
}
#[derive(Deserialize, Serialize)]
struct VisualReport {
    language: Language,
    viewport: Rect,
    header: Rect,
    toolbar: Rect,
    rail: Rect,
    navigation: Vec<String>,
    cards: Vec<Card>,
}
// A bounded diagnostic write to one fixed file in this proof's private profile. No path argument.
#[tauri::command]
fn record_visual_metrics(report: VisualReport, state: tauri::State<'_, Mutex<NativeState>>) -> Result<(), String> {
    let ai = artcraft_launcher_core::ai_catalog::catalog().map(|catalog| catalog.entries.len()).unwrap_or(0);
    if report.cards.len() > artcraft_launcher_core::curated::apps().len() + ai
        || report.navigation.len() > 8
        || report.navigation.iter().any(|s| s.len() > 80)
        || report.cards.iter().any(|card| {
            !artcraft_launcher_core::curated::apps().iter().any(|app| app.id == card.id)
                && artcraft_launcher_core::ai_catalog::entry(&card.id).is_none()
        })
    {
        return Err("Invalid visual report".into());
    }
    let state = state.lock().map_err(|e| e.to_string())?;
    if !state.isolated_profile() {
        return Err("Visual metrics require a verification profile".into());
    }
    let path = state.diagnostics.join(format!("visual-{}.json", report.language.code()));
    artcraft_launcher_native::paths::write_atomic(&path, &serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?)
}
fn local_navigation(url: &tauri::Url) -> bool {
    let local_origin =
        (url.scheme() == "tauri" && url.host_str() == Some("localhost")) || (url.scheme() == "http" && url.host_str() == Some("tauri.localhost"));
    local_origin && matches!(url.path(), "/index.html" | "/it.html" | "/en.html") && url.query().is_none()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(launch) = startup::start(std::env::args_os().skip(1).collect())? else { return Ok(()) };
    // Package replacement can invalidate current_exe() on the old process.
    let executable = std::env::current_exe();
    let isolated = launch.isolated;
    let capture_window = launch.capture_window;
    let lifecycle = launch.lifecycle;
    // The verified-apps list is chosen once, before anything reads it (at most 3 seconds of waiting).
    catalog_list::init(isolated, &launch.root);
    let state = NativeState::new(launch.root.clone(), lifecycle, isolated)?;
    state.close_images_left_open();
    let api = std::sync::Arc::new(local_api::LocalApi::new(&launch.root, lifecycle, isolated)?);
    let api_at_start = api.clone();
    let api_at_exit = api.clone();
    let api_for_updates = api.clone();
    let catalog_media = media::Media::new(state.catalog_media(), state.creator_media());
    let project_stats = github_stats::Store::new(&launch.root);
    println!("DESKTOP_PID={}", std::process::id());
    let page = format!("{}.html", launch.language);
    let webview_directory = launch.root.join("webview");
    let mut context = tauri::generate_context!();
    let launcher_updater = launcher_update::configure(&mut context, isolated);
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.activate_ignoring_other_apps(false);
    let exit_code = builder
        .manage(Mutex::new(state))
        .manage(catalog_media)
        .manage(project_stats)
        .manage(launcher_updater)
        .manage(api)
        .invoke_handler(tauri::generate_handler![
            catalog_snapshot,
            ai_snapshot,
            ai_install::ai_install_states,
            ai_install::ai_install_overview,
            ai_install::ai_update_states,
            ai_install::ai_update,
            ai_install::ai_install,
            ai_install::ai_remove,
            ai_install::ai_undo,
            ai_install::ai_choose_folder,
            ai_install::ai_open_folder,
            media::fetch_catalog_media,
            media::fetch_creator_image,
            discovery_data,
            github_stats::project_stats,
            open_social_link,
            open_catalog_link,
            open_repo_link,
            repo_catalog,
            native_snapshot,
            record_visual_metrics,
            request_native_action,
            decide_native_action,
            decide_ai_action,
            decide_consent,
            set_favorite,
            set_language,
            check_native_updates,
            launcher_update::launcher_update_state,
            launcher_update::launcher_update_check,
            launcher_update::launcher_update_install,
            launcher_update::launcher_update_restart,
            mcp_configuration,
            mcp_connection,
            open_mcp_docs,
            shifter::shifter_workspace,
            shifter::compare_shifter,
            shifter::open_shifter_source,
            local_api::local_api_state,
            local_api::local_api_set_enabled,
            local_api::local_api_create_key,
            local_api::local_api_revoke_key
        ])
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(if capture_window { tauri::ActivationPolicy::Accessory } else { tauri::ActivationPolicy::Regular });
            WebviewWindowBuilder::new(app, "proof", WebviewUrl::App(page.into()))
                .title(if isolated { "Sh*ftAnything · Tauri proof" } else { "Sh*ftAnything" })
                .inner_size(1440.0, 900.0)
                .resizable(!capture_window)
                .decorations(!capture_window)
                .focused(!isolated)
                .incognito(isolated)
                .data_directory(webview_directory)
                .initialization_script(catalog_list::page_script())
                .on_navigation(local_navigation)
                .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
                .build()?;
            launcher_update::start(app.handle())?;
            api_for_updates.attach_updates(std::sync::Arc::new(launcher_update::ForAgents(app.handle().clone())));
            // Reading the keyring may wait on a system prompt: never on the main thread.
            std::thread::spawn(move || api_at_start.ensure());
            println!("Local-only window created; native lifecycle enabled: {lifecycle}");
            Ok(())
        })
        .build(context)?
        .run_return(|_, _| {});
    api_at_exit.stop();
    if exit_code == launcher_update::RESTART_EXIT_CODE {
        // The new process must be able to acquire the same desktop instance lock.
        drop(launch);
        startup::relaunch(&executable?)?;
    } else if exit_code != 0 {
        std::process::exit(exit_code);
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    #[test]
    fn social_opener_accepts_only_closed_ids_and_propagates_failure() {
        for (id, url) in [
            ("website", "https://promptica.it/"),
            ("linkedin", "https://www.linkedin.com/company/promptica/"),
            ("instagram", "https://www.instagram.com/promptica_ai"),
            ("x", "https://x.com/Pampaeyes"),
            ("discord", "https://discord.gg/Xrg2kksz2m"),
        ] {
            let link: super::SocialLink = serde_json::from_value(serde_json::json!(id)).unwrap();
            let mut opened = None;
            super::dispatch_social_link(link, |target| {
                opened = Some(target.to_owned());
                Ok(())
            })
            .unwrap();
            assert_eq!(opened.as_deref(), Some(std::ffi::OsStr::new(url)));
        }
        for value in ["https://example.com/", "file:///tmp/private", "--args", "unknown", "Discord", "reddit"] {
            assert!(serde_json::from_value::<super::SocialLink>(serde_json::json!(value)).is_err());
        }
        let error = super::dispatch_social_link(super::SocialLink::Discord, |_| Err("opener unavailable".into())).unwrap_err();
        assert_eq!(error, "opener unavailable");
    }
    #[test]
    fn only_exact_embedded_documents_can_navigate() -> Result<(), Box<dyn std::error::Error>> {
        for local in ["tauri://localhost/it.html", "tauri://localhost/en.html", "http://tauri.localhost/index.html"] {
            assert!(super::local_navigation(&tauri::Url::parse(local)?));
        }
        for foreign in [
            "https://github.com/",
            "https://tauri.localhost/it.html",
            "tauri://localhost/unknown.html",
            "tauri://localhost/it.html?url=https://example.com",
            "file:///etc/passwd",
            "tauri://other/it.html",
        ] {
            assert!(!super::local_navigation(&tauri::Url::parse(foreign)?));
        }
        Ok(())
    }
}
