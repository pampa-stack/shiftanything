//! The generic install on a fake system: installers that write what a real one would, and hostile ones.

use super::*;
use std::cell::RefCell;

const APP: CraftApp = artcraft_launcher_core::curated::KOPIA;
const GUID: &str = "{3F2504E0-4F89-11D3-9A0C-0305E82C3301}";

fn nsis_bytes() -> Vec<u8> {
    [&b"MZ"[..], &[0; 4000], b"\xef\xbe\xad\xdeNullsoftInst", &[0; 100]].concat()
}

fn inno_bytes() -> Vec<u8> {
    [&b"MZ"[..], &[0; 4000], b"Inno Setup Setup Data (6.4.3) (u)", &[0; 100]].concat()
}

fn msi_bytes() -> Vec<u8> {
    artcraft_launcher_core::windows_generic::test_support::msi_with(
        &[("ProductName", "Demo"), ("ProductCode", GUID), ("ProductVersion", "1.2.3")],
        false,
    )
}

fn machine_msi_bytes() -> Vec<u8> {
    artcraft_launcher_core::windows_generic::test_support::msi_with(
        &[("ProductName", "Demo"), ("ProductCode", GUID), ("ProductVersion", "1.2.3"), ("ALLUSERS", "1")],
        false,
    )
}

fn zip_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data) in entries {
        writer.start_file(*name, SimpleFileOptions::default()).unwrap();
        writer.write_all(data).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn sha(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The data of an entry for `bytes`, declared as `kind`.
fn entry(bytes: &[u8], kind: Kind) -> Package {
    Package {
        tag: "v1.2.3".into(),
        file: "demo-setup.exe".into(),
        sha256: sha(bytes),
        size: bytes.len() as u64,
        kind: kind.into(),
        machine_scope: false,
    }
}

/// The data of a machine-scope entry for `bytes`: Windows may ask for permission.
fn machine_entry(bytes: &[u8], kind: Kind) -> Package {
    Package { machine_scope: true, ..entry(bytes, kind) }
}

struct World {
    root: tempfile::TempDir,
    paths: Paths,
}

impl World {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(root.path());
        Self { root, paths }
    }

    fn file(&self, bytes: &[u8]) -> PathBuf {
        let file = self.root.path().join("download.bin");
        std::fs::write(&file, bytes).unwrap();
        file
    }

    fn folder(&self) -> PathBuf {
        folder_of(&APP, &self.paths)
    }
}

/// What a fake installer does when it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    /// Writes the program, an uninstaller, and an uninstall entry for the user.
    Good,
    Exit(i32),
    CannotStart,
    /// Writes a key in the machine's list of programs and a folder in the machine's areas, like a per-machine setup.
    Machine,
    /// Writes the program and an entry for the user, and the installer's child is still running when the launcher gives up waiting.
    StuckChild,
    /// The installer hangs, its whole job is ended and a program of it is still there after the grace.
    HungJobSurvivor,
    /// The installer hangs, its whole job is ended and it is empty during the whole grace.
    HungJobEnded,
    /// The first look at the installer's job fails.
    UnreadableJob,
    /// Writes the program and an entry for the user, and in the machine's areas changes a value of a key that was there and adds a
    /// file inside a folder that was there: nothing new at the first level (#445).
    MachineDeep,
    /// Writes the program and an entry, but no uninstaller.
    NoUninstaller,
    /// The entry names an uninstaller outside the app's folder.
    OutsideUninstaller,
    /// The MSI refuses to install without administrator rights.
    MsiNeedsAdministrator,
    /// The MSI finishes but registers nothing for the user.
    MsiRegistersNothing,
    /// The MSI installs without elevation (its package allows it) but registers for the whole computer only.
    MsiMachineOnly,
    /// The MSI installs for the whole computer and leaves a file in the machine's areas that its own removal does not take away.
    MsiLeavesFile,
    /// The MSI installs, registers, and then reports a failure.
    MsiFailsAfterInstalling,
    /// A setup that writes everything and registers, and then exits with a failure code.
    SetupFailsAfterInstalling,
}

struct Fake {
    mode: Mode,
    elevated: bool,
    entries: RefCell<Vec<Registered>>,
    machine: RefCell<MachineState>,
    calls: RefCell<Vec<(PathBuf, Vec<String>)>>,
    /// The folder a fake MSI installs to.
    msi_folder: PathBuf,
    uninstall_code: i32,
    /// The uninstaller returns 0 and removes nothing.
    uninstall_does_nothing: std::cell::Cell<bool>,
    /// The MSI is installed right now (what `msiexec /x` finds).
    msi_installed: std::cell::Cell<bool>,
    /// `AlwaysInstallElevated` is on.
    policy_elevates: std::cell::Cell<bool>,
    /// Reading the lists fails (access denied).
    reads_fail: std::cell::Cell<bool>,
    /// Reading the lists starts to fail once a program has been run.
    reads_fail_after_run: std::cell::Cell<bool>,
    /// An uninstaller that makes the app's folder unreadable and removes nothing.
    locks_folder_on_uninstall: std::cell::Cell<bool>,
    /// Where staged copies live: every program run from there is checked against `expected_sha`.
    staging_hint: RefCell<PathBuf>,
    /// How long the fake waits for the job (the sleeps of `wait_for_job` added up).
    slept: std::cell::Cell<Duration>,
    /// The SHA-256 every package given to a program must have when it is run.
    expected_sha: RefCell<Option<String>>,
    /// Windows' own permission prompt is declined: runs that may prompt end with `PERMISSION_DECLINED`.
    prompt_declined: std::cell::Cell<bool>,
    /// The setup runs and writes, then stops with 1223 itself (a cancelled wizard stops with 1223 too).
    cancelled_after_start: std::cell::Cell<bool>,
    elevated_unconfirmed: std::cell::Cell<bool>,
    /// How many programs ran on the route that may prompt.
    elevated_runs: std::cell::Cell<usize>,
}

impl Fake {
    fn new(mode: Mode, world: &World) -> Self {
        Self {
            mode,
            elevated: false,
            entries: RefCell::new(vec![Registered { key: "Existing".into(), display_name: "Something else".into(), ..Registered::default() }]),
            machine: RefCell::new(MachineState::default()),
            calls: RefCell::new(Vec::new()),
            msi_folder: world.root.path().join("msi-home"),
            uninstall_code: 0,
            uninstall_does_nothing: std::cell::Cell::new(false),
            msi_installed: std::cell::Cell::new(false),
            reads_fail: std::cell::Cell::new(false),
            reads_fail_after_run: std::cell::Cell::new(false),
            locks_folder_on_uninstall: std::cell::Cell::new(false),
            policy_elevates: std::cell::Cell::new(false),
            expected_sha: RefCell::new(None),
            slept: std::cell::Cell::new(Duration::ZERO),
            staging_hint: RefCell::new(world.paths.cache.join("staging")),
            prompt_declined: std::cell::Cell::new(false),
            cancelled_after_start: std::cell::Cell::new(false),
            elevated_unconfirmed: std::cell::Cell::new(false),
            elevated_runs: std::cell::Cell::new(0),
        }
    }

    fn ran(&self) -> usize {
        self.calls.borrow().len()
    }

    fn args_of_first(&self) -> Vec<String> {
        self.calls.borrow()[0].1.clone()
    }

    /// What the real runner does after it starts the installer, on a fake job: the answer of `wait_for_job`, or `None` for the modes
    /// that have no job.
    fn job_answer(&self) -> Option<Result<i32, String>> {
        let mut job = FakeJob::new(usize::MAX, None);
        match self.mode {
            Mode::HungJobSurvivor => job.survives_end = true,
            Mode::HungJobEnded => {}
            Mode::UnreadableJob => job.unreadable_from = Some(1),
            _ => return None,
        }
        let answer = wait_for_job(&mut job, "setup.exe", Duration::from_secs(10), FIVE, ONE, &|step| self.slept.set(self.slept.get() + step), true);
        Some(answer)
    }

    fn setup(&self, args: &[String]) -> Result<i32, String> {
        if let Some(answer) = self.job_answer() {
            // An installer whose job was ended and found empty has written nothing here.
            if self.mode != Mode::HungJobEnded
                && let Some(folder) = folder_in(args)
            {
                std::fs::create_dir_all(&folder).unwrap();
                std::fs::write(folder.join("half.dat"), b"half").unwrap();
            }
            return answer;
        }
        match self.mode {
            Mode::CannotStart => {
                return Err("The installer needs administrator rights to run, which the launcher does not give it. It was not run.".into());
            }
            Mode::Exit(code) => {
                // A setup that fails may still have written files.
                if let Some(folder) = folder_in(args) {
                    std::fs::create_dir_all(&folder).unwrap();
                    std::fs::write(folder.join("half.dat"), b"half").unwrap();
                }
                return Ok(code);
            }
            _ => {}
        }
        let folder = folder_in(args).expect("the install folder is on the command line");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("Demo.exe"), b"program").unwrap();
        let nsis = args.iter().any(|arg| arg == "/currentuser");
        let uninstaller = folder.join(if nsis { "Uninstall Demo.exe" } else { "unins000.exe" });
        if self.mode != Mode::NoUninstaller {
            std::fs::write(&uninstaller, b"uninstaller").unwrap();
        }
        let shown = match self.mode {
            Mode::OutsideUninstaller => PathBuf::from("/elsewhere/Windows/cmd.exe"),
            _ => uninstaller,
        };
        self.entries.borrow_mut().push(Registered {
            key: "demo".into(),
            display_name: "Demo".into(),
            display_version: "1.2.3".into(),
            install_location: folder.display().to_string(),
            display_icon: format!("\"{}\",0", folder.join("Demo.exe").display()),
            uninstall_string: format!("\"{}\" /allusers", shown.display()),
            quiet_uninstall_string: String::new(),
        });
        if self.mode == Mode::Machine {
            let mut machine = self.machine.borrow_mut();
            machine.uninstall_keys.insert("DemoForEveryone".into());
            machine.folders.insert("c:\\programdata\\demo".into());
        }
        if self.mode == Mode::StuckChild {
            return Err(
                "The installer left helper.exe still running after 120 seconds, and what it does next cannot be checked. It was not stopped.".into(),
            );
        }
        if self.mode == Mode::MachineDeep {
            let mut machine = self.machine.borrow_mut();
            machine.details.insert("hklm64\\somevendor\\displayversion".into(), "Sz:322e30".into());
            machine.details.insert("c:\\program files\\existing\\sub\\demo.dll".into(), "10:99".into());
        }
        Ok(if self.mode == Mode::SetupFailsAfterInstalling { 2 } else { 0 })
    }

    fn uninstall(&self, program: &Path) -> Result<i32, String> {
        if self.locks_folder_on_uninstall.get() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(program.parent().unwrap(), std::fs::Permissions::from_mode(0o000)).unwrap();
            }
            return Ok(0);
        }
        if self.uninstall_does_nothing.get() {
            return Ok(0);
        }
        if self.uninstall_code != 0 {
            return Ok(self.uninstall_code);
        }
        let folder = program.parent().unwrap();
        std::fs::remove_file(folder.join("Demo.exe")).ok();
        std::fs::remove_file(folder.join("half.dat")).ok();
        if program.file_name().unwrap().to_string_lossy().starts_with("unins") {
            std::fs::remove_file(program).ok();
        }
        self.entries.borrow_mut().retain(|entry| entry.key != "demo");
        Ok(self.uninstall_code)
    }

    /// A fake Windows Installer: `/i` installs in the ways the mode says and `/x` finds the product only while it is installed
    /// (1605 otherwise, as Windows Installer says).
    fn msi(&self, args: &[String]) -> Result<i32, String> {
        let register = || {
            self.entries.borrow_mut().push(Registered {
                key: GUID.into(),
                display_name: "Demo".into(),
                display_version: "1.2.3".into(),
                install_location: self.msi_folder.display().to_string(),
                display_icon: format!("{},0", self.msi_folder.join("Demo.exe").display()),
                ..Registered::default()
            });
        };
        let write_files = || {
            std::fs::create_dir_all(&self.msi_folder).unwrap();
            std::fs::write(self.msi_folder.join("Demo.exe"), b"program").unwrap();
        };
        if args.first().map(String::as_str) == Some("/i")
            && let Some(answer) = self.job_answer()
        {
            return answer;
        }
        match (args.first().map(String::as_str), self.mode) {
            (Some("/i"), Mode::MsiNeedsAdministrator) => Ok(1925),
            (Some("/i"), Mode::Exit(code)) => Ok(code),
            (Some("/i"), Mode::MsiRegistersNothing) => {
                write_files();
                self.msi_installed.set(true);
                Ok(0)
            }
            (Some("/i"), Mode::MsiMachineOnly) => {
                std::fs::create_dir_all(&self.msi_folder).unwrap();
                self.machine.borrow_mut().uninstall_keys.insert(GUID.into());
                self.msi_installed.set(true);
                Ok(0)
            }
            (Some("/i"), Mode::MsiLeavesFile) => {
                std::fs::create_dir_all(&self.msi_folder).unwrap();
                let mut machine = self.machine.borrow_mut();
                machine.uninstall_keys.insert(GUID.into());
                machine.details.insert("c:\\program files\\vendor\\left.dll".into(), "5:5".into());
                self.msi_installed.set(true);
                Ok(0)
            }
            (Some("/i"), Mode::MsiFailsAfterInstalling) => {
                write_files();
                register();
                self.msi_installed.set(true);
                Ok(1603)
            }
            (Some("/i"), _) => {
                write_files();
                register();
                self.msi_installed.set(true);
                if self.mode == Mode::Machine {
                    self.machine.borrow_mut().uninstall_keys.insert("{AAAAAAAA-0000-0000-0000-000000000000}".into());
                }
                Ok(0)
            }
            (Some("/x"), _) => {
                if !self.msi_installed.get() {
                    return Ok(1605);
                }
                if self.uninstall_code != 0 {
                    return Ok(self.uninstall_code);
                }
                self.msi_installed.set(false);
                std::fs::remove_dir_all(&self.msi_folder).ok();
                self.entries.borrow_mut().retain(|entry| entry.key != GUID);
                self.machine.borrow_mut().uninstall_keys.remove(GUID);
                Ok(0)
            }
            _ => Ok(1639),
        }
    }
}

/// The folder a fake setup was asked to install into (`/D=…` for NSIS, `/DIR="…"` for Inno).
fn folder_in(args: &[String]) -> Option<PathBuf> {
    args.iter().find_map(|arg| {
        arg.strip_prefix("/D=").map(PathBuf::from).or_else(|| arg.strip_prefix("/DIR=\"").and_then(|rest| rest.strip_suffix('"')).map(PathBuf::from))
    })
}

impl System for Fake {
    fn elevated(&self) -> bool {
        self.elevated
    }

    fn msiexec(&self) -> PathBuf {
        PathBuf::from("msiexec.exe")
    }

    fn run(&self, program: &Path, args: &[String]) -> Result<i32, String> {
        self.calls.borrow_mut().push((program.to_path_buf(), args.to_vec()));
        if self.reads_fail_after_run.get() {
            self.reads_fail.set(true);
        }
        // The program the launcher starts is the very file it checked.
        if let Some(expected) = self.expected_sha.borrow().as_ref()
            && program.starts_with(self.staging_hint.borrow().as_path())
        {
            assert_eq!(&sha(&std::fs::read(program).unwrap()), expected, "the staged file differs from what was checked");
        }
        let name = program.file_name().unwrap().to_string_lossy().to_lowercase();
        if name == "msiexec.exe" {
            self.msi(args)
        } else if name.starts_with("unins") || name.starts_with("uninstall") {
            self.uninstall(program)
        } else {
            self.setup(args)
        }
    }

