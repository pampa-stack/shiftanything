//! The `.tar.gz` app folders of `artcraft_launcher_core::archivi_linux` (Linux): the check of what
//! the app needs from the system, the install through `archive_tree`, and how a running copy is found.
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use artcraft_launcher_core::archivi_linux::{ArchiveRecipe, Service, SystemProgram};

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
    let options = Options {
        entries: recipe.limits.entries,
        bytes: recipe.limits.bytes,
        flat: recipe.flat,
        // The re-check right before the swap reads like the running check: the working folder only
        // counts for apps that start through a program from the system.
        busy: Some(if recipe.programs.is_empty() { exe_in_use } else { folder_in_use }),
        entry_from: recipe.entry_from,
        deb_root: recipe.deb_root,
        in_place_update: recipe.allows_in_place_update(),
    };
    archive_tree::install_with(app, file, &recipe.layout, paths, options)
}

/// One `GET` of the service's check path on the loopback port: the status when it is one of the recipe's.
pub fn answers_once(service: &Service) -> Result<u16, String> {
    use std::io::{Read, Write};
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], service.port));
    let Ok(mut stream) = std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(2)) else {
        return Err(format!("nothing listens on port {}", service.port));
    };
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
    let request = format!("GET {} HTTP/1.0\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", service.path, service.port);
    let mut head = [0u8; 64];
    stream.write_all(request.as_bytes()).map_err(|error| format!("port {} doesn't take the request ({error})", service.port))?;
    let read = stream.read(&mut head).unwrap_or(0);
    match status_of(&head[..read]) {
        Some(status) if service.status.contains(&status) => Ok(status),
        Some(status) => Err(format!("port {} answers {status}, not one of {:?}", service.port, service.status)),
        None => Err(format!("port {} does not answer with HTTP", service.port)),
    }
}

/// The status code of an HTTP response's first line (`HTTP/1.1 200 OK`).
fn status_of(head: &[u8]) -> Option<u16> {
    let line = std::str::from_utf8(head).ok()?.lines().next()?;
    let mut parts = line.split(' ');
    parts.next().filter(|version| version.starts_with("HTTP/"))?;
    parts.next()?.parse().ok()
}

/// The folder of an installed app of this module, from the entry it starts from; `None` for any other app, and for
/// a copy of the same app that isn't this module's (an AppImage, whose file is not the recipe's start file and sits
/// in a folder shared with other apps).
pub fn app_folder(app: &CraftApp, entry: &Path) -> Option<PathBuf> {
    let recipe = artcraft_launcher_core::archivi_linux::recipe_of(app.id, app.repo)?;
    recipe_folder(recipe, entry)
}

pub(super) fn recipe_folder(recipe: &ArchiveRecipe, entry: &Path) -> Option<PathBuf> {
    let start = Path::new(recipe.layout.entry);
    if !entry.ends_with(start) {
        return None;
    }
    let folder = entry.ancestors().nth(start.components().count())?;
    (folder.file_name()? == recipe.id).then(|| folder.to_path_buf())
}

/// Makes the recipe's user folders that don't exist yet, inside `folder`, before a program without a window starts: some
/// programs (Velociraptor) refuse a data folder that isn't there. One component at a time and never through a link: each
/// step is looked at with `symlink_metadata`, and a link or a file where a folder is expected (in the middle or at the
/// end) is refused, because the service would otherwise write outside the app folder.
pub fn make_user_folders(folder: &Path, layout: &artcraft_launcher_core::pending::ArchiveLayout) -> Result<(), String> {
    for user in layout.user_folders {
        let relative = Path::new(user.path);
        if relative.as_os_str().is_empty() || !relative.components().all(|part| matches!(part, std::path::Component::Normal(_))) {
            return Err("the recipe names a path outside the app folder".into());
        }
        let mut here = folder.to_path_buf();
        for part in relative.components() {
            here.push(part);
            match std::fs::symlink_metadata(&here) {
                Ok(meta) if meta.is_dir() => {}
                Ok(_) => return Err(format!("{} is a link or a file, not a folder: refusing to start from it", here.display())),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    std::fs::create_dir(&here).map_err(|e| format!("couldn't create {} ({e})", here.display()))?;
                }
                Err(error) => return Err(format!("couldn't look at {} ({error})", here.display())),
            }
        }
    }
    Ok(())
}

