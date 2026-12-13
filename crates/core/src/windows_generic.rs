//! Generic per-user install of a Windows x64 package that arrives as data (a tag, a file name, a SHA-256, a kind),
//! the pure part: what a file is, which switches install it for the user alone, and which uninstall strings are
//! safe to run. The running, the registry and the files are in `artcraft_launcher_native::windows_generic`.
//!
//! The kind of a package is read from the file's own bytes, never from its name or from what the data says
//! ([`identify`]); a kind the data declares that the file does not have is a refusal ([`Package::agrees_with`]).
//! The product code of an MSI is read from the package itself ([`msi_package_code`]), so that what the launcher takes back
//! is that product and nothing else. Four kinds install: NSIS, Inno Setup, Windows Installer (MSI) and a portable ZIP. Everything else a `.exe` can
//! be (a WiX bundle, InstallShield, a self-extracting archive) is refused with the reason in a sentence, and so is a
//! setup whose manifest asks Windows for administrator rights: the launcher installs for the user's own account and
//! never elevates ([`Identified::asks_administrator`]).

use std::io::{self, Read};

/// The kinds of package the generic install runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Nullsoft Scriptable Install System.
    Nsis,
    /// Inno Setup.
    Inno,
    /// Windows Installer package (`.msi`), installed for the user with `ALLUSERS=2 MSIINSTALLPERUSER=1`.
    Msi,
    /// Portable ZIP, unpacked into a folder of the user's own.
    Zip,
}

impl Kind {
    /// The words for the kind in messages.
    pub fn label(self) -> &'static str {
        match self {
            Self::Nsis => "NSIS setup",
            Self::Inno => "Inno Setup",
            Self::Msi => "Windows Installer",
            Self::Zip => "portable ZIP",
        }
    }

    /// The kind a data entry declares, in the spelling of the signed list (`nsis`, `inno`, `msi`, `zip`).
    pub fn declared(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "nsis" => Some(Self::Nsis),
            "inno" => Some(Self::Inno),
            "msi" => Some(Self::Msi),
            "zip" => Some(Self::Zip),
            _ => None,
        }
    }

    /// The name the staged copy of a package of this kind is given (the real name is never used on disk).
    pub fn staged_name(self) -> &'static str {
        match self {
            Self::Nsis | Self::Inno => "setup.exe",
            Self::Msi => "package.msi",
            Self::Zip => "package.zip",
        }
    }

    /// The command line (after the program) of a silent install of an NSIS or Inno setup into `folder`, for the
    /// user's own account. Each item goes to the command line as it is, without further quoting: the setups parse
    /// their own folder switch (`/D=` must be last and takes no quotes, even for a path with spaces). `folder` must
    /// pass [`crate::windows_setups::folder_refusal`] first (see [`Self::setup_args`]).
    pub fn setup_args_unchecked(self, folder: &str) -> Vec<String> {
        match self {
            // `/currentuser` is the switch of the per-user mode of the common multi-user scripts; a script that does not
            // know it ignores it.
            Self::Nsis => vec!["/S".into(), "/currentuser".into(), format!("/D={folder}")],
            Self::Inno => vec![
                "/VERYSILENT".into(),
                "/SUPPRESSMSGBOXES".into(),
                "/NORESTART".into(),
                "/SP-".into(),
                "/CURRENTUSER".into(),
                format!("/DIR=\"{folder}\""),
            ],
            Self::Msi | Self::Zip => Vec::new(),
        }
    }

    /// [`Self::setup_args_unchecked`] for a folder that passes the check of what a command line can carry.
    pub fn setup_args(self, folder: &str) -> Result<Vec<String>, &'static str> {
        if let Some(refusal) = crate::windows_setups::folder_refusal(folder) {
            return Err(refusal);
        }
        match self {
            Self::Nsis | Self::Inno => Ok(self.setup_args_unchecked(folder)),
            Self::Msi | Self::Zip => Err("This kind of package is not run as a setup program."),
        }
    }

    /// The command line of a silent uninstall by the uninstaller that sits in `folder` (NSIS runs it in place with
    /// `_?=`, which makes it wait; Inno needs no folder).
    pub fn uninstall_args_unchecked(self, folder: &str) -> Vec<String> {
        match self {
            Self::Nsis => vec!["/S".into(), format!("_?={folder}")],
            Self::Inno => vec!["/VERYSILENT".into(), "/SUPPRESSMSGBOXES".into(), "/NORESTART".into()],
            Self::Msi | Self::Zip => Vec::new(),
        }
    }

    /// [`Self::uninstall_args_unchecked`] for a folder that passes the check.
    pub fn uninstall_args(self, folder: &str) -> Result<Vec<String>, &'static str> {
        if let Some(refusal) = crate::windows_setups::folder_refusal(folder) {
            return Err(refusal);
        }
        match self {
            Self::Nsis | Self::Inno => Ok(self.uninstall_args_unchecked(folder)),
            Self::Msi | Self::Zip => Err("This kind of package has no uninstaller program."),
        }
    }
}

/// What an entry of the signed list says its package is. The automatic check knows a package by its format only (`Msi`,
/// `PortableZip`, `SetupExe`), so a setup program is declared without its family: NSIS or Inno, whichever the file turns out
/// to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Declared {
    Nsis,
    Inno,
    /// A setup program, NSIS or Inno.
    Setup,
    Msi,
    Zip,
}

impl Declared {
    /// The format of the automatic check (`PackageKind`) as the kind it declares, for the formats the generic install runs.
    pub fn of_format(kind: crate::PackageKind) -> Option<Self> {
        match kind {
            crate::PackageKind::Msi => Some(Self::Msi),
            crate::PackageKind::PortableZip => Some(Self::Zip),
            crate::PackageKind::SetupExe => Some(Self::Setup),
            _ => None,
        }
    }

    /// Whether a file of kind `found` is what was declared.
    pub fn accepts(self, found: Kind) -> bool {
        match self {
            Self::Nsis => found == Kind::Nsis,
            Self::Inno => found == Kind::Inno,
            Self::Setup => matches!(found, Kind::Nsis | Kind::Inno),
            Self::Msi => found == Kind::Msi,
            Self::Zip => found == Kind::Zip,
        }
    }

    /// The words for the declared kind in messages.
    pub fn label(self) -> &'static str {
        match self {
            Self::Nsis => Kind::Nsis.label(),
            Self::Inno => Kind::Inno.label(),
            Self::Setup => "setup program (NSIS or Inno Setup)",
            Self::Msi => Kind::Msi.label(),
            Self::Zip => Kind::Zip.label(),
        }
    }
}

impl From<Kind> for Declared {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Nsis => Self::Nsis,
            Kind::Inno => Self::Inno,
            Kind::Msi => Self::Msi,
            Kind::Zip => Self::Zip,
        }
    }
}

/// One entry of the signed list: what to install, as data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// The release tag the file belongs to (recorded, shown, never part of a path).
    pub tag: String,
    /// The file's name in the release.
    pub file: String,
    /// The SHA-256 of the file, 64 lowercase hex digits.
    pub sha256: String,
    /// The file's size in bytes.
    pub size: u64,
    /// The kind the entry declares.
    pub kind: Declared,
    /// Whether the entry requires a machine install: Windows is asked for
    /// permission (declining it ends the install or removal) and the card
    /// says so before the click.
    pub machine_scope: bool,
}

