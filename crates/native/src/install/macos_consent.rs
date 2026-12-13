//! Installs the apps of [`artcraft_launcher_core::mac_consent`]. Nothing is placed in
//! Applications, and a disk image with a licence is not opened, until the person has said yes to
//! exactly this package. Quarantine is removed only from the app's own staged folder.

use std::io::Read;
use std::os::unix::fs::{FileExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use artcraft_launcher_core::mac_consent::{self, MachO, Question, Recipe};
use artcraft_launcher_core::{Asset, PackageKind, Release};

use super::macos::{
    DISK_IMAGES, applications_dir, attach_with_retry, close_leftover, copy_bundle, destination_for, extract_app_zip, same_release, with_open_image,
};
use super::macos_images::{Opened, mounts_folder, sha256_of};
use super::{CraftApp, Installed, Paths, process, staging_dir, swap_into_place};
use crate::mac_consent::CONSENT_REQUIRED;

const HDIUTIL: &str = "/usr/bin/hdiutil";
const CODESIGN: &str = "/usr/bin/codesign";
const SPCTL: &str = "/usr/sbin/spctl";
const XATTR: &str = "/usr/bin/xattr";
const ICONV: &str = "/usr/bin/iconv";
const TEXTUTIL: &str = "/usr/bin/textutil";
const TOOL: Duration = Duration::from_secs(180);
/// A program or disk image taken out of a ZIP is never larger than this.
const MAX_ENTRY: u64 = 2 << 30;
const MAX_BUNDLE_FILES: usize = 200_000;

pub(super) struct Package<'a> {
    pub app: &'a CraftApp,
    pub recipe: &'a Recipe,
    pub release: &'a Release,
    /// The downloaded file and the SHA-256 its release publishes.
    pub file: &'a Path,
    pub sha256: &'a str,
}

pub(super) struct Place<'a> {
    pub existing: Option<&'a Installed>,
    pub destination: Option<&'a Path>,
    pub approved_replace: Option<&'a Path>,
    pub paths: &'a Paths,
    /// Closes an open disk image ([`super::macos::close_image`]); a test makes it fail.
    pub close: fn(&Path) -> Result<(), String>,
}

/// The recipe's own file of this release, or nothing is touched.
pub(super) fn recipe_for<'a>(app: &CraftApp, release: &Release, asset: &Asset) -> Result<&'a Recipe, String> {
    mac_consent::recipe_of(app.id, app.repo)
        .filter(|recipe| mac_consent::admits(recipe, release, asset))
        .ok_or_else(|| format!("This isn't the package {} publishes for Apple Silicon, so it wasn't installed.", app.name))
}

pub(super) fn install(package: &Package<'_>, place: &Place<'_>) -> Result<PathBuf, String> {
    let Package { app, recipe, release, file, sha256 } = *package;
    if !sha256_of(file)?.eq_ignore_ascii_case(sha256) {
        return Err(format!("The downloaded file doesn't match the checksum {} publishes, so it wasn't installed.", app.name));
    }
    let work = tempfile::tempdir_in(&place.paths.cache).map_err(|e| format!("couldn't create a folder to unpack the app ({e})"))?;
    if let Some(program) = recipe.program {
        let bundle = program_bundle(package, program, work.path())?;
        return place_bundle(package, place, &bundle, &mut || Ok(()));
    }
    // A ZIP that holds the app itself; one with a disk image inside names it.
    if recipe.kind == PackageKind::MacZip && recipe.inner.is_none() {
        let unpacked = work.path().join("unpacked");
        std::fs::create_dir(&unpacked).map_err(|e| e.to_string())?;
        extract_app_zip(file, &unpacked, &format!("{}.app", recipe.bundle), true)?;
        return place_bundle(package, place, &unpacked.join(format!("{}.app", recipe.bundle)), &mut || Ok(()));
    }
    // A tar archive the list read itself: the single bundle it names, with no reviewed layout.
    if recipe.kind == PackageKind::MacTarGz {
        let unpacked = work.path().join("unpacked");
        std::fs::create_dir(&unpacked).map_err(|e| e.to_string())?;
        super::app_tar::extract_app_tar(file, &unpacked, &format!("{}.app", recipe.bundle))?;
        return place_bundle(package, place, &unpacked.join(format!("{}.app", recipe.bundle)), &mut || Ok(()));
    }
    let image = match recipe.inner {
        Some(inner) => {
            let image = work.path().join("image.dmg");
            take_entry(file, &mac_consent::expand(inner, &release.tag), &image)?;
            image
        }
        None => file.to_path_buf(),
    };
    let consent = Consent { app, release, sha256, paths: place.paths };
    with_disk_image(&image, work.path(), Some(&consent), place.close, |mount, close| {
        place_bundle(package, place, &mount.join(format!("{}.app", recipe.bundle)), close)
    })
}

