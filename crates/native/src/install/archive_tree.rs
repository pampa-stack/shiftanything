//! A self-contained app folder shipped as a reviewed `.tar.xz`, `.tar.gz` or `.zip` (Linux).
//!
//! A `.tar.xz` is decompressed by the system `xz`, a `.tar.gz` by `flate2`; both are read by the
//! `tar` crate. A `.zip` is read by the `zip` crate, which the launcher already uses elsewhere. The format is read from the file's first bytes, not
//! from its name. Only reviewed archives reach it: Umi-OCR
//! ([`PackageKind::TarXz`](artcraft_launcher_core::PackageKind), `artcraft_launcher_core::pending`)
//! and the apps of `artcraft_launcher_core::archivi_linux` (`PackageKind::TarGzFolder`).
use std::ffi::OsStr;
use std::io::Read;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;

use artcraft_launcher_core::pending::{ArchiveLayout, SystemLibrary};

use super::{CraftApp, Paths, SYSTEM_BIN_DIRS, find_in, single_top_folder, swap_into_place};

/// Bounds against decompression bombs (CWE-409); the reviewed Umi-OCR archive has 6,007 entries
/// and 1.1 GB.
const MAX_ENTRIES: usize = 50_000;
const MAX_UNPACKED_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// What may follow the end of the tar stream before the launcher stops reading. `tar` stops at the
/// first all-zero block, so only padding is left: 1,049 bytes in the reviewed Umi-OCR 2.1.5 archive,
/// at most 10 KiB for GNU tar's default blocking. Without a limit a hostile archive could ask for
/// zeros until the disk or the time ran out.
const MAX_TRAILING_BYTES: u64 = 1024 * 1024;
/// How deep a folder the user added is followed when it is carried into an update.
const MAX_CARRY_DEPTH: usize = 128;

/// What an archive may unpack to, and whether it has a folder around its files.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// Most entries the archive may hold.
    pub entries: usize,
    /// Most bytes of file content it may unpack to.
    pub bytes: u64,
    /// The files sit at the top of the archive, with no folder around them.
    pub flat: bool,
    /// Asked with the installed folder right before it is replaced: whether the app is running by then (a download
    /// of 1 GB takes minutes, long enough for the person to start it). `None` for an app nobody can start meanwhile.
    pub busy: Option<fn(&Path) -> bool>,
    /// The program has the version in its file name: the one file at the top that matches is installed as the layout's entry.
    pub entry_from: Option<artcraft_launcher_core::archivi_linux::EntryFrom>,
    /// The download is a Debian package: only this folder of its `data.tar` (`usr/share/grafana`) is unpacked, and it becomes the app folder.
    pub deb_root: Option<&'static str>,
    /// Whether a reviewed data policy allows this archive to replace an installed folder.
    pub in_place_update: bool,
}

impl Options {
    /// What the reviewed Umi-OCR archive needs.
    pub const DEFAULT: Self =
        Self { entries: MAX_ENTRIES, bytes: MAX_UNPACKED_BYTES, flat: false, busy: None, entry_from: None, deb_root: None, in_place_update: true };
}

/// Folders the dynamic loader searches on Debian and Ubuntu (multiarch), Fedora and openSUSE
/// (`lib64`) and Arch (`lib`). Some of them hold 32-bit libraries on some systems, so a file
/// counts only when it is a 64-bit x86 library ([`x86_64_library`]).
const LIBRARY_DIRS: [&str; 7] = ["/usr/lib/x86_64-linux-gnu", "/lib/x86_64-linux-gnu", "/usr/lib64", "/lib64", "/usr/lib", "/lib", "/usr/local/lib"];

/// Refuses, before anything is downloaded, an install whose app couldn't start here: a library it
/// loads from the system is missing, or its folder's path is one its entry can't start from.
pub fn check_system(app: &CraftApp, layout: &ArchiveLayout, paths: &Paths) -> Result<(), String> {
    let folder = paths.apps().join(app.id);
    if layout.plain_path_only && !plain_text_path(&folder) {
        return Err(format!(
            "{} can't start from {}: its start script needs a folder path without spaces. Set XDG_DATA_HOME to a folder without spaces, then try again.",
            app.name,
            folder.display()
        ));
    }
    let dirs: Vec<&Path> = LIBRARY_DIRS.iter().map(Path::new).collect();
    let missing = missing_libraries(layout, &dirs);
    if missing.is_empty() {
        return Ok(());
    }
    let files: Vec<&str> = missing.iter().map(|library| library.file).collect();
    let packages: Vec<&str> = missing.iter().map(|library| library.debian_package).collect();
    Err(format!(
        "{} needs system libraries that aren't installed: {}. On Ubuntu or Debian install them with: sudo apt install {}",
        app.name,
        files.join(", "),
        packages.join(" ")
    ))
}

/// The libraries of `layout` that none of `dirs` holds as a 64-bit x86 library.
fn missing_libraries<'a>(layout: &'a ArchiveLayout, dirs: &[&Path]) -> Vec<&'a SystemLibrary> {
    layout.libraries.iter().filter(|library| !dirs.iter().any(|dir| x86_64_library(&dir.join(library.file)))).collect()
}

/// Whether `path` (or what it links to) is an ELF file for 64-bit little-endian x86: the only
/// kind the app's own 64-bit libraries can load.
fn x86_64_library(path: &Path) -> bool {
    let mut header = [0u8; 20];
    std::fs::File::open(path).and_then(|mut file| file.read_exact(&mut header)).is_ok()
        && header[..4] == *b"\x7fELF"
        && header[4] == 2
        && header[5] == 1
        && u16::from_le_bytes([header[18], header[19]]) == 0x3e
}

/// Whether an unquoted shell expansion keeps `path` one word: no whitespace and no glob character.
fn plain_text_path(path: &Path) -> bool {
    path.to_str().is_some_and(|text| !text.chars().any(|c| c.is_whitespace() || matches!(c, '*' | '?' | '[')))
}

/// Whether the symbolic link `name`, pointing at `target`, stays inside the app folder by its text
/// alone: the archive's single top folder, or the whole archive when it is `flat`. Absolute targets,
/// and any `..` that climbs above that folder, are refused. This is only a first sieve on the spelling:
/// links in a chain are decided on the disk once everything is unpacked ([`link_target_stays_inside`]),
/// because one link can reach outside through another while each text stays inside (`dir/a -> ..`
/// together with `b -> dir/a/../..`).
fn link_stays_inside(name: &Path, target: &Path, flat: bool) -> bool {
    let mut here: Vec<&OsStr> = Vec::new();
    for part in name.parent().into_iter().flat_map(Path::components) {
        match part {
            Component::Normal(part) => here.push(part),
            _ => return false,
        }
    }
    // The folder every link of the archive has to stay in: the first component of its own name.
    let root = if flat { 0 } else { 1 };
    if !flat && name.components().count() < 2 {
        return false;
    }
    for part in target.components() {
        match part {
            Component::Normal(part) => here.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                if here.len() <= root {
                    return false;
                }
                here.pop();
            }
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    here.len() >= root
}

/// Whether no piece of `output` at or below `staging` is a link on the disk: the filesystem
/// decides, never a comparison of names, so chains and platform spellings cannot slip through.
fn no_link_on_disk(staging: &Path, output: &Path) -> bool {
    let Ok(relative) = output.strip_prefix(staging) else { return false };
    let mut prefix = staging.to_path_buf();
    for part in relative.components() {
        prefix.push(part);
        if std::fs::symlink_metadata(&prefix).is_ok_and(|meta| meta.is_symlink()) {
            return false;
        }
    }
    true
}

/// Whether `target` (as written in a link sitting in `parent`) stays inside `root` once the
/// filesystem resolves it. A chain is decided by the links already on the disk: `b -> dir/a/../..`
/// only escapes once `a` exists, and no spelling of the target can show that. The tail past the
/// longest part already on the disk cannot hold a link (it is not there), so it is only spelling.
fn link_target_stays_inside(root: &Path, parent: &Path, target: &Path) -> bool {
    let joined = if target.is_absolute() { target.to_path_buf() } else { parent.join(target) };
    let Ok(home) = root.canonicalize() else { return false };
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
        if *name == OsStr::new(".") {
            continue;
        }
        resolved.push(name);
    }
    resolved.starts_with(&home)
}

fn plain_relative(path: &Path) -> bool {
    path.components().all(|part| matches!(part, Component::Normal(_)))
}

/// Unpacks `file` into `<apps>/<app>` and returns the entry the app starts from. An update
/// replaces the folder in one step and carries the user's data (the layout's settings files and
/// the entries the user added to its folders) into the new copy; a failure at any point leaves the
/// installed copy as it was.
pub fn install(app: &CraftApp, file: &Path, layout: &ArchiveLayout, paths: &Paths) -> Result<PathBuf, String> {
    install_with(app, file, layout, paths, Options::DEFAULT)
}

/// [`install`] with the limits and the shape of one reviewed archive.
pub fn install_with(app: &CraftApp, file: &Path, layout: &ArchiveLayout, paths: &Paths, options: Options) -> Result<PathBuf, String> {
    check_layout(layout)?;
    let apps = paths.apps();
    std::fs::create_dir_all(&apps).map_err(|e| format!("couldn't create {} ({e})", apps.display()))?;
    // Beside the destination, so the final rename never crosses a filesystem.
    let staged = apps.join(format!(".{}.new", app.id));
    let result = stage(file, &staged, layout, options).and_then(|top| {
        let dest = apps.join(app.id);
        if options.busy.is_some_and(|busy| busy(&dest)) {
            return Err(format!("{} is running. Quit it, then try again.", app.name));
        }
        if options.in_place_update {
            carry_user_data(&dest, &top, layout)?;
            swap_into_place(&top, &dest)?;
        } else {
            match std::fs::symlink_metadata(&dest) {
                Ok(_) => return Err(format!("{} needs an app-specific update recipe to preserve local settings.", app.name)),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(format!("couldn't inspect {} ({error})", dest.display())),
            }
            // A plain rename also refuses to replace a nonempty directory that appeared since the check.
            std::fs::rename(&top, &dest).map_err(|error| format!("couldn't put {} in place ({error})", dest.display()))?;
        }
        Ok(dest.join(layout.entry))
    });
    let _ = std::fs::remove_dir_all(&staged);
    result
}

fn stage(file: &Path, staged: &Path, layout: &ArchiveLayout, options: Options) -> Result<PathBuf, String> {
    let _ = std::fs::remove_dir_all(staged);
    // Whatever an earlier try left there would be merged into the new copy (an archive with no folder around it unpacks into it).
    if staged.exists() {
        return Err(format!("couldn't clear {}, left by an earlier try", staged.display()));
    }
    std::fs::create_dir_all(staged).map_err(|e| format!("couldn't create {} ({e})", staged.display()))?;
    // Explicitly the owner's only, whatever the umask: an archive with no folder around its files (`flat`) unpacks straight
    // into it, and it becomes the app's folder.
    std::fs::set_permissions(staged, std::fs::Permissions::from_mode(0o700)).map_err(|e| format!("couldn't prepare {} ({e})", staged.display()))?;
    unpack(file, staged, layout.entry, options)?;
    if let Some(root) = options.deb_root {
        relocate_deb_root(staged, root)?;
    }
    if let Some(from) = options.entry_from {
        if !options.flat {
            return Err("the download isn't a single app folder".into());
        }
        rename_entry(staged, from, layout.entry)?;
    }
    let top = if options.flat {
        staged.to_path_buf()
    } else {
        let top = single_top_folder(staged)?;
        if top == staged {
            return Err("the download isn't a single app folder".into());
        }
        top
    };
    let entry = top.join(layout.entry);
    // Every part of the path to the program is looked at, not only the last: a folder that is a link (`bin -> ../..`) would let
    // the chmod below, and the start of the app, reach outside the app folder.
    let mut here = top.clone();
    for part in Path::new(layout.entry).components() {
        here.push(part);
        if std::fs::symlink_metadata(&here).is_ok_and(|meta| meta.file_type().is_symlink()) {
            return Err("the download doesn't contain the app".into());
        }
    }
    if !std::fs::symlink_metadata(&entry).is_ok_and(|meta| meta.file_type().is_file()) {
        return Err("the download doesn't contain the app".into());
    }
    // A regular file inside our own staging folder, so the chmod cannot reach anything else.
    std::fs::set_permissions(&entry, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("couldn't make the app runnable ({e})"))?; // NOSONAR
    close_to_others(&top)?;
    Ok(top)
}

/// Takes group and other write away from every folder and file of the unpacked app (links are left as they are): an archive
/// may carry `0o777` folders or `0o666` files, and a program that another account of this computer could replace would run
/// as the person. Read and execute stay, so the app runs as before.
fn close_to_others(top: &Path) -> Result<(), String> {
    let mut stack = vec![top.to_path_buf()];
    while let Some(path) = stack.pop() {
        let meta = std::fs::symlink_metadata(&path).map_err(|e| format!("couldn't read the unpacked app ({e})"))?;
        if meta.file_type().is_symlink() {
            continue;
        }
        let mode = meta.permissions().mode();
        if mode & 0o022 != 0 {
            // Inside our own staging folder, and `path` is not a link (checked just above).
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode & !0o022)) // NOSONAR
                .map_err(|e| format!("couldn't protect the unpacked app ({e})"))?;
        }
        if meta.is_dir() {
            for item in std::fs::read_dir(&path).map_err(|e| format!("couldn't read the unpacked app ({e})"))? {
                stack.push(item.map_err(|e| format!("couldn't read the unpacked app ({e})"))?.path());
            }
        }
    }
    Ok(())
}

/// Gives the program of a flat archive, whose file name carries the version, the fixed name of the recipe's entry. Exactly one
/// regular file at the top (not a link, not a folder) must match; none or several is not the reviewed archive.
fn rename_entry(staged: &Path, from: artcraft_launcher_core::archivi_linux::EntryFrom, entry: &str) -> Result<(), String> {
    // The archive is flat and holds only regular files, and exactly one name fits the rule. Links are looked at, never followed.
    let mut found = Vec::new();
    for item in std::fs::read_dir(staged).map_err(|e| format!("couldn't read the unpacked archive ({e})"))? {
        let item = item.map_err(|e| format!("couldn't read the unpacked archive ({e})"))?;
        let kind = item.file_type().map_err(|e| format!("couldn't read the unpacked archive ({e})"))?;
        // Only regular files: a folder (empty, or with files that fit no rule), a link, or any other kind of entry is refused,
        // whatever its name. The companions of the program (its licence, a checksum file) are regular files.
        if !kind.is_file() {
            return Err("the download isn't a flat archive of files: it has a folder, a link or another kind of entry".into());
        }
        let name = item.file_name();
        if name.to_str().is_some_and(|name| from.matches(name)) {
            found.push((name, kind.is_file()));
        }
    }
    match found.as_slice() {
        [(only, true)] if only != OsStr::new(entry) => {
            if std::fs::symlink_metadata(staged.join(entry)).is_ok() {
                return Err("the archive already has a file with the entry's name".into());
            }
            std::fs::rename(staged.join(only), staged.join(entry)).map_err(|e| format!("couldn't name the program ({e})"))
        }
        [(_, true)] => Ok(()),
        _ => Err("the download doesn't contain the app".into()),
    }
}

/// Reads `file`, a `.tar.gz`, a `.zip`, a `.tar.xz`, a `.gz` of one program or one program, into `staged`. The format comes
/// from the first bytes: an ELF program starts with `7f 45 4c 46`, gzip with `1f 8b` (its content decides between a tar
/// and one program), a ZIP with `PK\x03\x04`, and anything else goes to `xz`, which refuses what it can't read.
fn unpack(file: &Path, staged: &Path, entry: &str, options: Options) -> Result<(), String> {
    let mut first = [0u8; 8];
    let have = std::fs::File::open(file).and_then(|mut f| read_up_to(&mut f, &mut first)).unwrap_or(0);
    let magic: [u8; 4] = [first[0], first[1], first[2], first[3]];
    let read = have >= 4;
    let is_deb = have == 8 && first == AR_MAGIC;
    if is_deb != options.deb_root.is_some() {
        return Err(if is_deb {
            "the download is a Debian package, and this app has no recipe for opening one".into()
        } else {
            "the download isn't the Debian package the recipe is for".into()
        });
    }
    if is_deb {
        unpack_deb(file, staged, options)
    } else if read && magic == ELF_MAGIC {
        let source = std::fs::File::open(file).map_err(|e| format!("couldn't open the download ({e})"))?;
        unpack_program(&mut std::io::BufReader::new(source), staged, entry, options)
    } else if read && magic[..2] == [0x1f, 0x8b] {
        unpack_gz(file, staged, entry, options)
    } else if read && magic == *b"PK\x03\x04" {
        unpack_zip(file, staged, options)
    } else {
        unpack_xz(file, staged, options)
    }
}

/// The first bytes of an `ar` archive, which a `.deb` is.
const AR_MAGIC: [u8; 8] = *b"!<arch>\n";
/// A package has three members (`debian-binary`, `control.tar.*`, `data.tar.*`); signed ones a few more.
const MAX_AR_MEMBERS: usize = 16;

/// One member of an `ar` archive: its name, where its content starts and its size.
struct ArMember {
    name: String,
    start: u64,
    size: u64,
}

