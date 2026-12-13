//! The native launcher delegates store authentication and package verification to snapd.
use artcraft_launcher_core::Installed;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unavailable {
    Missing,
    Daemon,
    ConflictingInstall,
    Host,
}

impl Unavailable {
    pub fn message(self) -> &'static str {
        match self {
            Self::Missing => "Install snapd with your Linux distribution, then try again.",
            Self::Daemon => "The snapd service is unavailable. Start snapd, then try again.",
            Self::ConflictingInstall => "An installed snap with this name does not match the reviewed publisher, stable channel or confinement.",
            Self::Host => "Snap management requires the native launcher on the host.",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub installed: Option<Installed>,
    pub version_label: Option<String>,
    pub unavailable: Option<Unavailable>,
}

#[cfg(target_os = "linux")]
pub(crate) use linux::{Action, Inventory, change, open};

#[cfg(target_os = "linux")]
mod linux {
    use super::{Status, Unavailable};
    use crate::process::{self, RunOutput};
    use artcraft_launcher_core::{InstallSource, Installed, snap::Recipe, version};
    use std::{collections::HashMap, process::Command, time::Duration};

    const LOCAL: Duration = Duration::from_secs(8);
    const MUTATION: Duration = Duration::from_secs(600);

    #[derive(Clone, Copy)]
    pub(crate) enum Action {
        Install,
        Remove,
    }

    #[derive(Debug)]
    struct Row {
        version: String,
        revision: String,
        tracking: String,
        publisher: String,
        notes: String,
    }

    pub(crate) struct Inventory(Result<HashMap<String, Row>, Unavailable>);

    impl Inventory {
        pub(crate) fn unavailable(why: Unavailable) -> Self {
            Self(Err(why))
        }

        pub(crate) fn scan() -> Self {
            if process::in_sandbox() {
                return Self::unavailable(Unavailable::Host);
            }
            if process::which("snap").is_none() {
                return Self::unavailable(Unavailable::Missing);
            }
            let scan = run(&["list"], LOCAL).map_err(|_| Unavailable::Daemon).and_then(parse_inventory);
            Self(scan)
        }

        pub(crate) fn status(&self, recipe: &Recipe) -> Status {
            let rows = match &self.0 {
                Ok(rows) => rows,
                Err(why) => return Status { unavailable: Some(*why), ..Status::default() },
            };
            let Some(row) = rows.get(&recipe.name) else { return Status::default() };
            let active = row.revision.bytes().all(|b| b.is_ascii_digit())
                && row.tracking == format!("{}/stable", recipe.track)
                && row.publisher.trim_end_matches(['✓', '✪', '*']) == recipe.publisher
                && !row.notes.split(',').any(|note| matches!(note, "classic" | "devmode" | "jailmode" | "disabled" | "broken" | "try"));
            if !active {
                return Status { unavailable: Some(Unavailable::ConflictingInstall), ..Status::default() };
            }
            Status {
                installed: Some(Installed {
                    version: version::parse(&row.version),
                    source: InstallSource::Snap,
                    location: format!("/snap/bin/{}", recipe.command()),
                    package: Some(recipe.name.clone()),
                    externally_managed: true,
                    origin: Some("snapcraft.io".into()),
                    installation: Some("system".into()),
                    left_alone: None,
                }),
                version_label: Some(row.version.clone()),
                unavailable: None,
            }
        }
    }

    fn parse_inventory(output: RunOutput) -> Result<HashMap<String, Row>, Unavailable> {
        if output.stderr.trim() == "No snaps are installed yet. Try 'snap install hello-world'." && output.stdout.trim().is_empty() {
            return Ok(HashMap::new());
        }
        if !output.success {
            return Err(Unavailable::Daemon);
        }
        let mut lines = output.stdout.lines();
        if lines.next().is_none_or(|line| !line.starts_with("Name ")) {
            return Err(Unavailable::Daemon);
        }
        lines
            .map(|line| {
                let fields: Vec<_> = line.split_whitespace().collect();
                let [name, version, revision, tracking, publisher, notes] = fields.as_slice() else {
                    return Err(Unavailable::Daemon);
                };
                Ok((
                    (*name).into(),
                    Row {
                        version: (*version).into(),
                        revision: (*revision).into(),
                        tracking: (*tracking).into(),
                        publisher: (*publisher).into(),
                        notes: (*notes).into(),
                    },
                ))
            })
            .collect()
    }

    fn run(args: &[&str], timeout: Duration) -> Result<RunOutput, String> {
        let mut cmd = process::command("snap");
        cmd.env("LC_ALL", "C").args(args);
        process::run_command_with_output(cmd, "snap", timeout)
    }

    fn command_error(output: &RunOutput) -> String {
        let reason = output.stderr.trim();
        let lower = reason.to_ascii_lowercase();
        if ["access denied", "permission denied", "authentication", "sudo", "polkit", "not authorized", "not permitted"]
            .iter()
            .any(|pattern| lower.contains(pattern))
        {
            "This snapd operation needs administrator permission. Ask an administrator to run the operation.".into()
        } else if lower.contains("cannot communicate with server") || lower.contains("snapd.socket") {
            Unavailable::Daemon.message().into()
        } else if reason.is_empty() {
            format!("snap failed ({})", output.status)
        } else {
            reason.into()
        }
    }

