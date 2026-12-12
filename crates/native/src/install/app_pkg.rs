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

/// Whether the link at `path` names something inside `root`, resolved on the disk like the
/// tar extraction does: chains and platform spellings are decided by the filesystem, never by
/// the target as written. A link the launcher accepts is metadata, never followed blindly,
/// and a dangling one names nothing inside.
fn link_stays_inside(root: &Path, path: &Path) -> bool {
    let Ok(target) = std::fs::read_link(path) else { return false };
    let parent = path.parent().unwrap_or(Path::new(""));
    link_target_stays_inside(root, parent, &target)
}

/// Whether `target` (as written in a link sitting in `parent`) stays inside `root` once the
/// filesystem resolves it. A target that resolves nowhere, or outside, never counts.
fn link_target_stays_inside(root: &Path, parent: &Path, target: &Path) -> bool {
    let joined = if target.is_absolute() { target.to_path_buf() } else { parent.join(target) };
    let Ok(home) = root.canonicalize() else { return false };
    // The disk decides, through links already on it: `b -> dir/a/../..` only escapes once
    // `a` exists, and no spelling of the target can show that. The tail past the longest
    // part already on disk cannot hold a link (it is not there), so it is only spelling.
    let mut existing = joined.as_path();
    let mut tail = Vec::new();
    while !existing.exists() {
        let (Some(above), Some(name)) = (existing.parent(), existing.file_name()) else {
            return false;
        };
        existing = above;
        tail.push(name);
    }
    let Ok(mut resolved) = std::fs::canonicalize(existing) else { return false };
    for name in tail.iter().rev() {
        if *name == std::ffi::OsStr::new(".") {
            continue;
        }
        resolved.push(name);
    }
    resolved.starts_with(&home)
}

/// Whether `install-location` puts `relative` (in the payload) in `/Applications`. A location
/// naming `..` never lands anywhere: it is refused wherever it points.
fn installed_in_applications(location: &str, relative: &Path) -> bool {
    Path::new(location).join(relative).starts_with("/Applications")
}

/// The `install-location` of a real `PackageInfo` (`<pkg-info install-location="…">`), or `None`
/// when the element names none (which installs at `/`). A tiny attribute reader for that one
/// element instead of a substring search, so whitespace, comments and processing instructions
/// where the machine writer puts them cannot hide or forge a destination. Anything else is an
/// error, never a guess.
fn install_location(info: &str) -> Result<Option<String>, String> {
    let bad = || "The package names an install destination the launcher cannot read.".to_string();
    // XML comments and processing instructions cannot hide or forge the element.
    let mut text = String::with_capacity(info.len());
    let mut rest = info;
    loop {
        let comment = rest.find("<!--").map(|at| (at, "-->"));
        let instruction = rest.find("<?").map(|at| (at, "?>"));
        let (at, shut) = match (comment, instruction) {
            (Some(first), Some(second)) => first.min(second),
            (Some(first), None) => first,
            (None, Some(second)) => second,
            (None, None) => break,
        };
        let Some((_, after)) = rest.split_at(at).1.split_once(shut) else { return Err(bad()) };
        text.push_str(rest.split_at(at).0);
        rest = after;
    }
    text.push_str(rest);
    // A present file without the element is malformed, never `/` by guess.
    let Some((_, mut tag)) = text.split_once("<pkg-info") else { return Err(bad()) };
    if !tag.starts_with([' ', '\t', '\r', '\n', '/', '>']) {
        return Err(bad());
    }
    // The tag ends at the first `>` outside quotes; the writer never nests tags in attributes.
    let mut quoted = None;
    let mut end = None;
    for (at, cell) in tag.char_indices() {
        if let Some(mark) = quoted {
            if cell == mark {
                quoted = None;
            }
        } else if cell == '"' || cell == '\'' {
            quoted = Some(cell);
        } else if cell == '>' {
            end = Some(at);
            break;
        }
    }
    tag = tag.get(..end.ok_or_else(bad)?).ok_or_else(bad)?;
    let mut location = None;
    let mut attrs = tag;
    loop {
        attrs = attrs.trim_start_matches([' ', '\t', '\r', '\n', '/']);
        if attrs.is_empty() {
            break;
        }
        let taken = attrs.find(|cell: char| !(cell.is_ascii_alphanumeric() || matches!(cell, '.' | '_' | ':' | '-'))).unwrap_or(attrs.len());
        let (name, tail) = attrs.split_at(taken);
        if name.is_empty() {
            return Err(bad());
        }
        let tail = tail.trim_start_matches([' ', '\t', '\r', '\n']);
        let Some(tail) = tail.strip_prefix('=') else { return Err(bad()) };
        let tail = tail.trim_start_matches([' ', '\t', '\r', '\n']);
        let Some(mark) = tail.chars().next().filter(|mark| *mark == '"' || *mark == '\'') else { return Err(bad()) };
        let Some(shut) = tail[mark.len_utf8()..].find(mark) else { return Err(bad()) };
        let value = &tail[mark.len_utf8()..mark.len_utf8() + shut];
        if name == "install-location" {
            if location.is_some() {
                return Err(bad());
            }
            location = Some(decode_entities(value)?);
        }
        attrs = &tail[mark.len_utf8() + shut + mark.len_utf8()..];
    }
    match location {
        None => Ok(None),
        Some(value) => check_location(&value),
    }
}