/// The members of the `ar` archive `file` (`length` bytes), read from the 60-byte headers only: names are the plain
/// 16-byte ones (no extended names), sizes are decimal, every member lies inside the file, and a member is padded to an
/// even offset. Nothing is read from the content here.
fn ar_members(file: &mut (impl Read + std::io::Seek), length: u64) -> Result<Vec<ArMember>, String> {
    use std::io::SeekFrom;
    let damaged = |why: &str| format!("the package is damaged ({why})");
    let mut members = Vec::new();
    let mut at = AR_MAGIC.len() as u64;
    while at < length {
        if members.len() >= MAX_AR_MEMBERS {
            return Err(damaged("too many members"));
        }
        let mut header = [0u8; 60];
        file.seek(SeekFrom::Start(at)).and_then(|_| file.read_exact(&mut header)).map_err(|_| damaged("a header is cut off"))?;
        if &header[58..60] != b"`\n" {
            return Err(damaged("a header is wrong"));
        }
        let name =
            std::str::from_utf8(&header[..16]).map_err(|_| damaged("a name isn't text"))?.trim_end_matches(' ').trim_end_matches('/').to_string();
        let digits = std::str::from_utf8(&header[48..58]).map_err(|_| damaged("a size isn't text"))?.trim_end_matches(' ');
        if name.is_empty() || name.starts_with('#') || digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(damaged("a header is wrong"));
        }
        let size: u64 = digits.parse().map_err(|_| damaged("a size is wrong"))?;
        let start = at + 60;
        let end = start.checked_add(size).filter(|end| *end <= length).ok_or_else(|| damaged("a member goes past the end of the file"))?;
        members.push(ArMember { name, start, size });
        at = end + (size & 1);
    }
    Ok(members)
}

/// Opens a `.deb` without root and unpacks the folder `options.deb_root` of its `data.tar` into `staged`: nothing of the
/// package is installed in the system and no script of it runs. The `ar` headers are checked ([`ar_members`]); the package
/// must start with `debian-binary` and hold exactly one `data.tar` (plain, `.gz`, `.xz` or `.zst`); that member is copied to
/// a file beside the staging folder (never more bytes than the limit) and read by the same tar rules as every archive: only
/// the entries under the folder are unpacked, and every entry counts toward the entry and byte limits.
fn unpack_deb(file: &Path, staged: &Path, options: Options) -> Result<(), String> {
    use std::io::Seek;
    if !options.flat {
        return Err("the download isn't a single app folder".into());
    }
    let mut source = std::fs::File::open(file).map_err(|e| format!("couldn't open the download ({e})"))?;
    let length = source.metadata().map_err(|e| format!("couldn't read the download ({e})"))?.len();
    let members = ar_members(&mut source, length)?;
    let first = members.first().filter(|member| member.name == "debian-binary" && member.size <= 16);
    let mut version = vec![0u8; first.map_or(0, |member| member.size as usize)];
    if let Some(first) = first {
        source
            .seek(std::io::SeekFrom::Start(first.start))
            .and_then(|_| source.read_exact(&mut version))
            .map_err(|e| format!("the package is damaged ({e})"))?;
    }
    if first.is_none() || !version.starts_with(b"2.") {
        return Err("the download isn't a Debian package".into());
    }
    let mut data = members.iter().filter(|member| member.name.starts_with("data.tar"));
    let (Some(data), None) = (data.next(), data.next()) else {
        return Err("the package doesn't hold exactly one data archive".into());
    };
    if data.size > options.bytes {
        return Err("the archive is larger than the reviewed limit".into());
    }
    let compression = &data.name["data.tar".len()..];
    if !matches!(compression, "" | ".gz" | ".xz" | ".zst") {
        return Err(format!("the package's data archive is compressed in a way the launcher doesn't read ({compression})"));
    }
    // The member goes to its own new file: the decoders read a file, and the copy is bounded by the size the header gave.
    let name = staged.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let member = staged.with_file_name(format!("{name}.data"));
    let _ = std::fs::remove_file(&member);
    let result = copy_member(&mut source, data, &member).and_then(|()| match compression {
        "" => unpack_tar_file(&member, staged, options),
        ".gz" => unpack_gz_tar(&member, staged, options),
        ".xz" => unpack_through(
            "xz",
            &["-dc", "--memlimit-decompress=1GiB", "--"],
            "xz isn't installed (Ubuntu and Debian package: xz-utils)",
            &member,
            staged,
            options,
        ),
        _ => unpack_through("zstd", &["-dcq", "--"], "zstd isn't installed (Ubuntu and Debian package: zstd)", &member, staged, options),
    });
    let _ = std::fs::remove_file(&member);
    result
}

/// Copies the content of `member` of `source` to a new file `to` (mode 0o600), exactly `member.size` bytes.
fn copy_member(source: &mut (impl Read + std::io::Seek), member: &ArMember, to: &Path) -> Result<(), String> {
    source.seek(std::io::SeekFrom::Start(member.start)).map_err(|e| format!("couldn't read the download ({e})"))?;
    let mut out =
        std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(to).map_err(|e| format!("couldn't unpack the package ({e})"))?;
    let copied = std::io::copy(&mut source.take(member.size), &mut out).map_err(|e| format!("couldn't unpack the package ({e})"))?;
    if copied == member.size { Ok(()) } else { Err("the package is damaged (a member is cut off)".into()) }
}

/// A plain tar file read with the rules of every archive.
fn unpack_tar_file(file: &Path, staged: &Path, options: Options) -> Result<(), String> {
    let source = std::fs::File::open(file).map_err(|e| format!("couldn't open the download ({e})"))?;
    let mut reader = std::io::BufReader::new(source);
    unpack_entries(&mut reader, staged, options)?;
    drain_after_end(&mut reader, MAX_TRAILING_BYTES)
}

/// A gzip of a tar read with the rules of every archive; the stream is read to its end and nothing may follow it.
fn unpack_gz_tar(file: &Path, staged: &Path, options: Options) -> Result<(), String> {
    let source = std::fs::File::open(file).map_err(|e| format!("couldn't open the download ({e})"))?;
    let mut reader = std::io::BufReader::new(source);
    {
        let mut decoder = flate2::bufread::GzDecoder::new(&mut reader);
        unpack_entries(&mut decoder, staged, options)?;
        drain_after_end(&mut decoder, MAX_TRAILING_BYTES)?;
    }
    let mut rest = [0u8; 1];
    match reader.read(&mut rest) {
        Ok(0) => Ok(()),
        Ok(_) => Err("the archive has data after its end".into()),
        Err(e) => Err(format!("couldn't read the archive ({e})")),
    }
}

/// Makes the folder `root` of the unpacked package (`usr/share/grafana`) the staging folder itself: every folder on the way
/// must be a real folder, not a link; what is outside it is deleted.
fn relocate_deb_root(staged: &Path, root: &str) -> Result<(), String> {
    let root = Path::new(root);
    if root.as_os_str().is_empty() || !plain_relative(root) {
        return Err("the recipe names a path outside the package".into());
    }
    let mut inner = staged.to_path_buf();
    for part in root.components() {
        inner.push(part);
        if !std::fs::symlink_metadata(&inner).is_ok_and(|meta| meta.file_type().is_dir()) {
            return Err("the download doesn't contain the app".into());
        }
    }
    let name = staged.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let holder = staged.with_file_name(format!("{name}.root"));
    let _ = std::fs::remove_dir_all(&holder);
    let moved = std::fs::rename(&inner, &holder)
        .and_then(|()| std::fs::remove_dir_all(staged))
        .and_then(|()| std::fs::rename(&holder, staged))
        .and_then(|()| std::fs::set_permissions(staged, std::fs::Permissions::from_mode(0o700)));
    let _ = std::fs::remove_dir_all(&holder);
    moved.map_err(|e| format!("couldn't prepare the app folder ({e})"))
}

const ELF_MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];

/// Writes one program, read from `stream`, as `entry` at the top of `staged`: the archive-less shape of a server written
/// in Go or Rust (a bare file, or a `.gz` of one). It is the one entry; the size is counted from what is really read, not
/// from what a header says, and the file is made runnable by its owner only (no setuid, setgid or sticky bit).
fn unpack_program(stream: &mut impl Read, staged: &Path, entry: &str, options: Options) -> Result<(), String> {
    if !options.flat || options.entries < 1 || entry.is_empty() || !plain_relative(Path::new(entry)) || Path::new(entry).components().count() != 1 {
        return Err("the download isn't a single app folder".into());
    }
    let target = staged.join(entry);
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o755)
        .open(&target)
        .map_err(|e| format!("couldn't unpack an archive entry ({e})"))?;
    let written =
        std::io::copy(&mut stream.take(options.bytes.saturating_add(1)), &mut out).map_err(|e| format!("couldn't unpack an archive entry ({e})"))?;
    if written > options.bytes {
        return Err("the archive is larger than the reviewed limit".into());
    }
    Ok(())
}

/// Reads a `.zip` into `staged` with the rules of the tar readers: only files and folders (a link, or any entry with an
/// odd type, is refused), no encrypted entry, plain relative names without `\`, no path twice, the reviewed number of
/// entries and size (counted from what is really read, not from what the header says), the execute bits kept and
/// setuid, setgid and sticky dropped.
fn unpack_zip(file: &Path, staged: &Path, options: Options) -> Result<(), String> {
    let source = std::fs::File::open(file).map_err(|e| format!("couldn't open the download ({e})"))?;
    let mut archive = zip::ZipArchive::new(std::io::BufReader::new(source)).map_err(|e| format!("the archive is damaged ({e})"))?;
    if archive.len() > options.entries {
        return Err("the archive has too many entries".into());
    }
    let mut bytes = 0u64;
    let mut seen = std::collections::HashSet::new();
    let mut directories: Vec<PathBuf> = Vec::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|e| format!("invalid zip entry ({e})"))?;
        if entry.encrypted() {
            return Err("the archive contains an entry type the launcher doesn't accept".into());
        }
        let mode = entry.unix_mode().unwrap_or(if entry.is_dir() { 0o755 } else { 0o644 });
        // S_IFMT: 0o100000 a file, 0o040000 a folder; a link, a device, a pipe are refused.
        let kind = mode & 0o170000;
        if kind != 0 && kind != 0o100000 && kind != 0o040000 {
            return Err("the archive contains an entry type the launcher doesn't accept".into());
        }
        let raw = entry.name().map_err(|_| "the archive contains a path outside its folder".to_string())?.into_owned();
        let path = Path::new(raw.strip_prefix("./").unwrap_or(&raw).trim_end_matches('/'));
        if raw.is_empty() || path.as_os_str().is_empty() || !plain_relative(path) || raw.contains('\\') || raw.starts_with('/') {
            return Err("the archive contains a path outside its folder".into());
        }
        if !seen.insert(path.to_path_buf()) {
            return Err("the archive contains the same path twice".into());
        }
        let target = staged.join(path);
        if entry.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| format!("couldn't unpack an archive folder ({e})"))?;
            directories.push(target);
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("couldn't unpack an archive folder ({e})"))?;
        }
        let left = options.bytes.saturating_sub(bytes);
        let mut out = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(mode & 0o777)
            .open(&target)
            .map_err(|e| format!("couldn't unpack an archive entry ({e})"))?;
        let written =
            std::io::copy(&mut (&mut entry).take(left.saturating_add(1)), &mut out).map_err(|e| format!("couldn't unpack an archive entry ({e})"))?;
        bytes = bytes.saturating_add(written);
        if bytes > options.bytes {
            return Err("the archive is larger than the reviewed limit".into());
        }
    }
    for dir in directories.iter().rev() {
        make_owner_writable(dir)?;
    }
    Ok(())
}

fn unpack_gz(file: &Path, staged: &Path, entry: &str, options: Options) -> Result<(), String> {
    let source = std::fs::File::open(file).map_err(|e| format!("couldn't open the download ({e})"))?;
    let mut reader = std::io::BufReader::new(source);
    {
        let mut decoder = flate2::bufread::GzDecoder::new(&mut reader);
        // What the gzip holds decides: a program (ELF) or a tar stream. The four bytes are read back in front of the rest.
        let mut head = [0u8; 4];
        let have = read_up_to(&mut decoder, &mut head).map_err(|e| format!("the archive is damaged ({e})"))?;
        let mut content = std::io::Cursor::new(head[..have].to_vec()).chain(&mut decoder);
        if head[..have] == ELF_MAGIC {
            unpack_program(&mut content, staged, entry, options)?;
        } else {
            unpack_entries(&mut content, staged, options)?;
        }
        // Read to the end of the stream: a truncated or corrupt one fails its checksum even if tar saw a clean end.
        drain_after_end(&mut content, MAX_TRAILING_BYTES)?;
    }
    // A second gzip member, or anything else after the first, is not the reviewed archive.
    let mut rest = [0u8; 1];
    match reader.read(&mut rest) {
        Ok(0) => Ok(()),
        Ok(_) => Err("the archive has data after its end".into()),
        Err(e) => Err(format!("couldn't read the archive ({e})")),
    }
}

/// Fills `buf` from `stream` as far as it goes: fewer bytes only at the end of the stream.
fn read_up_to(stream: &mut impl Read, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut have = 0;
    while have < buf.len() {
        match stream.read(&mut buf[have..])? {
            0 => break,
            n => have += n,
        }
    }
    Ok(have)
}

fn unpack_xz(file: &Path, staged: &Path, options: Options) -> Result<(), String> {
    unpack_through("xz", &["-dc", "--"], "xz isn't installed (Ubuntu and Debian package: xz-utils)", file, staged, options)
}

/// Reads the tar that the system program `program` (with `args`, then the file) decompresses into `staged`.
fn unpack_through(program: &str, args: &[&str], missing: &str, file: &Path, staged: &Path, options: Options) -> Result<(), String> {
    let found = find_in(&SYSTEM_BIN_DIRS, OsStr::new(program)).ok_or(missing)?;
    let mut child = crate::process::command(found)
        .args(args)
        .arg(file)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("couldn't start {program} ({e})"))?;
    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("couldn't read from {program}"));
    };
    let mut result = unpack_entries(&mut stdout, staged, options);
    if result.is_ok() {
        // Read to the end: a truncated or corrupt stream makes the program fail, even if tar saw a clean end.
        result = drain_after_end(&mut stdout, MAX_TRAILING_BYTES);
    }
    if result.is_err() {
        let _ = child.kill();
    }
    drop(stdout);
    let status = child.wait().map_err(|e| e.to_string())?;
    result?;
    if status.success() { Ok(()) } else { Err("the archive is damaged".into()) }
}

/// Reads what is left after the tar stream's end, up to `limit` bytes, so xz can report a damaged
/// stream. More than that is refused: the archive is not what was reviewed.
fn drain_after_end(stream: &mut impl Read, limit: u64) -> Result<(), String> {
    let read =
        std::io::copy(&mut stream.take(limit.saturating_add(1)), &mut std::io::sink()).map_err(|e| format!("couldn't read the archive ({e})"))?;
    if read > limit { Err("the archive has data after its end".into()) } else { Ok(()) }
}

fn unpack_entries(stream: &mut impl Read, staged: &Path, options: Options) -> Result<(), String> {
    let mut archive = tar::Archive::new(stream);
    // Keeps the execute bits and strips setuid, setgid and sticky.
    archive.set_preserve_permissions(false);
    let mut entries = 0usize;
    let mut bytes = 0u64;
    let mut directories = Vec::new();
    let mut seen = std::collections::HashSet::new();
    // The links the archive carries, created only once every file is on the disk (see below).
    let mut pending: Vec<(PathBuf, PathBuf)> = Vec::new();
    for entry in archive.entries().map_err(|e| format!("couldn't read archive entries ({e})"))? {
        let mut entry = entry.map_err(|e| format!("invalid tar entry ({e})"))?;
        entries += 1;
        bytes = bytes.saturating_add(entry.size());
        if entries > options.entries {
            return Err("the archive has too many entries".into());
        }
        if bytes > options.bytes {
            return Err("the archive is larger than the reviewed limit".into());
        }
        let kind = entry.header().entry_type();
        let path = entry.path().map_err(|e| e.to_string())?.into_owned();
        let name = path.strip_prefix(".").unwrap_or(&path);
        if name.as_os_str().is_empty() && kind == tar::EntryType::Directory {
            continue;
        }
        // `\` is no separator here, but it is one for a Windows path (`C:\x`, `\\server\share`): such a name is refused, not kept as an odd file name.
        if name.as_os_str().is_empty() || !plain_relative(name) || name.as_os_str().as_encoded_bytes().contains(&b'\\') {
            return Err("the archive contains a path outside its folder".into());
        }
        // `demo/x` and `./demo/x` are the same file: a second one would silently replace the first.
        if kind != tar::EntryType::Directory && !seen.insert(name.to_path_buf()) {
            return Err("the archive contains the same path twice".into());
        }
        // A package holds a whole system's folders: only what is under the recipe's folder is unpacked (and judged as to
        // its kind and links); the rest is read past, counted in the limits, and never written.
        let inside = match options.deb_root {
            Some(root) => match name.strip_prefix(root) {
                Ok(inside) => inside,
                Err(_) => continue,
            },
            None => name,
        };
        if inside.as_os_str().is_empty() && kind != tar::EntryType::Directory {
            return Err("the package's app folder is not a folder".into());
        }
        match kind {
            tar::EntryType::Regular => {
                // Nothing is ever written through a link: every piece of the path already on the
                // disk is checked, never compared as a string.
                if !no_link_on_disk(staged, &staged.join(name)) {
                    return Err("the archive contains a path outside its folder".into());
                }
            }
            tar::EntryType::Directory => {
                directories.push(entry);
                continue;
            }
            tar::EntryType::Symlink => {
                // A link that stays inside the app folder by its text: chains are judged on the disk
                // once every file is unpacked (see below), never from the spelling.
                let target = entry.link_name().map_err(|e| e.to_string())?.ok_or("the archive contains a link without a target")?;
                if !link_stays_inside(inside, &target, options.flat || options.deb_root.is_some()) {
                    return Err("the archive contains a link that leaves its folder".into());
                }
                pending.push((name.to_path_buf(), target.into_owned()));
                continue;
            }
            _ => return Err("the archive contains an entry type the launcher doesn't accept".into()),
        }
        if !entry.unpack_in(staged).map_err(|e| format!("couldn't unpack an archive entry ({e})"))? {
            return Err("the archive contains a path outside its folder".into());
        }
    }
    // Folders last, so a read-only mode doesn't stop their children from being written.
    directories.sort_by(|a, b| b.path_bytes().cmp(&a.path_bytes()));
    for mut dir in directories {
        let name = dir.path().map_err(|e| e.to_string())?.into_owned();
        if !no_link_on_disk(staged, &staged.join(&name)) {
            return Err("the archive contains a path outside its folder".into());
        }
        dir.unpack_in(staged).map_err(|e| format!("couldn't unpack an archive folder ({e})"))?;
        make_owner_writable(&staged.join(name))?;
    }
    // The recorded links are created now that their targets exist, each resolved by the
    // filesystem: a target outside the app folder refuses the archive, so a refusal never leaves
    // files reachable through an escaped link. A link never meets another entry: its name is still
    // free and no piece of its parent is a link, or the archive names it twice or through a link.
    for (name, target) in &pending {
        let output = staged.join(name);
        let Some(parent) = output.parent() else {
            return Err("the archive contains a link that leaves its folder".into());
        };
        if !no_link_on_disk(staged, parent) || std::fs::symlink_metadata(&output).is_ok() {
            return Err("the archive contains a link that leaves its folder".into());
        }
        std::fs::create_dir_all(parent).map_err(|e| format!("couldn't unpack an archive folder ({e})"))?;
        std::os::unix::fs::symlink(target, &output).map_err(|e| format!("couldn't unpack an archive entry ({e})"))?;
    }
    for (name, target) in &pending {
        let output = staged.join(name);
        let Some(parent) = output.parent() else {
            return Err("the archive contains a link that leaves its folder".into());
        };
        // The folder every link of the archive has to stay in: the first component of its own
        // name, or the whole staging folder when the archive has no folder around its files.
        let root = match options.deb_root {
            Some(root) => staged.join(root),
            None if options.flat => staged.to_path_buf(),
            None => name.components().next().map_or_else(|| staged.to_path_buf(), |first| staged.join(first)),
        };
        if !link_target_stays_inside(&root, parent, target) {
            return Err("the archive contains a link that leaves its folder".into());
        }
    }
    Ok(())
}

