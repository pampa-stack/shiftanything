//! Checks on an expanded macOS installer package (`.pkg`) that need no Apple tools: whether it
//! runs install scripts, where each component installs, and the single app it carries. Expanding
//! (`pkgutil --expand-full`), placing and verifying stay macOS-only (`super::macos`).
//!
//! A package the launcher takes installs exactly one `.app` in `/Applications`, runs no install
//! script, and reaches nothing outside its payload through a link: a link pointing inside stays,
//! never followed.

use std::path::{Component as PathComponent, Path, PathBuf};

/// One component (`<id>.pkg`) of an expanded product package.
#[derive(Debug)]
pub struct Component {
    /// Where its payload installs, from `PackageInfo` (`/` when it names none).
    pub location: String,
    /// The expanded payload folder.
    pub payload: PathBuf,
}

/// Whether the link at `path` names something inside `root`: an absolute target, or one climbing
/// past the root, never counts. A link the launcher accepts is metadata, never followed blindly.
fn link_stays_inside(root: &Path, path: &Path) -> bool {
    let Ok(target) = std::fs::read_link(path) else { return false };
    let parent = path.parent().unwrap_or(Path::new(""));
    link_target_stays_inside(root, parent, &target)
}

/// Whether `target` (as written in a link sitting in `parent`) stays inside `root`, resolved
/// lexically so a target that cannot be read still cannot point outside.
pub(super) fn link_target_stays_inside(root: &Path, parent: &Path, target: &Path) -> bool {
    let joined = if target.is_absolute() { target.to_path_buf() } else { parent.join(target) };
    let mut normal = PathBuf::new();
    for part in joined.components() {
        match part {
            PathComponent::CurDir => {}
            PathComponent::ParentDir => {
                normal.pop();
            }
            _ => normal.push(part),
        }
    }
    normal.starts_with(root)
}

/// Whether `install-location` puts `relative` (in the payload) in `/Applications`. A location
/// naming `..` never lands anywhere: it is refused wherever it points.
fn installed_in_applications(location: &str, relative: &Path) -> bool {
    Path::new(location).join(relative).starts_with("/Applications")
}

/// The `install-location` of a `PackageInfo` plist, or `None` when it names none (which installs
/// at `/`). A tiny dict reader (keys, strings, comments) instead of a substring search, so
/// whitespace and comments where the machine writer puts them cannot hide a destination.
/// Anything else is an error, never a guess.
fn install_location(info: &str) -> Result<Option<String>, String> {
    let bad = || "The package names an install destination the launcher cannot read.".to_string();
    let mut rest = info;
    while let Some(keyed) = rest.split_once("<key>") {
        rest = keyed.1;
        let Some((name, after)) = rest.split_once("</key>") else { return Err(bad()) };
        rest = after;
        if name.trim() != "install-location" {
            continue;
        }
        let mut value = rest;
        loop {
            if let Some(stripped) = value.trim_start().strip_prefix("<!--") {
                let Some((_, after)) = stripped.split_once("-->") else { return Err(bad()) };
                value = after;
                continue;
            }
            let Some(stated) = value.trim_start().strip_prefix("<string>") else { return Err(bad()) };
            let Some((text, _)) = stated.split_once("</string>") else { return Err(bad()) };
            return check_location(text);
        }
    }
    Ok(None)
}

/// The destination as written, accepted only when absolute, short, and without `..` or controls.
fn check_location(value: &str) -> Result<Option<String>, String> {
    let bad = || "The package names an install destination the launcher cannot read.".to_string();
    let absolute = value.starts_with('/');
    let clean = !value.chars().any(char::is_control) && value.len() <= 300;
    let flat = !Path::new(value).components().any(|part| matches!(part, PathComponent::ParentDir));
    if absolute && clean && flat { Ok(Some(value.to_string())) } else { Err(bad()) }
}

