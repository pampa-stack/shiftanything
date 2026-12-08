//! Windows setup programs (Inno Setup and NSIS) the launcher runs silently, for the user's own account, into a
//! folder of its own: `<apps>/<id>`. The recipe, the receipts and the silent switches are in
//! [`artcraft_launcher_core::windows_setups`]; this module runs the file and keeps what it did.
//!
//! The setup runs with `__COMPAT_LAYER=RunAsInvoker`: Windows then never shows an elevation prompt for it, so a
//! setup that insists on administrator rights stops with an error the launcher reports, and nothing is installed per
//! machine behind the user's back. Removal runs the uninstaller the setup wrote in the same folder, silently.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use artcraft_launcher_core::windows_setups::{self, Installer};
use artcraft_launcher_core::{CraftApp, PackageKind};

use crate::manifest::Record;
use crate::paths::Paths;

/// How long a setup or an uninstaller may run before the launcher stops waiting for it.
#[cfg(windows)]
const LONGEST_RUN: Duration = Duration::from_secs(30 * 60);
/// How long the files of an uninstalled copy may take to disappear after its uninstaller has returned (the Inno
/// uninstaller finishes in a copy of itself).
const SETTLE: Duration = Duration::from_secs(90);

/// What a run of a setup program does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Install,
    Uninstall,
}

/// Runs `program`, a setup of the given family, silently for `folder` in the given mode, and returns its exit code.
pub(crate) type Runner<'a> = &'a dyn Fn(&Path, Installer, &Path, Mode) -> Result<i32, String>;

/// The folder a setup program of `app` installs into.
pub(crate) fn folder_of(app: &CraftApp, paths: &Paths) -> PathBuf {
    paths.apps().join(app.id)
}

/// What is installed: the downloaded setup, the release version it stands for, and the record of the copy it replaces.
pub(crate) struct Package<'a> {
    pub file: &'a Path,
    pub version: &'a str,
    pub previous: Option<&'a Record>,
}

/// Installs or updates `app` from `file`, a setup program whose receipt the caller has already matched, and returns
/// what the launcher records. `accept` sees the record before it is final and may refuse it (the version check);
/// a refused fresh install is uninstalled again.
pub(crate) fn install(
    app: &CraftApp,
    package: Package<'_>,
    paths: &Paths,
    run: Runner<'_>,
    accept: &mut dyn FnMut(&Record) -> Result<(), String>,
) -> Result<Record, String> {
    let setup = windows_setups::recipe_of(app.id).ok_or_else(|| format!("{} has no reviewed setup program.", app.name))?;
    install_with(app, setup, package, paths, run, accept)
}

/// [`install`] with the recipe given, so the steps can be tried on a recipe of a test's own.
fn install_with(
    app: &CraftApp,
    setup: &windows_setups::Setup,
    package: Package<'_>,
    paths: &Paths,
    run: Runner<'_>,
    accept: &mut dyn FnMut(&Record) -> Result<(), String>,
) -> Result<Record, String> {
    let Package { file, version, previous } = package;
    if let Some(refusal) = setup.refusal(app.name) {
        return Err(refusal);
    }
    let found = std::fs::File::open(file).and_then(Installer::sniff).map_err(|e| format!("couldn't read the downloaded installer ({e})"))?;
    setup.accepts(found)?;
    let folder = folder_of(app, paths);
    if previous.is_some_and(|record| record.kind != PackageKind::SetupExe || record.path != folder.join(setup.exe)) {
        return Err(format!("{} was not installed by this kind of setup, so the launcher does not run one over it.", app.name));
    }
    // An empty folder is free to take (a removal leaves one behind when its record is lost); anything in it is not ours.
    let existed = std::fs::symlink_metadata(&folder).is_ok() && !std::fs::read_dir(&folder).is_ok_and(|mut files| files.next().is_none());
    if existed && previous.is_none() {
        return Err(format!("{} is already there and the launcher did not put it there. Remove it first.", folder.display()));
    }
    std::fs::create_dir_all(paths.apps()).map_err(|e| e.to_string())?;
    let code = run(file, setup.installer, &folder, Mode::Install)?;
    let exe = folder.join(setup.exe);
    let installed = code == 0 && exe.is_file();
    if !installed {
        // Whatever a half-finished setup wrote, its own uninstaller takes back, when it got far enough to write one.
        if previous.is_none() {
            let _ = take_out(&folder, setup, run);
        }
        return Err(match code {
            0 => format!("The installer finished but {} is not in {}. Nothing was kept.", setup.exe, folder.display()),
            code => format!("The {} installer stopped with code {code}. {}", setup.installer.label(), unfinished(previous)),
        });
    }
    let dirs = match previous {
        Some(record) => record.dirs.clone(),
        None => vec![folder.clone()],
    };
    let record = Record {
        version: version.to_string(),
        kind: PackageKind::SetupExe,
        path: exe,
        installed_at: crate::now(),
        files: Vec::new(),
        needs_root: false,
        dirs,
    };
    if let Err(refused) = accept(&record) {
        if previous.is_none() {
            let _ = take_out(&folder, setup, run);
            return Err(format!("{refused} The installation was rolled back."));
        }
        return Err(format!("{refused} The copy that was there was updated; remove it and install again if it does not start."));
    }
    Ok(record)
}