impl Package {
    /// Whether the entry is well formed: a tag and a plain file name, a SHA-256, a size.
    pub fn check(&self) -> Result<(), String> {
        if self.tag.trim().is_empty() || self.tag.chars().any(char::is_control) {
            return Err("The entry has no usable release tag.".into());
        }
        let plain = !self.file.is_empty()
            && !self.file.contains(['/', '\\', ':'])
            && !self.file.chars().any(char::is_control)
            && self.file != "."
            && self.file != "..";
        if !plain {
            return Err("The entry's file name is not a plain file name.".into());
        }
        if self.sha256.len() != 64 || !self.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            return Err("The entry's SHA-256 is not 64 lowercase hexadecimal digits.".into());
        }
        if self.size == 0 {
            return Err("The entry has no size.".into());
        }
        Ok(())
    }

    /// The package an entry of the automatic check describes, for the formats the generic install runs.
    pub fn from_check(entry: &crate::auto_check::AutoCheck) -> Option<Self> {
        Some(Self {
            tag: entry.tag.clone(),
            file: entry.asset.clone(),
            sha256: entry.sha256.clone(),
            size: entry.size,
            kind: Declared::of_format(entry.kind)?,
            machine_scope: crate::auto_check::machine_scope(entry),
        })
    }

    /// Whether the kind the entry declares is the kind the file is; the sentence for the user when it is not.
    pub fn agrees_with(&self, found: Kind) -> Result<(), String> {
        if self.kind.accepts(found) {
            return Ok(());
        }
        Err(format!("The list says this package is a {} but the downloaded file is a {}. It was not run.", self.kind.label(), found.label()))
    }
}

/// Why a file is not a package the generic install runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// An installer program of no kind the launcher knows.
    Unknown,
    /// Carries the marks of both an NSIS and an Inno setup: nothing is guessed.
    Ambiguous,
    /// A WiX Burn bundle: it chains packages, some of them per machine, and its own switches are not the launcher's.
    WixBundle,
    /// An InstallShield setup.
    InstallShield,
    /// A self-extracting archive: it runs whatever it carries.
    SelfExtracting,
    /// A Windows Installer patch (`.msp`), not a package.
    Patch,
    /// An OLE file that is not a Windows Installer package.
    NotInstaller,
}

impl Problem {
    /// The sentence for the user.
    pub fn sentence(self) -> &'static str {
        match self {
            Self::Unknown => {
                "The downloaded file is not an NSIS, Inno Setup, Windows Installer or ZIP package the launcher knows how to install for your account only. It was not run."
            }
            Self::Ambiguous => {
                "The downloaded installer carries the marks of two kinds of setup, so the launcher cannot tell how to run it safely. It was not run."
            }
            Self::WixBundle => {
                "The downloaded installer is a WiX bundle, which can install other packages for the whole computer. The launcher installs only for your own account, so it did not run it."
            }
            Self::InstallShield => {
                "The downloaded installer is an InstallShield setup, which the launcher cannot run silently for your account only. It was not run."
            }
            Self::SelfExtracting => "The downloaded file is a self-extracting archive, which runs what it carries. The launcher did not run it.",
            Self::Patch => "The downloaded file is a Windows Installer patch, not a package. It was not run.",
            Self::NotInstaller => "The downloaded file is not a Windows Installer package. It was not run.",
        }
    }
}

/// What [`identify`] found in a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Identified {
    /// The kind of package, or why it is none.
    pub kind: Result<Kind, Problem>,
    /// The program's manifest asks Windows for administrator rights (`requireAdministrator`).
    pub asks_administrator: bool,
}

impl Identified {
    /// The sentence for a setup that asks for administrator rights, if this one does.
    pub fn elevation_refusal(&self, app_name: &str) -> Option<String> {
        self.asks_administrator.then(|| {
            format!("{app_name}'s installer asks Windows for administrator rights, to install for the whole computer. The launcher installs only for your own account and never asks for those rights, so it did not run it.")
        })
    }
}

/// The marks looked for in a program, and what each means.
const MARKS: [&[u8]; 7] = [
    b"Inno Setup Setup Data (",
    b"\xef\xbe\xad\xdeNullsoftInst",
    b".wixburn",
    b"InstallShield",
    b"7z\xbc\xaf\x27\x1c",
    b"level=\"requireAdministrator\"",
    b"level='requireAdministrator'",
];
const INNO: usize = 0;
const NSIS: usize = 1;
const WIX: usize = 2;
const INSTALLSHIELD: usize = 3;
const SEVEN_ZIP: usize = 4;
/// The marks from this one on are the manifest asking for administrator rights.
const ADMIN_FROM: usize = 5;

/// The class ids of the Windows Installer file types, as the 16 bytes an OLE file carries in its root entry.
const MSI_PACKAGE: [u8; 16] = [0x84, 0x10, 0x0c, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46];
const MSI_PATCH: [u8; 16] = [0x86, 0x10, 0x0c, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46];
const OLE: [u8; 8] = [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];

/// Reads the whole file once, in blocks, and says what it is. Hostile bytes only ever give a [`Problem`] or a plain kind.
pub fn identify(mut file: impl Read) -> io::Result<Identified> {
    let mut block = vec![0u8; 1 << 20];
    let mut head = Vec::with_capacity(8);
    let mut window: Vec<u8> = Vec::new();
    let mut found = [false; MARKS.len()];
    let (mut package, mut patch) = (false, false);
    let keep = MARKS.iter().map(|mark| mark.len()).chain([MSI_PACKAGE.len()]).max().unwrap_or(16) - 1;
    loop {
        let read = file.read(&mut block)?;
        if read == 0 {
            break;
        }
        if head.len() < 8 {
            let take = (8 - head.len()).min(read);
            head.extend_from_slice(&block[..take]);
        }
        let is_zip = head.starts_with(b"PK\x03\x04") || head.starts_with(b"PK\x05\x06");
        if is_zip {
            // A ZIP is a ZIP whatever else is in it; the archive itself is read (and bounded) when it is unpacked.
            return Ok(Identified { kind: Ok(Kind::Zip), asks_administrator: false });
        }
        window.extend_from_slice(&block[..read]);
        for (index, mark) in MARKS.iter().enumerate() {
            found[index] |= contains(&window, mark);
        }
        package |= contains(&window, &MSI_PACKAGE);
        patch |= contains(&window, &MSI_PATCH);
        let cut = window.len().saturating_sub(keep);
        window.drain(..cut);
    }
    let asks_administrator = found[ADMIN_FROM..].iter().any(|seen| *seen);
    let kind = if head.starts_with(&OLE) {
        match (package, patch) {
            (true, false) => Ok(Kind::Msi),
            (_, true) => Err(Problem::Patch),
            _ => Err(Problem::NotInstaller),
        }
    } else if !head.starts_with(b"MZ") {
        Err(Problem::Unknown)
    } else if found[WIX] {
        Err(Problem::WixBundle)
    } else if found[INSTALLSHIELD] {
        Err(Problem::InstallShield)
    } else if found[SEVEN_ZIP] {
        Err(Problem::SelfExtracting)
    } else {
        match (found[INNO], found[NSIS]) {
            (true, false) => Ok(Kind::Inno),
            (false, true) => Ok(Kind::Nsis),
            (true, true) => Err(Problem::Ambiguous),
            (false, false) => Err(Problem::Unknown),
        }
    };
    // Only a program has a manifest.
    Ok(Identified { kind, asks_administrator: asks_administrator && matches!(kind, Ok(Kind::Nsis | Kind::Inno)) })
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|window| window == needle)
}

/// The `msiexec` command line of a silent per-user install of `msi`, with Windows Installer's log at `log`.
/// `ALLUSERS=2` with `MSIINSTALLPERUSER=1` is the documented way to ask a dual-scope package for a per-user install.
pub fn msi_install_args(msi: &str, log: &str) -> Vec<String> {
    vec!["/i".into(), msi.into(), "/qn".into(), "/norestart".into(), "/l*v".into(), log.into(), "ALLUSERS=2".into(), "MSIINSTALLPERUSER=1".into()]
}

/// The `msiexec` command line for a silent whole-machine install.
pub fn msi_machine_install_args(msi: &str) -> Vec<String> {
    vec!["/i".into(), msi.into(), "/qn".into(), "/norestart".into(), "ALLUSERS=1".into()]
}

/// The `msiexec` command line of a silent removal of the product `code` (`{GUID}`), or `None` for text that is not one.
pub fn msi_uninstall_args(code: &str) -> Option<Vec<String>> {
    is_product_code(code).then(|| vec!["/x".into(), code.into(), "/qn".into(), "/norestart".into()])
}