/// The keys of a program without a window, as `(variable, value)` pairs for its environment. A key that isn't there yet is made
/// now: random bytes from the system, written as hexadecimal text to a new file with mode 0o600 (never to a log, an argument
/// or a report). One that is there is read back, if it is a plain file of the right shape; a link, another kind of file or a
/// wrong content is an error, and the file is never overwritten, so data written under it stays readable.
pub fn secret_values(folder: &Path, recipe: &ArchiveRecipe) -> Result<Vec<(&'static str, String)>, String> {
    use std::io::{Read, Write};
    use std::os::unix::fs::OpenOptionsExt;
    let mut values = Vec::new();
    for secret in recipe.secrets {
        if let Some(why) = secret.problem(recipe) {
            return Err(why);
        }
        let path = folder.join(secret.file);
        let parent = path.parent().ok_or("the key has no folder")?;
        if !std::fs::symlink_metadata(parent).is_ok_and(|meta| meta.is_dir()) {
            return Err(format!("{} isn't a folder of the app", parent.display()));
        }
        let wanted = secret.bytes * 2;
        match std::fs::symlink_metadata(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let mut random = vec![0u8; secret.bytes];
                std::fs::File::open("/dev/urandom")
                    .and_then(|mut source| source.read_exact(&mut random))
                    .map_err(|e| format!("couldn't get random bytes ({e})"))?;
                let text: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
                let mut file = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .mode(0o600)
                    .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32)
                    .open(&path)
                    .map_err(|e| format!("couldn't make the key file ({e})"))?;
                file.write_all(text.as_bytes()).map_err(|e| format!("couldn't write the key file ({e})"))?;
                values.push((secret.env, text));
            }
            Err(error) => return Err(format!("couldn't look at the key file ({error})")),
            Ok(meta) if !meta.is_file() => return Err("the key file is a link or not a plain file: it isn't used".into()),
            Ok(_) => {
                let mut file = std::fs::OpenOptions::new()
                    .read(true)
                    .custom_flags((rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32)
                    .open(&path)
                    .map_err(|e| format!("couldn't read the key file ({e})"))?;
                if !file.metadata().is_ok_and(|meta| meta.is_file()) {
                    return Err("the key file is a link or not a plain file: it isn't used".into());
                }
                // Group and others get nothing from it, whatever the file had.
                file.set_permissions(std::fs::Permissions::from_mode(0o600)).map_err(|e| format!("couldn't protect the key file ({e})"))?;
                let mut text = String::new();
                (&mut file).take(wanted as u64 + 1).read_to_string(&mut text).map_err(|e| format!("couldn't read the key file ({e})"))?;
                if text.len() != wanted || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                    return Err("the key file doesn't hold the key the launcher made: it isn't used, and nothing is overwritten".into());
                }
                values.push((secret.env, text));
            }
        }
    }
    Ok(values)
}

/// Whether a process of this machine runs from `folder`: its program is inside it, or its working
/// folder is (a `java` or `python` started by the app's script has neither the entry nor the folder
/// in its command line). Read from `/proc`; a process that can't be read counts as not running.
pub fn folder_in_use(folder: &Path) -> bool {
    exe_in_use(folder) || workdir_in_use(folder)
}

/// Whether a process of this machine runs with its program inside `folder`.
pub fn exe_in_use(folder: &Path) -> bool {
    running_with(folder, "exe")
}

/// Whether a process of this machine works inside `folder`: its working folder is inside it. A
/// terminal left open inside the folder counts too, so this is only asked for apps that start
/// through a program from the system (see [`super::is_app_running`]).
fn workdir_in_use(folder: &Path) -> bool {
    running_with(folder, "cwd")
}