    fn run_elevated(&self, program: &Path, args: &[String]) -> Result<i32, String> {
        self.elevated_runs.set(self.elevated_runs.get() + 1);
        if self.prompt_declined.get() {
            return Err(artcraft_launcher_core::protocol::PERMISSION_DECLINED.into());
        }
        if self.elevated_unconfirmed.get() {
            self.run(program, args)?;
            return Err(format!("The installer may be {STILL_RUNNING}."));
        }
        if self.cancelled_after_start.take() {
            self.run(program, args)?;
            return Ok(1223);
        }
        self.run(program, args)
    }

    fn user_entries(&self) -> Result<Vec<Registered>, String> {
        if self.reads_fail.get() {
            return Err("couldn't read your list of programs (access denied)".into());
        }
        Ok(self.entries.borrow().clone())
    }

    fn machine_product(&self, code: &str) -> Result<Option<Registered>, String> {
        Ok(self.machine()?.uninstall_keys.contains(code).then(|| Registered {
            key: code.into(),
            display_name: "Demo".into(),
            display_version: "1.2.3".into(),
            install_location: self.msi_folder.display().to_string(),
            ..Registered::default()
        }))
    }

    fn machine(&self) -> Result<MachineState, String> {
        if self.reads_fail.get() {
            return Err("couldn't read the computer's list of programs (access denied)".into());
        }
        Ok(self.machine.borrow().clone())
    }

    fn always_install_elevated(&self) -> bool {
        self.policy_elevates.get()
    }
}

fn accept_all(_: &Record, _: Option<&str>) -> Result<(), String> {
    Ok(())
}

fn install_with(world: &World, bytes: &[u8], kind: Kind, fake: &Fake) -> Result<Record, String> {
    install(&APP, &entry(bytes, kind), &world.file(bytes), &world.paths, fake, None, &mut accept_all)
}

fn left_in_staging(world: &World) -> usize {
    std::fs::read_dir(world.paths.cache.join("staging")).map_or(0, |items| items.count())
}

#[test]
fn an_nsis_setup_installs_for_the_user_into_the_apps_folder_and_is_removed_by_its_own_uninstaller() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let record = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap();
    // The launcher runs the uninstaller at its resolved path (`resolved_inside`), so where the temporary folder
    // goes through a link (Mac: `/var` is a link to `/private/var`) the recorded path is the resolved one. Both
    // sides are resolved before comparing, so the check stays exact.
    let real_folder = std::fs::canonicalize(world.folder()).unwrap();
    let args = fake.args_of_first();
    assert!(args.contains(&"/S".to_string()) && args.contains(&"/currentuser".to_string()));
    assert_eq!(args.last().unwrap(), &format!("/D={}", world.folder().display()), "/D= is last");
    assert_eq!(record.kind, PackageKind::SetupExe);
    assert_eq!(record.path, world.folder().join("Demo.exe"), "the program the entry's icon names");
    assert_eq!(record.version, "1.2.3");
    assert_eq!(record.dirs, vec![world.folder()]);
    assert_eq!(left_in_staging(&world), 1, "the staged copy stays for the startup sweep");
    assert!(load(&world.paths).contains_key(APP.id));
    remove(&APP, &record, &world.paths, &fake).unwrap();
    let calls = fake.calls.borrow();
    let (program, args) = calls.last().unwrap();
    assert_eq!(program, &real_folder.join("Uninstall Demo.exe"), "the registered uninstaller, inside the app's folder");
    assert_eq!(args, &["/S".to_string(), format!("_?={}", real_folder.display())]);
    assert!(!world.folder().exists(), "the folder the launcher made goes with the program");
    assert!(load(&world.paths).is_empty());
}

#[test]
fn an_inno_setup_installs_with_the_per_user_switches() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let record = install_with(&world, &inno_bytes(), Kind::Inno, &fake).unwrap();
    let args = fake.args_of_first();
    for switch in ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/CURRENTUSER", "/NORESTART"] {
        assert!(args.contains(&switch.to_string()), "{switch}");
    }
    assert!(args.last().unwrap().starts_with("/DIR=\""));
    remove(&APP, &record, &world.paths, &fake).unwrap();
    assert!(!world.folder().exists());
    assert_eq!(fake.calls.borrow().last().unwrap().1, ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]);
}

#[test]
fn an_msi_installs_per_user_and_is_removed_by_its_product_code() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let record = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap();
    let args = fake.args_of_first();
    assert_eq!(&args[..3], ["/i", &args[1], "/qn"]);
    assert!(args.contains(&"ALLUSERS=2".to_string()) && args.contains(&"MSIINSTALLPERUSER=1".to_string()));
    assert!(args[1].starts_with('"') && args[1].ends_with('"'), "the package path is quoted for the command line");
    assert_eq!(record.kind, PackageKind::Msi);
    assert_eq!(record.path, fake.msi_folder.join("Demo.exe"));
    remove(&APP, &record, &world.paths, &fake).unwrap();
    assert_eq!(fake.calls.borrow().last().unwrap().1, ["/x", GUID, "/qn", "/norestart"]);
    assert!(fake.entries.borrow().iter().all(|entry| entry.key != GUID));
}

#[test]
fn a_zip_unpacks_into_a_folder_of_the_user_and_removal_keeps_what_the_user_added() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let bytes = zip_bytes(&[("demo-1.2/Demo.exe", b"program"), ("demo-1.2/lib/a.dll", b"dll"), ("demo-1.2/readme.txt", b"hi")]);
    let record = install_with(&world, &bytes, Kind::Zip, &fake).unwrap();
    assert_eq!(fake.ran(), 0, "a ZIP runs nothing");
    assert_eq!(record.kind, PackageKind::PortableZip);
    assert_eq!(record.path, world.folder().join("Demo.exe"), "the single wrapper folder is flattened");
    assert!(world.folder().join("lib/a.dll").is_file());
    std::fs::write(world.folder().join("my-notes.txt"), b"mine").unwrap();
    remove(&APP, &record, &world.paths, &fake).unwrap();
    assert!(!world.folder().join("Demo.exe").exists() && !world.folder().join("lib").exists());
    assert!(world.folder().join("my-notes.txt").is_file(), "a file the launcher did not put there stays, with its folder");
    assert!(load(&world.paths).is_empty());
}

/// #502: an update of a ZIP keeps the person's own files and folders beside the program; a new file that would land on one stops it
/// before anything is removed.
#[test]
fn a_zip_update_keeps_what_the_user_put_beside_the_program() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let old = zip_bytes(&[("Demo.exe", b"program 1"), ("lib/a.dll", b"dll 1")]);
    let record = install_with(&world, &old, Kind::Zip, &fake).unwrap();
    std::fs::create_dir_all(world.folder().join("data")).unwrap();
    std::fs::write(world.folder().join("data/settings.json"), b"mine").unwrap();
    let new = zip_bytes(&[("Demo.exe", b"program 2"), ("lib/a.dll", b"dll 2"), ("lib/b.dll", b"dll b")]);
    let updated = install(&APP, &entry(&new, Kind::Zip), &world.file(&new), &world.paths, &fake, Some(&record), &mut accept_all).unwrap();
    assert_eq!(std::fs::read(world.folder().join("Demo.exe")).unwrap(), b"program 2");
    assert!(world.folder().join("lib/b.dll").is_file());
    assert_eq!(std::fs::read(world.folder().join("data/settings.json")).unwrap(), b"mine", "the person's file is untouched");
    assert!(updated.files.contains(&world.folder().join("lib/b.dll")));
    // A new file on a file the person added: refused first, the program stays.
    std::fs::write(world.folder().join("extra.txt"), b"mine too").unwrap();
    let clash = zip_bytes(&[("Demo.exe", b"program 3"), ("extra.txt", b"theirs")]);
    let refused = install(&APP, &entry(&clash, Kind::Zip), &world.file(&clash), &world.paths, &fake, Some(&updated), &mut accept_all).unwrap_err();
    assert!(refused.contains("did not start"), "{refused}");
    assert_eq!(std::fs::read(world.folder().join("Demo.exe")).unwrap(), b"program 2", "nothing was removed");
}

#[test]
fn the_file_that_runs_is_the_file_that_was_checked() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let bytes = nsis_bytes();
    let mut wrong = entry(&bytes, Kind::Nsis);
    wrong.sha256 = sha(b"something else");
    let refused = install(&APP, &wrong, &world.file(&bytes), &world.paths, &fake, None, &mut accept_all).unwrap_err();
    assert!(refused.contains("does not match the checksum") && refused.ends_with("It was not run."), "{refused}");
    let mut short = entry(&bytes, Kind::Nsis);
    short.size += 1;
    let refused = install(&APP, &short, &world.file(&bytes), &world.paths, &fake, None, &mut accept_all).unwrap_err();
    assert!(refused.contains("bytes") && refused.ends_with("It was not run."), "{refused}");
    assert_eq!(fake.ran(), 0);
    assert_eq!(left_in_staging(&world), 1, "the refused staged copy stays for the startup sweep too");
}

#[cfg(unix)]
#[test]
fn a_link_in_place_of_the_download_is_not_followed() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let bytes = nsis_bytes();
    let real = world.file(&bytes);
    let link = world.root.path().join("link.exe");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let refused = install(&APP, &entry(&bytes, Kind::Nsis), &link, &world.paths, &fake, None, &mut accept_all).unwrap_err();
    assert!(refused.contains("not a plain file"), "{refused}");
    assert_eq!(fake.ran(), 0);
}

#[test]
fn what_the_list_declares_must_be_what_the_file_is_and_the_file_must_be_a_kind_the_launcher_runs() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let refused = install_with(&world, &nsis_bytes(), Kind::Inno, &fake).unwrap_err();
    assert!(refused.contains("NSIS") && refused.contains("Inno") && refused.ends_with("not run."), "{refused}");
    for (bytes, why) in [
        (b"MZ this is some other program".to_vec(), "not an NSIS, Inno Setup"),
        ([nsis_bytes(), b"Inno Setup Setup Data (6".to_vec()].concat(), "two kinds of setup"),
        ([nsis_bytes(), b".wixburn".to_vec()].concat(), "WiX bundle"),
        ([inno_bytes(), b"InstallShield".to_vec()].concat(), "InstallShield"),
        ([b"MZ".to_vec(), vec![0; 100], b"7z\xbc\xaf\x27\x1c".to_vec()].concat(), "self-extracting"),
        (b"#!/bin/sh\nrm -rf ~\n".to_vec(), "not an NSIS, Inno Setup"),
    ] {
        let refused = install_with(&world, &bytes, Kind::Nsis, &fake).unwrap_err();
        assert!(refused.contains(why), "{why}: {refused}");
    }
    assert_eq!(fake.ran(), 0, "nothing hostile ran");
}

#[test]
fn a_setup_that_asks_for_administrator_rights_is_refused_before_it_runs() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let admin = [nsis_bytes(), b"<requestedExecutionLevel level=\"requireAdministrator\" uiAccess=\"false\"/>".to_vec()].concat();
    let refused = install_with(&world, &admin, Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("asks Windows for administrator rights") && refused.contains(APP.name), "{refused}");
    assert_eq!(fake.ran(), 0);
    assert!(!world.folder().exists());
}

#[test]
fn a_package_pinned_for_the_whole_computer_is_refused_before_it_runs() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let bytes = artcraft_launcher_core::windows_generic::test_support::msi_with(
        &[("ProductName", "Demo"), ("ProductCode", GUID), ("ProductVersion", "1.2.3"), ("ALLUSERS", "1")],
        false,
    );
    let refused = install_with(&world, &bytes, Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("whole computer") && refused.contains(APP.name) && refused.contains("did not run it"), "{refused}");
    assert_eq!(fake.ran(), 0, "msiexec never started");
    assert!(load(&world.paths).is_empty());
}

#[test]
fn a_machine_scope_setup_that_asks_for_rights_runs_where_windows_may_prompt() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let admin = [nsis_bytes(), b"<requestedExecutionLevel level=\"requireAdministrator\" uiAccess=\"false\"/>".to_vec()].concat();
    let record = install(&APP, &machine_entry(&admin, Kind::Nsis), &world.file(&admin), &world.paths, &fake, None, &mut accept_all).unwrap();
    assert_eq!(fake.elevated_runs.get(), 1, "the setup ran where Windows may prompt");
    assert_eq!(record.kind, PackageKind::SetupExe);
    remove(&APP, &record, &world.paths, &fake).unwrap();
    assert_eq!(fake.elevated_runs.get(), 2, "the removal asks too");
    assert!(load(&world.paths).is_empty());
}

#[test]
fn a_declined_permission_prompt_ends_the_install_saying_so_exactly() {
    use artcraft_launcher_core::protocol::PERMISSION_DECLINED;
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    fake.prompt_declined.set(true);
    let bytes = nsis_bytes();
    let refused = install(&APP, &machine_entry(&bytes, Kind::Nsis), &world.file(&bytes), &world.paths, &fake, None, &mut accept_all).unwrap_err();
    assert_eq!(refused, PERMISSION_DECLINED);
    assert!(load(&world.paths).is_empty(), "nothing was kept");
    assert!(!world.folder().exists() || std::fs::read_dir(world.folder()).unwrap().next().is_none());
}

/// Codex #537: a 1223 after the setup ran is the setup's own stop, not a declined prompt
/// (a cancelled wizard stops with 1223 too): what it wrote is taken back like any other
/// failure instead of being skipped as "declined".
#[test]
fn a_setup_that_runs_and_then_stops_with_1223_is_taken_back_not_declined() {
    use artcraft_launcher_core::protocol::PERMISSION_DECLINED;
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let bytes = nsis_bytes();
    fake.cancelled_after_start.set(true);
    let refused = install(&APP, &machine_entry(&bytes, Kind::Nsis), &world.file(&bytes), &world.paths, &fake, None, &mut accept_all).unwrap_err();
    assert!(refused.contains("1223 after it started"), "{refused}");
    assert_ne!(refused, PERMISSION_DECLINED, "it ran, so it was not a declined prompt");
    assert!(!world.folder().join("Demo.exe").exists(), "what it wrote was taken back");
    assert!(load(&world.paths).is_empty());
}

#[test]
fn an_unconfirmed_elevated_setup_starts_no_rollback_and_keeps_no_record() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let bytes = nsis_bytes();
    fake.elevated_unconfirmed.set(true);
    let refused = install(&APP, &machine_entry(&bytes, Kind::Nsis), &world.file(&bytes), &world.paths, &fake, None, &mut accept_all).unwrap_err();
    assert!(refused.contains(STILL_RUNNING), "{refused}");
    assert_eq!(fake.ran(), 1);
    assert!(world.folder().join("Demo.exe").exists());
    assert!(load(&world.paths).is_empty());
}

#[test]
fn an_elevated_exit_report_distinguishes_the_prompt_from_a_started_process() {
    assert_eq!(elevated_exit("start-error 1223"), Some(Err(artcraft_launcher_core::protocol::PERMISSION_DECLINED.into())));
    assert_eq!(elevated_exit("exit 1223"), Some(Ok(1223)));
    assert_eq!(elevated_exit(""), None);
}

