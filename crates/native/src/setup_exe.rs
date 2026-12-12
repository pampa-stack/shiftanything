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
pub(crate) const LONGEST_RUN: Duration = Duration::from_secs(30 * 60);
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

/// Why [`install`] shows a record to its `accept` callback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// The copy is in place: check it is the version asked for, then keep it.
    Verify,
    /// The setup wrote files the launcher could not take back: the record is kept so the copy can still be seen and removed.
    Leftover,
}

/// What is installed: the downloaded setup, the release version it stands for, and the record of the copy it replaces.
/// `elevated` says whether the launcher itself runs with administrator rights.
pub(crate) struct Package<'a> {
    pub file: &'a Path,
    pub version: &'a str,
    pub previous: Option<&'a Record>,
    pub elevated: bool,
}

/// The sentence for a launcher that runs elevated: a setup it starts would be elevated too (`RunAsInvoker` keeps the
/// launcher's own rights), and the launcher installs only for the user's own account.
fn elevated_refusal(app: &CraftApp) -> String {
    format!(
        "The launcher is running with administrator rights, so a setup program would too and install for the whole computer. Run the launcher as a normal user to install or remove {}.",
        app.name
    )
}

/// Whether this process has an elevated token. When Windows cannot say, the answer is yes: the safe one.
#[cfg(windows)]
pub(crate) fn launcher_is_elevated() -> bool {
    match winsafe::HACCESSTOKEN::GetCurrentProcessToken().GetTokenInformation(winsafe::co::TOKEN_INFORMATION_CLASS::Elevation) {
        Ok(winsafe::TokenInfo::Elevation(elevation)) => elevation.TokenIsElevated(),
        _ => true,
    }
}

