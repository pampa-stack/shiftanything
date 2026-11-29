#[cfg(target_os = "linux")]
use super::deb;
use base64::{Engine as _, engine::general_purpose::STANDARD};
#[cfg(not(windows))]
use std::path::Path;
use std::path::PathBuf;
#[cfg(not(windows))]
use std::process::Command;
use std::time::Duration;
use tauri::{AppHandle, Context, Url, Wry};
use tauri_plugin_updater::{Update, UpdaterExt};

const ENDPOINT: Option<&str> = option_env!("SHIFT_LAUNCHER_UPDATE_ENDPOINT");
const PUBLIC_KEY: Option<&str> = option_env!("SHIFT_LAUNCHER_UPDATE_PUBKEY");
#[cfg(target_os = "macos")]
const TARGET: &str = "darwin-aarch64";
#[cfg(target_os = "linux")]
const TARGET: &str = "linux-x86_64-deb";
#[cfg(windows)]
const TARGET: &str = "windows-x86_64";

#[derive(Clone)]
pub(super) struct Channel {
    endpoint: Url,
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
    Ok((Channel { endpoint }, public_key))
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
    let (channel, public_key) = channel(ENDPOINT, PUBLIC_KEY)?;
    installed_path().map_err(|_| "installation_unsupported")?;
    context.config_mut().plugins.0.insert("updater".into(), plugin_config(public_key));
    Ok(channel)
}

/// The updater plugin's settings. Its `Config` accepts unknown keys, so a misspelt flag would be dropped silently.
fn plugin_config(public_key: &str) -> serde_json::Value {
    serde_json::json!({
        "pubkey": public_key,
        "requireSignedVersion": true,
    })
}

pub(super) async fn check(app: &AppHandle, channel: Channel) -> Result<Option<Update>, &'static str> {
    let builder = app.updater_builder();
    // Keep the launcher usable if Windows refuses to start the setup; a successful start exits the process.
    #[cfg(windows)]
    let builder = builder.on_before_exit(|| {});
    let updater = builder
        .endpoints(vec![channel.endpoint.clone()])
        .map_err(|_| "channel_invalid")?
        .timeout(Duration::from_secs(15))
        .target(TARGET)
        .configure_client(|client| client.https_only(true))
        .build()
        .map_err(|_| "channel_invalid")?;
    let mut update = updater.check().await.map_err(|_| "check_failed")?;
    if let Some(update) = &mut update {
        if !trusted_download(&channel.endpoint, &update.download_url) || update.signature.trim().is_empty() {
            return Err("release_invalid");
        }
        update.timeout = Some(Duration::from_secs(180));
    }
    Ok(update)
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
    let bytes = update.download(|_, _| {}, || {}).await.map_err(|_| "download_or_signature_failed")?;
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

/// Only the per-user NSIS installation registered for this exact executable and version can update itself.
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
    if registered != exe || !uninstaller.is_file() || value("DisplayVersion")? != env!("CARGO_PKG_VERSION") {
        return Err("installation_unsupported");
    }
    Ok(exe)
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "linux")]
    use super::elevated_error;
    use super::{channel, nsis_setup, plugin_config, trusted_download, trusted_url};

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
    fn the_interface_has_a_text_in_both_languages_for_a_changed_package() {
        let script = include_str!("../../frontend/native.js");
        let line = script.lines().find(|line| line.trim_start().starts_with("package_changed:")).expect("native.js explains package_changed");
        assert_eq!(line.matches('\'').count(), 4, "one Italian and one English text: {line}");
    }

    #[test]
    fn the_plugin_reads_the_signed_version_requirement() {
        let config: tauri_plugin_updater::Config = serde_json::from_value(plugin_config("bWluaXNpZ24=")).unwrap();
        assert!(config.require_signed_version);
        assert_eq!(config.pubkey, "bWluaXNpZ24=");
        assert!(!config.allow_downgrades);
    }

    #[test]
    fn channel_fails_closed_for_partial_and_invalid_configurations() {
        for (endpoint, key) in [
            (None, None),
            (Some("https://example.invalid/latest.json"), None),
            (None, Some("bad key")),
            (Some("https://example.invalid/latest.json"), Some("bWluaXNpZ24=")),
        ] {
            assert!(channel(endpoint, key).is_err());
        }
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
}
