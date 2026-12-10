//! Reading system package lists (dpkg, rpm, pacman, Flatpak) and matching them to Craft Apps.
//!
//! Pure functions over the tools' text output, so they're tested on every platform; only Linux
//! runs the tools (`detect::linux`).

use artcraft_launcher_core::{CraftApp, InstallSource, curated, version};

/// One installed package that belongs to a Craft App.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub manager: InstallSource,
    /// The package's name (`photocraft-bin`) or Flatpak app id.
    pub name: String,
    /// As the package manager reports it (`0.5.0-1`); empty when it doesn't say.
    pub version: String,
    /// A per-user Flatpak install (`flatpak --user`), which the launcher installs and updates.
    pub user: bool,
    /// The origin remote (`flatpark`, `<app>-origin`, `flathub`), when known.
    pub origin: Option<String>,
    /// The installation scope or name (`user`, `system`, or a named installation), for Flatpak installs.
    pub installation: Option<String>,
}

/// `dpkg-query -W -f '${Package}|${db:Status-Status}|${Version}\n'`: installed packages only.
pub fn parse_dpkg(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let mut f = line.split('|');
            match (f.next(), f.next(), f.next()) {
                (Some(name), Some("installed"), Some(ver)) => {
                    let name = name.split_once(':').map(|(n, _)| n).unwrap_or(name);
                    Some((name.to_string(), ver.to_string()))
                }
                _ => None,
            }
        })
        .collect()
}

/// `rpm -qa --qf '%{NAME}|%{VERSION}\n'`.
pub fn parse_rpm(text: &str) -> Vec<(String, String)> {
    text.lines().filter_map(|line| line.split_once('|').map(|(n, v)| (n.to_string(), v.to_string()))).collect()
}

/// `dpkg-query -S <path>`: the package that owns `path`, from the line that names `path` itself.
/// An owning line starts with the package (a multiarch arch qualifier like `art-craft:amd64`
/// included, stripped here), while `diversion by … from:`/`to:` lines name the path without owning
/// it — and a package name never contains a space or a colon beyond that qualifier.
pub fn parse_dpkg_search(text: &str, path: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (package, file) = line.split_once(": ")?;
        let package = package.split(':').next().filter(|p| !p.is_empty() && !p.contains(char::is_whitespace))?;
        (file == path).then(|| package.to_string())
    })
}

/// `rpm -qf <path> --qf '%{NAME}|%{VERSION}\n'`: the package that owns the path, with its
/// version. A path no package owns makes `rpm` exit with an error, so no line ever arrives.
pub fn parse_rpm_owner(text: &str) -> Option<(String, String)> {
    let (name, version) = text.lines().next()?.split_once('|')?;
    (!name.is_empty() && !version.is_empty()).then(|| (name.to_string(), version.to_string()))
}

/// `pacman -Qo <path>`: `<path> is owned by <package> <version>`. A path no package owns makes
/// `pacman` exit with an error, so no line ever arrives.
pub fn parse_pacman_owner(text: &str) -> Option<(String, String)> {
    let (name, version) = text.lines().next()?.split_once(" is owned by ")?.1.split_once(' ')?;
    (!name.is_empty() && !version.is_empty()).then(|| (name.to_string(), version.to_string()))
}

/// `pacman -Q`: `name version` per line.
pub fn parse_pacman(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let mut f = line.split_whitespace();
            Some((f.next()?.to_string(), f.next()?.to_string()))
        })
        .collect()
}

/// `flatpak list --app --columns=application,version,origin,installation`: parses id, version, origin, and installation.
pub fn parse_flatpak_list_with_origin(text: &str) -> Vec<(String, String, Option<String>, Option<String>)> {
    text.lines()
        .filter_map(|line| {
            let mut f = line.split('\t');
            let id = f.next()?.trim();
            if id.is_empty() {
                return None;
            }
            let version = f.next().unwrap_or("").trim().to_string();
            let origin = f.next().map(str::trim).filter(|o| !o.is_empty()).map(ToString::to_string);
            // A named installation lists as `system (<name>)`, but `--installation=` takes the bare name.
            let installation = f
                .next()
                .map(str::trim)
                .filter(|i| !i.is_empty())
                .map(|i| i.strip_prefix("system (").and_then(|n| n.strip_suffix(')')).unwrap_or(i).to_string());
            Some((id.to_string(), version, origin, installation))
        })
        .collect()
}

/// `flatpak list --app --columns=application,version`: the version column is often empty for
/// bundles built from a release tarball.
pub fn parse_flatpak_list(text: &str) -> Vec<(String, String)> {
    parse_flatpak_list_with_origin(text).into_iter().map(|(id, v, _, _)| (id, v)).collect()
}

