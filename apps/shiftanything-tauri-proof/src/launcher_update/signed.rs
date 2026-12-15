#[cfg(target_os = "linux")]
use super::deb;
use super::{CheckError, MANUAL_UPDATE};
use base64::{Engine as _, engine::general_purpose::STANDARD};
#[cfg(not(windows))]
use std::path::Path;
use std::path::PathBuf;
#[cfg(not(windows))]
use std::process::Command;
use std::time::Duration;
use tauri::{AppHandle, Context, Url, Wry};
use tauri_plugin_updater::{Update, UpdaterExt};

/// A download is cut when no byte arrives for this long, so a slow line that is still alive finishes.
const DOWNLOAD_IDLE: Duration = Duration::from_secs(30);
/// Time to reach the server before the first byte; the same for the check and the download.
const CONNECT_LIMIT: Duration = Duration::from_secs(15);
/// The longest a whole download may take, however alive the line is. It bounds time and nothing else:
/// the updater plugin keeps the whole body in memory and checks the signature only at the end, so a
/// server that never stops sending is held back by this and the idle limit, not by a size.
const DOWNLOAD_TOTAL: Duration = Duration::from_secs(30 * 60);

const ENDPOINT: Option<&str> = option_env!("SHIFT_LAUNCHER_UPDATE_ENDPOINT");
/// The update key of every build: `packaging/updater-public-key.txt`. `SHIFT_LAUNCHER_UPDATE_PUBKEY` only says that a build
/// has an update channel (build.rs refuses a value other than this file), so no build can compile another key.
const RECORDED_PUBLIC_KEY: &str = include_str!("../../../../packaging/updater-public-key.txt");
const PUBLIC_KEY: Option<&str> = compiled_key(option_env!("SHIFT_LAUNCHER_UPDATE_PUBKEY"));

const fn compiled_key(channel_key: Option<&str>) -> Option<&'static str> {
    match channel_key {
        Some(_) => Some(RECORDED_PUBLIC_KEY),
        None => None,
    }
}
#[cfg(target_os = "macos")]
const TARGET: &str = "darwin-aarch64";
#[cfg(target_os = "linux")]
const TARGET: &str = "linux-x86_64-deb";
#[cfg(windows)]
const TARGET: &str = "windows-x86_64";

#[derive(Clone)]
pub(super) struct Channel {
    /// The update file of THIS copy's key: `latest-<key ID>.json` (see `manifest_url`).
    endpoint: Url,
    /// The ID of the compiled key, in the form minisign prints (`9BEADA6A1F5971CC`).
    key_id: String,
    /// Debug proof builds only: the endpoint is a loopback server with a self-made certificate.
    trust_loopback: bool,
}

/// The ID of a minisign public key (the Tauri form: base64 of the two-line text), as minisign prints it.
fn key_id(public_key: &str) -> Option<String> {
    let text = STANDARD.decode(public_key.trim()).ok()?;
    let record = STANDARD.decode(std::str::from_utf8(&text).ok()?.lines().nth(1)?).ok()?;
    (record.len() == 42 && record.starts_with(b"Ed")).then(|| record[2..10].iter().rev().map(|byte| format!("{byte:02X}")).collect())
}

/// The ID of the key that made a signature (the contents of a `.sig` file, base64 of four lines): bytes 2..10 of its record.
fn signature_key_id(signature: &str) -> Option<String> {
    let text = STANDARD.decode(signature.trim()).ok()?;
    let record = STANDARD.decode(std::str::from_utf8(&text).ok()?.lines().nth(1)?).ok()?;
    (record.len() == 74 && (record.starts_with(b"ED") || record.starts_with(b"Ed")))
        .then(|| record[2..10].iter().rev().map(|byte| format!("{byte:02X}")).collect())
}

/// Every key has its own update file next to the compiled `latest.json` address: `latest-<key ID>.json`. A key that changes later
/// gets its own file, so a copy that trusts the old key keeps reading the file signed with it, and never one it cannot verify (#497).
fn manifest_url(endpoint: &Url, key_id: &str) -> Option<Url> {
    let mut url = endpoint.clone();
    let mut segments = url.path_segments()?.map(str::to_owned).collect::<Vec<_>>();
    if segments.last().map(String::as_str) != Some("latest.json") {
        return None;
    }
    *segments.last_mut()? = format!("latest-{key_id}.json");
    url.set_path(&segments.join("/"));
    Some(url)
}

fn channel<'a>(endpoint: Option<&str>, public_key: Option<&'a str>) -> Result<(Channel, &'a str), &'static str> {
    let (endpoint, public_key) = match (endpoint, public_key) {
        (None, None) => return Err("channel_disabled"),
        (Some(endpoint), Some(public_key)) => (endpoint, public_key.trim()),
        _ => return Err("channel_invalid"),
    };
    let endpoint = Url::parse(endpoint).map_err(|_| "channel_invalid")?;
    if !trusted_url(&endpoint) || endpoint.query().is_some() {
        return Err("channel_invalid");
    }
    let decoded = STANDARD.decode(public_key).map_err(|_| "channel_invalid")?;
    let decoded = std::str::from_utf8(&decoded).map_err(|_| "channel_invalid")?;
    minisign_verify::PublicKey::decode(decoded).map_err(|_| "channel_invalid")?;
    let key_id = key_id(public_key).ok_or("channel_invalid")?;
    let endpoint = manifest_url(&endpoint, &key_id).ok_or("channel_invalid")?;
    Ok((Channel { endpoint, key_id, trust_loopback: false }, public_key))
}

fn trusted_url(url: &Url) -> bool {
    url.scheme() == "https" && url.has_host() && url.username().is_empty() && url.password().is_none() && url.fragment().is_none()
}

/// Packages come from the same host that serves the signed manifest.
fn trusted_download(endpoint: &Url, download: &Url) -> bool {
    trusted_url(download) && download.host_str() == endpoint.host_str() && download.port_or_known_default() == endpoint.port_or_known_default()
}

pub(super) fn check_packaged_channel() -> Result<(), &'static str> {
    let (channel, _) = channel(ENDPOINT, PUBLIC_KEY)?;
    println!("{TARGET} {}", channel.endpoint);
    Ok(())
}

pub(super) fn configure(context: &mut Context<Wry>, isolated: bool) -> Result<Channel, &'static str> {
    if isolated {
        return Err("channel_disabled");
    }
    let proof_key = proof_public_key();
    let (mut channel, public_key) = channel(ENDPOINT, proof_key.as_deref().or(PUBLIC_KEY))?;
    channel.trust_loopback = proof_key.is_some() && loopback(&channel.endpoint);
    if !check_only_proof() {
        installed_path().map_err(|_| "installation_unsupported")?;
    }
    context.config_mut().plugins.0.insert("updater".into(), plugin_config(public_key, channel.trust_loopback));
    Ok(channel)
}

/// Debug builds only, with `SHIFT_UPDATE_CHECK_PROOF=1`: a test key (`SHIFT_UPDATE_PROOF_PUBKEY`, a Tauri public key) in place of the
/// compiled one, so a proof can sign its update files with a key made for the test and never with a real one. A release build has no
/// such code: it is compiled only where debug assertions are on.
#[cfg(debug_assertions)]
fn proof_public_key() -> Option<String> {
    check_only_proof().then(|| std::env::var("SHIFT_UPDATE_PROOF_PUBKEY").ok()).flatten()
}
#[cfg(not(debug_assertions))]
fn proof_public_key() -> Option<String> {
    None
}

fn loopback(url: &Url) -> bool {
    matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"))
}

/// A debug build started with `SHIFT_UPDATE_CHECK_PROOF=1` checks for updates even where it is not the installed package, so a
/// proof can watch a real check on a plain build. Installing still needs the installed package (`install` asks `installed_path`)
/// and refuses. A release build has no such branch.
fn check_only_proof() -> bool {
    cfg!(debug_assertions) && std::env::var_os("SHIFT_UPDATE_CHECK_PROOF").is_some_and(|value| value == "1")
}

/// The updater plugin's settings. Its `Config` accepts unknown keys, so a misspelt flag would be dropped silently.
fn plugin_config(public_key: &str, trust_loopback: bool) -> serde_json::Value {
    serde_json::json!({
        "pubkey": public_key,
        "requireSignedVersion": true,
        // Only a debug proof against its own loopback server (`Channel::trust_loopback`); false in every shipped build.
        "dangerousAcceptInvalidCerts": trust_loopback,
    })
}

