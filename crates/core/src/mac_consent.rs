//! macOS apps the launcher installs only after the person agrees: a package Apple has not checked,
//! or a disk image that shows a licence before it opens.
//!
//! A recipe names where the app is inside its publisher's package; it holds no version and no
//! hash. The package still has to match the SHA-256 the release publishes, and an answer is bound
//! to that app, release and hash, so a new version asks again. Apps whose bundle carries no
//! signature at all have no recipe and are never installed.

use serde::{Deserialize, Serialize};

use crate::platform::{Arch, Os, PackageKind, Platform};
use crate::release::{Asset, Release, download_prefix};

/// Where one app sits inside its publisher's macOS package. `{version}` in a name is the release
/// tag without a leading `v`.
#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    pub id: &'static str,
    pub repo: &'static str,
    /// The release file for Apple Silicon.
    pub asset: &'static str,
    pub kind: PackageKind,
    /// The disk image inside a ZIP, when the release wraps one.
    pub inner: Option<&'static str>,
    /// A bare program inside a ZIP: the launcher puts it in a bundle of its own.
    pub program: Option<&'static str>,
    /// The `.app` stem.
    pub bundle: &'static str,
    pub bundle_id: &'static str,
    /// The Developer ID team, when the publisher signs with one: then Apple's checks are required
    /// and no consent about them is asked.
    pub team: Option<&'static str>,
    pub min_macos: Option<(u16, u16)>,
    /// Tag, size and published SHA-256 of one release read on 8 Dec 2026: what the check still
    /// knows when it has only GitHub's release pages. A newer release comes with its own hash
    /// from GitHub's API.
    pub known: Option<(&'static str, u64, &'static str)>,
}

const fn dmg(id: &'static str, repo: &'static str, asset: &'static str, bundle: &'static str, bundle_id: &'static str) -> Recipe {
    Recipe { id, repo, asset, kind: PackageKind::Dmg, inner: None, program: None, bundle, bundle_id, team: None, min_macos: None, known: None }
}

pub const RECIPES: &[Recipe] = &[
    Recipe {
        known: Some(("v15.0.0", 38_997_972, "ff2f63fb630992385a8738f45fb819051dd6a30ff87909a8e98bfbf21170df3d")),
        ..dmg("flameshot", "flameshot-org/flameshot", "Flameshot-{version}-macos-arm64.dmg", "Flameshot", "org.flameshot.Flameshot")
    },
    Recipe {
        known: Some(("11.5.0", 25_047_241, "1c1bb33df03f4757bb7f15af1a3256e87183af5e141657e5b815bbf54babbc07")),
        ..dmg("peazip", "peazip/PeaZip", "peazip-{version}.DARWIN.aarch64.dmg", "peazip", "com.peazip.peazip")
    },
    Recipe {
        team: Some("8XM3GHX436"),
        known: Some(("v6.0.11", 96_667_230, "2c8516290cf0d3fcbaa3f55db9e40667811178c7f5f83c2869e6d594ceb036f0")),
        ..dmg("pdfsam-basic", "torakiki/pdfsam", "pdfsam-basic-{version}-macos-arm64.dmg", "PDFsam Basic", "org.pdfsam.basic")
    },
    Recipe {
        team: Some("V4B3JXRRQS"),
        known: Some(("5.14.1", 189_580_204, "9c0e722f2ee3d77ceca984b39f341cc62c7284ea3ffd8836776ffdd6f034f3c5")),
        ..dmg("ultimaker-cura", "Ultimaker/Cura", "UltiMaker-Cura-{version}-macos-ARM64.dmg", "UltiMaker Cura", "nl.ultimaker.cura_UltiMaker_Cura")
    },
    Recipe {
        kind: PackageKind::MacZip,
        inner: Some("RawTherapee_MacOS_26.0_Universal_{version}/RawTherapee_MacOS_26.0_Universal_{version}.dmg"),
        team: Some("5SJ86G6Q2R"),
        min_macos: Some((26, 0)),
        known: Some(("5.13", 163_367_004, "795a32a688afa5b127dfd768c25c77649859ababa206352e865f6587c66c45a7")),
        ..dmg(
            "rawtherapee",
            "RawTherapee/RawTherapee",
            "RawTherapee_MacOS_26.0_Universal_{version}.zip",
            "RawTherapee",
            "com.rawtherapee.rawtherapee5",
        )
    },
    Recipe {
        kind: PackageKind::MacZip,
        program: Some("krokiet"),
        known: Some(("12.0.2", 29_354_182, "b7514b5963b585bb6e103534ef4e2ec883b2f1a135a2c74323f413f3c7d260f5")),
        ..dmg("czkawka", "qarmin/czkawka", "mac_krokiet_all_backends_arm64.zip", "Krokiet", "com.github.qarmin.krokiet")
    },
];