/// Whether an origin string indicates an install from FlatPark.
pub fn is_flatpark_origin(origin: &str) -> bool {
    origin.trim().eq_ignore_ascii_case("flatpark")
}

/// The `flatpak` argument that selects an installation (`user`, `system`, or a named one).
pub fn flatpak_scope(installation: Option<&str>) -> String {
    match installation {
        Some("user") => "--user".into(),
        Some("system") | None => "--system".into(),
        Some(name) => format!("--installation={name}"),
    }
}

/// The scope a pre-existing Flatpak *bundle file* installs under: bundles keep the
/// scope they recorded (`installation`), defaulting to per-user. Only the Flathub
/// remote itself is always `--user` (see `UserFlatpak`): a bundle on disk is not
/// the remote.
pub fn flatpak_bundle_scope(installation: Option<&str>) -> String {
    installation.map_or_else(|| "--user".to_string(), |name| flatpak_scope(Some(name)))
}

/// The `Version:` line of `flatpak info <id>`.
pub fn parse_flatpak_info(text: &str) -> Option<String> {
    text.lines().find_map(|l| l.trim().strip_prefix("Version:").map(|v| v.trim().to_string())).filter(|v| !v.is_empty())
}

/// One line of `apt-cache madison`: a version of a package that a configured apt source offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub name: String,
    pub version: String,
    /// The source as apt prints it: `http://archive.ubuntu.com/ubuntu noble/universe amd64 Packages`.
    pub source: String,
}

/// `apt-cache madison <package>...`: `name | version | source` per offered version, padded with spaces
/// (apt-cache(8): "displays available versions of a package in a tabular format"). The version carries
/// its epoch exactly as `dpkg-query` prints it. A name no source offers has no line, and apt-cache still exits 0.
pub fn parse_madison(text: &str) -> Vec<Offer> {
    text.lines()
        .filter_map(|line| {
            let mut fields = line.splitn(3, '|').map(str::trim);
            let (name, version, source) = (fields.next()?, fields.next()?, fields.next()?);
            (!name.is_empty() && !version.is_empty() && !source.is_empty()).then(|| Offer {
                name: name.into(),
                version: version.into(),
                source: source.into(),
            })
        })
        .collect()
}

/// What apt says about the packages the launcher asked it about, from one `apt-cache madison` call
/// that also names [`APT_CANARY`].
#[derive(Clone, Debug, Default)]
pub struct AptView {
    /// Whether `apt-cache` answered at all (it is missing, locked or timed out otherwise).
    pub answered: bool,
    /// The names asked about, so a caller can tell "nothing offered" from "never asked".
    pub asked: Vec<String>,
    pub offers: Vec<Offer>,
}

/// A package every dpkg system has installed and every distribution archive offers. If apt lists no
/// version of it, the lists are missing or hold only a third party's packages, and "no source offers
/// this package" says nothing about where a package came from.
pub const APT_CANARY: &str = "dpkg";

impl AptView {
    pub fn from_output(asked: &[String], output: Option<&str>) -> Self {
        Self { answered: output.is_some(), asked: asked.to_vec(), offers: output.map(parse_madison).unwrap_or_default() }
    }

    pub fn has_asked(&self, name: &str) -> bool {
        self.asked.iter().any(|asked| asked == name)
    }

    fn offered(&self, name: &str) -> impl Iterator<Item = &Offer> + '_ {
        let name = name.to_string();
        self.offers.iter().filter(move |offer| offer.name == name)
    }
}

/// What the launcher has recorded of the system package it installed itself.
pub struct OwnedCopy<'a> {
    pub package: &'a str,
    /// The version exactly as dpkg reported it after the install (epoch and revision included).
    pub version: &'a str,
}

/// Whether the launcher takes charge of an installed Debian package: `None` when it does, else why not.
///
/// In this order: (1) its own record of the install wins, even if an archive offers the same version;
/// (2) an archive offers the installed version: it is a source's package; (3) apt can't be trusted to
/// say "no source has this" (no answer, or the canary package isn't listed): origin unknown; (4) apt's lists
/// are good and no source has any version of the name: not from a source, taken as before; (5) the sources
/// list other versions but not the installed one: unknown (an older system package, a repository that lists
/// only its latest, a file put in by hand).
pub fn decide_origin(name: &str, version: &str, apt: &AptView, owned: Option<OwnedCopy<'_>>) -> Option<artcraft_launcher_core::LeftAlone> {
    use artcraft_launcher_core::{LeftAlone, UnknownOrigin};
    if owned.is_some_and(|copy| copy.package == name && copy.version == version) {
        return None;
    }
    if let Some(offer) = apt.offered(name).find(|offer| offer.version == version) {
        return Some(LeftAlone::FromSources { origin: describe_source(&offer.source) });
    }
    if !apt.answered {
        return Some(LeftAlone::UnknownOrigin(UnknownOrigin::NoAnswer));
    }
    if apt.offered(APT_CANARY).next().is_none() {
        return Some(LeftAlone::UnknownOrigin(UnknownOrigin::NoIndex));
    }
    let installed_number = artcraft_launcher_core::version::parse_package(version);
    let mut offers = apt.offered(name).peekable();
    offers.peek()?;
    // A source that lists the same version number with another revision makes it the system's own package, superseded.
    let same_number =
        installed_number.is_some() && offers.any(|offer| artcraft_launcher_core::version::parse_package(&offer.version) == installed_number);
    Some(LeftAlone::UnknownOrigin(if same_number { UnknownOrigin::SameNumber } else { UnknownOrigin::OtherVersion }))
}