/// The limits on every request of the updater, the download included: how long to reach the server and
/// how long a connection may be silent. The caller sets `https_only` before this.
fn limits(client: reqwest::ClientBuilder, idle: Duration) -> reqwest::ClientBuilder {
    client.connect_timeout(CONNECT_LIMIT).read_timeout(idle)
}

/// A body that arrived whole but is not what was asked for (not JSON) against one that did not arrive whole: `reqwest` calls
/// both a decode error, and only the first has the JSON parser's error among its causes.
fn unreadable_content(error: &reqwest::Error) -> bool {
    let mut cause = std::error::Error::source(error);
    while let Some(inner) = cause {
        if inner.is::<serde_json::Error>() {
            return true;
        }
        cause = inner.source();
    }
    false
}

/// Why a check failed, in a word the window can say to anyone: `network` (no complete answer from the server: nothing
/// reached, or the line stopped before the answer was whole), `server` (it answered, with an error status, a file that cannot
/// be read, or none for this platform: for us, GitHub) or `other`. The plugin does not check any signature here: that happens at the download.
fn classify(error: &tauri_plugin_updater::Error) -> &'static str {
    use tauri_plugin_updater::Error;
    match error {
        Error::Reqwest(error)
            if error.is_connect()
                || error.is_timeout()
                || error.is_request()
                || error.is_body()
                || (error.is_decode() && !unreadable_content(error)) =>
        {
            "network"
        }
        // The server was reached and what came back is wrong. A client that could not even be built (no certificate store, a bad
        // address) is ours, not GitHub's: it stays `other`.
        Error::Reqwest(error) if error.is_decode() || error.is_status() || error.is_redirect() => "server",
        Error::ReleaseNotFound
        | Error::TargetNotFound(_)
        | Error::TargetsNotFound(_)
        | Error::Serialization(_)
        | Error::Semver(_)
        | Error::Network(_) => "server",
        _ => "other",
    }
}

pub(super) async fn check(app: &AppHandle, channel: Channel) -> Result<Option<Update>, CheckError> {
    let builder = app.updater_builder();
    // Keep the launcher usable if Windows refuses to start the setup; a successful start exits the process.
    #[cfg(windows)]
    let builder = builder.on_before_exit(|| {});
    let invalid_channel = |_| CheckError { code: "channel_invalid", reason: "other" };
    let updater = builder
        .endpoints(vec![channel.endpoint.clone()])
        .map_err(invalid_channel)?
        .timeout(Duration::from_secs(15))
        .target(TARGET)
        .configure_client(|client| limits(client.https_only(true), DOWNLOAD_IDLE))
        .build()
        .map_err(invalid_channel)?;
    let mut update = match updater.check().await {
        Ok(update) => update,
        // The plugin ends with `ReleaseNotFound` after any answer that is not a success. Only a file that is not there (404) means this
        // copy has no update file for its key; a server error is the server's, and is told as that.
        Err(tauri_plugin_updater::Error::ReleaseNotFound)
            if file_is_missing(limits(client_for(&channel), DOWNLOAD_IDLE), &channel.endpoint).await =>
        {
            return Err(CheckError { code: MANUAL_UPDATE, reason: "manual" });
        }
        Err(error) => return Err(CheckError { code: "check_failed", reason: classify(&error) }),
    };
    if let Some(update) = &mut update {
        if !trusted_download(&channel.endpoint, &update.download_url) {
            return Err(CheckError { code: "release_invalid", reason: "release" });
        }
        // A file signed by another key than the one compiled in cannot be installed by this copy: say so now, not after the download.
        if update.signature.trim().is_empty() || signature_key_id(&update.signature).as_deref() != Some(channel.key_id.as_str()) {
            return Err(CheckError { code: MANUAL_UPDATE, reason: "manual" });
        }
        update.timeout = Some(DOWNLOAD_TOTAL);
    }
    Ok(update)
}

fn client_for(channel: &Channel) -> reqwest::ClientBuilder {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(15)).user_agent("ShiftAnything-update-check");
    if channel.trust_loopback { client.danger_accept_invalid_certs(true) } else { client.https_only(true) }
}

/// Whether the server says the update file is not there (404 or 410). Any other answer, or none, is not «missing».
async fn file_is_missing(client: reqwest::ClientBuilder, url: &Url) -> bool {
    let Ok(client) = client.build() else { return false };
    client.get(url.clone()).send().await.is_ok_and(|response| matches!(response.status().as_u16(), 404 | 410))
}

/// Why a download failed, as the window says it. A signature that does not verify (or does not name the signed version) means
/// this copy cannot take this update at all: the same word as a file signed by another key. The rest is the line or the disk.
fn install_error(error: &tauri_plugin_updater::Error) -> &'static str {
    use tauri_plugin_updater::Error;
    match error {
        Error::Minisign(_) | Error::Base64(_) | Error::SignatureUtf8(_) | Error::SignedVersionMismatch { .. } | Error::MissingSignedVersion => {
            MANUAL_UPDATE
        }
        _ => "download_or_signature_failed",
    }
}

/// A downloaded package whose signature and signed version the updater plugin verified.
/// macOS and Linux apply it at once; Windows keeps the setup until the launcher is idle.
pub(super) struct Staged {
    #[cfg(windows)]
    update: Update,
    #[cfg(windows)]
    bytes: Vec<u8>,
}

pub(super) async fn install(update: Update) -> Result<Staged, &'static str> {
    let path = installed_path().map_err(|_| "installation_unsupported")?;
    let bytes = update.download(|_, _| {}, || {}).await.map_err(|error| install_error(&error))?;
    #[cfg(windows)]
    {
        let _ = path;
        if !nsis_setup(&bytes) {
            return Err("release_invalid");
        }
        Ok(Staged { update, bytes })
    }
    #[cfg(not(windows))]
    {
        tauri::async_runtime::spawn_blocking(move || apply(&path, &update.version, &bytes)).await.map_err(|_| "installation_failed")??;
        Ok(Staged {})
    }
}

/// Starts the updated launcher. Returns only when that could not start.
pub(super) fn finish(app: &AppHandle, staged: Staged) -> Result<(), &'static str> {
    #[cfg(windows)]
    {
        let _ = app;
        // The plugin runs the setup with /P /UPDATE /R: it waits for this process, replaces the
        // installed files and starts the new version. On success the plugin exits this process.
        staged.update.install(&staged.bytes).map_err(|_| "installation_failed")
    }
    #[cfg(not(windows))]
    {
        let _ = staged;
        app.exit(super::RESTART_EXIT_CODE);
        Ok(())
    }
}

#[cfg(any(windows, test))]
fn nsis_setup(bytes: &[u8]) -> bool {
    // A PE image carrying the NSIS first-header signature. This only filters the format:
    // the plugin's minisign check of the signed version is what authenticates the package.
    const NSIS: &[u8] = b"\xEF\xBE\xAD\xDENullsoftInst";
    bytes.starts_with(b"MZ") && bytes.windows(NSIS.len()).any(|window| window == NSIS)
}

#[cfg(not(windows))]
fn checked_output(binary: &str, args: &[&str], path: &Path) -> Result<String, &'static str> {
    let output = Command::new(binary).args(args).arg(path).output().map_err(|_| "installation_failed")?;
    if !output.status.success() {
        return Err("installation_failed");
    }
    String::from_utf8(output.stdout).map_err(|_| "installation_failed")
}

#[cfg(target_os = "macos")]
fn installed_path() -> Result<PathBuf, &'static str> {
    if !cfg!(target_arch = "aarch64") {
        return Err("installation_unsupported");
    }
    let exe = std::env::current_exe().and_then(std::fs::canonicalize).map_err(|_| "installation_unsupported")?;
    let macos = exe.parent().filter(|p| p.ends_with("Contents/MacOS")).ok_or("installation_unsupported")?;
    let app = macos.parent().and_then(Path::parent).filter(|p| p.extension().is_some_and(|ext| ext == "app")).ok_or("installation_unsupported")?;
    const ID: &str = "it.promptica.shiftanything";
    if plist_value(app, "CFBundleIdentifier")? != ID
        || exe.file_name().and_then(|p| p.to_str()) != Some(plist_value(app, "CFBundleExecutable")?.as_str())
    {
        return Err("installation_unsupported");
    }
    Ok(app.to_owned())
}