/// The verified download and the profile that owns the person's answer.
pub(super) struct Consent<'a> {
    pub app: &'a CraftApp,
    pub release: &'a Release,
    pub sha256: &'a str,
    pub paths: &'a Paths,
}

impl Consent<'_> {
    fn ask<T>(&self, license: Option<String>, apple_unchecked: bool) -> Result<T, String> {
        crate::mac_consent::ask(
            self.paths,
            Question {
                app: self.app.id.into(),
                name: self.app.name.into(),
                publisher: self.app.publisher.into(),
                repo: self.app.repo.into(),
                version: self.release.tag.clone(),
                sha256: self.sha256.into(),
                license,
                apple_unchecked,
            },
        )?;
        Err(format!("{}: {CONSENT_REQUIRED}", self.app.name))
    }
}

/// Both ordinary DMGs and recipe packages pass this check before hdiutil can mount a volume.
pub(super) fn with_disk_image<T>(
    image: &Path,
    work: &Path,
    consent: Option<&Consent<'_>>,
    close: fn(&Path) -> Result<(), String>,
    copy: impl FnOnce(&Path, &mut dyn FnMut() -> Result<(), String>) -> Result<T, String>,
) -> Result<T, String> {
    let license = license_of(image, work)?;
    let accepts = license.is_some();
    if let Some(text) = license {
        let consent = consent.ok_or("This disk image requires licence acceptance in Sh*ftAnything before installation.")?;
        if !crate::mac_consent::load(consent.paths).license_accepted(consent.app.id, &consent.release.tag, consent.sha256) {
            return consent.ask(Some(text), false);
        }
    }
    let mut opened = Opened::new(&mounts_folder(), image)?;
    let mount = opened.mount().to_path_buf();
    attach(image, &mount, accepts, work)?;
    with_open_image(&mount, close, |close| {
        opened.mounted()?;
        copy(&mount, close)
    })
}

/// `copied` is called once the app is out of `source`: its `Err` places nothing.
fn place_bundle(package: &Package<'_>, place: &Place<'_>, source: &Path, copied: &mut dyn FnMut() -> Result<(), String>) -> Result<PathBuf, String> {
    let Package { app, recipe, release, sha256, .. } = *package;
    let name = format!("{}.app", recipe.bundle);
    if !std::fs::symlink_metadata(source).is_ok_and(|m| m.is_dir()) {
        return Err(format!("The package doesn't contain {name}, so it wasn't installed."));
    }
    crate::detect::macos::read_bundle(app, source).ok_or_else(|| format!("The app inside isn't {}, so it wasn't installed.", app.name))?;
    let dir = applications_dir(place.existing, place.destination)?;
    let dest = destination_for(app, &dir, &name, place.existing, place.approved_replace)?;
    let staging = staging_dir(&dir)?;
    let staged = staging.path().join(&name);
    copy_bundle(source, &staged)?;
    copied()?;
    let found = crate::detect::macos::read_bundle(app, &staged).ok_or("the copied app is incomplete")?;
    if let Some(want) = release.version.as_ref()
        && !found.version.as_ref().is_some_and(|version| same_release(version, want))
    {
        return Err(format!("the app inside isn't version {}, so it wasn't installed", release.version_label()));
    }
    check_architecture(&staged).map_err(|why| format!("{}: {why}, so it wasn't installed.", app.name))?;
    if !apple_checked(app, recipe, &staged)? {
        if !crate::mac_consent::load(place.paths).unchecked_accepted(app.id, &release.tag, sha256) {
            return Consent { app, release, sha256, paths: place.paths }.ask(None, true);
        }
        remove_quarantine(&staged)?;
    }
    swap_into_place(&staged, &dest)?;
    Ok(dest)
}