/// Gives the owner full access to a folder the archive unpacked. Without it a folder the archive
/// marks read-only (0o555) cannot be emptied, so an update, a removal and the cleanup of the
/// staging copy would all fail on it.
fn make_owner_writable(dir: &Path) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(dir).map_err(|e| format!("couldn't read an archive folder ({e})"))?;
    if !meta.is_dir() {
        return Ok(());
    }
    let mode = meta.permissions().mode() | 0o700;
    // The last component is not a link (checked above), and every link in the archive points at a
    // plain sibling name (`plain_relative`), so the chmod stays inside our own staging folder.
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(mode)).map_err(|e| format!("couldn't prepare an archive folder ({e})")) // NOSONAR
}

/// A recipe that names a path outside the app folder is refused before anything is touched.
fn check_layout(layout: &ArchiveLayout) -> Result<(), String> {
    let one_name = |name: &str| plain_relative(Path::new(name)) && Path::new(name).components().count() == 1;
    let inside = layout.keep.iter().all(|path| plain_relative(Path::new(path)) && !path.is_empty())
        && layout
            .user_folders
            .iter()
            .all(|folder| plain_relative(Path::new(folder.path)) && !folder.path.is_empty() && folder.shipped.iter().all(|name| one_name(name)));
    if inside { Ok(()) } else { Err("the recipe names a path outside the app folder".into()) }
}

/// Carries the user's data from the installed copy into the staged one: the layout's settings
/// files, and every entry of its user folders that the new copy doesn't ship. Files are linked or
/// copied, never moved, so a failed swap leaves the installed copy whole.
fn carry_user_data(dest: &Path, top: &Path, layout: &ArchiveLayout) -> Result<(), String> {
    for relative in layout.keep {
        let relative = Path::new(relative);
        // A linked user folder is carried intact below; never traverse it while copying files.
        if layout.user_folders.iter().any(|folder| {
            let parent = Path::new(folder.path);
            relative.starts_with(parent) && std::fs::symlink_metadata(dest.join(parent)).is_ok_and(|meta| meta.file_type().is_symlink())
        }) {
            continue;
        }
        let old = dest.join(relative);
        // A file, or a link to one the user keeps elsewhere: both are carried as they are.
        if !std::fs::symlink_metadata(&old).is_ok_and(|meta| meta.file_type().is_file() || meta.file_type().is_symlink()) {
            continue;
        }
        let new = top.join(relative);
        make_parents(top, relative)?;
        match std::fs::symlink_metadata(&new) {
            Ok(meta) if meta.file_type().is_symlink() => return Err("the download's settings file is a link".into()),
            Ok(meta) if meta.is_dir() => return Err("the download's folders don't match the recipe".into()),
            Ok(_) => std::fs::remove_file(&new).map_err(|e| format!("couldn't keep the settings ({e})"))?,
            Err(_) => {}
        }
        carry_tree(&old, &new, 0).map_err(|e| format!("couldn't keep the settings ({e})"))?;
    }
    // Parents first, so a folder the user keeps elsewhere as a link is carried before anything
    // under it is looked at: what sits under such a link came with it and is never read or changed.
    let mut folders: Vec<_> = layout.user_folders.iter().collect();
    folders.sort_by_key(|folder| Path::new(folder.path).components().count());
    for folder in folders {
        let relative = Path::new(folder.path);
        if under_link(top, relative) {
            continue;
        }
        let old_folder = dest.join(relative);
        let Ok(old_meta) = std::fs::symlink_metadata(&old_folder) else {
            continue;
        };
        if old_meta.file_type().is_symlink() {
            // The user keeps the whole folder elsewhere (another disk, say): the link replaces the
            // folder of the new copy, and what it points to is never read or changed.
            make_parents(top, relative)?;
            let new = top.join(relative);
            match std::fs::symlink_metadata(&new) {
                Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(&new),
                Ok(_) => std::fs::remove_file(&new),
                Err(_) => Ok(()),
            }
            .and_then(|()| carry_tree(&old_folder, &new, 0))
            .map_err(|e| format!("couldn't keep {} ({e})", relative.display()))?;
            continue;
        }
        if !old_meta.is_dir() {
            continue;
        }
        let mut mine = Vec::new();
        for entry in std::fs::read_dir(&old_folder).map_err(|e| format!("couldn't read {} ({e})", old_folder.display()))? {
            let name = entry.map_err(|e| format!("couldn't read {} ({e})", old_folder.display()))?.file_name();
            if !folder.shipped.iter().any(|shipped| OsStr::new(shipped) == name) {
                mine.push(name);
            }
        }
        for name in mine {
            make_parents(top, &relative.join(&name))?;
            carry_user_entry(&old_folder.join(&name), &top.join(relative).join(&name), &relative.join(&name), 0)?;
        }
    }
    Ok(())
}

/// Carries one entry the user added (`old`) into the staged copy (`new`). What the new release
/// doesn't ship is linked or copied over; a folder the new release ships too is merged, so the
/// user's files inside it land next to the new ones. A file the new release ships under the same
/// name stops the update instead of silently replacing the user's data or dropping the release's:
/// only the person can tell which one stays.
fn carry_user_entry(old: &Path, new: &Path, display: &Path, depth: usize) -> Result<(), String> {
    let failed = |error: std::io::Error| format!("couldn't keep {} ({error})", display.display());
    let old_meta = std::fs::symlink_metadata(old).map_err(failed)?;
    match std::fs::symlink_metadata(new) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => carry_tree(old, new, depth).map_err(failed),
        Err(error) => Err(failed(error)),
        Ok(new_meta) => {
            if old_meta.is_dir() && new_meta.is_dir() {
                if depth >= MAX_CARRY_DEPTH {
                    return Err(format!("couldn't keep {} (folders nested deeper than {MAX_CARRY_DEPTH} levels can't be kept)", display.display()));
                }
                for entry in std::fs::read_dir(old).map_err(failed)? {
                    let name = entry.map_err(failed)?.file_name();
                    carry_user_entry(&old.join(&name), &new.join(&name), &display.join(&name), depth + 1)?;
                }
                Ok(())
            } else if same_file_content(old, new) {
                // Byte-identical: nothing differs, so there is nothing to decide.
                Ok(())
            } else {
                Err(format!(
                    "couldn't keep {}: the new release ships this name, so the update stops instead of replacing what you added",
                    display.display()
                ))
            }
        }
    }
}

/// Whether `old` and `new` are the same kind of file entry with the same content: two regular
/// files with the same bytes, or two links to the same target. Anything else answers no, so the
/// caller stops instead of deciding.
fn same_file_content(old: &Path, new: &Path) -> bool {
    let (Ok(old_meta), Ok(new_meta)) = (std::fs::symlink_metadata(old), std::fs::symlink_metadata(new)) else {
        return false;
    };
    if old_meta.file_type().is_symlink() || new_meta.file_type().is_symlink() {
        return old_meta.file_type().is_symlink()
            && new_meta.file_type().is_symlink()
            && std::fs::read_link(old).is_ok_and(|target| std::fs::read_link(new).is_ok_and(|other| target == other));
    }
    if !old_meta.is_file() || !new_meta.is_file() || old_meta.len() != new_meta.len() {
        return false;
    }
    let (Ok(old), Ok(new)) = (std::fs::File::open(old), std::fs::File::open(new)) else {
        return false;
    };
    same_stream_content(old, new)
}

/// Compares to EOF with two fixed-size buffers, independent of the files' sizes. Short reads
/// need not line up; interrupted reads are retried, and any other I/O error answers no.
fn same_stream_content(old: impl Read, new: impl Read) -> bool {
    use std::io::{BufRead, BufReader, ErrorKind};

    let mut old = BufReader::with_capacity(8 * 1024, old);
    let mut new = BufReader::with_capacity(8 * 1024, new);
    loop {
        let left = match old.fill_buf() {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return false,
        };
        let right = match new.fill_buf() {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return false,
        };
        if left.is_empty() || right.is_empty() {
            return left.is_empty() && right.is_empty();
        }
        let count = left.len().min(right.len());
        if left[..count] != right[..count] {
            return false;
        }
        old.consume(count);
        new.consume(count);
    }
}

/// Whether `relative` sits under a link already carried into `top`: its content came with that
/// link and is never read or changed entry by entry.
fn under_link(top: &Path, relative: &Path) -> bool {
    let mut here = top.to_path_buf();
    for part in relative.components() {
        here.push(part);
        if std::fs::symlink_metadata(&here).is_ok_and(|meta| meta.file_type().is_symlink()) {
            return true;
        }
    }
    false
}

/// Creates the folders above `relative` inside `top`; refuses a link or a file where the recipe
/// expects a folder.
fn make_parents(top: &Path, relative: &Path) -> Result<(), String> {
    let mut here = top.to_path_buf();
    for part in relative.parent().into_iter().flat_map(Path::components) {
        here.push(part);
        match std::fs::symlink_metadata(&here) {
            Ok(meta) if meta.file_type().is_symlink() || !meta.is_dir() => return Err("the download's folders don't match the recipe".into()),
            Ok(_) => {}
            Err(_) => std::fs::create_dir(&here).map_err(|e| format!("couldn't keep the user's data ({e})"))?,
        }
    }
    Ok(())
}

/// Copies one file, folder or link of the installed copy to `new`, which doesn't exist yet. Links
/// are recreated as they were and never followed; folders come out writable by their owner.
fn carry_tree(old: &Path, new: &Path, depth: usize) -> std::io::Result<()> {
    // A hard link costs no space and cannot follow a link; the copy is for a filesystem without them.
    carry_tree_via(old, new, depth, &|from, to| std::fs::hard_link(from, to))
}

fn carry_tree_via(old: &Path, new: &Path, depth: usize, link: &dyn Fn(&Path, &Path) -> std::io::Result<()>) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(old)?;
    let kind = meta.file_type();
    let named = |error: std::io::Error| std::io::Error::new(error.kind(), format!("{}: {error}", old.display()));
    if kind.is_symlink() {
        std::os::unix::fs::symlink(std::fs::read_link(old)?, new).map_err(named)
    } else if kind.is_file() {
        link(old, new).or_else(|_| copy_file_without_links(old, new)).map_err(named)
    } else if kind.is_dir() && depth < MAX_CARRY_DEPTH {
        let mode = meta.permissions().mode();
        // The installed copy is deleted after the swap: a folder the user made read-only would stop
        // that and leave the whole old copy behind.
        std::fs::set_permissions(old, std::fs::Permissions::from_mode(mode | 0o700)).map_err(named)?;
        std::fs::create_dir(new).map_err(named)?;
        for entry in std::fs::read_dir(old)? {
            let name = entry?.file_name();
            carry_tree_via(&old.join(&name), &new.join(&name), depth + 1, link)?;
        }
        std::fs::set_permissions(new, std::fs::Permissions::from_mode(mode | 0o700)).map_err(named)
    } else if kind.is_dir() {
        Err(named(std::io::Error::other(format!("folders nested deeper than {MAX_CARRY_DEPTH} levels can't be kept"))))
    } else {
        Err(named(std::io::Error::other("not a file, folder or link, so it can't be kept")))
    }
}

/// Copies a regular file; a link in its place, put there after the check, is refused by the open.
fn copy_file_without_links(old: &Path, new: &Path) -> std::io::Result<()> {
    use rustix::fs::{Mode, OFlags};
    // NONBLOCK: a pipe put in the file's place after the check must fail the open, not wait for a writer.
    let mut source =
        std::fs::File::from(rustix::fs::open(old, OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC, Mode::empty())?);
    let meta = source.metadata()?;
    if !meta.is_file() {
        return Err(std::io::Error::other("not a regular file"));
    }
    let mut target = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(new)?;
    // After the create, so the umask doesn't narrow the mode the user gave the file.
    target.set_permissions(std::fs::Permissions::from_mode(meta.permissions().mode() & 0o777))?;
    std::io::copy(&mut source, &mut target).map(|_| ())
}