#[cfg(target_os = "macos")]
fn plist_value(app: &Path, key: &str) -> Result<String, &'static str> {
    let plist = app.join("Contents/Info.plist");
    checked_output("/usr/bin/plutil", &["-extract", key, "raw", "-o", "-"], &plist).map(|text| text.trim().to_owned())
}

#[cfg(target_os = "macos")]
fn apply(app: &Path, version: &str, bytes: &[u8]) -> Result<(), &'static str> {
    let parent = app.parent().ok_or("installation_unsupported")?;
    let staging = tempfile::tempdir_in(parent).map_err(|_| "installation_permissions")?;
    let archive = staging.path().join("update.tar.gz");
    std::fs::write(&archive, bytes).map_err(|_| "installation_failed")?;
    let status = Command::new("/usr/bin/tar")
        .arg("--mac-metadata")
        .arg("-xzpf")
        .arg(&archive)
        .arg("-C")
        .arg(staging.path())
        .status()
        .map_err(|_| "release_invalid")?;
    if !status.success() {
        return Err("release_invalid");
    }
    let replacement = staging.path().join("Sh*ftAnything.app");
    if !std::fs::symlink_metadata(&replacement).is_ok_and(|metadata| metadata.is_dir())
        || plist_value(&replacement, "CFBundleIdentifier")? != "it.promptica.shiftanything"
        || plist_value(&replacement, "CFBundleShortVersionString")? != version
        || plist_value(&replacement, "CFBundleExecutable")? != "ShiftAnything"
    {
        return Err("release_invalid");
    }
    let source = Command::new("/usr/bin/codesign").args(["-dv", "--verbose=4"]).arg(app).output().map_err(|_| "installation_failed")?;
    let details = String::from_utf8(source.stderr).map_err(|_| "installation_failed")?;
    let team = details
        .lines()
        .find_map(|line| line.strip_prefix("TeamIdentifier="))
        .filter(|team| team.len() == 10 && team.bytes().all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit()))
        .ok_or("installation_unsupported")?;
    let requirement = format!("=anchor apple generic and identifier \"it.promptica.shiftanything\" and certificate leaf[subject.OU] = \"{team}\"");
    checked_output("/usr/bin/codesign", &["--verify", "--strict", "--deep", "--all-architectures", "-R", &requirement], &replacement)
        .map_err(|_| "release_invalid")?;
    let assessment = Command::new("/usr/sbin/spctl")
        .args(["--assess", "--type", "execute", "--ignore-cache", "--no-cache", "-vv"])
        .arg(&replacement)
        .output()
        .map_err(|_| "release_invalid")?;
    if !assessment.status.success() || !String::from_utf8_lossy(&assessment.stderr).lines().any(|line| line == "source=Notarized Developer ID") {
        return Err("release_invalid");
    }
    let executable = replacement.join("Contents/MacOS/ShiftAnything");
    let description = checked_output("/usr/bin/file", &["-b"], &executable).map_err(|_| "release_invalid")?;
    if !description.contains("Mach-O") || !description.split(|c: char| !c.is_ascii_alphanumeric()).any(|token| token == "arm64") {
        return Err("release_invalid");
    }
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    renameat_with(CWD, app, CWD, &replacement, RenameFlags::EXCHANGE).map_err(|_| "installation_permissions")
}

#[cfg(target_os = "linux")]
fn installed_path() -> Result<PathBuf, &'static str> {
    const PATH: &str = "/usr/bin/shiftanything";
    let exe = std::env::current_exe().and_then(std::fs::canonicalize).map_err(|_| "installation_unsupported")?;
    if !cfg!(target_arch = "x86_64") || exe != Path::new(PATH) || !Path::new("/usr/bin/pkexec").is_file() {
        return Err("installation_unsupported");
    }
    let package = checked_output("/usr/bin/dpkg-query", &["-S"], &exe)?;
    if package.trim() != "shiftanything: /usr/bin/shiftanything" {
        return Err("installation_unsupported");
    }
    if !installed_version(env!("CARGO_PKG_VERSION"))? {
        return Err("installation_unsupported");
    }
    Ok(exe)
}

#[cfg(target_os = "linux")]
fn installed_version(version: &str) -> Result<bool, &'static str> {
    let installed =
        checked_output("/usr/bin/dpkg-query", &["-W", "--showformat=${db:Status-Status}\t${Version}\t${Architecture}"], Path::new("shiftanything"))?;
    Ok(installed == format!("installed\t{version}\tamd64"))
}

#[cfg(target_os = "linux")]
fn apply(exe: &Path, version: &str, bytes: &[u8]) -> Result<(), &'static str> {
    let staging = tempfile::tempdir().map_err(|_| "installation_failed")?;
    let path = staging.path().join("shiftanything.deb");
    std::fs::write(&path, bytes).map_err(|_| "installation_failed")?;
    // Fails before the password prompt when the signed package isn't this release. Root checks again on its own copy.
    deb::describes_this_release(Path::new(deb::DPKG_DEB), &path, version)?;
    // The file above can be rewritten by any process of this user while the prompt is open. Root installs a copy
    // of it that matches the SHA-256 of the bytes verified here, never the file itself (see `deb`).
    let result = Command::new("/usr/bin/pkexec")
        .arg(exe)
        .arg("--install-update-deb")
        .arg(&path)
        .arg(deb::sha256_hex(bytes))
        .arg(version)
        .stdin(std::process::Stdio::null())
        .status()
        .map_err(|_| "installation_failed")?;
    match result.code() {
        Some(0) if installed_version(version)? => Ok(()),
        code => Err(elevated_error(code)),
    }
}

/// What the interface is told when the root half did not install the update. `pkexec` exits 126 when the
/// password prompt is dismissed and 127 when it can't ask; the root half has a code of its own for a package
/// that changed (see `deb::PACKAGE_CHANGED_EXIT_CODE`); everything else is a failed installation.
#[cfg(target_os = "linux")]
fn elevated_error(code: Option<i32>) -> &'static str {
    match code {
        Some(126) => "installation_cancelled",
        Some(127) => "installation_permissions",
        Some(deb::PACKAGE_CHANGED_EXIT_CODE) => "package_changed",
        _ => "installation_failed",
    }
}

#[cfg(windows)]
const UNINSTALL_KEY: &str = concat!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\", env!("SHIFT_WINDOWS_PRODUCT"));

/// Whether the DisplayVersion in our uninstall key still names this installation. The update setup leaves the
/// previous version behind (VM A proofs, #727: the key still says the old version after the files moved on),
/// so a record older than this binary is still ours: the folder, the binary name and the uninstaller, checked
/// by the caller, are what bind the key to our NSIS install. A record from the future, or one that is not a
/// version at all, stays unsupported, so no installation but our own ever passes.
#[cfg(any(windows, test))]
fn registered_version_usable(registered: &str, current: &str) -> bool {
    match (parse_version(registered), parse_version(current)) {
        (Some(registered), Some(current)) => registered <= current,
        (None, _) | (_, None) => false,
    }
}

/// A plain `major.minor.patch` of numbers, the only form our versions take; anything else is not ours to trust.
#[cfg(any(windows, test))]
fn parse_version(version: &str) -> Option<(u64, u64, u64)> {
    let mut parts = version.split('.');
    let triple = (next_number(&mut parts)?, next_number(&mut parts)?, next_number(&mut parts)?);
    parts.next().is_none().then_some(triple)
}

#[cfg(any(windows, test))]
fn next_number(parts: &mut std::str::Split<'_, char>) -> Option<u64> {
    parts.next()?.parse().ok()
}

