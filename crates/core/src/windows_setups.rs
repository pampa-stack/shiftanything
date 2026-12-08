//! Windows x64 setup programs (`.exe`) whose cycle has passed (lot W2, 0.26): the recipe and the receipts.
//!
//! The same rule as the Windows MSIs and portable ZIPs ([`crate::windows_zips`]), written in
//! `docs/install-sources.md`: a version is installed on Windows only with a receipt for its package (file name,
//! size, SHA-256), added in the same change that records its cycle (install the previous version, open, update,
//! open, remove, with the app's own data kept). The logs are in `docs/verification/cicli-windows-w2-026/<app>/`.
//!
//! A setup program is not a package the launcher can read: it runs it. So the recipe is narrow on purpose.
//!
//! - Only two installer families, [`Installer::Inno`] and [`Installer::Nsis`], each with its own silent
//!   switches. The family is written in the table and checked against the downloaded file itself
//!   ([`Installer::sniff`]): a setup of another family, or of an unknown one, is refused before it runs.
//! - Only per-user installs ([`Scope::PerUser`]) run. A setup that needs administrator rights
//!   ([`Scope::Administrator`]) is refused with a sentence that says so ([`Setup::refusal`]); the launcher never
//!   installs per machine, and never lets a setup ask for elevation behind the user's back.
//! - The setup installs into a folder the launcher chose (`<apps>/<id>`), so the launcher knows where the
//!   program, and its uninstaller, are, and removes exactly that.

use std::io::{self, Read};

/// The family of a setup program, which decides its silent switches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Installer {
    /// Inno Setup: `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART`.
    Inno,
    /// Nullsoft Scriptable Install System: `/S`.
    Nsis,
}

/// Who the install is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Installs into the user's own folders and registry, with no elevation: the only scope the launcher runs.
    PerUser,
    /// Needs administrator rights (per machine): refused, with a sentence that says so.
    Administrator,
}

/// Where the installed version is read from, to check it is the release that was asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VersionFrom {
    /// The program's own `ProductVersion`.
    Exe,
    /// The `DisplayVersion` the setup registered under the user's uninstall entries for the install folder (for the
    /// programs whose executable reports another number).
    Registry,
}

/// One app that installs on Windows x64 from a reviewed setup program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    /// Catalog id.
    pub id: &'static str,
    /// Repository whose releases carry the setup.
    pub repo: &'static str,
    pub installer: Installer,
    pub scope: Scope,
    /// The program's executable, relative to the install folder.
    pub exe: &'static str,
    /// The uninstaller the setup writes, relative to the install folder.
    pub uninstaller: &'static str,
    /// The executable reports its version with a trailing `.0` (`2.0.0.0` for `2.0.0`).
    pub zero_revision: bool,
    pub version_from: VersionFrom,
}