fn unfinished(previous: Option<&Record>) -> String {
    if previous.is_some() { "The copy that was there may be unusable: remove it and install again.".into() } else { "Nothing was kept.".into() }
}

/// Removes the copy `record` describes by running its uninstaller, then checks the program is gone.
pub(crate) fn remove(app: &CraftApp, record: &Record, paths: &Paths, run: Runner<'_>) -> Result<(), String> {
    let setup = windows_setups::recipe_of(app.id).ok_or_else(|| format!("{} has no reviewed setup program.", app.name))?;
    remove_with(app, setup, record, paths, run)
}

fn remove_with(app: &CraftApp, setup: &windows_setups::Setup, record: &Record, paths: &Paths, run: Runner<'_>) -> Result<(), String> {
    let folder = folder_of(app, paths);
    if record.kind != PackageKind::SetupExe || record.path != folder.join(setup.exe) {
        return Err("The launcher has no record of a setup it ran for this app, so it does not remove anything.".into());
    }
    take_out(&folder, setup, run)?;
    if record.dirs.contains(&folder) {
        // Only when the launcher made the folder, and only when nothing the user added is left in it.
        let _ = std::fs::remove_dir(&folder);
    }
    Ok(())
}

/// Runs the uninstaller in `folder` and waits until the program is gone.
fn take_out(folder: &Path, setup: &windows_setups::Setup, run: Runner<'_>) -> Result<(), String> {
    let uninstaller = folder.join(setup.uninstaller);
    let exe = folder.join(setup.exe);
    if !uninstaller.is_file() {
        return Err(format!(
            "The uninstaller {} is missing from {}. Remove the app from Windows Settings, Apps.",
            setup.uninstaller,
            folder.display()
        ));
    }
    let code = run(&uninstaller, setup.installer, folder, Mode::Uninstall)?;
    if code != 0 {
        return Err(format!("The uninstaller stopped with code {code}. The app was not removed."));
    }
    let started = Instant::now();
    // An Inno uninstaller finishes in a copy of itself and deletes its own file last; the folder is empty only after that.
    let gone = |setup: &windows_setups::Setup| !exe.exists() && (setup.installer != Installer::Inno || !uninstaller.exists());
    while !gone(setup) && started.elapsed() < SETTLE {
        std::thread::sleep(Duration::from_millis(500));
    }
    if exe.exists() {
        return Err(format!("The uninstaller finished but {} is still in {}.", setup.exe, folder.display()));
    }
    // An NSIS uninstaller started in place (`_?=`) cannot delete itself: that last file is the launcher's to take.
    if setup.installer == Installer::Nsis && uninstaller.is_file() {
        let _ = std::fs::remove_file(&uninstaller);
    }
    Ok(())
}