/// One component directory: its payload, and refusal when it runs an install script or reaches
/// outside through a link. The destination is read, not checked, here.
fn read_component(dir: &Path) -> Result<Component, String> {
    let linked = |path: &Path| -> Result<bool, String> {
        match std::fs::symlink_metadata(path) {
            Ok(meta) => Ok(meta.is_symlink()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(format!("The package content cannot be read ({error}).")),
        }
    };
    let scripts = dir.join("Scripts");
    if linked(&scripts)? {
        return Err("The package reaches outside what it installs through a link.".into());
    }
    if scripts.is_dir() {
        let names = std::fs::read_dir(&scripts).map_err(|e| format!("The package's install scripts cannot be read ({e})."))?;
        for name in names {
            let name = name.map_err(|e| format!("The package's install scripts cannot be read ({e})."))?;
            let script = name.file_name().to_string_lossy().to_lowercase();
            if script.starts_with("preinstall") || script.starts_with("postinstall") {
                return Err("The package runs install scripts, so it wasn't installed.".into());
            }
        }
    }
    let info = dir.join("PackageInfo");
    let location = if !linked(&info)? && info.is_file() {
        let text = std::fs::read_to_string(&info).map_err(|_| "The package names an install destination the launcher cannot read.".to_string())?;
        install_location(&text)?.unwrap_or_else(|| "/".to_string())
    } else {
        "/".to_string()
    };
    let payload = dir.join("Payload");
    if linked(&payload)? {
        return Err("The package reaches outside what it installs through a link.".into());
    }
    if !payload.is_dir() {
        return Err("The package holds no content to install.".into());
    }
    Ok(Component { location, payload })
}

/// The components of the package expanded in `expanded`: their payloads, and refusal when one runs
/// an install script. A package without wrapper directories carries one component at its top level.
pub fn read_components(expanded: &Path) -> Result<Vec<Component>, String> {
    let linked = |path: &Path| -> Result<bool, String> {
        match std::fs::symlink_metadata(path) {
            Ok(meta) => Ok(meta.is_symlink()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(format!("The expanded package cannot be read ({error}).")),
        }
    };
    let mut components = Vec::new();
    let entries = std::fs::read_dir(expanded).map_err(|e| format!("The expanded package cannot be read ({e})."))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("The expanded package cannot be read ({e})."))?;
        let dir = entry.path();
        if !dir.is_dir() || dir.extension().is_none_or(|extension| extension != "pkg") {
            continue;
        }
        if linked(&dir)? {
            return Err("The package reaches outside what it installs through a link.".into());
        }
        components.push(read_component(&dir)?);
    }
    if components.is_empty() {
        components.push(read_component(expanded).map_err(|_| "The package holds no component to install.".to_string())?);
    }
    Ok(components)
}

/// The single `.app` the `payloads` install in `/Applications`: refusal when there is none, more
/// than one, a link, or anything landing outside it.
pub fn single_app(payloads: &[PathBuf]) -> Result<PathBuf, String> {
    let mut apps = Vec::new();
    for payload in payloads {
        collect(payload, payload, &mut apps)?;
    }
    match apps.as_slice() {
        [only] => Ok(only.clone()),
        [] => Err("The package installs no app in /Applications.".into()),
        _ => Err("The package installs more than one app.".into()),
    }
}

fn collect(home: &Path, dir: &Path, apps: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("The package content cannot be read ({e})."))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("The package content cannot be read ({e})."))?;
        let path = entry.path();
        if std::fs::symlink_metadata(&path).map_err(|e| format!("The package content cannot be read ({e})."))?.is_symlink() {
            // An accepted link is metadata, never descended: its target is walked on its own when
            // it sits inside the payload, and recorded only when it is the app itself.
            if !link_stays_inside(home, &path) {
                return Err("The package reaches outside what it installs through a link.".into());
            }
            if path.extension().is_some_and(|extension| extension == "app") && path.is_dir() {
                apps.push(path);
            }
            continue;
        }
        let _ = path.strip_prefix(home).map_err(|_| "The package content cannot be read.".to_string())?;
        if path.is_dir() {
            if path.extension().is_some_and(|extension| extension == "app") {
                apps.push(path);
            } else {
                collect(home, &path, apps)?;
            }
        }
    }
    Ok(())
}

