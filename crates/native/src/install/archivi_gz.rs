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
    let names: Vec<&str> = missing.iter().map(|program| program.name).collect();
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
            !dirs
                .iter()
                .any(|dir| std::fs::metadata(dir.join(program.name)).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0))
        })
        .collect()
}

/// Unpacks `file` into `<apps>/<app>` and returns the entry the app starts from (see `archive_tree::install`).
pub fn install(app: &CraftApp, file: &Path, recipe: &ArchiveRecipe, paths: &Paths) -> Result<PathBuf, String> {
    let options = Options { entries: recipe.limits.entries, bytes: recipe.limits.bytes, flat: recipe.flat };
    archive_tree::install_with(app, file, &recipe.layout, paths, options)
}

/// What `process::is_running` looks for: for these apps the folder, because the process that
/// holds the app is often not the entry (a `java` or `python` started by it, an Electron binary).
/// The trailing slash keeps `…/apps/filee` from matching `…/apps/filee-two`. Any other app: its entry.
pub fn running_target(app: &CraftApp, entry: &Path) -> PathBuf {
    match (artcraft_launcher_core::archivi_linux::recipe_of(app.id, app.repo), entry.parent()) {
        (Some(_), Some(folder)) => PathBuf::from(format!("{}/", folder.display())),
        _ => entry.to_path_buf(),
    }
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
            SystemProgram { name: "shift-proof-tool", debian_package: "some-tool" },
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
        // A folder with a program of the same name that is a folder is not it either.
        let three = tempfile::tempdir().unwrap();
        std::fs::create_dir(three.path().join("shift-proof-java")).unwrap();
        assert_eq!(names(&[three.path().to_path_buf()]), ["default-jre", "some-tool"]);
    }

    #[test]
    fn a_running_copy_is_looked_for_by_folder_for_these_apps_and_by_entry_for_the_others() {
        let recipe = &RECIPES[0];
        let app = artcraft_launcher_core::CraftApp::by_id(recipe.id).unwrap();
        let entry = Path::new("/data/shiftanything/apps").join(recipe.id).join(recipe.layout.entry);
        let folder = running_target(app, &entry);
        assert_eq!(folder, Path::new(&format!("/data/shiftanything/apps/{}/", recipe.id)));
        // Not the folder of an app that merely starts with the same letters.
        assert!(!format!("/data/shiftanything/apps/{}-two/{}", recipe.id, recipe.layout.entry).starts_with(folder.to_str().unwrap()));
        let umi = artcraft_launcher_core::CraftApp::by_id("umi-ocr").unwrap();
        let umi_entry = Path::new("/data/shiftanything/apps/umi-ocr/umi-ocr.sh");
        assert_eq!(running_target(umi, umi_entry), umi_entry);
    }
}