/// The recipe written here, else the one the signed list gave ([`crate::standard`]).
pub fn recipe_of(id: &str, repo: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|recipe| recipe.id == id && recipe.repo == repo).or_else(|| crate::standard::consent_recipe(id, repo))
}

fn recipe_for(stems: &[&str]) -> Option<&'static Recipe> {
    RECIPES.iter().find(|recipe| stems.contains(&recipe.id))
}

/// The recipe's file of `tag`, when it is the one release the recipe knows.
pub fn known_asset(repo: &str, tag: &str) -> Option<Asset> {
    let (recipe, (_, size, sha256)) = RECIPES.iter().filter(|r| r.repo == repo).find_map(|r| r.known.filter(|k| k.0 == tag).map(|k| (r, k)))?;
    let name = expand(recipe.asset, tag);
    Some(Asset { url: format!("{}{tag}/{name}", download_prefix(repo)), name, size, sha256: Some(sha256.into()) })
}

/// The ids with a recipe on `platform`: these are offered «Installa» there.
pub fn offered(platform: Platform) -> impl Iterator<Item = &'static str> {
    RECIPES.iter().filter(move |_| platform == apple_silicon()).map(|recipe| recipe.id)
}

const fn apple_silicon() -> Platform {
    Platform { os: Os::MacOs, arch: Arch::Arm64 }
}

pub fn expand(template: &str, tag: &str) -> String {
    template.replace("{version}", tag.strip_prefix('v').unwrap_or(tag))
}

/// `Some` when `stems` has a recipe on Apple Silicon: the release's package for it, or `None`
/// inside when this release does not carry that exact file from the publisher's own repository.
pub fn pick<'a>(release: &'a Release, stems: &[&str], platform: Platform, kinds: &[PackageKind]) -> Option<Option<(&'a Asset, PackageKind)>> {
    let recipe = recipe_for(stems).filter(|_| platform == apple_silicon())?;
    Some(
        release
            .assets
            .iter()
            .find(|asset| !release.prerelease && kinds.contains(&recipe.kind) && admits(recipe, release, asset))
            .map(|asset| (asset, recipe.kind)),
    )
}

/// Whether `asset` is this recipe's file, from the app's own release of this tag.
pub fn admits(recipe: &Recipe, release: &Release, asset: &Asset) -> bool {
    asset.name == expand(recipe.asset, &release.tag)
        && asset.url == format!("{}{}/{}", download_prefix(recipe.repo), release.tag, asset.name)
        && asset.size > 0
        && asset.sha256.as_ref().is_none_or(|sha| sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// What the person is asked before anything is placed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub app: String,
    pub name: String,
    pub publisher: String,
    pub repo: String,
    pub version: String,
    pub sha256: String,
    /// The disk image's licence, to accept before it is opened.
    pub license: Option<String>,
    /// Apple has not checked this app.
    pub apple_unchecked: bool,
}

/// One yes, for one app, version and package.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grant {
    pub app: String,
    pub version: String,
    pub sha256: String,
    #[serde(default)]
    pub license: bool,
    #[serde(default)]
    pub apple_unchecked: bool,
}

/// The answers given and the questions waiting for one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ledger {
    pub granted: Vec<Grant>,
    pub pending: Vec<Question>,
}

impl Ledger {
    fn grant(&self, app: &str, version: &str, sha256: &str) -> Option<&Grant> {
        self.granted.iter().find(|g| g.app == app && g.version == version && g.sha256.eq_ignore_ascii_case(sha256))
    }

    pub fn license_accepted(&self, app: &str, version: &str, sha256: &str) -> bool {
        self.grant(app, version, sha256).is_some_and(|g| g.license)
    }

    pub fn unchecked_accepted(&self, app: &str, version: &str, sha256: &str) -> bool {
        self.grant(app, version, sha256).is_some_and(|g| g.apple_unchecked)
    }

    /// Keeps one waiting question per app: the newest replaces the one before it.
    pub fn ask(&mut self, question: Question) {
        self.pending.retain(|q| q.app != question.app);
        self.pending.push(question);
    }

    /// Answers the waiting question for exactly this package. `false` when there is none, so an
    /// answer can never be recorded for something the person was not shown.
    pub fn answer(&mut self, app: &str, sha256: &str, yes: bool) -> bool {
        let Some(at) = self.pending.iter().position(|q| q.app == app && q.sha256 == sha256) else { return false };
        let question = self.pending.remove(at);
        if yes {
            let mut grant = self.grant(app, &question.version, sha256).cloned().unwrap_or(Grant {
                app: question.app.clone(),
                version: question.version.clone(),
                sha256: question.sha256.clone(),
                license: false,
                apple_unchecked: false,
            });
            grant.license |= question.license.is_some();
            grant.apple_unchecked |= question.apple_unchecked;
            // An older version's yes is of no further use.
            self.granted.retain(|g| g.app != app);
            self.granted.push(grant);
        }
        true
    }
}

