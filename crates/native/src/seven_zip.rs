//! Bounded 7z inspection and extraction for Windows portable apps.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

#[cfg(any(windows, test))]
use std::fs::{self, OpenOptions};

use sevenz_rust2::{Archive, ArchiveEntry, ArchiveReader, Error, Password};

pub(crate) const MAX_FILES: usize = 10_000;
pub(crate) const MAX_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const MEMORY_KIB: usize = 256 * 1024;
const MAX_PATH: usize = 1024;

fn relative_path(entry: &ArchiveEntry) -> Result<PathBuf, String> {
    let name = entry.name();
    let attributes = entry.windows_attributes();
    // Windows reparse points and the POSIX file type in the upper attribute word.
    let file_type = (attributes >> 16) & 0o170000;
    let regular_type = if entry.is_directory() { 0o040000 } else { 0o100000 };
    if entry.is_anti_item() || attributes & 0x400 != 0 || (file_type != 0 && file_type != regular_type) {
        return Err("The portable 7z contains a link or special file.".into());
    }
    if name.len() > MAX_PATH || !name.split('/').all(windows_component) {
        return Err("The portable 7z contains an unsafe path.".into());
    }
    Ok(name.split('/').collect())
}

fn windows_component(part: &str) -> bool {
    if part.is_empty() || part.ends_with(['.', ' ']) || part.chars().any(|c| c.is_control() || "\\:<>|\"?*".contains(c)) {
        return false;
    }
    let device = part.split('.').next().unwrap_or_default().trim_end_matches(' ').to_ascii_uppercase();
    !matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        && !device
            .strip_prefix("COM")
            .or_else(|| device.strip_prefix("LPT"))
            .is_some_and(|number| matches!(number, "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"))
}

fn bound_sizes(mut sizes: impl Iterator<Item = u64>, limit: u64) -> Result<(), String> {
    sizes
        .try_fold(0u64, |sum, size| sum.checked_add(size).filter(|total| *total <= limit))
        .map(|_| ())
        .ok_or_else(|| "The portable 7z is too large.".into())
}

fn reader(file: &Path, byte_limit: u64) -> Result<(ArchiveReader<File>, Vec<PathBuf>), String> {
    let mut file = File::open(file).map_err(|error| error.to_string())?;
    let archive = Archive::read_with_memory_limit(&mut file, &Password::empty(), MEMORY_KIB)
        .map_err(|error| format!("The portable 7z could not be read ({error})."))?;
    if archive.files.len() > MAX_FILES {
        return Err("The portable 7z contains too many entries.".into());
    }
    bound_sizes(archive.blocks.iter().map(|block| block.get_unpack_size()), byte_limit)?;
    bound_sizes(archive.files.iter().map(ArchiveEntry::size), byte_limit)?;
    let mut paths = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut files = Vec::new();
    for entry in &archive.files {
        let path = relative_path(entry)?;
        if !seen.insert(path.clone()) {
            return Err("The portable 7z contains duplicate paths.".into());
        }
        for (index, part) in path.ancestors().enumerate().take_while(|(_, part)| !part.as_os_str().is_empty()) {
            let key = part.to_string_lossy().to_lowercase();
            let folder = index != 0 || entry.is_directory();
            let (stored, is_folder) = paths.entry(key).or_insert_with(|| (part.to_path_buf(), folder));
            if stored != part || *is_folder != folder {
                return Err("The portable 7z contains conflicting paths.".into());
            }
            if paths.len() > MAX_FILES {
                return Err("The portable 7z contains too many paths.".into());
            }
        }
        if !entry.is_directory() {
            files.push(path);
        }
    }
    let mut reader = ArchiveReader::from_archive(archive, file, Password::empty());
    reader.set_thread_count(1);
    Ok((reader, files))
}