#[test]
fn a_machine_msi_uses_elevation_and_its_product_registration_for_install_and_removal() {
    let world = World::new();
    let fake = Fake::new(Mode::MsiMachineOnly, &world);
    let bytes = machine_msi_bytes();
    let record = install(&APP, &machine_entry(&bytes, Kind::Msi), &world.file(&bytes), &world.paths, &fake, None, &mut accept_all).unwrap();
    assert!(fake.machine_product(GUID).unwrap().is_some());
    assert_eq!(fake.elevated_runs.get(), 1);
    assert!(fake.calls.borrow()[0].1.iter().any(|arg| arg == "ALLUSERS=1"));
    remove(&APP, &record, &world.paths, &fake).unwrap();
    assert_eq!(fake.elevated_runs.get(), 2);
    assert!(fake.machine_product(GUID).unwrap().is_none());
    assert!(load(&world.paths).is_empty());
}

#[test]
fn declining_a_machine_msi_update_leaves_the_previous_product_registered() {
    let world = World::new();
    let fake = Fake::new(Mode::MsiMachineOnly, &world);
    let bytes = machine_msi_bytes();
    let package = machine_entry(&bytes, Kind::Msi);
    let record = install(&APP, &package, &world.file(&bytes), &world.paths, &fake, None, &mut accept_all).unwrap();
    fake.prompt_declined.set(true);
    let refused = install(&APP, &package, &world.file(&bytes), &world.paths, &fake, Some(&record), &mut accept_all).unwrap_err();
    assert_eq!(refused, artcraft_launcher_core::protocol::PERMISSION_DECLINED);
    assert!(fake.machine_product(GUID).unwrap().is_some());
    assert_eq!(fake.ran(), 1);
    assert!(load(&world.paths).contains_key(APP.id));
}

#[test]
fn a_machine_msi_exit_zero_without_product_registration_is_unconfirmed() {
    let world = World::new();
    let fake = Fake::new(Mode::MsiRegistersNothing, &world);
    let bytes = machine_msi_bytes();
    let refused = install(&APP, &machine_entry(&bytes, Kind::Msi), &world.file(&bytes), &world.paths, &fake, None, &mut accept_all).unwrap_err();
    assert!(refused.contains("computer's list of programs"), "{refused}");
    assert!(load(&world.paths).is_empty());
}

#[test]
fn a_declined_permission_prompt_ends_the_removal_saying_so_exactly_and_keeps_the_record() {
    use artcraft_launcher_core::protocol::PERMISSION_DECLINED;
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let bytes = nsis_bytes();
    let record = install(&APP, &machine_entry(&bytes, Kind::Nsis), &world.file(&bytes), &world.paths, &fake, None, &mut accept_all).unwrap();
    fake.prompt_declined.set(true);
    let refused = remove(&APP, &record, &world.paths, &fake).unwrap_err();
    assert_eq!(refused, PERMISSION_DECLINED);
    assert!(load(&world.paths).contains_key(APP.id), "the copy is still there");
    assert!(world.folder().join("Demo.exe").exists(), "nothing was touched");
}

#[test]
fn a_setup_without_machine_scope_never_takes_the_route_that_may_prompt() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let record = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap();
    remove(&APP, &record, &world.paths, &fake).unwrap();
    assert_eq!(fake.elevated_runs.get(), 0);
}

#[test]
fn an_elevated_launcher_installs_and_removes_nothing() {
    let world = World::new();
    let mut fake = Fake::new(Mode::Good, &world);
    let record = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap();
    fake.elevated = true;
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("administrator rights") && refused.contains("normal user"));
    let refused = remove(&APP, &record, &world.paths, &fake).unwrap_err();
    assert!(refused.contains("administrator rights"));
    assert!(world.folder().join("Demo.exe").exists(), "nothing was touched");
}

#[test]
fn a_setup_that_cannot_run_without_elevation_leaves_nothing_and_says_so() {
    let world = World::new();
    let fake = Fake::new(Mode::CannotStart, &world);
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("administrator rights") && refused.ends_with("Nothing was kept."), "{refused}");
    assert!(!world.folder().exists());
    assert!(load(&world.paths).is_empty());
}

#[test]
fn a_setup_that_fails_after_writing_files_is_taken_back_or_the_leftovers_are_named() {
    let world = World::new();
    let fake = Fake::new(Mode::Exit(2), &world);
    let refused = install_with(&world, &inno_bytes(), Kind::Inno, &fake).unwrap_err();
    assert!(refused.contains("stopped with code 2") && refused.contains("administrator rights"), "{refused}");
    // It left a file and no uninstaller: the launcher says what stays, and does not delete what it cannot account for.
    assert!(refused.contains("remove") && refused.contains(&world.folder().display().to_string()), "{refused}");
    assert!(world.folder().join("half.dat").exists());
    assert!(load(&world.paths).is_empty());
}

#[test]
fn a_setup_that_writes_for_the_whole_computer_is_refused_and_taken_back() {
    let world = World::new();
    let fake = Fake::new(Mode::Machine, &world);
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("wrote for the whole computer") && refused.contains("DemoForEveryone") && refused.contains("programdata"), "{refused}");
    // #445: what stays on the computer is not "kept nothing": the sentence says where it is and that the person cannot remove it.
    assert!(!refused.contains("Nothing was kept"), "{refused}");
    assert!(
        refused.contains("belong to your account") && refused.contains("c:\\programdata\\demo") && refused.contains("administrator rights"),
        "{refused}"
    );
    assert!(!world.folder().join("Demo.exe").exists(), "what it put in the app's folder was uninstalled");
    assert!(load(&world.paths).is_empty());
    let fake = Fake::new(Mode::Machine, &world);
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("wrote for the whole computer"), "{refused}");
    assert!(fake.calls.borrow().iter().any(|(_, args)| args[0] == "/x" && args[1] == GUID), "the package's own registration was removed");
    assert!(
        fake.calls.borrow().iter().all(|(_, args)| args[0] != "/x" || args[1] == GUID),
        "and no other product the machine happened to show as new: that is not the package's to remove"
    );
}

/// #445: a value changed inside a key that was already there, and a file added inside a folder that was already there, are seen
/// although no first-level name is new.
/// #445: the MSI's own product is taken out, but a file it wrote in the machine's areas stays: the answer says so, with where it is.
#[test]
fn an_msi_that_leaves_a_file_on_the_computer_says_where_and_does_not_say_nothing_was_kept() {
    let world = World::new();
    let fake = Fake::new(Mode::MsiLeavesFile, &world);
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("wrote for the whole computer") && refused.contains("The package was taken out."), "{refused}");
    assert!(!refused.contains("Nothing was kept"), "{refused}");
    assert!(refused.contains("c:\\program files\\vendor\\left.dll added") && refused.contains("administrator rights"), "{refused}");
    assert!(fake.machine.borrow().uninstall_keys.is_empty(), "its own registration is gone");
}

/// #445: the four folders Windows was seen writing to by itself during a clean install are not compared.
#[test]
fn the_folders_windows_was_seen_writing_during_a_clean_install_are_left_out() {
    let rules = Rules::programdata();
    for folder in ["whesvc/pool_tags_summary", "microsoft/windows/apprepository", "microsoft/edgeupdate/log", "microsoft/user account pictures"] {
        assert!(SELF_WRITTEN.iter().any(|rule| rule.folder == folder), "{folder}");
    }
    let tree = FakeTree::default()
        .dir("/pd", vec![dir_node("/pd/WhesvC"), dir_node("/pd/Microsoft")])
        .dir("/pd/WhesvC", vec![dir_node("/pd/WhesvC/pool_tags_summary"), file_node("/pd/WhesvC/other.dat", "1:1")])
        .dir("/pd/WhesvC/pool_tags_summary", vec![file_node("/pd/WhesvC/pool_tags_summary/a.txt", "2:2")])
        .dir("/pd/Microsoft", vec![dir_node("/pd/Microsoft/EdgeUpdate")])
        .dir("/pd/Microsoft/EdgeUpdate", vec![dir_node("/pd/Microsoft/EdgeUpdate/Log"), file_node("/pd/Microsoft/EdgeUpdate/new.exe", "3:3")])
        .dir("/pd/Microsoft/EdgeUpdate/Log", vec![file_node("/pd/Microsoft/EdgeUpdate/Log/l.txt", "4:4")]);
    let seen = read(&tree, &rules, 100).unwrap();
    assert!(
        seen.contains_key("/pd/whesvc/other.dat") && seen.contains_key("/pd/microsoft/edgeupdate/new.exe"),
        "their neighbours are compared: {seen:?}"
    );
    assert!(!seen.contains_key("/pd/whesvc/pool_tags_summary/a.txt") && !seen.contains_key("/pd/microsoft/edgeupdate/log/l.txt"), "{seen:?}");
}

#[test]
fn a_setup_that_changes_a_value_or_adds_a_file_inside_an_existing_folder_is_refused() {
    let world = World::new();
    let fake = Fake::new(Mode::MachineDeep, &world);
    {
        let mut machine = fake.machine.borrow_mut();
        machine.uninstall_keys.insert("SomeVendor".into());
        machine.folders.insert("c:\\program files\\existing".into());
        machine.details.insert("hklm64\\somevendor\\displayversion".into(), "Sz:312e30".into());
        machine.details.insert("c:\\program files\\existing".into(), "dir".into());
        machine.details.insert("c:\\program files\\existing\\sub".into(), "dir".into());
    }
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("wrote for the whole computer"), "{refused}");
    assert!(refused.contains("hklm64\\somevendor\\displayversion changed"), "the value that changed: {refused}");
    assert!(refused.contains("demo.dll added"), "the file added in a folder that was there: {refused}");
    assert!(load(&world.paths).is_empty());
}

#[test]
fn the_deep_diff_says_a_new_folder_once_and_ignores_what_did_not_change() {
    let print = |pairs: &[(&str, &str)]| -> MachineState {
        MachineState { details: pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..Default::default() }
    };
    let before = print(&[("/pf/a", "dir"), ("/pf/a/x.dll", "1:1"), ("/pf/a/y.dll", "2:2")]);
    let after = print(&[
        ("/pf/a", "dir"),
        ("/pf/a/x.dll", "1:1"),
        ("/pf/a/y.dll", "2:3"),
        ("/pf/b", "dir"),
        ("/pf/b/z.dll", "3:3"),
        ("/pf/b/sub", "dir"),
        ("/pf/b/sub/w.dll", "4:4"),
    ]);
    assert_eq!(machine_changes(&before, &after), ["/pf/a/y.dll changed", "/pf/b added"]);
    assert!(machine_changes(&after, &after).is_empty());
    let lots = print(
        &(0..20)
            .map(|n| (format!("/pf/f{n:02}"), "1:1".to_string()))
            .collect::<Vec<_>>()
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect::<Vec<_>>(),
    );
    let changes = machine_changes(&MachineState::default(), &lots);
    assert_eq!(changes.len(), 20, "every change is kept: the sentence decides on all of them, only the text is shortened");
    let texts: Vec<&str> = changes.iter().map(|change| change.text.as_str()).collect();
    assert_eq!(shortened(&texts).matches(", ").count(), 8, "eight lines and a count");
    assert!(shortened(&texts).ends_with("and 12 more"));
}

/// A copy of a result whose error is not `Clone`: the same kind of error, as often as the fake is asked.
fn copy<T: Clone>(result: &std::io::Result<T>) -> std::io::Result<T> {
    match result {
        Ok(value) => Ok(value.clone()),
        Err(error) => Err(std::io::Error::new(error.kind(), "fake")),
    }
}

type Listing = std::io::Result<Vec<std::io::Result<Node>>>;

/// A fake folder tree that fails in the way each test says.
#[derive(Default)]
struct FakeTree {
    dirs: BTreeMap<PathBuf, Listing>,
}

impl FakeTree {
    fn dir(mut self, path: &str, items: Vec<std::io::Result<Node>>) -> Self {
        self.dirs.insert(PathBuf::from(path), Ok(items));
        self
    }
    fn broken(mut self, path: &str, kind: std::io::ErrorKind) -> Self {
        self.dirs.insert(PathBuf::from(path), Err(std::io::Error::new(kind, "fake")));
        self
    }
}

impl Tree for FakeTree {
    fn list<'a>(&'a self, dir: &Path) -> std::io::Result<Entries<'a>> {
        match self.dirs.get(dir) {
            None => Err(std::io::ErrorKind::NotFound.into()),
            Some(Err(error)) => Err(std::io::Error::new(error.kind(), "fake")),
            Some(Ok(items)) => Ok(Box::new(items.iter().map(copy))),
        }
    }
}

fn dir_node(path: &str) -> std::io::Result<Node> {
    Ok(Node { path: path.into(), kind: NodeKind::Dir })
}

fn file_node(path: &str, print: &str) -> std::io::Result<Node> {
    Ok(Node { path: path.into(), kind: NodeKind::File(print.into()) })
}

fn read(tree: &FakeTree, rules: &Rules, limit: usize) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    read_tree(tree, Path::new("/pd"), rules, limit, &mut out).map(|()| out)
}

#[test]
fn the_tree_reader_sees_a_new_file_in_an_old_folder_and_a_changed_size_on_a_real_disk() {
    let root = tempfile::tempdir().unwrap();
    let base = root.path().join("ProgramData");
    std::fs::create_dir_all(base.join("Vendor/sub")).unwrap();
    std::fs::write(base.join("Vendor/sub/a.dat"), "one").unwrap();
    let read_disk = || {
        let mut out = BTreeMap::new();
        read_tree(&DiskTree, &base, &Rules::none(), 1000, &mut out).unwrap();
        out
    };
    let before = read_disk();
    assert_eq!(before.values().filter(|print| *print == "dir").count(), 2, "vendor and vendor/sub");
    std::fs::write(base.join("Vendor/sub/b.dat"), "added inside a folder that was there").unwrap();
    std::fs::write(base.join("Vendor/sub/a.dat"), "longer content").unwrap();
    let changes =
        machine_changes(&MachineState { details: before, ..Default::default() }, &MachineState { details: read_disk(), ..Default::default() });
    assert_eq!(changes.len(), 2, "{changes:?}");
    assert!(
        changes.iter().any(|line| line.text.ends_with("a.dat changed")) && changes.iter().any(|line| line.text.ends_with("b.dat added")),
        "{changes:?}"
    );
    assert!(
        read_tree(&DiskTree, &root.path().join("nothing"), &Rules::none(), 10, &mut BTreeMap::new()).is_ok(),
        "a folder that is not there is nothing"
    );
}

/// #445, review: more entries than the limit is a refusal with a sentence, never a comparison on the part read.
#[test]
fn more_entries_than_the_limit_are_refused_with_a_sentence() {
    let tree = FakeTree::default().dir("/pd", vec![file_node("/pd/a", "1:1"), file_node("/pd/b", "1:1"), file_node("/pd/c", "1:1")]);
    assert_eq!(read(&tree, &Rules::none(), 3).unwrap().len(), 3, "exactly the limit is fine");
    let refused = read(&tree, &Rules::none(), 2).unwrap_err();
    assert!(refused.contains("too many files") && refused.contains("more than 2"), "{refused}");
}