/// Whether `text` is a product code: `{` and 8-4-4-4-12 hexadecimal digits and `}`.
pub fn is_product_code(text: &str) -> bool {
    let inner = match text.strip_prefix('{').and_then(|rest| rest.strip_suffix('}')) {
        Some(inner) => inner,
        None => return false,
    };
    let groups: Vec<&str> = inner.split('-').collect();
    groups.len() == 5 && [8, 4, 4, 4, 12].iter().zip(&groups).all(|(len, group)| group.len() == *len && group.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// The program an uninstall string starts: a quoted path, or the text up to the first `.exe`. Never anything else on
/// the string is run: the launcher gives the uninstaller its own switches.
pub fn uninstall_program(uninstall_string: &str) -> Option<String> {
    let text = uninstall_string.trim();
    let program = if let Some(rest) = text.strip_prefix('"') {
        rest.split('"').next()?.to_string()
    } else {
        let end = text.to_ascii_lowercase().find(".exe")? + 4;
        text[..end].to_string()
    };
    let usable = !program.is_empty() && !program.chars().any(|c| c.is_control() || matches!(c, '<' | '>' | '|' | '*' | '?'));
    usable.then_some(program)
}

/// The product code in an `msiexec` uninstall string (`MsiExec.exe /X{GUID}` or `/I{GUID}`), if it is one.
pub fn msi_product_code(uninstall_string: &str) -> Option<String> {
    let program = uninstall_program(uninstall_string)?;
    let name = program.rsplit(['\\', '/']).next()?;
    if !name.eq_ignore_ascii_case("msiexec.exe") {
        return None;
    }
    let start = uninstall_string.find('{')?;
    let end = start + uninstall_string[start..].find('}')? + 1;
    let code = &uninstall_string[start..end];
    is_product_code(code).then(|| code.to_ascii_uppercase())
}

/// The ProductCode of a Windows Installer package, read from the package's own `Property` table. The launcher removes
/// exactly this product, and only this one, if an install has to be taken back or is later removed: the codes a
/// system happens to show as new are not the package's to remove.
///
/// Reads the OLE compound file by hand (header, FAT, directory, mini stream) and the three streams of the database
/// that hold the table (`_StringPool`, `_StringData`, `Property`); every size and chain is bounded, and a file that is
/// not as expected gives an error, never a guess.
pub fn msi_package_code<R: Read + io::Seek>(file: R) -> Result<String, String> {
    let Some(code) = msi_property(file, b"ProductCode")? else { return Err("The package has no ProductCode.".into()) };
    if is_product_code(&code) { Ok(code) } else { Err("The package's ProductCode is not a product code.".into()) }
}

/// Whether the package installs for the whole computer whoever starts it: its own `Property` table pins
/// `ALLUSERS` to `1`, or an action its `InstallExecuteSequence` table schedules asks for administrator
/// rights (a custom action running without impersonation) or pins `ALLUSERS` to `1`. Anything else
/// (no such property, empty, `2`, no such action) leaves the scope to the install, which asks
/// Windows Installer for the user's own account (`ALLUSERS=2 MSIINSTALLPERUSER=1`).
pub fn msi_is_per_machine<R: Read + io::Seek>(file: R) -> Result<bool, String> {
    let mut found = Compound::open(file)?;
    if msi_property_in(&mut found, b"ALLUSERS")?.is_some_and(|value| value == "1") {
        return Ok(true);
    }
    msi_schedules_admin_action(&mut found)
}

/// The value of `name` in the package's own `Property` table, or `None` when the table names no such property.
/// The ProductCode the launcher reads is uppercased, as Windows Installer registers it; any other value is read
/// as it is written.
fn msi_property<R: Read + io::Seek>(file: R, name: &[u8]) -> Result<Option<String>, String> {
    let mut found = Compound::open(file)?;
    msi_property_in(&mut found, name)
}

fn msi_property_in<R: Read + io::Seek>(found: &mut Compound<R>, name: &[u8]) -> Result<Option<String>, String> {
    let pool = found.stream("_StringPool")?;
    let data = found.stream("_StringData")?;
    let bytes = found.stream("Property")?;
    for row in msi_table(&pool, &data, &bytes, &[MsiColumn::Text, MsiColumn::Text])? {
        let mut cells = row.into_iter();
        let (Some(MsiCell::Text(key)), Some(value)) = (cells.next(), cells.next()) else { continue };
        if key == name {
            let mut text = match value {
                MsiCell::Text(text) => String::from_utf8_lossy(text).into_owned(),
                MsiCell::Null => String::new(),
                MsiCell::Number(_) => return Err("The package's property is not in its string table.".into()),
            };
            if name == b"ProductCode" {
                text.make_ascii_uppercase();
            }
            return Ok(Some(text));
        }
    }
    Ok(None)
}

/// A column of a database table: text from the string pool, or a number stored as it is.
#[derive(Clone, Copy)]
enum MsiColumn {
    Text,
    Number,
}

/// A cell of a database table row: text borrows the string pool, a number is read as it is.
/// Nothing is allocated per cell; only the value the caller keeps is ever owned.
enum MsiCell<'a> {
    Text(&'a [u8]),
    Number(u32),
    Null,
}

/// The rows of a database table with the platform's fixed `columns` (Windows Installer keeps these
/// schemas: `Property` is property, value; `CustomAction` is action, type, source, target;
/// `InstallExecuteSequence` is action, condition, sequence). The tables are stored column by column:
/// a text column refers to the pool with 2 bytes, or 3 when the pool holds more than 65535 strings,
/// while a number column always reads 2 bytes. Every size and chain is bounded, and a file that is
/// not as expected gives an error, never a guess.
fn msi_table<'a>(pool: &'a [u8], data: &'a [u8], bytes: &'a [u8], columns: &[MsiColumn]) -> Result<Vec<Vec<MsiCell<'a>>>, String> {
    let header = u32_at(pool, 0).ok_or("The package's string table is cut short.")?;
    let width = if header & 0x8000_0000 != 0 { 3 } else { 2 };
    let mut strings: Vec<&'a [u8]> = vec![b""];
    let mut offset = 0usize;
    let mut entry = 4usize;
    while entry + 4 <= pool.len() {
        let length = usize::from(u16_at(pool, entry).ok_or("The package's string table is cut short.")?);
        let text = data.get(offset..offset + length).ok_or("The package's string data is cut short.")?;
        strings.push(text);
        offset += length;
        entry += 4;
    }
    let cell_width = |kind: &MsiColumn| match kind {
        MsiColumn::Text => width,
        MsiColumn::Number => 2,
    };
    let stride: usize = columns.iter().map(cell_width).sum();
    let rows = bytes.len().checked_div(stride).unwrap_or_default();
    let mut starts = Vec::with_capacity(columns.len());
    let mut start = 0usize;
    for kind in columns {
        starts.push(start);
        start += rows * cell_width(kind);
    }
    let mut out = Vec::with_capacity(rows);
    for row in 0..rows {
        let mut cells = Vec::with_capacity(columns.len());
        for (column, kind) in columns.iter().enumerate() {
            let at = starts[column] + row * cell_width(kind);
            let raw = bytes.get(at..at + cell_width(kind)).ok_or("The package's string table is cut short.")?;
            let raw = raw.iter().rev().fold(0u32, |value, byte| (value << 8) | u32::from(*byte));
            cells.push(match kind {
                MsiColumn::Number => MsiCell::Number(raw),
                MsiColumn::Text if raw == 0 => MsiCell::Null,
                MsiColumn::Text => match strings.get(raw as usize) {
                    Some(text) => MsiCell::Text(text),
                    None => return Err("The package's string table is cut short.".into()),
                },
            });
        }
        out.push(cells);
    }
    Ok(out)
}