/// What a Mach-O file's header says about running it here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MachO {
    pub arm64: bool,
    /// A program (`MH_EXECUTE`), not a library.
    pub executable: bool,
}

const CPU_ARM64: u32 = 0x0100_000c;
const MH_EXECUTE: u32 = 2;
/// A universal binary holds a handful of slices. A Java class file starts with the same bytes and
/// has a version number (45 and up) where the count would be.
const MAX_SLICES: u32 = 32;

/// Reads a thin or universal Mach-O header through `read(offset, buffer)`; `None` for anything
/// else (a script, a resource, a truncated file).
pub fn mach_o(mut read: impl FnMut(u64, &mut [u8]) -> bool) -> Option<MachO> {
    let mut word = |offset: u64| {
        let mut bytes = [0; 4];
        read(offset, &mut bytes).then_some(bytes)
    };
    let magic = u32::from_be_bytes(word(0)?);
    // Offsets of the thin headers to look at.
    let mut slices = Vec::new();
    match magic {
        0xcafe_babe | 0xcafe_babf => {
            let count = u32::from_be_bytes(word(4)?);
            if count == 0 || count > MAX_SLICES {
                return None;
            }
            let wide = magic == 0xcafe_babf;
            let entry: u64 = if wide { 32 } else { 20 };
            for index in 0..u64::from(count) {
                let at = 8 + index * entry + 8;
                let offset = if wide {
                    (u64::from(u32::from_be_bytes(word(at)?)) << 32) | u64::from(u32::from_be_bytes(word(at + 4)?))
                } else {
                    u64::from(u32::from_be_bytes(word(at)?))
                };
                slices.push(offset);
            }
        }
        _ => slices.push(0),
    }
    let mut found: Option<MachO> = None;
    for start in slices {
        // Little-endian 64-bit and 32-bit headers; anything else is not a binary a Mac runs.
        if !matches!(u32::from_le_bytes(word(start)?), 0xfeed_facf | 0xfeed_face) {
            return None;
        }
        let arm64 = u32::from_le_bytes(word(start.checked_add(4)?)?) == CPU_ARM64;
        let executable = u32::from_le_bytes(word(start.checked_add(12)?)?) == MH_EXECUTE;
        let seen = found.get_or_insert(MachO { arm64: false, executable });
        seen.arm64 |= arm64;
    }
    found
}

/// Whether an app runs on Apple Silicon, judged on its real binaries: the main executable when it
/// is one, else (a script that starts it) the programs the bundle carries.
pub fn runs_on_apple_silicon(main: Option<MachO>, bundled: impl IntoIterator<Item = MachO>) -> Result<(), &'static str> {
    let arm64 = match main {
        Some(main) => main.arm64,
        None => {
            let mut programs = bundled.into_iter().filter(|binary| binary.executable).peekable();
            if programs.peek().is_none() {
                return Err("the app carries no program this launcher can check");
            }
            programs.any(|binary| binary.arm64)
        }
    };
    if arm64 { Ok(()) } else { Err("the app's programs are not built for Apple Silicon") }
}