/// #445, review: every failure of the reading is a refusal, in each place it can happen.
#[test]
fn every_failure_while_reading_the_folders_is_a_refusal() {
    use std::io::{Error, ErrorKind};
    let tree = FakeTree::default().broken("/pd", ErrorKind::Other);
    assert!(read(&tree, &Rules::none(), 10).unwrap_err().contains("couldn't read /pd"), "the area itself");
    let tree = FakeTree::default().dir("/pd", vec![dir_node("/pd/x")]).broken("/pd/x", ErrorKind::Other);
    assert!(read(&tree, &Rules::none(), 10).unwrap_err().contains("couldn't read /pd/x"), "a folder inside that fails to list");
    let tree = FakeTree::default().dir("/pd", vec![file_node("/pd/a", "1:1"), Err(Error::other("fake"))]);
    assert!(read(&tree, &Rules::none(), 10).unwrap_err().contains("couldn't read /pd"), "an entry that cannot be read");
    let tree = FakeTree::default().dir("/pd", vec![Err(Error::new(ErrorKind::PermissionDenied, "fake"))]);
    assert!(read(&tree, &Rules::none(), 10).is_err(), "an entry denied is not a folder denied: it is not read");
    assert!(read(&FakeTree::default(), &Rules::none(), 10).unwrap().is_empty(), "an area that is not there is nothing");
}

/// #445, review: a folder the account may not list is written down as such and compared like the rest.
#[test]
fn a_folder_the_account_may_not_list_is_recorded_and_its_change_is_seen() {
    use std::io::ErrorKind;
    let tree = FakeTree::default().dir("/pd", vec![dir_node("/pd/secret")]).broken("/pd/secret", ErrorKind::PermissionDenied);
    let before = read(&tree, &Rules::none(), 10).unwrap();
    assert_eq!(before.get("/pd/secret").map(String::as_str), Some("dir:denied"));
    let tree = FakeTree::default().dir("/pd", vec![dir_node("/pd/secret")]).dir("/pd/secret", vec![]);
    let after = read(&tree, &Rules::none(), 10).unwrap();
    let changes = machine_changes(&MachineState { details: before, ..Default::default() }, &MachineState { details: after, ..Default::default() });
    assert_eq!(changes, ["/pd/secret changed"]);
}

/// #445, decision: a folder whose state changes between before and after (denied to readable, readable to denied) or a new denied
/// folder is a refusal; one that is denied before and after is not.
#[test]
fn a_change_of_state_of_a_folder_or_a_new_denied_folder_is_a_refusal_and_the_same_denial_is_not() {
    use std::io::ErrorKind;
    let state = |tree: &FakeTree| MachineState { details: read(tree, &Rules::none(), 10).unwrap(), ..Default::default() };
    let denied = FakeTree::default().dir("/pd", vec![dir_node("/pd/secret")]).broken("/pd/secret", ErrorKind::PermissionDenied);
    let readable = FakeTree::default().dir("/pd", vec![dir_node("/pd/secret")]).dir("/pd/secret", vec![]);
    let none = FakeTree::default().dir("/pd", vec![]);
    assert!(machine_changes(&state(&denied), &state(&denied)).is_empty(), "denied before and after: nothing changed");
    assert_eq!(machine_changes(&state(&denied), &state(&readable)), ["/pd/secret changed"], "denied to readable");
    assert_eq!(machine_changes(&state(&readable), &state(&denied)), ["/pd/secret changed"], "readable to denied");
    assert_eq!(machine_changes(&state(&none), &state(&denied)), ["/pd/secret added"], "a new folder that is denied");
}

/// #445, review: inside a folder Windows writes to by itself, a program is still compared; a log is not.
#[test]
fn a_program_dropped_in_a_folder_windows_writes_to_is_seen_and_a_log_is_not() {
    let tree = FakeTree::default()
        .dir("/pd", vec![dir_node("/pd/Whesvc"), dir_node("/pd/Microsoft")])
        .dir("/pd/Whesvc", vec![dir_node("/pd/Whesvc/pool_tags_summary")])
        .dir(
            "/pd/Whesvc/pool_tags_summary",
            vec![
                file_node("/pd/Whesvc/pool_tags_summary/summary.txt", "1:1"),
                file_node("/pd/Whesvc/pool_tags_summary/Payload.EXE", "2:2"),
                dir_node("/pd/Whesvc/pool_tags_summary/day"),
            ],
        )
        .dir(
            "/pd/Whesvc/pool_tags_summary/day",
            vec![file_node("/pd/Whesvc/pool_tags_summary/day/run.ps1", "3:3"), file_node("/pd/Whesvc/pool_tags_summary/day/x.log", "4:4")],
        )
        .dir("/pd/Microsoft", vec![dir_node("/pd/Microsoft/EdgeUpdate")])
        .dir("/pd/Microsoft/EdgeUpdate", vec![dir_node("/pd/Microsoft/EdgeUpdate/Log")])
        .dir(
            "/pd/Microsoft/EdgeUpdate/Log",
            vec![file_node("/pd/Microsoft/EdgeUpdate/Log/update.dll", "5:5"), file_node("/pd/Microsoft/EdgeUpdate/Log/edge.log", "6:6")],
        );
    let rules = Rules::programdata();
    let seen = read(&tree, &rules, 100).unwrap();
    for path in ["/pd/whesvc/pool_tags_summary/payload.exe", "/pd/whesvc/pool_tags_summary/day/run.ps1", "/pd/microsoft/edgeupdate/log/update.dll"] {
        assert!(seen.contains_key(path), "{path} is a program in a folder Windows writes to: {seen:?}");
    }
    for path in ["/pd/whesvc/pool_tags_summary/summary.txt", "/pd/whesvc/pool_tags_summary/day/x.log", "/pd/microsoft/edgeupdate/log/edge.log"] {
        assert!(!seen.contains_key(path), "{path} is what Windows writes: {seen:?}");
    }
    let empty = read(
        &FakeTree::default()
            .dir("/pd", vec![dir_node("/pd/Whesvc")])
            .dir("/pd/Whesvc", vec![dir_node("/pd/Whesvc/pool_tags_summary")])
            .dir("/pd/Whesvc/pool_tags_summary", vec![]),
        &rules,
        100,
    )
    .unwrap();
    let changes = machine_changes(&MachineState { details: empty, ..Default::default() }, &MachineState { details: seen, ..Default::default() });
    assert!(changes.iter().any(|line| line.text.ends_with("payload.exe added")), "{changes:?}");
}

/// A tree that never ends: each folder lists as many files as are asked for, and counts how many were taken.
struct Endless {
    taken: std::cell::Cell<usize>,
}

impl Tree for Endless {
    fn list<'a>(&'a self, _dir: &Path) -> std::io::Result<Entries<'a>> {
        Ok(Box::new((0..).map(|n| {
            self.taken.set(self.taken.get() + 1);
            file_node(&format!("/pd/f{n}"), "1:1")
        })))
    }
}

/// #445, review: a folder is read as a stream; at the limit the reading stops and refuses, it does not load the folder first.
#[test]
fn a_folder_with_endless_files_is_read_to_the_limit_and_refused_without_loading_it_whole() {
    let tree = Endless { taken: std::cell::Cell::new(0) };
    let mut out = BTreeMap::new();
    let refused = read_tree(&tree, Path::new("/pd"), &Rules::none(), 50, &mut out).unwrap_err();
    assert!(refused.contains("too many files") && refused.contains("more than 50"), "{refused}");
    assert!(tree.taken.get() <= 52, "it stopped at the limit: {} entries taken", tree.taken.get());
}

/// #445, review: something that vanished while it was read is not a write, like on the registry; any other failure still refuses.
#[test]
fn an_entry_or_a_folder_that_vanished_while_it_was_read_is_passed_over() {
    use std::io::{Error, ErrorKind};
    let tree = FakeTree::default()
        .dir("/pd", vec![file_node("/pd/a", "1:1"), Err(Error::from(ErrorKind::NotFound)), dir_node("/pd/gone"), dir_node("/pd/kept")])
        .broken("/pd/gone", ErrorKind::NotFound)
        .dir("/pd/kept", vec![file_node("/pd/kept/b", "2:2")]);
    let seen = read(&tree, &Rules::none(), 10).unwrap();
    assert!(seen.contains_key("/pd/a") && seen.contains_key("/pd/kept/b") && !seen.contains_key("/pd/gone"), "{seen:?}");
    let tree = FakeTree::default().dir("/pd", vec![dir_node("/pd/x")]).broken("/pd/x", ErrorKind::TimedOut);
    assert!(read(&tree, &Rules::none(), 10).is_err(), "anything else is still a refusal");
}

/// #445, review: Public is read like Program Files: ProgramData's Desktop and Documents are junctions to it.
#[test]
fn public_is_one_of_the_areas_and_only_programdata_has_quiet_folders() {
    assert!(AREAS.iter().any(|(variable, _)| *variable == "PUBLIC"));
    assert_eq!(AREAS.iter().filter(|(_, quiet)| *quiet).map(|(variable, _)| *variable).collect::<Vec<_>>(), ["ProgramData"]);
    let tree = FakeTree::default().dir("/pd", vec![dir_node("/pd/Desktop")]);
    let before = MachineState { details: read(&tree, &Rules::none(), 10).unwrap(), ..Default::default() };
    let public = FakeTree::default().dir("/pd", vec![dir_node("/pd/Desktop")]);
    assert!(machine_changes(&before, &MachineState { details: read(&public, &Rules::none(), 10).unwrap(), ..Default::default() }).is_empty());
}

/// A job with two programs, the installer (`setup.exe`) and one it started (`helper.exe`). Only [`Started::end_job`] ends both:
/// ending only the installer (`end_kills_setup_only`, the bug #512 guards against) leaves `helper.exe` in the job.
struct FakeJob {
    looks: usize,
    /// The look on which `setup.exe` ends by itself.
    setup_ends_at: usize,
    /// The look on which `helper.exe` ends by itself (`None`: never).
    helper_ends_at: Option<usize>,
    code: i32,
    /// Every look from this one on fails.
    unreadable_from: Option<usize>,
    /// The whole job was ended.
    ended: bool,
    /// Only `setup.exe` was ended, not the job: `helper.exe` is still in it.
    setup_killed: bool,
    /// `end_job` ends only `setup.exe`, not the job: what a launcher that kills the installer's process instead of the whole job
    /// would do (#512, review).
    end_kills_setup_only: bool,
    looks_since_end: usize,
    /// `helper.exe` is still there after the job is ended.
    survives_end: bool,
    /// Right after the job is ended it reads as empty, and later `helper.exe` is seen again (Windows reads a job just ended as empty).
    empty_then_seen: bool,
    /// `helper.exe` is seen halfway through the grace but is gone at the last look.
    mid_grace: bool,
    /// After the job is ended no names are ever seen, but the job still counts a process as stopping (the list is cleaned
    /// synchronously while the count lags): the job is not empty (#512, review).
    stops_quietly: bool,
    end_fails: bool,
}

impl FakeJob {
    fn new(setup_ends_at: usize, helper_ends_at: Option<usize>) -> Self {
        Self {
            looks: 0,
            setup_ends_at,
            helper_ends_at,
            code: 0,
            unreadable_from: None,
            ended: false,
            setup_killed: false,
            end_kills_setup_only: false,
            looks_since_end: 0,
            survives_end: false,
            empty_then_seen: false,
            mid_grace: false,
            stops_quietly: false,
            end_fails: false,
        }
    }

    fn setup_alive(&self) -> bool {
        !self.ended && !self.setup_killed && self.looks < self.setup_ends_at
    }

    fn helper_alive(&self) -> bool {
        if self.ended {
            if self.stops_quietly {
                return false;
            }
            if self.mid_grace {
                return (2..=4).contains(&self.looks_since_end);
            }
            return self.survives_end || (self.empty_then_seen && self.looks_since_end > 1);
        }
        self.helper_ends_at.is_none_or(|at| self.looks < at)
    }

    /// Whether the job counts a process as its own: whoever is alive, or a process still stopping after the end.
    fn active(&self) -> bool {
        self.setup_alive() || self.helper_alive() || (self.ended && self.stops_quietly && (1..=4).contains(&self.looks_since_end))
    }

    /// One look at the job: the programs in it by file name, like the PID list of a real job object.
    fn look(&mut self) -> Result<Vec<String>, String> {
        self.looks += 1;
        if self.ended {
            self.looks_since_end += 1;
        }
        if self.unreadable_from.is_some_and(|from| self.looks >= from) {
            return Err("access denied".into());
        }
        let mut names = Vec::new();
        if self.setup_alive() {
            names.push("setup.exe".to_string());
        }
        if self.helper_alive() {
            names.push("helper.exe".to_string());
        }
        Ok(names)
    }
}

impl Started for FakeJob {
    fn finished(&mut self) -> Result<Option<i32>, String> {
        Ok(self.look()?.is_empty().then_some(self.code))
    }

    fn installer_ended(&mut self) -> Result<bool, String> {
        Ok(!self.setup_alive())
    }

    fn end_job(&mut self) -> Result<(), String> {
        if self.end_fails {
            return Err("access denied".into());
        }
        if self.end_kills_setup_only {
            self.setup_killed = true;
        } else {
            self.ended = true;
        }
        Ok(())
    }

    fn job_processes(&mut self) -> Result<Vec<String>, String> {
        self.look()
    }

    fn job_active(&mut self) -> Result<bool, String> {
        if self.unreadable_from.is_some_and(|from| self.looks >= from) {
            return Err("access denied".into());
        }
        Ok(self.active())
    }
}

const FIVE: Duration = Duration::from_secs(5);
const ONE: Duration = Duration::from_secs(1);

/// Runs `wait_for_job` with a sleep that adds up: the answer, and the time spent waiting after the job was ended (all of it, when the
/// job was ended at the last look).
fn waited_on(job: &mut FakeJob, longest: Duration) -> (Result<i32, String>, Duration) {
    let slept = std::cell::Cell::new(Duration::ZERO);
    let answer = wait_for_job(job, "setup.exe", longest, FIVE, ONE, &|step| slept.set(slept.get() + step), true);
    (answer, slept.get())
}

/// #445, review 5: what the installer started is known by the job, not by process numbers: the launcher waits until the job is empty.
#[test]
fn the_launcher_waits_until_the_job_is_empty_and_gives_the_installers_code() {
    // The installer ends on the 2nd look, `helper.exe` on the 6th: the job is empty then.
    let mut job = FakeJob::new(2, Some(6));
    job.code = 3;
    let (answer, slept) = waited_on(&mut job, Duration::from_secs(60));
    assert_eq!(answer, Ok(3));
    assert_eq!(slept, Duration::from_secs(5), "it looked again until the job was empty");
    assert!(!job.ended);
}

/// #445, review 5: a program left running after the installer ends is a refusal that names the installer; it is not stopped.
/// #512: waiting removes nothing, so the refusal never says anything was taken back; the caller says what it took back.
#[test]
fn a_program_left_running_after_the_installer_ends_is_refused_and_not_stopped() {
    let mut job = FakeJob::new(2, None);
    let (answer, _) = waited_on(&mut job, Duration::from_secs(60));
    let refused = answer.unwrap_err();
    assert!(
        refused.contains(STILL_RUNNING) && refused.contains("setup.exe") && refused.contains("5 seconds") && !refused.contains("taken back"),
        "{refused}"
    );
    assert!(!job.ended, "an app left open on purpose is refused, never killed");
}