/// One reviewed setup program: exact repository, release tag, file name, size and SHA-256.
pub struct Receipt {
    pub repo: &'static str,
    pub tag: &'static str,
    pub name: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// The apps that install on Windows x64 from a reviewed setup program.
pub const APPS: &[Setup] = &[
    Setup {
        id: "jan",
        repo: "janhq/jan",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "Jan-Desktop.exe",
        uninstaller: "uninstall.exe",
        zero_revision: false,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "paseo",
        repo: "getpaseo/paseo",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "Paseo.exe",
        uninstaller: "Uninstall Paseo.exe",
        zero_revision: true,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "aiderdesk",
        repo: "magiksoft/aider-desk",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "aider-desk.exe",
        uninstaller: "Uninstall aider-desk.exe",
        zero_revision: true,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "jitsi-meet",
        repo: "jitsi/jitsi-meet-electron",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "Jitsi Meet.exe",
        uninstaller: "Uninstall Jitsi Meet.exe",
        zero_revision: true,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "openchamber",
        repo: "openchamber/openchamber",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "OpenChamber.exe",
        uninstaller: "Uninstall OpenChamber.exe",
        zero_revision: true,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "openwork-desktop",
        repo: "different-ai/openwork",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "OpenWork.exe",
        uninstaller: "Uninstall OpenWork.exe",
        zero_revision: true,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "deepchat",
        repo: "ThinkInAIXYZ/deepchat",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "DeepChat.exe",
        uninstaller: "Uninstall DeepChat.exe",
        zero_revision: true,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "zettlr",
        repo: "Zettlr/Zettlr",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "Zettlr.exe",
        uninstaller: "Uninstall Zettlr.exe",
        zero_revision: false,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "actual",
        repo: "actualbudget/actual",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "Actual.exe",
        uninstaller: "Uninstall Actual.exe",
        zero_revision: true,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "sigil",
        repo: "Sigil-Ebook/Sigil",
        installer: Installer::Inno,
        scope: Scope::PerUser,
        exe: "Sigil.exe",
        uninstaller: "unins000.exe",
        zero_revision: true,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "openmausbot",
        repo: "milind-soni/OpenMausBot",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "OpenMausBot.exe",
        uninstaller: "Uninstall OpenMausBot.exe",
        zero_revision: true,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "joplin",
        repo: "laurent22/joplin",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "Joplin.exe",
        uninstaller: "Uninstall Joplin.exe",
        zero_revision: true,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "super-productivity",
        repo: "super-productivity/super-productivity",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "Super Productivity.exe",
        uninstaller: "Uninstall Super Productivity.exe",
        zero_revision: true,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "mister-download-manager",
        repo: "anefzaoui/misterdownloadmanager",
        installer: Installer::Inno,
        scope: Scope::PerUser,
        exe: "misterdownloadmanager.exe",
        uninstaller: "unins000.exe",
        zero_revision: false,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "orca",
        repo: "stablyai/orca",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "Orca.exe",
        uninstaller: "Uninstall Orca.exe",
        zero_revision: true,
        version_from: VersionFrom::Exe,
    },
    Setup {
        id: "vibe-transcribe",
        repo: "thewh1teagle/vibe",
        installer: Installer::Nsis,
        scope: Scope::PerUser,
        exe: "vibe.exe",
        uninstaller: "uninstall.exe",
        zero_revision: false,
        version_from: VersionFrom::Registry,
    },
];

pub const RECEIPTS: &[Receipt] = &[
    Receipt {
        repo: "janhq/jan",
        tag: "v0.8.7",
        name: "Jan_0.8.7_x64-setup.exe",
        size: 559_876_648,
        sha256: "d44c587c53e6eff8c00a01c171d23eff31d3a4ecaa88936c0d253b0bd5248952",
    },
    Receipt {
        repo: "janhq/jan",
        tag: "v0.8.8",
        name: "Jan_0.8.8_x64-setup.exe",
        size: 571_697_752,
        sha256: "08aca371733b76200e44e95d677cdd15e96609f86f919de57b97a5358ca21e9b",
    },
    Receipt {
        repo: "getpaseo/paseo",
        tag: "v0.20.1",
        name: "Paseo-Setup-0.20.1-x64.exe",
        size: 165_316_389,
        sha256: "d052c0c3007be35f327c8647cb8b54f0781168df126f8b500ca2be3c3cf8e5ed",
    },
    Receipt {
        repo: "getpaseo/paseo",
        tag: "v0.20.2",
        name: "Paseo-Setup-0.20.2-x64.exe",
        size: 165_321_476,
        sha256: "3d18b9c3d56dda1d2f7c7cb119468d19bdd2356559563c04390294ef1e178c28",
    },
    Receipt {
        repo: "magiksoft/aider-desk",
        tag: "v0.94.0",
        name: "aider-desk-0.94.0-setup.exe",
        size: 286_171_561,
        sha256: "61558e1f953cbc6d1cedf3ec033b2ff2113a17582c6d666feabccdaa0e475df8",
    },
    Receipt {
        repo: "magiksoft/aider-desk",
        tag: "v0.95.0",
        name: "aider-desk-0.95.0-setup.exe",
        size: 286_276_195,
        sha256: "66dacbc1c7fd2184a746729f3ab42fb330032859aad0eaa5a9278d72055de8f7",
    },
    Receipt {
        repo: "jitsi/jitsi-meet-electron",
        tag: "v2026.8.0",
        name: "jitsi-meet.exe",
        size: 287_556_661,
        sha256: "7879fd567241dc741ffce9cbc3ab6d52a52a2f2142a24a39d28dd091ac6c54e2",
    },
    Receipt {
        repo: "jitsi/jitsi-meet-electron",
        tag: "v2026.10.0",
        name: "jitsi-meet.exe",
        size: 323_096_616,
        sha256: "30e56ea530efd1eeee44ef9ef9f8db9e3d2890f1543024574de5d56bffe5d9dc",
    },
    Receipt {
        repo: "openchamber/openchamber",
        tag: "v2.8.2",
        name: "OpenChamber-2.8.2-win-x64.exe",
        size: 158_524_841,
        sha256: "65894499bcf8867e2fd895eb54d8a0a49272335d0f1ad10e3fc87e412819bbb1",
    },
    Receipt {
        repo: "openchamber/openchamber",
        tag: "v2.9.0",
        name: "OpenChamber-2.9.0-win-x64.exe",
        size: 170_393_713,
        sha256: "08bc590cd24d829376490a15d2066371576186bf25dcee41a78e58d96dc39220",
    },
    Receipt {
        repo: "different-ai/openwork",
        tag: "v0.18.75",
        name: "openwork-win-x64-0.18.75.exe",
        size: 336_232_688,
        sha256: "297c38b9cd0c325a29ace0e0f3fc0ab610c4c88e134fb750db879f9c28d5d91b",
    },
    Receipt {
        repo: "different-ai/openwork",
        tag: "v0.18.76",
        name: "openwork-win-x64-0.18.76.exe",
        size: 350_438_024,
        sha256: "0035996ee89a70f1ab81db5b34a8bd5d2785c1cd615b0ee58ece283bf36991cb",
    },
    Receipt {
        repo: "ThinkInAIXYZ/deepchat",
        tag: "v1.1.4",
        name: "DeepChat-1.1.4-windows-x64.exe",
        size: 327_209_695,
        sha256: "b14fc715e8c496a78fde22b2b3520b0935681ef124f43a4346a6716812d8ab59",
    },
    Receipt {
        repo: "ThinkInAIXYZ/deepchat",
        tag: "v1.1.5",
        name: "DeepChat-1.1.5-windows-x64.exe",
        size: 409_787_078,
        sha256: "05b516d273cad3975e03fc005e53ef020748ea0adb852130d8c104e1c091838e",
    },
    Receipt {
        repo: "Zettlr/Zettlr",
        tag: "v4.10.0",
        name: "Zettlr-4.10.0-x64.exe",
        size: 166_182_008,
        sha256: "80fe5a7ce88ce6b47bd71a669ac7a3cb63b2c0a868daddcfcd29e052056eb423",
    },
    Receipt {
        repo: "Zettlr/Zettlr",
        tag: "v4.11.0",
        name: "Zettlr-4.11.0-x64.exe",
        size: 166_195_344,
        sha256: "c2a1cdac2d8b80e188470ff7fbd9f51626cab3fa602d3b297b20110a561fb984",
    },
    Receipt {
        repo: "actualbudget/actual",
        tag: "v26.11.0",
        name: "Actual-windows-x64.exe",
        size: 128_140_481,
        sha256: "57fec4fd4484fa4fb9ac2dd015b9af581b60a00cd798679921b418bfee118cc2",
    },
    Receipt {
        repo: "actualbudget/actual",
        tag: "v26.12.0",
        name: "Actual-windows-x64.exe",
        size: 135_022_442,
        sha256: "d87ecfbf23f592065759a1e87ac148fad8b42fdbb0afc3375c179acdc2fd037c",
    },
    Receipt {
        repo: "Sigil-Ebook/Sigil",
        tag: "2.8.1",
        name: "Sigil-2.8.1-Windows-x64-Setup.exe",
        size: 146_876_685,
        sha256: "9370ffd21c2c650201019ab6b8b8bc2c28e142689cb62cfe77344d82e62a03d7",
    },
    Receipt {
        repo: "Sigil-Ebook/Sigil",
        tag: "2.8.6",
        name: "Sigil-2.8.6-Windows-x64-Setup.exe",
        size: 150_104_398,
        sha256: "95cf12e2611f5cbf38ba079281f7806f696c6e7c81ba5c52112508be2a482d6b",
    },
    Receipt {
        repo: "milind-soni/OpenMausBot",
        tag: "v0.1.197",
        name: "OpenMausBot-0.1.197-setup.exe",
        size: 276_282_912,
        sha256: "dcf6dacdd5460f09e9fdb6991b85d0ec88d7347c0b5f2865df0134102a9ddb1f",
    },
    Receipt {
        repo: "milind-soni/OpenMausBot",
        tag: "v0.1.198",
        name: "OpenMausBot-0.1.198-setup.exe",
        size: 276_853_186,
        sha256: "a1675d44387cd4767a51c5ee8b598ce9e3187e1ca70ac356496ec7cab9b240bd",
    },
    Receipt {
        repo: "laurent22/joplin",
        tag: "v3.7.22",
        name: "Joplin-Setup-3.7.22.exe",
        size: 368_820_432,
        sha256: "ee11551239e7d680f76c6a4ddbc2362dda850981904fdb365298e4d43bf1df4d",
    },
    Receipt {
        repo: "laurent22/joplin",
        tag: "v3.7.24",
        name: "Joplin-Setup-3.7.24.exe",
        size: 368_947_560,
        sha256: "9b528527bf24c4657c35052309437d2798c2ab38f80e32b66f0dedb8daeb3ec9",
    },
    Receipt {
        repo: "super-productivity/super-productivity",
        tag: "v20.2.0",
        name: "Super-Productivity-Setup-x64.exe",
        size: 261_884_016,
        sha256: "bc6e4dda0aa10be93ad7014f49beb5673a29a2b42ad25e2341ec6c08e6c2b123",
    },
    Receipt {
        repo: "super-productivity/super-productivity",
        tag: "v20.3.2",
        name: "Super-Productivity-Setup-x64.exe",
        size: 262_305_432,
        sha256: "e79cef55e563a16479b5c38b92e5e61d1a354b083ef5d4d8407567cdb63d0fc9",
    },
    Receipt {
        repo: "anefzaoui/misterdownloadmanager",
        tag: "v0.5.0",
        name: "MisterDownloadManager-0.5.0-setup.exe",
        size: 16_939_645,
        sha256: "b9d38c1279bb9f28cfd0d82b116d55cd31da3c885d5c4a2fd6b422e9117682a9",
    },
    Receipt {
        repo: "anefzaoui/misterdownloadmanager",
        tag: "v0.5.2",
        name: "MisterDownloadManager-0.5.2-setup.exe",
        size: 17_065_873,
        sha256: "a8c9586fd6e9c6385e3b85242bb658e029be1b9d81ed0911200e272c380ec31d",
    },
    Receipt {
        repo: "stablyai/orca",
        tag: "v1.4.296",
        name: "orca-windows-setup.exe",
        size: 226_592_640,
        sha256: "41258ca16a26ef832a4d00b09d791facb202bf424bc49d537aa994a868130fd9",
    },
    Receipt {
        repo: "stablyai/orca",
        tag: "v1.4.297",
        name: "orca-windows-setup.exe",
        size: 226_701_376,
        sha256: "b6b8459472aef6c32e4f28f42998cb9c22134f5fe044d52133ff5dcb7eb395f0",
    },
    Receipt {
        repo: "thewh1teagle/vibe",
        tag: "v3.3.8",
        name: "vibe_3.3.8_x64-setup.exe",
        size: 44_869_408,
        sha256: "0dc1d82390fa2dc51d5a25cbcebc96ba7818f5711e3dc4ec0e727f0d91bcabdd",
    },
    Receipt {
        repo: "thewh1teagle/vibe",
        tag: "v3.4.0",
        name: "vibe_3.4.0_x64-setup.exe",
        size: 45_026_768,
        sha256: "f8930c332a27b7d5fcb159b0795462861915f931b68b99f5dc218550fd2bfd27",
    },
];

/// The setup recipe of an app, if it has a reviewed one.
pub fn recipe_of(id: &str) -> Option<&'static Setup> {
    APPS.iter().find(|setup| setup.id == id)
}