/// Installs or updates `app` from `file`, a setup program whose receipt the caller has already matched, and returns
/// what the launcher records. `accept` sees the record before it is final and may refuse it (the version check);
/// a refused fresh install is uninstalled again.
pub(crate) fn install(
    app: &CraftApp,
    package: Package<'_>,
    paths: &Paths,
    run: Runner<'_>,
    accept: &mut dyn FnMut(&Record, Stage) -> Result<(), String>,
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
    accept: &mut dyn FnMut(&Record, Stage) -> Result<(), String>,
) -> Result<Record, String> {
    let Package { file, version, previous, elevated } = package;
    if let Some(refusal) = setup.refusal(app.name) {
        return Err(refusal);
    }
    if elevated {
        return Err(elevated_refusal(app));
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
    // A setup that fails to start, is stopped for taking too long, or exits with a code may still have written files.
    let outcome = run(file, setup.installer, &folder, Mode::Install);
    let exe = folder.join(setup.exe);
    let dirs = match previous {
        Some(record) => record.dirs.clone(),
        None => vec![folder.clone()],
    };
    let record = Record {
        version: version.to_string(),
        kind: PackageKind::SetupExe,
        path: exe.clone(),
        installed_at: crate::now(),
        files: Vec::new(),
        needs_root: false,
        dirs,
    };
    // What the user is told when the copy cannot be put back as it was: the files stay, and so does a record of them
    // (and if even the record cannot be saved, the message says that too).
    let stuck = |why: String, reason: String, accept: &mut dyn FnMut(&Record, Stage) -> Result<(), String>| {
        let saved = accept(&record, Stage::Leftover);
        let told = format!(
            "{reason} The launcher could not take back what the installer wrote ({why}). Remove {} and the program's entry in Windows Settings, Apps.",
            folder.display()
        );
        match saved {
            Ok(()) => told,
            Err(e) => format!("{told} The launcher could not save a record of what is left ({e})."),
        }
    };
    let failed = match outcome {
        Err(error) => Some(error),
        Ok(0) if exe.is_file() => None,
        Ok(0) => Some(format!("The installer finished but {} is not in {}.", setup.exe, folder.display())),
        Ok(code) => Some(format!(
            "The {} installer stopped with code {code}. It runs without administrator rights; if it needs them, it cannot be installed here.",
            setup.installer.label()
        )),
    };
    if let Some(reason) = failed {
        // Whatever a half-finished setup wrote, its own uninstaller takes back, when it got far enough to write one.
        if previous.is_none() {
            let wrote = std::fs::read_dir(&folder).is_ok_and(|mut files| files.next().is_some());
            if wrote && let Err(why) = take_out(&folder, setup, run) {
                return Err(stuck(why, reason, accept));
            }
            // Only an empty folder goes: whatever else is in it was not the setup's to give up.
            let _ = std::fs::remove_dir(&folder);
        }
        return Err(format!("{reason} {}", unfinished(previous)));
    }
    if let Err(refused) = accept(&record, Stage::Verify) {
        if previous.is_none() {
            return Err(match take_out(&folder, setup, run) {
                Ok(()) => format!("{refused} The installation was rolled back."),
                Err(why) => stuck(why, refused, accept),
            });
        }
        return Err(format!("{refused} The copy that was there was updated; remove it and install again if it does not start."));
    }
    Ok(record)
}

fn unfinished(previous: Option<&Record>) -> String {
    if previous.is_some() { "The copy that was there may be unusable: remove it and install again.".into() } else { "Nothing was kept.".into() }
}

/// Removes the copy `record` describes by running its uninstaller, then checks the program is gone.
pub(crate) fn remove(app: &CraftApp, record: &Record, paths: &Paths, elevated: bool, run: Runner<'_>) -> Result<(), String> {
    let setup = windows_setups::recipe_of(app.id).ok_or_else(|| format!("{} has no reviewed setup program.", app.name))?;
    if elevated {
        return Err(elevated_refusal(app));
    }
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
    let folder_error = || format!("The installation folder cannot be used by a setup program: {}", folder.display());
    let text = folder.to_str().ok_or_else(folder_error)?;
    let args = match mode {
        Mode::Install => family.install_args(text),
        Mode::Uninstall => family.uninstall_args(text),
    }
    .map_err(|_| folder_error())?;
    run_command(program, &args)
}

/// Runs `program` with the arguments as they are (each written to the command line without further quoting), as
/// privileged as the launcher and no more, and waits for it.
#[cfg(windows)]
pub(crate) fn run_command(program: &Path, args: &[String]) -> Result<i32, String> {
    let mut command = crate::process::command(program);
    prepare_command(&mut command, args);
    let mut child = command.spawn().map_err(start_error)?;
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

/// Sets `args` on `command`, each written as given, and keeps the program as privileged as the launcher: one that needs more fails
/// instead of asking Windows.
#[cfg(windows)]
pub(crate) fn prepare_command(command: &mut std::process::Command, args: &[String]) {
    use std::os::windows::process::CommandExt;
    command.env("__COMPAT_LAYER", "RunAsInvoker");
    for argument in args {
        command.raw_arg(argument);
    }
}

/// Single-quotes `text` for PowerShell: inside single quotes only `'` is special, doubled.
#[cfg(any(target_os = "windows", test))]
fn powershell_quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

/// Quotes one argument for a Windows command line (`CommandLineToArgvW` rules): a quote
/// opens quoting unless escaped, and only an odd run of backslashes escapes it, so every
/// backslash before a quote or the end is doubled.
#[cfg(any(target_os = "windows", test))]
fn windows_quoted(argument: &str) -> String {
    if !argument.is_empty() && !argument.chars().any(|cell| cell.is_whitespace() || cell == '"') {
        return argument.to_string();
    }
    let mut quoted = String::from("\"");
    let mut slashes = 0;
    for cell in argument.chars() {
        if cell == '\\' {
            slashes += 1;
            continue;
        }
        if cell == '"' {
            quoted.push_str(&"\\".repeat(slashes * 2 + 1));
        } else {
            quoted.push_str(&"\\".repeat(slashes));
        }
        quoted.push(cell);
        slashes = 0;
    }
    quoted.push_str(&"\\".repeat(slashes * 2));
    quoted.push('"');
    quoted
}

/// The command that starts `program` asking Windows for administrator rights. `CreateProcess`
/// never opens the permission prompt: a setup with a `requireAdministrator` manifest fails with
/// 740 instead of asking, even without `RunAsInvoker`. Only `ShellExecute` with `runas` asks,
/// and the launcher cannot call it directly (no `unsafe`, no new dependencies), so PowerShell
/// starts the setup with `-Verb RunAs -Wait -PassThru`: declining the prompt cancels the start,
/// which surfaces as 1223, like a declined start anywhere else. The arguments go over as one
/// pre-quoted command line: `Start-Process` joins an `-ArgumentList` array with spaces, so a
/// quoted array element only survives PowerShell, and a spaced path would be re-split on the
/// installer's command line. A pure command builder, so the exact command is checked on every
/// system; only the run itself needs Windows.
#[cfg(any(target_os = "windows", test))]
pub(crate) fn elevated_command(program: &Path, args: &[String]) -> std::process::Command {
    let exe = powershell_quoted(&program.to_string_lossy());
    let line = args.iter().map(|arg| windows_quoted(arg)).collect::<Vec<_>>().join(" ");
    let given = powershell_quoted(&line);
    let script = format!(
        "try {{ exit (Start-Process -FilePath {exe} -ArgumentList {given} -Verb RunAs -Wait -PassThru -ErrorAction Stop).ExitCode }} catch {{ $code = $_.Exception.NativeErrorCode; if ($null -eq $code) {{ $code = 1 }}; exit $code }}"
    );
    let mut command = std::process::Command::new("powershell");
    command.args(["-NoProfile", "-NonInteractive", "-Command", &script]);
    command
}

/// The sentence for a program that could not be started. 740 is ERROR_ELEVATION_REQUIRED: the program insists on administrator
/// rights, which the launcher does not give it. 1223 is ERROR_CANCELLED: the system's own permission prompt was declined.
#[cfg(windows)]
pub(crate) fn start_error(error: std::io::Error) -> String {
    use artcraft_launcher_core::protocol::PERMISSION_DECLINED;
    match error.raw_os_error() {
        Some(740) => "The installer needs administrator rights to run, which the launcher does not give it. It was not run.".to_string(),
        Some(1223) => PERMISSION_DECLINED.into(),
        _ => format!("couldn't start the installer ({error})"),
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

    /// Codex #537: a machine-scope setup starts through PowerShell's `Start-Process
    /// -Verb RunAs`, the only start that opens Windows' permission prompt (`CreateProcess`
    /// never does). The script brings the setup's own exit code back and maps a declined
    /// prompt to 1223, like a declined start anywhere else.
    #[test]
    fn an_elevated_start_asks_windows_through_powershell_runas() {
        let command = elevated_command(Path::new(r"C:\Users\O'Brien\setup goo.exe"), &["/SILENT".into(), "a'b".into()]);
        assert_eq!(command.get_program(), std::ffi::OsStr::new("powershell"));
        let argv: Vec<_> = command.get_args().map(|arg| arg.to_string_lossy()).collect();
        assert_eq!(&argv[..3], ["-NoProfile", "-NonInteractive", "-Command"]);
        let script = &argv[3];
        assert!(script.contains("'C:\\Users\\O''Brien\\setup goo.exe'"), "{script}");
        assert!(script.contains("-ArgumentList '/SILENT a''b'"), "{script}");
        // The cancellation surfaces as the process exit code through the native error
        // (1223 when the prompt is declined); the callers map it to PERMISSION_DECLINED.
        for marker in ["Start-Process", "-Verb RunAs", "-Wait", "-PassThru", ".ExitCode", "NativeErrorCode", "exit $code"] {
            assert!(script.contains(marker), "{marker} missing in {script}");
        }
    }

    /// Paths and arguments with quotes stay one argument each: PowerShell single quotes
    /// escape only by doubling.
    #[test]
    fn powershell_quoting_doubles_single_quotes() {
        assert_eq!(powershell_quoted("plain"), "'plain'");
        assert_eq!(powershell_quoted("o'brien's"), "'o''brien''s'");
        let command = elevated_command(Path::new("setup.exe"), &[]);
        let argv: Vec<_> = command.get_args().map(|arg| arg.to_string_lossy()).collect();
        assert!(argv[3].contains("-ArgumentList ''"), "{}", argv[3]);
    }

    /// Codex #537: `Start-Process` joins an `-ArgumentList` array with spaces, so the
    /// arguments go over as one Windows-quoted command line: a spaced install folder stays
    /// one argument on the installer's command line instead of being re-split there.
    #[test]
    fn an_elevated_start_keeps_a_spaced_folder_one_argument() {
        assert_eq!(windows_quoted("plain"), "plain");
        assert_eq!(windows_quoted(""), "\"\"");
        assert_eq!(windows_quoted(r"C:\Program Files\Demo"), r#""C:\Program Files\Demo""#);
        assert_eq!(windows_quoted(r#"say "hi""#), r#""say \"hi\"""#);
        assert_eq!(windows_quoted(r"C:\trail\\"), r"C:\trail\\");
        assert_eq!(windows_quoted(r"C:\trail \"), r#""C:\trail \\""#);
        let command = elevated_command(Path::new("setup.exe"), &[r"C:\Program Files\Demo".into(), "/SILENT".into()]);
        let argv: Vec<_> = command.get_args().map(|arg| arg.to_string_lossy()).collect();
        assert!(argv[3].contains(r#"-ArgumentList '"C:\Program Files\Demo" /SILENT'"#), "{}", argv[3]);
    }

    #[test]
    fn an_app_with_no_reviewed_setup_is_never_run() {
        let dir = tempfile::tempdir().unwrap();
        let fake = Fake::new(0, true);
        let file = inno_file(dir.path());
        let error = install(
            &APP,
            Package { file: &file, version: "1.0.0", previous: None, elevated: false },
            &paths(dir.path()),
            &|a, b, c, d| fake.run(a, b, c, d),
            &mut |_, _| Ok(()),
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
        assert!(remove(&APP, &record, &paths(dir.path()), false, &|a, b, c, d| fake.run(a, b, c, d)).unwrap_err().contains("no reviewed setup"));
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
            Package { file: &file, version: "1.0.0", previous: None, elevated: false },
            &paths(dir.path()),
            &|a, b, c, d| fake.run(a, b, c, d),
            &mut |_, _| Ok(()),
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
            Package { file: &file, version: "1.0.0", previous: None, elevated: false },
            &paths(dir.path()),
            &|a, b, c, d| fake.run(a, b, c, d),
            &mut |_, _| Ok(()),
        )
        .unwrap_err();
        assert!(error.contains("not the NSIS kind"), "{error}");
        std::fs::write(&file, b"MZ just a program").unwrap();
        let error = install_with(
            &APP,
            &nsis_recipe,
            Package { file: &file, version: "1.0.0", previous: None, elevated: false },
            &paths(dir.path()),
            &|a, b, c, d| fake.run(a, b, c, d),
            &mut |_, _| Ok(()),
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
        let record =
            install_with(&APP, &recipe, Package { file: &file, version: "1.2.3", previous: None, elevated: false }, &paths, &run, &mut |_, _| Ok(()))
                .unwrap();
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
            Package { file: &file, version: "1.0.0", previous: None, elevated: false },
            &paths,
            &|a, b, c, d| failing.run(a, b, c, d),
            &mut |_, _| Ok(()),
        )
        .unwrap_err();
        assert!(error.contains("code 5") && error.contains("Nothing was kept"), "{error}");
        let empty = Fake::new(0, false);
        let error = install_with(
            &APP,
            &recipe,
            Package { file: &file, version: "1.0.0", previous: None, elevated: false },
            &paths,
            &|a, b, c, d| empty.run(a, b, c, d),
            &mut |_, _| Ok(()),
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
            Package { file: &file, version: "1.0.0", previous: None, elevated: false },
            &paths,
            &|a, b, c, d| fake.run(a, b, c, d),
            &mut |_, _| Err("Wrong version.".into()),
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
            install_with(&APP, &recipe, Package { file: &file, version: "1.0.0", previous: None, elevated: false }, &paths, &run, &mut |_, _| Ok(()))
                .unwrap_err();
        assert!(error.contains("did not put it there"), "{error}");
        // An empty folder is not in the way.
        let empty = tempfile::tempdir().unwrap();
        let paths_empty = Paths::under(&empty.path().canonicalize().unwrap());
        std::fs::create_dir_all(paths_empty.apps().join(APP.id)).unwrap();
        let other = Fake::new(0, true);
        install_with(
            &APP,
            &recipe,
            Package { file: &file, version: "1.0.0", previous: None, elevated: false },
            &paths_empty,
            &|a, b, c, d| other.run(a, b, c, d),
            &mut |_, _| Ok(()),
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

    /// A launcher that runs elevated gives a setup its own elevation (`RunAsInvoker` keeps the caller's rights): nothing runs, and the user is told why.
    #[test]
    fn an_elevated_launcher_runs_no_setup_and_removes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let paths = paths(dir.path());
        let fake = Fake::new(0, true);
        let recipe = setup(Installer::Inno, Scope::PerUser);
        let file = inno_file(dir.path());
        let run = |a: &Path, b, c: &Path, d| fake.run(a, b, c, d);
        let error =
            install_with(&APP, &recipe, Package { file: &file, version: "1.0.0", previous: None, elevated: true }, &paths, &run, &mut |_, _| Ok(()))
                .unwrap_err();
        assert!(error.contains("administrator rights") && error.contains("normal user"), "{error}");
        let folder = paths.apps().join(APP.id);
        let record = Record {
            version: "1".into(),
            kind: PackageKind::SetupExe,
            path: folder.join("app.exe"),
            installed_at: 0,
            files: vec![],
            needs_root: false,
            dirs: vec![folder],
        };
        assert!(remove_elevated(&record, &paths).contains("normal user"));
        assert!(fake.calls.borrow().is_empty());
    }

    /// `remove` resolves the recipe from the table, which is still short here: the elevated refusal is the same sentence.
    fn remove_elevated(record: &Record, paths: &Paths) -> String {
        let app = artcraft_launcher_core::curated::VIBE;
        remove(&app, record, paths, true, &|_, _, _, _| Ok(0)).unwrap_err()
    }

    /// A setup that failed and whose uninstaller fails too leaves files: the user is told which, and a record keeps them visible.
    #[test]
    fn a_failed_setup_that_cannot_be_taken_back_says_so_and_leaves_a_record() {
        let dir = tempfile::tempdir().unwrap();
        let paths = paths(dir.path());
        let recipe = setup(Installer::Inno, Scope::PerUser);
        let file = inno_file(dir.path());
        let folder = paths.apps().join(APP.id);
        // The setup writes the program and its uninstaller, then stops with a code; the uninstaller stops too.
        let run = |_: &Path, _: Installer, f: &Path, mode: Mode| {
            if mode == Mode::Install {
                std::fs::create_dir_all(f).unwrap();
                std::fs::write(f.join("app.exe"), b"app").unwrap();
                std::fs::write(f.join("unins000.exe"), b"unins").unwrap();
                return Ok(2);
            }
            Ok(1)
        };
        let kept = RefCell::new(Vec::new());
        let error = install_with(
            &APP,
            &recipe,
            Package { file: &file, version: "1.0.0", previous: None, elevated: false },
            &paths,
            &run,
            &mut |record, stage| {
                kept.borrow_mut().push((record.path.clone(), stage));
                Ok(())
            },
        )
        .unwrap_err();
        assert!(error.contains("code 2") && error.contains("could not take back") && error.contains(&folder.display().to_string()), "{error}");
        assert!(!error.contains("Nothing was kept"), "{error}");
        assert!(error.contains("administrator rights"), "the failure explains what a setup that needs them runs into: {error}");
        assert_eq!(kept.into_inner(), [(folder.join("app.exe"), Stage::Leftover)]);
    }

    /// A setup that cannot even be started, or is stopped for taking too long, after it wrote files: the launcher takes them back.
    #[test]
    fn a_runner_error_after_files_were_written_is_taken_back_and_said() {
        let dir = tempfile::tempdir().unwrap();
        let paths = paths(dir.path());
        let recipe = setup(Installer::Inno, Scope::PerUser);
        let file = inno_file(dir.path());
        let folder = paths.apps().join(APP.id);
        let calls = RefCell::new(Vec::new());
        let run = |_: &Path, _: Installer, f: &Path, mode: Mode| {
            calls.borrow_mut().push(mode);
            if mode == Mode::Install {
                std::fs::create_dir_all(f).unwrap();
                std::fs::write(f.join("app.exe"), b"app").unwrap();
                std::fs::write(f.join("unins000.exe"), b"unins").unwrap();
                return Err("The installer did not finish in half an hour, so the launcher stopped it.".to_string());
            }
            std::fs::remove_file(f.join("app.exe")).unwrap();
            std::fs::remove_file(f.join("unins000.exe")).unwrap();
            Ok(0)
        };
        let error =
            install_with(&APP, &recipe, Package { file: &file, version: "1.0.0", previous: None, elevated: false }, &paths, &run, &mut |_, _| Ok(()))
                .unwrap_err();
        assert!(error.contains("half an hour") && error.contains("Nothing was kept"), "{error}");
        assert_eq!(calls.into_inner(), [Mode::Install, Mode::Uninstall]);
        assert!(!folder.exists(), "the emptied folder goes too");
    }

    /// When the uninstaller fails as well, and the record cannot be saved either, the message says all three.
    #[test]
    fn a_record_that_cannot_be_saved_is_said_too() {
        let dir = tempfile::tempdir().unwrap();
        let paths = paths(dir.path());
        let recipe = setup(Installer::Inno, Scope::PerUser);
        let file = inno_file(dir.path());
        let run = |_: &Path, _: Installer, f: &Path, mode: Mode| {
            if mode == Mode::Install {
                std::fs::create_dir_all(f).unwrap();
                std::fs::write(f.join("app.exe"), b"app").unwrap();
                std::fs::write(f.join("unins000.exe"), b"unins").unwrap();
                return Err("couldn't start the installer (broken)".to_string());
            }
            Ok(1)
        };
        let error =
            install_with(&APP, &recipe, Package { file: &file, version: "1.0.0", previous: None, elevated: false }, &paths, &run, &mut |_, _| {
                Err("disk full".into())
            })
            .unwrap_err();
        assert!(error.contains("could not take back") && error.contains("could not save a record") && error.contains("disk full"), "{error}");
    }
}