/// Only the per-user NSIS installation registered for this exact executable can update itself: the folder,
/// the binary name and the uninstaller bind our uninstall key to our install, while the recorded version may
/// lag behind this binary (see `registered_version_usable`).
#[cfg(windows)]
fn installed_path() -> Result<PathBuf, &'static str> {
    if !cfg!(target_arch = "x86_64") {
        return Err("installation_unsupported");
    }
    let exe = std::env::current_exe().and_then(std::fs::canonicalize).map_err(|_| "installation_unsupported")?;
    // Read through the registry API, so no console opens and paths with accented or non-Latin characters compare exactly.
    // A path that is not valid Unicode cannot be read back as a String and fails safe as installation_unsupported.
    let key = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(UNINSTALL_KEY).map_err(|_| "installation_unsupported")?;
    let value = |name: &str| key.get_value::<String, _>(name).map_err(|_| "installation_unsupported");
    let folder = PathBuf::from(value("InstallLocation")?.trim_matches('"'));
    let registered = std::fs::canonicalize(folder.join(value("MainBinaryName")?)).map_err(|_| "installation_unsupported")?;
    let uninstaller = folder.join("uninstall.exe");
    if registered != exe || !uninstaller.is_file() || !registered_version_usable(&value("DisplayVersion")?, env!("CARGO_PKG_VERSION")) {
        return Err("installation_unsupported");
    }
    heal_display_version();
    Ok(exe)
}