    pub(crate) fn change(recipe: &Recipe, action: Action, stop: &crate::http::Stop) -> Result<Status, String> {
        change_with(recipe, action, Inventory::scan, |args| {
            stop.check()?;
            run(args, MUTATION)
        })
    }

    fn change_with(
        recipe: &Recipe,
        action: Action,
        scan: impl Fn() -> Inventory,
        run: impl FnOnce(&[&str]) -> Result<RunOutput, String>,
    ) -> Result<Status, String> {
        let before = scan().status(recipe);
        if let Some(why) = before.unavailable {
            return Err(why.message().into());
        }
        let installed = matches!(action, Action::Install);
        if before.installed.is_some() == installed {
            return Err(if installed { "The package is already installed" } else { "The package is no longer installed" }.into());
        }
        let channel = format!("--channel={}/stable", recipe.track);
        let output = match action {
            Action::Install => run(&["install", &channel, "--", &recipe.name]),
            Action::Remove => run(&["remove", "--", &recipe.name]),
        }?;
        if !output.success {
            return Err(command_error(&output));
        }
        let after = scan().status(recipe);
        if after.unavailable.is_some() || after.installed.is_some() != installed {
            return Err("snapd returned success, but the requested package state could not be confirmed.".into());
        }
        Ok(after)
    }

    pub(crate) fn open(recipe: &Recipe, args: &[String]) -> Result<Command, String> {
        let state = Inventory::scan().status(recipe);
        if let Some(why) = state.unavailable {
            return Err(why.message().into());
        }
        if state.installed.is_none() {
            return Err("The package is no longer installed".into());
        }
        let mut command = process::command("snap");
        command.args(["run", "--", &recipe.command()]).args(args);
        Ok(command)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::cell::Cell;

        fn recipe() -> Recipe {
            Recipe {
                repo: "https://github.com/example/example".into(),
                name: "example".into(),
                track: "latest".into(),
                publisher: "example-publisher".into(),
                app: None,
            }
        }

        fn inventory(row: &str) -> Inventory {
            Inventory(parse_inventory(RunOutput::success(format!("Name Version Rev Tracking Publisher Notes\n{row}"))))
        }

        #[test]
        fn installation_requires_observing_the_reviewed_package_after_snap_returns() {
            let row = "example 1.3 14 latest/stable example-publisher** -";
            let calls = Cell::new(0);
            let result = change_with(
                &recipe(),
                Action::Install,
                || {
                    calls.set(calls.get() + 1);
                    inventory(if calls.get() == 1 { "" } else { row })
                },
                |args| {
                    assert_eq!(args, ["install", "--channel=latest/stable", "--", "example"]);
                    Ok(RunOutput::success("installed"))
                },
            )
            .unwrap();
            assert_eq!(result.installed.unwrap().source, InstallSource::Snap);

            for false_install in [
                "",
                "example 1.3 14 latest/stable somebody-else -",
                "example 1.3 14 latest/beta example-publisher -",
                "example 1.3 14 latest/stable example-publisher classic",
                "example 1.3 x1 latest/stable example-publisher -",
            ] {
                calls.set(0);
                assert!(
                    change_with(
                        &recipe(),
                        Action::Install,
                        || {
                            calls.set(calls.get() + 1);
                            inventory(if calls.get() == 1 { "" } else { false_install })
                        },
                        |_| Ok(RunOutput::success("installed"))
                    )
                    .is_err()
                );
            }
        }

        #[test]
        fn missing_daemon_and_insufficient_privilege_are_reported_without_an_install() {
            for why in [Unavailable::Missing, Unavailable::Daemon] {
                let error = change_with(
                    &recipe(),
                    Action::Install,
                    || Inventory::unavailable(why),
                    |_| panic!("snap cannot be called when the installation service is unavailable"),
                )
                .unwrap_err();
                assert_eq!(error, why.message());
            }
            let error =
                change_with(&recipe(), Action::Install, || inventory(""), |_| Ok(RunOutput::exit(1, "", "error: access denied (try with sudo)")))
                    .unwrap_err();
            assert!(error.contains("administrator permission"));
        }

        #[test]
        fn removal_fails_if_the_snap_is_still_present_or_unverifiable() {
            let row = "example 1.3 14 latest/stable example-publisher -";
            let result = change_with(&recipe(), Action::Remove, || inventory(row), |_| Ok(RunOutput::success("removed")));
            assert!(result.is_err());

            let calls = Cell::new(0);
            let result = change_with(
                &recipe(),
                Action::Remove,
                || {
                    calls.set(calls.get() + 1);
                    inventory(if calls.get() == 1 { row } else { "" })
                },
                |_| Ok(RunOutput::success("removed")),
            );
            assert!(result.unwrap().installed.is_none());
        }
    }
}