/// #445, review 6: a hung installer has its whole job ended (`helper.exe` too), and the job is looked at for the whole of the grace
/// after that, whatever the first look says.
#[test]
fn a_hung_installer_has_its_whole_job_ended_and_is_looked_at_for_the_whole_grace() {
    let mut job = FakeJob::new(usize::MAX, None);
    let (answer, slept) = waited_on(&mut job, Duration::from_secs(10));
    let refused = answer.unwrap_err();
    assert!(job.ended && refused.contains("half an hour") && !refused.contains(STILL_RUNNING), "{refused}");
    assert_eq!(slept, Duration::from_secs(10) + STOP_GRACE, "10 s of the installer running, then the whole grace");
}

/// Codex #537 (GRAVE): an elevated installer runs outside the job the launcher watches (`ShellExecute`),
/// so a job that reads as empty after the wait proves nothing: the answer says the installer may
/// still be running instead of all-clear, and the caller never reports it stopped or gone.
#[test]
fn a_hung_elevated_installer_is_still_running_when_its_job_reads_empty() {
    let slept = std::cell::Cell::new(Duration::ZERO);
    let mut job = FakeJob::new(usize::MAX, None);
    let answer = wait_for_job(&mut job, "setup.exe", Duration::from_secs(10), FIVE, ONE, &|step| slept.set(slept.get() + step), false);
    let refused = answer.unwrap_err();
    assert!(job.ended, "the wait is ended");
    assert!(refused.contains(STILL_RUNNING) && !refused.contains("job was empty"), "{refused}");
    assert_eq!(slept.get(), Duration::from_secs(10));
}

/// #445, review 6: after the job is ended, what is still in it, or seen again after an empty look, or a job that cannot be ended or read,
/// is "still running".
#[test]
fn what_survives_the_end_of_a_hung_job_is_still_running() {
    let hang = |setup: &dyn Fn(&mut FakeJob)| {
        let mut job = FakeJob::new(usize::MAX, None);
        setup(&mut job);
        let (answer, slept) = waited_on(&mut job, Duration::from_secs(10));
        (answer.unwrap_err(), slept, job.ended)
    };
    let (refused, slept, ended) = hang(&|job| job.survives_end = true);
    assert!(ended && refused.contains(STILL_RUNNING) && refused.contains("helper.exe") && slept == Duration::from_secs(10) + STOP_GRACE, "{refused}");
    let (refused, slept, _) = hang(&|job| job.empty_then_seen = true);
    assert!(
        refused.contains(STILL_RUNNING) && refused.contains("helper.exe") && slept == Duration::from_secs(10) + STOP_GRACE,
        "an empty look right after the end is not trusted: {refused}"
    );
    let (refused, _, ended) = hang(&|job| job.end_fails = true);
    assert!(!ended && refused.contains(STILL_RUNNING) && refused.contains("access denied"), "{refused}");
    let (refused, _, ended) = hang(&|job| job.unreadable_from = Some(15));
    assert!(ended && refused.contains(STILL_RUNNING) && refused.contains("access denied"), "{refused}");
}

/// #512: after the job is ended, a child seen halfway through the grace is still running, even when the last look is empty: every
/// look in the grace counts, not only the last one.
#[test]
fn a_child_seen_halfway_through_the_grace_is_still_running() {
    let mut job = FakeJob::new(usize::MAX, None);
    job.mid_grace = true;
    let (answer, slept) = waited_on(&mut job, Duration::from_secs(10));
    let refused = answer.unwrap_err();
    assert!(
        job.ended && refused.contains(STILL_RUNNING) && refused.contains("helper.exe") && !refused.contains("Nothing was kept"),
        "a mid-grace Ok(None) is never thrown away: {refused}"
    );
    assert_eq!(slept, Duration::from_secs(10) + STOP_GRACE, "the whole grace is looked at");
}

/// #512, review: ending only `setup.exe` is not ending the job. Through `wait_for_job`, a hung installer whose end kills only
/// the installer leaves `helper.exe` behind, and the grace sees it by name: a launcher that stopped ending the whole job would
/// fail here.
#[test]
fn ending_only_the_setup_leaves_the_job_running_through_wait_for_job() {
    let mut job = FakeJob::new(usize::MAX, None);
    job.end_kills_setup_only = true;
    let (answer, slept) = waited_on(&mut job, Duration::from_secs(10));
    let refused = answer.unwrap_err();
    assert!(!job.ended, "only setup.exe was ended, not the job");
    assert!(refused.contains(STILL_RUNNING) && refused.contains("helper.exe"), "{refused}");
    assert!(!refused.contains("job was empty"), "{refused}");
    assert_eq!(slept, Duration::from_secs(10) + STOP_GRACE, "the whole grace is looked at");
}

/// #512, review: the PID list alone is not proof that the processes ended. After the end no names are ever seen, but the job
/// still counts a process as stopping: the job is not empty, so nothing may be called kept or gone.
#[test]
fn a_job_with_no_names_but_processes_still_stopping_is_not_empty() {
    let mut job = FakeJob::new(usize::MAX, None);
    job.stops_quietly = true;
    let (answer, slept) = waited_on(&mut job, Duration::from_secs(10));
    let refused = answer.unwrap_err();
    assert!(job.ended && refused.contains(STILL_RUNNING), "{refused}");
    assert!(!refused.contains("job was empty"), "an empty list is not proof of termination: {refused}");
    assert_eq!(slept, Duration::from_secs(10) + STOP_GRACE, "the whole grace is looked at");
}

/// #445, review 6: a look at the job that fails, even the first one, ends the job and says "still running".
#[test]
fn a_job_that_cannot_be_read_is_ended_and_its_programs_are_still_running() {
    for from in [1, 2, 7] {
        let mut job = FakeJob::new(4, None);
        job.unreadable_from = Some(from);
        let (answer, _) = waited_on(&mut job, Duration::from_secs(60));
        let refused = answer.unwrap_err();
        assert!(job.ended, "look {from}: the job is ended");
        assert!(refused.contains(STILL_RUNNING) && refused.contains("access denied") && refused.contains("setup.exe"), "{refused}");
    }
    let mut stuck = FakeJob::new(4, None);
    stuck.unreadable_from = Some(1);
    stuck.end_fails = true;
    let refused = waited_on(&mut stuck, Duration::from_secs(60)).0.unwrap_err();
    assert!(refused.contains(STILL_RUNNING) && refused.contains("could not end the job"), "{refused}");
}

/// #445, review 6: through `install_setup` and `install_msi`, a hung or unreadable job never ends in "Nothing was kept", and a job that
/// was ended and found empty after the grace is the one case that does.
#[test]
fn the_installs_never_say_nothing_was_kept_over_a_job_that_may_still_run() {
    for (mode, kind, bytes) in [
        (Mode::HungJobSurvivor, Kind::Nsis, nsis_bytes()),
        (Mode::UnreadableJob, Kind::Nsis, nsis_bytes()),
        (Mode::HungJobSurvivor, Kind::Msi, msi_bytes()),
        (Mode::UnreadableJob, Kind::Msi, msi_bytes()),
    ] {
        let world = World::new();
        let fake = Fake::new(mode, &world);
        let refused = install_with(&world, &bytes, kind, &fake).unwrap_err();
        assert!(refused.contains(STILL_RUNNING) && refused.contains("Task Manager"), "{mode:?} {kind:?}: {refused}");
        assert!(!refused.contains("Nothing was kept"), "{mode:?} {kind:?}: {refused}");
        if mode == Mode::HungJobSurvivor {
            assert!(fake.slept.get() >= Duration::from_secs(10) + STOP_GRACE, "the grace was waited for: {:?}", fake.slept.get());
        }
    }
    let world = World::new();
    let fake = Fake::new(Mode::HungJobEnded, &world);
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("half an hour") && refused.ends_with("Nothing was kept."), "{refused}");
    assert!(fake.slept.get() >= Duration::from_secs(10) + STOP_GRACE, "{:?}", fake.slept.get());
}

/// #445, review: a child still running when the launcher gives up waiting is a refusal, and what was written is taken back.
#[test]
fn an_installer_whose_child_is_still_running_is_refused_and_taken_back() {
    let world = World::new();
    let fake = Fake::new(Mode::StuckChild, &world);
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("helper.exe still running after 120 seconds"), "{refused}");
    assert!(!world.folder().join("Demo.exe").exists(), "what it put in the app's folder was uninstalled");
    assert!(load(&world.paths).is_empty());
}

/// #445, review: the sentence about what stays says the true way to remove it: a file the installer created in ProgramData is the
/// account's to delete; Program Files, the registry and a changed file need administrator rights.
#[test]
fn the_sentence_about_what_stays_says_how_it_comes_off() {
    let change = |text: &str, yours: bool| Change { text: text.into(), yours };
    let created = left_on_the_computer_sentence(&[
        change("c:\\programdata\\vendor\\payload.exe added", true),
        change("the folder c:\\users\\public\\desktop\\x", true),
    ]);
    assert!(created.contains("belong to your account") && created.contains("delete them yourself in File Explorer"), "{created}");
    assert!(
        !created.contains("administrator rights") && !created.contains("outside your account"),
        "nothing about administrators for what is the account's: {created}"
    );
    let admin = left_on_the_computer_sentence(&[
        change("c:\\program files\\vendor\\left.dll added", false),
        change("hklm64\\v\\x changed", false),
        change("c:\\programdata\\old.dat changed", false),
    ]);
    assert!(admin.contains("administrator rights") && admin.contains("outside your account") && !admin.contains("delete them yourself"), "{admin}");
    let both = left_on_the_computer_sentence(&[change("c:\\programdata\\a added", true), change("hklm64\\v\\x changed", false)]);
    assert!(both.contains("delete them yourself") && both.contains("administrator rights"), "{both}");
    assert!(
        both.contains("c:\\programdata\\a added")
            && both.contains("The launcher does not remove them")
            && both.contains("cannot remove or put that back"),
        "{both}"
    );
}

/// #445, review: what is the account's own is decided on the real path, and not on a name that is somewhere inside another folder, and
/// not on the text of a line (nine new files in ProgramData are nine of the account's own, and one line "and 1 more" is not a file).
#[test]
fn what_is_the_accounts_own_is_decided_on_the_real_path() {
    for yours in ["c:\\programdata\\vendor\\x", "C:\\ProgramData", "d:\\users\\public\\desktop\\x.lnk"] {
        assert!(in_shared_data(yours), "{yours}");
    }
    for others in [
        "c:\\program files\\vendor\\programdata\\left.dll",
        "c:\\program files (x86)\\users\\public\\x",
        "hklm64\\programdata\\x",
        "c:\\users\\bob\\programdata\\x",
        "programdata",
    ] {
        assert!(!in_shared_data(others), "{others}");
    }
    let nine: BTreeMap<String, String> = (0..9).map(|n| (format!("c:\\programdata\\vendor\\f{n}.dat"), "1:1".to_string())).collect();
    let changes = machine_changes(&MachineState::default(), &MachineState { details: nine, ..Default::default() });
    assert_eq!(changes.len(), 9);
    let told = left_on_the_computer_sentence(&changes);
    assert!(told.contains("delete them yourself") && !told.contains("administrator rights") && told.contains("and 1 more"), "{told}");
    let one = machine_changes(
        &MachineState::default(),
        &MachineState {
            details: BTreeMap::from([("c:\\program files\\vendor\\programdata\\left.dll".to_string(), "1:1".to_string())]),
            ..Default::default()
        },
    );
    let told = left_on_the_computer_sentence(&one);
    assert!(told.contains("administrator rights") && !told.contains("delete them yourself"), "{told}");
}

/// #445, second review: in a folder Windows writes to, only the types Windows writes there are left out; every other file is compared,
/// the ones Explorer or the shell starts without an `.exe` included (`.msc`, `.wsh`, `.settingcontent-ms`, a file with no extension).
#[test]
fn in_a_folder_windows_writes_to_only_the_types_windows_writes_are_left_out() {
    let folder = "/pd/Whesvc/pool_tags_summary";
    let names =
        ["summary.txt", "state.LOG", "payload.msc", "payload.wsh", "payload.settingcontent-ms", "payload", "payload.exe", "payload.pif", "data.etl"];
    let files: Vec<std::io::Result<Node>> = names.iter().map(|name| file_node(&format!("{folder}/{name}"), "1:1")).collect();
    let tree = FakeTree::default().dir("/pd", vec![dir_node("/pd/Whesvc")]).dir("/pd/Whesvc", vec![dir_node(folder)]).dir(folder, files);
    let seen = read(&tree, &Rules::programdata(), 100).unwrap();
    for name in ["payload.msc", "payload.wsh", "payload.settingcontent-ms", "payload", "payload.exe", "payload.pif"] {
        assert!(seen.contains_key(&format!("{}/{}", folder.to_lowercase(), name.to_lowercase())), "{name} is compared: {seen:?}");
    }
    for name in ["summary.txt", "state.log", "data.etl"] {
        assert!(!seen.contains_key(&format!("{}/{}", folder.to_lowercase(), name)), "{name} is what Windows writes: {seen:?}");
    }
}

/// #445, second review: Defender's own folders that only an administrator can write to are not read, with their reason; a program in
/// Defender's other folders is compared.
#[test]
fn defenders_administrator_only_folders_are_not_read_and_the_rest_of_it_is_compared() {
    let defender = "/pd/Microsoft/Windows Defender";
    let tree = FakeTree::default()
        .dir("/pd", vec![dir_node("/pd/Microsoft")])
        .dir("/pd/Microsoft", vec![dir_node(defender)])
        .dir(defender, vec![dir_node(&format!("{defender}/Platform")), dir_node(&format!("{defender}/Support"))])
        .dir(
            &format!("{defender}/Platform"),
            vec![dir_node(&format!("{defender}/Platform/4.18")), file_node(&format!("{defender}/Platform/MsMpEng.exe"), "9:9")],
        )
        .dir(&format!("{defender}/Platform/4.18"), vec![file_node(&format!("{defender}/Platform/4.18/MsMpEng.exe"), "8:8")])
        .dir(
            &format!("{defender}/Support"),
            vec![file_node(&format!("{defender}/Support/MPLog.log"), "1:1"), file_node(&format!("{defender}/Support/dropped.exe"), "2:2")],
        );
    let seen = read(&tree, &Rules::programdata(), 100).unwrap();
    assert!(seen.keys().all(|path| !path.contains("/platform")), "the platform folder is not read: {seen:?}");
    assert!(
        seen.contains_key("/pd/microsoft/windows defender/support/dropped.exe")
            && !seen.contains_key("/pd/microsoft/windows defender/support/mplog.log"),
        "{seen:?}"
    );
    assert!(
        ADMIN_ONLY.iter().any(|(folder, why)| *folder == "microsoft/windows defender/platform" && why.contains("only SYSTEM and administrators"))
    );
}

/// A folder that lists this many files, all of them logs the rules leave out.
struct Logs {
    taken: std::cell::Cell<usize>,
}

impl Tree for Logs {
    fn list<'a>(&'a self, dir: &Path) -> std::io::Result<Entries<'a>> {
        if dir == Path::new("/pd") {
            return Ok(Box::new(std::iter::once(dir_node("/pd/Whesvc"))));
        }
        if dir == Path::new("/pd/Whesvc") {
            return Ok(Box::new(std::iter::once(dir_node("/pd/Whesvc/pool_tags_summary"))));
        }
        Ok(Box::new((0..).map(|n| {
            self.taken.set(self.taken.get() + 1);
            file_node(&format!("/pd/Whesvc/pool_tags_summary/{n}.log"), "1:1")
        })))
    }
}