/// Whether an action the install runs asks for administrator rights: a custom action running without
/// impersonation (its type carries `msidbCustomActionTypeNoImpersonate`, elevated, or as SYSTEM when
/// deferred), or one setting `ALLUSERS` to `1` (type 51 sets the property its `Source` names to its
/// `Target`). Only actions the `InstallExecuteSequence` table schedules count; a table the package
/// does not have schedules nothing, and conditions are not evaluated: a scheduled action counts.
fn msi_schedules_admin_action<R: Read + io::Seek>(found: &mut Compound<R>) -> Result<bool, String> {
    use MsiCell as Cell;
    use MsiColumn as Column;
    if !found.has_stream("InstallExecuteSequence") || !found.has_stream("CustomAction") {
        return Ok(false);
    }
    let pool = found.stream("_StringPool")?;
    let data = found.stream("_StringData")?;
    let sequence = found.stream("InstallExecuteSequence")?;
    let custom = found.stream("CustomAction")?;
    let mut scheduled = std::collections::BTreeSet::new();
    for row in msi_table(&pool, &data, &sequence, &[Column::Text, Column::Text, Column::Number])? {
        if let [Cell::Text(action), ..] = row.as_slice() {
            scheduled.insert(*action);
        }
    }
    for row in msi_table(&pool, &data, &custom, &[Column::Text, Column::Number, Column::Text, Column::Text])? {
        let [Cell::Text(action), Cell::Number(kind), source, target] = row.as_slice() else { continue };
        let action: &[u8] = action;
        if !scheduled.contains(action) {
            continue;
        }
        if kind & 0x800 != 0 {
            return Ok(true);
        }
        if kind & 63 == 51
            && matches!(source, Cell::Text(text) if *text == b"ALLUSERS")
            && matches!(target, Cell::Text(text) if std::str::from_utf8(text).is_ok_and(|text| text.trim() == "1"))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

/// The little-endian 32-bit words of `bytes` (a trailing part of a word is dropped).
fn words(bytes: &[u8]) -> Vec<u32> {
    (0..bytes.len() / 4).filter_map(|i| u32_at(bytes, 4 * i)).collect()
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// The largest stream read from a package, and the most sectors followed in one chain.
const MAX_STREAM: usize = 64 << 20;
const END_OF_CHAIN: u32 = 0xffff_fffa;

/// The names of an MSI's streams are written with 6 bits per character in the private range `U+3800..U+4840`.
fn decode_stream_name(raw: &str) -> String {
    const ALPHABET: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._";
    let mut out = String::new();
    for ch in raw.chars() {
        let code = u32::from(ch);
        match code {
            0x3800..0x4800 => {
                let value = (code - 0x3800) as usize;
                out.push(char::from(ALPHABET[value & 63]));
                out.push(char::from(ALPHABET[value >> 6]));
            }
            0x4800..0x4840 => out.push(char::from(ALPHABET[(code - 0x4800) as usize])),
            // U+4840 marks a table; the name of the table follows.
            0x4840 => {}
            _ => out.push(ch),
        }
    }
    out
}

struct Compound<R> {
    file: R,
    sector: u64,
    fat: Vec<u32>,
    streams: Vec<(String, u32, u64)>,
    mini_cutoff: u64,
    mini_fat: Vec<u32>,
    mini_stream: Vec<u8>,
}

impl<R: Read + io::Seek> Compound<R> {
    fn open(mut file: R) -> Result<Self, String> {
        let bad = |why: &str| format!("The package is not a readable Windows Installer file ({why}).");
        let mut header = [0u8; 512];
        file.seek(io::SeekFrom::Start(0)).map_err(|e| e.to_string())?;
        file.read_exact(&mut header).map_err(|_| bad("too short"))?;
        if header[..8] != OLE {
            return Err(bad("no OLE header"));
        }
        let shift = u32::from(u16_at(&header, 30).ok_or_else(|| bad("header"))?);
        if shift != 9 && shift != 12 {
            return Err(bad("sector size"));
        }
        let sector = 1u64 << shift;
        let field = |at: usize| u32_at(&header, at).ok_or_else(|| bad("header"));
        let (fat_count, first_dir, mini_cutoff, first_mini_fat, mini_fat_count, first_difat, difat_count) =
            (field(44)?, field(48)?, u64::from(field(56)?), field(60)?, field(64)?, field(68)?, field(72)?);
        let mut this = Self { file, sector, fat: Vec::new(), streams: Vec::new(), mini_cutoff, mini_fat: Vec::new(), mini_stream: Vec::new() };
        // The sectors that hold the FAT: the first 109 are in the header, the rest in a chain of index sectors.
        let mut fat_sectors: Vec<u32> = (0..109).filter_map(|i| u32_at(&header, 76 + 4 * i)).collect();
        let mut next = first_difat;
        for _ in 0..difat_count.min(4096) {
            if next >= END_OF_CHAIN {
                break;
            }
            let index = this.read_sector(next)?;
            let entries = (sector / 4) as usize;
            fat_sectors.extend((0..entries - 1).filter_map(|i| u32_at(&index, 4 * i)));
            next = u32_at(&index, 4 * (entries - 1)).unwrap_or(END_OF_CHAIN);
        }
        fat_sectors.truncate(fat_count.min(1 << 14) as usize);
        for id in fat_sectors {
            let block = this.read_sector(id)?;
            this.fat.extend(words(&block));
        }
        let directory = this.read_chain(first_dir, None)?;
        for slot in 0..directory.len() / 128 {
            let raw = &directory[slot * 128..slot * 128 + 128];
            let name_len = usize::from(u16_at(raw, 64).unwrap_or(0)).min(64);
            let name_bytes = &raw[..name_len.saturating_sub(2)];
            let units: Vec<u16> = (0..name_bytes.len() / 2).filter_map(|i| u16_at(name_bytes, 2 * i)).collect();
            let kind = raw[66];
            let start = u32_at(raw, 116).unwrap_or(END_OF_CHAIN);
            let size = u64::from(u32_at(raw, 120).unwrap_or(0));
            this.streams.push((
                if kind == 2 || kind == 5 { decode_stream_name(&String::from_utf16_lossy(&units)) } else { String::new() },
                start,
                size,
            ));
            if kind == 5 {
                // The root entry's stream is the mini stream: the small streams, packed.
                this.mini_stream = this.read_chain(start, Some(size))?;
            }
        }
        if mini_fat_count > 0 {
            let table = this.read_chain(first_mini_fat, None)?;
            this.mini_fat = words(&table);
        }
        Ok(this)
    }

    /// One sector. The last sector of a package may be shorter than the others (the file ends where its data does):
    /// what is missing reads as zeros; a sector that starts past the end of the file is an error.
    fn read_sector(&mut self, id: u32) -> Result<Vec<u8>, String> {
        let mut block = vec![0u8; self.sector as usize];
        self.file.seek(io::SeekFrom::Start((u64::from(id) + 1) * self.sector)).map_err(|e| e.to_string())?;
        let mut got = 0;
        while got < block.len() {
            let read = self.file.read(&mut block[got..]).map_err(|e| e.to_string())?;
            if read == 0 {
                break;
            }
            got += read;
        }
        if got == 0 {
            return Err("The package is cut short.".into());
        }
        Ok(block)
    }

    fn read_chain(&mut self, start: u32, size: Option<u64>) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        let (mut id, mut steps) = (start, 0usize);
        while id < END_OF_CHAIN {
            steps += 1;
            if steps > self.fat.len() + 1 || out.len() > MAX_STREAM {
                return Err("The package's sector chain does not end.".into());
            }
            out.extend(self.read_sector(id)?);
            id = *self.fat.get(id as usize).ok_or("The package's sector chain leaves its table.")?;
        }
        if let Some(size) = size {
            out.truncate(size as usize);
        }
        Ok(out)
    }

    /// The bytes of the stream called `name` (as the database names it, without the table mark).
    fn has_stream(&self, name: &str) -> bool {
        self.streams.iter().any(|(found, ..)| found == name)
    }

    fn stream(&mut self, name: &str) -> Result<Vec<u8>, String> {
        let &(_, start, size) = self.streams.iter().find(|(found, ..)| found == name).ok_or_else(|| format!("The package has no {name}."))?;
        if size as usize > MAX_STREAM {
            return Err("The package's database is larger than the launcher reads.".into());
        }
        if size < self.mini_cutoff {
            let (mut out, mut id, mut steps) = (Vec::new(), start, 0usize);
            while id < END_OF_CHAIN {
                steps += 1;
                if steps > self.mini_fat.len() + 1 {
                    return Err("The package's small-stream chain does not end.".into());
                }
                let at = id as usize * 64;
                out.extend_from_slice(self.mini_stream.get(at..at + 64).ok_or("The package's small stream is cut short.")?);
                id = *self.mini_fat.get(id as usize).ok_or("The package's small-stream chain leaves its table.")?;
            }
            out.truncate(size as usize);
            return Ok(out);
        }
        self.read_chain(start, Some(size))
    }
}

/// Builders of Windows Installer packages for the tests of this crate and of the launcher's (feature `test-support`):
/// a compound file with the three streams that hold the `Property` table.
#[cfg(any(test, feature = "test-support"))]
pub mod test_support {
    use super::MSI_PACKAGE;
    use super::OLE;

    /// The name of a table stream as a database writes it: the mark, then the characters packed 6 bits each.
    pub fn stream_name(name: &str) -> String {
        const ALPHABET: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz._";
        let value = |c: char| ALPHABET.find(c).map_or(0, |at| at as u32);
        let chars: Vec<char> = name.chars().collect();
        let mut out = String::from('\u{4840}');
        for pair in chars.chunks(2) {
            let code = if pair.len() == 2 { 0x3800 + value(pair[0]) + (value(pair[1]) << 6) } else { 0x4800 + value(pair[0]) };
            out.push(char::from_u32(code).unwrap_or('?'));
        }
        out
    }

    /// A version 3 compound file (512-byte sectors) holding `streams`, the small ones in the mini stream like a real package.
    pub fn compound(streams: &[(String, Vec<u8>)], loop_in_fat: bool) -> Vec<u8> {
        let mut mini: Vec<u8> = Vec::new();
        let mut mini_fat: Vec<u32> = Vec::new();
        let mut big: Vec<(usize, Vec<u8>)> = Vec::new();
        let mut entries: Vec<(String, u32, u64)> = Vec::new();
        for (index, (name, data)) in streams.iter().enumerate() {
            if data.len() < 4096 {
                let start = mini_fat.len() as u32;
                let count = data.len().div_ceil(64).max(1);
                for part in 0..count {
                    mini_fat.push(if part + 1 == count { 0xffff_fffe } else { mini_fat.len() as u32 + 1 });
                }
                let mut padded = data.clone();
                padded.resize(count * 64, 0);
                mini.extend(padded);
                entries.push((name.clone(), start, data.len() as u64));
            } else {
                entries.push((name.clone(), 0, data.len() as u64));
                big.push((index, data.clone()));
            }
        }
        let dir_sectors = (1 + entries.len()).div_ceil(4);
        let mini_fat_sectors = mini_fat.len().div_ceil(128).max(1);
        let mini_sectors = mini.len().div_ceil(512).max(1);
        let (fat_at, dir_at, mfat_at, mini_at) = (0u32, 1u32, 1 + dir_sectors as u32, 1 + (dir_sectors + mini_fat_sectors) as u32);
        let mut next = mini_at + mini_sectors as u32;
        let mut fat = vec![0xffff_ffffu32; 128];
        fat[fat_at as usize] = 0xffff_fffd;
        let chain = |fat: &mut Vec<u32>, start: u32, count: u32| {
            for part in 0..count {
                fat[(start + part) as usize] = if part + 1 == count { 0xffff_fffe } else { start + part + 1 };
            }
        };
        chain(&mut fat, dir_at, dir_sectors as u32);
        chain(&mut fat, mfat_at, mini_fat_sectors as u32);
        chain(&mut fat, mini_at, mini_sectors as u32);
        let mut body: Vec<(u32, Vec<u8>)> = Vec::new();
        for (index, data) in &big {
            let count = data.len().div_ceil(512) as u32;
            chain(&mut fat, next, count);
            entries[*index].1 = next;
            let mut padded = data.clone();
            padded.resize(count as usize * 512, 0);
            body.push((next, padded));
            next += count;
        }
        if loop_in_fat {
            // The first big stream's chain points back at its own first sector.
            if let Some((index, _)) = big.first() {
                let start = entries[*index].1 as usize;
                let count = big[0].1.len().div_ceil(512);
                fat[start + count - 1] = start as u32;
            }
        }
        let mut directory = vec![0u8; dir_sectors * 512];
        let mut put = |slot: usize, name: &str, kind: u8, start: u32, size: u64| {
            let units: Vec<u16> = name.encode_utf16().collect();
            let at = slot * 128;
            for (i, unit) in units.iter().enumerate() {
                directory[at + 2 * i..at + 2 * i + 2].copy_from_slice(&unit.to_le_bytes());
            }
            directory[at + 64..at + 66].copy_from_slice(&((units.len() as u16 + 1) * 2).to_le_bytes());
            directory[at + 66] = kind;
            if kind == 5 {
                directory[at + 80..at + 96].copy_from_slice(&MSI_PACKAGE);
            }
            directory[at + 116..at + 120].copy_from_slice(&start.to_le_bytes());
            directory[at + 120..at + 128].copy_from_slice(&size.to_le_bytes());
        };
        put(0, "Root Entry", 5, mini_at, mini.len() as u64);
        for (slot, (name, start, size)) in entries.iter().enumerate() {
            put(slot + 1, name, 2, *start, *size);
        }
        let mut header = vec![0u8; 512];
        header[..8].copy_from_slice(&OLE);
        header[24..26].copy_from_slice(&0x3eu16.to_le_bytes());
        header[26..28].copy_from_slice(&3u16.to_le_bytes());
        header[28..30].copy_from_slice(&0xfffeu16.to_le_bytes());
        header[30..32].copy_from_slice(&9u16.to_le_bytes());
        header[32..34].copy_from_slice(&6u16.to_le_bytes());
        header[44..48].copy_from_slice(&1u32.to_le_bytes());
        header[48..52].copy_from_slice(&dir_at.to_le_bytes());
        header[56..60].copy_from_slice(&4096u32.to_le_bytes());
        header[60..64].copy_from_slice(&mfat_at.to_le_bytes());
        header[64..68].copy_from_slice(&(mini_fat_sectors as u32).to_le_bytes());
        header[68..72].copy_from_slice(&0xffff_fffeu32.to_le_bytes());
        header[76..80].copy_from_slice(&fat_at.to_le_bytes());
        for i in 1..109 {
            header[76 + 4 * i..80 + 4 * i].copy_from_slice(&0xffff_ffffu32.to_le_bytes());
        }
        let mut file = header;
        file.extend(fat.iter().flat_map(|word| word.to_le_bytes()));
        file.extend(directory);
        let mut mini_fat_bytes: Vec<u8> = mini_fat.iter().flat_map(|word| word.to_le_bytes()).collect();
        mini_fat_bytes.resize(mini_fat_sectors * 512, 0xff);
        file.extend(mini_fat_bytes);
        let mut mini_bytes = mini;
        mini_bytes.resize(mini_sectors * 512, 0);
        file.extend(mini_bytes);
        for (_, data) in body {
            file.extend(data);
        }
        file
    }

    /// A package whose Property table holds `rows`, as `(property, value)`.
    pub fn msi_with(rows: &[(&str, &str)], wide: bool) -> Vec<u8> {
        msi_with_tables(rows, &[], &[], wide)
    }

    fn push_unique<'a>(texts: &mut Vec<&'a str>, text: &'a str) {
        if !texts.contains(&text) {
            texts.push(text);
        }
    }

    /// The string pool and data for `texts`, with the pool header marking the wide width.
    fn string_pool(texts: &[&str], wide: bool) -> (Vec<u8>, Vec<u8>) {
        let mut pool = (if wide { 0x8000_04e4u32 } else { 0x04e4 }).to_le_bytes().to_vec();
        let mut data = Vec::new();
        for text in texts {
            pool.extend((text.len() as u16).to_le_bytes());
            pool.extend(1u16.to_le_bytes());
            data.extend(text.as_bytes());
        }
        (pool, data)
    }

    /// A synthetic package with only `rows` in `Property`: no `CustomAction` or
    /// `InstallExecuteSequence` streams, for the branch that schedules nothing.
    pub fn msi_without_extra_tables(rows: &[(&str, &str)], wide: bool) -> Vec<u8> {
        let mut texts: Vec<&str> = Vec::new();
        for (key, value) in rows {
            push_unique(&mut texts, key);
            push_unique(&mut texts, value);
        }
        let width = if wide { 3 } else { 2 };
        let (pool, data) = string_pool(&texts, wide);
        let index = |text: &str| texts.iter().position(|t| *t == text).map_or(0, |at| at as u32 + 1);
        let mut property = Vec::new();
        for (key, _) in rows {
            property.extend(&index(key).to_le_bytes()[..width]);
        }
        for (_, value) in rows {
            property.extend(&index(value).to_le_bytes()[..width]);
        }
        compound(&[(stream_name("_StringPool"), pool), (stream_name("_StringData"), data), (stream_name("Property"), property)], false)
    }

    /// A synthetic package with `rows` in `Property`, `customs` as `(action, type, source, target)` in
    /// `CustomAction`, and `sequences` as scheduled action names in `InstallExecuteSequence`.
    pub fn msi_with_tables(rows: &[(&str, &str)], customs: &[(&str, u16, &str, &str)], sequences: &[&str], wide: bool) -> Vec<u8> {
        let mut texts: Vec<&str> = Vec::new();
        for (key, value) in rows {
            push_unique(&mut texts, key);
            push_unique(&mut texts, value);
        }
        for (action, _, source, target) in customs {
            push_unique(&mut texts, action);
            push_unique(&mut texts, source);
            push_unique(&mut texts, target);
        }
        for action in sequences {
            push_unique(&mut texts, action);
        }
        let width = if wide { 3 } else { 2 };
        let (pool, data) = string_pool(&texts, wide);
        let index = |text: &str| texts.iter().position(|t| *t == text).map_or(0, |at| at as u32 + 1);
        let mut property = Vec::new();
        for (key, _) in rows {
            property.extend(&index(key).to_le_bytes()[..width]);
        }
        for (_, value) in rows {
            property.extend(&index(value).to_le_bytes()[..width]);
        }
        let mut custom = Vec::new();
        for (action, _, _, _) in customs {
            custom.extend(&index(action).to_le_bytes()[..width]);
        }
        // A number column always reads 2 bytes, whatever the string pool's width.
        for (_, kind, _, _) in customs {
            custom.extend(&kind.to_le_bytes());
        }
        for (_, _, source, _) in customs {
            custom.extend(&index(source).to_le_bytes()[..width]);
        }
        for (_, _, _, target) in customs {
            custom.extend(&index(target).to_le_bytes()[..width]);
        }
        let mut sequence = Vec::new();
        for action in sequences {
            sequence.extend(&index(action).to_le_bytes()[..width]);
        }
        for _ in sequences {
            // The condition is a text column holding no string: a null reference at the pool's width.
            sequence.extend(&0u32.to_le_bytes()[..width]);
        }
        for (order, _) in sequences.iter().enumerate() {
            sequence.extend(&((order + 100) as u16).to_le_bytes());
        }
        compound(
            &[
                (stream_name("_StringPool"), pool),
                (stream_name("_StringData"), data),
                (stream_name("Property"), property),
                (stream_name("CustomAction"), custom),
                (stream_name("InstallExecuteSequence"), sequence),
            ],
            false,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::{compound, msi_with, stream_name};
    use super::*;

    const NSIS_MARK: &[u8] = b"\xef\xbe\xad\xdeNullsoftInst";
    const INNO_MARK: &[u8] = b"Inno Setup Setup Data (6.4.3) (u)";

    fn exe(parts: &[&[u8]]) -> Vec<u8> {
        let mut bytes = b"MZ".to_vec();
        bytes.extend_from_slice(&[0; 3000]);
        for part in parts {
            bytes.extend_from_slice(part);
            bytes.extend_from_slice(&[0; 200]);
        }
        bytes
    }

    fn what(bytes: &[u8]) -> Identified {
        identify(bytes).unwrap()
    }

    fn package() -> Package {
        Package { tag: "v1.2.3".into(), file: "app-setup.exe".into(), sha256: "a".repeat(64), size: 10, kind: Declared::Nsis, machine_scope: false }
    }

    #[test]
    fn the_kind_comes_from_the_bytes_whatever_the_name_says() {
        assert_eq!(what(&exe(&[NSIS_MARK])).kind, Ok(Kind::Nsis));
        assert_eq!(what(&exe(&[INNO_MARK])).kind, Ok(Kind::Inno));
        assert_eq!(what(b"PK\x03\x04 anything").kind, Ok(Kind::Zip));
        let mut msi = OLE.to_vec();
        msi.extend_from_slice(&[0; 900]);
        msi.extend_from_slice(&MSI_PACKAGE);
        assert_eq!(what(&msi).kind, Ok(Kind::Msi));
    }

    #[test]
    fn what_the_data_declares_must_be_what_the_file_is() {
        let entry = package();
        assert!(entry.agrees_with(Kind::Nsis).is_ok());
        let refused = entry.agrees_with(Kind::Inno).unwrap_err();
        assert!(refused.contains("NSIS") && refused.contains("Inno") && refused.ends_with("not run."));
    }

    #[test]
    fn only_a_winget_machine_scope_entry_marks_the_package_for_a_prompt() {
        use crate::PackageKind;
        use crate::auto_check::{AutoCheck, Source};
        let checked = |source: Source, scope: Option<&str>| AutoCheck {
            date: "2026-12-10".into(),
            tag: "v1.2.3".into(),
            asset: "app-setup.exe".into(),
            kind: PackageKind::SetupExe,
            sha256: "a".repeat(64),
            size: 10,
            source,
            url: Some("https://example.com/app-setup.exe".into()),
            scope: scope.map(str::to_string),
            file_version: None,
            sample: false,
            mac: None,
            rule: None,
            archive: None,
            expired: false,
        };
        assert!(Package::from_check(&checked(Source::Winget, Some("machine"))).unwrap().machine_scope);
        assert!(!Package::from_check(&checked(Source::Winget, None)).unwrap().machine_scope);
        assert!(!Package::from_check(&checked(Source::Winget, Some("user"))).unwrap().machine_scope);
        assert!(!Package::from_check(&checked(Source::Digest, Some("machine"))).unwrap().machine_scope);
    }

    #[test]
    fn a_file_of_two_kinds_or_of_none_is_refused_not_guessed() {
        assert_eq!(what(&exe(&[NSIS_MARK, INNO_MARK])).kind, Err(Problem::Ambiguous));
        assert_eq!(what(&exe(&[])).kind, Err(Problem::Unknown));
        assert_eq!(what(b"").kind, Err(Problem::Unknown));
        assert_eq!(what(b"#!/bin/sh\nrm -rf /\n").kind, Err(Problem::Unknown));
        assert_eq!(what(&OLE).kind, Err(Problem::NotInstaller), "an OLE file that is not an installer");
    }

    #[test]
    fn bundles_chains_and_self_extracting_archives_are_refused_even_with_a_setup_mark() {
        assert_eq!(what(&exe(&[NSIS_MARK, b".wixburn"])).kind, Err(Problem::WixBundle));
        assert_eq!(what(&exe(&[INNO_MARK, b"InstallShield Setup Launcher"])).kind, Err(Problem::InstallShield));
        assert_eq!(what(&exe(&[b"7z\xbc\xaf\x27\x1c\0\x04"])).kind, Err(Problem::SelfExtracting));
        let mut patch = OLE.to_vec();
        patch.extend_from_slice(&MSI_PATCH);
        assert_eq!(what(&patch).kind, Err(Problem::Patch));
        for problem in [
            Problem::Unknown,
            Problem::Ambiguous,
            Problem::WixBundle,
            Problem::InstallShield,
            Problem::SelfExtracting,
            Problem::Patch,
            Problem::NotInstaller,
        ] {
            assert!(problem.sentence().ends_with('.'), "{problem:?}");
        }
    }

    #[test]
    fn a_mark_cut_by_a_block_boundary_is_still_found_and_only_where_it_is() {
        let mut bytes = exe(&[]);
        bytes.resize((1 << 20) - 5, 0);
        bytes.extend_from_slice(NSIS_MARK);
        bytes.extend_from_slice(&[0; 100]);
        assert_eq!(what(&bytes).kind, Ok(Kind::Nsis));
        // The same bytes without the mark are nothing.
        let mut none = exe(&[]);
        none.resize((1 << 20) - 5, 0);
        none.extend_from_slice(&NSIS_MARK[..8]);
        none.extend_from_slice(&[0; 100]);
        assert_eq!(what(&none).kind, Err(Problem::Unknown));
    }

    #[test]
    fn an_installer_that_asks_for_administrator_rights_is_told_so_before_it_runs() {
        let admin = exe(&[NSIS_MARK, b"<requestedExecutionLevel level=\"requireAdministrator\" uiAccess=\"false\"/>"]);
        let found = what(&admin);
        assert_eq!(found.kind, Ok(Kind::Nsis));
        assert!(found.asks_administrator);
        assert!(found.elevation_refusal("Demo").unwrap().contains("Demo's installer asks Windows for administrator rights"));
        let user = exe(&[NSIS_MARK, b"<requestedExecutionLevel level=\"asInvoker\" uiAccess=\"false\"/>"]);
        assert!(!what(&user).asks_administrator);
        assert!(what(&user).elevation_refusal("Demo").is_none());
        let single = exe(&[INNO_MARK, b"<requestedExecutionLevel level='requireAdministrator'/>"]);
        assert!(what(&single).asks_administrator);
        // A manifest line in a file that is not a program says nothing.
        assert!(!what(b"PK\x03\x04 level=\"requireAdministrator\"").asks_administrator);
    }

    #[test]
    fn switches_install_for_the_user_only_and_keep_a_folder_with_spaces_whole() {
        let folder = r"C:\Users\Ada Lovelace\AppData\Local\ShiftAnything\apps\demo";
        let nsis = Kind::Nsis.setup_args(folder).unwrap();
        assert_eq!(nsis, ["/S".to_string(), "/currentuser".into(), format!("/D={folder}")]);
        assert_eq!(nsis.last().unwrap(), &format!("/D={folder}"), "/D= is last and unquoted");
        let inno = Kind::Inno.setup_args(folder).unwrap();
        assert!(
            inno.contains(&"/CURRENTUSER".to_string())
                && inno.contains(&"/VERYSILENT".to_string())
                && inno.contains(&"/SUPPRESSMSGBOXES".to_string())
        );
        assert!(Kind::Msi.setup_args(folder).is_err() && Kind::Zip.setup_args(folder).is_err());
        let msi = msi_install_args(r"C:\x\package.msi", r"C:\x\package.log");
        assert!(msi.contains(&"ALLUSERS=2".to_string()) && msi.contains(&"MSIINSTALLPERUSER=1".to_string()) && msi.contains(&"/qn".to_string()));
        assert!(!msi.iter().any(|arg| arg == "ALLUSERS=1"));
    }

    #[test]
    fn a_folder_that_could_start_another_argument_is_refused() {
        for folder in [r"relative\path", "C:\\a\"b", "C:\\a/b", "C:\\a\\", "C:\\a\nb", "C:\\a|b", ""] {
            assert!(Kind::Nsis.setup_args(folder).is_err(), "{folder:?}");
            assert!(Kind::Inno.setup_args(folder).is_err(), "{folder:?}");
        }
    }

    #[test]
    fn an_entry_must_be_well_formed() {
        assert!(package().check().is_ok());
        for bad in [
            Package { tag: " ".into(), ..package() },
            Package { file: "..\\evil.exe".into(), ..package() },
            Package { file: "C:\\evil.exe".into(), ..package() },
            Package { file: "a/b.exe".into(), ..package() },
            Package { file: String::new(), ..package() },
            Package { sha256: "A".repeat(64), ..package() },
            Package { sha256: "a".repeat(63), ..package() },
            Package { size: 0, ..package() },
        ] {
            assert!(bad.check().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_setup_is_declared_by_format_alone_and_either_family_matches_it() {
        use crate::PackageKind;
        assert_eq!(Declared::of_format(PackageKind::SetupExe), Some(Declared::Setup));
        assert_eq!(Declared::of_format(PackageKind::Msi), Some(Declared::Msi));
        assert_eq!(Declared::of_format(PackageKind::PortableZip), Some(Declared::Zip));
        for other in [PackageKind::AppImage, PackageKind::Dmg, PackageKind::Deb] {
            assert_eq!(Declared::of_format(other), None, "{other:?}");
        }
        assert!(Declared::Setup.accepts(Kind::Nsis) && Declared::Setup.accepts(Kind::Inno));
        assert!(!Declared::Setup.accepts(Kind::Msi) && !Declared::Setup.accepts(Kind::Zip));
        assert!(!Declared::Msi.accepts(Kind::Zip) && !Declared::Zip.accepts(Kind::Nsis));
        // a setup declared by format that turns out to be an MSI is refused, with both words in the sentence
        let entry = Package { kind: Declared::Setup, ..package() };
        let refused = entry.agrees_with(Kind::Msi).unwrap_err();
        assert!(refused.contains("setup program") && refused.contains("Windows Installer") && refused.ends_with("not run."), "{refused}");
        assert!(entry.agrees_with(Kind::Inno).is_ok());
    }

    #[test]
    fn the_declared_kind_has_the_spelling_of_the_list() {
        assert_eq!(Kind::declared("NSIS"), Some(Kind::Nsis));
        assert_eq!(Kind::declared(" inno "), Some(Kind::Inno));
        assert_eq!(Kind::declared("msi"), Some(Kind::Msi));
        assert_eq!(Kind::declared("zip"), Some(Kind::Zip));
        assert_eq!(Kind::declared("exe"), None);
        assert_eq!(Kind::declared(""), None);
    }

    #[test]
    fn only_a_real_product_code_reaches_msiexec() {
        let code = "{3F2504E0-4F89-11D3-9A0C-0305E82C3301}";
        assert!(is_product_code(code));
        assert_eq!(msi_uninstall_args(code).unwrap(), ["/x", code, "/qn", "/norestart"]);
        for bad in [
            "",
            "{}",
            "3F2504E0-4F89-11D3-9A0C-0305E82C3301",
            "{3F2504E0-4F89-11D3-9A0C-0305E82C3301} /q",
            "{3F2504E0-4F89-11D3-9A0C-0305E82C330Z}",
            "{3F2504E0-4F89-11D3-9A0C}",
            "{3F2504E0-4F89-11D3-9A0C-0305E82C3301-1}",
        ] {
            assert!(!is_product_code(bad) && msi_uninstall_args(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn the_program_of_an_uninstall_string_is_only_its_first_path() {
        assert_eq!(
            uninstall_program(r#""C:\Users\Ada Lovelace\AppData\Local\Apps\demo\unins000.exe" /SILENT"#).as_deref(),
            Some(r"C:\Users\Ada Lovelace\AppData\Local\Apps\demo\unins000.exe")
        );
        assert_eq!(
            uninstall_program(r"C:\Users\Ada\Apps\demo\Uninstall Demo.exe /allusers").as_deref(),
            Some(r"C:\Users\Ada\Apps\demo\Uninstall Demo.exe")
        );
        assert_eq!(uninstall_program(r#""C:\a\u.exe" & del C:\x"#).as_deref(), Some(r"C:\a\u.exe"), "what follows is never run");
        for bad in ["", "   ", "cmd /c del x", r#""""#] {
            assert_eq!(uninstall_program(bad), None, "{bad:?}");
        }
        assert_eq!(
            msi_product_code(r"MsiExec.exe /X{3F2504E0-4F89-11D3-9A0C-0305E82C3301}").as_deref(),
            Some("{3F2504E0-4F89-11D3-9A0C-0305E82C3301}")
        );
        assert_eq!(msi_product_code(r#""C:\a\unins000.exe" {3F2504E0-4F89-11D3-9A0C-0305E82C3301}"#), None, "only msiexec takes a product code");
    }

    const CODE: &str = "{3F2504E0-4F89-11D3-9A0C-0305E82C3301}";

    #[test]
    fn the_product_code_is_read_from_the_package_itself() {
        for wide in [false, true] {
            let bytes = msi_with(&[("ProductName", "Demo"), ("ProductCode", CODE), ("ProductVersion", "1.2.3"), ("Manufacturer", "Me")], wide);
            assert_eq!(msi_package_code(io::Cursor::new(&bytes)).as_deref(), Ok(CODE), "wide={wide}");
            assert_eq!(identify(&bytes[..]).unwrap().kind, Ok(Kind::Msi), "the same file is recognised as a package");
        }
        // The code is read in capitals, as Windows Installer registers it.
        let lower = msi_with(&[("ProductCode", &CODE.to_ascii_lowercase())], false);
        assert_eq!(msi_package_code(io::Cursor::new(&lower)).as_deref(), Ok(CODE));
    }

    #[test]
    fn only_a_package_pinned_for_everyone_counts_as_per_machine() {
        let machine = msi_with(&[("ProductCode", CODE), ("ALLUSERS", "1")], false);
        assert!(msi_is_per_machine(io::Cursor::new(&machine)).unwrap(), "ALLUSERS=1 installs for the whole computer");
        for rows in [
            vec![("ProductCode", CODE)],
            vec![("ProductCode", CODE), ("ALLUSERS", "")],
            vec![("ProductCode", CODE), ("ALLUSERS", "2")],
            vec![("ProductCode", CODE), ("ALLUSERS", "perUser")],
        ] {
            let bytes = msi_with(&rows, false);
            assert!(!msi_is_per_machine(io::Cursor::new(&bytes)).unwrap(), "{rows:?} leaves the scope to the install");
        }
        let full = msi_with(&[("ProductCode", CODE), ("ALLUSERS", "1")], false);
        assert!(msi_is_per_machine(io::Cursor::new(full[..600].to_vec())).is_err(), "a cut file stays an error");
        // A package without the CustomAction and InstallExecuteSequence streams schedules
        // nothing: the branch for missing streams, not empty tables, decides.
        for wide in [false, true] {
            use super::test_support::msi_without_extra_tables;
            let bytes = msi_without_extra_tables(&[("ProductCode", CODE)], wide);
            assert!(!msi_is_per_machine(io::Cursor::new(&bytes)).unwrap(), "no streams schedule nothing, wide={wide}");
        }
    }

    #[test]
    fn a_scheduled_action_that_asks_for_rights_or_pins_all_users_counts_as_per_machine() {
        use super::test_support::msi_with_tables;
        let agent = |customs: &[(&str, u16, &str, &str)], sequences: &[&str], wide: bool| {
            msi_is_per_machine(io::Cursor::new(msi_with_tables(&[("ProductCode", CODE)], customs, sequences, wide))).unwrap()
        };
        for wide in [false, true] {
            // A deferred action running without impersonation runs as SYSTEM: administrator rights.
            assert!(agent(&[("ElevatedCA", 3073, "Binary", "")], &["ElevatedCA"], wide), "NoImpersonate runs elevated, wide={wide}");
            // Type 51 sets the property its Source names: ALLUSERS=1 pins the whole computer.
            assert!(agent(&[("SetAllUsers", 51, "ALLUSERS", "1")], &["SetAllUsers"], wide), "a setter of ALLUSERS=1 pins the machine, wide={wide}");
            // An immediate action with impersonation asks for nothing more than the install.
            assert!(!agent(&[("PlainCA", 1, "Binary", "")], &["PlainCA"], wide), "an impersonated action stays per user, wide={wide}");
            // An elevated action the sequence never schedules is not run.
            assert!(!agent(&[("ElevatedCA", 3073, "Binary", "")], &["OtherCA"], wide), "an unscheduled action is not run, wide={wide}");
            // A setter of anything but ALLUSERS=1 leaves the scope to the install.
            assert!(!agent(&[("SetAllUsers", 51, "ALLUSERS", "2")], &["SetAllUsers"], wide), "ALLUSERS=2 stays per user, wide={wide}");
            assert!(!agent(&[("SetOther", 51, "OTHER", "1")], &["SetOther"], wide), "another property stays per user, wide={wide}");
        }
        // The property is read from Source, never from the action's own name.
        assert!(!agent(&[("ALLUSERS", 51, "OTHER", "1")], &["ALLUSERS"], false), "an action merely named ALLUSERS pins nothing");
        assert!(!agent(&[("SetAllUsers", 1, "ALLUSERS", "1")], &["SetAllUsers"], false), "only type 51 sets a property");
    }

    #[test]
    fn a_package_that_ends_with_a_short_last_sector_is_still_read() {
        // Real packages end where their data does: the last sector is not padded to 512 bytes.
        let mut bytes = msi_with(&[("ProductName", "Demo"), ("ProductCode", CODE)], false);
        while bytes.last() == Some(&0) {
            bytes.pop();
        }
        assert!(!bytes.len().is_multiple_of(512), "the last sector is short");
        assert_eq!(msi_package_code(io::Cursor::new(&bytes)).as_deref(), Ok(CODE));
    }

    #[test]
    fn a_package_whose_code_cannot_be_read_is_an_error_not_a_guess() {
        let other = msi_with(&[("ProductName", "Demo"), ("UpgradeCode", CODE)], false);
        assert!(msi_package_code(io::Cursor::new(&other)).unwrap_err().contains("no ProductCode"));
        let not_a_code = msi_with(&[("ProductCode", "{not a code}")], false);
        assert!(msi_package_code(io::Cursor::new(&not_a_code)).unwrap_err().contains("not a product code"));
        assert!(msi_package_code(io::Cursor::new(b"MZ not an OLE file at all".to_vec())).is_err());
        assert!(msi_package_code(io::Cursor::new(Vec::new())).is_err());
        let full = msi_with(&[("ProductCode", CODE)], false);
        for cut in [512usize, 600, 1024, 1536] {
            assert!(msi_package_code(io::Cursor::new(full[..cut].to_vec())).is_err(), "cut at {cut}");
        }
    }

    #[test]
    fn hostile_bytes_in_the_container_never_loop_or_panic() {
        // a chain that points back at itself
        let big = vec![0u8; 5000];
        let looped =
            compound(&[(stream_name("_StringPool"), big), (stream_name("_StringData"), vec![0; 10]), (stream_name("Property"), vec![0; 10])], true);
        assert!(msi_package_code(io::Cursor::new(&looped)).is_err());
        // every byte after the header flipped, one at a time over a stretch, must give an answer (a code or an error)
        let good = msi_with(&[("ProductCode", CODE), ("ProductName", "Demo")], false);
        for at in (512..good.len()).step_by(7) {
            let mut broken = good.clone();
            broken[at] ^= 0xff;
            let _ = msi_package_code(io::Cursor::new(&broken));
        }
        // a header that claims a huge sector chain and one that claims 4096-byte sectors
        let mut huge = good.clone();
        huge[44..48].copy_from_slice(&u32::MAX.to_le_bytes());
        let _ = msi_package_code(io::Cursor::new(&huge));
        let mut sectors = good;
        sectors[30..32].copy_from_slice(&12u16.to_le_bytes());
        assert!(msi_package_code(io::Cursor::new(&sectors)).is_err());
    }

    #[test]
    fn stream_names_are_decoded_from_the_packed_form() {
        assert_eq!(decode_stream_name(&stream_name("_StringPool")), "_StringPool");
        assert_eq!(decode_stream_name(&stream_name("Property")), "Property");
        assert_eq!(decode_stream_name("\u{5}SummaryInformation"), "\u{5}SummaryInformation");
    }
}