/// `true` when Apple's checks passed; `false` when the app is signed, but not by a developer Apple
/// has checked, and so needs the person's consent. An app with no signature at all, or a broken
/// one, is refused.
fn apple_checked(app: &CraftApp, recipe: &Recipe, bundle: &Path) -> Result<bool, String> {
    if let Some(team) = recipe.team {
        super::macos_verify::verify_with(app, bundle, team, process::run_with_output)?;
        return Ok(true);
    }
    let path = bundle.to_str().ok_or("couldn't check the app's unusual path, so it wasn't installed")?;
    let shown = process::run_with_output(CODESIGN, &["-dv", "--verbose=2", path], TOOL)?;
    if !shown.success {
        return Err(if shown.stderr.contains("not signed at all") {
            format!("{} carries no signature at all, so Sh*ftAnything doesn't install it.", app.name)
        } else {
            format!("macOS couldn't read {}'s signature, so it wasn't installed.", app.name)
        });
    }
    let verified = process::run_with_output(CODESIGN, &["--verify", "--deep", "--strict", path], TOOL)?;
    // A program signed only by the linker, in a bundle nobody sealed: macOS runs it.
    if !verified.success && !verified.stderr.contains("code has no resources but signature indicates they must be present") {
        return Err(format!("{}'s signature is broken, so it wasn't installed.", app.name));
    }
    if verified.success && shown.stderr.lines().any(|line| line.starts_with("Authority=Developer ID Application:")) {
        let assessed = process::run_with_output(SPCTL, &["--assess", "--type", "execute", "--raw", path], TOOL)?;
        return Ok(assessed.success && super::macos_verify::assessment_accepted(&assessed.stdout));
    }
    Ok(false)
}

/// `-s` acts on a link itself, so a link pointing out of the bundle is never followed.
fn remove_quarantine(bundle: &Path) -> Result<(), String> {
    let path = bundle.to_str().ok_or("unusual characters in the app's path")?;
    process::run(XATTR, &["-d", "-r", "-s", "com.apple.quarantine", path], TOOL)
        .map(|_| ())
        .map_err(|reason| format!("couldn't remove the quarantine mark ({reason}), so the app wasn't installed"))
}

fn header_of(path: &Path) -> Option<MachO> {
    if !std::fs::symlink_metadata(path).ok()?.is_file() {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    mac_consent::mach_o(|offset, out| file.read_exact_at(out, offset).is_ok())
}

fn check_architecture(bundle: &Path) -> Result<(), String> {
    let plist = plist::Value::from_file(bundle.join("Contents/Info.plist")).map_err(|_| "its description file can't be read".to_string())?;
    let name = plist
        .as_dictionary()
        .and_then(|dict| dict.get("CFBundleExecutable"))
        .and_then(plist::Value::as_string)
        .filter(|name| !name.is_empty() && !name.contains('/') && *name != "..")
        .ok_or("it names no program to start")?;
    let main = header_of(&bundle.join("Contents/MacOS").join(name));
    let mut bundled = Vec::new();
    if main.is_none() {
        let mut folders = vec![bundle.to_path_buf()];
        let mut seen = 0;
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).map_err(|e| e.to_string())? {
                let entry = entry.map_err(|e| e.to_string())?;
                seen += 1;
                if seen > MAX_BUNDLE_FILES {
                    return Err("it holds too many files to check".into());
                }
                // Not followed through links.
                if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
                    folders.push(entry.path());
                } else if let Some(binary) = header_of(&entry.path()) {
                    bundled.push(binary);
                }
            }
        }
    }
    mac_consent::runs_on_apple_silicon(main, bundled).map_err(str::to_string)
}

/// Writes the one file `name` of a ZIP to `to`. Nothing else in the archive is unpacked.
fn take_entry(archive: &Path, name: &str, to: &Path) -> Result<(), String> {
    let missing = || format!("The archive doesn't contain {name}, so nothing was installed.");
    let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("couldn't read the archive ({e})"))?;
    let entry = zip.by_name(name).map_err(|_| missing())?;
    if !entry.is_file() || entry.is_symlink() || entry.size() > MAX_ENTRY {
        return Err(missing());
    }
    let mut out = std::fs::File::create_new(to).map_err(|e| e.to_string())?;
    let written = std::io::copy(&mut entry.take(MAX_ENTRY + 1), &mut out).map_err(|e| format!("couldn't unpack the archive ({e})"))?;
    if written > MAX_ENTRY {
        return Err(missing());
    }
    Ok(())
}