/// #445, second review: the limit counts every entry read, the ones the rules leave out too: a folder of millions of logs refuses.
#[test]
fn millions_of_ignored_logs_refuse_at_the_limit_and_do_not_keep_the_launcher_reading() {
    let tree = Logs { taken: std::cell::Cell::new(0) };
    let mut out = BTreeMap::new();
    let refused = read_tree(&tree, Path::new("/pd"), &Rules::programdata(), 100, &mut out).unwrap_err();
    assert!(refused.contains("too many files") && refused.contains("more than 100"), "{refused}");
    assert!(out.keys().all(|path| !path.ends_with(".log")), "none of the logs was compared: {out:?}");
    assert!(tree.taken.get() <= 102, "it stopped at the limit: {} entries read", tree.taken.get());
}

/// #445, third review: Defender's trace files (`Support\\MpWppTracing-*.bin`) are written by Defender itself and are not compared; a
/// program in the same folder still is.
#[test]
fn defenders_trace_files_are_left_out_and_a_program_beside_them_is_not() {
    let support = "/pd/Microsoft/Windows Defender/Support";
    let tree = FakeTree::default()
        .dir("/pd", vec![dir_node("/pd/Microsoft")])
        .dir("/pd/Microsoft", vec![dir_node("/pd/Microsoft/Windows Defender")])
        .dir("/pd/Microsoft/Windows Defender", vec![dir_node(support)])
        .dir(
            support,
            vec![
                file_node(&format!("{support}/MpWppTracing-20261209-203801-00000003-ffffffff.bin"), "9:9"),
                file_node(&format!("{support}/payload.exe"), "1:1"),
            ],
        );
    let seen = read(&tree, &Rules::programdata(), 100).unwrap();
    assert!(!seen.keys().any(|path| path.ends_with(".bin")), "{seen:?}");
    assert!(seen.contains_key("/pd/microsoft/windows defender/support/payload.exe"), "{seen:?}");
}

/// #445, proof on the virtual machine: what a Windows machine held in each quiet folder, by extension (the part after the last dot),
/// without the program types. None of it is compared; `windows-gather.db-wal`, which made a clean install of Doop refuse twice, was not
/// on the list; a program in the same folders still is.
#[test]
fn the_types_a_windows_machine_holds_in_its_quiet_folders_are_left_out_and_a_program_is_not() {
    let seen_on_the_machine: &[(&str, &[&str])] = &[
        ("whesvc/pool_tags_summary", &["json"]),
        ("microsoft/windows/apprepository", &["xml", "pckgdep", "dat", "log2", "log1", "srd-wal", "srd", "srd-shm"]),
        ("microsoft/edgeupdate/log", &["log"]),
        ("microsoft/user account pictures", &["dat", "png", "bmp"]),
        ("microsoft/windows defender", &["bin", "vdm", "log", "db", "lock", "db-wal", "db-shm", "bin64"]),
        ("microsoft/windows/wer", &["wer", "xml"]),
        ("microsoft/network/downloader", &["log", "jrs", "jfm", "db", "chk"]),
        ("microsoft/search/data", &["crwl", "gthr", "db", "db-wal", "db-shm"]),
        ("microsoft/diagnosis", &["json", "db", "db-shm", "db-wal", "etl", "dat", "bk", "txt"]),
        ("usoprivate", &["db", "bak", "json"]),
        ("usoshared", &["etl"]),
    ];
    for (folder, extensions) in seen_on_the_machine {
        let quiet = SELF_WRITTEN.iter().find(|rule| rule.folder == *folder).unwrap_or_else(|| panic!("{folder} is a quiet folder"));
        for extension in *extensions {
            assert!(quiet.ignored.contains(extension), "{folder}: .{extension} is written by Windows and is not on the list");
        }
        for program in ["exe", "dll", "sys", "msc", "wsh", "ps1", "bat", "lnk", "settingcontent-ms"] {
            assert!(!quiet.ignored.contains(&program), "{folder}: .{program} is compared");
        }
    }
    // The case of the proof: the write-ahead log of the Windows Search index changes while an install runs.
    let path = "/pd/Microsoft/Search/Data/Applications/Windows/Windows-gather.db-wal";
    let tree = |print: &str| {
        FakeTree::default()
            .dir("/pd", vec![dir_node("/pd/Microsoft")])
            .dir("/pd/Microsoft", vec![dir_node("/pd/Microsoft/Search")])
            .dir("/pd/Microsoft/Search", vec![dir_node("/pd/Microsoft/Search/Data")])
            .dir("/pd/Microsoft/Search/Data", vec![dir_node("/pd/Microsoft/Search/Data/Applications")])
            .dir("/pd/Microsoft/Search/Data/Applications", vec![dir_node("/pd/Microsoft/Search/Data/Applications/Windows")])
            .dir("/pd/Microsoft/Search/Data/Applications/Windows", vec![file_node(path, print), file_node(&format!("{path}-x.exe"), "1:1")])
    };
    let before = MachineState { details: read(&tree("100:1"), &Rules::programdata(), 100).unwrap(), ..Default::default() };
    let after = MachineState { details: read(&tree("4200:9"), &Rules::programdata(), 100).unwrap(), ..Default::default() };
    assert!(machine_changes(&before, &after).is_empty(), "the write-ahead log changing is Windows at work");
}

/// #445, proof on the virtual machine: after a refusal for something written on the computer, the folder the launcher made for the
/// account is gone too, and the next install does not say that it is occupied.
#[test]
fn after_a_refusal_for_a_write_on_the_computer_the_empty_account_folder_is_removed_and_the_next_install_goes_through() {
    let world = World::new();
    let fake = Fake::new(Mode::Machine, &world);
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("wrote for the whole computer") && !refused.contains("Nothing was kept"), "{refused}");
    assert!(!world.folder().exists(), "the folder the launcher made is gone: {}", world.folder().display());
    let fake = Fake::new(Mode::Good, &world);
    let installed = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake);
    assert!(installed.is_ok(), "the next install is not occupied: {installed:?}");
}

/// #445, second review: a program the installer left running may still write, so the answer never says that nothing was kept.
#[test]
fn a_program_left_running_is_never_followed_by_nothing_was_kept() {
    let world = World::new();
    let fake = Fake::new(Mode::StuckChild, &world);
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("helper.exe still running after 120 seconds"), "{refused}");
    assert!(refused.contains("may still write to this computer") && refused.contains("Task Manager"), "{refused}");
    assert!(!refused.contains("Nothing was kept"), "{refused}");
}

/// #445, review: only the listed subfolders are left out; the rest of `Microsoft` and `Package Cache` are compared.
#[test]
fn only_the_listed_self_written_folders_are_left_out() {
    let tree = FakeTree::default()
        .dir("/pd", vec![dir_node("/pd/Microsoft"), dir_node("/pd/Package Cache")])
        .dir("/pd/Microsoft", vec![dir_node("/pd/Microsoft/Windows Defender"), dir_node("/pd/Microsoft/Crypto"), dir_node("/pd/Microsoft/Windows")])
        .dir("/pd/Microsoft/Windows Defender", vec![file_node("/pd/Microsoft/Windows Defender/scan.log", "1:1")])
        .dir("/pd/Microsoft/Crypto", vec![file_node("/pd/Microsoft/Crypto/new.dll", "2:2")])
        .dir("/pd/Microsoft/Windows", vec![dir_node("/pd/Microsoft/Windows/WER"), file_node("/pd/Microsoft/Windows/other.dll", "3:3")])
        .dir("/pd/Microsoft/Windows/WER", vec![file_node("/pd/Microsoft/Windows/WER/report.wer", "4:4")])
        .dir("/pd/Package Cache", vec![file_node("/pd/Package Cache/setup.exe", "5:5")]);
    let rules = Rules::programdata();
    let seen = read(&tree, &rules, 100).unwrap();
    for path in ["/pd/microsoft/crypto/new.dll", "/pd/microsoft/windows/other.dll", "/pd/package cache/setup.exe"] {
        assert!(seen.contains_key(path), "{path} is compared: {seen:?}");
    }
    for path in ["/pd/microsoft/windows defender/scan.log", "/pd/microsoft/windows/wer/report.wer"] {
        assert!(!seen.contains_key(path), "{path} is written by Windows itself: {seen:?}");
    }
    assert!(
        SELF_WRITTEN.iter().all(|rule| rule.folder == rule.folder.to_lowercase() && !rule.why.is_empty() && !rule.ignored.is_empty()),
        "each one lower case, with its reason and the types it ignores"
    );
    assert!(
        ADMIN_ONLY.iter().all(|(folder, why)| *folder == folder.to_lowercase() && !why.is_empty()),
        "the same for the folders only an administrator writes to"
    );
}

type KeyList = std::io::Result<Option<Vec<std::io::Result<String>>>>;
type ValueList = std::io::Result<Vec<std::io::Result<(String, String)>>>;

/// A fake registry that fails in the way each test says.
#[derive(Default)]
struct FakeRegistry {
    keys: BTreeMap<&'static str, KeyList>,
    values: BTreeMap<&'static str, ValueList>,
}

fn io(kind: std::io::ErrorKind) -> std::io::Error {
    std::io::Error::new(kind, "fake")
}

impl Registry for FakeRegistry {
    fn keys(&self, view: &str) -> std::io::Result<Option<Vec<std::io::Result<String>>>> {
        match self.keys.get(view) {
            None | Some(Ok(None)) => Ok(None),
            Some(Err(error)) => Err(io(error.kind())),
            Some(Ok(Some(keys))) => Ok(Some(keys.iter().map(copy).collect())),
        }
    }

    fn values(&self, _view: &str, key: &str) -> std::io::Result<Vec<std::io::Result<(String, String)>>> {
        match self.values.get(key) {
            None => Ok(Vec::new()),
            Some(Err(error)) => Err(io(error.kind())),
            Some(Ok(values)) => Ok(values.iter().map(copy).collect()),
        }
    }
}

/// #445, review: a registry value is in the comparison, and every failure of the reading is a refusal.
#[test]
fn the_registry_values_are_compared_and_every_failure_reading_them_is_a_refusal() {
    use std::io::ErrorKind;
    let read_with = |registry: &FakeRegistry, limit| {
        let mut out = BTreeMap::new();
        read_registry(registry, limit, &mut out).map(|()| out)
    };
    let mut registry = FakeRegistry::default();
    registry.keys.insert("64", Ok(Some(vec![Ok("Vendor".into())])));
    registry.values.insert("Vendor", Ok(vec![Ok(("DisplayVersion".into(), "Sz:312e30".into()))]));
    let seen = read_with(&registry, 10).unwrap();
    assert_eq!(seen.get("hklm64\\vendor\\displayversion").map(String::as_str), Some("Sz:312e30"));
    registry.values.insert("Vendor", Ok(vec![Ok(("DisplayVersion".into(), "Sz:322e30".into()))]));
    let changes = machine_changes(
        &MachineState { details: seen, ..Default::default() },
        &MachineState { details: read_with(&registry, 10).unwrap(), ..Default::default() },
    );
    assert_eq!(changes, ["hklm64\\vendor\\displayversion changed"]);

    assert!(read_with(&registry, 0).unwrap_err().contains("too many entries"), "more than the limit");

    let mut broken = FakeRegistry::default();
    broken.keys.insert("32", Err(io(ErrorKind::PermissionDenied)));
    assert!(read_with(&broken, 10).unwrap_err().contains("couldn't read the computer's list of programs"), "the list cannot be opened");

    let mut broken = FakeRegistry::default();
    broken.keys.insert("64", Ok(Some(vec![Ok("A".into()), Err(std::io::Error::other("fake"))])));
    assert!(read_with(&broken, 10).is_err(), "a key name that cannot be enumerated");

    let mut broken = FakeRegistry::default();
    broken.keys.insert("64", Ok(Some(vec![Ok("A".into())])));
    broken.values.insert("A", Err(io(ErrorKind::PermissionDenied)));
    assert!(read_with(&broken, 10).unwrap_err().contains("the entry A"), "a key that cannot be opened");

    let mut broken = FakeRegistry::default();
    broken.keys.insert("64", Ok(Some(vec![Ok("A".into())])));
    broken.values.insert("A", Ok(vec![Ok(("x".into(), "Sz:".into())), Err(std::io::Error::other("fake"))]));
    assert!(read_with(&broken, 10).is_err(), "a value that cannot be read");

    let mut gone = FakeRegistry::default();
    gone.keys.insert("64", Ok(Some(vec![Ok("A".into())])));
    gone.values.insert("A", Err(io(ErrorKind::NotFound)));
    assert!(read_with(&gone, 10).unwrap().is_empty(), "a key removed between the listing and the opening is not a write");
}

#[test]
fn an_msi_that_a_normal_user_can_install_for_the_whole_computer_is_refused_and_taken_back_by_its_product_code() {
    let world = World::new();
    let fake = Fake::new(Mode::MsiMachineOnly, &world);
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("wrote for the whole computer") && refused.ends_with("Nothing was kept."), "{refused}");
    assert_eq!(fake.calls.borrow().last().unwrap().1, ["/x", GUID, "/qn", "/norestart"]);
    assert!(fake.machine.borrow().uninstall_keys.is_empty(), "the registration is gone");
    assert!(!fake.msi_folder.exists());
    assert!(load(&world.paths).is_empty());
}

#[test]
fn a_setup_that_leaves_no_uninstaller_is_not_kept() {
    let world = World::new();
    let fake = Fake::new(Mode::NoUninstaller, &world);
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("no uninstaller"), "{refused}");
    assert!(load(&world.paths).is_empty());
}

#[test]
fn an_uninstall_string_that_points_outside_the_apps_folder_is_never_run() {
    let world = World::new();
    let fake = Fake::new(Mode::OutsideUninstaller, &world);
    // The entry names `/elsewhere/Windows/cmd.exe`; the real uninstaller is in the folder and is the one used.
    let record = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap();
    assert!(fake.calls.borrow().iter().all(|(program, _)| program != Path::new("/elsewhere/Windows/cmd.exe")));
    remove(&APP, &record, &world.paths, &fake).unwrap();
    assert!(fake.calls.borrow().iter().all(|(program, _)| program != Path::new("/elsewhere/Windows/cmd.exe")));
    // A record changed to point outside is refused at removal.
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let record = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap();
    let mut all = load(&world.paths);
    all.get_mut(APP.id).unwrap().uninstaller = Some(PathBuf::from("/elsewhere/Windows/cmd.exe"));
    save(&world.paths, &all).unwrap();
    let refused = remove(&APP, &record, &world.paths, &fake).unwrap_err();
    assert!(refused.contains("not a plain file inside"), "{refused}");
    assert!(fake.calls.borrow().iter().all(|(program, _)| program != Path::new("/elsewhere/Windows/cmd.exe")));
}

#[test]
fn a_package_that_can_only_install_for_everyone_is_refused_with_a_sentence() {
    let world = World::new();
    let fake = Fake::new(Mode::MsiNeedsAdministrator, &world);
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("whole computer") && refused.contains("only for your own account"), "{refused}");
    assert!(load(&world.paths).is_empty());
    let fake = Fake::new(Mode::MsiRegistersNothing, &world);
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("not in your own list of programs") && refused.ends_with("Nothing was kept."), "{refused}");
    assert!(
        fake.calls.borrow().iter().any(|(_, args)| args[0] == "/x" && args[1] == GUID),
        "the install is really taken back, by the package's own product code, not only said to be"
    );
    let fake = Fake::new(Mode::Exit(1603), &world);
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("code 1603"), "{refused}");
}