/// Writes this binary's version back into our own uninstall key when the update setup left the previous one
/// behind, so «App installate» and the next check see the version that is actually on disk. Best effort: the
/// install above already proved ours, so a key we cannot rewrite never refuses the update; the next start retries.
#[cfg(windows)]
fn heal_display_version() {
    let key = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).create_subkey(UNINSTALL_KEY);
    if let Ok((key, _)) = key {
        let _ = key.set_value("DisplayVersion", &env!("CARGO_PKG_VERSION"));
    }
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "linux")]
    use super::elevated_error;
    use super::{
        DOWNLOAD_IDLE, DOWNLOAD_TOTAL, Duration, MANUAL_UPDATE, STANDARD, channel, classify, file_is_missing, install_error, limits, manifest_url,
        nsis_setup, plugin_config, signature_key_id, trusted_download, trusted_url, unreadable_content,
    };
    use base64::Engine as _;

    #[cfg(target_os = "linux")]
    #[test]
    fn the_codes_of_the_root_half_reach_the_interface_as_different_errors() {
        use super::super::deb::dedicated_exit_code;
        assert_eq!(elevated_error(Some(126)), "installation_cancelled");
        assert_eq!(elevated_error(Some(127)), "installation_permissions");
        for code in [Some(1), Some(100), Some(2), None] {
            assert_eq!(elevated_error(code), "installation_failed");
        }
        // The error the root half reports for a package that changed is the one the interface is told.
        let code = dedicated_exit_code("package_changed");
        assert_eq!(elevated_error(code), "package_changed");
        assert_ne!(elevated_error(code), elevated_error(dedicated_exit_code("installation_failed")));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_interface_explains_in_both_languages_the_errors_the_root_half_and_the_download_can_report() {
        let script = include_str!("../../frontend/native.js");
        let codes = [elevated_error(Some(126)), elevated_error(Some(127)), elevated_error(super::super::deb::dedicated_exit_code("package_changed"))];
        assert_eq!(codes, ["installation_cancelled", "installation_permissions", "package_changed"]);
        for code in codes.into_iter().chain(["release_invalid", "download_or_signature_failed", MANUAL_UPDATE]) {
            let line = script
                .lines()
                .find(|line| line.trim_start().starts_with(&format!("{code}:")))
                .unwrap_or_else(|| panic!("native.js has no text for {code}"));
            let inside =
                line.split_once('[').and_then(|(_, rest)| rest.rsplit_once(']')).map(|(inside, _)| inside).expect("a pair of texts in brackets");
            let (italian, english) = inside.split_once("', '").unwrap_or_else(|| panic!("{code} has two texts: {line}"));
            let (italian, english) = (italian.trim_start_matches('\''), english.trim_end_matches('\''));
            assert!(!italian.is_empty() && !english.is_empty() && italian != english, "{code}: {line}");
        }
    }

    #[test]
    fn the_plugin_reads_the_signed_version_requirement() {
        let config: tauri_plugin_updater::Config = serde_json::from_value(plugin_config("bWluaXNpZ24=", false)).unwrap();
        assert!(config.require_signed_version);
        // A shipped build never trusts a certificate the system does not; only a debug proof against its own loopback server does.
        assert!(!config.dangerous_accept_invalid_certs);
        let proof: tauri_plugin_updater::Config = serde_json::from_value(plugin_config("bWluaXNpZ24=", true)).unwrap();
        assert!(proof.dangerous_accept_invalid_certs && proof.require_signed_version);
        assert_eq!(config.pubkey, "bWluaXNpZ24=");
        assert!(!config.allow_downgrades);
    }

    const URL: &str = "https://example.invalid/latest.json";

    /// The updater plugin prefixes its temp dir and setup file with the Tauri app name, so a name Windows
    /// refuses in a file (VM A proof of #727: `Sh*ftAnything` failed every install with OS error 123) means
    /// no update can ever install on Windows. The brand keeps the asterisk in tauri.conf.json and in the
    /// window title; the name that is effective on Windows comes from tauri.windows.conf.json (auto-loaded by
    /// the CLI) and from the TAURI_CONFIG override the Windows release build merges in.
    #[test]
    fn the_windows_runtime_product_name_is_a_legal_windows_file_name() {
        let conf: serde_json::Value = serde_json::from_str(include_str!("../../tauri.windows.conf.json")).expect("tauri.windows.conf.json parses");
        let name = conf["productName"].as_str().expect("the Windows config names a product");
        assert!(!name.is_empty(), "the Windows product has a name");
        for forbidden in ['<', '>', ':', '"', '/', '\\', '|', '?', '*'] {
            assert!(!name.contains(forbidden), "Windows productName {name:?} holds {forbidden:?}, illegal in Windows file names");
        }
        assert!(name.chars().all(|c| !c.is_control()), "Windows productName {name:?} holds control characters");
        let script = include_str!("../../../../packaging/windows/release-nsis.ps1");
        assert!(script.contains("tauri.windows.conf.json"), "the Windows release build reads tauri.windows.conf.json");
        assert!(script.contains("TAURI_CONFIG"), "the Windows release build merges a runtime config override");
        assert!(script.contains("productName = $product"), "the runtime override carries the Windows product name");
    }

    /// The public key of the minisign-verify test suite: a real key, valid as a channel's key.
    fn real_key() -> String {
        STANDARD.encode("untrusted comment: minisign public key E7620F1842B4E81F\nRWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3\n")
    }

    #[test]
    fn channel_fails_closed_for_partial_and_invalid_configurations() {
        let key = real_key();
        let not_utf8 = STANDARD.encode([0xff, 0xfe]);
        // Neither half set is the one way to say "no channel"; anything else half-set is a broken build.
        assert_eq!(channel(None, None).err(), Some("channel_disabled"));
        let invalid = [
            (Some(URL), None),
            (None, Some(key.as_str())),
            (Some(URL), Some("bad key")),
            (Some(URL), Some("bWluaXNpZ24=")),
            (Some(URL), Some(not_utf8.as_str())),
            (Some("http://example.invalid/latest.json"), Some(key.as_str())),
            (Some("https://example.invalid/latest.json?channel=beta"), Some(key.as_str())),
            (Some("https://user:pass@example.invalid/latest.json"), Some(key.as_str())),
            (Some("not a url"), Some(key.as_str())),
        ];
        for (endpoint, key) in invalid {
            assert_eq!(channel(endpoint, key).err(), Some("channel_invalid"), "{endpoint:?} {key:?}");
        }
    }

    const RECORDED_KEY: &str = include_str!("../../../../packaging/updater-public-key.txt");
    const RETIRED_KEY: &str = include_str!("../../../../packaging/updater-retired-public-key.txt");

    /// Whatever value a build sets, the key it compiles is the recorded one; without the variable there is no key.
    #[test]
    fn a_build_compiles_exactly_the_recorded_update_key() {
        assert_eq!(super::compiled_key(Some(RETIRED_KEY)), Some(RECORDED_KEY));
        assert_eq!(super::compiled_key(Some("")), Some(RECORDED_KEY));
        assert_eq!(super::compiled_key(None), None);
    }

    /// #727: the update setup leaves the previous DisplayVersion behind (VM A, 3 cases out of 3: the key
    /// still says the old version after the files moved on), so a strict equality would refuse every later
    /// update. A stale record that is still ours (same folder, binary and uninstaller, checked by the caller)
    /// stays usable; anything from the future or unreadable stays unsupported.
    #[test]
    fn a_stale_display_version_from_our_own_update_stays_usable() {
        assert!(super::registered_version_usable("0.30.4", "0.30.4"));
        assert!(super::registered_version_usable("0.30.0", "0.30.4"));
        assert!(!super::registered_version_usable("0.30.5", "0.30.4"));
        assert!(!super::registered_version_usable("", "0.30.4"));
        assert!(!super::registered_version_usable("0.30", "0.30.4"));
        assert!(!super::registered_version_usable("later", "0.30.4"));
    }

    /// Only registered keys sign, and the retired key only the 0.26.0 bridge.
    #[cfg(unix)]
    #[test]
    fn the_signing_script_accepts_only_registered_keys_and_the_retired_one_only_for_the_bridge() {
        let policy = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packaging/updater-signing-key.py");
        // A key with the retired key's ID but other key bytes: not registered.
        let mut record = b"Ed".to_vec();
        record.extend(0x2507_AFA0_5790_C9FB_u64.to_le_bytes());
        record.extend([0; 32]);
        let impostor = STANDARD.encode(format!("untrusted comment: minisign public key: 2507AFA05790C9FB\n{}\n", STANDARD.encode(record)));
        let accepts = |version: &str, key: &str| {
            let output = std::process::Command::new("python3").args([policy, version, key]).output().unwrap();
            output.status.success()
        };
        assert!(accepts("0.26.0", RETIRED_KEY));
        assert!(!accepts("0.27.0", RETIRED_KEY));
        assert!(!accepts("0.25.1", RETIRED_KEY));
        assert!(accepts("0.27.0", RECORDED_KEY));
        assert!(!accepts("0.26.0", &impostor));
        assert!(!accepts("0.27.0", &real_key()));
        assert!(!accepts("0.27.0", "bWluaXNpZ24="));
    }

    /// A signing key and password made up for this test: never a real key.
    fn fake_secret(label: &str) -> String {
        use std::hash::{BuildHasher, Hasher};
        let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
        hasher.write(label.as_bytes());
        hasher.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos());
        let first = hasher.finish();
        hasher.write_u64(first);
        format!("fake{label}{first:016x}{:016x}", hasher.finish())
    }

    /// The signing script hands the key and password to the signer alone and shows nothing the signer prints, on success, on
    /// failure and under `bash -x` with xtrace also inherited through SHELLOPTS. The stand-in signer prints both values on
    /// stdout and stderr and records what it received, so the test fails if the values leak and also if they never reach the
    /// signer. Only the CLI that SHIFT_TAURI_CLI names runs: a `tauri` found on PATH never gets the key.
    #[cfg(unix)]
    #[test]
    fn the_signing_script_passes_the_key_only_to_the_signer_and_never_prints_it() {
        use std::os::unix::fs::PermissionsExt;
        let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packaging/sign-updater-assets.sh");
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("bin");
        std::fs::create_dir(&bin).unwrap();
        let signer = bin.join("tauri");
        std::fs::write(
            &signer,
            "#!/bin/sh\n\
             if [ \"${1-}\" = --version ]; then\n\
             [ -n \"${TAURI_SIGNING_PRIVATE_KEY-}${TAURI_SIGNING_PRIVATE_KEY_PASSWORD-}\" ] && echo leaked > \"$SIGNER_RECEIVED.version\"\n\
             echo 'tauri-cli 2.12.6'; exit 0\n\
             fi\n\
             echo \"key=$TAURI_SIGNING_PRIVATE_KEY password=$TAURI_SIGNING_PRIVATE_KEY_PASSWORD\"\n\
             echo \"key=$TAURI_SIGNING_PRIVATE_KEY\" >&2\n\
             for last; do :; done\n\
             printf '%s\\n%s\\n' \"$TAURI_SIGNING_PRIVATE_KEY\" \"$TAURI_SIGNING_PRIVATE_KEY_PASSWORD\" > \"$SIGNER_RECEIVED\"\n\
             [ \"$SIGNER_FAILS\" = 1 ] && exit 1\n\
             echo signature > \"$last.sig\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&signer, std::fs::Permissions::from_mode(0o755)).unwrap();
        let asset = dir.path().join("asset.bin");
        std::fs::write(&asset, b"payload").unwrap();
        let signature = asset.with_extension("bin.sig");
        let received = dir.path().join("received.txt");
        let (key, password) = (fake_secret("key"), fake_secret("password"));
        // The stand-in is also first on PATH, so a script that looked the signer up there would find it.
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
        let run = |trace: bool, fails: &str, given_key: Option<&str>, cli: bool| {
            let mut command = std::process::Command::new("bash");
            if trace {
                command.arg("-x").env("SHELLOPTS", "xtrace");
            }
            command.arg(script).arg("0.27.0").arg(&asset).env("PATH", &path).env("SIGNER_RECEIVED", &received).env("SIGNER_FAILS", fails);
            command.env_remove("TAURI_SIGNING_PRIVATE_KEY_PATH").env("TAURI_SIGNING_PRIVATE_KEY_PASSWORD", &password);
            match given_key {
                Some(value) => command.env("TAURI_SIGNING_PRIVATE_KEY", value),
                None => command.env_remove("TAURI_SIGNING_PRIVATE_KEY"),
            };
            if cli {
                command.env("SHIFT_TAURI_CLI", &signer);
            } else {
                command.env_remove("SHIFT_TAURI_CLI");
            }
            let output = command.output().unwrap();
            let shown = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            assert!(!shown.contains(&key) && !shown.contains(&password), "a secret reached the output: {shown}");
            (output.status.success(), shown)
        };
        let reset = || {
            for file in [&received, &signature] {
                if file.exists() {
                    std::fs::remove_file(file).unwrap();
                }
            }
        };

        for trace in [false, true] {
            reset();
            let (signed, shown) = run(trace, "0", Some(&format!("{key}\n")), true);
            assert!(signed, "{shown}");
            assert_eq!(std::fs::read_to_string(&received).unwrap(), format!("{key}\n{password}\n"), "the signer received both values");
            assert!(signature.exists());
            assert!(!dir.path().join("received.txt.version").exists(), "the version question never carries the key");
            if trace {
                assert!(shown.contains("+ set +x"), "the run was traced until the script turned tracing off: {shown}");
            }
        }

        reset();
        let (signed, _) = run(false, "1", Some(&key), true);
        assert!(!signed);
        assert!(received.exists(), "the failing signer ran");
        assert!(!signature.exists(), "a failed signing leaves no signature");

        reset();
        let (signed, shown) = run(false, "0", None, true);
        assert!(!signed && shown.contains("TAURI_SIGNING_PRIVATE_KEY"), "{shown}");
        assert!(!received.exists(), "without a key the signer never runs");

        reset();
        let (signed, shown) = run(false, "0", Some(&key), false);
        assert!(!signed && shown.contains("SHIFT_TAURI_CLI"), "{shown}");
        assert!(!received.exists(), "without SHIFT_TAURI_CLI the tauri on PATH never runs");
    }

    /// The release script turns tracing off before it reads the key: under `bash -x`, with xtrace also inherited through
    /// SHELLOPTS, the made-up key and password never reach the output. The script stops at its first check that fails here (not a
    /// Mac, or packages that do not exist), after it has read and set aside the key.
    #[cfg(unix)]
    #[test]
    fn the_release_script_never_traces_the_key() {
        let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packaging/package-tauri-updater.sh");
        let dir = tempfile::tempdir().unwrap();
        let (key, password) = (fake_secret("key"), fake_secret("password"));
        let missing = dir.path().join("missing");
        let missing = missing.to_str().unwrap();
        let out = dir.path().join("out");
        let hash = "0".repeat(64);
        let output = std::process::Command::new("bash")
            .arg("-x")
            .arg(script)
            .args(["0.27.0", missing, &hash, missing, &hash, missing, &hash, "pampa-stack/shiftanything", out.to_str().unwrap()])
            .env("SHELLOPTS", "xtrace")
            .env("TAURI_SIGNING_PRIVATE_KEY", &key)
            .env("TAURI_SIGNING_PRIVATE_KEY_PASSWORD", &password)
            .env_remove("TAURI_SIGNING_PRIVATE_KEY_PATH")
            .output()
            .unwrap();
        let shown = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        assert!(!output.status.success(), "{shown}");
        assert!(shown.contains("+ set +x"), "the run was traced until the script turned tracing off: {shown}");
        assert!(shown.contains("error: "), "the script stopped at one of its checks: {shown}");
        assert!(!shown.contains(&key) && !shown.contains(&password), "a secret reached the output: {shown}");
    }

    /// A launcher binary is tied to the commit whose catalog files it embeds: a stand-in binary with this commit's four files
    /// passes, one that lacks a file or carries a changed copy fails.
    #[cfg(unix)]
    #[test]
    fn the_release_ties_a_binary_to_the_catalog_of_its_commit() {
        let checker = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packaging/check-embedded-catalog.py");
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str| std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/").to_owned() + name).unwrap();
        let (verified, edition, auto, versions) =
            (file("verified-platforms.json"), file("catalog-edition.json"), file("auto-checked-platforms.json"), file("verified-versions.json"));
        let binary = dir.path().join("launcher");
        let accepts = |parts: &[&[u8]]| {
            std::fs::write(&binary, parts.concat()).unwrap();
            let output = std::process::Command::new("python3").arg(checker).arg("HEAD").arg(&binary).output().unwrap();
            output.status.success()
        };
        // The working copy is the commit under test, except when a test run sits on uncommitted catalog edits.
        let committed = std::process::Command::new("git")
            .args([
                "diff",
                "--quiet",
                "HEAD",
                "--",
                "verified-platforms.json",
                "catalog-edition.json",
                "auto-checked-platforms.json",
                "verified-versions.json",
            ])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .status()
            .unwrap()
            .success();
        assert!(committed, "commit the catalog files before running this test");
        assert!(accepts(&[b"\x7fELF code", &verified, b"\0", &edition, b"\0", &auto, b"\0", &versions, b"\0 more code"]));
        assert!(!accepts(&[b"\x7fELF code", &verified, b"\0", &auto, b"\0", &versions]), "the edition is missing");
        assert!(!accepts(&[b"\x7fELF code", &verified, b"\0", &edition, b"\0", &auto]), "the proven versions are missing");
        let mut changed = edition.clone();
        let middle = changed.len() / 2;
        changed[middle] = if changed[middle] == b'0' { b'1' } else { b'0' };
        assert!(!accepts(&[&verified, &changed, &auto, &versions]), "the edition differs from the commit's");
    }

    /// A signature made here with OpenSSL in the Tauri format verifies with its key, and the check refuses a changed file, a
    /// version the signature does not bind, another key and a changed trusted comment. Ubuntu, where CI runs the tests, has
    /// OpenSSL 3; the test fails rather than skips when it is missing.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_signature_check_verifies_the_key_not_only_its_id() {
        let checker = concat!(env!("CARGO_MANIFEST_DIR"), "/../../packaging/verify-updater-signature.py");
        let dir = tempfile::tempdir().unwrap();
        let make = |name: &str, id: u64| -> String {
            let pem = dir.path().join(format!("{name}.pem"));
            let ok = std::process::Command::new("openssl").args(["genpkey", "-algorithm", "ed25519", "-out"]).arg(&pem).status().unwrap();
            assert!(ok.success(), "OpenSSL 3 is needed for this test");
            let der = std::process::Command::new("openssl").args(["pkey", "-pubout", "-outform", "DER", "-in"]).arg(&pem).output().unwrap().stdout;
            let mut record = b"Ed".to_vec();
            record.extend(id.to_le_bytes());
            record.extend(&der[der.len() - 32..]);
            STANDARD.encode(format!("untrusted comment: minisign public key: {id:016X}\n{}\n", STANDARD.encode(record)))
        };
        let sign = |name: &str, message: &[u8]| -> Vec<u8> {
            let input = dir.path().join("to-sign");
            std::fs::write(&input, message).unwrap();
            let pem = dir.path().join(format!("{name}.pem"));
            let output = std::process::Command::new("openssl")
                .args(["pkeyutl", "-sign", "-rawin", "-inkey"])
                .arg(&pem)
                .arg("-in")
                .arg(&input)
                .output()
                .unwrap();
            assert!(output.status.success() && output.stdout.len() == 64);
            output.stdout
        };
        let blake = |data: &[u8]| -> Vec<u8> {
            let input = dir.path().join("to-hash");
            std::fs::write(&input, data).unwrap();
            std::process::Command::new("openssl").args(["dgst", "-blake2b512", "-binary"]).arg(&input).output().unwrap().stdout
        };
        let (id, other_id) = (0x1122_3344_5566_7788_u64, 0x99AA_BBCC_DDEE_FF00_u64);
        let key = make("signer", id);
        let other_same_id = make("other", id);
        let asset = dir.path().join("asset.bin");
        std::fs::write(&asset, b"updater payload").unwrap();
        let write_signature = |signer: &str, comment: &str| {
            let signature = sign(signer, &blake(&std::fs::read(&asset).unwrap()));
            let mut record = b"ED".to_vec();
            record.extend(id.to_le_bytes());
            record.extend(&signature);
            let global = sign(signer, &[signature.as_slice(), comment.as_bytes()].concat());
            let text = format!("untrusted comment: test\n{}\ntrusted comment: {comment}\n{}\n", STANDARD.encode(record), STANDARD.encode(global));
            std::fs::write(dir.path().join("asset.bin.sig"), STANDARD.encode(text)).unwrap();
        };
        let accepts = |key: &str, version: &str| {
            let output =
                std::process::Command::new("python3").arg(checker).arg(key).arg(&asset).arg(version).env_remove("SHIFT_OPENSSL").output().unwrap();
            output.status.success()
        };
        let comment = "timestamp:1\tfile:asset.bin\tversion:0.27.0";
        write_signature("signer", comment);
        assert!(accepts(&key, "0.27.0"));
        assert!(!accepts(&key, "0.28.0"), "a version the signature does not bind");
        assert!(!accepts(&other_same_id, "0.27.0"), "another key with the same ID");
        assert!(!accepts(&make("third", other_id), "0.27.0"), "another key ID");
        std::fs::write(&asset, b"changed payload").unwrap();
        assert!(!accepts(&key, "0.27.0"), "a changed file");
        std::fs::write(&asset, b"updater payload").unwrap();
        write_signature("signer", comment);
        let sig = dir.path().join("asset.bin.sig");
        let text = String::from_utf8(STANDARD.decode(std::fs::read_to_string(&sig).unwrap()).unwrap()).unwrap();
        std::fs::write(&sig, STANDARD.encode(text.replace("timestamp:1", "timestamp:2"))).unwrap();
        assert!(!accepts(&key, "0.27.0"), "a changed trusted comment");
    }

    /// The key the builds compile (build.rs refuses any other) opens a channel, and it is not the key retired on 2026-12-08,
    /// whose private half was exposed: from 0.26.0 on, launchers must trust only the new key.
    #[test]
    fn the_recorded_update_key_is_a_valid_channel_key_and_not_the_retired_one() {
        let recorded = RECORDED_KEY;
        let (_, accepted) = channel(Some(URL), Some(recorded)).unwrap();
        let text = String::from_utf8(STANDARD.decode(accepted).unwrap()).unwrap();
        let (comment, record) = text.split_once('\n').unwrap();
        let record = STANDARD.decode(record.trim()).unwrap();
        let key_id: String = record[2..10].iter().rev().map(|byte| format!("{byte:02X}")).collect();
        assert!(comment.ends_with(&key_id), "the comment names the key's own ID: {comment}");
        assert_ne!(key_id, "2507AFA05790C9FB");
    }

    #[test]
    fn a_complete_configuration_opens_the_channel_on_its_endpoint_and_trims_the_key() {
        let key = real_key();
        let padded = format!("  {key}\n");
        let (channel, accepted) = channel(Some(URL), Some(&padded)).unwrap();
        // The channel reads the update file of its own key, not the compiled `latest.json`.
        assert_eq!(channel.endpoint.as_str(), "https://example.invalid/latest-E7620F1842B4E81F.json");
        assert_eq!(accepted, key);
    }

    const GITHUB_ENDPOINT: &str = "https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json";

    /// #497: a copy reads the update file that has its own key's ID in the name, so a key that changes later has its own file and the
    /// copies that trust the old key keep reading theirs. Without this, every key reads `latest.json` and one of the two fails.
    #[test]
    fn a_copy_reads_the_update_file_named_after_its_compiled_key() {
        let (recorded, _) = channel(Some(GITHUB_ENDPOINT), Some(RECORDED_KEY)).unwrap();
        assert_eq!(recorded.endpoint.as_str(), "https://github.com/pampa-stack/shiftanything/releases/latest/download/latest-9BEADA6A1F5971CC.json");
        assert_eq!(recorded.key_id, "9BEADA6A1F5971CC");
        // The same address with the retired key (2507AFA05790C9FB) gives another file: no key reads another key's file.
        let (retired, _) = channel(Some(GITHUB_ENDPOINT), Some(RETIRED_KEY)).unwrap();
        assert_eq!(retired.key_id, "2507AFA05790C9FB");
        assert_ne!(recorded.endpoint, retired.endpoint);
        // An address that is not the `latest.json` of a release is a broken build, not a file to guess a name for.
        for endpoint in ["https://github.com/pampa-stack/shiftanything/releases/latest/download/other.json", "https://example.invalid/"] {
            assert_eq!(channel(Some(endpoint), Some(RECORDED_KEY)).err(), Some("channel_invalid"), "{endpoint}");
        }
        // The folder is kept, whatever it is.
        let url = manifest_url(&"https://a.invalid:8443/x/y/latest.json".parse().unwrap(), "0011223344556677").unwrap();
        assert_eq!(url.as_str(), "https://a.invalid:8443/x/y/latest-0011223344556677.json");
    }

    /// A minisign signature file as Tauri writes it (base64 of four lines), with the key ID and bytes made up: enough to read the ID.
    fn signature_of(id: u64) -> String {
        let mut record = b"ED".to_vec();
        record.extend(id.to_le_bytes());
        record.extend([7; 64]);
        STANDARD.encode(format!(
            "untrusted comment: t\n{}\ntrusted comment: timestamp:1\tversion:0.28.0\n{}\n",
            STANDARD.encode(record),
            STANDARD.encode([9; 64])
        ))
    }

    /// The check says «this copy cannot take it» for a file signed by another key before any download, and reads the right one.
    #[test]
    fn the_key_that_signed_an_update_is_read_from_its_signature_and_compared_with_the_compiled_one() {
        let (channel, _) = channel(Some(GITHUB_ENDPOINT), Some(RECORDED_KEY)).unwrap();
        assert_eq!(signature_key_id(&signature_of(0x9BEA_DA6A_1F59_71CC)).as_deref(), Some(channel.key_id.as_str()));
        assert_eq!(signature_key_id(&signature_of(0x2507_AFA0_5790_C9FB)).as_deref(), Some("2507AFA05790C9FB"));
        assert_ne!(signature_key_id(&signature_of(0x2507_AFA0_5790_C9FB)).as_deref(), Some(channel.key_id.as_str()));
        for broken in ["", "not base64!", &STANDARD.encode("one line"), &STANDARD.encode("a\nb\nc\nd")] {
            assert_eq!(signature_key_id(broken), None, "{broken:?}");
        }
    }

    /// The signature check is the plugin's, at the download; what is ours is the word the window gets when it fails.
    #[test]
    fn a_signature_that_does_not_verify_is_told_apart_from_a_line_that_broke() {
        use tauri_plugin_updater::Error;
        for error in [
            Error::Minisign(minisign_verify::Error::InvalidSignature),
            Error::Minisign(minisign_verify::Error::UnexpectedKeyId),
            Error::SignedVersionMismatch { signed: "0.27.0".into(), announced: "0.28.0".into() },
            Error::MissingSignedVersion,
            Error::SignatureUtf8("x".into()),
        ] {
            assert_eq!(install_error(&error), MANUAL_UPDATE, "{error}");
        }
        assert_eq!(install_error(&Error::Network("Download request failed with status: 503".into())), "download_or_signature_failed");
        assert_eq!(install_error(&Error::Io(std::io::Error::other("disk"))), "download_or_signature_failed");
    }

    /// A server that answers every request with one status line and an empty body. Returns its address.
    fn answer_with(status: u16) -> std::net::SocketAddr {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            while let Ok((mut socket, _)) = listener.accept() {
                let _ = socket.read(&mut [0u8; 2048]);
                let _ = socket.write_all(format!("HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes());
            }
        });
        address
    }

    /// The plugin gives `ReleaseNotFound` for every answer that is not a success: only «not there» means no update file for this key;
    /// a server that is down or busy says nothing about the file.
    #[test]
    fn a_missing_update_file_is_told_apart_from_a_server_that_is_busy_or_down() {
        let probe = |status: u16| {
            let url: tauri::Url = format!("http://{}/latest-0011223344556677.json", answer_with(status)).parse().unwrap();
            tauri::async_runtime::block_on(file_is_missing(reqwest::Client::builder(), &url))
        };
        assert!(probe(404), "the file is not there");
        assert!(probe(410));
        for status in [200, 500, 502, 503, 403, 429] {
            assert!(!probe(status), "{status} is not «missing»");
        }
        let closed = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap()
        };
        let url: tauri::Url = format!("http://{closed}/x.json").parse().unwrap();
        assert!(!tauri::async_runtime::block_on(file_is_missing(reqwest::Client::builder(), &url)), "no answer is not «missing»");
    }

    #[test]
    fn update_request_urls_are_https_and_credential_free() {
        for (url, expected) in [
            ("https://example.invalid/latest.json", true),
            ("https://user:pass@example.invalid/latest.json", false),
            ("https://example.invalid/latest.json#fragment", false),
            ("http://example.invalid/latest.json", false),
            ("file:///tmp/launcher/latest.json", false),
        ] {
            assert_eq!(trusted_url(&url.parse().unwrap()), expected);
        }
    }

    #[test]
    fn packages_must_come_from_the_manifest_host() {
        let endpoint = "https://github.com/pampa-stack/shiftanything/releases/latest/download/latest.json".parse().unwrap();
        for (url, expected) in [
            ("https://github.com/pampa-stack/shiftanything/releases/download/v1.0.0/setup.exe", true),
            ("https://example.invalid/setup.exe", false),
            ("https://github.com:8443/setup.exe", false),
            ("http://github.com/setup.exe", false),
        ] {
            assert_eq!(trusted_download(&endpoint, &url.parse().unwrap()), expected, "{url}");
        }
    }

    #[test]
    fn windows_update_must_be_an_nsis_setup() {
        let mut setup = b"MZ\x90\0".to_vec();
        setup.extend_from_slice(&[0; 64]);
        assert!(!nsis_setup(&setup));
        setup.extend_from_slice(b"\xEF\xBE\xAD\xDENullsoftInst");
        assert!(nsis_setup(&setup));
        assert!(!nsis_setup(&setup[2..]));
    }

    /// A server on a free local port that sends `chunks` pieces of 10 bytes, `gap` apart; with
    /// `silent_after`, it goes quiet for 5 seconds after that many pieces.
    fn serve(chunks: usize, gap: Duration, silent_after: Option<usize>) -> std::net::SocketAddr {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            let Ok((mut socket, _)) = listener.accept() else { return };
            let mut request = [0u8; 1024];
            let _ = socket.read(&mut request);
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", chunks * 10);
            let _ = socket.write_all(head.as_bytes());
            for sent in 0..chunks {
                if silent_after == Some(sent) {
                    std::thread::sleep(Duration::from_secs(5));
                }
                if socket.write_all(&[b'x'; 10]).and_then(|()| socket.flush()).is_err() {
                    return;
                }
                std::thread::sleep(gap);
            }
        });
        address
    }

    fn fetch(client: reqwest::ClientBuilder, address: std::net::SocketAddr) -> Result<usize, reqwest::Error> {
        // The updater plugin installs this when it builds its client; a client built here needs it too.
        let _ = rustls::crypto::ring::default_provider().install_default();
        tauri::async_runtime::block_on(async {
            let mut response = client.build()?.get(format!("http://{address}/")).send().await?;
            let mut received = 0;
            while let Some(chunk) = response.chunk().await? {
                received += chunk.len();
            }
            Ok(received)
        })
    }

    #[test]
    fn a_slow_line_that_keeps_sending_finishes_where_a_total_limit_would_have_cut_it() {
        let (idle, total) = (Duration::from_secs(2), Duration::from_millis(700));
        // 10 pieces, 100 ms apart: about a second in all, longer than the total limit below.
        let cut = fetch(reqwest::Client::builder().timeout(total), serve(10, Duration::from_millis(100), None));
        assert!(cut.is_err_and(|error| error.is_timeout()), "the download must outlast the total limit for this test to mean anything");
        assert_eq!(fetch(limits(reqwest::Client::builder(), idle), serve(10, Duration::from_millis(100), None)).unwrap(), 100);
    }

    #[test]
    fn a_line_that_goes_silent_is_cut_after_the_idle_time_not_the_total_time() {
        let result = fetch(limits(reqwest::Client::builder(), Duration::from_millis(500)), serve(6, Duration::from_millis(50), Some(2)));
        // This client has no total limit, so only the idle limit can have cut it.
        assert!(result.is_err_and(|error| error.is_timeout()));
    }

    /// Errors a check really gives, made by the same client code: a port nobody listens on, a line that goes silent
    /// and an answer that is not JSON. (`updater.check()` never gives a signature error: that is checked at the download.)
    #[test]
    fn a_failed_check_is_told_by_why_from_the_errors_the_plugin_really_gives() {
        use tauri_plugin_updater::Error;
        let closed = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap()
        };
        let refused = fetch(reqwest::Client::builder(), closed).unwrap_err();
        assert!(refused.is_connect(), "the premise: a closed port is a connect error");
        assert_eq!(classify(&Error::Reqwest(refused)), "network");

        let silent = fetch(limits(reqwest::Client::builder(), Duration::from_millis(500)), serve(6, Duration::from_millis(50), Some(2))).unwrap_err();
        assert!(silent.is_timeout(), "the premise: a silent line is a timeout");
        assert_eq!(classify(&Error::Reqwest(silent)), "network");

        // The line drops after the headers, with the body half sent: the answer never arrived whole.
        let cut = {
            use std::io::{Read, Write};
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            std::thread::spawn(move || {
                let Ok((mut socket, _)) = listener.accept() else { return };
                let _ = socket.read(&mut [0u8; 1024]);
                let _ = socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\nxxxxxxxxxx");
            });
            fetch(reqwest::Client::builder(), address).unwrap_err()
        };
        assert!(cut.is_body() || cut.is_decode(), "the premise: a body cut short is a body or decode error, never a connect one");
        assert!(!unreadable_content(&cut), "the premise: a cut body is not unreadable content");
        assert_eq!(classify(&Error::Reqwest(cut)), "network");

        // The server answers 200 with something that is not the release file.
        let _ = rustls::crypto::ring::default_provider().install_default();
        let garbled = tauri::async_runtime::block_on(async {
            let address = serve(1, Duration::ZERO, None);
            reqwest::Client::new().get(format!("http://{address}/")).send().await?.json::<serde_json::Value>().await
        })
        .unwrap_err();
        assert!(garbled.is_decode(), "the premise: a body that is not JSON is a decode error");
        assert_eq!(classify(&Error::Reqwest(garbled)), "server");

        // A client that could not be built (here: an address that does not parse) never reached any server.
        let unbuilt = tauri::async_runtime::block_on(reqwest::Client::new().get("http://[::1").send()).unwrap_err();
        assert!(unbuilt.is_builder(), "the premise: a bad address is a builder error");
        assert_eq!(classify(&Error::Reqwest(unbuilt)), "other");

        // A 404 or 5xx is not an error of its own: the plugin ends with `ReleaseNotFound`.
        assert_eq!(classify(&Error::ReleaseNotFound), "server");
        assert_eq!(classify(&Error::TargetNotFound("linux-x86_64-deb".into())), "server");
        assert_eq!(classify(&Error::Network("503".into())), "server");
        assert_eq!(classify(&Error::EmptyEndpoints), "other");
    }

    /// The two limits only matter if `check` applies them to the update it hands back. Building a real
    /// `Update` needs a running app, so this reads the function itself: the idle limit goes into the
    /// client of every request, and the total limit is the one the download uses.
    #[test]
    fn the_check_applies_the_idle_limit_to_the_client_and_the_total_limit_to_the_download() {
        // A Windows checkout may have CRLF line ends; without this the end is not found and the test would read itself.
        let source = include_str!("signed.rs").replace("\r\n", "\n");
        let start = source.find("pub(super) async fn check(").expect("check is in this file");
        let end = start + source[start..].find("\n}\n").expect("check ends in this file");
        let check = &source[start..end];
        assert!(check.contains("on_before_exit"), "Windows must keep the launcher usable when the setup does not start");
        assert!(check.contains("limits(client.https_only(true), DOWNLOAD_IDLE)"), "the idle limit isn't applied to the updater's client");
        assert!(check.contains("update.timeout = Some(DOWNLOAD_TOTAL)"), "the download's total limit isn't the reviewed one");
        assert!(DOWNLOAD_TOTAL > DOWNLOAD_IDLE);
    }

    /// The plugin checks the signature inside `Update::download`, and its `verify_signature` is private and an `Update` cannot be built
    /// outside the plugin (private fields, made only by a check against a running app), so a wrong signature cannot be fed to the real
    /// path from here. What can fail here is our side of it: if `install` stopped going through `download`, or `check` let a release
    /// without a signature or from another host through, an update would be installed unchecked. This reads those functions.
    #[test]
    fn the_install_goes_through_the_plugins_signed_download_and_the_check_refuses_an_unsigned_release() {
        let source = include_str!("signed.rs").replace("\r\n", "\n");
        let function = |head: &str| {
            let start = source.find(head).unwrap_or_else(|| panic!("{head} is in this file"));
            let end = start + source[start..].find("\n}\n").expect("function ends in this file");
            &source[start..end]
        };
        let install = function("pub(super) async fn install(");
        let download = install.find("update.download(").expect("install must download through the plugin, which verifies the signature");
        for after in ["apply(", "nsis_setup(", "Staged {"] {
            assert!(install.find(after).is_none_or(|at| at > download), "{after} must come after the verified download");
        }
        assert!(install.contains("install_error(&error)"), "a failed download or signature must stop the install, told by `install_error`");
        assert!(function("fn install_error(").contains("download_or_signature_failed"), "a download that fails is not an install");
        assert!(!install.contains("download_url") && !install.contains("reqwest"), "the package must come only from the plugin's verified download");
        let check = function("pub(super) async fn check(");
        assert!(check.contains("trusted_download(&channel.endpoint, &update.download_url)"), "a package from another host must be refused");
        assert!(check.contains("update.signature.trim().is_empty()"), "a release without a signature must be refused");
        assert!(check.contains(".pubkey") || source.contains("pubkey"), "the channel's key must reach the plugin");
        // #497: no silent failure. A missing file and a signature of another key are both the manual message, before any download.
        assert!(
            check.contains("file_is_missing(") && check.contains("signature_key_id(&update.signature)"),
            "the check must tell a missing file and a foreign signature"
        );
        assert_eq!(check.matches("code: MANUAL_UPDATE").count(), 2, "both ways to be unable to update end in the manual message");
        assert!(check.contains("channel.key_id"), "the signature is compared with the compiled key, not with another one");
    }

    /// The local API runs the very functions the window's buttons run: if either side stopped calling `check` or `install`
    /// (and so the signed path above), an agent could update by another road.
    #[test]
    fn the_window_and_the_agents_share_one_signed_path() {
        let source = include_str!("../launcher_update.rs").replace("\r\n", "\n");
        assert!(source.contains("check(&app).map(|(snapshot, _)| snapshot)"), "the window's check button");
        assert!(source.contains("install(&app).map(|(snapshot, _)| snapshot)"), "the window's install button");
        assert!(source.contains("check(&self.0).map("), "the agents' check");
        assert!(source.contains("install(&self.0).map("), "the agents' install");
        assert!(source.contains("signed::install(update)"), "the one place that installs");
        assert_eq!(source.matches("signed::install(").count(), 1, "no second road to an install");
    }
}