/// The first non-empty line of `dpkg-query -W -f '${Version}\n'`, without its line end: the version
/// exactly as dpkg prints it, which is what the launcher's record and apt's lists are compared with.
pub fn first_version(text: &str) -> Option<String> {
    text.lines().map(str::trim).find(|line| !line.is_empty()).map(str::to_string)
}

/// `http://archive.ubuntu.com/ubuntu noble/universe amd64 Packages` → `noble/universe · archive.ubuntu.com`; a local or
/// CD source (`file:/srv/repo ./ Packages`, no suite) is just where it is.
fn describe_source(source: &str) -> String {
    // A CD's label has spaces: `cdrom:[Ubuntu 24.04 LTS]/ noble/main amd64 Packages`.
    let (url, rest) = match source.strip_prefix("cdrom:[").and_then(|rest| rest.split_once("]/")) {
        Some((_label, rest)) => ("cdrom", rest),
        None => source.split_once(char::is_whitespace).map_or((source, ""), |(url, rest)| (url, rest)),
    };
    let suite = rest.split_whitespace().next();
    let place = url.split_once("://").map_or(url, |(_, rest)| rest.split('/').next().unwrap_or_default());
    match suite.filter(|suite| !suite.starts_with('.') && *suite != "/") {
        Some(suite) => format!("{suite} · {place}"),
        None => place.to_string(),
    }
}

/// The package names a Craft App may be installed under with `manager`. On Arch the AUR carries
/// each app three ways: built from source (`photocraft`), the release binary (`photocraft-bin`)
/// and the latest commit (`photocraft-git`). Debian and RPM packages may use either the short stem
/// (`photocraft`) or the reverse-DNS bundle id (`ai.storyteller.photocraft`).
pub fn candidate_names(app: &CraftApp, manager: InstallSource) -> Vec<String> {
    match manager {
        InstallSource::Flatpak if (app.id, app.repo) == (curated::NAPS2.id, curated::NAPS2.repo) => {
            vec![curated::NAPS2_LINUX_FLATPAK_ID.into()]
        }
        InstallSource::Flatpak => app.bundle_ids().collect(),
        InstallSource::Pacman => {
            app.stems().flat_map(|s| [s.to_string(), format!("{s}-bin"), format!("{s}-git")]).chain(std::iter::once(app.bundle_id())).collect()
        }
        // A third-party package keeps the name its publisher gave it (`clash-verge` for `clash-verge-rev`).
        InstallSource::Deb => app
            .stems()
            .map(str::to_string)
            .chain(std::iter::once(app.bundle_id()))
            .chain(
                artcraft_launcher_core::linux_lot::recipe_of(app.id, app.repo)
                    .filter(|recipe| !recipe.package.is_empty())
                    .map(|recipe| recipe.package.to_string()),
            )
            .collect(),
        InstallSource::Rpm => app.stems().map(str::to_string).chain(std::iter::once(app.bundle_id())).collect(),
        _ => app.stems().map(str::to_string).collect(),
    }
}

/// The package of `app` among `installed`, preferring the manager listed first in `order`. A user
/// install beats a system one under any of the app's ids (#881); within a scope the current id wins.
pub fn find<'a>(app: &CraftApp, installed: &'a [Package], order: &[InstallSource]) -> Option<&'a Package> {
    order.iter().find_map(|manager| {
        let names = candidate_names(app, *manager);
        [true, false]
            .into_iter()
            .find_map(|user| names.iter().find_map(|n| installed.iter().find(|p| p.manager == *manager && p.user == user && p.name == *n)))
    })
}