/// Removes everything the launcher unpacked and leaves the user's data (the layout's settings
/// files and the entries the user added to its folders), with the folders that hold them: a
/// reinstall finds them where they were.
pub fn remove(app: &CraftApp, layout: &ArchiveLayout, paths: &Paths) -> Result<(), String> {
    check_layout(layout)?;
    let root = paths.apps().join(app.id);
    if !root.starts_with(paths.apps()) || !std::fs::symlink_metadata(&root).is_ok_and(|meta| meta.is_dir()) {
        return Err(format!("{} isn't installed in this folder", app.name));
    }
    if prune(&root, &root, layout).map_err(|e| format!("couldn't remove {} ({e})", root.display()))? && root.exists() {
        std::fs::remove_dir(&root).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Deletes what isn't the user's under `dir`, without entering the user's own entries or following
/// a link; true when nothing is left in it.
fn prune(dir: &Path, root: &Path, layout: &ArchiveLayout) -> std::io::Result<bool> {
    let mut empty = true;
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let relative = path.strip_prefix(root).unwrap_or(&path);
        let linked_user_folder =
            layout.user_folders.iter().any(|folder| Path::new(folder.path) == relative) && std::fs::symlink_metadata(&path)?.file_type().is_symlink();
        if layout.is_user_path(relative) || linked_user_folder {
            empty = false;
            continue;
        }
        if std::fs::symlink_metadata(&path)?.is_dir() {
            if prune(&path, root, layout)? {
                std::fs::remove_dir(&path)?;
            } else {
                empty = false;
            }
        } else {
            std::fs::remove_file(&path)?;
        }
    }
    Ok(empty)
}

#[cfg(test)]
mod tests {
    use super::*;
    use artcraft_launcher_core::pending::{UMI_OCR_LAYOUT, UserFolder};
    use std::io::Write;
    use std::process::Command;

    const LAYOUT: ArchiveLayout =
        ArchiveLayout { entry: "run.sh", keep: &["data/.settings"], user_folders: &[], libraries: &[], plain_path_only: false };

    #[test]
    fn regular_file_comparison_checks_past_the_first_block_and_keeps_conflicts() {
        // Original synthetic fixture: ordinary bytes, with a change past the 8 KiB buffer.
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join("old");
        let new = root.path().join("new");
        let display = Path::new("plugins/model.bin");
        let mut bytes = vec![b'a'; 24 * 1024 + 37];
        std::fs::write(&old, &bytes).unwrap();
        std::fs::write(&new, &bytes).unwrap();
        assert!(same_file_content(&old, &new));
        carry_user_entry(&old, &new, display, 0).unwrap();
        bytes[16 * 1024 + 3] = b'b';
        std::fs::write(&new, &bytes).unwrap();
        assert!(!same_file_content(&old, &new));
        let error = carry_user_entry(&old, &new, display, 0).unwrap_err();
        assert!(error.contains("plugins/model.bin") && error.contains("the new release ships this name"), "{error}");
        assert_eq!(std::fs::read(&old).unwrap()[16 * 1024 + 3], b'a');
        bytes.pop();
        std::fs::write(&new, &bytes).unwrap();
        assert!(!same_file_content(&old, &new));
        std::fs::write(&old, []).unwrap();
        std::fs::write(&new, []).unwrap();
        assert!(same_file_content(&old, &new));
        std::fs::remove_file(&new).unwrap();
        assert!(!same_file_content(&old, &new));
    }

    #[test]
    fn stream_comparison_handles_short_reads_interruptions_and_io_errors() {
        struct Chunked<'a> {
            bytes: &'a [u8],
            chunk: usize,
            interrupted: bool,
            fail_at_end: bool,
        }
        impl Read for Chunked<'_> {
            fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
                if self.interrupted {
                    self.interrupted = false;
                    return Err(std::io::ErrorKind::Interrupted.into());
                }
                if self.bytes.is_empty() && self.fail_at_end {
                    return Err(std::io::Error::other("synthetic read failure"));
                }
                let count = buffer.len().min(self.chunk).min(self.bytes.len());
                buffer[..count].copy_from_slice(&self.bytes[..count]);
                self.bytes = &self.bytes[count..];
                Ok(count)
            }
        }
        let bytes: Vec<_> = (0u8..=250).cycle().take(24 * 1024 + 37).collect();
        let reader = |chunk, fail_at_end| Chunked { bytes: &bytes, chunk, interrupted: true, fail_at_end };
        assert!(same_stream_content(reader(73, false), reader(211, false)));
        assert!(!same_stream_content(reader(73, true), reader(211, false)));
        assert!(!same_stream_content(reader(73, false), reader(211, true)));
        assert!(!same_stream_content(bytes.as_slice(), &bytes[..bytes.len() - 1]));
        assert!(!same_stream_content(&bytes[..bytes.len() - 1], bytes.as_slice()));
    }

    enum Item<'a> {
        File(&'a str, &'a [u8], u32),
        Dir(&'a str, u32),
        Symlink(&'a str, &'a str),
        Hardlink(&'a str, &'a str),
    }

    /// An xz-compressed tarball written with the system `xz`, with header names set verbatim so
    /// hostile paths can be built.
    fn archive(dir: &Path, name: &str, items: &[Item]) -> PathBuf {
        compress(dir, name, &tar_bytes(items))
    }

    fn tar_bytes(items: &[Item]) -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        for item in items {
            let mut header = tar::Header::new_gnu();
            let (path, link, kind, mode, data): (&str, Option<&str>, tar::EntryType, u32, &[u8]) = match item {
                Item::File(path, data, mode) => (path, None, tar::EntryType::Regular, *mode, data),
                Item::Dir(path, mode) => (path, None, tar::EntryType::Directory, *mode, &[]),
                Item::Symlink(path, target) => (path, Some(*target), tar::EntryType::Symlink, 0o777, &[]),
                Item::Hardlink(path, target) => (path, Some(*target), tar::EntryType::Link, 0o644, &[]),
            };
            header.set_entry_type(kind);
            header.set_mode(mode);
            header.set_size(data.len() as u64);
            header.as_old_mut().name[..path.len()].copy_from_slice(path.as_bytes());
            if let Some(target) = link {
                header.as_old_mut().linkname[..target.len()].copy_from_slice(target.as_bytes());
            }
            header.set_cksum();
            builder.append(&header, data).unwrap();
        }
        builder.into_inner().unwrap()
    }

    fn compress(dir: &Path, name: &str, tar_bytes: &[u8]) -> PathBuf {
        let out = dir.join(name);
        let mut child =
            std::process::Command::new("xz").args(["-zc"]).stdin(Stdio::piped()).stdout(std::fs::File::create(&out).unwrap()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(tar_bytes).unwrap();
        assert!(child.wait().unwrap().success());
        out
    }

    #[test]
    fn accepts_dot_prefixed_entries_without_accepting_escape() {
        let root = tempfile::tempdir().unwrap();
        let safe = tar_bytes(&[Item::Dir("./", 0o755), Item::File("./run.sh", b"ok", 0o755)]);
        unpack_entries(&mut safe.as_slice(), root.path(), Options::DEFAULT).unwrap();
        assert_eq!(std::fs::read(root.path().join("run.sh")).unwrap(), b"ok");
        let escape = tar_bytes(&[Item::File("./../escape", b"bad", 0o644)]);
        assert!(unpack_entries(&mut escape.as_slice(), root.path(), Options::DEFAULT).is_err());
    }

    fn demo(version: &str, settings: &str) -> Vec<Item<'static>> {
        let script: &'static [u8] = Box::leak(format!("#!/bin/sh\necho {version}\n").into_bytes().into_boxed_slice());
        let settings: &'static [u8] = Box::leak(settings.as_bytes().to_vec().into_boxed_slice());
        vec![
            Item::Dir("demo/", 0o755),
            Item::File("demo/run.sh", script, 0o644),
            Item::Dir("demo/data/", 0o755),
            Item::File("demo/data/.settings", settings, 0o600),
            Item::File("demo/lib/libx.so.1", b"lib", 0o644),
            Item::Symlink("demo/lib/libx.so", "libx.so.1"),
        ]
    }

    fn setup() -> (tempfile::TempDir, Paths) {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::under(root.path());
        (root, paths)
    }

    fn app() -> CraftApp {
        artcraft_launcher_core::curated::UMI_OCR
    }

    #[test]
    fn installs_the_folder_with_a_runnable_entry_and_sibling_links() {
        let (root, paths) = setup();
        let file = archive(root.path(), "demo-1.tar.xz", &demo("1", "default"));
        let entry = install(&app(), &file, &LAYOUT, &paths).unwrap();
        assert_eq!(entry, paths.apps().join("umi-ocr/run.sh"));
        assert!(std::fs::metadata(&entry).unwrap().permissions().mode() & 0o111 != 0, "the entry must be executable");
        let link = paths.apps().join("umi-ocr/lib/libx.so");
        assert_eq!(std::fs::read_link(&link).unwrap(), Path::new("libx.so.1"));
        assert_eq!(std::fs::read(&link).unwrap(), b"lib");
        assert!(!paths.apps().join(".umi-ocr.new").exists(), "staging is cleaned up");
    }

    #[test]
    fn an_update_replaces_the_program_and_keeps_the_user_settings() {
        let (root, paths) = setup();
        install(&app(), &archive(root.path(), "v1.tar.xz", &demo("1", "default")), &LAYOUT, &paths).unwrap();
        let settings = paths.apps().join("umi-ocr/data/.settings");
        std::fs::write(&settings, "synthetic user choice").unwrap();
        let entry = install(&app(), &archive(root.path(), "v2.tar.xz", &demo("2", "default")), &LAYOUT, &paths).unwrap();
        assert!(std::fs::read_to_string(entry).unwrap().contains("echo 2"));
        assert_eq!(std::fs::read_to_string(settings).unwrap(), "synthetic user choice");
    }

    #[test]
    fn a_removal_leaves_only_the_settings() {
        let (root, paths) = setup();
        install(&app(), &archive(root.path(), "v1.tar.xz", &demo("1", "default")), &LAYOUT, &paths).unwrap();
        remove(&app(), &LAYOUT, &paths).unwrap();
        let left: Vec<_> = tree_files(&paths.apps().join("umi-ocr"));
        assert_eq!(left, [PathBuf::from("data/.settings")]);
        // A reinstall finds the settings where they were.
        install(&app(), &archive(root.path(), "v1b.tar.xz", &demo("1", "default")), &LAYOUT, &paths).unwrap();
        assert!(paths.apps().join("umi-ocr/run.sh").is_file());
    }

    #[test]
    fn a_removal_without_settings_deletes_the_folder_and_a_second_one_says_so() {
        let (root, paths) = setup();
        install(&app(), &archive(root.path(), "v1.tar.xz", &demo("1", "default")), &LAYOUT, &paths).unwrap();
        std::fs::remove_file(paths.apps().join("umi-ocr/data/.settings")).unwrap();
        remove(&app(), &LAYOUT, &paths).unwrap();
        assert!(!paths.apps().join("umi-ocr").exists());
        assert!(remove(&app(), &LAYOUT, &paths).unwrap_err().contains("isn't installed"));
    }

    fn with_read_only_folders(version: &str) -> Vec<Item<'static>> {
        let mut items = demo(version, "default");
        items.push(Item::Dir("demo/lib/", 0o555));
        items.push(Item::Dir("demo/lib/deep/", 0o500));
        items.push(Item::File("demo/lib/deep/data.bin", b"deep", 0o444));
        items
    }

    #[test]
    fn folders_that_are_read_only_in_the_archive_still_update_and_remove() {
        let (root, paths) = setup();
        let folder = paths.apps().join("umi-ocr");
        install(&app(), &archive(root.path(), "v1.tar.xz", &with_read_only_folders("1")), &LAYOUT, &paths).unwrap();
        for relative in ["lib", "lib/deep"] {
            let mode = std::fs::metadata(folder.join(relative)).unwrap().permissions().mode();
            assert_eq!(mode & 0o700, 0o700, "{relative} must stay writable by its owner");
        }
        let entry = install(&app(), &archive(root.path(), "v2.tar.xz", &with_read_only_folders("2")), &LAYOUT, &paths).unwrap();
        assert!(std::fs::read_to_string(entry).unwrap().contains("echo 2"));
        assert!(!paths.apps().join(".umi-ocr.new").exists(), "staging is cleaned up");
        remove(&app(), &LAYOUT, &paths).unwrap();
        assert_eq!(tree_files(&folder), [PathBuf::from("data/.settings")]);
    }

    fn tree_files(root: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if std::fs::symlink_metadata(&path).unwrap().is_dir() {
                    stack.push(path);
                } else {
                    out.push(path.strip_prefix(root).unwrap().to_path_buf());
                }
            }
        }
        out.sort();
        out
    }

    /// Every path under `root`, links not followed, so a write anywhere in it shows as a difference.
    fn everything_under(root: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if std::fs::symlink_metadata(&path).unwrap().is_dir() {
                    stack.push(path.clone());
                }
                out.push(path);
            }
        }
        out.sort();
        out
    }

    #[test]
    fn hostile_archives_are_refused_for_their_own_reason_and_never_disturb_the_installed_copy() {
        const OUTSIDE: &str = "outside its folder";
        const LEAVES: &str = "leaves its folder";
        const TYPE: &str = "entry type the launcher doesn't accept";
        const NO_APP: &str = "doesn't contain the app";
        const NOT_ONE: &str = "isn't a single app folder";
        const TWICE: &str = "the same path twice";
        let (root, paths) = setup();
        install(&app(), &archive(root.path(), "good.tar.xz", &demo("1", "default")), &LAYOUT, &paths).unwrap();
        let entry = paths.apps().join("umi-ocr/run.sh");
        let hostile: Vec<(&str, Vec<Item>, &str)> = vec![
            ("parent path", vec![Item::Dir("demo/", 0o755), Item::File("demo/../escape", b"x", 0o644)], OUTSIDE),
            ("absolute path", vec![Item::File("/tmp/escape", b"x", 0o644)], OUTSIDE),
            ("absolute link", vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"x", 0o755), Item::Symlink("demo/etc", "/etc")], LEAVES),
            (
                "link out of the folder",
                vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"x", 0o755), Item::Symlink("demo/up", "../..")],
                LEAVES,
            ),
            ("hard link", vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"x", 0o755), Item::Hardlink("demo/h", "demo/run.sh")], TYPE),
            ("no entry script", vec![Item::Dir("demo/", 0o755), Item::File("demo/other.sh", b"x", 0o755)], NO_APP),
            ("entry is a link", vec![Item::Dir("demo/", 0o755), Item::File("demo/real", b"x", 0o755), Item::Symlink("demo/run.sh", "real")], NO_APP),
            ("two top folders", vec![Item::File("a/run.sh", b"x", 0o755), Item::File("b/run.sh", b"x", 0o755)], NOT_ONE),
            ("no folder at all", vec![Item::File("run.sh", b"x", 0o755)], NOT_ONE),
            // The same hostile shapes behind a leading `./` must still be refused for the same reason.
            ("dot then parent path", vec![Item::Dir("./demo/", 0o755), Item::File("./demo/../escape", b"x", 0o644)], OUTSIDE),
            ("dot then parent of the root", vec![Item::Dir("./", 0o755), Item::File("./../escape", b"x", 0o644)], OUTSIDE),
            ("dot entry then absolute path", vec![Item::Dir("./", 0o755), Item::File("/tmp/escape", b"x", 0o644)], OUTSIDE),
            (
                "dot then absolute link",
                vec![Item::Dir("./demo/", 0o755), Item::File("./demo/run.sh", b"x", 0o755), Item::Symlink("./demo/etc", "/etc")],
                LEAVES,
            ),
            (
                "dot then link out of the folder",
                vec![Item::Dir("./demo/", 0o755), Item::File("./demo/run.sh", b"x", 0o755), Item::Symlink("./demo/up", "../..")],
                LEAVES,
            ),
            (
                "dot then hard link",
                vec![Item::Dir("./demo/", 0o755), Item::File("./demo/run.sh", b"x", 0o755), Item::Hardlink("./demo/h", "./demo/run.sh")],
                TYPE,
            ),
            (
                "windows drive path",
                vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"x", 0o755), Item::File("C:\\x", b"x", 0o644)],
                OUTSIDE,
            ),
            (
                "windows drive path with slash (on Linux just a second top folder)",
                vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"x", 0o755), Item::File("C:/x", b"x", 0o644)],
                NOT_ONE,
            ),
            (
                "windows share path",
                vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"x", 0o755), Item::File("\\\\server\\share\\x", b"x", 0o644)],
                OUTSIDE,
            ),
            ("leading backslash", vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"x", 0o755), Item::File("\\x", b"x", 0o644)], OUTSIDE),
            (
                "backslash climbing out",
                vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"x", 0o755), Item::File("demo\\..\\..\\x", b"x", 0o644)],
                OUTSIDE,
            ),
            (
                "same file twice",
                vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"x", 0o755), Item::File("demo/run.sh", b"y", 0o755)],
                TWICE,
            ),
            (
                "same file with and without dot",
                vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"x", 0o755), Item::File("./demo/run.sh", b"y", 0o755)],
                TWICE,
            ),
            (
                "same file with a dot in the middle",
                vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"x", 0o755), Item::File("demo/./run.sh", b"y", 0o755)],
                TWICE,
            ),
            (
                "same file with a doubled dot",
                vec![Item::Dir("demo/", 0o755), Item::File("./demo/run.sh", b"x", 0o755), Item::File("././demo/run.sh", b"y", 0o755)],
                TWICE,
            ),
            ("dot in the middle then parent", vec![Item::Dir("demo/", 0o755), Item::File("demo/./../escape", b"x", 0o644)], OUTSIDE),
        ];
        let before = everything_under(root.path());
        for (label, items, reason) in hostile {
            let file = archive(root.path(), "bad.tar.xz", &items);
            let error = install(&app(), &file, &LAYOUT, &paths).expect_err(label);
            assert!(error.contains(reason), "{label} was refused for another reason: {error}");
            assert!(std::fs::read_to_string(&entry).unwrap().contains("echo 1"), "{label} disturbed the installed copy");
            assert!(!Path::new("/tmp/escape").exists(), "{label} wrote outside the folder");
            let mut now = everything_under(root.path());
            now.retain(|path| path != &file);
            assert_eq!(now, before.iter().filter(|path| *path != &file).cloned().collect::<Vec<_>>(), "{label} left something behind");
        }
    }

    #[test]
    fn a_truncated_download_fails_without_touching_the_installed_copy() {
        let (root, paths) = setup();
        install(&app(), &archive(root.path(), "good.tar.xz", &demo("1", "default")), &LAYOUT, &paths).unwrap();
        let whole = archive(root.path(), "v2.tar.xz", &demo("2", "default"));
        let bytes = std::fs::read(&whole).unwrap();
        std::fs::write(&whole, &bytes[..bytes.len() - 24]).unwrap();
        assert!(install(&app(), &whole, &LAYOUT, &paths).is_err());
        assert!(std::fs::read_to_string(paths.apps().join("umi-ocr/run.sh")).unwrap().contains("echo 1"));
        assert!(install(&app(), &root.path().join("missing.tar.xz"), &LAYOUT, &paths).is_err());
    }

    #[test]
    fn the_reviewed_umi_ocr_layout_installs_its_entry_and_leaves_its_settings_on_removal() {
        let (root, paths) = setup();
        let items = [
            Item::Dir("Umi-OCR/", 0o755),
            Item::File("Umi-OCR/umi-ocr.sh", b"#!/bin/sh\n", 0o755),
            Item::File("Umi-OCR/UmiOCR-data/.settings", b"default", 0o644),
        ];
        let entry = install(&app(), &archive(root.path(), "umi.tar.xz", &items), &UMI_OCR_LAYOUT, &paths).unwrap();
        assert_eq!(entry, paths.apps().join("umi-ocr/umi-ocr.sh"));
        std::fs::write(paths.apps().join("umi-ocr/UmiOCR-data/.settings"), "mine").unwrap();
        remove(&app(), &UMI_OCR_LAYOUT, &paths).unwrap();
        assert_eq!(std::fs::read_to_string(paths.apps().join("umi-ocr/UmiOCR-data/.settings")).unwrap(), "mine");
    }

    fn umi_items(engine: &'static str) -> Vec<Item<'static>> {
        vec![
            Item::Dir("Umi-OCR/", 0o755),
            Item::File("Umi-OCR/umi-ocr.sh", b"#!/bin/sh\n", 0o755),
            Item::Dir("Umi-OCR/UmiOCR-data/", 0o755),
            Item::File("Umi-OCR/UmiOCR-data/themes.json", b"{\"shipped\":1}", 0o644),
            Item::Dir("Umi-OCR/UmiOCR-data/plugins/", 0o755),
            Item::Dir("Umi-OCR/UmiOCR-data/plugins/linux_x64_PaddleOCR-json_v141/", 0o755),
            Item::File("Umi-OCR/UmiOCR-data/plugins/linux_x64_PaddleOCR-json_v141/run.sh", engine.as_bytes(), 0o755),
        ]
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn an_update_and_a_removal_keep_every_file_umi_ocr_documents_as_the_users() {
        let (root, paths) = setup();
        let data = paths.apps().join("umi-ocr/UmiOCR-data");
        let outside = root.path().join("outside");
        write(&outside.join("keep.txt"), "not ours");
        install(&app(), &archive(root.path(), "v1.tar.xz", &umi_items("engine 1")), &UMI_OCR_LAYOUT, &paths).unwrap();
        write(&data.join(".settings"), "settings");
        write(&data.join(".pre_settings"), "language and port");
        write(&data.join("themes.json"), "{\"mine\":1}");
        write(&data.join("logs/log.txt"), "diagnostics");
        write(&data.join("plugins/my_engine/models/m.bin"), "model");
        std::os::unix::fs::symlink("m.bin", data.join("plugins/my_engine/models/m.link")).unwrap();
        std::os::unix::fs::symlink(&outside, data.join("plugins/my_engine/outside")).unwrap();
        let before = std::fs::metadata(data.join("plugins/my_engine/models/m.bin")).unwrap().permissions().mode();

        let entry = install(&app(), &archive(root.path(), "v2.tar.xz", &umi_items("engine 2")), &UMI_OCR_LAYOUT, &paths).unwrap();

        assert!(std::fs::read_to_string(data.join("plugins/linux_x64_PaddleOCR-json_v141/run.sh")).unwrap().contains("engine 2"));
        assert!(entry.is_file());
        for (file, text) in [(".settings", "settings"), (".pre_settings", "language and port"), ("themes.json", "{\"mine\":1}")] {
            assert_eq!(std::fs::read_to_string(data.join(file)).unwrap(), text, "{file}");
        }
        assert_eq!(std::fs::read_to_string(data.join("plugins/my_engine/models/m.bin")).unwrap(), "model");
        assert_eq!(std::fs::metadata(data.join("plugins/my_engine/models/m.bin")).unwrap().permissions().mode(), before);
        assert_eq!(std::fs::read_link(data.join("plugins/my_engine/models/m.link")).unwrap(), Path::new("m.bin"));
        assert_eq!(std::fs::read_link(data.join("plugins/my_engine/outside")).unwrap(), outside, "a link is carried as a link, never followed");
        assert!(!data.join("logs").exists(), "diagnostics belong to the old copy");

        remove(&app(), &UMI_OCR_LAYOUT, &paths).unwrap();
        let mut expected: Vec<PathBuf> = [
            ".pre_settings",
            ".settings",
            "plugins/my_engine/models/m.bin",
            "plugins/my_engine/models/m.link",
            "plugins/my_engine/outside",
            "themes.json",
        ]
        .iter()
        .map(|file| Path::new("UmiOCR-data").join(file))
        .collect();
        expected.sort();
        assert_eq!(tree_files(&paths.apps().join("umi-ocr")), expected);
        assert_eq!(std::fs::read_to_string(outside.join("keep.txt")).unwrap(), "not ours", "a removal never follows a link out of the folder");
    }

    #[test]
    fn a_folder_the_new_release_ships_too_is_merged_and_a_file_with_the_same_name_stops_the_update() {
        let (root, paths) = setup();
        let data = paths.apps().join("umi-ocr/UmiOCR-data");
        install(&app(), &archive(root.path(), "v1.tar.xz", &umi_items("engine 1")), &UMI_OCR_LAYOUT, &paths).unwrap();
        write(&data.join("plugins/extra/mine.txt"), "mine");
        write(&data.join("plugins/other/mine.txt"), "mine");
        let mut items = umi_items("engine 2");
        items.push(Item::Dir("Umi-OCR/UmiOCR-data/plugins/extra/", 0o755));
        items.push(Item::File("Umi-OCR/UmiOCR-data/plugins/extra/shipped.txt", b"shipped", 0o644));
        install(&app(), &archive(root.path(), "v2.tar.xz", &items), &UMI_OCR_LAYOUT, &paths).unwrap();
        assert_eq!(std::fs::read_to_string(data.join("plugins/extra/mine.txt")).unwrap(), "mine", "the user's file lands next to the new one");
        assert!(data.join("plugins/extra/shipped.txt").is_file());
        assert!(data.join("plugins/other/mine.txt").is_file(), "the other entry is carried");
        // A file the new release ships under the same name as the user's: neither replaces the
        // other in silence; the update stops and names it, and the installed copy is as it was.
        write(&data.join("plugins/single.txt"), "mine");
        let mut clashing = umi_items("engine 3");
        clashing.push(Item::File("Umi-OCR/UmiOCR-data/plugins/single.txt", b"shipped", 0o644));
        let error = install(&app(), &archive(root.path(), "v3.tar.xz", &clashing), &UMI_OCR_LAYOUT, &paths).unwrap_err();
        assert!(error.contains("plugins/single.txt") && error.contains("the new release ships this name"), "{error}");
        assert!(std::fs::read_to_string(data.join("plugins/linux_x64_PaddleOCR-json_v141/run.sh")).unwrap().contains("engine 2"));
        assert_eq!(std::fs::read_to_string(data.join("plugins/single.txt")).unwrap(), "mine");
        assert!(!paths.apps().join(".umi-ocr.new").exists());
    }

    #[test]
    fn a_user_folder_too_deep_to_carry_stops_the_update_and_keeps_the_installed_copy() {
        let (root, paths) = setup();
        let data = paths.apps().join("umi-ocr/UmiOCR-data");
        install(&app(), &archive(root.path(), "v1.tar.xz", &umi_items("engine 1")), &UMI_OCR_LAYOUT, &paths).unwrap();
        let mut deep = data.join("plugins/deep");
        for _ in 0..(MAX_CARRY_DEPTH + 2) {
            deep.push("d");
        }
        std::fs::create_dir_all(&deep).unwrap();
        let error = install(&app(), &archive(root.path(), "v2.tar.xz", &umi_items("engine 2")), &UMI_OCR_LAYOUT, &paths).unwrap_err();
        assert!(error.contains("couldn't keep") && error.contains("nested deeper"), "{error}");
        assert!(std::fs::read_to_string(data.join("plugins/linux_x64_PaddleOCR-json_v141/run.sh")).unwrap().contains("engine 1"));
        assert!(deep.is_dir() && !paths.apps().join(".umi-ocr.new").exists());
    }

    #[test]
    fn a_settings_file_the_user_keeps_elsewhere_stays_a_link_through_an_update_and_a_removal() {
        let (root, paths) = setup();
        let data = paths.apps().join("umi-ocr/UmiOCR-data");
        let elsewhere = root.path().join("synced");
        write(&elsewhere.join("settings"), "mine");
        install(&app(), &archive(root.path(), "v1.tar.xz", &umi_items("engine 1")), &UMI_OCR_LAYOUT, &paths).unwrap();
        std::os::unix::fs::symlink(elsewhere.join("settings"), data.join(".settings")).unwrap();
        install(&app(), &archive(root.path(), "v2.tar.xz", &umi_items("engine 2")), &UMI_OCR_LAYOUT, &paths).unwrap();
        assert_eq!(std::fs::read_link(data.join(".settings")).unwrap(), elsewhere.join("settings"));
        remove(&app(), &UMI_OCR_LAYOUT, &paths).unwrap();
        assert_eq!(std::fs::read_link(data.join(".settings")).unwrap(), elsewhere.join("settings"));
        assert_eq!(std::fs::read_to_string(elsewhere.join("settings")).unwrap(), "mine");
    }

    #[test]
    fn a_read_only_folder_of_the_user_does_not_leave_the_whole_old_copy_behind() {
        let (root, paths) = setup();
        let data = paths.apps().join("umi-ocr/UmiOCR-data");
        install(&app(), &archive(root.path(), "v1.tar.xz", &umi_items("engine 1")), &UMI_OCR_LAYOUT, &paths).unwrap();
        write(&data.join("plugins/mine/locked/data.bin"), "data");
        std::fs::set_permissions(data.join("plugins/mine/locked"), std::fs::Permissions::from_mode(0o555)).unwrap();
        install(&app(), &archive(root.path(), "v2.tar.xz", &umi_items("engine 2")), &UMI_OCR_LAYOUT, &paths).unwrap();
        assert_eq!(std::fs::read_to_string(data.join("plugins/mine/locked/data.bin")).unwrap(), "data");
        let mode = std::fs::metadata(data.join("plugins/mine/locked")).unwrap().permissions().mode();
        assert_eq!(mode & 0o700, 0o700, "the carried folder is writable by its owner, so it can be updated and removed later");
        let names: Vec<_> = std::fs::read_dir(paths.apps()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(names, [OsStr::new("umi-ocr")], "the replaced copy must be gone, not parked in a backup folder");
    }

    #[test]
    fn a_plugins_folder_kept_on_another_disk_stays_a_link_and_its_content_is_never_touched() {
        let (root, paths) = setup();
        let data = paths.apps().join("umi-ocr/UmiOCR-data");
        let disk = root.path().join("other-disk-plugins");
        write(&disk.join("my_engine/model.bin"), "model");
        write(&disk.join("linux_x64_PaddleOCR-json_v141/run.sh"), "old engine");
        install(&app(), &archive(root.path(), "v1.tar.xz", &umi_items("engine 1")), &UMI_OCR_LAYOUT, &paths).unwrap();
        std::fs::remove_dir_all(data.join("plugins")).unwrap();
        std::os::unix::fs::symlink(&disk, data.join("plugins")).unwrap();
        install(&app(), &archive(root.path(), "v2.tar.xz", &umi_items("engine 2")), &UMI_OCR_LAYOUT, &paths).unwrap();
        assert_eq!(std::fs::read_link(data.join("plugins")).unwrap(), disk, "the folder is still where the user put it");
        assert_eq!(std::fs::read_to_string(disk.join("my_engine/model.bin")).unwrap(), "model");
        assert_eq!(std::fs::read_to_string(disk.join("linux_x64_PaddleOCR-json_v141/run.sh")).unwrap(), "old engine");
        remove(&app(), &UMI_OCR_LAYOUT, &paths).unwrap();
        assert_eq!(std::fs::read_link(data.join("plugins")).unwrap(), disk, "a removal leaves the link");
        assert_eq!(std::fs::read_to_string(disk.join("my_engine/model.bin")).unwrap(), "model");
        assert!(data.join("themes.json").exists());
        assert!(!data.join("py_src").exists() && !paths.apps().join("umi-ocr/umi-ocr.sh").exists(), "the program is gone");
    }

    #[test]
    fn a_user_folder_kept_elsewhere_as_a_link_carries_what_is_under_it_without_reading_it() {
        let (root, paths) = setup();
        let disk = root.path().join("other-disk-data");
        write(&disk.join("characters/mine.txt"), "mine");
        write(&disk.join("presets/Creative.yaml"), "mine");
        let layout = ArchiveLayout {
            entry: "run.sh",
            keep: &[],
            user_folders: &[
                UserFolder { path: "user_data", shipped: &["characters", "presets"] },
                UserFolder { path: "user_data/characters", shipped: &["Example.yaml"] },
                UserFolder { path: "user_data/presets", shipped: &["Creative.yaml"] },
            ],
            libraries: &[],
            plain_path_only: false,
        };
        let items = |version: &str| {
            let script: &'static [u8] = Box::leak(format!("#!/bin/sh\necho {version}\n").into_bytes().into_boxed_slice());
            vec![
                Item::Dir("demo/", 0o755),
                Item::File("demo/run.sh", script, 0o755),
                Item::Dir("demo/user_data/", 0o755),
                Item::Dir("demo/user_data/characters/", 0o755),
                Item::File("demo/user_data/characters/Example.yaml", b"shipped", 0o644),
                Item::Dir("demo/user_data/presets/", 0o755),
                Item::File("demo/user_data/presets/Creative.yaml", b"shipped", 0o644),
            ]
        };
        install(&app(), &archive(root.path(), "v1.tar.xz", &items("1")), &layout, &paths).unwrap();
        let folder = paths.apps().join("umi-ocr");
        // The user moves the whole folder to another disk and adds entries in the subfolders.
        std::fs::remove_dir_all(folder.join("user_data")).unwrap();
        std::os::unix::fs::symlink(&disk, folder.join("user_data")).unwrap();
        install(&app(), &archive(root.path(), "v2.tar.xz", &items("2")), &layout, &paths)
            .expect("a folder the user keeps elsewhere as a link updates through the link, not against it");
        assert!(std::fs::read_to_string(folder.join("run.sh")).unwrap().contains("echo 2"), "the program is updated");
        assert_eq!(std::fs::read_link(folder.join("user_data")).unwrap(), disk, "the folder is still where the user put it");
        assert_eq!(std::fs::read_to_string(disk.join("characters/mine.txt")).unwrap(), "mine", "nothing under the link was read or changed");
        assert_eq!(std::fs::read_to_string(disk.join("presets/Creative.yaml")).unwrap(), "mine");
        assert!(!paths.apps().join(".umi-ocr.new").exists());
    }

    #[test]
    fn a_kept_file_under_a_linked_user_folder_survives_an_update() {
        let (root, paths) = setup();
        let disk = root.path().join("other-disk-data");
        write(&disk.join("characters/mine.txt"), "mine");
        write(&disk.join("presets/Creative.yaml"), "mine");
        let layout = ArchiveLayout {
            entry: "run.sh",
            keep: &["user_data/presets/Creative.yaml"],
            user_folders: &[
                UserFolder { path: "user_data", shipped: &["characters", "presets"] },
                UserFolder { path: "user_data/characters", shipped: &["Example.yaml"] },
                UserFolder { path: "user_data/presets", shipped: &["Creative.yaml"] },
            ],
            libraries: &[],
            plain_path_only: false,
        };
        let items = |version: &str| {
            let script: &'static [u8] = Box::leak(format!("#!/bin/sh\necho {version}\n").into_bytes().into_boxed_slice());
            vec![
                Item::Dir("demo/", 0o755),
                Item::File("demo/run.sh", script, 0o755),
                Item::Dir("demo/user_data/", 0o755),
                Item::Dir("demo/user_data/characters/", 0o755),
                Item::File("demo/user_data/characters/Example.yaml", b"shipped", 0o644),
                Item::Dir("demo/user_data/presets/", 0o755),
                Item::File("demo/user_data/presets/Creative.yaml", b"shipped", 0o644),
            ]
        };
        install(&app(), &archive(root.path(), "v1.tar.xz", &items("1")), &layout, &paths).unwrap();
        let folder = paths.apps().join("umi-ocr");
        // The user moves the whole folder to another disk and adds entries in the subfolders.
        std::fs::remove_dir_all(folder.join("user_data")).unwrap();
        std::os::unix::fs::symlink(&disk, folder.join("user_data")).unwrap();
        install(&app(), &archive(root.path(), "v2.tar.xz", &items("2")), &layout, &paths)
            .expect("a folder the user keeps elsewhere as a link updates through the link, not against it");
        assert!(std::fs::read_to_string(folder.join("run.sh")).unwrap().contains("echo 2"), "the program is updated");
        assert_eq!(std::fs::read_link(folder.join("user_data")).unwrap(), disk, "the folder is still where the user put it");
        assert_eq!(std::fs::read_to_string(disk.join("characters/mine.txt")).unwrap(), "mine", "nothing under the link was read or changed");
        assert_eq!(std::fs::read_to_string(disk.join("presets/Creative.yaml")).unwrap(), "mine");
        assert!(!paths.apps().join(".umi-ocr.new").exists());
    }

    #[test]
    fn chained_links_that_leave_the_folder_only_together_are_refused() {
        let (root, paths) = setup();
        install(&app(), &archive(root.path(), "good.tar.xz", &demo("1", "default")), &LAYOUT, &paths).unwrap();
        let entry = paths.apps().join("umi-ocr/run.sh");
        // Each link stays inside by its own text; together `b` reaches outside through `a`.
        let chained = |first: Item<'static>, second: Item<'static>| {
            vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"x", 0o755), Item::Dir("demo/dir/", 0o755), first, second]
        };
        let a = || Item::Symlink("demo/dir/a", "..");
        let b = || Item::Symlink("demo/b", "dir/a/../..");
        for (label, items) in [("a then b", chained(a(), b())), ("b then a", chained(b(), a()))] {
            let mut before = everything_under(root.path());
            before.retain(|path| path != &root.path().join("bad.tar.gz"));
            let error = install(&app(), &gzip(root.path(), "bad.tar.gz", &tar_bytes(&items)), &LAYOUT, &paths).unwrap_err();
            assert!(error.contains("leaves its folder"), "{label}: {error}");
            assert!(std::fs::read_to_string(&entry).unwrap().contains("echo 1"), "{label} disturbed the installed copy");
            assert!(!root.path().join("escape").exists(), "{label} wrote outside the folder");
            let mut now = everything_under(root.path());
            now.retain(|path| path != &root.path().join("bad.tar.gz"));
            assert_eq!(now, before, "{label} left something behind");
            assert!(!paths.apps().join(".umi-ocr.new").exists(), "{label} left the staging folder");
        }
        // A chain that stays inside is still accepted: `c` reaches the program through `a`.
        let inside = chained(a(), Item::Symlink("demo/c", "dir/a/run.sh"));
        install(&app(), &gzip(root.path(), "ok.tar.gz", &tar_bytes(&inside)), &LAYOUT, &paths).unwrap();
        assert_eq!(std::fs::read(paths.apps().join("umi-ocr/c")).unwrap(), b"x");
    }

    #[test]
    fn a_fifo_among_the_users_files_stops_the_update_and_is_named() {
        let (root, paths) = setup();
        let data = paths.apps().join("umi-ocr/UmiOCR-data");
        install(&app(), &archive(root.path(), "v1.tar.xz", &umi_items("engine 1")), &UMI_OCR_LAYOUT, &paths).unwrap();
        std::fs::create_dir_all(data.join("plugins/mine")).unwrap();
        assert!(Command::new("mkfifo").arg(data.join("plugins/mine/pipe")).status().unwrap().success());
        let error = install(&app(), &archive(root.path(), "v2.tar.xz", &umi_items("engine 2")), &UMI_OCR_LAYOUT, &paths).unwrap_err();
        assert!(error.contains("plugins/mine/pipe") && error.contains("can't be kept"), "{error}");
        assert!(std::fs::read_to_string(data.join("plugins/linux_x64_PaddleOCR-json_v141/run.sh")).unwrap().contains("engine 1"));
    }

    #[test]
    fn user_files_are_linked_without_taking_space_and_copied_whole_where_links_are_not_possible() {
        use std::os::unix::fs::MetadataExt;
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join("old");
        write(&old.join("models/m.bin"), "model");
        std::fs::set_permissions(old.join("models/m.bin"), std::fs::Permissions::from_mode(0o640)).unwrap();
        carry_tree(&old, &dir.path().join("linked"), 0).unwrap();
        let linked = std::fs::metadata(dir.path().join("linked/models/m.bin")).unwrap();
        assert_eq!(linked.ino(), std::fs::metadata(old.join("models/m.bin")).unwrap().ino(), "a link, not a second copy of the bytes");
        let refuse = |_: &Path, _: &Path| Err(std::io::Error::other("no links on this filesystem"));
        carry_tree_via(&old, &dir.path().join("copied"), 0, &refuse).unwrap();
        let copied = std::fs::metadata(dir.path().join("copied/models/m.bin")).unwrap();
        assert_ne!(copied.ino(), linked.ino());
        assert_eq!(std::fs::read_to_string(dir.path().join("copied/models/m.bin")).unwrap(), "model");
        assert_eq!(copied.permissions().mode() & 0o777, 0o640);
    }

    #[test]
    fn a_recipe_that_names_a_path_outside_the_folder_is_refused_before_anything_is_touched() {
        let (root, paths) = setup();
        let good = archive(root.path(), "v1.tar.xz", &demo("1", "default"));
        let hostile: [ArchiveLayout; 4] = [
            ArchiveLayout { entry: "run.sh", keep: &["../data/.settings"], user_folders: &[], libraries: &[], plain_path_only: false },
            ArchiveLayout { entry: "run.sh", keep: &["/etc/passwd"], user_folders: &[], libraries: &[], plain_path_only: false },
            ArchiveLayout {
                entry: "run.sh",
                keep: &[],
                user_folders: &[UserFolder { path: "plugins/../..", shipped: &[] }],
                libraries: &[],
                plain_path_only: false,
            },
            ArchiveLayout {
                entry: "run.sh",
                keep: &[],
                user_folders: &[UserFolder { path: "plugins", shipped: &["a/b"] }],
                libraries: &[],
                plain_path_only: false,
            },
        ];
        for layout in &hostile {
            assert!(install(&app(), &good, layout, &paths).unwrap_err().contains("outside the app folder"));
        }
        install(&app(), &good, &LAYOUT, &paths).unwrap();
        for layout in &hostile {
            assert!(remove(&app(), layout, &paths).unwrap_err().contains("outside the app folder"));
        }
        assert!(paths.apps().join("umi-ocr/run.sh").is_file(), "a refused removal deletes nothing");
    }

    #[test]
    fn a_file_swapped_for_a_link_after_the_check_is_not_copied() {
        let dir = tempfile::tempdir().unwrap();
        let secret = dir.path().join("secret");
        std::fs::write(&secret, "secret").unwrap();
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&secret, &link).unwrap();
        assert!(copy_file_without_links(&link, &dir.path().join("copy")).is_err());
        assert!(!dir.path().join("copy").exists());
        std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o640)).unwrap();
        copy_file_without_links(&secret, &dir.path().join("copy")).unwrap();
        assert_eq!(std::fs::read_to_string(dir.path().join("copy")).unwrap(), "secret");
        assert_eq!(std::fs::metadata(dir.path().join("copy")).unwrap().permissions().mode() & 0o777, 0o640);
    }

    #[test]
    fn data_after_the_end_of_the_archive_is_read_only_up_to_the_limit() {
        struct Counting<R>(R, u64);
        impl<R: Read> Read for Counting<R> {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                if self.1 > 64 * 1024 * 1024 {
                    return Err(std::io::Error::other("read without limit"));
                }
                let read = self.0.read(buf)?;
                self.1 += read as u64;
                Ok(read)
            }
        }
        // A stream that never ends is refused after one byte more than the limit.
        let mut endless = Counting(std::io::repeat(0), 0);
        assert!(drain_after_end(&mut endless, 1000).unwrap_err().contains("after its end"));
        assert_eq!(endless.1, 1001);
        assert!(drain_after_end(&mut std::io::Cursor::new(vec![0u8; 1000]), 1000).is_ok());
    }

    #[test]
    fn an_archive_with_a_long_tail_after_its_end_is_refused_and_the_normal_padding_is_not() {
        let (root, paths) = setup();
        install(&app(), &archive(root.path(), "good.tar.xz", &demo("1", "default")), &LAYOUT, &paths).unwrap();
        let entry = paths.apps().join("umi-ocr/run.sh");
        let with_tail = |name: &str, tail: u64| {
            let mut bytes = tar_bytes(&demo("2", "default"));
            bytes.resize(bytes.len() + usize::try_from(tail).unwrap(), 0);
            compress(root.path(), name, &bytes)
        };
        let error = install(&app(), &with_tail("long.tar.xz", MAX_TRAILING_BYTES + 1), &LAYOUT, &paths).unwrap_err();
        assert!(error.contains("after its end"), "{error}");
        assert!(std::fs::read_to_string(&entry).unwrap().contains("echo 1"), "the installed copy is untouched");
        assert!(!paths.apps().join(".umi-ocr.new").exists());
        // GNU tar pads to 10 KiB.
        install(&app(), &with_tail("padded.tar.xz", 10 * 1024), &LAYOUT, &paths).unwrap();
        assert!(std::fs::read_to_string(&entry).unwrap().contains("echo 2"));
    }

    fn many_files(count: usize) -> Vec<u8> {
        let names: Vec<String> = (0..count.saturating_sub(2)).map(|n| format!("demo/f{n}")).collect();
        let mut items = vec![Item::Dir("demo/", 0o755), Item::File("demo/run.sh", b"#!/bin/sh\necho 2\n", 0o755)];
        items.extend(names.iter().map(|name| Item::File(name, b"", 0o644)));
        tar_bytes(&items)
    }

    #[test]
    fn an_install_that_could_not_start_is_refused_before_the_download() {
        let root = tempfile::tempdir().unwrap();
        let libs = root.path().join("lib");
        std::fs::create_dir(&libs).unwrap();
        let dirs = [libs.as_path()];
        let layout = &UMI_OCR_LAYOUT;
        assert_eq!(missing_libraries(layout, &dirs).len(), layout.libraries.len());
        // The start of an ELF header: 64-bit, little-endian, x86-64 (or 32-bit x86 with `class` 1).
        let elf = |class: u8, data: u8, machine: u16| {
            let mut header = vec![0x7f, b'E', b'L', b'F', class, data];
            header.resize(18, 0);
            header.extend(machine.to_le_bytes());
            header
        };
        // Each field alone: 32-bit, big-endian, another machine (aarch64), and too short to read.
        for (wrong, header) in
            [("32-bit", elf(1, 1, 0x3e)), ("big-endian", elf(2, 2, 0x3e)), ("aarch64", elf(2, 1, 0xb7)), ("short", elf(2, 1, 0x3e)[..19].to_vec())]
        {
            for library in layout.libraries {
                std::fs::write(libs.join(library.file), &header).unwrap();
            }
            assert_eq!(missing_libraries(layout, &dirs).len(), layout.libraries.len(), "a {wrong} file can't be loaded");
        }
        for library in layout.libraries {
            std::fs::write(libs.join(library.file), elf(2, 1, 0x3e)).unwrap();
        }
        assert!(missing_libraries(layout, &dirs).is_empty());
        std::fs::remove_file(libs.join(layout.libraries[0].file)).unwrap();
        let missing: Vec<&str> = missing_libraries(layout, &dirs).iter().map(|library| library.file).collect();
        assert_eq!(missing, [layout.libraries[0].file]);

        // A data folder with a space is refused for an entry that can't quote its own path.
        let spaced = tempfile::tempdir().unwrap();
        let paths = Paths::under(&spaced.path().join("My Apps"));
        assert!(check_system(&app(), layout, &paths).unwrap_err().contains("without spaces"));
        let tolerant = ArchiveLayout { plain_path_only: false, libraries: &[], ..LAYOUT };
        assert!(check_system(&app(), &tolerant, &paths).is_ok());
        assert!(!plain_text_path(Path::new("/data/a*b/apps")));
    }

    #[test]
    fn the_entry_limit_stops_the_archive_one_entry_past_it_and_not_before() {
        let (root, paths) = setup();
        install(&app(), &archive(root.path(), "good.tar.xz", &demo("1", "default")), &LAYOUT, &paths).unwrap();
        let entry = paths.apps().join("umi-ocr/run.sh");
        let error = install(&app(), &compress(root.path(), "more.tar.xz", &many_files(MAX_ENTRIES + 1)), &LAYOUT, &paths).unwrap_err();
        assert!(error.contains("too many entries"), "{error}");
        assert!(std::fs::read_to_string(&entry).unwrap().contains("echo 1") && !paths.apps().join(".umi-ocr.new").exists());
        install(&app(), &compress(root.path(), "exact.tar.xz", &many_files(MAX_ENTRIES)), &LAYOUT, &paths).unwrap();
        assert!(std::fs::read_to_string(&entry).unwrap().contains("echo 2"));
    }

    #[test]
    fn the_size_limit_is_read_from_the_header_before_any_data_is_unpacked() {
        let (root, paths) = setup();
        install(&app(), &archive(root.path(), "good.tar.xz", &demo("1", "default")), &LAYOUT, &paths).unwrap();
        let header_of = |size: u64| {
            let mut header = tar::Header::new_gnu();
            header.set_path("demo/big.bin").unwrap();
            header.set_entry_type(tar::EntryType::Regular);
            header.set_size(size);
            header.set_mode(0o644);
            header.set_cksum();
            header.as_bytes().to_vec()
        };
        // A header alone, with no data behind it: only the limit can be the reason for this error.
        let over = compress(root.path(), "over.tar.xz", &header_of(MAX_UNPACKED_BYTES + 1));
        let error = install(&app(), &over, &LAYOUT, &paths).unwrap_err();
        assert!(error.contains("larger than the reviewed limit"), "{error}");
        // Exactly at the limit the header passes, and the missing data is what fails: unpacking starts.
        let at = compress(root.path(), "at.tar.xz", &header_of(MAX_UNPACKED_BYTES));
        let error = install(&app(), &at, &LAYOUT, &paths).unwrap_err();
        assert!(error.starts_with("couldn't unpack an archive entry"), "the header passed the limit and the missing data stopped it: {error}");
        assert!(std::fs::read_to_string(paths.apps().join("umi-ocr/run.sh")).unwrap().contains("echo 1"));
    }

    fn gzip(dir: &Path, name: &str, tar_bytes: &[u8]) -> PathBuf {
        let out = dir.join(name);
        let mut encoder = flate2::write::GzEncoder::new(std::fs::File::create(&out).unwrap(), flate2::Compression::fast());
        encoder.write_all(tar_bytes).unwrap();
        encoder.finish().unwrap();
        out
    }

    #[test]
    fn a_tar_gz_installs_like_a_tar_xz_and_the_format_comes_from_the_first_bytes_not_the_name() {
        let (root, paths) = setup();
        let bytes = tar_bytes(&demo("1", "default"));
        let entry = install(&app(), &gzip(root.path(), "demo-1.tar.gz", &bytes), &LAYOUT, &paths).unwrap();
        assert!(std::fs::metadata(&entry).unwrap().permissions().mode() & 0o111 != 0, "the entry must be executable");
        assert_eq!(std::fs::read(paths.apps().join("umi-ocr/lib/libx.so")).unwrap(), b"lib");
        assert!(!paths.apps().join(".umi-ocr.new").exists(), "staging is cleaned up");
        // A gzip file called .tar.xz and an xz file called .tar.gz are read by what they are.
        install(&app(), &gzip(root.path(), "really-gzip.tar.xz", &tar_bytes(&demo("2", "default"))), &LAYOUT, &paths).unwrap();
        assert!(std::fs::read_to_string(paths.apps().join("umi-ocr/run.sh")).unwrap().contains("echo 2"));
        install(&app(), &compress(root.path(), "really-xz.tar.gz", &tar_bytes(&demo("3", "default"))), &LAYOUT, &paths).unwrap();
        assert!(std::fs::read_to_string(paths.apps().join("umi-ocr/run.sh")).unwrap().contains("echo 3"));
    }

    #[test]
    fn a_damaged_or_extended_gzip_is_refused_and_the_installed_copy_stays() {
        let (root, paths) = setup();
        install(&app(), &gzip(root.path(), "v1.tar.gz", &tar_bytes(&demo("1", "default"))), &LAYOUT, &paths).unwrap();
        let good = std::fs::read(gzip(root.path(), "v2.tar.gz", &tar_bytes(&demo("2", "default")))).unwrap();
        let mut cases: Vec<(&str, Vec<u8>)> = Vec::new();
        cases.push(("truncated", good[..good.len() - 12].to_vec()));
        let mut flipped = good.clone();
        let middle = flipped.len() / 2;
        flipped[middle] ^= 0xff;
        cases.push(("corrupt", flipped));
        let mut trailing = good.clone();
        trailing.extend_from_slice(b"extra bytes after the end");
        cases.push(("trailing bytes", trailing));
        let mut second = good.clone();
        second.extend_from_slice(&good);
        cases.push(("a second gzip member", second));
        for (what, bytes) in cases {
            let file = root.path().join("bad.tar.gz");
            std::fs::write(&file, bytes).unwrap();
            assert!(install(&app(), &file, &LAYOUT, &paths).is_err(), "{what} must be refused");
            assert!(
                std::fs::read_to_string(paths.apps().join("umi-ocr/run.sh")).unwrap().contains("echo 1"),
                "{what} left the installed copy changed"
            );
            assert!(!paths.apps().join(".umi-ocr.new").exists(), "{what} left the staging folder");
        }
    }

    #[test]
    fn a_link_may_climb_inside_the_folder_and_never_out_of_it() {
        let (root, paths) = setup();
        let inside = |link: &'static str, target: &'static str| {
            vec![
                Item::Dir("demo/", 0o755),
                Item::File("demo/run.sh", b"x", 0o755),
                Item::Dir("demo/a/", 0o755),
                Item::Dir("demo/b/", 0o755),
                Item::Symlink(link, target),
            ]
        };
        // Python-style trees link across their own folders with `..`.
        install(&app(), &gzip(root.path(), "ok.tar.gz", &tar_bytes(&inside("demo/a/link", "../b/file"))), &LAYOUT, &paths).unwrap();
        assert_eq!(std::fs::read_link(paths.apps().join("umi-ocr/a/link")).unwrap(), Path::new("../b/file"));
        install(&app(), &gzip(root.path(), "ok2.tar.gz", &tar_bytes(&inside("demo/a/link", "./sibling"))), &LAYOUT, &paths).unwrap();
        for (name, link, target) in [
            ("one level too many", "demo/a/link", "../../outside"),
            ("to a sibling of the folder", "demo/link", "../other/file"),
            ("absolute", "demo/a/link", "/etc/passwd"),
            ("climbs and comes back", "demo/a/link", "../../demo/b/file"),
        ] {
            let error = install(&app(), &gzip(root.path(), "bad.tar.gz", &tar_bytes(&inside(link, target))), &LAYOUT, &paths).unwrap_err();
            assert!(error.contains("leaves its folder"), "{name}: {error}");
        }
        // The same names in an archive that has no folder around its files: the whole archive is the folder.
        let flat = Options { flat: true, ..Options::DEFAULT };
        let items = |target: &'static str| vec![Item::File("run.sh", b"x", 0o755), Item::Dir("a/", 0o755), Item::Symlink("a/link", target)];
        install_with(&app(), &gzip(root.path(), "flat.tar.gz", &tar_bytes(&items("../run.sh"))), &LAYOUT, &paths, flat).unwrap();
        let error = install_with(&app(), &gzip(root.path(), "flat-bad.tar.gz", &tar_bytes(&items("../../out"))), &LAYOUT, &paths, flat).unwrap_err();
        assert!(error.contains("leaves its folder"), "{error}");
    }

    #[test]
    fn archives_whose_names_start_with_dot_slash_install_like_the_same_archive_without_it() {
        // `dot` starts every name, `inner` sits between a folder and what is in it.
        let flat = |dot: &str, inner: &str| {
            vec![
                Item::Dir(if dot.is_empty() { "data/" } else { "./" }, 0o755),
                Item::File(Box::leak(format!("{dot}run.sh").into_boxed_str()), b"#!/bin/sh\necho flat\n", 0o644),
                Item::Dir(Box::leak(format!("{dot}data/").into_boxed_str()), 0o755),
                Item::File(Box::leak(format!("{dot}data/{inner}.settings").into_boxed_str()), b"s", 0o600),
                Item::Symlink(Box::leak(format!("{dot}data/{inner}link").into_boxed_str()), "../run.sh"),
            ]
        };
        let wrapped = |dot: &str, inner: &str| {
            vec![
                Item::Dir(Box::leak(format!("{dot}demo/").into_boxed_str()), 0o755),
                Item::File(Box::leak(format!("{dot}demo/{inner}run.sh").into_boxed_str()), b"#!/bin/sh\necho wrapped\n", 0o644),
                Item::Symlink(Box::leak(format!("{dot}demo/{inner}alias").into_boxed_str()), "run.sh"),
            ]
        };
        // Every path with its kind, its content (or link target) and whether it is executable.
        let snapshot = |paths: &Paths| {
            let top = paths.apps().join("umi-ocr");
            tree_files(&top)
                .into_iter()
                .map(|relative| {
                    let path = top.join(&relative);
                    let meta = std::fs::symlink_metadata(&path).unwrap();
                    let (kind, content) = if meta.file_type().is_symlink() {
                        ("link", std::fs::read_link(&path).unwrap().into_os_string().into_encoded_bytes())
                    } else {
                        ("file", std::fs::read(&path).unwrap())
                    };
                    (relative, kind, content, meta.permissions().mode() & 0o111 != 0)
                })
                .collect::<Vec<_>>()
        };
        for (label, make, options) in [
            ("flat", &flat as &dyn Fn(&str, &str) -> Vec<Item<'static>>, Options { flat: true, ..Options::DEFAULT }),
            ("wrapped", &wrapped as &dyn Fn(&str, &str) -> Vec<Item<'static>>, Options::DEFAULT),
        ] {
            let (root, plain) = setup();
            let file = gzip(root.path(), "plain.tar.gz", &tar_bytes(&make("", "")));
            install_with(&app(), &file, &LAYOUT, &plain, options).unwrap_or_else(|e| panic!("{label} without ./: {e}"));
            for (spelling, dot, inner) in [("./", "./", ""), ("././", "././", ""), ("./ in the middle", "", "./"), ("both", "./", "./")] {
                for (name, file) in [
                    ("gz", gzip(root.path(), "dot.tar.gz", &tar_bytes(&make(dot, inner)))),
                    ("xz", archive(root.path(), "dot.tar.xz", &make(dot, inner))),
                ] {
                    let (_dotted_root, dotted) = setup();
                    let entry =
                        install_with(&app(), &file, &LAYOUT, &dotted, options).unwrap_or_else(|e| panic!("{label} {name} with {spelling}: {e}"));
                    assert!(std::fs::metadata(&entry).unwrap().permissions().mode() & 0o111 != 0, "{label} {name} {spelling}");
                    assert_eq!(snapshot(&plain), snapshot(&dotted), "{label} {name} {spelling}: another tree, content, kind or mode");
                    assert!(!dotted.apps().join(".umi-ocr.new").exists());
                }
            }
        }
    }

    #[test]
    fn an_archive_with_no_folder_around_its_files_installs_only_when_the_recipe_says_so() {
        let (root, paths) = setup();
        let items =
            vec![Item::File("run.sh", b"#!/bin/sh\necho flat\n", 0o644), Item::Dir("data/", 0o755), Item::File("data/.settings", b"s", 0o600)];
        let file = gzip(root.path(), "flat.tar.gz", &tar_bytes(&items));
        let error = install(&app(), &file, &LAYOUT, &paths).unwrap_err();
        assert!(error.contains("single app folder") || error.contains("doesn't contain the app"), "{error}");
        let entry = install_with(&app(), &file, &LAYOUT, &paths, Options { flat: true, ..Options::DEFAULT }).unwrap();
        assert_eq!(entry, paths.apps().join("umi-ocr/run.sh"));
        assert!(std::fs::metadata(&entry).unwrap().permissions().mode() & 0o111 != 0);
        assert!(!paths.apps().join(".umi-ocr.new").exists());
    }

    fn always_busy(_: &Path) -> bool {
        true
    }

    #[test]
    fn an_update_is_refused_when_the_app_is_running_by_the_time_it_would_replace_the_folder() {
        let (root, paths) = setup();
        install(&app(), &gzip(root.path(), "one.tar.gz", &tar_bytes(&demo("1", "default"))), &LAYOUT, &paths).unwrap();
        let entry = paths.apps().join("umi-ocr/run.sh");
        let before = std::fs::read(&entry).unwrap();
        let two = gzip(root.path(), "two.tar.gz", &tar_bytes(&demo("2", "default")));
        let error = install_with(&app(), &two, &LAYOUT, &paths, Options { busy: Some(always_busy), ..Options::DEFAULT }).unwrap_err();
        assert!(error.contains("is running"), "{error}");
        assert_eq!(std::fs::read(&entry).unwrap(), before, "the installed copy is as it was");
        assert!(!paths.apps().join(".umi-ocr.new").exists());
        // Nobody running it: the same update goes through.
        install(&app(), &two, &LAYOUT, &paths).unwrap();
        assert_ne!(std::fs::read(&entry).unwrap(), before);
    }

    #[test]
    fn the_limits_of_a_recipe_bound_the_unpacking() {
        let (root, paths) = setup();
        let file = gzip(root.path(), "demo.tar.gz", &tar_bytes(&demo("1", "default")));
        // 6 entries and 3 + 4 + 1 + 20 bytes of content in `demo`.
        let tight_entries = Options { entries: 5, ..Options::DEFAULT };
        assert!(install_with(&app(), &file, &LAYOUT, &paths, tight_entries).unwrap_err().contains("too many entries"));
        let tight_bytes = Options { bytes: 3, ..Options::DEFAULT };
        assert!(install_with(&app(), &file, &LAYOUT, &paths, tight_bytes).unwrap_err().contains("larger than the reviewed limit"));
        install_with(&app(), &file, &LAYOUT, &paths, Options { entries: 6, bytes: 100, ..Options::DEFAULT }).unwrap();
    }

    /// A `.zip` with the entries given as (name, content, unix mode); a name ending in `/` is a folder, a mode of
    /// 0o120777 a link whose target is the content.
    fn zip_file(dir: &Path, name: &str, items: &[(&str, &[u8], u32)]) -> PathBuf {
        let out = dir.join(name);
        let mut writer = zip::ZipWriter::new(std::fs::File::create(&out).unwrap());
        for (path, data, mode) in items {
            let options = zip::write::SimpleFileOptions::default().unix_permissions(*mode);
            if path.ends_with('/') {
                writer.add_directory(*path, options).unwrap();
            } else if mode & 0o170000 == 0o120000 {
                writer.add_symlink(*path, std::str::from_utf8(data).unwrap(), options).unwrap();
            } else {
                writer.start_file(*path, options).unwrap();
                writer.write_all(data).unwrap();
            }
        }
        writer.finish().unwrap();
        out
    }

    #[test]
    fn a_generic_archive_update_leaves_local_settings_in_place() {
        use artcraft_launcher_core::archivi_linux::{ArchiveRecipe, Limits};

        let (root, paths) = setup();
        let app = app();
        let recipe = ArchiveRecipe {
            id: app.id,
            repo: app.repo,
            layout: ArchiveLayout { keep: &[], ..LAYOUT },
            icon: None,
            categories: "Utility;",
            wm_class: None,
            programs: &[],
            limits: Limits { entries: 10, bytes: 1024 },
            flat: true,
            service: None,
            secrets: &[],
            entry_from: None,
            deb_root: None,
            receipts: &[],
        };
        let first = zip_file(root.path(), "first.zip", &[("run.sh", b"#!/bin/sh\necho first\n", 0o755), ("config.ini", b"default", 0o600)]);
        let next = zip_file(root.path(), "next.zip", &[("run.sh", b"#!/bin/sh\necho next\n", 0o755), ("config.ini", b"new default", 0o600)]);
        let install = |file: &Path| super::super::archivi_gz::install(&app, file, &recipe, &paths);
        let entry = install(&first).unwrap();
        let folder = paths.apps().join(app.id);
        std::fs::write(folder.join("config.ini"), b"my settings").unwrap();
        std::fs::write(folder.join("notes.txt"), b"my notes").unwrap();
        let old_program = std::fs::read(&entry).unwrap();

        let update = install(&next);
        assert_eq!(std::fs::read(folder.join("config.ini")).unwrap(), b"my settings");
        assert_eq!(std::fs::read(folder.join("notes.txt")).unwrap(), b"my notes");
        assert_eq!(std::fs::read(entry).unwrap(), old_program);
        assert!(update.unwrap_err().contains("settings"));
    }

    #[test]
    fn a_zip_installs_updates_and_keeps_the_users_settings_like_a_tarball() {
        let (root, paths) = setup();
        let good = |version: &str| {
            let script = format!("#!/bin/sh\necho {version}\n");
            zip_file(
                root.path(),
                &format!("demo-{version}.zip"),
                &[
                    ("demo/", b"", 0o755),
                    ("demo/run.sh", script.as_bytes(), 0o644),
                    ("demo/data/", b"", 0o755),
                    ("demo/data/.settings", b"default", 0o4600),
                ],
            )
        };
        let entry = install(&app(), &good("1"), &LAYOUT, &paths).unwrap();
        assert_eq!(std::fs::read_to_string(&entry).unwrap(), "#!/bin/sh\necho 1\n");
        assert_ne!(std::fs::metadata(&entry).unwrap().permissions().mode() & 0o111, 0, "the entry runs");
        let settings = paths.apps().join("umi-ocr/data/.settings");
        assert_eq!(std::fs::metadata(&settings).unwrap().permissions().mode() & 0o7000, 0, "setuid is dropped");
        std::fs::write(&settings, "mine").unwrap();
        install(&app(), &good("2"), &LAYOUT, &paths).unwrap();
        assert_eq!(std::fs::read_to_string(&settings).unwrap(), "mine", "the user's settings survive the update");
        assert!(std::fs::read_to_string(&entry).unwrap().contains("echo 2"));
    }

    #[test]
    fn hostile_zips_are_refused_and_never_disturb_the_installed_copy() {
        let (root, paths) = setup();
        let ok: &[(&str, &[u8], u32)] = &[("demo/", b"", 0o755), ("demo/run.sh", b"x", 0o755)];
        install(&app(), &zip_file(root.path(), "good.zip", ok), &LAYOUT, &paths).unwrap();
        let entry = paths.apps().join("umi-ocr/run.sh");
        let before = std::fs::read(&entry).unwrap();
        let with = |extra: (&'static str, &'static [u8], u32)| {
            let mut items = ok.to_vec();
            items.push(extra);
            items
        };
        type ZipItem<'a> = (&'a str, &'a [u8], u32);
        let hostile: Vec<(&str, Vec<ZipItem>, &str)> = vec![
            ("parent path", with(("demo/../escape", b"x", 0o644)), "outside its folder"),
            ("absolute path", with(("/tmp/escape", b"x", 0o644)), "outside its folder"),
            ("backslash path", with(("demo\\evil", b"x", 0o644)), "outside its folder"),
            ("link", with(("demo/up", b"/etc", 0o120777)), "entry type the launcher doesn't accept"),
            ("same path twice", with(("./demo/run.sh", b"y", 0o755)), "the same path twice"),
        ];
        for (what, items, why) in hostile {
            let file = zip_file(root.path(), "hostile.zip", &items);
            let error = install(&app(), &file, &LAYOUT, &paths).expect_err(what);
            assert!(error.contains(why), "{what}: {error}");
            assert_eq!(std::fs::read(&entry).unwrap(), before, "{what}: the installed copy is untouched");
            assert!(!paths.apps().join("escape").exists() && !root.path().join("escape").exists(), "{what}: nothing escaped");
        }
        let file = zip_file(root.path(), "many.zip", ok);
        assert!(install_with(&app(), &file, &LAYOUT, &paths, Options { entries: 1, ..Options::DEFAULT }).unwrap_err().contains("too many entries"));
        let big = zip_file(root.path(), "big.zip", &[("demo/", b"", 0o755), ("demo/run.sh", &[b'x'; 5000], 0o755)]);
        assert!(install_with(&app(), &big, &LAYOUT, &paths, Options { bytes: 1000, ..Options::DEFAULT }).unwrap_err().contains("larger than"));
        assert_eq!(std::fs::read(&entry).unwrap(), before);
    }

    const PROGRAM_LAYOUT: ArchiveLayout = ArchiveLayout { entry: "server", keep: &[], user_folders: &[], libraries: &[], plain_path_only: false };
    const FLAT: Options = Options { flat: true, ..Options::DEFAULT };

    /// A stand-in for a Go or Rust server: a shell script that starts with the ELF magic is not runnable, but the
    /// installer only reads the first bytes, so the test needs no real binary.
    fn program(tag: &str) -> Vec<u8> {
        let mut bytes = b"\x7fELF".to_vec();
        bytes.extend_from_slice(format!(" program {tag}").as_bytes());
        bytes
    }

    #[test]
    fn a_bare_program_and_a_gzip_of_one_install_update_and_stay_runnable_only_by_their_owner() {
        let (root, paths) = setup();
        let bare = root.path().join("server-1");
        std::fs::write(&bare, program("1")).unwrap();
        std::fs::set_permissions(&bare, std::fs::Permissions::from_mode(0o4777)).unwrap();
        let entry = install_with(&app(), &bare, &PROGRAM_LAYOUT, &paths, FLAT).unwrap();
        assert_eq!(std::fs::read(&entry).unwrap(), program("1"));
        let mode = std::fs::metadata(&entry).unwrap().permissions().mode();
        assert_ne!(mode & 0o100, 0, "the owner can run it");
        assert_eq!(mode & 0o7022, 0, "no setuid, setgid, sticky, and nobody else can write it");
        // The same program inside a gzip (a `.gz` of one file) replaces it, whatever the file is called.
        let zipped = gzip(root.path(), "server-2.gz", &program("2"));
        install_with(&app(), &zipped, &PROGRAM_LAYOUT, &paths, FLAT).unwrap();
        assert_eq!(std::fs::read(&entry).unwrap(), program("2"));
        assert!(!paths.apps().join(".umi-ocr.new").exists(), "staging is cleaned up");
        remove(&app(), &PROGRAM_LAYOUT, &paths).unwrap();
        assert!(!paths.apps().join("umi-ocr").exists());
    }

    #[test]
    fn a_hostile_program_file_is_refused_and_the_installed_copy_stays() {
        let (root, paths) = setup();
        let first = root.path().join("server-1");
        std::fs::write(&first, program("1")).unwrap();
        let entry = install_with(&app(), &first, &PROGRAM_LAYOUT, &paths, FLAT).unwrap();
        let good = gzip(root.path(), "good.gz", &program("2"));
        let good_bytes = std::fs::read(&good).unwrap();
        let bomb = {
            let mut big = program("big");
            big.resize(5000, b'x');
            gzip(root.path(), "bomb.gz", &big)
        };
        let mut cases: Vec<(&str, PathBuf, Options, &str)> = Vec::new();
        // Over the limit, counted from what is read: a gzip of 5000 bytes against a limit of 1000, and a bare file too.
        cases.push(("gzip over the limit", bomb, Options { bytes: 1000, ..FLAT }, "larger than the reviewed limit"));
        let bare_big = root.path().join("bare-big");
        std::fs::write(&bare_big, [program("big"), vec![b'x'; 5000]].concat()).unwrap();
        cases.push(("bare file over the limit", bare_big, Options { bytes: 1000, ..FLAT }, "larger than the reviewed limit"));
        // A program is no app folder: an archive recipe (with a folder around the files) refuses it.
        cases.push(("not flat", good.clone(), Options::DEFAULT, "isn't a single app folder"));
        let write = |name: &str, bytes: Vec<u8>| {
            let file = root.path().join(name);
            std::fs::write(&file, bytes).unwrap();
            file
        };
        cases.push(("truncated gzip", write("cut.gz", good_bytes[..good_bytes.len() - 12].to_vec()), FLAT, ""));
        let mut flipped = good_bytes.clone();
        let middle = flipped.len() / 2;
        flipped[middle] ^= 0xff;
        cases.push(("corrupt gzip", write("flipped.gz", flipped), FLAT, ""));
        cases.push(("gzip with bytes after its end", write("tail.gz", [good_bytes.clone(), b"extra".to_vec()].concat()), FLAT, "data after its end"));
        cases.push(("two gzip members", write("two.gz", [good_bytes.clone(), good_bytes.clone()].concat()), FLAT, "data after its end"));
        for (what, file, options, why) in cases {
            let error = install_with(&app(), &file, &PROGRAM_LAYOUT, &paths, options).expect_err(what);
            assert!(error.contains(why), "{what}: {error}");
            assert_eq!(std::fs::read(&entry).unwrap(), program("1"), "{what}: the installed copy is untouched");
            assert!(!paths.apps().join(".umi-ocr.new").exists(), "{what}: the staging folder is gone");
        }
        // A recipe whose entry is a path, not a name, can't place a program anywhere but the top.
        let climbing = ArchiveLayout { entry: "../server", ..PROGRAM_LAYOUT };
        assert!(install_with(&app(), &first, &climbing, &paths, FLAT).is_err());
        assert!(!root.path().join("server").exists() && !paths.apps().join("server").exists());
        assert_eq!(std::fs::read(&entry).unwrap(), program("1"));
    }

    #[test]
    fn a_gzip_of_a_tar_is_still_read_as_a_tar_and_never_as_a_program() {
        let (root, paths) = setup();
        let tarred = gzip(root.path(), "demo.gz", &tar_bytes(&demo("1", "default")));
        install(&app(), &tarred, &LAYOUT, &paths).unwrap();
        assert!(std::fs::read_to_string(paths.apps().join("umi-ocr/run.sh")).unwrap().contains("echo 1"));
        // A gzip of a plain text is neither: refused.
        let text = gzip(root.path(), "text.gz", b"hello, not a program and not a tar");
        assert!(install_with(&app(), &text, &PROGRAM_LAYOUT, &paths, FLAT).is_err());
    }

    #[test]
    fn the_folder_of_a_flat_app_is_the_owners_only_not_left_to_the_umask() {
        let (root, paths) = setup();
        let bare = root.path().join("server");
        std::fs::write(&bare, program("1")).unwrap();
        // The usual umask (022) would give 0o755: the mode is set, not left to it. (The umask is the process's, so it isn't changed here.)
        install_with(&app(), &bare, &PROGRAM_LAYOUT, &paths, FLAT).unwrap();
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&paths.apps().join("umi-ocr")), 0o700);
        // No staging folder is left behind, and an update keeps the mode.
        assert!(!paths.apps().join(".umi-ocr.new").exists());
        install_with(&app(), &bare, &PROGRAM_LAYOUT, &paths, FLAT).unwrap();
        assert_eq!(mode(&paths.apps().join("umi-ocr")), 0o700);
    }

    #[test]
    fn a_folder_on_the_way_to_the_program_may_not_be_a_link_even_one_that_stays_inside() {
        let (root, paths) = setup();
        let nested = ArchiveLayout { entry: "bin/app", keep: &[], user_folders: &[], libraries: &[], plain_path_only: false };
        let real = vec![Item::Dir("demo/", 0o755), Item::Dir("demo/bin/", 0o755), Item::File("demo/bin/app", b"1", 0o755)];
        install(&app(), &gzip(root.path(), "real.tar.gz", &tar_bytes(&real)), &nested, &paths).unwrap();
        let entry = paths.apps().join("umi-ocr/bin/app");
        assert!(entry.is_file());
        // `bin` is a link to a sibling folder inside the archive: the link itself stays inside, but the program is reached through it.
        let linked = vec![
            Item::Dir("demo/", 0o755),
            Item::Dir("demo/real/", 0o755),
            Item::File("demo/real/app", b"2", 0o755),
            Item::Symlink("demo/bin", "real"),
        ];
        let error = install(&app(), &gzip(root.path(), "linked.tar.gz", &tar_bytes(&linked)), &nested, &paths).unwrap_err();
        assert!(error.contains("doesn't contain the app"), "{error}");
        assert_eq!(std::fs::read(&entry).unwrap(), b"1", "the installed copy is untouched");
        assert!(!paths.apps().join(".umi-ocr.new").exists());
    }

    #[test]
    fn nothing_of_an_installed_app_can_be_written_by_group_or_others_whatever_the_archive_says() {
        let (root, paths) = setup();
        let items = vec![
            Item::Dir("umi-ocr/", 0o777),
            Item::File("umi-ocr/run.sh", b"#!/bin/sh\n", 0o777),
            Item::Dir("umi-ocr/data/", 0o775),
            Item::File("umi-ocr/data/file", b"x", 0o666),
        ];
        install(&app(), &gzip(root.path(), "open.tar.gz", &tar_bytes(&items)), &LAYOUT, &paths).unwrap();
        let folder = paths.apps().join("umi-ocr");
        for path in [folder.clone(), folder.join("run.sh"), folder.join("data"), folder.join("data/file")] {
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o022, 0, "{} is {mode:o}", path.display());
        }
        // Read and execute stay: the program still runs.
        assert!(std::fs::metadata(folder.join("run.sh")).unwrap().permissions().mode() & 0o111 != 0);
    }

    #[test]
    fn a_program_with_the_version_in_its_name_is_installed_under_the_fixed_entry_name() {
        use artcraft_launcher_core::archivi_linux::EntryFrom;
        let (root, paths) = setup();
        let from = EntryFrom { prefix: "server-v", suffix: "-linux" };
        let options = Options { flat: true, entry_from: Some(from), ..Options::DEFAULT };
        let make = |name: &str, items: &[(&str, &[u8], u32)]| zip_file(root.path(), name, items);
        let good = make(
            "good.zip",
            &[("server-v2.8.0-linux", &program("2"), 0o755), ("server-v2.8.0-linux.sha256", b"abc", 0o644), ("LICENSE", b"l", 0o644)],
        );
        let entry = install_with(&app(), &good, &PROGRAM_LAYOUT, &paths, options).unwrap();
        assert_eq!(entry, paths.apps().join("umi-ocr/server"));
        assert_eq!(std::fs::read(&entry).unwrap(), program("2"));
        assert!(!paths.apps().join("umi-ocr/server-v2.8.0-linux").exists(), "renamed, not copied");
        assert!(paths.apps().join("umi-ocr/server-v2.8.0-linux.sha256").exists());
        // Refused, with the installed copy as it was: two programs, none, a folder with the name, the name already taken,
        // a recipe that isn't flat.
        let refused = [
            ("two", make("two.zip", &[("server-v1-linux", b"a", 0o755), ("server-v2-linux", b"b", 0o755)]), options),
            ("none", make("none.zip", &[("other", b"a", 0o755)]), options),
            ("folder", make("dir.zip", &[("server-v1-linux/", b"", 0o755), ("server-v1-linux/x", b"a", 0o755)]), options),
            (
                "a folder beside the program",
                make("dir-beside.zip", &[("server-v1-linux", b"a", 0o755), ("server-v2-linux/", b"", 0o755), ("server-v2-linux/x", b"b", 0o755)]),
                options,
            ),
            (
                "a link beside the program",
                make("link-beside.zip", &[("server-v1-linux", b"a", 0o755), ("server-v2-linux", b"/etc/passwd", 0o120777)]),
                options,
            ),
            (
                "a copy of the name inside a folder",
                make("nested.zip", &[("server-v1-linux", b"a", 0o755), ("sub/", b"", 0o755), ("sub/server-v3-linux", b"b", 0o755)]),
                options,
            ),
            ("taken", make("taken.zip", &[("server-v1-linux", b"a", 0o755), ("server", b"b", 0o755)]), options),
            ("not flat", good.clone(), Options { flat: false, ..options }),
        ];
        for (what, file, options) in refused {
            assert!(install_with(&app(), &file, &PROGRAM_LAYOUT, &paths, options).is_err(), "{what}");
            assert_eq!(std::fs::read(&entry).unwrap(), program("2"), "{what}: installed copy untouched");
            assert!(!paths.apps().join(".umi-ocr.new").exists(), "{what}");
        }
    }

    #[test]
    fn a_tar_with_a_link_that_is_not_a_candidate_is_refused_for_a_fixed_name_program() {
        use artcraft_launcher_core::archivi_linux::EntryFrom;
        let (root, paths) = setup();
        let options = Options { flat: true, entry_from: Some(EntryFrom { prefix: "server-v", suffix: "-linux" }), ..Options::DEFAULT };
        let good =
            gzip(root.path(), "good.tar.gz", &tar_bytes(&[Item::File("server-v1-linux", &program("1"), 0o755), Item::File("LICENSE", b"l", 0o644)]));
        let entry = install_with(&app(), &good, &PROGRAM_LAYOUT, &paths, options).unwrap();
        // A link inside the archive whose name fits no rule (and one whose target stays inside, so the unpacker alone accepts it).
        let two = program("2");
        let bad = [
            ("a link beside the program", vec![Item::File("server-v1-linux", &two, 0o755), Item::Symlink("docs-link", "server-v1-linux")]),
            ("a hard link beside the program", vec![Item::File("server-v1-linux", &two, 0o755), Item::Hardlink("copy", "server-v1-linux")]),
            ("an empty folder beside the program", vec![Item::File("server-v1-linux", &two, 0o755), Item::Dir("empty/", 0o755)]),
        ];
        for (what, items) in bad {
            let file = gzip(root.path(), "bad.tar.gz", &tar_bytes(&items));
            assert!(install_with(&app(), &file, &PROGRAM_LAYOUT, &paths, options).is_err(), "{what}");
            assert_eq!(std::fs::read(&entry).unwrap(), program("1"), "{what}: installed copy untouched");
            assert!(!paths.apps().join(".umi-ocr.new").exists(), "{what}");
        }
    }

    // ---- Debian packages (`.deb`), opened without root ----

    const DEB_LAYOUT: ArchiveLayout = ArchiveLayout { entry: "bin/tool", keep: &[], user_folders: &[], libraries: &[], plain_path_only: false };
    const DEB: Options = Options { flat: true, deb_root: Some("usr/share/tool"), ..Options::DEFAULT };

    /// An `ar` archive, which is what a `.deb` is: 60-byte headers, content padded to an even offset.
    fn ar(members: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = b"!<arch>\n".to_vec();
        for (name, data) in members {
            out.extend(format!("{name:<16}{:<12}{:<6}{:<6}{:<8}{:<10}`\n", 0, 0, 0, "100644", data.len()).as_bytes());
            out.extend_from_slice(data);
            if data.len() % 2 == 1 {
                out.push(b'\n');
            }
        }
        out
    }

    /// The `data.tar` of a package in `how` (`""`, `.gz`, `.xz`), then a `.deb` that holds it.
    fn deb(dir: &Path, name: &str, how: &str, items: &[Item]) -> PathBuf {
        let tar = tar_bytes(items);
        let data = match how {
            "" => tar,
            ".gz" => std::fs::read(gzip(dir, "data.gz.tmp", &tar)).unwrap(),
            _ => std::fs::read(compress(dir, "data.xz.tmp", &tar)).unwrap(),
        };
        let data_name = format!("data.tar{how}");
        let out = dir.join(name);
        std::fs::write(&out, ar(&[("debian-binary", b"2.0\n"), ("control.tar.gz", b"x"), (&data_name, &data)])).unwrap();
        out
    }

    fn tool(version: &'static str) -> Vec<Item<'static>> {
        let script: &'static [u8] = Box::leak(format!("#!/bin/sh\necho {version}\n").into_bytes().into_boxed_slice());
        vec![
            Item::Dir("./", 0o755),
            Item::Dir("./usr/", 0o755),
            Item::Dir("./usr/share/", 0o755),
            Item::Dir("./usr/share/tool/", 0o755),
            Item::Dir("./usr/share/tool/bin/", 0o755),
            Item::File("./usr/share/tool/bin/tool", script, 0o4755),
            Item::File("./usr/share/tool/conf/x.ini", b"x", 0o644),
            Item::Symlink("./usr/share/tool/conf/y.ini", "x.ini"),
            // What a package puts in the system: read past, never written, and its absolute link is not judged.
            Item::File("./usr/bin/tool-wrapper", b"w", 0o755),
            Item::Symlink("./usr/bin/tool", "/usr/share/tool/bin/tool"),
            Item::File("./etc/tool/tool.ini", b"e", 0o644),
        ]
    }

    #[test]
    fn a_deb_is_opened_without_root_and_only_its_app_folder_is_installed() {
        let (root, paths) = setup();
        for how in ["", ".gz", ".xz"] {
            let file = deb(root.path(), "tool.deb", how, &tool("1"));
            let entry = install_with(&app(), &file, &DEB_LAYOUT, &paths, DEB).unwrap_or_else(|e| panic!("{how}: {e}"));
            assert_eq!(entry, paths.apps().join("umi-ocr/bin/tool"));
            assert!(std::fs::read_to_string(&entry).unwrap().contains("echo 1"), "{how}");
            let mode = std::fs::metadata(&entry).unwrap().permissions().mode();
            assert_eq!(mode & 0o7000, 0, "{how}: setuid is dropped");
            assert_ne!(mode & 0o100, 0, "{how}: the owner can run it");
            assert_eq!(std::fs::read_link(paths.apps().join("umi-ocr/conf/y.ini")).unwrap(), Path::new("x.ini"));
            let folder = paths.apps().join("umi-ocr");
            assert!(!folder.join("usr").exists() && !folder.join("etc").exists(), "{how}: nothing of the system's folders is kept");
            assert_eq!(std::fs::metadata(&folder).unwrap().permissions().mode() & 0o777, 0o700);
            for left in [".umi-ocr.new", ".umi-ocr.new.data", ".umi-ocr.new.root"] {
                assert!(!paths.apps().join(left).exists(), "{how}: {left} is gone");
            }
        }
        // An update replaces the folder; the removal takes it away.
        let newer = deb(root.path(), "tool2.deb", ".gz", &tool("2"));
        let entry = install_with(&app(), &newer, &DEB_LAYOUT, &paths, DEB).unwrap();
        assert!(std::fs::read_to_string(&entry).unwrap().contains("echo 2"));
        remove(&app(), &DEB_LAYOUT, &paths).unwrap();
        assert!(!paths.apps().join("umi-ocr").exists());
    }

    #[test]
    fn a_hostile_deb_is_refused_for_its_own_reason_and_never_disturbs_the_installed_copy() {
        let (root, paths) = setup();
        let good = deb(root.path(), "good.deb", ".gz", &tool("1"));
        let entry = install_with(&app(), &good, &DEB_LAYOUT, &paths, DEB).unwrap();
        let with = |extra: Item<'static>| {
            let mut items = tool("2");
            items.push(extra);
            items
        };
        let big: &'static [u8] = Box::leak(vec![b'x'; 5000].into_boxed_slice());
        let mut cases: Vec<(&str, PathBuf, Options, &str)> = Vec::new();
        let mut add = |what: &'static str, file: PathBuf, options: Options, why: &'static str| cases.push((what, file, options, why));
        let d = root.path();
        add(
            "a link out of the app folder",
            deb(d, "a.deb", ".gz", &with(Item::Symlink("./usr/share/tool/conf/up", "../../../../etc/passwd"))),
            DEB,
            "link that leaves",
        );
        add(
            "an absolute link inside the app folder",
            deb(d, "b.deb", ".gz", &with(Item::Symlink("./usr/share/tool/conf/abs", "/etc/passwd"))),
            DEB,
            "link that leaves",
        );
        add(
            "a hard link inside the app folder",
            deb(d, "c.deb", ".gz", &with(Item::Hardlink("./usr/share/tool/conf/hard", "./usr/share/tool/conf/x.ini"))),
            DEB,
            "entry type",
        );
        add(
            "a path that climbs",
            deb(d, "e.deb", ".gz", &with(Item::File("./usr/share/tool/../../../escape", b"x", 0o644))),
            DEB,
            "outside its folder",
        );
        add("an absolute path", deb(d, "f.deb", ".gz", &with(Item::File("/usr/share/tool/abs", b"x", 0o644))), DEB, "outside its folder");
        add("the same path twice", deb(d, "g.deb", ".gz", &with(Item::File("./usr/share/tool/bin/tool", b"y", 0o755))), DEB, "same path twice");
        add("the app folder is a link", deb(d, "h.deb", ".gz", &[Item::Symlink("./usr/share/tool", "/tmp")]), DEB, "not a folder");
        add("the app folder is a file", deb(d, "i.deb", ".gz", &[Item::File("./usr/share/tool", b"x", 0o644)]), DEB, "not a folder");
        add("no app folder in it", deb(d, "j.deb", ".gz", &[Item::File("./usr/bin/other", b"x", 0o755)]), DEB, "doesn't contain the app");
        add(
            "a size over the limit, even outside the app folder",
            deb(d, "k.deb", ".gz", &with(Item::File("./usr/lib/huge", big, 0o644))),
            Options { bytes: 1000, ..DEB },
            "larger than the reviewed limit",
        );
        add("too many entries", deb(d, "l.deb", ".gz", &tool("2")), Options { entries: 3, ..DEB }, "too many entries");
        add("a package where the recipe has no folder to open", good.clone(), Options { deb_root: None, ..DEB }, "no recipe for opening");
        let tarred = gzip(d, "plain.tar.gz", &tar_bytes(&tool("2")));
        add("a tar where the recipe wants a package", tarred, DEB, "isn't the Debian package");
        add("not flat", good.clone(), Options { flat: false, ..DEB }, "isn't a single app folder");
        // The `ar` container itself.
        let tar_gz = std::fs::read(gzip(d, "data.tmp", &tar_bytes(&tool("2")))).unwrap();
        let mut write = |name: &'static str, bytes: Vec<u8>, why: &'static str| {
            let file = d.join(name);
            std::fs::write(&file, bytes).unwrap();
            cases.push((name, file, DEB, why));
        };
        write("m.deb", ar(&[("debian-binary", b"2.0\n"), ("control.tar.gz", b"x")]), "exactly one data archive");
        write("n.deb", ar(&[("debian-binary", b"2.0\n"), ("data.tar.gz", &tar_gz), ("data.tar.xz", &tar_gz)]), "exactly one data archive");
        write("o.deb", ar(&[("control.tar.gz", b"x"), ("data.tar.gz", &tar_gz)]), "isn't a Debian package");
        write("p.deb", ar(&[("debian-binary", b"1.0\n"), ("data.tar.gz", &tar_gz)]), "isn't a Debian package");
        write("q.deb", ar(&[("debian-binary", b"2.0\n"), ("data.tar.bz2", &tar_gz)]), "compressed in a way");
        let whole = ar(&[("debian-binary", b"2.0\n"), ("data.tar.gz", &tar_gz)]);
        write("r.deb", whole[..whole.len() - 20].to_vec(), "damaged");
        write("s.deb", whole[..40].to_vec(), "damaged");
        let mut wrong = whole.clone();
        wrong[8 + 58] = b'x';
        write("t.deb", wrong, "damaged");
        let mut size = whole.clone();
        size[8 + 48..8 + 58].copy_from_slice(b"9999999999");
        write("u.deb", size, "damaged");
        write("v.deb", [whole.clone(), vec![b'x'; 10]].concat(), "damaged");
        // Bytes after the end of the compressed stream, and a corrupt stream.
        write("w.deb", ar(&[("debian-binary", b"2.0\n"), ("data.tar.gz", &[tar_gz.clone(), b"extra".to_vec()].concat())]), "data after its end");
        let mut flipped = tar_gz.clone();
        let middle = flipped.len() / 2;
        flipped[middle] ^= 0xff;
        write("x.deb", ar(&[("debian-binary", b"2.0\n"), ("data.tar.gz", &flipped)]), "");
        for (what, file, options, why) in cases {
            let error = install_with(&app(), &file, &DEB_LAYOUT, &paths, options).expect_err(what);
            assert!(error.contains(why), "{what}: {error}");
            assert!(std::fs::read_to_string(&entry).unwrap().contains("echo 1"), "{what}: the installed copy is untouched");
            for left in [".umi-ocr.new", ".umi-ocr.new.data", ".umi-ocr.new.root"] {
                assert!(!paths.apps().join(left).exists(), "{what}: {left} is gone");
            }
        }
        assert!(!root.path().join("escape").exists() && !paths.apps().join("escape").exists());
    }
}
