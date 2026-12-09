//! Checks on an expanded macOS installer package (`.pkg`) that need no Apple tools: whether it
//! runs install scripts, where each component installs, and the single app it carries. Expanding
//! (`pkgutil --expand-full`), placing and verifying stay macOS-only (`super::macos`).
//!
//! A package the launcher takes installs exactly one `.app` in `/Applications`, runs no install
//! script, and reaches nothing through a link.

use std::path::{Path, PathBuf};

/// One component (`<id>.pkg`) of an expanded product package.
#[derive(Debug)]
pub struct Component {
    /// Where its payload installs, from `PackageInfo` (`/` when it names none).
    pub location: String,
    /// The expanded payload folder.
    pub payload: PathBuf,
}

/// Whether `install-location` puts `relative` (in the payload) in `/Applications`.
fn installed_in_applications(location: &str, relative: &Path) -> bool {
    Path::new(location).join(relative).starts_with("/Applications")
}

/// The value of `<string>` after `<key>install-location</key>` in a `PackageInfo` plist, or `None`
/// when it names none (which installs at `/`). Anything else is an error, never a guess.
fn install_location(info: &str) -> Result<Option<String>, String> {
    let Some(keyed) = info.split_once("<key>install-location</key>") else { return Ok(None) };
    let rest = keyed.1;
    let Some(stated) = rest.split_once("<string>") else { return Err("The package names an install destination the launcher cannot read.".into()) };
    let Some((value, _)) = stated.1.split_once("</string>") else {
        return Err("The package names an install destination the launcher cannot read.".into());
    };
    if value.starts_with('/') && !value.chars().any(char::is_control) && value.len() <= 300 {
        Ok(Some(value.to_string()))
    } else {
        Err("The package names an install destination the launcher cannot read.".into())
    }
}

/// The components of the package expanded in `expanded`: their payloads, and refusal when one runs
/// an install script. The destinations are read, not checked, here.
pub fn read_components(expanded: &Path) -> Result<Vec<Component>, String> {
    let mut components = Vec::new();
    let entries = std::fs::read_dir(expanded).map_err(|e| format!("The expanded package cannot be read ({e})."))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("The expanded package cannot be read ({e})."))?;
        let dir = entry.path();
        if !dir.is_dir() || dir.extension().is_none_or(|extension| extension != "pkg") {
            continue;
        }
        let scripts = dir.join("Scripts");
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
        let location = if info.is_file() {
            let text =
                std::fs::read_to_string(&info).map_err(|_| "The package names an install destination the launcher cannot read.".to_string())?;
            install_location(&text)?.unwrap_or_else(|| "/".to_string())
        } else {
            "/".to_string()
        };
        let payload = dir.join("Payload");
        if !payload.is_dir() {
            return Err("The package holds no content to install.".into());
        }
        components.push(Component { location, payload });
    }
    if components.is_empty() {
        return Err("The package holds no component to install.".into());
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
            return Err("The package reaches outside what it installs through a link.".into());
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
            if std::fs::symlink_metadata(&path).map_err(|e| format!("The package content cannot be read ({e})."))?.is_symlink() {
                return Err("The package reaches outside what it installs through a link.".into());
            }
            let relative = path.strip_prefix(payload).map_err(|_| "The package content cannot be read.".to_string())?;
            if !installed_in_applications(location, relative) {
                return Err(format!("The package installs outside /Applications ({}), so it wasn't installed.", relative.display()));
            }
            if path.is_dir() {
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
    fn a_link_in_the_payload_is_refused() {
        let (_root, expanded) = scratch();
        let payload = component(&expanded, Some("/Applications"), &[], &["Foo.app"]);
        std::os::unix::fs::symlink("/etc", payload.join("etc")).unwrap();
        assert!(single_app(std::slice::from_ref(&payload)).unwrap_err().contains("link"));
        assert!(check_destinations("/Applications", &payload).unwrap_err().contains("link"));
    }
}
