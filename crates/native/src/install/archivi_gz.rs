//! The `.tar.gz` app folders of `artcraft_launcher_core::archivi_linux` (Linux): the check of what
//! the app needs from the system, the install through `archive_tree`, and how a running copy is found.
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use artcraft_launcher_core::archivi_linux::{ArchiveRecipe, SystemProgram};

use super::archive_tree::{self, Options};
use super::{CraftApp, Paths, SYSTEM_BIN_DIRS};

/// Refuses, before anything is downloaded, an install whose app couldn't start here: a library or a
/// program it loads from the system is missing, or its folder's path is one it can't start from.
pub fn check_system(app: &CraftApp, recipe: &ArchiveRecipe, paths: &Paths) -> Result<(), String> {
    archive_tree::check_system(app, &recipe.layout, paths)?;
    let path = std::env::var_os("PATH").unwrap_or_default();
    let java_home = std::env::var_os("JAVA_HOME").map(|home| PathBuf::from(home).join("bin"));
    let mut dirs: Vec<PathBuf> = std::env::split_paths(&path).filter(|dir| dir.is_absolute()).collect();
    dirs.extend(SYSTEM_BIN_DIRS.iter().map(PathBuf::from));
    dirs.extend(java_home);
    let missing = missing_programs(recipe, &dirs);
    if missing.is_empty() {
        return Ok(());
    }
    let names: Vec<String> = missing.iter().map(|program| program.name.replace('|', " or ")).collect();
    let packages: Vec<&str> = missing.iter().map(|program| program.debian_package).collect();
    Err(format!(
        "{} needs programs that aren't installed: {}. On Ubuntu or Debian install them with: sudo apt install {}",
        app.name,
        names.join(", "),
        packages.join(" ")
    ))
}

/// The programs of `recipe` that none of `dirs` holds as an executable file.
fn missing_programs<'a>(recipe: &'a ArchiveRecipe, dirs: &[PathBuf]) -> Vec<&'a SystemProgram> {
    recipe
        .programs
        .iter()
        .filter(|program| {
            // `a|b` names alternatives: any one of them is enough.
            !program.name.split('|').any(|name| {
                dirs.iter().any(|dir| std::fs::metadata(dir.join(name)).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0))
            })
        })
        .collect()
}

/// Unpacks `file` into `<apps>/<app>` and returns the entry the app starts from (see `archive_tree::install`).
pub fn install(app: &CraftApp, file: &Path, recipe: &ArchiveRecipe, paths: &Paths) -> Result<PathBuf, String> {
    let options = Options { entries: recipe.limits.entries, bytes: recipe.limits.bytes, flat: recipe.flat, busy: Some(folder_in_use) };
    archive_tree::install_with(app, file, &recipe.layout, paths, options)
}

/// The folder of an installed app of this module, from the entry it starts from; `None` for any other app, and for
/// a copy of the same app that isn't this module's (an AppImage, whose file is not the recipe's start file and sits
/// in a folder shared with other apps).
pub fn app_folder(app: &CraftApp, entry: &Path) -> Option<PathBuf> {
    let recipe = artcraft_launcher_core::archivi_linux::recipe_of(app.id, app.repo)?;
    let start = Path::new(recipe.layout.entry);
    if !entry.ends_with(start) {
        return None;
    }
    let folder = entry.ancestors().nth(start.components().count())?;
    (folder.file_name()? == app.id).then(|| folder.to_path_buf())
}