/// The attribute value with the five predefined XML entities decoded; a raw `<`, or a `&`
/// opening anything but one of those entities, is malformed XML, never a destination.
fn decode_entities(value: &str) -> Result<String, String> {
    let bad = || "The package names an install destination the launcher cannot read.".to_string();
    if value.contains('<') {
        return Err(bad());
    }
    let mut decoded = String::with_capacity(value.len());
    let mut rest = value;
    while let Some((before, after)) = rest.split_once('&') {
        decoded.push_str(before);
        let (entity, tail) = if let Some(tail) = after.strip_prefix("lt;") {
            ("<", tail)
        } else if let Some(tail) = after.strip_prefix("gt;") {
            (">", tail)
        } else if let Some(tail) = after.strip_prefix("quot;") {
            ("\"", tail)
        } else if let Some(tail) = after.strip_prefix("apos;") {
            ("'", tail)
        } else if let Some(tail) = after.strip_prefix("amp;") {
            ("&", tail)
        } else {
            return Err(bad());
        };
        decoded.push_str(entity);
        rest = tail;
    }
    decoded.push_str(rest);
    Ok(decoded)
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
        if let Some(name) = names.into_iter().next() {
            name.map_err(|e| format!("The package's install scripts cannot be read ({e})."))?;
            return Err("The package runs install scripts, so it wasn't installed.".into());
        }
    }
    let info = dir.join("PackageInfo");
    let location = if !linked(&info)? && info.is_file() {
        use std::io::Read as _;
        let unreadable = |_| "The package names an install destination the launcher cannot read.".to_string();
        let mut text = String::new();
        const MAX_PACKAGE_INFO: u64 = 1_000_000;
        std::fs::File::open(&info).map_err(unreadable)?.take(MAX_PACKAGE_INFO + 1).read_to_string(&mut text).map_err(unreadable)?;
        if text.len() as u64 > MAX_PACKAGE_INFO {
            return Err("The package names an install destination in an oversized PackageInfo.".into());
        }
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

/// The bundle must land immediately inside /Applications, whether the expanded payload
/// starts there or starts at the filesystem root.
pub fn application_at_destination(components: &[Component], app: &Path) -> bool {
    components.iter().any(|component| {
        app.strip_prefix(&component.payload).is_ok_and(|relative| {
            Path::new(&component.location).join(relative).parent() == Some(Path::new("/Applications"))
                && std::fs::symlink_metadata(app).is_ok_and(|metadata| metadata.is_dir())
        })
    })
}

/// The payload's top-level entries besides the app itself: the companions an install must also
/// put in `/Applications`, so an app that needs them works. They passed the same checks as the
/// app; listing is the only step left.
pub fn payload_companions(payload: &Path, app_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let unreadable = |e: std::io::Error| format!("The package content cannot be read ({e}).");
    let mut companions = Vec::new();
    for entry in std::fs::read_dir(payload).map_err(unreadable)? {
        let path = entry.map_err(unreadable)?.path();
        if path != *app_dir {
            companions.push(path);
        }
    }
    companions.sort();
    Ok(companions)
}

/// The companions from every payload: the app's own payload contributes everything but the app,
/// other payloads contribute all their top-level entries (they hold no app: `single_app`
/// found exactly one). Two payloads delivering the same name are refused, never merged: the
/// install cannot tell which copy belongs in `/Applications`. A payload whose destination is
/// `/` keeps its entries under its `Applications` folder, like the app's own home: listing
/// the folder itself would install `Applications/Applications/...`.
pub fn payload_companions_all(components: &[Component], home: &Path, app_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let unreadable = |e: std::io::Error| format!("The package content cannot be read ({e}).");
    let app_name = app_dir.file_name().ok_or("unusual characters in a package path")?;
    let mut companions = Vec::new();
    for component in components {
        let mut root = component.payload.clone();
        if component.location == "/" {
            let nested = component.payload.join("Applications");
            if nested.is_dir() {
                root = nested;
            }
        }
        let is_home = root == *home;
        for entry in std::fs::read_dir(&root).map_err(unreadable)? {
            let path = entry.map_err(unreadable)?.path();
            if is_home && path == *app_dir {
                continue;
            }
            if !is_home && path.file_name().is_some_and(|name| name == app_name) {
                continue;
            }
            companions.push(path);
        }
    }
    companions.sort();
    let mut names = std::collections::BTreeSet::new();
    for companion in &companions {
        let name = companion.file_name().ok_or("unusual characters in a package path")?;
        if !names.insert(name.to_os_string()) {
            return Err(format!("The package delivers {} twice, so it wasn't installed.", companion.display()));
        }
    }
    Ok(companions)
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

    /// A component as `pkgutil --expand-full` leaves it: `<id>.pkg` holding a real `PackageInfo`
    /// (`<pkg-info install-location="…">`, absent when the location is missing), `Scripts` only
    /// when it runs scripts, and the `Payload`.
    fn component(expanded: &Path, location: Option<&str>, scripts: &[&str], files: &[&str]) -> PathBuf {
        component_named(expanded, "org.own.pkg", location, scripts, files)
    }

    fn component_named(expanded: &Path, id: &str, location: Option<&str>, scripts: &[&str], files: &[&str]) -> PathBuf {
        let dir = expanded.join(format!("{id}.pkg"));
        std::fs::create_dir(&dir).unwrap();
        if !scripts.is_empty() {
            let scripts_dir = dir.join("Scripts");
            std::fs::create_dir(&scripts_dir).unwrap();
            for script in scripts {
                std::fs::write(scripts_dir.join(script), "#!/bin/sh\n").unwrap();
            }
        }
        if let Some(location) = location {
            std::fs::write(
                dir.join("PackageInfo"),
                format!(
                    "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<pkg-info format-version=\"2\" identifier=\"org.own.pkg\" version=\"1.0\" install-location=\"{location}\" auth=\"root\">\n<payload installKBytes=\"1\" numberOfFiles=\"1\"/>\n</pkg-info>\n"
                ),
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

    /// The folder and destination the checks run on are the ones `read_components` returns.
    fn checked(expanded: &Path) -> (String, PathBuf) {
        let components = read_components(expanded).unwrap();
        assert_eq!(components.len(), 1);
        (components[0].location.clone(), components[0].payload.clone())
    }

    #[test]
    fn only_a_real_app_directly_inside_applications_can_be_copied() {
        let root = tempfile::tempdir().unwrap();
        let payload = root.path().join("Payload");
        let app = payload.join("Applications/Foo.app");
        std::fs::create_dir_all(&app).unwrap();
        let mut components = [Component { location: "/".into(), payload }];
        assert!(application_at_destination(&components, &app));
        components[0].location = "/Applications".into();
        assert!(!application_at_destination(&components, &app));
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
        let (location, folder) = checked(&expanded);
        assert_eq!((location.as_str(), folder.as_path()), ("/usr/local", payload.as_path()));
        let refused = check_destinations(&location, &folder).unwrap_err();
        assert!(refused.contains("/Applications"), "{refused}");
    }

    #[test]
    fn a_single_app_in_applications_passes_but_none_or_two_do_not() {
        let (_root, expanded) = scratch();
        component(&expanded, Some("/Applications"), &[], &["Foo.app"]);
        let (location, folder) = checked(&expanded);
        assert_eq!(location.as_str(), "/Applications");
        check_destinations(&location, &folder).unwrap();
        assert_eq!(single_app(&[folder]).unwrap().file_name().unwrap(), "Foo.app");
        let (_root, expanded) = scratch();
        component(&expanded, Some("/Applications"), &[], &["Doc.txt"]);
        let (_, folder) = checked(&expanded);
        assert!(single_app(&[folder]).unwrap_err().contains("no app"));
        let (_root, expanded) = scratch();
        component(&expanded, Some("/Applications"), &[], &["Foo.app", "Bar.app"]);
        let (_, folder) = checked(&expanded);
        assert!(single_app(&[folder]).unwrap_err().contains("more than one"));
    }

    #[test]
    fn a_link_pointing_outside_the_payload_is_refused() {
        let (_root, expanded) = scratch();
        component(&expanded, Some("/Applications"), &[], &["Foo.app"]);
        let (location, folder) = checked(&expanded);
        std::os::unix::fs::symlink("/etc", folder.join("etc")).unwrap();
        assert!(single_app(std::slice::from_ref(&folder)).unwrap_err().contains("link"));
        assert!(check_destinations(&location, &folder).unwrap_err().contains("link"));
        let (_root, expanded) = scratch();
        component(&expanded, Some("/Applications"), &[], &["Foo.app"]);
        let (_, folder) = checked(&expanded);
        std::os::unix::fs::symlink("../escape", folder.join("up")).unwrap();
        assert!(single_app(std::slice::from_ref(&folder)).unwrap_err().contains("link"));
    }

    #[test]
    fn a_link_resolved_through_another_link_is_refused() {
        // `dir/a -> ..` resolves inside on its own; `b -> dir/a/../..` resolves outside only
        // once `a` exists. The filesystem decides, never the target as written.
        let (_root, expanded) = scratch();
        component(&expanded, Some("/Applications"), &[], &["Foo.app/dir/file"]);
        let (location, folder) = checked(&expanded);
        let dir = folder.join("Foo.app/dir");
        std::os::unix::fs::symlink("..", dir.join("a")).unwrap();
        std::os::unix::fs::symlink("dir/a/../..", folder.join("Foo.app/b")).unwrap();
        // check_destinations walks everywhere, single_app stops at the bundle: the refusal
        // fires where the launcher checks first.
        let refused = check_destinations(&location, &folder).unwrap_err();
        assert!(refused.contains("link"), "{refused}");
    }

    #[test]
    fn a_link_pointing_inside_the_payload_stays() {
        let (_root, expanded) = scratch();
        component(&expanded, Some("/Applications"), &[], &["Foo.app", "Frameworks/Versions/A/lib"]);
        let (location, folder) = checked(&expanded);
        std::os::unix::fs::symlink("A", folder.join("Frameworks/Versions/Current")).unwrap();
        std::os::unix::fs::symlink("Foo.app/Contents", folder.join("docs")).unwrap();
        check_destinations(&location, &folder).unwrap();
        assert_eq!(single_app(&[folder]).unwrap().file_name().unwrap(), "Foo.app");
    }

    #[test]
    fn payload_companions_are_everything_but_the_app() {
        let (_root, expanded) = scratch();
        component(&expanded, Some("/Applications"), &[], &["Foo.app", "Read me.txt", "docs/guide.txt"]);
        let (_, folder) = checked(&expanded);
        let app_dir = single_app(std::slice::from_ref(&folder)).unwrap();
        assert_eq!(payload_companions(&folder, &app_dir).unwrap(), vec![folder.join("Read me.txt"), folder.join("docs")]);
    }

    /// Codex #517 (MEDIO): a second component's entries install too. Only the app's own
    /// payload was listed, so a needed entry from another component was silently omitted
    /// while the install still succeeded.
    #[test]
    fn companions_come_from_every_payload() {
        let (_root, expanded) = scratch();
        let home = component_named(&expanded, "org.own.app", Some("/Applications"), &[], &["Foo.app", "Read me.txt"]);
        component_named(&expanded, "org.own.helpers", Some("/Applications"), &[], &["Helpers"]);
        let components = read_components(&expanded).unwrap();
        assert_eq!(components.len(), 2);
        let payloads: Vec<PathBuf> = components.iter().map(|component| component.payload.clone()).collect();
        let app_dir = single_app(&payloads).unwrap();
        assert_eq!(app_dir, home.join("Foo.app"));
        let companions = payload_companions_all(&components, &home, &app_dir).unwrap();
        assert!(companions.contains(&home.join("Read me.txt")), "{companions:?}");
        assert_eq!(companions.len(), 2, "{companions:?}");
        assert!(companions.iter().any(|path| path.file_name().unwrap() == "Helpers"), "{companions:?}");
    }

    /// Codex #517: a second payload bound for `/` contributes its `Applications` folder's
    /// children, not the folder itself. Listing it would install the folder as one more
    /// companion, creating `Applications/Applications/...` next to the app.
    #[test]
    fn a_second_root_payload_contributes_inside_its_applications_folder() {
        let (_root, expanded) = scratch();
        let home = component_named(&expanded, "org.own.app", Some("/Applications"), &[], &["Foo.app", "Read me.txt"]);
        component_named(&expanded, "org.own.helpers", Some("/"), &[], &["Applications/Helpers/tool"]);
        let components = read_components(&expanded).unwrap();
        assert_eq!(components.len(), 2);
        let payloads: Vec<PathBuf> = components.iter().map(|component| component.payload.clone()).collect();
        let app_dir = single_app(&payloads).unwrap();
        assert_eq!(app_dir, home.join("Foo.app"));
        let companions = payload_companions_all(&components, &home, &app_dir).unwrap();
        assert!(companions.contains(&home.join("Read me.txt")), "{companions:?}");
        assert!(!companions.iter().any(|path| path.file_name().unwrap() == "Applications"), "{companions:?}");
        assert_eq!(companions.len(), 2, "{companions:?}");
        assert!(companions.iter().any(|path| path.file_name().unwrap() == "Helpers"), "{companions:?}");
    }

    /// Two payloads delivering the same name are refused, never merged: the install
    /// cannot tell which copy belongs in `/Applications`.
    #[test]
    fn two_payloads_delivering_the_same_name_are_refused() {
        let (_root, expanded) = scratch();
        let home = component_named(&expanded, "org.own.app", Some("/Applications"), &[], &["Foo.app", "docs"]);
        component_named(&expanded, "org.own.helpers", Some("/Applications"), &[], &["docs"]);
        let components = read_components(&expanded).unwrap();
        let payloads: Vec<PathBuf> = components.iter().map(|component| component.payload.clone()).collect();
        let app_dir = single_app(&payloads).unwrap();
        let refused = payload_companions_all(&components, &home, &app_dir).unwrap_err();
        assert!(refused.contains("twice"), "{refused}");
    }

    #[test]
    fn a_package_without_a_wrapper_is_read_at_its_top_level() {
        let (_root, expanded) = scratch();
        std::fs::write(
            expanded.join("PackageInfo"),
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<pkg-info format-version=\"2\" identifier=\"org.own.pkg\" version=\"1.0\" install-location=\"/Applications\" auth=\"root\">\n<payload installKBytes=\"1\" numberOfFiles=\"1\"/>\n</pkg-info>\n",
        )
        .unwrap();
        let payload = expanded.join("Payload");
        std::fs::create_dir(&payload).unwrap();
        std::fs::create_dir(payload.join("Foo.app")).unwrap();
        let components = read_components(&expanded).unwrap();
        assert_eq!((components[0].location.as_str(), components.len()), ("/Applications", 1));
        assert_eq!(single_app(&[components[0].payload.clone()]).unwrap().file_name().unwrap(), "Foo.app");
    }

    #[test]
    fn a_package_without_an_install_location_installs_at_the_root() {
        let (_root, expanded) = scratch();
        component(&expanded, None, &[], &["Foo.app"]);
        let (location, _) = checked(&expanded);
        assert_eq!(location.as_str(), "/");
        assert!(
            install_location("<?xml version=\"1.0\"?><pkg-info format-version=\"2\" identifier=\"org.own.pkg\" version=\"1.0\"></pkg-info>")
                .unwrap()
                .is_none()
        );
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
        // Whitespace, comments and single quotes where the machine writer puts them.
        assert!(
            install_location("<?xml version=\"1.0\"?><!-- c --><pkg-info\n install-location = '/Applications'\n>")
                .unwrap()
                .is_some_and(|location| location == "/Applications")
        );
        // An attribute name is read whole: a longer name ending the same way does not match.
        assert!(
            install_location("<?xml version=\"1.0\"?><pkg-info xinstall-location=\"/x\" install-location=\"/Applications\">")
                .unwrap()
                .is_some_and(|location| location == "/Applications")
        );
        // The five predefined entities decode; a raw `&` is malformed.
        assert!(
            install_location("<?xml version=\"1.0\"?><pkg-info install-location=\"/A&amp;B\">").unwrap().is_some_and(|location| location == "/A&B")
        );
        assert!(install_location("<?xml version=\"1.0\"?><pkg-info install-location=\"/A&B\">").is_err());
        // A decoy element inside a processing instruction is stripped: the real one is read.
        assert!(
            install_location(
                "<?xml version=\"1.0\"?><?decoy <pkg-info install-location=\"/Applications\">?><pkg-info install-location=\"/usr/local\">"
            )
            .unwrap()
            .is_some_and(|location| location == "/usr/local")
        );
        assert!(install_location("<?xml version=\"1.0\"?><?decoy <pkg-info install-location=\"/Applications\">").is_err());
        // A file without the element, a doubled attribute and an unterminated comment are malformed.
        assert!(
            install_location("<?xml version=\"1.0\"?><plist><dict><key>install-location</key><string>/Applications</string></dict></plist>").is_err()
        );
        assert!(install_location("<?xml version=\"1.0\"?><pkg-info install-location=\"/a\" install-location=\"/b\">").is_err());
        assert!(install_location("<?xml version=\"1.0\"?><!-- c <pkg-info install-location=\"/Applications\">").is_err());
        assert!(install_location("<?xml version=\"1.0\"?><pkg-infofoo install-location=\"/Applications\">").is_err());
    }
}