/// The receipts of one release, as `(name, size, sha256)`.
pub fn for_release(repo: &str, tag: &str) -> impl Iterator<Item = (&'static str, u64, &'static str)> {
    let (repo, tag) = (repo.to_owned(), tag.to_owned());
    RECEIPTS.iter().filter(move |receipt| receipt.repo == repo && receipt.tag == tag).map(|receipt| (receipt.name, receipt.size, receipt.sha256))
}

/// Why an install folder cannot be passed to a setup program on its command line, if it cannot. The folder goes
/// into the command line as text the setup parses itself, so anything that could end the argument early or start
/// another one is refused.
pub fn folder_refusal(folder: &str) -> Option<&'static str> {
    let drive = folder.as_bytes().get(..3).is_some_and(|head| head[0].is_ascii_alphabetic() && head[1] == b':' && head[2] == b'\\');
    if !drive {
        return Some("The installation folder must be a full path on a drive, like C:\\Apps\\Name.");
    }
    if folder.chars().any(|c| c.is_control() || matches!(c, '"' | '/' | '<' | '>' | '|' | '*' | '?')) {
        return Some("The installation folder has a character a setup program cannot take on its command line.");
    }
    if folder.ends_with('\\') {
        return Some("The installation folder must not end with a backslash.");
    }
    None
}