/// The runner of this system: starts the program with the arguments as given, never asking for elevation, and waits.
#[cfg(windows)]
pub(crate) fn run_program(program: &Path, family: Installer, folder: &Path, mode: Mode) -> Result<i32, String> {
    use std::os::windows::process::CommandExt;
    let folder = folder.to_str().ok_or("The installation folder has characters a setup program cannot take.")?;
    let args = match mode {
        Mode::Install => family.install_args(folder),
        Mode::Uninstall => family.uninstall_args(folder),
    }
    .map_err(str::to_string)?;
    let mut command = crate::process::command(program);
    // The setup stays as privileged as the launcher: a setup that needs more fails instead of asking Windows.
    command.env("__COMPAT_LAYER", "RunAsInvoker");
    for argument in &args {
        command.raw_arg(argument);
    }
    let mut child = command.spawn().map_err(|e| format!("couldn't start the installer ({e})"))?;
    let started = Instant::now();
    loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(status) => return Ok(status.code().unwrap_or(-1)),
            None if started.elapsed() > LONGEST_RUN => {
                let _ = child.kill();
                return Err("The installer did not finish in half an hour, so the launcher stopped it.".into());
            }
            None => std::thread::sleep(Duration::from_millis(250)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use artcraft_launcher_core::windows_setups::{Scope, Setup};
    use std::cell::RefCell;

    const APP: CraftApp = artcraft_launcher_core::curated::KOPIA;

    fn setup(installer: Installer, scope: Scope) -> Setup {
        Setup {
            id: APP.id,
            repo: APP.repo,
            installer,
            scope,
            exe: "app.exe",
            uninstaller: "unins000.exe",
            zero_revision: false,
            version_from: windows_setups::VersionFrom::Exe,
        }
    }

    fn inno_file(dir: &Path) -> PathBuf {
        let file = dir.join("setup.exe");
        std::fs::write(&file, [&b"MZ"[..], &[0; 600], b"Inno Setup Setup Data (6.4.3) (u)"].concat()).unwrap();
        file
    }

    /// A fake system: an install writes the program and its uninstaller, an uninstall removes the program. Remembers each call.
    struct Fake {
        calls: RefCell<Vec<(Installer, Mode, PathBuf)>>,
        code: i32,
        writes: bool,
    }

    impl Fake {
        fn new(code: i32, writes: bool) -> Self {
            Self { calls: RefCell::new(Vec::new()), code, writes }
        }

        fn run(&self, _: &Path, family: Installer, folder: &Path, mode: Mode) -> Result<i32, String> {
            self.calls.borrow_mut().push((family, mode, folder.to_path_buf()));
            if self.code == 0 && self.writes {
                match mode {
                    Mode::Install => {
                        std::fs::create_dir_all(folder).unwrap();
                        std::fs::write(folder.join("app.exe"), b"app").unwrap();
                        std::fs::write(folder.join("unins000.exe"), b"unins").unwrap();
                    }
                    Mode::Uninstall => {
                        std::fs::remove_file(folder.join("app.exe")).unwrap();
                        // An Inno uninstaller removes itself last; an NSIS one run in place leaves its file.
                        if family == Installer::Inno {
                            std::fs::remove_file(folder.join("unins000.exe")).unwrap();
                        }
                    }
                }
            }
            Ok(self.code)
        }
    }

    fn paths(dir: &Path) -> Paths {
        Paths::under(&dir.canonicalize().unwrap())
    }

    #[test]
    fn an_app_with_no_reviewed_setup_is_never_run() {
        let dir = tempfile::tempdir().unwrap();
        let fake = Fake::new(0, true);
        let file = inno_file(dir.path());
        let error = install(
            &APP,
            Package { file: &file, version: "1.0.0", previous: None },
            &paths(dir.path()),
            &|a, b, c, d| fake.run(a, b, c, d),
            &mut |_| Ok(()),
        )
        .unwrap_err();
        assert!(error.contains("no reviewed setup"), "{error}");
        let record = Record {
            version: "1".into(),
            kind: PackageKind::SetupExe,
            path: dir.path().join("app.exe"),
            installed_at: 0,
            files: vec![],
            needs_root: false,
            dirs: vec![],
        };
        assert!(remove(&APP, &record, &paths(dir.path()), &|a, b, c, d| fake.run(a, b, c, d)).unwrap_err().contains("no reviewed setup"));
        assert!(fake.calls.borrow().is_empty());
    }

    #[test]
    fn a_setup_that_needs_administrator_rights_is_not_run_and_says_why() {
        let dir = tempfile::tempdir().unwrap();
        let fake = Fake::new(0, true);
        let file = inno_file(dir.path());
        let admin = setup(Installer::Inno, Scope::Administrator);
        let error = install_with(
            &APP,
            &admin,
            Package { file: &file, version: "1.0.0", previous: None },
            &paths(dir.path()),
            &|a, b, c, d| fake.run(a, b, c, d),
            &mut |_| Ok(()),
        )
        .unwrap_err();
        assert!(error.contains("administrator"), "{error}");
        assert!(fake.calls.borrow().is_empty());
    }

    #[test]
    fn a_file_of_another_family_or_of_none_is_not_run() {
        let dir = tempfile::tempdir().unwrap();
        let fake = Fake::new(0, true);
        let nsis_recipe = setup(Installer::Nsis, Scope::PerUser);
        let file = inno_file(dir.path());
        let error = install_with(
            &APP,
            &nsis_recipe,
            Package { file: &file, version: "1.0.0", previous: None },
            &paths(dir.path()),
            &|a, b, c, d| fake.run(a, b, c, d),
            &mut |_| Ok(()),
        )
        .unwrap_err();
        assert!(error.contains("not the NSIS one"), "{error}");
        std::fs::write(&file, b"MZ just a program").unwrap();
        let error = install_with(
            &APP,
            &nsis_recipe,
            Package { file: &file, version: "1.0.0", previous: None },
            &paths(dir.path()),
            &|a, b, c, d| fake.run(a, b, c, d),
            &mut |_| Ok(()),
        )
        .unwrap_err();
        assert!(error.contains("not run"), "{error}");
        assert!(fake.calls.borrow().is_empty());
    }

    #[test]
    fn an_install_records_the_program_and_a_removal_takes_it_out_again() {
        let dir = tempfile::tempdir().unwrap();
        let paths = paths(dir.path());
        let fake = Fake::new(0, true);
        let recipe = setup(Installer::Inno, Scope::PerUser);
        let file = inno_file(dir.path());
        let run = |a: &Path, b, c: &Path, d| fake.run(a, b, c, d);
        let record = install_with(&APP, &recipe, Package { file: &file, version: "1.2.3", previous: None }, &paths, &run, &mut |_| Ok(())).unwrap();
        let folder = paths.apps().join(APP.id);
        assert_eq!(
            (record.kind, record.path.as_path(), record.dirs.as_slice()),
            (PackageKind::SetupExe, folder.join("app.exe").as_path(), &[folder.clone()][..])
        );
        remove_with(&APP, &recipe, &record, &paths, &run).unwrap();
        assert!(!folder.join("app.exe").exists());
        assert_eq!(fake.calls.borrow().iter().map(|call| call.1).collect::<Vec<_>>(), [Mode::Install, Mode::Uninstall]);
    }

    #[test]
    fn a_setup_that_fails_or_leaves_no_program_keeps_nothing_and_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let paths = paths(dir.path());
        let recipe = setup(Installer::Inno, Scope::PerUser);
        let file = inno_file(dir.path());
        let failing = Fake::new(5, true);
        let error = install_with(
            &APP,
            &recipe,
            Package { file: &file, version: "1.0.0", previous: None },
            &paths,
            &|a, b, c, d| failing.run(a, b, c, d),
            &mut |_| Ok(()),
        )
        .unwrap_err();
        assert!(error.contains("code 5") && error.contains("Nothing was kept"), "{error}");
        let empty = Fake::new(0, false);
        let error = install_with(
            &APP,
            &recipe,
            Package { file: &file, version: "1.0.0", previous: None },
            &paths,
            &|a, b, c, d| empty.run(a, b, c, d),
            &mut |_| Ok(()),
        )
        .unwrap_err();
        assert!(error.contains("is not in"), "{error}");
    }

    #[test]
    fn a_copy_the_check_refuses_is_uninstalled_again() {
        let dir = tempfile::tempdir().unwrap();
        let paths = paths(dir.path());
        let fake = Fake::new(0, true);
        let recipe = setup(Installer::Inno, Scope::PerUser);
        let file = inno_file(dir.path());
        let error = install_with(
            &APP,
            &recipe,
            Package { file: &file, version: "1.0.0", previous: None },
            &paths,
            &|a, b, c, d| fake.run(a, b, c, d),
            &mut |_| Err("Wrong version.".into()),
        )
        .unwrap_err();
        assert!(error.contains("Wrong version") && error.contains("rolled back"), "{error}");
        assert!(!paths.apps().join(APP.id).join("app.exe").exists());
        assert_eq!(fake.calls.borrow().iter().map(|call| call.1).collect::<Vec<_>>(), [Mode::Install, Mode::Uninstall]);
    }

    #[test]
    fn something_the_launcher_did_not_put_there_is_never_written_over_or_removed() {
        let dir = tempfile::tempdir().unwrap();
        let paths = paths(dir.path());
        let fake = Fake::new(0, true);
        let recipe = setup(Installer::Inno, Scope::PerUser);
        let file = inno_file(dir.path());
        let folder = paths.apps().join(APP.id);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("mine.txt"), b"mine").unwrap();
        let run = |a: &Path, b, c: &Path, d| fake.run(a, b, c, d);
        let error =
            install_with(&APP, &recipe, Package { file: &file, version: "1.0.0", previous: None }, &paths, &run, &mut |_| Ok(())).unwrap_err();
        assert!(error.contains("did not put it there"), "{error}");
        // An empty folder is not in the way.
        let empty = tempfile::tempdir().unwrap();
        let paths_empty = Paths::under(&empty.path().canonicalize().unwrap());
        std::fs::create_dir_all(paths_empty.apps().join(APP.id)).unwrap();
        let other = Fake::new(0, true);
        install_with(
            &APP,
            &recipe,
            Package { file: &file, version: "1.0.0", previous: None },
            &paths_empty,
            &|a, b, c, d| other.run(a, b, c, d),
            &mut |_| Ok(()),
        )
        .unwrap();
        // A record for another place, or of another kind, is no licence to run an uninstaller.
        let foreign = Record {
            version: "1".into(),
            kind: PackageKind::SetupExe,
            path: dir.path().join("elsewhere/app.exe"),
            installed_at: 0,
            files: vec![],
            needs_root: false,
            dirs: vec![],
        };
        assert!(remove_with(&APP, &recipe, &foreign, &paths, &run).is_err());
        let portable = Record { kind: PackageKind::PortableZip, path: folder.join("app.exe"), ..foreign };
        assert!(remove_with(&APP, &recipe, &portable, &paths, &run).is_err());
        assert!(fake.calls.borrow().is_empty());
        assert!(folder.join("mine.txt").exists());
    }
}