#[test]
fn the_version_check_of_the_caller_takes_the_install_back_out() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let mut seen = Vec::new();
    let refused = install(&APP, &entry(&nsis_bytes(), Kind::Nsis), &world.file(&nsis_bytes()), &world.paths, &fake, None, &mut |_, version| {
        seen.push(version.map(str::to_string));
        Err("The installed program does not report the selected version.".into())
    })
    .unwrap_err();
    assert_eq!(seen, [Some("1.2.3".to_string())], "the version the program registered");
    assert!(refused.contains("does not report the selected version") && refused.ends_with("Nothing was kept."), "{refused}");
    assert!(!world.folder().join("Demo.exe").exists());
    assert!(load(&world.paths).is_empty());
}

#[test]
fn a_folder_that_is_not_the_launchers_is_not_taken_and_a_second_install_is_refused() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    std::fs::create_dir_all(world.folder()).unwrap();
    std::fs::write(world.folder().join("mine.txt"), b"mine").unwrap();
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("did not put it there"), "{refused}");
    assert_eq!(fake.ran(), 0);
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap();
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("already installed"), "{refused}");
}

#[test]
fn a_hostile_zip_is_refused_before_anything_is_put_in_place() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    for (entries, why) in [
        (vec![("../evil.exe", &b"x"[..]), ("Demo.exe", b"y")], "unsafe path"),
        (vec![("a/b.exe", &b"x"[..]), ("c/d.exe", b"y")], "does not have one program at its root"),
        (vec![("one.exe", &b"x"[..]), ("two.exe", b"y")], "does not have one program at its root"),
        (vec![("readme.txt", &b"x"[..])], "does not have one program at its root"),
        (vec![("Demo.exe", &b"x"[..]), ("demo.EXE", b"y")], "duplicate"),
        (vec![("C:\\evil.exe", &b"x"[..])], "unsafe path"),
    ] {
        let bytes = zip_bytes(&entries);
        let refused = install_with(&world, &bytes, Kind::Zip, &fake).unwrap_err();
        assert!(refused.contains(why), "{why}: {refused}");
        assert!(!world.folder().exists(), "{why}");
        assert!(!world.root.path().join("evil.exe").exists() && !world.paths.data.join("evil.exe").exists());
    }
    // A ZIP with two programs is taken when one is named like the app.
    let bytes = zip_bytes(&[("kopia.exe", b"x"), ("helper.exe", b"y")]);
    assert_eq!(install_with(&world, &bytes, Kind::Zip, &fake).unwrap().path, world.folder().join("kopia.exe"));
}

#[test]
fn a_removal_without_a_record_or_with_another_kind_does_nothing() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let record = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap();
    let mut other = record.clone();
    other.kind = PackageKind::Msi;
    assert!(remove(&APP, &other, &world.paths, &fake).unwrap_err().contains("does not match"));
    let empty = World::new();
    let refused = remove(&APP, &record, &empty.paths, &fake).unwrap_err();
    assert!(refused.contains("no record of a generic install"), "{refused}");
    assert!(world.folder().join("Demo.exe").exists());
}

#[test]
fn an_app_name_that_would_leave_the_apps_folder_is_refused() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let mut app = APP;
    for id in ["..", "a/b", "a\\b", "", "C:evil"] {
        app.id = id;
        let refused =
            install(&app, &entry(&nsis_bytes(), Kind::Nsis), &world.file(&nsis_bytes()), &world.paths, &fake, None, &mut accept_all).unwrap_err();
        assert!(refused.contains("no name the launcher can use for a folder"), "{id:?}: {refused}");
    }
    assert_eq!(fake.ran(), 0);
}

#[test]
fn the_machine_diff_names_what_appeared() {
    let before = MachineState { uninstall_keys: ["A".to_string()].into(), ..Default::default() };
    let after = MachineState {
        uninstall_keys: ["A".to_string(), "B".to_string()].into(),
        folders: ["c:\\programdata\\x".to_string()].into(),
        ..Default::default()
    };
    assert_eq!(machine_changes(&before, &after), ["the machine's list of programs: B", "the folder c:\\programdata\\x"]);
    assert!(machine_changes(&after, &after).is_empty());
    assert!(machine_changes(&after, &before).is_empty(), "things that went away are not writes");
}

#[test]
fn inside_is_a_whole_path_prefix_that_ignores_case_and_refuses_dots() {
    let folder = Path::new("/home/u/apps/demo");
    assert!(inside(folder, Path::new("/home/u/apps/demo/unins000.exe")));
    assert!(inside(folder, Path::new("/HOME/U/Apps/Demo/x/y.exe")));
    assert!(!inside(folder, Path::new("/home/u/apps/demo")), "the folder itself is not inside itself");
    assert!(!inside(folder, Path::new("/home/u/apps/demo2/x.exe")), "a sibling that starts the same is not inside");
    assert!(!inside(folder, Path::new("/home/u/apps/demo/../other/x.exe")));
}

#[test]
fn the_file_is_checked_again_through_the_handle_that_is_held_and_nothing_else_runs() {
    let world = World::new();
    let bytes = nsis_bytes();
    let package = entry(&bytes, Kind::Nsis);
    // a file swapped between the first check and the hold is caught by the second
    let mut staged = stage(&world.file(&bytes), &package, &world.paths, APP.id).unwrap();
    std::fs::write(&staged.file, [&bytes[..bytes.len() - 1], b"X"].concat()).unwrap();
    let refused = staged.finalize("setup.exe", &package).unwrap_err();
    assert!(refused.contains("changed after it was checked") && refused.ends_with("It was not run."), "{refused}");
    assert!(staged.held.is_none());
    // a file that is the same is held, and its name is the final one
    let mut staged = stage(&world.file(&bytes), &package, &world.paths, APP.id).unwrap();
    let final_name = staged.finalize("setup.exe", &package).unwrap();
    assert_eq!(final_name.file_name().unwrap(), "setup.exe");
    assert!(staged.held.is_some());
    // and what the system is asked to run is that file, byte for byte
    let fake = Fake::new(Mode::Good, &world);
    *fake.expected_sha.borrow_mut() = Some(package.sha256.clone());
    install_with(&world, &bytes, Kind::Nsis, &fake).unwrap();
    assert!(fake.ran() >= 1);
}

#[cfg(unix)]
#[test]
fn an_uninstaller_that_is_inside_the_folder_only_through_a_link_is_never_run() {
    use std::os::unix::fs::symlink;
    let world = World::new();
    let outside = world.root.path().join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("unins000.exe"), b"not ours").unwrap();
    let folder = world.folder();
    std::fs::create_dir_all(folder.join("real")).unwrap();
    std::fs::write(folder.join("real").join("unins000.exe"), b"ours").unwrap();
    let entry_for_path = |path: &Path| Registered { uninstall_string: format!("\"{}\" /S", path.display()), ..Registered::default() };
    // a plain file in a real folder is found
    assert!(find_uninstaller(&folder, Some(&entry_for_path(&folder.join("real").join("unins000.exe")))).is_some());
    // a folder that is a link to somewhere else
    symlink(&outside, folder.join("linked")).unwrap();
    let through_folder = folder.join("linked").join("unins000.exe");
    assert!(inside(&folder, &through_folder), "in words it is inside");
    assert!(resolved_inside(&folder, &through_folder).is_none(), "in fact it is not");
    assert!(find_uninstaller(&folder, Some(&entry_for_path(&through_folder))).is_none());
    // a file that is a link to somewhere else
    symlink(outside.join("unins000.exe"), folder.join("real").join("uninstall.exe")).unwrap();
    assert!(resolved_inside(&folder, &folder.join("real").join("uninstall.exe")).is_none());
    // a link in the middle of a deeper path
    std::fs::create_dir_all(folder.join("a")).unwrap();
    symlink(&outside, folder.join("a").join("b")).unwrap();
    assert!(resolved_inside(&folder, &folder.join("a").join("b").join("unins000.exe")).is_none());
    // the app's own folder being a link
    let other = world.root.path().join("other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("unins000.exe"), b"x").unwrap();
    symlink(&other, world.root.path().join("link-folder")).unwrap();
    let link_folder = world.root.path().join("link-folder");
    assert!(resolved_inside(&link_folder, &link_folder.join("unins000.exe")).is_none());
    // running it is refused with the sentence, and nothing starts
    let fake = Fake::new(Mode::Good, &world);
    let refused = uninstall_with(Kind::Nsis, &folder, &through_folder, None, false, &fake).unwrap_err();
    assert!(refused.contains("not a plain file inside"), "{refused}");
    assert_eq!(fake.ran(), 0);
}

#[test]
fn an_uninstaller_that_says_it_is_done_but_leaves_the_app_is_not_called_removed() {
    for (kind, bytes) in [(Kind::Nsis, nsis_bytes()), (Kind::Inno, inno_bytes())] {
        let world = World::new();
        let fake = Fake::new(Mode::Good, &world);
        let record = install_with(&world, &bytes, kind, &fake).unwrap();
        fake.uninstall_does_nothing.set(true);
        let refused = remove(&APP, &record, &world.paths, &fake).unwrap_err();
        assert!(refused.contains("still in") && refused.contains("was not removed"), "{kind:?}: {refused}");
        assert!(world.folder().join("Demo.exe").exists());
        assert!(load(&world.paths).contains_key(APP.id), "the record stays, so it can be tried again");
    }
    // an Inno uninstaller that has not finished when the wait ends: an error that says so, not success
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let mut record = install_with(&world, &inno_bytes(), Kind::Inno, &fake).unwrap();
    std::fs::remove_file(world.folder().join("Demo.exe")).unwrap();
    record.path = world.folder();
    fake.uninstall_does_nothing.set(true);
    let refused = remove(&APP, &record, &world.paths, &fake).unwrap_err();
    assert!(refused.contains("Inno Setup uninstaller did not finish") && refused.contains("partly removed"), "{refused}");
    assert!(load(&world.paths).contains_key(APP.id));
}

#[test]
fn an_msi_whose_product_code_cannot_be_read_is_not_run() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    let mut no_code = artcraft_launcher_core::windows_generic::test_support::msi_with(&[("ProductName", "Demo")], false);
    no_code.extend_from_slice(&[0; 16]);
    let refused = install_with(&world, &no_code, Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("no ProductCode") && refused.ends_with("It was not run."), "{refused}");
    assert_eq!(fake.ran(), 0);
}

#[test]
fn an_msi_that_is_already_in_the_list_of_programs_is_not_installed_over() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    fake.machine.borrow_mut().uninstall_keys.insert(GUID.to_ascii_lowercase());
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("already installed"), "{refused}");
    assert_eq!(fake.ran(), 0);
}

#[test]
fn a_removal_that_fails_is_told_as_that_when_an_install_is_taken_back() {
    let world = World::new();
    let mut fake = Fake::new(Mode::MsiMachineOnly, &world);
    fake.uninstall_code = 1603;
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("could not be taken back") && !refused.ends_with("Nothing was kept."), "{refused}");
    assert!(load(&world.paths).is_empty());
}

#[test]
fn an_msi_is_refused_while_the_always_install_elevated_policy_is_on_and_only_an_msi() {
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    fake.policy_elevates.set(true);
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("AlwaysInstallElevated") && refused.contains("whole computer") && refused.ends_with("did not run it."), "{refused}");
    assert_eq!(fake.ran(), 0, "msiexec was not started");
    assert!(load(&world.paths).is_empty());
    // the policy does not touch what is not Windows Installer's
    assert!(install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).is_ok());
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    fake.policy_elevates.set(true);
    assert!(install_with(&world, &zip_bytes(&[("kopia.exe", b"x")]), Kind::Zip, &fake).is_ok());
    // and with the policy off the same package installs
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    assert!(install_with(&world, &msi_bytes(), Kind::Msi, &fake).is_ok());
}

#[test]
fn a_failed_msi_run_is_taken_back_for_real_before_anything_is_said_about_what_was_kept() {
    // the run fails and nothing is installed: msiexec /x finds no product (1605), which is what "Nothing was kept" rests on
    for mode in [Mode::Exit(1603), Mode::MsiNeedsAdministrator] {
        let world = World::new();
        let fake = Fake::new(mode, &world);
        let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
        assert!(refused.ends_with("Nothing was kept."), "{mode:?}: {refused}");
        assert_eq!(fake.calls.borrow().last().unwrap().1, ["/x", GUID, "/qn", "/norestart"], "{mode:?}: the product code was asked to be removed");
    }
    // the run reports a failure after it installed and registered: the removal takes it out
    let world = World::new();
    let fake = Fake::new(Mode::MsiFailsAfterInstalling, &world);
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("code 1603") && refused.ends_with("Nothing was kept."), "{refused}");
    assert!(fake.entries.borrow().iter().all(|entry| entry.key != GUID) && !fake.msi_folder.exists(), "and it really is gone");
    // the removal fails: the answer says so and names where to look; it does not say nothing was kept
    let world = World::new();
    let mut fake = Fake::new(Mode::MsiFailsAfterInstalling, &world);
    fake.uninstall_code = 1603;
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(
        refused.contains("could not be taken back") && refused.contains("Windows Settings") && !refused.contains("Nothing was kept"),
        "{refused}"
    );
    assert!(fake.entries.borrow().iter().any(|entry| entry.key == GUID), "it is still there, and the answer said so");
}

#[test]
fn a_setup_that_failed_is_taken_back_and_the_answer_says_what_was_checked() {
    // it failed after writing everything and registering: its uninstaller takes it all back, which is then true
    let world = World::new();
    let fake = Fake::new(Mode::SetupFailsAfterInstalling, &world);
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("stopped with code 2") && refused.ends_with("Nothing was kept."), "{refused}");
    assert!(!world.folder().exists() && fake.entries.borrow().iter().all(|entry| entry.key != "demo"));
    // its uninstaller fails: the answer says the uninstaller failed, where the files are and that it is still listed
    let world = World::new();
    let mut fake = Fake::new(Mode::SetupFailsAfterInstalling, &world);
    fake.uninstall_code = 1;
    let refused = install_with(&world, &inno_bytes(), Kind::Inno, &fake).unwrap_err();
    assert!(refused.contains("uninstaller could not take it back") && refused.contains("stopped with code 1"), "{refused}");
    assert!(refused.contains(&world.folder().display().to_string()) && refused.contains("still in your list of programs"), "{refused}");
    assert!(!refused.contains("Nothing was kept"), "{refused}");
    assert!(world.folder().join("Demo.exe").exists());
    // its uninstaller says it is done and leaves things as they were: that is not "Nothing was kept" either
    let world = World::new();
    let fake = Fake::new(Mode::SetupFailsAfterInstalling, &world);
    fake.uninstall_does_nothing.set(true);
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(!refused.contains("Nothing was kept") && refused.contains("still in your list of programs"), "{refused}");
    // a setup that wrote nothing and registered nothing needs no uninstaller, and that is checked too
    let world = World::new();
    let fake = Fake::new(Mode::CannotStart, &world);
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.ends_with("Nothing was kept."), "{refused}");
}

#[test]
fn a_folder_that_cannot_be_read_is_an_error_and_never_empty() {
    let world = World::new();
    assert_eq!(folder_has_files(&world.root.path().join("not-there")), Ok(false), "a folder that is not there is empty");
    let file = world.file(b"x");
    assert!(folder_has_files(&file).is_err(), "a file where a folder should be cannot be read as one");
    let empty = world.root.path().join("empty");
    std::fs::create_dir(&empty).unwrap();
    assert_eq!(folder_has_files(&empty), Ok(false));
    std::fs::write(empty.join("a"), b"a").unwrap();
    assert_eq!(folder_has_files(&empty), Ok(true));
}