impl Installer {
    /// The words of the setup's own name for the family, for messages.
    pub fn label(self) -> &'static str {
        match self {
            Self::Inno => "Inno Setup",
            Self::Nsis => "NSIS",
        }
    }

    /// The command line (after the program) of a silent per-user install into `folder`. Each item is written to the
    /// command line as it is, without further quoting: the setups parse their own folder switch.
    pub fn install_args(self, folder: &str) -> Result<Vec<String>, &'static str> {
        if let Some(refusal) = folder_refusal(folder) {
            return Err(refusal);
        }
        Ok(match self {
            Self::Inno => vec![
                "/VERYSILENT".into(),
                "/SUPPRESSMSGBOXES".into(),
                "/NORESTART".into(),
                "/SP-".into(),
                "/CURRENTUSER".into(),
                format!("/DIR=\"{folder}\""),
            ],
            // `/D=` must be the last switch and takes no quotes, even for a path with spaces.
            Self::Nsis => vec!["/S".into(), format!("/D={folder}")],
        })
    }

    /// The command line of a silent uninstall of the copy in `folder`.
    pub fn uninstall_args(self, folder: &str) -> Result<Vec<String>, &'static str> {
        if let Some(refusal) = folder_refusal(folder) {
            return Err(refusal);
        }
        Ok(match self {
            Self::Inno => vec!["/VERYSILENT".into(), "/SUPPRESSMSGBOXES".into(), "/NORESTART".into()],
            // `_?=` makes the uninstaller run in place and wait; without it NSIS copies itself to a temporary
            // folder and returns at once, before anything is removed.
            Self::Nsis => vec!["/S".into(), format!("_?={folder}")],
        })
    }

    /// The family a setup program belongs to, read from the file itself, or `None` for a file of no family the
    /// launcher knows. Reads the whole stream once, in blocks.
    pub fn sniff(mut file: impl Read) -> io::Result<Option<Installer>> {
        // The Inno data header starts with its identifier, written uncompressed; the NSIS first header is the magic
        // `EF BE AD DE` followed by `NullsoftInst`.
        const INNO: &[u8] = b"Inno Setup Setup Data (";
        const NSIS: &[u8] = b"\xef\xbe\xad\xdeNullsoftInst";
        let keep = INNO.len().max(NSIS.len()) - 1;
        let mut window: Vec<u8> = Vec::new();
        let mut block = vec![0u8; 1 << 20];
        let (mut inno, mut nsis) = (false, false);
        loop {
            let read = file.read(&mut block)?;
            if read == 0 {
                break;
            }
            window.extend_from_slice(&block[..read]);
            inno |= contains(&window, INNO);
            nsis |= contains(&window, NSIS);
            if inno && nsis {
                break;
            }
            let cut = window.len().saturating_sub(keep);
            window.drain(..cut);
        }
        // A file that carries both marks is not one family: nothing is guessed.
        Ok(match (inno, nsis) {
            (true, false) => Some(Self::Inno),
            (false, true) => Some(Self::Nsis),
            _ => None,
        })
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|window| window == needle)
}