/// The portable launch convention shared by ZIP and 7z. A single wrapper directory is
/// stripped when all files are below it. The program lives at the resulting root.
pub(crate) fn portable_program(files: &[PathBuf], app_id: &str) -> Option<(Option<PathBuf>, PathBuf)> {
    let wrapper = files
        .first()
        .and_then(|file| file.components().next())
        .filter(|first| files.iter().all(|file| file.components().count() > 1 && file.components().next() == Some(*first)));
    let wrapper = wrapper.map(|first| PathBuf::from(first.as_os_str()));
    let mut programs = files
        .iter()
        .map(|file| wrapper.as_ref().and_then(|root| file.strip_prefix(root).ok()).unwrap_or(file))
        .filter(|file| file.components().count() == 1 && file.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe")));
    let first = programs.next()?;
    let chosen = if let Some(second) = programs.next() {
        [first, second].into_iter().chain(programs).find(|file| file.file_stem().is_some_and(|stem| stem.eq_ignore_ascii_case(app_id)))?
    } else {
        first
    };
    Some((wrapper, chosen.to_path_buf()))
}

fn transfer(entry: &ArchiveEntry, data: &mut dyn Read, output: &mut dyn Write) -> Result<(), Error> {
    let size = entry.size();
    if io::copy(&mut data.take(size + 1), output)? != size {
        return Err(Error::Other("The portable 7z has an unexpected unpacked size.".into()));
    }
    Ok(())
}

/// Verify the layout and streams for the automatic check, without unpacking to disk.
pub fn inspect(file: &Path, app_id: &str) -> Result<PathBuf, String> {
    let (mut reader, files) = reader(file, MAX_BYTES)?;
    let (_, program) = portable_program(&files, app_id).ok_or("The portable 7z has no identifiable program at its root.")?;
    reader
        .for_each_entries(|entry, data| {
            transfer(entry, data, &mut io::sink())?;
            Ok(true)
        })
        .map_err(|error| format!("The portable 7z could not be unpacked ({error})."))?;
    Ok(program)
}

/// Extract to the installer's empty private staging folder.
#[cfg(any(windows, test))]
pub(crate) fn extract(file: &Path, destination: &Path) -> Result<Vec<PathBuf>, String> {
    let (mut reader, files) = reader(file, MAX_BYTES)?;
    reader
        .for_each_entries(|entry, data| {
            let target = destination.join(relative_path(entry).map_err(|why| Error::Other(why.into()))?);
            if entry.is_directory() {
                fs::create_dir_all(target)?;
            } else {
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut output = OpenOptions::new().write(true).create_new(true).open(target)?;
                transfer(entry, data, &mut output)?;
            }
            Ok(true)
        })
        .map_err(|error| format!("The portable 7z could not be unpacked ({error})."))?;
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sevenz_rust2::ArchiveWriter;

    fn fixture(path: &Path, entries: &[(&str, u32, &[u8])]) {
        let mut writer = ArchiveWriter::new(File::create(path).unwrap()).unwrap();
        for &(name, attributes, data) in entries {
            let mut entry = ArchiveEntry::new_file(name);
            entry.has_windows_attributes = attributes != 0;
            entry.windows_attributes = attributes;
            writer.push_archive_entry(entry, Some(data)).unwrap();
        }
        writer.finish().unwrap();
    }

    #[test]
    fn extraction_preserves_the_root_executable_and_other_files() {
        let directory = tempfile::tempdir().unwrap();
        let package = directory.path().join("portable.7z");
        let target = directory.path().join("output");
        fixture(&package, &[("wrapper/sample.exe", 0, b"fixture"), ("wrapper/res/data", 0, b"resource")]);
        assert_eq!(inspect(&package, "sample").unwrap(), Path::new("sample.exe"));
        let files = extract(&package, &target).unwrap();
        assert!(files.contains(&PathBuf::from("wrapper/sample.exe")));
        assert_eq!(fs::read(target.join("wrapper/res/data")).unwrap(), b"resource");
    }

    #[test]
    fn unsafe_names_links_and_aliases_are_rejected_before_writing() {
        for (name, attributes) in [
            ("../outside", 0),
            ("data/../../outside", 0),
            ("data\\file", 0),
            ("file:stream", 0),
            ("nul.txt", 0),
            ("data/link", (0o120777 << 16) | 0x8000),
            ("data/reparse", 0x400),
            ("SAMPLE.EXE", 0),
        ] {
            let directory = tempfile::tempdir().unwrap();
            let package = directory.path().join("portable.7z");
            let target = directory.path().join("output");
            fixture(&package, &[("sample.exe", 0, b"fixture"), (name, attributes, b"test")]);
            assert!(extract(&package, &target).is_err(), "{name}");
            assert!(!target.exists(), "{name}");
        }
    }

    #[test]
    fn oversized_expansion_is_refused_before_decoding_the_files() {
        let directory = tempfile::tempdir().unwrap();
        let package = directory.path().join("portable.7z");
        let bytes = vec![0; 128 * 1024];
        fixture(&package, &[("sample.exe", 0, &bytes)]);
        let packed = fs::metadata(&package).unwrap().len();
        assert!(packed < bytes.len() as u64);
        assert!(reader(&package, packed).err().is_some_and(|why| why.contains("too large")));
    }
}
