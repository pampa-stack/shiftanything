//! Generic per-user install of a Windows x64 package that arrives as data (a tag, a file name, a SHA-256, a kind),
//! the pure part: what a file is, which switches install it for the user alone, and which uninstall strings are
//! safe to run. The running, the registry and the files are in `artcraft_launcher_native::windows_generic`.
//!
//! The kind of a package is read from the file's own bytes, never from its name or from what the data says
//! ([`identify`]); a kind the data declares that the file does not have is a refusal ([`Package::agrees_with`]).
//! Four kinds install: NSIS, Inno Setup, Windows Installer (MSI) and a portable ZIP. Everything else a `.exe` can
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
    pub kind: Kind,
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

    /// Whether the kind the entry declares is the kind the file is; the sentence for the user when it is not.
    pub fn agrees_with(&self, found: Kind) -> Result<(), String> {
        if self.kind == found {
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

#[cfg(test)]
mod tests {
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
        Package { tag: "v1.2.3".into(), file: "app-setup.exe".into(), sha256: "a".repeat(64), size: 10, kind: Kind::Nsis }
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
}