impl Setup {
    /// A sentence for the user when this setup cannot be installed by the launcher, or `None` when it can.
    pub fn refusal(&self, app_name: &str) -> Option<String> {
        match self.scope {
            Scope::PerUser => None,
            Scope::Administrator => Some(format!(
                "{app_name}'s installer needs administrator rights to install for the whole computer. The launcher installs only for your own account, so it did not run it."
            )),
        }
    }

    /// Whether a file of family `found` (read by [`Installer::sniff`]) is the family this recipe expects. A file of no
    /// known family, or of another one, is refused with a sentence for the user.
    pub fn accepts(&self, found: Option<Installer>) -> Result<(), String> {
        match found {
            Some(family) if family == self.installer => Ok(()),
            Some(family) => Err(format!(
                "The downloaded installer is of the {} kind, not the {} kind this app was reviewed with. It was not run.",
                family.label(),
                self.installer.label()
            )),
            None => Err("The downloaded installer is not an Inno Setup or NSIS setup the launcher knows. It was not run.".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOLDER: &str = r"C:\Users\Ada Lovelace\AppData\Local\ShiftAnything\apps\copyq";

    fn setup(scope: Scope, installer: Installer) -> Setup {
        Setup {
            id: "x",
            repo: "o/x",
            installer,
            scope,
            exe: "x.exe",
            uninstaller: "unins000.exe",
            zero_revision: false,
            version_from: VersionFrom::Exe,
        }
    }

    fn inno_file() -> Vec<u8> {
        [&[0x4d, 0x5a][..], &[0; 3000], b"Inno Setup Setup Data (6.4.3) (u)", &[0; 100]].concat()
    }

    fn nsis_file() -> Vec<u8> {
        [&[0x4d, 0x5a][..], &[0; 5000], b"\xef\xbe\xad\xdeNullsoftInst", &[0; 100]].concat()
    }

    #[test]
    fn silent_switches_are_the_documented_ones_and_keep_a_folder_with_spaces_whole() {
        let inno = Installer::Inno.install_args(FOLDER).unwrap();
        assert_eq!(&inno[..3], ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]);
        assert!(inno.contains(&"/CURRENTUSER".to_string()), "per user, never per machine");
        assert_eq!(inno.last().unwrap(), &format!("/DIR=\"{FOLDER}\""));
        let nsis = Installer::Nsis.install_args(FOLDER).unwrap();
        assert_eq!(nsis, ["/S".to_string(), format!("/D={FOLDER}")], "/D= is last and unquoted");
        assert_eq!(Installer::Inno.uninstall_args(FOLDER).unwrap(), ["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"]);
        assert_eq!(Installer::Nsis.uninstall_args(FOLDER).unwrap(), ["/S".to_string(), format!("_?={FOLDER}")]);
    }

    #[test]
    fn a_folder_that_could_end_the_argument_or_start_another_is_refused() {
        for bad in ["C:\\a\"b", "C:\\a\nb", "C:\\a\\", "apps\\x", "\\\\server\\share\\x", "C:\\a /S", "C:\\a|b", "C:\\a*", "C:/a"] {
            assert!(Installer::Inno.install_args(bad).is_err(), "{bad:?}");
            assert!(Installer::Nsis.uninstall_args(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn the_family_is_read_from_the_file_and_unknown_ones_are_not_run() {
        assert_eq!(Installer::sniff(inno_file().as_slice()).unwrap(), Some(Installer::Inno));
        assert_eq!(Installer::sniff(nsis_file().as_slice()).unwrap(), Some(Installer::Nsis));
        assert_eq!(Installer::sniff(&b"MZ plain executable, no installer inside"[..]).unwrap(), None);
        assert_eq!(Installer::sniff(&[][..]).unwrap(), None);
        let both = [inno_file(), nsis_file()].concat();
        assert_eq!(Installer::sniff(both.as_slice()).unwrap(), None, "a file with both marks is not guessed");
        let wrong = setup(Scope::PerUser, Installer::Inno);
        assert!(wrong.accepts(Some(Installer::Inno)).is_ok());
        assert!(wrong.accepts(Some(Installer::Nsis)).unwrap_err().contains("not the Inno Setup kind"));
        assert!(wrong.accepts(None).unwrap_err().contains("not run"));
    }

    #[test]
    fn a_mark_cut_by_the_end_of_a_block_is_still_found() {
        let mut file = vec![0u8; (1 << 20) - 10];
        file.extend_from_slice(b"Inno Setup Setup Data (5.6.1)");
        assert_eq!(Installer::sniff(file.as_slice()).unwrap(), Some(Installer::Inno));
    }

    #[test]
    fn a_setup_that_needs_administrator_rights_is_refused_and_says_so() {
        assert_eq!(setup(Scope::PerUser, Installer::Nsis).refusal("Geany"), None);
        let said = setup(Scope::Administrator, Installer::Nsis).refusal("Geany").unwrap();
        assert!(said.contains("Geany") && said.contains("administrator"), "{said}");
    }

    /// Every app of the table is per user, has a receipt for each version it lists, and no receipt is repeated.
    #[test]
    fn the_table_is_per_user_and_every_receipt_is_a_full_digest_of_a_listed_repository() {
        for setup in APPS {
            assert_eq!(setup.scope, Scope::PerUser, "{}: the table lists only what the launcher installs", setup.id);
            let app = crate::CraftApp::by_id(setup.id).unwrap_or_else(|| panic!("{}: not in the catalog", setup.id));
            assert_eq!(app.release_repository(), setup.repo, "{}: the recipe's repository is the app's release repository", setup.id);
            assert!(
                !setup.exe.is_empty()
                    && !setup.uninstaller.is_empty()
                    && !setup.exe.contains(['/', '\\'])
                    && !setup.uninstaller.contains(['/', '\\'])
            );
            assert!(RECEIPTS.iter().filter(|receipt| receipt.repo == setup.repo).count() >= 2, "{}: needs the old and the new version", setup.id);
        }
        for receipt in RECEIPTS {
            assert!(receipt.name.ends_with(".exe") && receipt.size > 0, "{}", receipt.name);
            assert!(
                receipt.sha256.len() == 64 && receipt.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
                "{}",
                receipt.name
            );
            assert!(APPS.iter().any(|setup| setup.repo == receipt.repo), "{}: a receipt without an app", receipt.name);
            assert_eq!(
                RECEIPTS.iter().filter(|other| other.repo == receipt.repo && other.tag == receipt.tag && other.name == receipt.name).count(),
                1
            );
        }
    }
}