/// A package's version, read the package-manager way (`0.5.0-1` is 0.5.0).
pub fn version_of(p: &Package) -> Option<version::Version> {
    version::parse_package(&p.version)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pkgs(manager: InstallSource, list: Vec<(String, String)>) -> Vec<Package> {
        list.into_iter().map(|(name, version)| Package { manager, name, version, user: false, origin: None, installation: None }).collect()
    }

    #[test]
    fn reads_each_package_managers_listing() {
        assert_eq!(
            parse_dpkg("photocraft|installed|0.5.0-1\nphotocraft:amd64|installed|0.6.0-1\nwordcraft|config-files|0.3.0-1\n"),
            [("photocraft".into(), "0.5.0-1".into()), ("photocraft".into(), "0.6.0-1".into())]
        );
        assert_eq!(parse_rpm("gridcraft|0.3.0\n"), [("gridcraft".into(), "0.3.0".into())]);
        assert_eq!(parse_pacman("photocraft-bin 0.5.0-1\nlinux 6.11.1.arch1-1\n").len(), 2);
        assert_eq!(
            parse_flatpak_list("ai.storyteller.wordcraft\t\nai.storyteller.cadcraft\t0.3.0\n"),
            [("ai.storyteller.wordcraft".into(), String::new()), ("ai.storyteller.cadcraft".into(), "0.3.0".into())]
        );
        let info = "\nWordCraft - Word processor\n\n          ID: ai.storyteller.wordcraft\n     Version: 0.3.0\n      Branch: master\n";
        assert_eq!(parse_flatpak_info(info).as_deref(), Some("0.3.0"));
        assert_eq!(parse_flatpak_info("Version: \n"), None);
    }

    #[test]
    fn an_ownership_search_names_only_a_line_that_owns_the_path() {
        assert_eq!(parse_dpkg_search("art-craft: /usr/bin/artcraft\n", "/usr/bin/artcraft").as_deref(), Some("art-craft"));
        assert_eq!(parse_dpkg_search("art-craft:amd64: /usr/bin/artcraft\n", "/usr/bin/artcraft").as_deref(), Some("art-craft"));
        // A diversion names the path without owning it — a package diversion says who, a local
        // one doesn't (dpkg 1.22.6 wording, as observed on Ubuntu 24.04).
        assert_eq!(parse_dpkg_search("diversion by art-craft from: /usr/bin/artcraft\n", "/usr/bin/artcraft"), None);
        assert_eq!(
            parse_dpkg_search("local diversion from: /usr/bin/artcraft\nlocal diversion to: /usr/bin/artcraft.real\n", "/usr/bin/artcraft.real"),
            None
        );
        assert_eq!(parse_dpkg_search("other: /usr/bin/other\n", "/usr/bin/artcraft"), None);
        assert_eq!(parse_dpkg_search("", "/usr/bin/artcraft"), None);
        assert_eq!(parse_rpm_owner("art-craft|0.41.1-1.fc44\n"), Some(("art-craft".into(), "0.41.1-1.fc44".into())));
        assert_eq!(parse_rpm_owner("art-craft|\n"), None);
        assert_eq!(parse_rpm_owner(""), None);
        assert_eq!(parse_pacman_owner("/usr/bin/artcraft is owned by art-craft 0.41.1-1\n"), Some(("art-craft".into(), "0.41.1-1".into())));
        assert_eq!(parse_pacman_owner("error: No package owns /usr/bin/artcraft\n"), None);
    }

    #[test]
    fn solidcraft_flatpak_is_found_under_its_older_ids_current_first() {
        let sc = CraftApp::by_id("solidcraft").unwrap();
        let old = pkgs(InstallSource::Flatpak, parse_flatpak_list("ai.storyteller.solvecraft\t0.7.0\n"));
        assert_eq!(find(sc, &old, &[InstallSource::Flatpak]).map(|p| p.name.as_str()), Some("ai.storyteller.solvecraft"));
        let both = pkgs(InstallSource::Flatpak, parse_flatpak_list("ai.storyteller.solidcraft\t0.8.0\nio.tangencylabs.solidcraft\t0.25.1\n"));
        assert_eq!(find(sc, &both, &[InstallSource::Flatpak]).map(|p| p.name.as_str()), Some("io.tangencylabs.solidcraft"));
        // Another app's old id never matches SolidCraft.
        let other = pkgs(InstallSource::Flatpak, parse_flatpak_list("ai.storyteller.cadcraft\t0.3.0\n"));
        assert!(find(sc, &other, &[InstallSource::Flatpak]).is_none());
    }

    #[test]
    fn a_user_flatpak_beats_a_system_one_under_any_id() {
        let sc = CraftApp::by_id("solidcraft").unwrap();
        let mut installed = pkgs(InstallSource::Flatpak, parse_flatpak_list("io.tangencylabs.solidcraft\t0.25.1\n"));
        installed.push(Package {
            manager: InstallSource::Flatpak,
            name: "ai.storyteller.solidcraft".into(),
            version: "0.26.0".into(),
            user: true,
            origin: None,
            installation: None,
        });
        assert_eq!(find(sc, &installed, &[InstallSource::Flatpak]).map(|p| p.name.as_str()), Some("ai.storyteller.solidcraft"));
        // Within the user scope the current id still wins.
        installed.push(Package {
            manager: InstallSource::Flatpak,
            name: "io.tangencylabs.solidcraft".into(),
            version: "0.26.1".into(),
            user: true,
            origin: None,
            installation: None,
        });
        assert_eq!(find(sc, &installed, &[InstallSource::Flatpak]).map(|p| (p.name.as_str(), p.user)), Some(("io.tangencylabs.solidcraft", true)));
    }

    /// A third-party Debian package keeps its own name, which detection must look for, and only for the
    /// reviewed repository: an app with the same id from elsewhere does not claim the package.
    #[test]
    fn a_reviewed_debian_package_is_found_under_its_own_name() {
        use artcraft_launcher_core::PackageKind;
        use artcraft_launcher_core::linux_lot::RECIPES;

        for recipe in RECIPES.iter().filter(|recipe| recipe.kind == PackageKind::Deb) {
            let app = CraftApp::by_id(recipe.id).unwrap();
            assert!(candidate_names(app, InstallSource::Deb).contains(&recipe.package.to_string()), "{}", recipe.id);
            assert_eq!(candidate_names(app, InstallSource::Rpm).contains(&recipe.package.to_string()), recipe.package == recipe.id, "{}", recipe.id);
            let installed = vec![Package {
                manager: InstallSource::Deb,
                name: recipe.package.into(),
                version: "1.2.3-1".into(),
                user: false,
                origin: None,
                installation: None,
            }];
            let found = find(app, &installed, &[InstallSource::Deb]).unwrap();
            assert_eq!(version_of(found).unwrap().to_string(), "1.2.3");
            // A package named like the app's id (`rescuezilla`) is a candidate for any app of that id; one with its own name
            // (`clash-verge`) only for the reviewed repository.
            let impostor = CraftApp { repo: "elsewhere/repository", ..*app };
            assert_eq!(
                candidate_names(&impostor, InstallSource::Deb).contains(&recipe.package.to_string()),
                recipe.package == recipe.id,
                "{}",
                recipe.id
            );
        }
    }

    /// `apt-cache madison dpkg input-remapper bash` on Ubuntu 24.04 (the padding is apt's).
    const MADISON: &str = "      dpkg | 1.22.6ubuntu6.5 | http://archive.ubuntu.com/ubuntu noble-updates/main amd64 Packages\n\
        dpkg | 1.22.6ubuntu6 | http://archive.ubuntu.com/ubuntu noble/main amd64 Packages\n\
        input-remapper |    2.0.1-1 | http://mirror.hetzner.com/ubuntu/packages noble/universe amd64 Packages\n\
        input-remapper |    2.0.1-1 | http://archive.ubuntu.com/ubuntu noble/universe amd64 Packages\n\
        bash | 5.2.21-2ubuntu4 | http://archive.ubuntu.com/ubuntu noble/main amd64 Packages\n";

    fn apt(asked: &[&str], output: Option<&str>) -> AptView {
        AptView::from_output(&asked.iter().map(ToString::to_string).collect::<Vec<_>>(), output)
    }

    #[test]
    fn madison_lines_are_read_with_their_epoch_and_without_apts_padding() {
        let offers =
            parse_madison("  tool | 1:2.0.34-1ubuntu2 | http://archive.ubuntu.com/ubuntu noble/main amd64 Packages\nnot a table line\n a | | x\n");
        assert_eq!(offers.len(), 1);
        assert_eq!((offers[0].name.as_str(), offers[0].version.as_str()), ("tool", "1:2.0.34-1ubuntu2"));
        assert_eq!(parse_madison(MADISON).iter().filter(|offer| offer.name == "input-remapper").count(), 2);
        assert!(parse_madison("").is_empty(), "a name no source offers prints nothing");
    }

    /// #161: Ubuntu 24.04's own `input-remapper` 2.0.1-1 is a source's package, whatever the launcher's release is.
    #[test]
    fn a_version_a_source_offers_is_the_systems_and_is_left_alone() {
        use artcraft_launcher_core::LeftAlone;
        let view = apt(&["input-remapper"], Some(MADISON));
        let why = decide_origin("input-remapper", "2.0.1-1", &view, None).expect("left alone");
        assert_eq!(why, LeftAlone::FromSources { origin: "noble/universe · mirror.hetzner.com".into() });
        assert_eq!(why.code(), "system_sources");
    }

    /// The launcher's own record is read before apt: a copy it installed stays its own even when an archive offers
    /// that very version, and a record of another version or package says nothing.
    #[test]
    fn the_launchers_record_comes_before_what_apt_offers() {
        let view = apt(&["input-remapper"], Some(MADISON));
        let record = |package, version| Some(OwnedCopy { package, version });
        assert_eq!(decide_origin("input-remapper", "2.0.1-1", &view, record("input-remapper", "2.0.1-1")), None);
        assert!(decide_origin("input-remapper", "2.0.1-1", &view, record("input-remapper", "2.2.1")).is_some(), "another version");
        assert!(decide_origin("input-remapper", "2.0.1-1", &view, record("other-package", "2.0.1-1")).is_some(), "another package");
    }

    /// An apt without lists can't say "no source has this": every answer but "not ours" must stay unknown.
    #[test]
    fn without_apt_lists_the_origin_is_unknown_and_never_the_systems() {
        use artcraft_launcher_core::{LeftAlone, UnknownOrigin};
        let unknown = |why| Some(LeftAlone::UnknownOrigin(why));
        // `apt update` never ran: madison prints nothing, and exits 0.
        assert_eq!(decide_origin("input-remapper", "2.0.1-1", &apt(&["input-remapper"], Some("")), None), unknown(UnknownOrigin::NoIndex));
        // Only a third party's list is left: it doesn't have `dpkg`, so the sources' silence about the name proves nothing.
        let third_party = "  vendor-tool | 1.0 | https://repo.example.com/apt stable/main amd64 Packages\n";
        assert_eq!(decide_origin("input-remapper", "2.0.1-1", &apt(&["input-remapper"], Some(third_party)), None), unknown(UnknownOrigin::NoIndex));
        // apt-cache missing, locked or timed out.
        assert_eq!(decide_origin("input-remapper", "2.0.1-1", &apt(&["input-remapper"], None), None), unknown(UnknownOrigin::NoAnswer));
        // The launcher's own record still decides without any answer from apt.
        let record = Some(OwnedCopy { package: "input-remapper", version: "2.2.1" });
        assert_eq!(decide_origin("input-remapper", "2.2.1", &apt(&["input-remapper"], None), record), None);
    }

    #[test]
    fn with_good_lists_a_package_no_source_knows_is_taken_and_one_with_other_versions_is_not() {
        use artcraft_launcher_core::{LeftAlone, UnknownOrigin};
        let view = apt(&["clash-verge", "input-remapper"], Some(MADISON));
        // `clash-verge` is in no archive (a third party's own name): taken, as before.
        assert_eq!(decide_origin("clash-verge", "2.0.3", &view, None), None);
        // 2.2.1 isn't offered, the sources list 2.0.1-1: an older package, a repository's latest only, or a file by hand.
        assert_eq!(decide_origin("input-remapper", "2.2.1", &view, None), Some(LeftAlone::UnknownOrigin(UnknownOrigin::OtherVersion)));
    }

    /// The system's own package, superseded by an update that is in the lists, has the same version number
    /// with another revision: it must never be mistaken for a package the launcher delivered.
    #[test]
    fn a_source_listing_the_same_version_number_with_another_revision_is_the_systems_and_never_adopted() {
        use artcraft_launcher_core::{LeftAlone, UnknownOrigin};
        let lists = "dpkg | 1.22.6ubuntu6 | http://archive.ubuntu.com/ubuntu noble/main amd64 Packages\n\
            input-remapper | 2.0.1-1ubuntu0.1 | http://archive.ubuntu.com/ubuntu noble-updates/universe amd64 Packages\n";
        let view = apt(&["input-remapper"], Some(lists));
        assert_eq!(decide_origin("input-remapper", "2.0.1-1", &view, None), Some(LeftAlone::UnknownOrigin(UnknownOrigin::SameNumber)));
        // Another number is the other case.
        assert_eq!(decide_origin("input-remapper", "2.2.1", &view, None), Some(LeftAlone::UnknownOrigin(UnknownOrigin::OtherVersion)));
    }

    #[test]
    fn dpkgs_version_line_loses_its_line_end_and_sources_are_described_where_they_are() {
        assert_eq!(first_version("2.0.1-1\n").as_deref(), Some("2.0.1-1"));
        assert_eq!(first_version("\n  1:2.0.34-1ubuntu2 \r\n").as_deref(), Some("1:2.0.34-1ubuntu2"));
        assert_eq!(first_version(""), None);
        assert_eq!(describe_source("http://archive.ubuntu.com/ubuntu noble/universe amd64 Packages"), "noble/universe · archive.ubuntu.com");
        assert_eq!(describe_source("file:/srv/repo ./ Packages"), "file:/srv/repo");
        assert_eq!(describe_source("cdrom:[Ubuntu 24.04 LTS]/ noble/main amd64 Packages"), "noble/main · cdrom");
    }

    #[test]
    fn candidate_names_cover_bundle_ids_for_deb_rpm_and_pacman() {
        let photo = CraftApp::by_id("photocraft").unwrap();
        let deb_names = candidate_names(photo, InstallSource::Deb);
        assert!(deb_names.contains(&"photocraft".to_string()));
        assert!(deb_names.contains(&"ai.storyteller.photocraft".to_string()));

        let rpm_names = candidate_names(photo, InstallSource::Rpm);
        assert!(rpm_names.contains(&"photocraft".to_string()));
        assert!(rpm_names.contains(&"ai.storyteller.photocraft".to_string()));

        let pacman_names = candidate_names(photo, InstallSource::Pacman);
        assert!(pacman_names.contains(&"photocraft".to_string()));
        assert!(pacman_names.contains(&"photocraft-bin".to_string()));
        assert!(pacman_names.contains(&"ai.storyteller.photocraft".to_string()));
    }

    #[test]
    fn finds_aur_packages_in_every_flavour() {
        let photo = CraftApp::by_id("photocraft").unwrap();
        let pdf = CraftApp::by_id("pdfcraft").unwrap();
        let installed =
            pkgs(InstallSource::Pacman, parse_pacman("linux 6.11.1.arch1-1\nphotocraft-git 0.3.0.r47.g47f9306-1\nprintcraft-bin 0.2.1-1\n"));
        let hit = find(photo, &installed, &[InstallSource::Pacman]).unwrap();
        assert_eq!(hit.name, "photocraft-git");
        assert_eq!(version_of(hit).unwrap().to_string(), "0.3.0");
        // PdfCraft under its old name.
        assert_eq!(find(pdf, &installed, &[InstallSource::Pacman]).unwrap().name, "printcraft-bin");
        assert!(find(CraftApp::by_id("wordcraft").unwrap(), &installed, &[InstallSource::Pacman]).is_none());
    }

    #[test]
    fn prefers_managers_in_order_and_reads_revisions() {
        let photo = CraftApp::by_id("photocraft").unwrap();
        let mut installed = pkgs(InstallSource::Deb, parse_dpkg("photocraft|installed|0.5.0-1\n"));
        installed.extend(pkgs(InstallSource::Flatpak, parse_flatpak_list("ai.storyteller.photocraft\t0.4.0\n")));
        let hit = find(photo, &installed, &[InstallSource::Deb, InstallSource::Flatpak]).unwrap();
        assert_eq!(hit.manager, InstallSource::Deb);
        // 0.5.0-1 is the 0.5.0 release, not a pre-release of it.
        assert_eq!(version_of(hit).unwrap().to_string(), "0.5.0");
        assert_eq!(find(photo, &installed, &[InstallSource::Flatpak]).unwrap().version, "0.4.0");
    }

    #[test]
    fn parses_flatpak_list_with_origin_and_spots_flatpark() {
        let text = "ai.storyteller.photocraft\t0.19.0\tflatpark\tuser\nai.storyteller.cadcraft\t0.16.0\tcadcraft-origin\tsystem\nai.storyteller.wordcraft\t0.14.0\t\t\nai.storyteller.filmcraft\t0.3.0\tflatpark\tsystem (extra)\n";
        let list = parse_flatpak_list_with_origin(text);
        assert_eq!(
            list,
            [
                ("ai.storyteller.photocraft".into(), "0.19.0".into(), Some("flatpark".into()), Some("user".into())),
                ("ai.storyteller.cadcraft".into(), "0.16.0".into(), Some("cadcraft-origin".into()), Some("system".into())),
                ("ai.storyteller.wordcraft".into(), "0.14.0".into(), None, None),
                ("ai.storyteller.filmcraft".into(), "0.3.0".into(), Some("flatpark".into()), Some("extra".into())),
            ]
        );
        assert_eq!(flatpak_scope(Some("extra")), "--installation=extra");
        assert_eq!(flatpak_scope(Some("user")), "--user");
        assert_eq!(flatpak_scope(None), "--system");
        assert_eq!(flatpak_bundle_scope(None), "--user");
        assert_eq!(flatpak_bundle_scope(Some("user")), "--user");
        assert_eq!(flatpak_bundle_scope(Some("system")), "--system");
        assert_eq!(flatpak_bundle_scope(Some("extra")), "--installation=extra");
        assert!(is_flatpark_origin("flatpark"));
        assert!(is_flatpark_origin("FlatPark"));
        assert!(!is_flatpark_origin("flatpark-origin"));
        assert!(!is_flatpark_origin("cadcraft-origin"));
        assert!(!is_flatpark_origin("flathub"));
        assert!(!is_flatpark_origin(""));
    }
}

