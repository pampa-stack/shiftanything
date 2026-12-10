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
    Package { tag: "v1.2.3".into(), file: "demo-setup.exe".into(), sha256: sha(bytes), size: bytes.len() as u64, kind: kind.into() }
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
    /// The SHA-256 every package given to a program must have when it is run.
    expected_sha: RefCell<Option<String>>,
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
            staging_hint: RefCell::new(world.paths.cache.join("staging")),
        }
    }

    fn ran(&self) -> usize {
        self.calls.borrow().len()
    }

    fn args_of_first(&self) -> Vec<String> {
        self.calls.borrow()[0].1.clone()
    }

    fn setup(&self, args: &[String]) -> Result<i32, String> {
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

    fn user_entries(&self) -> Result<Vec<Registered>, String> {
        if self.reads_fail.get() {
            return Err("couldn't read your list of programs (access denied)".into());
        }
        Ok(self.entries.borrow().clone())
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
    let args = fake.args_of_first();
    assert!(args.contains(&"/S".to_string()) && args.contains(&"/currentuser".to_string()));
    assert_eq!(args.last().unwrap(), &format!("/D={}", world.folder().display()), "/D= is last");
    assert_eq!(record.kind, PackageKind::SetupExe);
    assert_eq!(record.path, world.folder().join("Demo.exe"), "the program the entry's icon names");
    assert_eq!(record.version, "1.2.3");
    assert_eq!(record.dirs, vec![world.folder()]);
    assert_eq!(left_in_staging(&world), 0, "the staged copy is gone");
    assert!(load(&world.paths).contains_key(APP.id));
    remove(&APP, &record, &world.paths, &fake).unwrap();
    let calls = fake.calls.borrow();
    let (program, args) = calls.last().unwrap();
    assert_eq!(program, &world.folder().join("Uninstall Demo.exe"), "the registered uninstaller, inside the app's folder");
    assert_eq!(args, &["/S".to_string(), format!("_?={}", world.folder().display())]);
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
    assert_eq!(left_in_staging(&world), 0);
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
    let before = MachineState { uninstall_keys: ["A".to_string()].into(), folders: BTreeSet::new() };
    let after = MachineState { uninstall_keys: ["A".to_string(), "B".to_string()].into(), folders: ["c:\\programdata\\x".to_string()].into() };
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
    let refused = uninstall_with(Kind::Nsis, &folder, &through_folder, None, &fake).unwrap_err();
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
fn the_staged_folder_is_removed_after_its_handles_are_closed() {
    let world = World::new();
    let bytes = nsis_bytes();
    let package = entry(&bytes, Kind::Nsis);
    let mut staged = stage(&world.file(&bytes), &package, &world.paths, APP.id).unwrap();
    staged.finalize("setup.exe", &package).unwrap();
    assert!(staged.held.is_some(), "the checked file is held while the setup runs");
    // The handle goes first (our own would trip the gate), then the real removal runs.
    staged.remove_dir();
    assert!(staged.held.is_none(), "the handle is closed by the removal");
    assert!(!staged.dir.exists(), "the staged folder is gone");
}

#[cfg(unix)]
#[test]
fn remove_dir_takes_nothing_while_a_file_is_in_use() {
    let world = World::new();
    let bytes = nsis_bytes();
    let package = entry(&bytes, Kind::Nsis);
    let mut staged = stage(&world.file(&bytes), &package, &world.paths, APP.id).unwrap();
    staged.finalize("setup.exe", &package).unwrap();
    // A setup still running from the staged file, like the stay program in the live proof: the owner's removal
    // runs the sweep's same check first and takes nothing, not even the files nobody holds.
    std::fs::write(staged.dir.join("data.cab"), b"data").unwrap();
    let guard = std::fs::OpenOptions::new().read(true).write(true).open(staged.dir.join("setup.exe")).unwrap();
    rustix::fs::flock(&guard, rustix::fs::FlockOperation::LockExclusive).unwrap();
    staged.remove_dir();
    assert!(staged.dir.join("data.cab").exists(), "nothing is taken while a file is in use");
    assert!(staged.dir.join("setup.exe").exists(), "not even the file that is free until the owner is gone");
    drop(guard);
    // Its owner is gone now: the same call retries the whole folder and takes it.
    staged.remove_dir();
    assert!(!staged.dir.exists(), "the retry removes the folder");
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
fn the_startup_sweep_leaves_a_file_it_cannot_open() {
    let world = World::new();
    let staging = world.paths.cache.join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    // A file an old setup left unreadable for writing (an ACL from an elevated setup): any refusal of the
    // exclusive open, denial included, counts the whole folder as in use, so the folder stays for the next startup.
    let blocked = staging.join("generic-kopia-135-790");
    std::fs::create_dir(&blocked).unwrap();
    std::fs::write(blocked.join("setup.exe"), b"program").unwrap();
    let mut permissions = std::fs::metadata(blocked.join("setup.exe")).unwrap().permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(blocked.join("setup.exe"), permissions).unwrap();
    if std::fs::OpenOptions::new().read(true).write(true).open(blocked.join("setup.exe")).is_ok() {
        return; // running as root: no permission refuses nothing here, so there is nothing to prove.
    }
    backdate(&blocked);
    sweep_staging(&world.paths);
    assert!(blocked.join("setup.exe").exists(), "a file no open takes is left for the next startup");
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
