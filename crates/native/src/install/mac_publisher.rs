//! Who signed the copy on the disk, for an update that follows the author (#495). Not tied to macOS so that its rules
//! are tested everywhere; only a Mac runs it for real.

use std::path::Path;
use std::time::Duration;

use artcraft_launcher_core::CraftApp;

const CODESIGN: &str = "/usr/bin/codesign";
const TIMEOUT: Duration = Duration::from_secs(60);

/// The Developer ID team a signed bundle carries: the `TeamIdentifier=` line `codesign -d --verbose=2` writes.
pub(crate) fn team_of(report: &str) -> Option<String> {
    let team = report.lines().find_map(|line| line.trim().strip_prefix("TeamIdentifier="))?.trim();
    (team.len() == 10 && team.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())).then(|| team.to_string())
}

/// An update of an installed copy goes through only when the copy on the disk is signed by the very team the app's
/// recipe pins, the team the new package is checked against: the author's signature never changes hands (#495).
pub(crate) fn same_publisher_as_installed(
    app: &CraftApp,
    team: Option<&str>,
    installed: &Path,
    mut run: impl FnMut(&str, &[&str], Duration) -> Result<crate::process::RunOutput, String>,
) -> Result<String, String> {
    let path = installed.to_str().ok_or("couldn't read the installed app's path")?;
    let pinned = team.or(app.mac_team).ok_or_else(|| format!("{} has no developer team recorded, so it wasn't updated.", app.name))?;
    let output = run(CODESIGN, &["-d", "--verbose=2", path], TIMEOUT)
        .map_err(|reason| format!("couldn't read who signed the installed {} ({reason}), so it wasn't updated.", app.name))?;
    // `codesign -d` writes its report on the error stream.
    let found = team_of(&output.stderr).or_else(|| team_of(&output.stdout));
    if let Some(found) = found.filter(|found| found == pinned) {
        return Ok(found);
    }
    Err(format!(
        "The installed {} is not signed by the developer team that signs the new version, so it wasn't updated automatically. Install the new version by hand if you trust it.",
        app.name
    ))
}

thread_local! {
    /// The team of the installed copy an update replaces, set by the step before the download and read, once, by the check on the
    /// new package before it is put in place. The install of one app runs on one thread.
    static EXPECTED_SIGNER: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
/// Sets (or clears, with `None`) the team the new package of the update about to run must carry.
pub(crate) fn expect_signer(team: Option<String>) {
    EXPECTED_SIGNER.with(|slot| *slot.borrow_mut() = team);
}

/// The team set by [`expect_signer`], taken: it applies to one package only.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn take_expected_signer() -> Option<String> {
    EXPECTED_SIGNER.with(|slot| slot.borrow_mut().take())
}

/// The NEW package, read after the download and before anything is replaced: the team it carries, read from the package itself,
/// must be the installed copy's. (The package has also passed codesign, notarization and the pinned team of the install.)
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn new_package_signed_by(
    app: &CraftApp,
    bundle: &Path,
    installed_team: &str,
    mut run: impl FnMut(&str, &[&str], Duration) -> Result<crate::process::RunOutput, String>,
) -> Result<(), String> {
    let path = bundle.to_str().ok_or("couldn't read the new app's path")?;
    let output = run(CODESIGN, &["-d", "--verbose=2", path], TIMEOUT)
        .map_err(|reason| format!("couldn't read who signed the new {} ({reason}), so it wasn't updated.", app.name))?;
    let found = team_of(&output.stderr).or_else(|| team_of(&output.stdout));
    if found.as_deref() == Some(installed_team) {
        return Ok(());
    }
    Err(format!(
        "The new {} is not signed by the developer team of the installed copy, so it wasn't updated automatically. Install it by hand if you trust it.",
        app.name
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn output(stderr: &str) -> crate::process::RunOutput {
        crate::process::RunOutput { success: true, stdout: String::new(), stderr: stderr.into(), status: "exit status: 0".into(), code: Some(0) }
    }

    fn app(team: Option<&'static str>) -> CraftApp {
        CraftApp { mac_team: team, ..artcraft_launcher_core::curated::HANDY }
    }

    #[test]
    fn the_new_package_must_carry_the_installed_copys_team_read_from_the_package() {
        let run = |report: &'static str| move |_: &str, _: &[&str], _: Duration| Ok(output(report));
        let alpha = app(Some("ABCDE12345"));
        assert!(new_package_signed_by(&alpha, Path::new("/tmp/New.app"), "ABCDE12345", run(REPORT)).is_ok());
        let other = new_package_signed_by(&alpha, Path::new("/tmp/New.app"), "ZZZZZ99999", run(REPORT));
        assert!(other.is_err_and(|why| why.contains("wasn't updated automatically")), "a package signed by another team");
        assert!(
            new_package_signed_by(&alpha, Path::new("/tmp/New.app"), "ABCDE12345", run("Identifier=x\nSignature=adhoc\n")).is_err(),
            "an ad hoc package"
        );
        expect_signer(Some("ABCDE12345".into()));
        assert_eq!(take_expected_signer().as_deref(), Some("ABCDE12345"));
        assert_eq!(take_expected_signer(), None, "it applies to one package only");
    }

    const REPORT: &str = "Executable=/Applications/Alpha.app/Contents/MacOS/Alpha\nIdentifier=io.alpha\nTeamIdentifier=ABCDE12345\n";

    /// #495: an update is taken only when the installed copy is signed by the team the recipe pins; another team, no team
    /// or no reading at all stops it with a sentence.
    #[test]
    fn the_installed_copy_must_be_signed_by_the_pinned_team() {
        assert_eq!(team_of(REPORT).as_deref(), Some("ABCDE12345"));
        assert_eq!(team_of("TeamIdentifier=not set\n"), None);
        let run = |report: &'static str| move |_: &str, _: &[&str], _: Duration| Ok(output(report));
        assert!(same_publisher_as_installed(&app(Some("ABCDE12345")), None, Path::new("/Applications/Alpha.app"), run(REPORT)).is_ok());
        let other = same_publisher_as_installed(&app(Some("ZZZZZ99999")), None, Path::new("/Applications/Alpha.app"), run(REPORT));
        assert!(other.is_err_and(|why| why.contains("wasn't updated automatically")));
        assert!(
            same_publisher_as_installed(&app(Some("ABCDE12345")), None, Path::new("/Applications/Alpha.app"), run("Identifier=io.alpha\n")).is_err()
        );
        assert!(same_publisher_as_installed(&app(None), None, Path::new("/Applications/Alpha.app"), run(REPORT)).is_err());
        // The team the new package is checked against wins over the recipe's own: the installed copy must carry that one.
        assert!(same_publisher_as_installed(&app(Some("ZZZZZ99999")), Some("ABCDE12345"), Path::new("/Applications/Alpha.app"), run(REPORT)).is_ok());
        assert!(
            same_publisher_as_installed(&app(Some("ABCDE12345")), Some("ZZZZZ99999"), Path::new("/Applications/Alpha.app"), run(REPORT)).is_err()
        );
        let failed = same_publisher_as_installed(&app(Some("ABCDE12345")), None, Path::new("/x.app"), |_: &str, _: &[&str], _: Duration| {
            Err("no codesign".to_string())
        });
        assert!(failed.is_err());
    }
}