/// Matches the OCI URL from https://getartcraft.com/artcraft-oci.flatpakrepo,
/// independently of its local remote name (normally `artcraft-oci`).
pub fn is_artcraft_remote(origin: &str, remotes: &str) -> bool {
    remotes.lines().any(|line| {
        let Some((name, url)) = line.split_once('\t') else { return false };
        let url = url.trim().trim_end_matches('/');
        name.trim() == origin && url == "oci+https://getartcraft.com"
    })
}

/// Where Flatpak finds the ArtCraft OCI images' signatures (artcraft-oci.flatpakrepo's
/// `SignatureLookaside`), redirected to each release's `.oci.sig` asset.
pub const ARTCRAFT_SIGNATURE_LOOKASIDE: &str = "https://getartcraft.com/signatures";

/// Did an update fail only because `origin`, an ArtCraft OCI remote, has no signature lookaside
/// (a signed bundle's origin, which `flatpak build-bundle` can't give one)?
pub fn needs_signature_lookaside(stderr: &str, origin: &str, remotes: &str) -> bool {
    stderr.contains(&format!("{origin}: no valid signatures for ")) && is_artcraft_remote(origin, remotes)
}

#[cfg(test)]
mod remote_url_tests {
    use super::*;
    #[test]
    fn recognizes_custom_names_and_rejects_unrelated_urls() {
        assert!(is_artcraft_remote("artcraft-oci", "artcraft-oci\toci+https://getartcraft.com\n"));
        assert!(is_artcraft_remote("custom", "custom\toci+https://getartcraft.com/\n"));
        for url in [
            "oci+https://getartcraft.com.evil",
            "oci+https://getartcraft.com/other",
            "oci+http://getartcraft.com",
            "https://getartcraft.com/linux",
            "https://getartcraft.com/artcraft-oci.flatpakrepo",
            "https://getartcraft.com",
        ] {
            assert!(!is_artcraft_remote("custom", &format!("custom\t{url}")));
        }
        assert!(!is_artcraft_remote("other", "custom\toci+https://getartcraft.com"));
    }