#[test]
fn lists_that_cannot_be_read_before_anything_runs_stop_the_install() {
    for (bytes, kind) in [(nsis_bytes(), Kind::Nsis), (inno_bytes(), Kind::Inno), (msi_bytes(), Kind::Msi)] {
        let world = World::new();
        let fake = Fake::new(Mode::Good, &world);
        fake.reads_fail.set(true);
        let refused = install_with(&world, &bytes, kind, &fake).unwrap_err();
        assert!(refused.contains("couldn't read") && refused.ends_with("It was not run."), "{kind:?}: {refused}");
        assert_eq!(fake.ran(), 0, "{kind:?}");
        assert!(!world.folder().exists());
    }
}

#[test]
fn lists_that_cannot_be_read_after_a_run_are_said_and_nothing_is_called_kept_or_gone() {
    // a setup: it ran, the launcher cannot read what it did
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    fake.reads_fail_after_run.set(true);
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    assert!(refused.contains("could not read what the setup did") && refused.contains("access denied"), "{refused}");
    assert!(refused.contains("could not check what is left"), "{refused}");
    assert!(!refused.contains("Nothing was kept"), "{refused}");
    // an MSI: its product is taken out by its own code, and the answer says what could not be read
    let world = World::new();
    let fake = Fake::new(Mode::Good, &world);
    fake.reads_fail_after_run.set(true);
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("taken out") && refused.contains("could not read") && !refused.contains("Nothing was kept"), "{refused}");
    assert!(fake.calls.borrow().iter().any(|(_, args)| args[0] == "/x" && args[1] == GUID));
    // and when the product cannot be taken out either
    let world = World::new();
    let mut fake = Fake::new(Mode::Good, &world);
    fake.uninstall_code = 1603;
    fake.reads_fail_after_run.set(true);
    let refused = install_with(&world, &msi_bytes(), Kind::Msi, &fake).unwrap_err();
    assert!(refused.contains("could not be taken back") && !refused.contains("Nothing was kept"), "{refused}");
}

/// Marks `dir` as changed two days ago, so the startup sweep counts it as an old folder. Only the folder's own
/// stamp matters: adding or removing children afterwards stamps it fresh again, so this runs last.
#[cfg(unix)]
fn backdate(dir: &Path) {
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 24 * 3600);
    std::fs::File::options().read(true).open(dir).unwrap().set_modified(old).unwrap();
}

#[test]
fn the_staged_folder_is_left_for_the_startup_sweep() {
    let world = World::new();
    let bytes = nsis_bytes();
    let package = entry(&bytes, Kind::Nsis);
    let mut staged = stage(&world.file(&bytes), &package, &world.paths, APP.id).unwrap();
    staged.finalize("setup.exe", &package).unwrap();
    assert!(staged.held.is_some(), "the checked file is held while the setup runs");
    // Nothing here removes anything: dropping the staged copy only closes the held handle, and the folder stays
    // for the startup sweep, whatever holds it.
    let dir = staged.dir.clone();
    drop(staged);
    assert!(dir.join("setup.exe").exists(), "the staged folder stays for the startup sweep");
}

#[test]
fn the_startup_sweep_keeps_a_folder_from_today() {
    let world = World::new();
    let staging = world.paths.cache.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    // A setup that ran today, however dead it looks: the sweep never touches it, whatever is in it, because a
    // setup started hours ago may still be running.
    let fresh = staging.join("generic-kopia-123-456");
    std::fs::create_dir(&fresh).unwrap();
    std::fs::write(fresh.join("setup.exe"), b"leftover").unwrap();
    sweep_staging(&world.paths);
    assert!(fresh.join("setup.exe").exists(), "a folder from today stays for a later startup");
}

#[cfg(unix)]
#[test]
fn the_startup_sweep_removes_only_old_generic_folders_inside_staging() {
    let world = World::new();
    let staging = world.paths.cache.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    // A leftover of a setup whose owner is gone: old, and every file opens with no sharing.
    let leftover = staging.join("generic-kopia-123-456");
    std::fs::create_dir(&leftover).unwrap();
    std::fs::write(leftover.join("setup.exe"), b"leftover").unwrap();
    let kept_folder = staging.join("downloads");
    std::fs::create_dir(&kept_folder).unwrap();
    std::fs::write(kept_folder.join("keep.bin"), b"keep").unwrap();
    let kept_file = staging.join("generic-note.txt");
    std::fs::write(&kept_file, b"not a folder").unwrap();
    // A generic-* folder outside staging is not the sweep's: it stays, whatever is in it.
    let outside = world.paths.cache.join("generic-elsewhere");
    std::fs::create_dir(&outside).unwrap();
    backdate(&leftover);
    sweep_staging(&world.paths);
    assert!(!leftover.exists(), "an old leftover generic-* folder is gone");
    assert!(kept_folder.join("keep.bin").exists(), "anything else stays");
    assert!(kept_file.exists(), "a generic-* file is not a folder and stays");
    assert!(outside.exists(), "a generic-* folder outside staging stays");
    // A missing staging folder is nothing to do, not an error.
    let empty = World::new();
    sweep_staging(&empty.paths);
}

/// The `cache` dir as a relative path that still resolves to it, without changing directory: `..` for every
/// part of the current dir past the common root, then the rest of `cache`. Returns `None` past different roots.
#[cfg(unix)]
fn relative_to_here(target: &Path) -> Option<std::path::PathBuf> {
    use std::path::Component;
    let here = std::env::current_dir().ok()?;
    let mut here_parts: Vec<Component> = here.components().collect();
    let mut target_parts: Vec<Component> = target.components().collect();
    while !here_parts.is_empty() && !target_parts.is_empty() && here_parts[0] == target_parts[0] {
        here_parts.remove(0);
        target_parts.remove(0);
    }
    if matches!(here_parts.first(), Some(Component::Prefix(_))) || matches!(target_parts.first(), Some(Component::Prefix(_))) {
        return None;
    }
    let mut relative = std::path::PathBuf::new();
    for _ in &here_parts {
        relative.push("..");
    }
    for part in target_parts {
        if let Component::Normal(name) = part {
            relative.push(name);
        } else {
            return None;
        }
    }
    Some(relative)
}

#[test]
fn the_startup_sweep_needs_the_launcher_own_cache() {
    let world = World::new();
    let staging = world.paths.cache.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    let leftover = staging.join("generic-kopia-789-012");
    std::fs::create_dir(&leftover).unwrap();
    // The launcher always has an absolute cache; a relative one is never swept, even resolving.
    let mut relative = world.paths.clone();
    relative.cache = std::path::PathBuf::from("..").join("no-such-dir-504");
    assert!(!relative.cache.is_absolute());
    assert!(staging_root(&relative.cache).is_none(), "a relative cache is never the launcher's own");
    sweep_staging(&relative);
    assert!(leftover.exists(), "with a relative cache the sweep touches nothing");
    // The real cache resolves to itself with its own staging child.
    let root = staging_root(&world.paths.cache).unwrap();
    assert_eq!(root.1, root.0.join("staging"));
    // A cache dir that resolves but has no staging child, and one that does not even exist.
    for missing in [true, false] {
        let mut elsewhere = world.paths.clone();
        elsewhere.cache = world.root.path().join(if missing { "missing" } else { "bare" });
        if !missing {
            std::fs::create_dir(&elsewhere.cache).unwrap();
        }
        assert!(staging_root(&elsewhere.cache).is_none(), "a cache without its own staging is not swept");
    }
}

#[cfg(unix)]
#[test]
fn the_startup_sweep_needs_an_absolute_cache_even_when_it_resolves() {
    let world = World::new();
    let staging = world.paths.cache.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    let leftover = staging.join("generic-kopia-345-678");
    std::fs::create_dir(&leftover).unwrap();
    // A relative cache that still points at the real one (`..` past the common root): removing the absolute
    // check would resolve and sweep it, so the sweep must refuse it before resolving.
    let Some(relative) = relative_to_here(&world.paths.cache) else {
        return;
    };
    assert!(!relative.is_absolute() && staging_root(&relative).is_none());
    let mut paths = world.paths.clone();
    paths.cache = relative;
    // Old enough to go: only the absolute-cache refusal keeps it.
    std::fs::write(leftover.join("setup.exe"), b"leftover").unwrap();
    backdate(&leftover);
    sweep_staging(&paths);
    assert!(leftover.exists(), "a relative cache is never swept, even resolving");
}

#[cfg(unix)]
#[test]
fn the_startup_sweep_takes_a_read_only_file() {
    let world = World::new();
    let staging = world.paths.cache.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    // A file an old setup left read-only (an ACL from an elevated setup): the sweep opens for reading only, so a
    // read-only file opens fine and never blocks its folder.
    let blocked = staging.join("generic-kopia-135-790");
    std::fs::create_dir(&blocked).unwrap();
    std::fs::write(blocked.join("setup.exe"), b"program").unwrap();
    let mut permissions = std::fs::metadata(blocked.join("setup.exe")).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(blocked.join("setup.exe"), permissions).unwrap();
    backdate(&blocked);
    sweep_staging(&world.paths);
    assert!(!blocked.exists(), "a read-only file does not strand its folder");
}

#[cfg(unix)]
#[test]
fn the_startup_sweep_keeps_a_folder_with_a_file_in_use() {
    let world = World::new();
    let staging = world.paths.cache.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    // A setup running from this old folder right now: one of its files refuses the exclusive open,
    // the same refusal a running setup's file gives on Windows, so the whole folder stays.
    let running = staging.join("generic-kopia-901-234");
    std::fs::create_dir(&running).unwrap();
    std::fs::write(running.join("data.cab"), b"data").unwrap();
    std::fs::write(running.join("setup.exe"), b"program").unwrap();
    let guard = std::fs::OpenOptions::new().read(true).write(true).open(running.join("setup.exe")).unwrap();
    rustix::fs::flock(&guard, rustix::fs::FlockOperation::LockExclusive).unwrap();
    backdate(&running);
    sweep_staging(&world.paths);
    assert!(running.join("setup.exe").exists(), "a folder with a file in use is left whole");
    assert!(running.join("data.cab").exists(), "nothing is taken from it, not even what would go");
    drop(guard);
    // Its owner is gone now: every file opens with no sharing and the old folder goes.
    backdate(&running);
    sweep_staging(&world.paths);
    assert!(!running.exists(), "a folder no setup uses anymore is gone");
}

#[cfg(unix)]
#[test]
fn the_startup_sweep_skips_a_folder_with_a_link_in_it() {
    use std::os::unix::fs::symlink;
    let world = World::new();
    let staging = world.paths.cache.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    let outside = world.root.path().join("outside");
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(outside.join("keep.exe"), b"keep").unwrap();
    // An old folder with free files and a link planted in it, the junction case in the live proof: the reparse
    // point alone refuses the whole folder, which stays with its link and its target untouched.
    let mixed = staging.join("generic-kopia-567-890");
    std::fs::create_dir(&mixed).unwrap();
    std::fs::write(mixed.join("gone.dat"), b"gone").unwrap();
    symlink(outside.join("keep.exe"), mixed.join("link.exe")).unwrap();
    backdate(&mixed);
    sweep_staging(&world.paths);
    assert!(mixed.join("gone.dat").exists(), "a folder with a link in it is left whole");
    assert!(mixed.join("link.exe").is_symlink(), "its link is left alone too");
    assert!(outside.join("keep.exe").exists(), "what the link points to is untouched");
    // With the link gone the folder is an ordinary old leftover again: stamping it old retries the whole folder.
    std::fs::remove_file(mixed.join("link.exe")).unwrap();
    backdate(&mixed);
    sweep_staging(&world.paths);
    assert!(!mixed.exists(), "without its link the folder goes");
    assert!(outside.join("keep.exe").exists(), "what the link pointed to is still untouched");
}

#[cfg(unix)]
#[test]
fn the_startup_sweep_retries_a_half_removed_folder() {
    let world = World::new();
    let staging = world.paths.cache.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    // What a removal stopped halfway leaves: some files, no owner. The next sweep
    // takes the rest instead of stranding it.
    let half = staging.join("generic-kopia-345-678");
    std::fs::create_dir(&half).unwrap();
    std::fs::write(half.join("setup.exe"), b"program").unwrap();
    backdate(&half);
    sweep_staging(&world.paths);
    assert!(!half.exists(), "the retry removes a half-removed folder");
}

#[cfg(unix)]
#[test]
fn removing_a_link_takes_it_by_itself_and_never_follows_it() {
    use std::os::unix::fs::symlink;
    let world = World::new();
    let outside = world.root.path().join("outside");
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(outside.join("keep.txt"), b"keep").unwrap();
    let folder = world.root.path().join("folder");
    std::fs::create_dir(&folder).unwrap();
    symlink(outside.join("keep.txt"), folder.join("link.txt")).unwrap();
    remove_staged_link(&folder.join("link.txt")).unwrap();
    assert!(!folder.join("link.txt").exists() && outside.join("keep.txt").exists(), "the link goes, its target stays");
}

#[test]
fn staging_target_only_names_a_plain_child_of_the_staging_folder() {
    let world = World::new();
    let staging = world.paths.cache.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    let staging_canon = canonical(&staging).unwrap();
    for hostile in ["..", ".", "", "a/b", "a\\b", "/abs", "C:\\win", "generic-..\\x"] {
        assert!(staging_target(&staging_canon, &staging, std::ffi::OsStr::new(hostile)).is_none(), "{hostile:?} is not a child");
    }
    let plain = staging.join("generic-kopia-111-222");
    std::fs::create_dir(&plain).unwrap();
    assert_eq!(staging_target(&staging_canon, &staging, std::ffi::OsStr::new("generic-kopia-111-222")), Some(canonical(&plain).unwrap()));
}

#[cfg(unix)]
#[test]
fn the_startup_sweep_never_follows_links() {
    use std::os::unix::fs::symlink;
    let world = World::new();
    let staging = world.paths.cache.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    let outside = world.root.path().join("outside");
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(outside.join("keep.exe"), b"keep").unwrap();
    symlink(&outside, staging.join("generic-link")).unwrap();
    sweep_staging(&world.paths);
    assert!(staging.join("generic-link").is_symlink(), "a link named generic-* is not followed nor removed");
    assert!(outside.join("keep.exe").exists(), "what the link points to is untouched");
}

#[cfg(unix)]
#[test]
fn a_folder_the_launcher_cannot_read_after_the_uninstaller_is_not_called_empty() {
    use std::os::unix::fs::PermissionsExt;
    let world = World::new();
    let fake = Fake::new(Mode::SetupFailsAfterInstalling, &world);
    fake.locks_folder_on_uninstall.set(true);
    let refused = install_with(&world, &nsis_bytes(), Kind::Nsis, &fake).unwrap_err();
    let _ = std::fs::set_permissions(world.folder(), std::fs::Permissions::from_mode(0o755));
    if std::fs::read_dir(world.folder()).is_ok() && refused.ends_with("Nothing was kept.") {
        // the tests run as a user for whom permissions mean nothing (root): the folder could be read, so the check cannot fail here
        return;
    }
    assert!(refused.contains("could not check what is left") && refused.contains("couldn't read"), "{refused}");
    assert!(!refused.contains("Nothing was kept"), "{refused}");
}