/// A bundle of the launcher's own around a bare program, so it opens, updates and goes to the
/// Trash like any other app.
fn program_bundle(package: &Package<'_>, program: &str, work: &Path) -> Result<PathBuf, String> {
    let Package { recipe, release, file, .. } = *package;
    let bundle = work.join(format!("{}.app", recipe.bundle));
    let folder = bundle.join("Contents/MacOS");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let binary = folder.join(program);
    take_entry(file, program, &binary)?;
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    let version = release.version.as_ref().map_or_else(|| release.tag.clone(), |v| format!("{}.{}.{}", v.major, v.minor, v.patch));
    let text = |value: &str| plist::Value::String(value.to_string());
    let info = plist::Dictionary::from_iter([
        ("CFBundleIdentifier", text(recipe.bundle_id)),
        ("CFBundleName", text(recipe.bundle)),
        ("CFBundleExecutable", text(program)),
        ("CFBundlePackageType", text("APPL")),
        ("CFBundleShortVersionString", text(&version)),
        ("CFBundleVersion", text(&version)),
        ("NSHighResolutionCapable", plist::Value::Boolean(true)),
    ]);
    plist::Value::Dictionary(info).to_file_xml(bundle.join("Contents/Info.plist")).map_err(|e| e.to_string())?;
    Ok(bundle)
}

/// The licence a disk image shows before it opens, or `None` when it has none. Reading it opens
/// nothing. A licence that can't be shown is an error: it is never accepted unread.
fn license_of(image: &Path, work: &Path) -> Result<Option<String>, String> {
    let path = image.to_str().ok_or("unusual characters in the cache folder's path")?;
    let plist_of = |text: String| plist::Value::from_reader_xml(text.as_bytes()).map_err(|_| "couldn't read the disk image".to_string());
    let info = {
        let _one_at_a_time = DISK_IMAGES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        plist_of(process::run(HDIUTIL, &["imageinfo", "-plist", path], TOOL).map_err(|e| format!("couldn't read the disk image: {e}"))?)?
    };
    let licensed = info
        .as_dictionary()
        .and_then(|d| d.get("Properties"))
        .and_then(plist::Value::as_dictionary)
        .and_then(|d| d.get("Software License Agreement"))
        .and_then(plist::Value::as_boolean)
        .ok_or("couldn't tell whether the disk image has a licence, so it wasn't opened")?;
    if !licensed {
        return Ok(None);
    }
    let resources = plist_of(process::run(HDIUTIL, &["udifderez", "-xml", path], TOOL).map_err(|e| format!("couldn't read the licence: {e}"))?)?;
    license_text(&resources, work)?.map(Some).ok_or_else(|| "this disk image has a licence the launcher can't show, so it wasn't opened".into())
}

/// The licence among a disk image's resources: the English one, else the first. Plain `TEXT` is
/// UTF-8 or Mac Roman; `RTF ` is turned into text by macOS.
fn license_text(resources: &plist::Value, work: &Path) -> Result<Option<String>, String> {
    let of_type = |kind: &str| {
        let list = resources.as_dictionary()?.get(kind)?.as_array()?;
        let entries = list.iter().filter_map(plist::Value::as_dictionary);
        let english = entries.clone().find(|e| e.get("Name").and_then(plist::Value::as_string).is_some_and(|n| n.starts_with("English")));
        english.or_else(|| entries.clone().next())?.get("Data")?.as_data()
    };
    let (data, rich) = match (of_type("RTF "), of_type("TEXT")) {
        (_, Some(text)) => (text, false),
        (Some(rtf), None) => (rtf, true),
        (None, None) => return Ok(None),
    };
    if !rich && let Ok(text) = std::str::from_utf8(data) {
        return Ok(mac_consent::readable_license(text));
    }
    let raw = work.join(if rich { "license.rtf" } else { "license.txt" });
    std::fs::write(&raw, data).map_err(|e| e.to_string())?;
    let raw = raw.to_str().ok_or("unusual characters in the cache folder's path")?;
    let text = if rich {
        process::run(TEXTUTIL, &["-convert", "txt", "-stdout", raw], TOOL)
    } else {
        process::run(ICONV, &["-f", "MACROMAN", "-t", "UTF-8", raw], TOOL)
    };
    Ok(mac_consent::readable_license(&text.map_err(|e| format!("couldn't read the licence: {e}"))?))
}