/// A licence as plain text for the screen: no control characters, no endless file.
pub fn readable_license(text: &str) -> Option<String> {
    const MAX_CHARS: usize = 200_000;
    let clean: String =
        text.replace("\r\n", "\n").replace('\r', "\n").chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).take(MAX_CHARS + 1).collect();
    // A licence too long to show whole must not be accepted on a part of it.
    (!clean.trim().is_empty() && clean.chars().count() <= MAX_CHARS).then_some(clean)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::release::release_from_sums;

    fn release(recipe: &Recipe, tag: &str) -> Release {
        let mut release = release_from_sums(recipe.repo, tag, &[]);
        let name = expand(recipe.asset, tag);
        release.assets = vec![Asset { url: format!("{}{tag}/{name}", download_prefix(recipe.repo)), name, size: 10, sha256: Some("a".repeat(64)) }];
        release
    }

    #[test]
    fn only_the_publishers_own_file_is_picked() {
        let recipe = recipe_of("flameshot", "flameshot-org/flameshot").unwrap();
        let good = release(recipe, "v15.0.0");
        let kinds = [PackageKind::Dmg];
        assert!(pick(&good, &["flameshot"], apple_silicon(), &kinds).flatten().is_some());
        for change in [
            (|a: &mut Asset| a.url = a.url.replace("flameshot-org", "someone-else")) as fn(&mut Asset),
            |a| a.name = a.name.replace("arm64", "x86_64"),
            |a| a.sha256 = Some("not a hash".into()),
            |a| a.size = 0,
        ] {
            let mut bad = good.clone();
            change(&mut bad.assets[0]);
            assert_eq!(pick(&bad, &["flameshot"], apple_silicon(), &kinds), Some(None));
        }
        let intel = Platform { os: Os::MacOs, arch: Arch::X64 };
        assert_eq!(pick(&good, &["flameshot"], intel, &kinds), None);
    }

    #[test]
    fn a_release_read_from_pages_still_carries_the_known_file() {
        for recipe in RECIPES {
            let (tag, ..) = recipe.known.expect("every recipe knows one release");
            let release = release_from_sums(recipe.repo, tag, &[]);
            assert!(pick(&release, &[recipe.id], apple_silicon(), &[recipe.kind]).flatten().is_some(), "{}", recipe.id);
        }
    }

    #[test]
    fn a_yes_covers_one_package_and_is_asked_again_for_a_new_one() {
        let question = Question {
            app: "peazip".into(),
            name: "PeaZip".into(),
            publisher: "p".into(),
            repo: "peazip/PeaZip".into(),
            version: "11.5.0".into(),
            sha256: "aa".into(),
            license: None,
            apple_unchecked: true,
        };
        let mut ledger = Ledger::default();
        assert!(!ledger.answer("peazip", "aa", true), "nothing was asked yet");
        ledger.ask(question.clone());
        assert!(!ledger.answer("peazip", "bb", true), "another file");
        assert!(ledger.answer("peazip", "aa", true));
        assert!(ledger.unchecked_accepted("peazip", "11.5.0", "aa"));
        assert!(!ledger.license_accepted("peazip", "11.5.0", "aa"));
        assert!(!ledger.unchecked_accepted("peazip", "11.6.0", "aa"));
        assert!(!ledger.unchecked_accepted("peazip", "11.5.0", "bb"));
        let mut no = Ledger::default();
        no.ask(question);
        assert!(no.answer("peazip", "aa", false));
        assert!(!no.unchecked_accepted("peazip", "11.5.0", "aa") && no.pending.is_empty());
    }

    fn header(bytes: &[u8]) -> Option<MachO> {
        mach_o(|offset, out| {
            let Some(from) = usize::try_from(offset).ok() else { return false };
            let Some(slice) = from.checked_add(out.len()).and_then(|to| bytes.get(from..to)) else { return false };
            out.copy_from_slice(slice);
            true
        })
    }

    fn thin(cpu: u32, filetype: u32) -> Vec<u8> {
        [0xfeed_facf_u32, cpu, 0, filetype].iter().flat_map(|word| word.to_le_bytes()).collect()
    }

    #[test]
    fn architecture_comes_from_real_binaries_not_from_a_script() {
        let arm = header(&thin(CPU_ARM64, MH_EXECUTE));
        let intel = header(&thin(0x0100_0007, MH_EXECUTE));
        assert_eq!(header(b"#!/bin/sh\nexec java\n"), None);
        assert!(runs_on_apple_silicon(None, [intel.unwrap(), arm.unwrap()]).is_ok());
        assert!(runs_on_apple_silicon(None, [intel.unwrap()]).is_err());
        assert!(runs_on_apple_silicon(None, []).is_err());
        assert!(runs_on_apple_silicon(intel, [arm.unwrap()]).is_err(), "an Intel main program stays Intel");
        let mut universal: Vec<u8> = [0xcafe_babe_u32, 1, CPU_ARM64, 0, 28, 16, 0].iter().flat_map(|word| word.to_be_bytes()).collect();
        universal.extend(thin(CPU_ARM64, MH_EXECUTE));
        assert_eq!(header(&universal), arm);
    }

    #[test]
    fn hostile_headers_are_refused_without_panicking() {
        let class_file = [0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52, 0, 0];
        assert_eq!(header(&class_file), None);
        let mut universal: Vec<u8> = [0xcafe_babf_u32, 1, CPU_ARM64, 0].iter().flat_map(|word| word.to_be_bytes()).collect();
        universal.extend([0xff; 24]);
        for bytes in [universal, thin(CPU_ARM64, MH_EXECUTE), class_file.to_vec(), vec![0xca, 0xfe, 0xba, 0xbe, 0xff, 0xff, 0xff, 0xff]] {
            for end in 0..=bytes.len() {
                let _ = header(&bytes[..end]);
            }
        }
        assert_eq!(readable_license("\u{0}\u{1b}\r\n"), None);
        assert_eq!(readable_license("a\u{1b}b\rc").as_deref(), Some("ab\nc"));
        assert_eq!(readable_license(&"x".repeat(200_001)), None);
    }
}