fn running_with(folder: &Path, what: &str) -> bool {
    let Ok(processes) = std::fs::read_dir("/proc") else {
        return false;
    };
    processes
        .flatten()
        .filter(|entry| entry.file_name().to_str().is_some_and(|name| name.bytes().all(|b| b.is_ascii_digit())))
        .any(|entry| std::fs::read_link(entry.path().join(what)).is_ok_and(|target| target.starts_with(folder)))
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
        service: None,
        secrets: &[],
        entry_from: None,
        deb_root: None,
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

    #[test]
    fn a_service_is_open_only_when_it_answers_with_one_of_its_statuses() {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten().take(3) {
                let mut stream = stream;
                let mut buffer = [0u8; 512];
                let n = stream.read(&mut buffer).unwrap_or(0);
                let wanted = String::from_utf8_lossy(&buffer[..n]).contains("GET /healthz ");
                let _ = stream.write_all(if wanted { b"HTTP/1.1 200 OK\r\n\r\nok" } else { b"HTTP/1.1 503 Down\r\n\r\n" });
            }
        });
        let healthy = Service { args: &[], env: &[], port, path: "/healthz", status: &[200] };
        let wrong_status = Service { args: &[], env: &[], port, path: "/other", status: &[200, 302] };
        assert_eq!(answers_once(&healthy), Ok(200));
        assert!(answers_once(&wrong_status).unwrap_err().contains("503"));
        let closed = Service { args: &[], env: &[], port: 1, path: "/", status: &[200] };
        assert!(answers_once(&closed).is_err());
    }

    #[test]
    fn a_status_line_is_read_only_from_an_http_answer() {
        assert_eq!(status_of(b"HTTP/1.1 302 Found\r\n"), Some(302));
        assert_eq!(status_of(b"SSH-2.0-OpenSSH\r\n"), None);
        assert_eq!(status_of(b""), None);
    }

    #[test]
    fn the_users_folders_are_made_one_step_at_a_time_and_never_through_a_link() {
        use artcraft_launcher_core::pending::UserFolder;
        let layout = |path: &'static str| ArchiveLayout {
            entry: "run",
            keep: &[],
            user_folders: Box::leak(Box::new([UserFolder { path, shipped: &[] }])),
            libraries: &[],
            plain_path_only: false,
        };
        let root = tempfile::tempdir().unwrap();
        let outside = root.path().join("outside");
        std::fs::create_dir(&outside).unwrap();
        let fresh = |name: &str| {
            let folder = root.path().join(name);
            std::fs::create_dir(&folder).unwrap();
            folder
        };
        // Missing folders are made, nested ones too, and what the user put in stays.
        let folder = fresh("app");
        make_user_folders(&folder, &layout("data/deep")).unwrap();
        assert!(folder.join("data/deep").is_dir());
        std::fs::write(folder.join("data/deep/mine"), "x").unwrap();
        make_user_folders(&folder, &layout("data/deep")).unwrap();
        assert_eq!(std::fs::read_to_string(folder.join("data/deep/mine")).unwrap(), "x");
        // A link in the middle: nothing is made through it.
        let middle = fresh("middle");
        std::os::unix::fs::symlink(&outside, middle.join("data")).unwrap();
        assert!(make_user_folders(&middle, &layout("data/deep")).is_err());
        // A link at the end, to a folder outside or to a folder inside, is refused too.
        let last = fresh("last");
        std::os::unix::fs::symlink(&outside, last.join("data")).unwrap();
        assert!(make_user_folders(&last, &layout("data")).is_err());
        std::fs::create_dir(last.join("real")).unwrap();
        std::fs::remove_file(last.join("data")).unwrap();
        std::os::unix::fs::symlink(last.join("real"), last.join("data")).unwrap();
        assert!(make_user_folders(&last, &layout("data")).is_err());
        // A dangling link and a plain file are refused as well.
        let odd = fresh("odd");
        std::os::unix::fs::symlink(root.path().join("nowhere"), odd.join("data")).unwrap();
        assert!(make_user_folders(&odd, &layout("data")).is_err());
        std::fs::write(odd.join("file"), "x").unwrap();
        assert!(make_user_folders(&odd, &layout("file")).is_err());
        // An absolute path is refused (it would make a folder wherever it says), and nothing is made there.
        let absolute = root.path().join("absolute-target");
        let absolute_path: &'static str = Box::leak(absolute.to_string_lossy().into_owned().into_boxed_str());
        let from = fresh("from");
        assert!(make_user_folders(&from, &layout(absolute_path)).is_err());
        assert!(!absolute.exists());
        assert_eq!(std::fs::read_dir(&from).unwrap().count(), 0);
        // The recipe can't climb out, and nothing outside was touched by any of this.
        assert!(make_user_folders(&folder, &layout("../escape")).is_err());
        assert!(!root.path().join("escape").exists());
        assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
    }

    static KEEPS_A_KEY: ArchiveRecipe = ArchiveRecipe {
        id: "demo",
        repo: "someone/demo",
        layout: ArchiveLayout {
            entry: "run",
            keep: &[],
            user_folders: &[artcraft_launcher_core::pending::UserFolder { path: "data", shipped: &[] }],
            libraries: &[],
            plain_path_only: false,
        },
        icon: None,
        categories: "Utility;",
        wm_class: None,
        programs: &[],
        limits: Limits { entries: 10, bytes: 10 },
        flat: true,
        service: Some(Service { args: &["--quiet"], env: &[("DEMO_HOST", "127.0.0.1")], port: 4000, path: "/", status: &[200] }),
        secrets: &[artcraft_launcher_core::archivi_linux::Secret { env: "DEMO_KEY", file: "data/.key", bytes: 32 }],
        entry_from: None,
        deb_root: None,
        receipts: &[Receipt { tag: "v1.0.0", name: "demo", size: 1, sha256: "" }],
    };

    #[test]
    fn a_key_is_made_once_kept_with_mode_0600_and_reused() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("app");
        std::fs::create_dir(&folder).unwrap();
        make_user_folders(&folder, &KEEPS_A_KEY.layout).unwrap();
        let first = secret_values(&folder, &KEEPS_A_KEY).unwrap();
        assert_eq!(first.len(), 1);
        let (name, value) = &first[0];
        assert_eq!(*name, "DEMO_KEY");
        assert_eq!(value.len(), 64);
        assert!(value.bytes().all(|byte| byte.is_ascii_hexdigit()));
        let file = folder.join("data/.key");
        assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), *value);
        // The same key at the next start (an update keeps `data/`), even if the file was made too open meanwhile; and another
        // installation gets another key.
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(secret_values(&folder, &KEEPS_A_KEY).unwrap(), first);
        assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600, "tightened");
        let other = root.path().join("other");
        std::fs::create_dir(&other).unwrap();
        make_user_folders(&other, &KEEPS_A_KEY.layout).unwrap();
        assert_ne!(secret_values(&other, &KEEPS_A_KEY).unwrap()[0].1, *value);
        // The key is not among the recipe's arguments or fixed variables.
        let service = KEEPS_A_KEY.service.as_ref().unwrap();
        assert!(service.args.iter().all(|arg| !arg.contains(value.as_str())) && service.env.iter().all(|(_, set)| !set.contains(value.as_str())));
    }

    #[test]
    fn the_key_follows_the_data_a_removal_that_leaves_the_data_leaves_the_key_and_a_reinstall_finds_it() {
        let recipe = artcraft_launcher_core::archivi_linux::recipe_of("pocket-id", "pocket-id/pocket-id").unwrap();
        let app = artcraft_launcher_core::CraftApp::by_id("pocket-id").unwrap();
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(root.path());
        let folder = paths.apps().join(app.id);
        let install = || {
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join(recipe.layout.entry), b"program").unwrap();
            make_user_folders(&folder, &recipe.layout).unwrap();
        };
        install();
        let first = secret_values(&folder, recipe).unwrap();
        let file = folder.join(recipe.secrets[0].file);
        std::fs::write(folder.join("data/pocket-id.db"), "the user's data").unwrap();
        // The removal takes the program and leaves `data/`, key included.
        archive_tree::remove(app, &recipe.layout, &paths).unwrap();
        assert!(!folder.join(recipe.layout.entry).exists());
        assert!(file.is_file(), "the key stays with the data");
        // The reinstall finds the same key, still readable only by its owner.
        install();
        assert_eq!(secret_values(&folder, recipe).unwrap(), first);
        assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(std::fs::read_to_string(folder.join("data/pocket-id.db")).unwrap(), "the user's data");
        // Only when the data goes does the key go: a new installation gets a new key.
        std::fs::remove_dir_all(folder.join("data")).unwrap();
        make_user_folders(&folder, &recipe.layout).unwrap();
        assert_ne!(secret_values(&folder, recipe).unwrap(), first);
    }

    #[test]
    fn a_key_file_that_is_a_link_or_not_a_key_is_refused_and_nothing_is_overwritten_or_followed() {
        let root = tempfile::tempdir().unwrap();
        let outside = root.path().join("outside.txt");
        std::fs::write(&outside, "keep me").unwrap();
        let fresh = |name: &str| {
            let folder = root.path().join(name);
            std::fs::create_dir(&folder).unwrap();
            make_user_folders(&folder, &KEEPS_A_KEY.layout).unwrap();
            folder
        };
        let linked = fresh("linked");
        std::os::unix::fs::symlink(&outside, linked.join("data/.key")).unwrap();
        assert!(secret_values(&linked, &KEEPS_A_KEY).is_err());
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "keep me");
        let wrong = fresh("wrong");
        std::fs::write(wrong.join("data/.key"), "short").unwrap();
        assert!(secret_values(&wrong, &KEEPS_A_KEY).is_err());
        assert_eq!(std::fs::read_to_string(wrong.join("data/.key")).unwrap(), "short", "a file that isn't ours is never overwritten");
        let folder_instead = fresh("folder");
        std::fs::create_dir(folder_instead.join("data/.key")).unwrap();
        assert!(secret_values(&folder_instead, &KEEPS_A_KEY).is_err());
        // The folder of the key is a link: refused, and nothing is made through it.
        let moved = root.path().join("moved");
        std::fs::create_dir(&moved).unwrap();
        let through = root.path().join("through");
        std::fs::create_dir(&through).unwrap();
        std::os::unix::fs::symlink(&moved, through.join("data")).unwrap();
        assert!(secret_values(&through, &KEEPS_A_KEY).is_err());
        assert_eq!(std::fs::read_dir(&moved).unwrap().count(), 0);
    }
}