/// Every entry of `payload` must land in `/Applications` with `location`: the refusal, if any.
pub fn check_destinations(location: &str, payload: &Path) -> Result<(), String> {
    let mut stack = vec![payload.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir).map_err(|e| format!("The package content cannot be read ({e})."))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("The package content cannot be read ({e})."))?;
            let path = entry.path();
            let linked = std::fs::symlink_metadata(&path).map_err(|e| format!("The package content cannot be read ({e})."))?.is_symlink();
            if linked && !link_stays_inside(payload, &path) {
                return Err("The package reaches outside what it installs through a link.".into());
            }
            let relative = path.strip_prefix(payload).map_err(|_| "The package content cannot be read.".to_string())?;
            if !installed_in_applications(location, relative) {
                return Err(format!("The package installs outside /Applications ({}), so it wasn't installed.", relative.display()));
            }
            if !linked && path.is_dir() {
                stack.push(path);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch() -> (tempfile::TempDir, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let expanded = root.path().join("espanso");
        std::fs::create_dir(&expanded).unwrap();
        (root, expanded)
    }

    fn component(expanded: &Path, location: Option<&str>, scripts: &[&str], files: &[&str]) -> PathBuf {
        let dir = expanded.join("org.own.pkg.pkg");
        std::fs::create_dir(&dir).unwrap();
        let scripts_dir = dir.join("Scripts");
        std::fs::create_dir(&scripts_dir).unwrap();
        for script in scripts {
            std::fs::write(scripts_dir.join(script), "#!/bin/sh\n").unwrap();
        }
        if let Some(location) = location {
            std::fs::write(
                dir.join("PackageInfo"),
                format!("<?xml version=\"1.0\"?><plist><dict><key>install-location</key><string>{location}</string></dict></plist>"),
            )
            .unwrap();
        }
        let payload = dir.join("Payload");
        std::fs::create_dir(&payload).unwrap();
        for file in files {
            let path = payload.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            if file.ends_with(".app") {
                std::fs::create_dir(&path).unwrap();
            } else {
                std::fs::write(&path, b"data").unwrap();
            }
        }
        payload
    }

    #[test]
    fn a_package_with_install_scripts_is_refused() {
        let (_root, expanded) = scratch();
        component(&expanded, Some("/Applications"), &["postinstall"], &["Foo.app"]);
        assert!(read_components(&expanded).unwrap_err().contains("scripts"));
        let (_root, expanded) = scratch();
        component(&expanded, Some("/Applications"), &["preinstall"], &["Foo.app"]);
        assert!(read_components(&expanded).unwrap_err().contains("scripts"));
    }

    #[test]
    fn a_package_installing_outside_applications_is_refused() {
        let (_root, expanded) = scratch();
        let payload = component(&expanded, Some("/usr/local"), &[], &["bin/tool"]);
        let refused = check_destinations("/usr/local", &payload).unwrap_err();
        assert!(refused.contains("/Applications"), "{refused}");
    }

    #[test]
    fn a_single_app_in_applications_passes_but_none_or_two_do_not() {
        let (_root, expanded) = scratch();
        let payload = component(&expanded, Some("/Applications"), &[], &["Foo.app"]);
        let components = read_components(&expanded).unwrap();
        assert_eq!((components[0].location.as_str(), components[0].payload.as_path()), ("/Applications", payload.as_path()));
        check_destinations("/Applications", &payload).unwrap();
        assert_eq!(single_app(&[payload]).unwrap().file_name().unwrap(), "Foo.app");
        let (_root, expanded) = scratch();
        let payload = component(&expanded, Some("/Applications"), &[], &["Doc.txt"]);
        assert!(single_app(&[payload]).unwrap_err().contains("no app"));
        let (_root, expanded) = scratch();
        let payload = component(&expanded, Some("/Applications"), &[], &["Foo.app", "Bar.app"]);
        assert!(single_app(&[payload]).unwrap_err().contains("more than one"));
    }

    #[test]
    fn a_link_pointing_outside_the_payload_is_refused() {
        let (_root, expanded) = scratch();
        let payload = component(&expanded, Some("/Applications"), &[], &["Foo.app"]);
        std::os::unix::fs::symlink("/etc", payload.join("etc")).unwrap();
        assert!(single_app(std::slice::from_ref(&payload)).unwrap_err().contains("link"));
        assert!(check_destinations("/Applications", &payload).unwrap_err().contains("link"));
        let (_root, expanded) = scratch();
        let payload = component(&expanded, Some("/Applications"), &[], &["Foo.app"]);
        std::os::unix::fs::symlink("../escape", payload.join("up")).unwrap();
        assert!(single_app(std::slice::from_ref(&payload)).unwrap_err().contains("link"));
    }

    #[test]
    fn a_link_pointing_inside_the_payload_stays() {
        let (_root, expanded) = scratch();
        let payload = component(&expanded, Some("/Applications"), &[], &["Foo.app", "Frameworks/Versions/A/lib"]);
        std::os::unix::fs::symlink("A", payload.join("Frameworks/Versions/Current")).unwrap();
        std::os::unix::fs::symlink("Foo.app/Contents", payload.join("docs")).unwrap();
        check_destinations("/Applications", &payload).unwrap();
        assert_eq!(single_app(&[payload]).unwrap().file_name().unwrap(), "Foo.app");
    }

    #[test]
    fn a_package_without_a_wrapper_is_read_at_its_top_level() {
        let (_root, expanded) = scratch();
        std::fs::write(
            expanded.join("PackageInfo"),
            "<?xml version=\"1.0\"?><plist><dict><key>install-location</key><string>/Applications</string></dict></plist>",
        )
        .unwrap();
        let payload = expanded.join("Payload");
        std::fs::create_dir(&payload).unwrap();
        std::fs::create_dir(payload.join("Foo.app")).unwrap();
        let components = read_components(&expanded).unwrap();
        assert_eq!((components[0].location.as_str(), components.len()), ("/Applications", 1));
        assert_eq!(single_app(&[payload]).unwrap().file_name().unwrap(), "Foo.app");
    }

    #[test]
    fn a_linked_component_or_payload_is_refused() {
        let (_root, expanded) = scratch();
        component(&expanded, Some("/Applications"), &[], &["Foo.app"]);
        let elsewhere = expanded.join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, expanded.join("org.evil.pkg.pkg")).unwrap();
        assert!(read_components(&expanded).unwrap_err().contains("link"));
        let (_root, expanded) = scratch();
        let payload = component(&expanded, Some("/Applications"), &[], &["Foo.app"]);
        let moved = payload.parent().unwrap().join("Moved");
        std::fs::rename(&payload, &moved).unwrap();
        std::os::unix::fs::symlink(&moved, &payload).unwrap();
        assert!(read_components(&expanded).unwrap_err().contains("link"));
    }

    #[test]
    fn a_destination_climbing_out_is_refused() {
        let (_root, expanded) = scratch();
        component(&expanded, Some("/Applications/../Library"), &[], &["Foo.app"]);
        assert!(read_components(&expanded).unwrap_err().contains("destination"));
        assert!(
            install_location(
                "<?xml version=\"1.0\"?><plist><dict><!-- c --><key>\n install-location \n</key><string>/Applications</string></dict></plist>"
            )
            .unwrap()
            .is_some_and(|location| location == "/Applications")
        );
        assert!(install_location("<?xml version=\"1.0\"?><plist><dict><key>other</key><string>/x</string></dict></plist>").unwrap().is_none());
    }
}