/// `accept` answers the licence question `hdiutil` asks, and is set only after the person's yes.
fn attach(image: &Path, mount: &Path, accept: bool, work: &Path) -> Result<(), String> {
    let (Some(image), Some(mount_s)) = (image.to_str(), mount.to_str()) else { return Err("unusual characters in the cache folder's path".into()) };
    let args = ["attach", "-nobrowse", "-readonly", "-noautoopen", "-noverify", "-mountpoint", mount_s, image];
    let _one_at_a_time = DISK_IMAGES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let answer = work.join("answer");
    if accept {
        std::fs::write(&answer, "Y\n").map_err(|e| e.to_string())?;
    }
    let timeout = Duration::from_secs(300);
    let run = || {
        if !accept {
            return process::run(HDIUTIL, &args, timeout);
        }
        let mut command = process::command(HDIUTIL);
        command.args(args).env("PAGER", "/bin/cat");
        process::run_with_input(command, std::fs::File::open(&answer).map_err(|e| e.to_string())?, HDIUTIL, timeout)
    };
    attach_with_retry(run, || close_leftover(mount), |wait| std::thread::sleep(Duration::from_secs(wait)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tool(program: &str, args: &[&str]) {
        let output = std::process::Command::new(program).args(args).output().unwrap();
        assert!(output.status.success(), "{program} {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    }

    fn app() -> &'static CraftApp {
        CraftApp::by_id("photocraft").unwrap()
    }

    fn recipe() -> Recipe {
        Recipe {
            id: "photocraft",
            repo: "storytold/photocraft",
            asset: "p.dmg",
            kind: PackageKind::Dmg,
            inner: None,
            program: None,
            bundle: "PhotoCraft",
            bundle_id: "ai.storyteller.photocraft",
            team: None,
            min_macos: None,
            known: None,
        }
    }

    /// Our own program in our own bundle, signed ad-hoc unless `sign` is false.
    fn fixture_bundle(folder: &Path, sign: bool) -> PathBuf {
        let bundle = folder.join("PhotoCraft.app");
        let programs = bundle.join("Contents/MacOS");
        std::fs::create_dir_all(&programs).unwrap();
        let info = plist::Dictionary::from_iter(
            [("CFBundleIdentifier", "ai.storyteller.photocraft"), ("CFBundleExecutable", "PhotoCraft"), ("CFBundleShortVersionString", "1.0.0")]
                .map(|(key, value)| (key, plist::Value::String(value.into()))),
        );
        plist::Value::Dictionary(info).to_file_xml(bundle.join("Contents/Info.plist")).unwrap();
        let source = folder.with_extension("c");
        std::fs::write(&source, "int main(void) { return 0; }\n").unwrap();
        let program = programs.join("PhotoCraft");
        tool("/usr/bin/clang", &[source.to_str().unwrap(), "-o", program.to_str().unwrap()]);
        if sign {
            tool(CODESIGN, &["--force", "--sign", "-", bundle.to_str().unwrap()]);
        } else {
            tool(CODESIGN, &["--remove-signature", program.to_str().unwrap()]);
        }
        bundle
    }

    struct Fixture {
        root: tempfile::TempDir,
        paths: Paths,
        image: PathBuf,
        sha256: String,
        release: Release,
    }

    impl Fixture {
        fn new(sign: bool, license: Option<&str>) -> Self {
            let root = tempfile::tempdir().unwrap();
            let paths = Paths::under(root.path());
            for folder in [&paths.cache, &paths.data, &root.path().join("Applications"), &root.path().join("source")] {
                std::fs::create_dir_all(folder).unwrap();
            }
            fixture_bundle(&root.path().join("source"), sign);
            let image = root.path().join("p.dmg");
            {
                let _one_at_a_time = DISK_IMAGES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                tool(
                    HDIUTIL,
                    &[
                        "create",
                        "-quiet",
                        "-fs",
                        "HFS+",
                        "-format",
                        "UDZO",
                        "-srcfolder",
                        root.path().join("source").to_str().unwrap(),
                        image.to_str().unwrap(),
                    ],
                );
                if let Some(text) = license {
                    let resource = |data: Vec<u8>| {
                        plist::Value::Array(vec![plist::Value::Dictionary(plist::Dictionary::from_iter([
                            ("Attributes", plist::Value::String("0x0000".into())),
                            ("Data", plist::Value::Data(data)),
                            ("ID", plist::Value::String("5000".into())),
                            ("Name", plist::Value::String("English".into())),
                        ]))])
                    };
                    let resources = plist::Dictionary::from_iter([
                        ("LPic", resource(vec![0, 0, 0, 1, 0, 0, 0, 0, 0, 0])),
                        ("TEXT", resource(text.as_bytes().to_vec())),
                        // The button labels: without them macOS sees no licence.
                        ("STR#", resource(b"\x00\x06\x07English\x05Agree\x08Disagree\x05Print\x07Save...\x01x".to_vec())),
                    ]);
                    let xml = root.path().join("license.plist");
                    plist::Value::Dictionary(resources).to_file_xml(&xml).unwrap();
                    tool(HDIUTIL, &["udifrez", image.to_str().unwrap(), "-xml", xml.to_str().unwrap(), "-quiet"]);
                }
            }
            let sha256 = sha256_of(&image).unwrap();
            let release = artcraft_launcher_core::release::release_from_sums("storytold/photocraft", "v1.0.0", &[]);
            Self { root, paths, image, sha256, release }
        }

        fn install_as(&self, recipe: &Recipe, close: fn(&Path) -> Result<(), String>) -> Result<PathBuf, String> {
            let applications = self.root.path().join("Applications");
            install(
                &Package { app: app(), recipe, release: &self.release, file: &self.image, sha256: &self.sha256 },
                &Place { existing: None, destination: Some(&applications), approved_replace: None, paths: &self.paths, close },
            )
        }

        fn install(&self, sha256: &str) -> Result<PathBuf, String> {
            let applications = self.root.path().join("Applications");
            install(
                &Package { app: app(), recipe: &recipe(), release: &self.release, file: &self.image, sha256 },
                &Place {
                    existing: None,
                    destination: Some(&applications),
                    approved_replace: None,
                    paths: &self.paths,
                    close: super::super::macos::close_image,
                },
            )
        }

        fn installed(&self) -> usize {
            std::fs::read_dir(self.root.path().join("Applications")).unwrap().count()
        }

        fn answer(&self, yes: bool) {
            assert!(crate::mac_consent::answer(&self.paths, "photocraft", &self.sha256, yes).unwrap());
        }

        fn question(&self) -> Question {
            crate::mac_consent::load(&self.paths).pending.first().cloned().expect("a question is waiting")
        }
    }

    /// #451: a description file that starts with `<!DOCTYPE` and has no `<?xml` line (GUI.for.SingBox) is legal for macOS; the
    /// reader of the launcher takes it too, and a file that is no description file at all is an error, not a guess.
    #[test]
    fn a_description_file_that_starts_with_doctype_is_read() {
        let folder = tempfile::tempdir().unwrap();
        let body = r#"<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleExecutable</key><string>GUI</string></dict></plist>"#;
        let path = folder.path().join("Info.plist");
        std::fs::write(&path, body).unwrap();
        let read = plist::Value::from_file(&path).unwrap();
        assert_eq!(read.as_dictionary().and_then(|dict| dict.get("CFBundleExecutable")).and_then(plist::Value::as_string), Some("GUI"));
        std::fs::write(&path, "not a description file").unwrap();
        assert!(plist::Value::from_file(&path).is_err());
    }

    #[test]
    fn nothing_is_installed_without_a_yes_and_a_different_file_is_refused() {
        let fixture = Fixture::new(true, None);
        let error = fixture.install(&"0".repeat(64)).unwrap_err();
        assert!(error.contains("checksum"), "{error}");
        assert!(crate::mac_consent::load(&fixture.paths).pending.is_empty() && fixture.installed() == 0);

        let error = fixture.install(&fixture.sha256).unwrap_err();
        assert!(error.contains(CONSENT_REQUIRED), "{error}");
        assert_eq!(fixture.installed(), 0);
        assert!(fixture.question().apple_unchecked);

        fixture.answer(false);
        assert!(fixture.install(&fixture.sha256).is_err());
        assert_eq!(fixture.installed(), 0);

        fixture.answer(true);
        let installed = fixture.install(&fixture.sha256).unwrap();
        assert!(installed.join("Contents/MacOS/PhotoCraft").is_file());
    }

    #[test]
    fn quarantine_leaves_only_the_apps_own_folder() {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("A.app");
        std::fs::create_dir_all(app.join("Contents")).unwrap();
        let inside = app.join("Contents/program");
        let outside = root.path().join("neighbour");
        for file in [&inside, &outside] {
            std::fs::write(file, "x").unwrap();
            tool(XATTR, &["-w", "com.apple.quarantine", "0081;0;test;", file.to_str().unwrap()]);
        }
        std::os::unix::fs::symlink(&outside, app.join("Contents/link")).unwrap();
        remove_quarantine(&app).unwrap();
        let marked = |file: &Path| process::run(XATTR, &[file.to_str().unwrap()], TOOL).unwrap().contains("com.apple.quarantine");
        assert!(!marked(&inside));
        assert!(marked(&outside));
        // Nothing to remove is not a failure.
        remove_quarantine(&app).unwrap();
    }

    #[test]
    fn ordinary_dmg_requests_its_licence_and_still_checks_the_publisher() {
        use crate::http::{Http, Stop};
        use crate::install::{self, InstallLocations, Job};

        let fixture = Fixture::new(true, Some("Licence for our ordinary DMG"));
        let release = artcraft_launcher_core::release::release_from_sums(
            app().repo,
            &fixture.release.tag,
            &[(fixture.sha256.clone(), "photocraft-1.0.0-macos-universal.dmg".into())],
        );
        let asset = &release.assets[0];
        let cached = install::download_path(&fixture.paths, asset);
        std::fs::create_dir_all(cached.parent().unwrap()).unwrap();
        std::fs::copy(&fixture.image, &cached).unwrap();
        let http = Http::new().unwrap();
        let locations = InstallLocations { root: Some(fixture.root.path().join("Applications").display().to_string()), ..Default::default() };
        let run = || {
            let mut job = Job {
                http: &http,
                paths: &fixture.paths,
                stop: &Stop::default(),
                phase: &mut |_| {},
                install_locations: &locations,
                replace: false,
                approved_path: None,
                downgrade: None,
                batch: None,
                place: None,
                put_back: None,
            };
            install::install(app(), &release, asset, PackageKind::Dmg, None, None, &mut job).unwrap_err()
        };
        let error = run();
        assert!(error.contains(CONSENT_REQUIRED), "{error}");
        assert_eq!(fixture.question().license.as_deref(), Some("Licence for our ordinary DMG"));
        fixture.answer(false);
        assert!(run().contains(CONSENT_REQUIRED));
        assert_eq!(fixture.installed(), 0);
        fixture.answer(true);
        // Our ad-hoc fixture is not signed by the publisher pinned for the ordinary installer.
        let error = run();
        assert!(error.contains("developer identity"), "{error}");
        assert_eq!(fixture.installed(), 0);
    }

    #[test]
    fn a_licence_is_shown_before_the_disk_image_opens_and_a_no_opens_nothing() {
        let fixture = Fixture::new(true, Some("Our own test licence\rSecond line"));
        let image = fixture.image.canonicalize().unwrap().display().to_string();
        // By full path: other tests have their own `p.dmg` open at the same time.
        let mounted = || process::run(HDIUTIL, &["info"], TOOL).unwrap().contains(&image);
        assert!(fixture.install(&fixture.sha256).is_err());
        let question = fixture.question();
        assert_eq!(question.license.as_deref(), Some("Our own test licence\nSecond line"));
        assert!(!question.apple_unchecked);
        assert!(!mounted() && fixture.installed() == 0);
        fixture.answer(false);
        assert!(!mounted() && fixture.installed() == 0);

        // The licence first, then the question about Apple, then the install.
        assert!(fixture.install(&fixture.sha256).is_err());
        fixture.answer(true);
        assert!(fixture.install(&fixture.sha256).is_err());
        assert!(fixture.question().apple_unchecked && fixture.installed() == 0);
        fixture.answer(true);
        let bundle = fixture.install(&fixture.sha256).unwrap();
        assert!(!mounted());
        tool(bundle.join("Contents/MacOS/PhotoCraft").to_str().unwrap(), &[]);
        let trash = fixture.root.path().join("Trash");
        std::fs::create_dir(&trash).unwrap();
        super::super::macos::move_to_trash_in(&bundle, &trash).unwrap();
        assert!(!bundle.exists() && trash.join("PhotoCraft.app").exists());
    }

    #[test]
    fn an_app_with_no_signature_is_refused_without_a_question() {
        let fixture = Fixture::new(false, None);
        let error = fixture.install(&fixture.sha256).unwrap_err();
        assert!(error.contains("no signature at all"), "{error}");
        assert!(crate::mac_consent::load(&fixture.paths).pending.is_empty() && fixture.installed() == 0);
    }

    #[test]
    fn a_script_that_starts_a_program_is_judged_on_that_program() {
        let root = tempfile::tempdir().unwrap();
        let bundle = fixture_bundle(&root.path().join("source"), true);
        let programs = bundle.join("Contents/MacOS");
        std::fs::rename(programs.join("PhotoCraft"), programs.join("real")).unwrap();
        std::fs::write(programs.join("PhotoCraft"), "#!/bin/sh\nexec \"$(dirname \"$0\")/real\"\n").unwrap();
        check_architecture(&bundle).unwrap();
        std::fs::remove_file(programs.join("real")).unwrap();
        assert!(check_architecture(&bundle).is_err());
    }

    #[test]
    fn a_bare_program_becomes_an_app_after_a_yes() {
        let mut fixture = Fixture::new(true, None);
        let program = fixture.root.path().join("source/PhotoCraft.app/Contents/MacOS/PhotoCraft");
        let bare = fixture.root.path().join("bare");
        tool("/usr/bin/clang", &[fixture.root.path().join("source.c").to_str().unwrap(), "-o", bare.to_str().unwrap()]);
        assert!(program.is_file());
        let archive = fixture.root.path().join("p.zip");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
        zip.start_file("tool", zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut zip, &std::fs::read(&bare).unwrap()).unwrap();
        zip.finish().unwrap();
        fixture.image = archive;
        fixture.sha256 = sha256_of(&fixture.image).unwrap();
        let recipe = Recipe { kind: PackageKind::MacZip, program: Some("tool"), ..recipe() };
        let applications = fixture.root.path().join("Applications");
        let run = || {
            install(
                &Package { app: app(), recipe: &recipe, release: &fixture.release, file: &fixture.image, sha256: &fixture.sha256 },
                &Place {
                    existing: None,
                    destination: Some(&applications),
                    approved_replace: None,
                    paths: &fixture.paths,
                    close: super::super::macos::close_image,
                },
            )
        };
        assert!(run().is_err());
        assert_eq!(fixture.installed(), 0);
        fixture.answer(true);
        let installed = run().unwrap();
        assert!(installed.join("Contents/MacOS/tool").is_file());
        assert!(crate::detect::macos::read_bundle(app(), &installed).is_some());
    }

    /// Closes the image for real, so the test leaves nothing open, and says it could not.
    fn stuck(mount: &Path) -> Result<(), String> {
        super::super::macos::close_image(mount)?;
        Err("still open".into())
    }

    #[test]
    fn a_consented_app_is_not_placed_when_its_disk_image_stays_open() {
        for nested in [false, true] {
            let mut fixture = Fixture::new(true, None);
            let mut recipe = recipe();
            if nested {
                let archive = fixture.root.path().join("p.zip");
                let mut zip = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
                zip.start_file("inside/p.dmg", zip::write::SimpleFileOptions::default()).unwrap();
                std::io::Write::write_all(&mut zip, &std::fs::read(&fixture.image).unwrap()).unwrap();
                zip.finish().unwrap();
                fixture.image = archive;
                fixture.sha256 = sha256_of(&fixture.image).unwrap();
                recipe = Recipe { kind: PackageKind::MacZip, inner: Some("inside/p.dmg"), ..recipe };
            }
            assert!(fixture.install_as(&recipe, super::super::macos::close_image).is_err());
            fixture.answer(true);
            let error = fixture.install_as(&recipe, stuck).unwrap_err();
            assert!(error.contains("still open"), "nested {nested}: {error}");
            assert_eq!(fixture.installed(), 0, "nested {nested}");
            // The same package installs when the image closes.
            fixture.install_as(&recipe, super::super::macos::close_image).unwrap();
        }
    }

    #[test]
    fn hostile_packages_and_licences_are_refused() {
        let work = tempfile::tempdir().unwrap();
        for bytes in [&b""[..], b"PK\x03\x04", b"not a disk image"] {
            let bad = work.path().join("bad");
            std::fs::write(&bad, bytes).unwrap();
            assert!(take_entry(&bad, "x", &work.path().join("x")).is_err());
            assert!(license_of(&bad, work.path()).is_err());
        }
        for resources in [
            plist::Value::String("no".into()),
            plist::Value::Dictionary(plist::Dictionary::from_iter([("TEXT", plist::Value::Array(vec![]))])),
            plist::Value::Dictionary(plist::Dictionary::from_iter([("TEXT", plist::Value::Boolean(true))])),
        ] {
            assert_eq!(license_text(&resources, work.path()), Ok(None));
        }
    }
}