/// Whether a process of this machine runs from `folder`: its program is inside it, or its working
/// folder is (a `java` or `python` started by the app's script has neither the entry nor the folder
/// in its command line). Read from `/proc`; a process that can't be read counts as not running.
pub fn folder_in_use(folder: &Path) -> bool {
    let Ok(processes) = std::fs::read_dir("/proc") else {
        return false;
    };
    processes
        .flatten()
        .filter(|entry| entry.file_name().to_str().is_some_and(|name| name.bytes().all(|b| b.is_ascii_digit())))
        .any(|entry| ["exe", "cwd"].iter().any(|link| std::fs::read_link(entry.path().join(link)).is_ok_and(|target| target.starts_with(folder))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use artcraft_launcher_core::archivi_linux::{Limits, RECIPES};
    use artcraft_launcher_core::pending::{ArchiveLayout, Receipt};

    static NEEDS_TWO: ArchiveRecipe = ArchiveRecipe {
        id: "demo",
        repo: "someone/demo",
        layout: ArchiveLayout { entry: "run", keep: &[], user_folders: &[], libraries: &[], plain_path_only: false },
        icon: None,
        categories: "Utility;",
        wm_class: None,
        programs: &[
            SystemProgram { name: "shift-proof-java", debian_package: "default-jre" },
            SystemProgram { name: "shift-proof-tool|shift-proof-tool-b", debian_package: "some-tool" },
        ],
        limits: Limits { entries: 10, bytes: 10 },
        flat: false,
        receipts: &[Receipt { tag: "v1.0.0", name: "demo.tar.gz", size: 1, sha256: "" }],
    };

    fn program(dir: &Path, name: &str, mode: u32) {
        let path = dir.join(name);
        std::fs::write(&path, b"#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
    }

    #[test]
    fn a_program_the_app_needs_is_found_only_as_an_executable_file_in_a_searched_folder() {
        let one = tempfile::tempdir().unwrap();
        let two = tempfile::tempdir().unwrap();
        let dirs = vec![one.path().to_path_buf(), two.path().to_path_buf()];
        let names = |dirs: &[PathBuf]| missing_programs(&NEEDS_TWO, dirs).iter().map(|program| program.debian_package).collect::<Vec<_>>();
        assert_eq!(names(&dirs), ["default-jre", "some-tool"]);
        program(one.path(), "shift-proof-java", 0o755);
        assert_eq!(names(&dirs), ["some-tool"]);
        // Present but not executable: not a program the app can start.
        program(two.path(), "shift-proof-tool", 0o644);
        assert_eq!(names(&dirs), ["some-tool"]);
        program(two.path(), "shift-proof-tool", 0o755);
        assert!(names(&dirs).is_empty());
        // Either alternative is enough: only the second one of the name is there.
        let four = tempfile::tempdir().unwrap();
        program(four.path(), "shift-proof-tool-b", 0o755);
        let only_b = vec![four.path().to_path_buf(), one.path().to_path_buf()];
        assert!(names(&only_b).is_empty());
        // A folder with a program of the same name that is a folder is not it either.
        let three = tempfile::tempdir().unwrap();
        std::fs::create_dir(three.path().join("shift-proof-java")).unwrap();
        assert_eq!(names(&[three.path().to_path_buf()]), ["default-jre", "some-tool"]);
    }

    #[test]
    fn a_running_copy_is_found_by_the_folder_it_runs_from_and_only_for_these_apps() {
        let recipe = &RECIPES[0];
        let app = artcraft_launcher_core::CraftApp::by_id(recipe.id).unwrap();
        let entry = Path::new("/data/shiftanything/apps").join(recipe.id).join(recipe.layout.entry);
        assert_eq!(app_folder(app, &entry).as_deref(), Some(Path::new(&format!("/data/shiftanything/apps/{}", recipe.id))));
        let umi = artcraft_launcher_core::CraftApp::by_id("umi-ocr").unwrap();
        assert_eq!(app_folder(umi, Path::new("/data/shiftanything/apps/umi-ocr/umi-ocr.sh")), None);
        // A program started from the folder, with nothing of the folder in its command line, counts; one started from a
        // sibling folder with a similar name does not; once it ends the folder is free.
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("app");
        let sibling = root.path().join("app-two");
        std::fs::create_dir(&folder).unwrap();
        std::fs::create_dir(&sibling).unwrap();
        assert!(!folder_in_use(&folder));
        let mut other = std::process::Command::new("sleep").arg("30").current_dir(&sibling).spawn().unwrap();
        assert!(!folder_in_use(&folder), "a sibling folder with the same beginning is not the folder");
        let mut child = std::process::Command::new("sleep").arg("30").current_dir(&folder).spawn().unwrap();
        assert!(folder_in_use(&folder));
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(!folder_in_use(&folder));
        other.kill().unwrap();
        other.wait().unwrap();
    }
}