    #[test]
    fn only_an_artcraft_origin_missing_its_signatures_gets_the_lookaside() {
        // Flatpak 1.18's error for a verified OCI remote with no lookaside.
        let stderr = "error: Failed to update ai.storyteller.photocraft: photocraft-origin: no valid signatures for \
                      ghcr.io/storytold/photocraft@sha256:968d75c9d16d5f7d089775f14a3b418d72a4c70d86986811ee2dd818da956b92";
        let remotes = "photocraft-origin\toci+https://getartcraft.com\nflathub\thttps://dl.flathub.org/repo/\n";
        assert!(needs_signature_lookaside(stderr, "photocraft-origin", remotes));
        // Another remote, another origin's failure, or another error: leave the remote alone.
        assert!(!needs_signature_lookaside(stderr, "photocraft-origin", "photocraft-origin\thttps://example.org\n"));
        assert!(!needs_signature_lookaside(stderr, "flathub", remotes));
        assert!(!needs_signature_lookaside("error: Server returned status 404", "photocraft-origin", remotes));
    }
}

/// A bundle origin permits replacement when its URL is empty or points at ArtCraft OCI.
/// Missing rows are unknown, so preserve remote ownership conservatively.
pub fn remote_manages_flatpak(origin: &str, remotes: &str) -> bool {
    if origin.ends_with("-origin") && is_artcraft_remote(origin, remotes) {
        return false;
    }
    remotes
        .lines()
        .find_map(|line| {
            let mut fields = line.split('\t');
            if fields.next().map(str::trim) != Some(origin) {
                return None;
            }
            Some(fields.next().is_some_and(|url| !url.trim().is_empty()))
        })
        .unwrap_or(true)
}

#[cfg(test)]
mod remote_ownership_tests {
    use super::*;
    #[test]
    fn only_confirmed_empty_urls_allow_bundle_replacement() {
        assert!(!remote_manages_flatpak("app-origin", "app-origin\t\n"));
        assert!(remote_manages_flatpak("renamed", "renamed\thttps://example.org/repo\n"));
        assert!(remote_manages_flatpak("renamed", "renamed\toci+https://getartcraft.com\n"));
        assert!(!remote_manages_flatpak("app-origin", "app-origin\toci+https://getartcraft.com\n"));
        assert!(remote_manages_flatpak("missing", "other\t\n"));
        assert!(!remote_manages_flatpak("app-origin", "app-origin"));
    }
}
