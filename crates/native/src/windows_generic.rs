//! Generic install, for the user's own account, of a Windows x64 package that arrives as data (a tag, a file, a
//! SHA-256, a kind), and its removal. The pure part (what a file is, the switches, the uninstall strings) is in
//! [`artcraft_launcher_core::windows_generic`]; the table of what is reused from the rest of the launcher is in
//! `docs/windows-installa-generico.md`.
//!
//! **The guarantee that nothing is installed for the whole computer is the token, not a comparison.** The launcher refuses to
//! run with an elevated token ([`System::elevated`]) and starts every program with `__COMPAT_LAYER=RunAsInvoker`, so a setup
//! gets the rights of the person running the launcher and no more, and cannot ask Windows for others. The before/after
//! comparison of the machine's areas is a detector, to tell the person and take back what it can, not a proof. It reads the
//! first-level names (the keys of `HKLM\...\Uninstall` and the folders at the top of Program Files and ProgramData) and, since
//! #445, every value of those keys and every file and folder below the three folders, with its size and date: a value that
//! changed, or a file added inside a folder that was already there, is seen too. Any reading that is not complete (an
//! error, an entry that cannot be read, more than [`DEEP_LIMIT`] entries) refuses the install with a sentence: nothing is
//! accepted on a partial reading. The areas are Program Files, Program Files (x86), ProgramData and Public (`C:\Users\Public`, which ProgramData's
//! `Desktop`, `Documents` and `Favorites` junctions point to: a file written there is visible to every account). Inside the few
//! subfolders Windows rewrites by itself ([`SELF_WRITTEN`]) only the file types Windows really writes there are left out
//! (logs, state databases, pictures); everything else is compared, and the folders only an administrator can write to are not
//! read at all ([`ADMIN_ONLY`]). A subfolder the account may not list is recorded as such and compared like the rest; one that
//! vanished while it was read is not a write. Every entry read counts towards [`DEEP_LIMIT`], the ignored ones too. The launcher also waits, up to
//! [`SETTLE_LIMIT`], for the programs the installer started to end before it reads the areas again, and refuses if they do not.
//!
//! What this does not see, by design: files and values that were **deleted** (only what is there after is compared); a file
//! overwritten with the same length whose date is put back (the fingerprint is `size:date`, not a hash); a junction to a folder
//! outside these areas (it is recorded, not followed); a child the installer starts and that leaves between two looks 100 ms
//! apart before it was seen. What it takes back of an MSI is only the product the package itself names. One policy changes
//! what "not elevated" means for an MSI: with `AlwaysInstallElevated` on, Windows Installer installs every package with system
//! rights even for a normal user, so an MSI is refused while it is on ([`System::always_install_elevated`]).
//!
//! What this never does: elevate, install for the whole computer, run a program it did not identify from its own
//! bytes, run a file other than the one whose SHA-256 it checked, or run an uninstaller that is not inside the
//! folder it gave the app. Every refusal is a sentence for the person using the launcher, in the result and not
//! only in a log.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

use artcraft_launcher_core::release::{Asset, Release};
use artcraft_launcher_core::windows_generic::{self as generic, Kind, Package};
use artcraft_launcher_core::{Arch, CraftApp, Os, PackageKind, Platform};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::manifest::Record;
use crate::paths::Paths;

/// How long the files of an uninstalled copy may take to disappear after its uninstaller has returned (an Inno
/// uninstaller finishes in a copy of itself).
#[cfg(not(test))]
const SETTLE: Duration = Duration::from_secs(90);
#[cfg(test)]
const SETTLE: Duration = Duration::from_millis(600);
/// The largest package taken, as the portable ZIP's own tetto is.
const MAX_PACKAGE_BYTES: u64 = 8 << 30;

/// One entry of the account's own list of installed programs (`HKCU\...\Uninstall\<key>`), as the setup wrote it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Registered {
    pub key: String,
    pub display_name: String,
    pub display_version: String,
    pub install_location: String,
    pub display_icon: String,
    pub uninstall_string: String,
    pub quiet_uninstall_string: String,
}

/// What lives in the machine's areas, by name: the keys of `HKLM\...\Uninstall` (both views) and the folders at the top
/// of Program Files, Program Files (x86) and ProgramData. A setup run without elevation leaves these as they were.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MachineState {
    pub uninstall_keys: BTreeSet<String>,
    pub folders: BTreeSet<String>,
    /// The same areas in depth (#445): every value of the uninstall keys and every file and folder below the three folders,
    /// by lower-case path, with what tells a change (`dir`, `link`, or `size:date` of a file; the type and bytes of a value).
    pub details: BTreeMap<String, String>,
}

/// How many entries the deep reading of the machine's areas takes: a computer with more is refused with a sentence, never compared
/// on a part (a partial reading would accept what it did not see). Every entry read counts, the ones that are not compared too, so a
/// folder filled with millions of files refuses instead of keeping the launcher reading. The registry values count as well.
pub const DEEP_LIMIT: usize = 1_000_000;

/// A subfolder of ProgramData that Windows writes to by itself while an install runs (relative to ProgramData, lower case, `/`).
pub struct Quiet {
    pub folder: &'static str,
    /// The file extensions Windows writes there, which are not compared; every other file is.
    pub ignored: &'static [&'static str],
    pub why: &'static str,
}

/// The subfolders of ProgramData Windows writes to by itself. In them a file is left out of the comparison only when its extension is
/// one Windows writes there; a program, a script, a `.msc`, `.wsh`, `.settingcontent-ms` or any file without one is compared. `Microsoft`
/// as a whole and `Package Cache` are compared like any other folder. The extensions are what a Windows virtual machine held in each folder (a file's extension is what
/// follows its last dot: `windows-gather.db-wal` is `db-wal`), without any program type; the first four folders were seen writing during
/// a clean install, and `db-wal` made a clean install of Doop refuse twice out of two.
pub const SELF_WRITTEN: &[Quiet] = &[
    Quiet {
        folder: "whesvc/pool_tags_summary",
        ignored: &["txt", "csv", "log", "json", "etl"],
        why: "Windows writes its pool-tag summary there by itself every 31 minutes",
    },
    Quiet {
        folder: "microsoft/windows/apprepository",
        ignored: &["srd", "srd-shm", "srd-wal", "edb", "log", "log1", "log2", "jrs", "chk", "xml", "txt", "dat", "pckgdep"],
        why: "the app repository Windows keeps for installed packages, rewritten in the background",
    },
    Quiet { folder: "microsoft/edgeupdate/log", ignored: &["log", "txt"], why: "Edge's updater logs, written whenever it checks for an update" },
    Quiet {
        folder: "microsoft/user account pictures",
        ignored: &["jpg", "jpeg", "png", "bmp", "dat"],
        why: "the account pictures Windows refreshes by itself",
    },
    Quiet {
        folder: "microsoft/windows defender",
        ignored: &["log", "txt", "etl", "dat", "bin", "bin64", "vdm", "lock", "tmp", "xml", "db", "db-wal", "db-shm", "bak"],
        why: "Defender's logs, trace files (`Support\\MpWppTracing-*.bin`), signature files and state databases",
    },
    Quiet {
        folder: "microsoft/windows/wer",
        ignored: &["wer", "txt", "log", "dmp", "hdmp", "xml", "etl", "tmp"],
        why: "Windows Error Reporting's queue of reports",
    },
    Quiet {
        folder: "microsoft/network/downloader",
        ignored: &["dat", "log", "tmp", "db", "db-wal", "db-shm", "jrs", "jfm", "chk"],
        why: "BITS' state files, rewritten while anything downloads",
    },
    Quiet {
        folder: "microsoft/search/data",
        ignored: &["edb", "log", "jrs", "chk", "db", "db-wal", "db-shm", "sqlite", "blb", "gthr", "crwl"],
        why: "the Windows Search index and its write-ahead logs (`windows-gather.db-wal`, written during an install)",
    },
    Quiet {
        folder: "microsoft/diagnosis",
        ignored: &["json", "log", "etl", "txt", "dat", "db", "db-wal", "db-shm", "bk", "tmp", "xml"],
        why: "diagnostic data Windows collects",
    },
    Quiet {
        folder: "usoprivate",
        ignored: &["log", "etl", "txt", "dat", "xml", "json", "db", "db-wal", "db-shm", "bak"],
        why: "Update Orchestrator's state",
    },
    Quiet { folder: "usoshared", ignored: &["log", "etl", "txt", "dat", "xml", "json", "db", "db-wal", "db-shm"], why: "Update Orchestrator's logs" },
];

/// Subfolders of ProgramData that are not read at all: by Windows' default permissions only SYSTEM and administrators can write
/// there, so an installer that runs as a normal user cannot, and Defender's own updates (platform versions, definitions, scan
/// history, quarantine) write programs there that would otherwise refuse a clean install. To be checked with `icacls` on the virtual
/// machine; a computer with other permissions is not covered by this reason.
pub const ADMIN_ONLY: &[(&str, &str)] = &[
    ("microsoft/windows defender/platform", "Defender's own platform updates: only SYSTEM and administrators can write there"),
    ("microsoft/windows defender/definition updates", "Defender's signature updates: only SYSTEM and administrators can write there"),
    ("microsoft/windows defender/scans", "Defender's scan history: only SYSTEM can write there"),
    ("microsoft/windows defender/quarantine", "Defender's quarantine: only SYSTEM can write there"),
];

/// What the deep reading leaves out of a tree: folders not read at all, and folders where only the listed extensions are not compared.
pub struct Rules {
    pub skipped: Vec<&'static str>,
    pub quiet: Vec<(&'static str, &'static [&'static str])>,
}

impl Rules {
    /// Everything is compared.
    pub fn none() -> Self {
        Self { skipped: Vec::new(), quiet: Vec::new() }
    }

    /// ProgramData: what Windows writes by itself.
    pub fn programdata() -> Self {
        Self {
            skipped: ADMIN_ONLY.iter().map(|(folder, _)| *folder).collect(),
            quiet: SELF_WRITTEN.iter().map(|rule| (rule.folder, rule.ignored)).collect(),
        }
    }
}

/// The areas read in depth: the environment variable that names each, and whether the ProgramData rules apply to it. Public is here
/// because ProgramData's `Desktop`, `Documents` and `Favorites` are junctions to it (a junction is recorded, not followed).
pub const AREAS: &[(&str, bool)] = &[("ProgramFiles", false), ("ProgramFiles(x86)", false), ("ProgramData", true), ("PUBLIC", false)];

/// One entry of a folder, as the deep reading sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Dir,
    Link,
    /// `size:date` of a file.
    File(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub path: PathBuf,
    pub kind: NodeKind,
}

/// The entries of one folder, read one at a time: a folder with millions of files is never held in memory whole.
pub type Entries<'a> = Box<dyn Iterator<Item = std::io::Result<Node>> + 'a>;

/// Where the deep reading gets the folders from: the disk's ([`DiskTree`]) or a fake that fails in each way.
pub trait Tree {
    /// The entries of `dir`, as a stream. An entry that cannot be read is an `Err` in it, never left out.
    fn list<'a>(&'a self, dir: &Path) -> std::io::Result<Entries<'a>>;
}

pub struct DiskTree;

impl Tree for DiskTree {
    fn list<'a>(&'a self, dir: &Path) -> std::io::Result<Entries<'a>> {
        Ok(Box::new(std::fs::read_dir(dir)?.map(|item| {
            let item = item?;
            let kind = item.file_type()?;
            let node = if kind.is_symlink() {
                NodeKind::Link
            } else if kind.is_dir() {
                NodeKind::Dir
            } else {
                let meta = item.metadata()?;
                let date = meta.modified()?.duration_since(std::time::UNIX_EPOCH).map_or(0, |span| span.as_nanos());
                NodeKind::File(format!("{}:{date}", meta.len()))
            };
            Ok(Node { path: item.path(), kind: node })
        })))
    }
}

/// Every file and folder below `base`, by lower-case path, as `dir`, `link` or `size:date` of a file, added to `out`. Links are not
/// followed. A folder the account may not list is recorded as `dir:denied` (a change of that is a change like any other); an entry
/// or a folder that is no longer there when it is read (somebody removed it: not a write) is passed over; every other failure is an
/// `Err` with a sentence. So is reading more than `limit` entries (those already in `out` and every one read here, the ones the
/// rules leave out too), and the stream stops there. A `base` that is not there is nothing. The folders in `rules.skipped` are not
/// read; under `rules.quiet` a file is not recorded when its extension is one Windows writes there.
pub fn read_tree(tree: &dyn Tree, base: &Path, rules: &Rules, limit: usize, out: &mut BTreeMap<String, String>) -> Result<(), String> {
    use std::io::ErrorKind;
    let unreadable = |what: &Path, error: &std::io::Error| format!("couldn't read {} ({error})", what.display());
    let top = match tree.list(base) {
        Ok(items) => items,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(unreadable(base, &error)),
    };
    let budget = limit.saturating_sub(out.len());
    let mut read = 0usize;
    let mut pending = vec![(base.to_path_buf(), top)];
    while let Some((dir, items)) = pending.last_mut() {
        let Some(item) = items.next() else {
            pending.pop();
            continue;
        };
        let node = match item {
            Ok(node) => node,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(unreadable(dir, &error)),
        };
        read += 1;
        if read > budget {
            return Err(format!("there are too many files in {} to check them (more than {limit})", base.display()));
        }
        let relative = node.path.strip_prefix(base).unwrap_or(&node.path).to_string_lossy().to_lowercase().replace('\\', "/");
        let under = |folder: &str| relative == folder || relative.strip_prefix(folder).is_some_and(|rest| rest.starts_with('/'));
        if rules.skipped.iter().any(|folder| under(folder)) {
            continue;
        }
        let quiet = rules.quiet.iter().find(|(folder, _)| under(folder)).map(|(_, ignored)| *ignored);
        let ignored_file = |path: &Path| {
            quiet.is_some_and(|ignored| path.extension().is_some_and(|extension| ignored.iter().any(|known| extension.eq_ignore_ascii_case(known))))
        };
        let key = node.path.to_string_lossy().to_lowercase();
        match node.kind {
            NodeKind::Link => {
                if quiet.is_none() {
                    out.insert(key, "link".into());
                }
            }
            NodeKind::File(print) => {
                if !ignored_file(&node.path) {
                    out.insert(key, print);
                }
            }
            NodeKind::Dir => match tree.list(&node.path) {
                Ok(inner) => {
                    if quiet.is_none() {
                        out.insert(key, "dir".into());
                    }
                    pending.push((node.path, inner));
                }
                Err(error) if error.kind() == ErrorKind::PermissionDenied => {
                    if quiet.is_none() {
                        out.insert(key, "dir:denied".into());
                    }
                }
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => return Err(unreadable(&node.path, &error)),
            },
        }
    }
    Ok(())
}

/// How long the launcher waits, after the installer has ended, for the programs it started to end too.
pub const SETTLE_LIMIT: Duration = Duration::from_secs(120);
/// How often the launcher looks at the installer and what it started.
pub const WATCH_STEP: Duration = Duration::from_millis(100);
/// In the reason of a refusal when a program the installer started is still running: it may still write, so the answer never says
/// that nothing was kept.
pub const STILL_RUNNING: &str = "still running";

/// How long, after the launcher has ended the job of an installer that hung, it waits for the job to be empty.
pub const STOP_GRACE: Duration = Duration::from_secs(5);

/// An installer started inside a Windows job (#445): the system itself puts every program the installer starts, and every program
/// those start, in the same job, so what the installer began is known without guessing from process numbers.
pub trait Started {
    /// The installer's exit code once it **and every program in the job** have ended; `None` while any is still running.
    fn finished(&mut self) -> Result<Option<i32>, String>;
    /// Whether the installer itself has ended (what it started may not have).
    fn installer_ended(&mut self) -> Result<bool, String>;
    /// Ends the whole job: the installer and every program in it.
    fn end_job(&mut self) -> Result<(), String>;
    /// The programs in the job right now, by file name (`setup.exe`, `helper.exe`), sorted and without duplicates; empty when the
    /// job is empty. This is the PID list of the job (`JobObjectBasicProcessIdList`, #512), not only its process count: right after
    /// the job is ended the count can read as zero while a program of it is still going.
    fn job_processes(&mut self) -> Result<Vec<String>, String>;
    /// Whether the job still counts processes as its own (`ActiveProcesses` of `JOBOBJECT_BASIC_ACCOUNTING_INFORMATION`): a
    /// process can be stopping while the PID list already reads as empty, so an empty list alone is not proof that everything
    /// ended (#512, review).
    fn job_active(&mut self) -> Result<bool, String>;
}

/// Waits for the installer, named `installer`, and everything it started, looking every `step`.
///
/// - The installer may run for at most `longest`; then it has hung, and the whole job is ended (the programs it started are of a hung
///   installer).
/// - Once the installer has ended, what it started may run for at most `settle_limit`; then this is an `Err` that says so. Those programs
///   are **not** stopped: an app the installer leaves open on purpose is a case to refuse, not to kill.
/// - A look at the job that fails is not an answer: the job is ended (nobody can say what is running in it) and the refusal says the
///   programs may be [`STILL_RUNNING`], so no later sentence says that nothing was kept.
///
/// `job_holds_installer` tells whether the installer itself runs inside the job: an elevated
/// installer started through `ShellExecute` runs outside of it, so an empty job after the wait
/// proves nothing about it, and the answer says it may still be running instead of all-clear.
pub fn wait_for_job(
    job: &mut dyn Started,
    installer: &str,
    longest: Duration,
    settle_limit: Duration,
    step: Duration,
    sleep: &dyn Fn(Duration),
    job_holds_installer: bool,
) -> Result<i32, String> {
    let mut waited = Duration::ZERO;
    let mut after_installer: Option<Duration> = None;
    loop {
        let looked = job.finished().and_then(|done| match done {
            Some(code) => Ok(Some(code)),
            None => match after_installer {
                Some(_) => Ok(None),
                None => job.installer_ended().map(|ended| {
                    if ended {
                        after_installer = Some(Duration::ZERO);
                    }
                    None
                }),
            },
        });
        match looked {
            Ok(Some(code)) => return Ok(code),
            Ok(None) => {}
            Err(why) if !job_holds_installer => return Err(elevated_unconfirmed(job, installer, &why)),
            Err(why) => return Err(unseen(job, installer, &why)),
        }
        match after_installer {
            Some(since) if since >= settle_limit && !job_holds_installer => {
                return Err(elevated_unconfirmed(job, installer, "the waiting process did not finish cleanly"));
            }
            Some(since) if since >= settle_limit => {
                // No "taken back" here: waiting removes nothing, and what the install left is taken back (or not) by the caller.
                return Err(format!(
                    "The installer {installer} ended but left the programs it started {STILL_RUNNING} after {} seconds, and what they do next \
                     cannot be checked. They were not stopped.",
                    settle_limit.as_secs()
                ));
            }
            Some(since) => after_installer = Some(since + step),
            None if waited >= longest && !job_holds_installer => {
                return Err(elevated_unconfirmed(job, installer, "the permission request or installer exceeded the time limit"));
            }
            None if waited >= longest => return Err(hung(job, installer, step, sleep)),
            None => {}
        }
        sleep(step);
        waited += step;
    }
}

/// The refusal for a job that cannot be looked at: it is ended, and what is in it is not known to be gone.
/// No "taken back" here either: looking removes nothing, and the caller says what it took back.
fn unseen(job: &mut dyn Started, installer: &str, why: &str) -> String {
    let ended = match job.end_job() {
        Ok(()) => "The launcher ended the job it runs in".to_string(),
        Err(problem) => format!("The launcher could not end the job it runs in ({problem})"),
    };
    format!(
        "The installer {installer} and the programs it started could not be looked at ({why}). {ended}, but cannot tell they are gone: they may be {STILL_RUNNING}."
    )
}

/// The refusal for an installer that did not end in time: its whole job is ended, and the job is looked at for [`STOP_GRACE`] after
/// that, because a job that has just been ended can read as empty while a program of it is still going. Every look in the grace
/// counts, not only the last one: a program seen at any moment, by the PID list of the job, is still running; and a process can
/// be stopping while the list already reads as empty, so the count of the job has to read as ended too (#512, review).
fn hung(job: &mut dyn Started, installer: &str, step: Duration, sleep: &dyn Fn(Duration)) -> String {
    const HALF_AN_HOUR: &str = "did not finish in half an hour, so the launcher ended it and the programs it started";
    if let Err(why) = job.end_job() {
        return format!("The installer {installer} {HALF_AN_HOUR}; it could not (\"{why}\"), so they may be {STILL_RUNNING}.");
    }
    let mut waited = Duration::ZERO;
    // A look that failed during the grace, a program seen in any look, and a job counted as active in any look are never
    // forgotten: the job is not known to be empty whatever the next look says.
    let mut unread: Option<String> = None;
    let mut seen: Vec<String> = Vec::new();
    let mut stopping = false;
    loop {
        match job.job_processes() {
            Err(why) => {
                if unread.is_none() {
                    unread = Some(why);
                }
            }
            Ok(names) => {
                if names.is_empty() {
                    match job.job_active() {
                        Err(why) => {
                            if unread.is_none() {
                                unread = Some(why);
                            }
                        }
                        Ok(active) => {
                            stopping = stopping || active;
                        }
                    }
                } else {
                    seen = names;
                }
            }
        }
        if waited >= STOP_GRACE {
            return match unread {
                Some(why) => format!(
                    "The installer {installer} {HALF_AN_HOUR}; the job could not be looked at after that ({why}), so they may be {STILL_RUNNING}."
                ),
                None if !seen.is_empty() => {
                    format!("The installer {installer} {HALF_AN_HOUR}, and some of them are {STILL_RUNNING} ({}).", seen.join(", "))
                }
                None if stopping => format!(
                    "The installer {installer} {HALF_AN_HOUR}, and some of them may still be {STILL_RUNNING}: the job still counted processes while its list of programs read as empty."
                ),
                None => format!("The installer {installer} {HALF_AN_HOUR}; the job was empty {} seconds later.", STOP_GRACE.as_secs()),
            };
        }
        sleep(step);
        waited += step;
    }
}

fn elevated_unconfirmed(job: &mut dyn Started, installer: &str, why: &str) -> String {
    let stop = match job.end_job() {
        Ok(()) => String::new(),
        Err(error) => format!(" The launcher could not stop its waiting process ({error})."),
    };
    format!(
        "The launcher could not confirm how {installer} ended ({why}). The administrator process may be {STILL_RUNNING} outside the launcher's control. \
         Check Task Manager and Windows Settings, Apps, before trying again.{stop}"
    )
}

#[cfg(any(windows, test))]
fn elevated_exit(report: &str) -> Option<Result<i32, String>> {
    if let Some(code) = report.strip_prefix("start-error ") {
        let code = code.parse::<i32>().ok()?;
        let reason = match code {
            1223 => artcraft_launcher_core::protocol::PERMISSION_DECLINED.into(),
            _ => format!("Windows refused to start the administrator process (Windows error {code})."),
        };
        return Some(Err(reason));
    }
    Some(Ok(report.strip_prefix("exit ")?.parse().ok()?))
}

/// The installer, started in a Windows job: `process-wrap` creates the job, starts the program suspended, assigns it and lets it
/// run, and its child waits for every process in the job. The job never kills on close and never lets a program break away from it.
#[cfg(windows)]
pub struct RealJob(Box<dyn process_wrap::std::ChildWrapper>);

#[cfg(windows)]
impl RealJob {
    /// Starts `command` in a new job.
    pub fn start(command: std::process::Command) -> std::io::Result<Self> {
        use process_wrap::std::{CommandWrap, CreationFlags, JobObject};
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut wrapped = CommandWrap::from(command);
        wrapped.wrap(CreationFlags(CREATE_NO_WINDOW)).wrap(JobObject);
        wrapped.spawn().map(Self)
    }
}

#[cfg(windows)]
impl Started for RealJob {
    fn finished(&mut self) -> Result<Option<i32>, String> {
        self.0.try_wait().map(|status| status.map(|status| status.code().unwrap_or(-1))).map_err(|error| error.to_string())
    }

    fn installer_ended(&mut self) -> Result<bool, String> {
        self.0.inner_mut().try_wait().map(|status| status.is_some()).map_err(|error| error.to_string())
    }

    fn end_job(&mut self) -> Result<(), String> {
        // The job's child ends the whole job, not only the installer's process.
        self.0.start_kill().map_err(|error| error.to_string())
    }

    fn job_active(&mut self) -> Result<bool, String> {
        job_active(self).map_err(|why| format!("couldn't look at the programs the installer started ({why})"))
    }

    fn job_processes(&mut self) -> Result<Vec<String>, String> {
        let mut names: Vec<String> = job_pids(self)
            .map_err(|why| format!("couldn't look at the programs the installer started ({why})"))?
            .iter()
            .map(|pid| process_name(*pid))
            .collect();
        names.sort();
        names.dedup();
        Ok(names)
    }
}

/// The job object the installer's child runs in, downcast from the wrapped child.
#[cfg(windows)]
fn job_handle_of(child: &RealJob) -> Result<&process_wrap::std::JobObjectHandle, String> {
    use process_wrap::std::JobObjectChild;
    use std::any::Any;
    let any: &dyn Any = &*child.0;
    any.downcast_ref::<JobObjectChild>()
        .map(process_wrap::std::JobObjectChild::job_handle)
        .ok_or_else(|| "the installer's job has no job object".to_string())
}

/// The PIDs in the job the installer's child runs in (#512). The list alone is not trusted: right after the job is ended it can
/// read as empty while a program of it is still stopping, so the caller looks at this list for the whole grace and at the
/// count of the job too.
#[cfg(windows)]
fn job_pids(child: &RealJob) -> Result<Vec<u32>, String> {
    job_object_pids(job_handle_of(child)?)
}

/// Whether the job still counts processes as its own: the list can already read as empty while one is still stopping.
#[cfg(windows)]
fn job_active(child: &RealJob) -> Result<bool, String> {
    job_object_active(job_handle_of(child)?)
}

/// The PIDs in `handle`'s job, through `QueryInformationJobObject` with `JobObjectBasicProcessIdList`.
#[cfg(windows)]
#[allow(unsafe_code)]
fn job_object_pids(handle: &process_wrap::std::JobObjectHandle) -> Result<Vec<u32>, String> {
    use std::os::windows::io::{AsHandle, AsRawHandle};
    use windows::Win32::Foundation::ERROR_MORE_DATA;
    use windows::Win32::System::JobObjects::{JobObjectBasicProcessIdList, QueryInformationJobObject};
    use windows::core::WIN32_ERROR;
    // SAFETY: `handle` is borrowed from the installer's own running child, so the job object outlives this call.
    let raw = windows::Win32::Foundation::HANDLE(handle.as_handle().as_raw_handle());
    let mut room: usize = 64;
    // Words of header before the first PID: two `u32` counts, eight bytes on every platform.
    let header_words = 8 / size_of::<usize>();
    loop {
        // `usize` words, so the PID list at byte offset 8 is always aligned for `usize`.
        let mut words = vec![0usize; header_words + room];
        let size = words.len().saturating_mul(size_of::<usize>());
        let mut needed: u32 = 0;
        let size_u32 = u32::try_from(size).map_err(|_| "the job's list of programs is too large to read".to_string())?;
        // SAFETY: `words` is a live writable buffer of `size` bytes, `needed` a live `u32`; the call writes at most `size`
        // bytes and only while it runs.
        let looked = unsafe {
            QueryInformationJobObject(
                Some(raw),
                JobObjectBasicProcessIdList,
                words.as_mut_ptr().cast::<core::ffi::c_void>(),
                size_u32,
                Some(&mut needed),
            )
        };
        match looked {
            Ok(()) => {
                // SAFETY: on success Windows wrote the two header counts at byte offset 0 (4-aligned from a word-aligned
                // base) and at most `room` PIDs from byte offset 8; `listed` is clamped to `room`, so both slices stay
                // inside `words`.
                let header: &[u32] = unsafe { std::slice::from_raw_parts(words.as_ptr().cast::<u32>(), 2) };
                let listed = (header[1] as usize).min(room);
                let pids: &[usize] = unsafe { std::slice::from_raw_parts(words.as_ptr().add(header_words), listed) };
                return Ok(pids.iter().map(|pid| *pid as u32).collect());
            }
            Err(error) if error.code() == WIN32_ERROR(ERROR_MORE_DATA.0).to_hresult() => {
                room = room.saturating_mul(2);
                if room > 8192 {
                    return Err("the job's list of programs is too large to read".to_string());
                }
            }
            Err(error) => return Err(error.to_string()),
        }
    }
}

/// Whether `handle`'s job still counts processes as its own, through `QueryInformationJobObject` with
/// `JobObjectBasicAccountingInformation`.
#[cfg(windows)]
#[allow(unsafe_code)]
fn job_object_active(handle: &process_wrap::std::JobObjectHandle) -> Result<bool, String> {
    use std::os::windows::io::{AsHandle, AsRawHandle};
    use windows::Win32::System::JobObjects::{
        JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JobObjectBasicAccountingInformation, QueryInformationJobObject,
    };
    // SAFETY: `handle` is borrowed from the installer's own running child, so the job object outlives this call.
    let raw = windows::Win32::Foundation::HANDLE(handle.as_handle().as_raw_handle());
    let mut info = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
    let size = u32::try_from(size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>())
        .map_err(|_| "the job's list of programs is too large to read".to_string())?;
    // SAFETY: `info` is a live value of exactly the queried struct type; the call writes it and only while it runs.
    let looked = unsafe {
        QueryInformationJobObject(Some(raw), JobObjectBasicAccountingInformation, &mut info as *mut _ as *mut core::ffi::c_void, size, None)
    };
    match looked {
        Ok(()) => Ok(info.ActiveProcesses > 0),
        Err(error) => Err(error.to_string()),
    }
}

/// The file name of `pid` (`helper.exe`), or `process <pid>` when it cannot be read (a process that is already going or that the
/// account may not open is still listed, by number). Safe wrappers only: the `unsafe` of the system calls stays in `winsafe`.
#[cfg(windows)]
fn process_name(pid: u32) -> String {
    use winsafe::HPROCESS;
    use winsafe::co::{PROCESS, PROCESS_NAME};
    let path =
        HPROCESS::OpenProcess(PROCESS::QUERY_LIMITED_INFORMATION, false, pid).and_then(|open| open.QueryFullProcessImageName(PROCESS_NAME::WIN32));
    match path {
        Ok(path) => {
            std::path::Path::new(&path).file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_else(|| format!("process {pid}"))
        }
        Err(_) => format!("process {pid}"),
    }
}

/// The values of the machine's uninstall keys, from the registry's own reading or a fake that fails in each way.
pub trait Registry {
    /// The subkeys of `HKLM\...\Uninstall` in one view (`"64"` or `"32"`); `None` when the key is not there.
    fn keys(&self, view: &str) -> std::io::Result<Option<Vec<std::io::Result<String>>>>;
    /// The values of one of them, as (name, `Type:bytes in hex`). An error in the list is never left out.
    fn values(&self, view: &str, key: &str) -> std::io::Result<Vec<std::io::Result<(String, String)>>>;
}

/// Every value of every uninstall key, in both views, into `out` by `hklm<view>\key\value`. Every failure is an `Err` with a
/// sentence, except a key that is gone between the listing and the opening (somebody removed it: it is not a write).
pub fn read_registry(registry: &dyn Registry, limit: usize, out: &mut BTreeMap<String, String>) -> Result<(), String> {
    let unreadable = |what: &str, error: &std::io::Error| format!("couldn't read {what} ({error})");
    for view in ["64", "32"] {
        let keys = match registry.keys(view) {
            Ok(Some(keys)) => keys,
            Ok(None) => continue,
            Err(error) => return Err(unreadable("the computer's list of programs", &error)),
        };
        for name in keys {
            let name = name.map_err(|error| unreadable("the computer's list of programs", &error))?;
            let values = match registry.values(view, &name) {
                Ok(values) => values,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(unreadable(&format!("the entry {name} of the computer's list of programs"), &error)),
            };
            for value in values {
                let (value_name, print) =
                    value.map_err(|error| unreadable(&format!("the entry {name} of the computer's list of programs"), &error))?;
                if out.len() >= limit {
                    return Err(format!("there are too many entries in the computer's list of programs to check them (more than {limit})"));
                }
                out.insert(format!("hklm{view}\\{}\\{}", name.to_lowercase(), value_name.to_lowercase()), print);
            }
        }
    }
    Ok(())
}

/// One thing that differs between the machine's areas before and after, in words, and whether it is the account's own to delete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub text: String,
    /// A file or folder the installer created in ProgramData or Public: it belongs to the account that ran the installer.
    pub yours: bool,
}

impl PartialEq<&str> for Change {
    fn eq(&self, other: &&str) -> bool {
        self.text == *other
    }
}

/// Whether `path` is under ProgramData or Public, decided on the real path: the folder right after the drive, not a name that
/// happens to be somewhere inside another folder (`c:\program files\vendor\programdata\x` is Program Files).
fn in_shared_data(path: &str) -> bool {
    let lower = path.to_lowercase().replace('/', "\\");
    let Some((_, rest)) = lower.split_once(":\\") else { return false };
    let mut parts = rest.split('\\');
    match parts.next() {
        Some("programdata") => true,
        Some("users") => parts.next() == Some("public"),
        _ => false,
    }
}

/// What is new or changed in `after` against `before`, in depth: a path that is not in `before`, or whose fingerprint differs.
/// Everything inside a folder that is new is one change (the folder), not one line per file.
fn deep_changes(before: &BTreeMap<String, String>, after: &BTreeMap<String, String>) -> Vec<Change> {
    let mut changes: Vec<Change> = Vec::new();
    let mut new_folders: Vec<&str> = Vec::new();
    for (path, print) in after {
        match before.get(path) {
            Some(was) if was == print => {}
            Some(_) => changes.push(Change { text: format!("{path} changed"), yours: false }),
            None => {
                if new_folders.iter().any(|folder| Path::new(path).starts_with(folder)) {
                    continue;
                }
                if print == "dir" {
                    new_folders.push(path);
                }
                changes.push(Change { text: format!("{path} added"), yours: in_shared_data(path) });
            }
        }
    }
    changes
}

/// At most eight of `texts`, then how many more.
fn shortened(texts: &[&str]) -> String {
    let mut shown: Vec<String> = texts.iter().take(8).map(|text| (*text).to_string()).collect();
    if texts.len() > 8 {
        shown.push(format!("and {} more", texts.len() - 8));
    }
    shown.join(", ")
}

/// The system the install runs on: starts programs and reads the registry. [`RealSystem`] is Windows'; the tests'
/// is a fake that writes what an installer would.
pub trait System {
    /// Whether the launcher itself runs with administrator rights.
    fn elevated(&self) -> bool;
    /// Where Windows Installer is.
    fn msiexec(&self) -> PathBuf;
    /// Runs `program` with the arguments as they are, never asking for elevation, and returns its exit code.
    fn run(&self, program: &Path, args: &[String]) -> Result<i32, String>;
    /// Runs `program` like [`System::run`], but Windows may show its own permission prompt first
    /// (for a manifest with a machine scope): declining it ends with [`artcraft_launcher_core::protocol::PERMISSION_DECLINED`].
    /// The default never prompts, so fakes that do not care keep working.
    fn run_elevated(&self, program: &Path, args: &[String]) -> Result<i32, String> {
        self.run(program, args)
    }
    /// The account's own uninstall entries. A list that cannot be read is an error, never an empty list: an answer that the program is
    /// not listed must mean the list was read.
    fn user_entries(&self) -> Result<Vec<Registered>, String>;
    /// The registration of this MSI product in either machine registry view.
    fn machine_product(&self, code: &str) -> Result<Option<Registered>, String>;
    /// The machine's areas, read the same way: an area that cannot be read is an error.
    fn machine(&self) -> Result<MachineState, String>;
    /// Whether the policy `AlwaysInstallElevated` is on in the machine's or the account's policies: Windows Installer then
    /// runs every package with system rights, whoever starts it.
    fn always_install_elevated(&self) -> bool;
}

/// What the caller sees before an install is final, to refuse it: the record, and the version the program registered.
pub type Accept<'a> = &'a mut dyn FnMut(&Record, Option<&str>) -> Result<(), String>;

/// The package the signed list's automatic check passed for `app` on Windows x64, when `asset` of `release` is that package
/// (the same tag, file and published hash) and no reviewed recipe of the app's own takes this install: the data the generic
/// install runs on. `None` means the install goes the way it always went.
pub fn standard_package(
    app: &CraftApp,
    release: &Release,
    asset: &Asset,
    kind: PackageKind,
    installed: Option<&artcraft_launcher_core::Installed>,
) -> Option<Package> {
    use artcraft_launcher_core::release::{reviewed_windows_msi_repo, reviewed_windows_setup_repo, reviewed_windows_zip_repo};
    if reviewed_windows_msi_repo(app.id).is_some() || reviewed_windows_setup_repo(app.id).is_some() || reviewed_windows_zip_repo(app.id).is_some() {
        return None;
    }
    let platform = Platform { os: Os::Windows, arch: Arch::X64 };
    let stems: Vec<&str> = app.stems().collect();
    let auto = artcraft_launcher_core::auto_check::active();
    if let Some(entry) = artcraft_launcher_core::auto_check::passed_entry(&auto, &stems, platform, release, asset, kind) {
        return Package::from_check(entry);
    }
    // An installed copy follows its author's newer release when that package passes the checks now (#495).
    let target =
        artcraft_launcher_core::live_update::Copy { repo: app.release_repository(), stems: &stems, platform, installed: installed?.version.as_ref() };
    let live = artcraft_launcher_core::live_update::package(&auto, target, release, &[kind]).filter(|live| live.asset == asset)?;
    Package::from_check(&live.entry)
}

/// Whether the launcher's own record of generic installs has `app`: such a copy is removed by [`remove`].
pub fn installed_here(app: &CraftApp, paths: &Paths) -> bool {
    load(paths).contains_key(app.id)
}

/// Registry detection can find a launcher-owned MSI even when it did not provide an executable path.
#[cfg(windows)]
pub(crate) fn owns_machine_product(app: &CraftApp, paths: &Paths, product: Option<&str>) -> bool {
    product.is_some_and(|code| {
        load(paths)
            .get(app.id)
            .is_some_and(|saved| saved.machine_scope && saved.product_code.as_ref().is_some_and(|saved_code| saved_code.eq_ignore_ascii_case(code)))
    })
}

/// What the launcher keeps about one generic install, beside the manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Stored {
    kind: String,
    folder: PathBuf,
    /// The uninstaller program of a setup, inside `folder`.
    uninstaller: Option<PathBuf>,
    /// The product code of an MSI.
    product_code: Option<String>,
    tag: String,
    sha256: String,
    /// Whether the install ran letting Windows ask for permission (a manifest
    /// with a machine scope): the removal asks too.
    #[serde(default)]
    machine_scope: bool,
}

fn sidecar(paths: &Paths) -> PathBuf {
    paths.data.join("windows-generic.json")
}

fn load(paths: &Paths) -> BTreeMap<String, Stored> {
    std::fs::read(sidecar(paths)).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default()
}

fn save(paths: &Paths, all: &BTreeMap<String, Stored>) -> Result<(), String> {
    std::fs::create_dir_all(&paths.data).map_err(|e| e.to_string())?;
    let temporary = sidecar(paths).with_extension("json.part");
    let mut file = std::fs::File::create(&temporary).map_err(|e| e.to_string())?;
    file.write_all(&serde_json::to_vec_pretty(all).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    std::fs::rename(&temporary, sidecar(paths)).map_err(|e| e.to_string())
}

/// The switches of a setup for `folder`. On Windows the folder is first checked for anything that could end the
/// argument early or start another one; elsewhere only the tests run, with folders of their own kind.
fn setup_args(kind: Kind, folder: &str) -> Result<Vec<String>, String> {
    if cfg!(windows) {
        return kind.setup_args(folder).map_err(str::to_string);
    }
    Ok(kind.setup_args_unchecked(folder))
}

fn uninstall_args(kind: Kind, folder: &str) -> Result<Vec<String>, String> {
    if cfg!(windows) {
        return kind.uninstall_args(folder).map_err(str::to_string);
    }
    Ok(kind.uninstall_args_unchecked(folder))
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Nsis => "nsis",
        Kind::Inno => "inno",
        Kind::Msi => "msi",
        Kind::Zip => "zip",
    }
}

fn package_kind(kind: Kind) -> PackageKind {
    match kind {
        Kind::Nsis | Kind::Inno => PackageKind::SetupExe,
        Kind::Msi => PackageKind::Msi,
        Kind::Zip => PackageKind::PortableZip,
    }
}

/// The folder an app of this kind is put in: `<apps>/<id>`. An MSI chooses its own.
pub fn folder_of(app: &CraftApp, paths: &Paths) -> PathBuf {
    paths.apps().join(app.id)
}

fn plain_id(id: &str) -> bool {
    !id.is_empty() && id != "." && id != ".." && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

/// The copy of the package the launcher checked and will run: a folder of its own, left for the startup sweep.
/// Nothing here removes anything: the sweep takes old folders, and only the sweep.
struct Staged {
    dir: PathBuf,
    file: PathBuf,
    /// The checked file, held open for reading and not shared for writing or deleting until the install is over.
    held: Option<std::fs::File>,
}

impl Staged {
    /// Gives the checked file its final name, holds it, and checks its SHA-256 again through the handle that is held:
    /// nothing can write to or replace the file from then on, so the bytes that run are the bytes that were checked.
    fn finalize(&mut self, name: &str, package: &Package) -> Result<PathBuf, String> {
        let target = self.dir.join(name);
        std::fs::rename(&self.file, &target).map_err(|e| e.to_string())?;
        self.file = target.clone();
        let mut held = hold(&target).map_err(|e| format!("couldn't hold the downloaded file ({e})"))?;
        verify_held(&mut held, package)?;
        self.held = Some(held);
        Ok(target)
    }
}

/// Opens `path` for reading only. On Windows nobody else may write to it or delete it while the handle is open
/// (`FILE_SHARE_READ` alone); elsewhere only the tests run.
fn hold(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1);
    }
    options.open(path)
}

/// Reads the whole of `file` again and checks its size and SHA-256 against the entry.
fn verify_held(file: &mut std::fs::File, package: &Package) -> Result<(), String> {
    use std::io::Seek;
    file.seek(std::io::SeekFrom::Start(0)).map_err(|e| e.to_string())?;
    let (mut hash, mut total, mut block) = (Sha256::new(), 0u64, vec![0u8; 1 << 20]);
    loop {
        let read = file.read(&mut block).map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        total += read as u64;
        hash.update(&block[..read]);
    }
    let found: String = hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    if total != package.size || found != package.sha256 {
        return Err("The downloaded file changed after it was checked. It was not run.".into());
    }
    file.seek(std::io::SeekFrom::Start(0)).map_err(|e| e.to_string())?;
    Ok(())
}

impl Drop for Staged {
    /// Closes the held handle and nothing else: the staging folder stays, whatever holds it, for the startup sweep.
    fn drop(&mut self) {
        drop(self.held.take());
    }
}

/// Removes the staging folder `dir` with everything in it. Anything that cannot go (a file a setup left open)
/// stops the removal with an error, so the startup sweep retries the rest instead of leaving half a folder behind.
/// Links are taken by themselves and never followed into another folder: a junction or symlink swapped in on the
/// way is still unlinked, not descended into, because every folder is re-checked here and not only at the gate.
fn remove_staged_dir(dir: &Path) -> std::io::Result<()> {
    if !is_real_folder(dir) {
        return remove_staged_link(dir);
    }
    for child in std::fs::read_dir(dir)? {
        let child = child?;
        let path = child.path();
        if child.file_type()?.is_dir() {
            remove_staged_dir(&path)?;
        } else {
            std::fs::remove_file(&path)?;
        }
    }
    std::fs::remove_dir(dir)
}

/// Opens `path` for reading with no sharing: on Windows nobody else may have it open in any way, so a setup
/// still running from it (its image, a file it holds) refuses this and the folder stays. Reading only means a
/// read-only file opens fine and never blocks its folder.
fn exclusive_open(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        // share_mode(0) refuses while anyone else has the file open, whatever sharing they asked for.
        use std::os::windows::fs::OpenOptionsExt;
        std::fs::OpenOptions::new().read(true).share_mode(0).open(path).map(drop)
    }
    #[cfg(all(unix, not(windows)))]
    {
        // The launcher's setups run on Windows only; here an exclusive lock stands in for "in use", so the tests
        // exercise the same gate with real calls: a file locked this way refuses it like a running setup's file
        // refuses it on Windows.
        let file = std::fs::OpenOptions::new().read(true).open(path)?;
        rustix::fs::flock(&file, rustix::fs::FlockOperation::NonBlockingLockExclusive).map_err(std::io::Error::from)?;
        Ok(())
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "the exclusive open is not supported here"))
    }
}

/// Whether a setup may still be running from `dir`: every plain file in it, at any depth, must open for reading
/// with no sharing, and no entry may be a link. A single file that refuses the read-only exclusive open for any
/// reason (in use, locked, unreadable, gone under us), an entry that cannot be read, or a reparse point anywhere —
/// a symlink, a junction, anything the directory entry reports as a link, even on a file — counts the whole folder
/// as in use: it is left for the next startup, never touched. A merely read-only file opens fine and never blocks.
/// Links are never opened nor followed.
fn folder_in_use(dir: &Path) -> bool {
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let items = match std::fs::read_dir(&current) {
            Ok(items) => items,
            Err(_) => return true,
        };
        for item in items {
            let item = match item {
                Ok(item) => item,
                Err(_) => return true,
            };
            let kind = match item.file_type() {
                Ok(kind) => kind,
                Err(_) => return true,
            };
            if kind.is_symlink() || (kind.is_dir() && !is_real_folder(&item.path())) {
                return true;
            }
            if kind.is_dir() {
                stack.push(item.path());
            } else if kind.is_file() && exclusive_open(&item.path()).is_err() {
                return true;
            }
        }
    }
    false
}

/// Takes back one link without following it: a symlink, junction or special file goes by itself and its target is
/// never touched. Junctions report as directories but delete as files (verified live in the VM: removing one as a
/// directory fails and strands the folder with everything after it); `remove_file` unlinks without touching the
/// target. `Err` when even that fails: the folder stays for the next startup.
fn remove_staged_link(path: &Path) -> std::io::Result<()> {
    std::fs::remove_file(path)
}

/// A folder of a previous setup is taken only when it is older than this: setups of today, however dead they
/// look, stay for a later startup.
const STALE_STAGING_AGE: Duration = Duration::from_secs(24 * 3600);

/// How long ago `dir` was changed. `None` when it cannot be told: the folder is then not old.
fn staging_age(dir: &Path) -> Option<Duration> {
    let modified = std::fs::metadata(dir).and_then(|meta| meta.modified()).ok()?;
    std::time::SystemTime::now().duration_since(modified).ok()
}

/// The exact folder `name` names inside `staging`, or `None` when it is not one: `name` must be a single plain name
/// (never `..` or a path), and the resolved folder must be the direct child of the resolved `staging` with that same
/// name, a real folder and not a link. Resolving both sides first sees through `..` and through a junction or link
/// on any ancestor, and through one in place of the entry itself.
fn staging_target(staging_canon: &Path, staging: &Path, name: &std::ffi::OsStr) -> Option<PathBuf> {
    let mut parts = std::path::Path::new(name).components();
    if !matches!(parts.next(), Some(Component::Normal(_))) || parts.next().is_some() {
        return None;
    }
    let target = canonical(&staging.join(name))?;
    if target.parent() != Some(staging_canon) || target.file_name() != Some(name) {
        return None;
    }
    if !is_real_folder(&target) {
        return None;
    }
    Some(target)
}

/// The canonical staging folder for `cache`, or `None` when `cache` is not the launcher's own: the cache must be
/// absolute, and the staging folder must resolve to exactly its `staging` child. A cache that resolves elsewhere
/// (relative to wherever the process runs, or pointing at another folder) is never swept.
fn staging_root(cache: &Path) -> Option<(PathBuf, PathBuf)> {
    let staging = cache.join("staging");
    if !staging.is_absolute() {
        return None;
    }
    let (cache_canon, staging_canon) = (canonical(cache)?, canonical(&staging)?);
    if staging_canon != cache_canon.join("staging") {
        return None;
    }
    Some((cache_canon, staging_canon))
}

/// Removes the folders of previous setups (`generic-*`) left in the launcher's own staging folder, for example when
/// a folder could not be removed because a file was still open. Only folders older than a day go: today's folders
/// stay whatever they hold, because a setup started hours ago may still be running. Past that age a folder a setup
/// may still be running from is never touched either: every file in it must open with no sharing, or the folder
/// stays for the next startup. So does anything that cannot be read, resolved, or removed: the sweep retries it
/// instead of leaving half a folder behind.
pub fn sweep_staging(paths: &Paths) {
    let staging = paths.cache.join("staging");
    let Some((_, staging_canon)) = staging_root(&paths.cache) else {
        log::warn!("the staging folder is not the launcher's own ({})", staging.display());
        return;
    };
    if !is_real_folder(&staging) {
        return;
    }
    let items = match std::fs::read_dir(&staging) {
        Ok(items) => items,
        Err(error) => {
            log::warn!("couldn't read {} ({error})", staging.display());
            return;
        }
    };
    for item in items {
        let item = match item {
            Ok(item) => item,
            Err(error) => {
                log::warn!("couldn't read an entry of {} ({error})", staging.display());
                continue;
            }
        };
        let name = item.file_name();
        if !name.to_string_lossy().starts_with("generic-") {
            continue;
        }
        let Some(target) = staging_target(&staging_canon, &staging, &name) else {
            continue;
        };
        // Only yesterday's folders go: a setup that started hours ago may still be running, and the
        // in-use check below is its second guard, not a reason to touch anything fresh.
        if staging_age(&target).is_none_or(|age| age <= STALE_STAGING_AGE) {
            continue;
        }
        if folder_in_use(&target) {
            continue;
        }
        if !is_real_folder(&staging) {
            continue;
        }
        if let Err(error) = remove_staged_dir(&target) {
            log::warn!("couldn't remove {} ({error}); it will be removed at the next startup", target.display());
        }
    }
}

/// Copies `file` into a folder of the launcher's own while hashing it, so the bytes that were checked are the bytes
/// that run (CWE-367). Refused when it is a link, is not the size the list says, or hashes to anything else.
fn stage(file: &Path, package: &Package, paths: &Paths, id: &str) -> Result<Staged, String> {
    let meta = std::fs::symlink_metadata(file).map_err(|e| format!("couldn't read the downloaded file ({e})"))?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err("The downloaded file is not a plain file. It was not run.".into());
    }
    if meta.len() != package.size || meta.len() > MAX_PACKAGE_BYTES {
        return Err(format!("The downloaded file is {} bytes and the list says {}. It was not run.", meta.len(), package.size));
    }
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e| e.to_string())?.as_nanos();
    let dir = paths.cache.join("staging").join(format!("generic-{id}-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(dir.parent().ok_or("no staging folder")?).map_err(|e| e.to_string())?;
    std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
    let staged = Staged { file: dir.join("package.bin"), dir, held: None };
    let mut input = std::fs::File::open(file).map_err(|e| format!("couldn't read the downloaded file ({e})"))?;
    let mut output = std::fs::OpenOptions::new().write(true).create_new(true).open(&staged.file).map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    let mut block = vec![0u8; 1 << 20];
    let mut copied = 0u64;
    loop {
        let read = input.read(&mut block).map_err(|e| e.to_string())?;
        if read == 0 {
            break;
        }
        copied += read as u64;
        if copied > package.size {
            return Err("The downloaded file grew while it was read. It was not run.".into());
        }
        hash.update(&block[..read]);
        output.write_all(&block[..read]).map_err(|e| e.to_string())?;
    }
    output.sync_all().map_err(|e| e.to_string())?;
    let found: String = hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    if copied != package.size || found != package.sha256 {
        return Err("The downloaded file does not match the checksum in the list. It was not run.".into());
    }
    Ok(staged)
}

/// Whether `path` is inside `folder`, comparing as Windows does (case does not matter) and refusing any `..`.
fn inside(folder: &Path, path: &Path) -> bool {
    let lower = |p: &Path| -> Option<Vec<String>> {
        p.components()
            .map(|part| match part {
                Component::ParentDir | Component::CurDir => None,
                other => Some(other.as_os_str().to_string_lossy().to_lowercase()),
            })
            .collect()
    };
    match (lower(folder), lower(path)) {
        (Some(base), Some(target)) => target.len() > base.len() && target[..base.len()] == base[..],
        _ => false,
    }
}

fn is_plain_file(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file() && !meta.file_type().is_symlink() && !crate::portable::linked(&meta))
}

/// A folder that is a real folder, not a link, a junction or any other reparse point.
fn is_real_folder(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir() && !crate::portable::linked(&meta))
}

fn canonical(path: &Path) -> Option<PathBuf> {
    #[cfg(windows)]
    return dunce::canonicalize(path).ok();
    #[cfg(not(windows))]
    return std::fs::canonicalize(path).ok();
}

/// The real path of `path` when it is a plain file inside `folder` in fact and not only in words: every folder from
/// `folder` down to the file is a real folder (no link, no junction), the file is not a link, and the path Windows
/// resolves for it (`GetFinalPathNameByHandle`, which `canonicalize` is) is inside the resolved `folder`.
fn resolved_inside(folder: &Path, path: &Path) -> Option<PathBuf> {
    if !inside(folder, path) || !is_plain_file(path) || !is_real_folder(folder) {
        return None;
    }
    let parts: Vec<Component<'_>> = path.components().collect();
    let depth = folder.components().count();
    let mut here = folder.to_path_buf();
    for part in &parts[depth..parts.len() - 1] {
        here.push(part);
        if !is_real_folder(&here) {
            return None;
        }
    }
    let real = canonical(path)?;
    inside(&canonical(folder)?, &real).then_some(real)
}

/// The value of a read that must have worked before anything runs: an error says the read failed and that nothing was run.
fn readable<T>(read: Result<T, String>) -> Result<T, String> {
    read.map_err(|why| format!("{why}. It was not run."))
}

/// Whether `folder` holds anything. A folder that is not there is empty; one that cannot be read is an error, never "empty": the
/// answer "nothing is left" must mean the folder was read.
fn folder_has_files(folder: &Path) -> Result<bool, String> {
    match std::fs::read_dir(folder) {
        Ok(mut files) => match files.next() {
            None => Ok(false),
            Some(Ok(_)) => Ok(true),
            Some(Err(error)) => Err(format!("couldn't read {} ({error})", folder.display())),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("couldn't read {} ({error})", folder.display())),
    }
}

fn machine_changes(before: &MachineState, after: &MachineState) -> Vec<Change> {
    let keys = after
        .uninstall_keys
        .difference(&before.uninstall_keys)
        .map(|key| Change { text: format!("the machine's list of programs: {key}"), yours: false });
    let folders =
        after.folders.difference(&before.folders).map(|folder| Change { text: format!("the folder {folder}"), yours: in_shared_data(folder) });
    let mut changes: Vec<Change> = keys.chain(folders).collect();
    // What the first-level names already said is not said twice: a new top-level folder comes with its own contents.
    let said: Vec<&str> = after.folders.difference(&before.folders).map(String::as_str).collect();
    let after_deep: BTreeMap<String, String> = after
        .details
        .iter()
        .filter(|(path, _)| !said.iter().any(|folder| Path::new(path.as_str()).starts_with(folder)))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    changes.extend(deep_changes(&before.details, &after_deep));
    changes
}

fn machine_refusal(app: &CraftApp, changes: &[Change]) -> String {
    let texts: Vec<&str> = changes.iter().map(|change| change.text.as_str()).collect();
    format!("{}'s installer wrote for the whole computer ({}), which the launcher does not do.", app.name, shortened(&texts))
}

/// What the setup left in the machine's own areas once everything the launcher can take back is taken back: the changes still
/// there against `before`. The launcher takes back its own folder, the account's entries and an MSI's own product, never these.
fn left_on_the_computer(system: &dyn System, before: &MachineState) -> Result<Vec<Change>, String> {
    system.machine().map(|now| machine_changes(before, &now))
}

/// The sentence for what stays on the computer, where it is and how it comes off, decided on each real path: what the installer created
/// in ProgramData or Public belongs to the account that ran it, and is deleted by its owner (nothing is said about "outside your
/// account" for it); Program Files, the machine's registry and anything that was already there and changed need administrator rights.
fn left_on_the_computer_sentence(left: &[Change]) -> String {
    let yours: Vec<&str> = left.iter().filter(|change| change.yours).map(|change| change.text.as_str()).collect();
    let others: Vec<&str> = left.iter().filter(|change| !change.yours).map(|change| change.text.as_str()).collect();
    let mut told = String::new();
    if !yours.is_empty() {
        told.push_str(&format!(
            " It left files in ProgramData or Public that belong to your account: {}. The launcher does not remove them: delete them yourself in File Explorer (type the path in the address bar).",
            shortened(&yours)
        ));
    }
    if !others.is_empty() {
        told.push_str(&format!(
            " It also changed the computer itself, outside your account: {}. The launcher cannot remove or put that back, and neither can you without administrator rights: ask whoever looks after this computer.",
            shortened(&others)
        ));
    }
    told
}

/// The uninstall entries that appeared during a run.
fn appeared(before: &BTreeSet<String>, system: &dyn System) -> Result<Vec<Registered>, String> {
    Ok(system.user_entries()?.into_iter().filter(|entry| !before.contains(&entry.key)).collect())
}

/// The entry that belongs to the copy in `folder`: the one whose location, uninstaller or icon is inside it.
fn entry_for<'a>(entries: &'a [Registered], folder: &Path) -> Option<&'a Registered> {
    let here = |text: &str| -> bool {
        let text = text.trim();
        let location = Path::new(text.trim_matches('"'));
        !text.is_empty()
            && (location == folder
                || inside(folder, location)
                || generic::uninstall_program(text).is_some_and(|program| inside(folder, Path::new(&program)))
                || icon_path(text).is_some_and(|icon| inside(folder, &icon)))
    };
    entries.iter().find(|entry| {
        here(&entry.install_location) || here(&entry.uninstall_string) || here(&entry.quiet_uninstall_string) || here(&entry.display_icon)
    })
}

/// The file a `DisplayIcon` value names (`"C:\a\b.exe",0` or `C:\a\b.exe`).
fn icon_path(value: &str) -> Option<PathBuf> {
    let text = value.trim();
    let path = if let Some(rest) = text.strip_prefix('"') {
        rest.split('"').next()?.to_string()
    } else {
        text.rsplit_once(',').map_or(text, |(path, _)| path).to_string()
    };
    (!path.is_empty()).then(|| PathBuf::from(path))
}

/// The uninstaller of a setup inside `folder`: the one the entry names when it is a plain file there, else the only
/// program in the folder's root named like an uninstaller.
fn find_uninstaller(folder: &Path, entry: Option<&Registered>) -> Option<PathBuf> {
    if let Some(entry) = entry {
        for text in [&entry.quiet_uninstall_string, &entry.uninstall_string] {
            if let Some(program) = generic::uninstall_program(text).map(PathBuf::from).filter(|program| resolved_inside(folder, program).is_some()) {
                return Some(program);
            }
        }
    }
    let mut named: Vec<PathBuf> = std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .map(|item| item.path())
        .filter(|path| {
            let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            name.ends_with(".exe") && (name.starts_with("unins") || name.starts_with("uninstall")) && resolved_inside(folder, path).is_some()
        })
        .collect();
    named.sort();
    (named.len() == 1).then(|| named.remove(0))
}

/// The program to record for a setup: the icon the entry names, else the only program in the root of the folder
/// that is not an uninstaller; the folder itself when there is none to name.
fn main_program(folder: &Path, entry: Option<&Registered>, uninstaller: Option<&Path>) -> PathBuf {
    let ours = |path: &Path| {
        path.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) && inside(folder, path) && is_plain_file(path) && Some(path) != uninstaller
    };
    if let Some(icon) = entry.and_then(|entry| icon_path(&entry.display_icon)).filter(|icon| ours(icon)) {
        return icon;
    }
    let mut programs: Vec<PathBuf> =
        std::fs::read_dir(folder).ok().into_iter().flatten().flatten().map(|item| item.path()).filter(|path| ours(path)).collect();
    programs.sort();
    if programs.len() == 1 { programs.remove(0) } else { folder.to_path_buf() }
}

fn version_of(entry: Option<&Registered>, package: &Package) -> String {
    match entry.map(|entry| entry.display_version.trim()).filter(|version| !version.is_empty()) {
        Some(version) => version.to_string(),
        None => package.tag.trim().trim_start_matches(['v', 'V']).to_string(),
    }
}

/// Installs the package of the signed list for the account of the person running the launcher.
///
/// `file` is the downloaded file; it is copied while its SHA-256 is checked, and the copy is what runs. `previous` is
/// the record of the copy this replaces, if any. `accept` sees the record (and the version the program registered)
/// before it is final and may refuse it, which takes the install back out again.
pub fn install(
    app: &CraftApp,
    package: &Package,
    file: &Path,
    paths: &Paths,
    system: &dyn System,
    previous: Option<&Record>,
    accept: Accept<'_>,
) -> Result<Record, String> {
    if !plain_id(app.id) {
        return Err(format!("{} has no name the launcher can use for a folder.", app.name));
    }
    package.check()?;
    if system.elevated() {
        return Err(format!(
            "The launcher is running with administrator rights, so a setup program would too and install for the whole computer. Run the launcher as a normal user to install {}.",
            app.name
        ));
    }
    let mut staged = stage(file, package, paths, app.id)?;
    let identified = std::fs::File::open(&staged.file).and_then(generic::identify).map_err(|e| format!("couldn't read the downloaded file ({e})"))?;
    let kind = identified.kind.map_err(|problem| problem.sentence().to_string())?;
    package.agrees_with(kind)?;
    // A manifest with a machine scope says so on the card before the click, and Windows itself asks for
    // permission when the setup needs it: a setup that asks is run, not refused.
    if !package.machine_scope
        && let Some(refusal) = identified.elevation_refusal(app.name)
    {
        return Err(refusal);
    }
    // Per-user MSI installs replace the old product by its code. Machine-scope updates let
    // Windows Installer handle the upgrade so declining the prompt leaves the old copy intact.
    let previous = match previous {
        Some(record) if kind == Kind::Msi && record.kind == PackageKind::Msi && !package.machine_scope => {
            if load(paths).get(app.id).is_some_and(|saved| saved.machine_scope) {
                return Err("The existing copy was installed for the whole computer. Remove it before installing a per-user package.".into());
            }
            remove(app, record, paths, system)?;
            None
        }
        other => other,
    };
    let stored = load(paths);
    if let Some(record) = previous {
        let same = stored.get(app.id).is_some_and(|saved| saved.kind == kind_name(kind));
        if record.kind != package_kind(kind) || !same {
            return Err(format!("{} was not installed by this kind of package, so the launcher does not put another over it.", app.name));
        }
    } else if stored.contains_key(app.id) {
        return Err(format!("{} is already installed by the launcher. Remove it first.", app.name));
    }
    match kind {
        Kind::Nsis | Kind::Inno => install_setup(app, package, kind, &mut staged, paths, system, previous, accept),
        Kind::Msi => {
            let previous = previous.and_then(|_| stored.get(app.id));
            install_msi(app, package, &mut staged, paths, system, previous, accept)
        }
        Kind::Zip => install_zip(app, package, &mut staged, paths, previous, accept),
    }
}

fn record_of(package: &Package, entry: Option<&Registered>, kind: Kind, path: PathBuf, dirs: Vec<PathBuf>, files: Vec<PathBuf>) -> Record {
    Record { version: version_of(entry, package), kind: package_kind(kind), path, installed_at: crate::now(), files, needs_root: false, dirs }
}

fn remember(paths: &Paths, app: &CraftApp, stored: Stored) -> Result<(), String> {
    let mut all = load(paths);
    all.insert(app.id.to_string(), stored);
    save(paths, &all)
}

#[allow(clippy::too_many_arguments)]
fn install_setup(
    app: &CraftApp,
    package: &Package,
    kind: Kind,
    staged: &mut Staged,
    paths: &Paths,
    system: &dyn System,
    previous: Option<&Record>,
    accept: Accept<'_>,
) -> Result<Record, String> {
    let folder = folder_of(app, paths);
    let text = folder.to_str().ok_or("The installation folder cannot be used by a setup program.")?;
    let args = setup_args(kind, text)?;
    let existed = folder_has_files(&folder).map_err(|why| format!("{why}. It was not run."))?;
    if existed && previous.is_none() {
        return Err(format!("{} is already there and the launcher did not put it there. Remove it first.", folder.display()));
    }
    std::fs::create_dir_all(paths.apps()).map_err(|e| e.to_string())?;
    let setup = staged.finalize(kind.staged_name(), package)?;
    let before: BTreeSet<String> = readable(system.user_entries())?.into_iter().map(|entry| entry.key).collect();
    let before_machine = readable(system.machine())?;
    let outcome = if package.machine_scope { system.run_elevated(&setup, &args) } else { system.run(&setup, &args) };
    if package.machine_scope
        && let Err(why) = outcome
    {
        return Err(why);
    }
    // What the run did to the lists is read again; a list that cannot be read now leaves what the setup did unknown, and nothing
    // may then be said to be gone.
    let mut unknown: Vec<String> = Vec::new();
    let entries = appeared(&before, system).unwrap_or_else(|why| {
        unknown.push(why);
        Vec::new()
    });
    let changes = match system.machine() {
        Ok(after) => machine_changes(&before_machine, &after),
        Err(why) => {
            unknown.push(why);
            Vec::new()
        }
    };
    let entry = entry_for(&entries, &folder);
    let fresh = previous.is_none();
    let failed = match outcome {
        Err(error) => Some(error),
        Ok(0) => None,
        Ok(code) if package.machine_scope => Some(format!("The {} installer stopped with code {code} after it started.", kind.label())),
        Ok(code) => Some(format!(
            "The {} installer stopped with code {code}. It runs without administrator rights; if it needs them, it cannot be installed here.",
            kind.label()
        )),
    };
    // What a setup that went wrong may have written (files, and an entry in the account's list of programs, whatever code it
    // ended with) is taken back by its own uninstaller; the folder, which the launcher alone gave it, is the last resort. The
    // answer says "Nothing was kept" only when that is what was checked afterwards: no files left, no entry still listed.
    let back_out = |why: String| -> String {
        if !fresh {
            return format!("{why} The copy that was there may be unusable: remove it and install again.");
        }
        // Each thing looked at afterwards is either read or not: what cannot be read is said so, and then nothing is "kept"
        // or "gone" on the launcher's word.
        let mut unchecked = unknown.clone();
        let wrote = folder_has_files(&folder);
        let taken = match &wrote {
            Ok(false) => Ok(()),
            Ok(true) | Err(_) => take_back_setup(kind, &folder, entry, package.machine_scope, system),
        };
        if package.machine_scope
            && let Err(problem) = &taken
            && problem.contains(STILL_RUNNING)
        {
            return format!("{why} {problem}");
        }
        let listed: Vec<String> = match system.user_entries() {
            Ok(now) => now
                .into_iter()
                .filter(|now| entries.iter().any(|new| new.key == now.key))
                .map(|now| if now.display_name.is_empty() { now.key } else { now.display_name })
                .collect(),
            Err(why) => {
                unchecked.push(why);
                Vec::new()
            }
        };
        let left = folder_has_files(&folder).unwrap_or_else(|why| {
            unchecked.push(why);
            false
        });
        let outside = left_on_the_computer(system, &before_machine).unwrap_or_else(|why| {
            unchecked.push(why);
            Vec::new()
        });
        // A program the installer left running may still write after this is read: then nothing is said to be kept or gone.
        let may_write_later = why.contains(STILL_RUNNING);
        let mut told = why;
        if may_write_later {
            told.push_str(&format!(
                " The program it left may still write to this computer: end it in Task Manager, then check {} and Windows Settings, Apps.",
                folder.display()
            ));
        }
        if let Err(problem) = &taken {
            told.push_str(&format!(" The uninstaller could not take it back ({problem})."));
        }
        if !outside.is_empty() {
            told.push_str(&left_on_the_computer_sentence(&outside));
        }
        if left {
            told.push_str(&format!(" It wrote files the launcher could not take back: remove {}.", folder.display()));
        }
        if !listed.is_empty() {
            told.push_str(&format!(" It is still in your list of programs ({}): remove it in Windows Settings, Apps.", listed.join(", ")));
        }
        for why in &unchecked {
            told.push_str(&format!(" The launcher could not check what is left: {why}. Check {} and Windows Settings, Apps.", folder.display()));
        }
        // The folder the launcher made for this install goes once nothing is left in it, whatever else stays elsewhere: an empty folder
        // would make the next install say that it is occupied. (`remove_dir` takes only an empty folder.)
        if !left {
            let _ = std::fs::remove_dir(&folder);
        }
        if taken.is_ok() && !left && listed.is_empty() && unchecked.is_empty() && outside.is_empty() && !may_write_later {
            if package.machine_scope {
                told.push_str(" The checked locations are clear. The launcher cannot check work delegated to other administrator processes.");
            } else {
                told.push_str(" Nothing was kept.");
            }
        }
        told
    };
    if let Some(reason) = failed {
        return Err(back_out(reason));
    }
    if !unknown.is_empty() {
        return Err(back_out(format!(
            "The launcher could not read what the setup did to your list of programs and the computer's ({}).",
            unknown.join("; ")
        )));
    }
    if !changes.is_empty() {
        return Err(back_out(machine_refusal(app, &changes)));
    }
    let uninstaller = find_uninstaller(&folder, entry);
    if uninstaller.is_none() {
        return Err(back_out(format!("{}'s installer left no uninstaller the launcher can run, so it could not be removed later.", app.name)));
    }
    let main = main_program(&folder, entry, uninstaller.as_deref());
    let dirs = match previous {
        Some(record) => record.dirs.clone(),
        None => vec![folder.clone()],
    };
    let record = record_of(package, entry, kind, main, dirs, Vec::new());
    let version = entry.map(|entry| entry.display_version.as_str()).filter(|version| !version.trim().is_empty());
    if let Err(refused) = accept(&record, version) {
        return Err(back_out(refused));
    }
    let saved = remember(
        paths,
        app,
        Stored {
            kind: kind_name(kind).into(),
            folder: folder.clone(),
            uninstaller,
            product_code: None,
            tag: package.tag.clone(),
            sha256: package.sha256.clone(),
            machine_scope: package.machine_scope,
        },
    );
    if let Err(why) = saved {
        return Err(back_out(format!("The launcher could not save a record of the install ({why}).")));
    }
    Ok(record)
}

/// Runs the uninstaller of a setup that is in `folder` and waits until its program is gone. `Err` says what stayed.
fn take_back_setup(kind: Kind, folder: &Path, entry: Option<&Registered>, machine_scope: bool, system: &dyn System) -> Result<(), String> {
    let uninstaller = find_uninstaller(folder, entry).ok_or_else(|| format!("There is no uninstaller in {}.", folder.display()))?;
    uninstall_with(kind, folder, &uninstaller, None, machine_scope, system)
}

/// Runs `uninstaller` (which must really be a plain file inside `folder`, whatever links its path goes through) and
/// waits for it. It says the app is gone only when it is: `program`, if there is one to look for, and the Inno
/// uninstaller's own file (which an Inno uninstaller deletes last, from a copy of itself) must both have disappeared
/// within [`SETTLE`]; otherwise the answer is an error that says what is still there.
fn uninstall_with(
    kind: Kind,
    folder: &Path,
    uninstaller: &Path,
    program: Option<&Path>,
    machine_scope: bool,
    system: &dyn System,
) -> Result<(), String> {
    let Some(real) = resolved_inside(folder, uninstaller) else {
        return Err(format!(
            "The uninstaller is not a plain file inside {}, so the launcher did not run it. Remove the app from Windows Settings, Apps.",
            folder.display()
        ));
    };
    let home = real.parent().and_then(Path::to_str).ok_or("The uninstaller's folder cannot be used.")?;
    let args = uninstall_args(kind, home)?;
    let code = if machine_scope { system.run_elevated(&real, &args)? } else { system.run(&real, &args)? };
    if code != 0 && machine_scope {
        return Err(format!(
            "The uninstaller stopped with code {code}. The launcher could not confirm what was removed. Check Windows Settings, Apps."
        ));
    }
    if code != 0 {
        return Err(format!("The uninstaller stopped with code {code}. The app was not removed."));
    }
    let started = Instant::now();
    let gone = || (kind == Kind::Nsis || !real.exists()) && program.is_none_or(|program| !program.exists());
    while !gone() && started.elapsed() < SETTLE {
        std::thread::sleep(Duration::from_millis(250));
    }
    // An NSIS uninstaller run in place (`_?=`) cannot delete itself: that last file is the launcher's to take.
    if kind == Kind::Nsis && is_plain_file(&real) {
        let _ = std::fs::remove_file(&real);
    }
    if let Some(program) = program.filter(|program| program.exists()) {
        return Err(format!("The uninstaller finished but {} is still in {}. The app was not removed.", program.display(), folder.display()));
    }
    if kind == Kind::Inno && real.exists() {
        return Err(format!(
            "The Inno Setup uninstaller did not finish within {} seconds, so the app may be only partly removed. Check {} and Windows Settings, Apps.",
            SETTLE.as_secs(),
            folder.display()
        ));
    }
    Ok(())
}

fn install_msi(
    app: &CraftApp,
    package: &Package,
    staged: &mut Staged,
    paths: &Paths,
    system: &dyn System,
    previous: Option<&Stored>,
    accept: Accept<'_>,
) -> Result<Record, String> {
    let msi = staged.finalize(Kind::Msi.staged_name(), package)?;
    // The product this package installs, from the package itself: the only product the launcher ever takes back.
    let code =
        std::fs::File::open(&msi).map_err(|e| e.to_string()).and_then(generic::msi_package_code).map_err(|why| format!("{why} It was not run."))?;
    // The verified MSI must agree with the scope the catalog showed before the click.
    let per_machine =
        std::fs::File::open(&msi).map_err(|e| e.to_string()).and_then(generic::msi_is_per_machine).map_err(|why| format!("{why} It was not run."))?;
    if per_machine && !package.machine_scope {
        return Err(format!(
            "{}'s package installs for the whole computer, even when started from your account. The launcher installs only for your own account, so it did not run it.",
            app.name
        ));
    }
    if package.machine_scope {
        if !per_machine {
            return Err("The MSI does not declare a machine installation. It was not run.".into());
        }
        let msi_text = msi.to_str().ok_or("The package's folder cannot be used.")?;
        let old_code = previous
            .map(|record| {
                record
                    .product_code
                    .as_deref()
                    .filter(|_| record.machine_scope)
                    .ok_or("The launcher cannot update this copy as a machine installation. Remove it first.")
            })
            .transpose()?;
        return install_machine_msi(app, package, paths, system, accept, MachineMsi { code: &code, old_code, path: msi_text });
    }
    let log = staged.dir.join("package.log");
    let (msi_text, log_text) =
        (msi.to_str().ok_or("The package's folder cannot be used.")?, log.to_str().ok_or("The package's folder cannot be used.")?);
    if msi_text.contains('"') || log_text.contains('"') {
        return Err("The package's folder has a character Windows Installer cannot take on its command line.".into());
    }
    let has_code = |keys: &BTreeSet<String>| keys.iter().any(|key| key.eq_ignore_ascii_case(&code));
    let before: BTreeSet<String> = readable(system.user_entries())?.into_iter().map(|entry| entry.key).collect();
    let before_machine = readable(system.machine())?;
    if has_code(&before) || has_code(&before_machine.uninstall_keys) {
        return Err(format!("{} is already installed (it is in the list of programs). The launcher does not install over it.", app.name));
    }
    if system.always_install_elevated() {
        return Err(format!(
            "This computer is set to install every Windows Installer package with administrator rights (the AlwaysInstallElevated policy), so {}'s package would install for the whole computer even from your account. The launcher installs only for your own account, so it did not run it.",
            app.name
        ));
    }
    let args = generic::msi_install_args(&format!("\"{msi_text}\""), &format!("\"{log_text}\""));
    let outcome = system.run(&system.msiexec(), &args);
    let mut unknown: Vec<String> = Vec::new();
    let entries = appeared(&before, system).unwrap_or_else(|why| {
        unknown.push(why);
        Vec::new()
    });
    let changes = match system.machine() {
        Ok(after) => machine_changes(&before_machine, &after),
        Err(why) => {
            unknown.push(why);
            Vec::new()
        }
    };
    let entry = entries.iter().find(|entry| entry.key.eq_ignore_ascii_case(&code));
    // Takes back what this package installed, by its own product code and no other, run as the user: the account's own
    // registration and the machine's too, which a package that lets a normal user install it can still make (the Windows
    // Installer service writes it, not the launcher). It is always tried after a run that did not end well, because a
    // failed run is not known to have left nothing: `msiexec /x` answers 1605 ("not installed") when that is so, and only
    // then, or after a removal, is "Nothing was kept" said. A removal that fails or cannot start is told as that.
    let back_out = |why: String| -> String {
        match remove_msi_if_present(&code, system) {
            // The product is gone; what the install did to the lists could not be read, and that is said instead of "kept nothing".
            Ok(()) if !unknown.is_empty() => format!(
                "{why} The package was taken out, but the launcher could not read your list of programs and the computer's ({}), so it cannot tell if the installer wrote anything else: check Windows Settings, Apps.",
                unknown.join("; ")
            ),
            Ok(()) => match left_on_the_computer(system, &before_machine) {
                Ok(left) if left.is_empty() && why.contains(STILL_RUNNING) => format!(
                    "{why} The package was taken out, but the program it left may still write to this computer: end it in Task Manager, then check Windows Settings, Apps."
                ),
                Ok(left) if left.is_empty() => format!("{why} Nothing was kept."),
                Ok(left) => format!("{why} The package was taken out.{}", left_on_the_computer_sentence(&left)),
                Err(problem) => format!(
                    "{why} The package was taken out, but the launcher could not check the computer's own areas ({problem}), so it cannot tell if the installer wrote anything else: check Windows Settings, Apps."
                ),
            },
            Err(problem) => format!("{why} It could not be taken back ({problem}): check {} in Windows Settings, Apps.", app.name),
        }
    };
    match outcome {
        Err(error) => return Err(back_out(error)),
        // 1925: the package can only install for everyone, and the launcher gave it no rights to.
        Ok(1925) => {
            return Err(back_out(format!(
                "{}'s package can only be installed for the whole computer, and the launcher installs only for your own account.",
                app.name
            )));
        }
        Ok(0 | 3010) => {}
        Ok(code) => {
            return Err(back_out(format!(
                "Windows Installer stopped with code {code}. It runs without administrator rights; if it needs them, it cannot be installed here."
            )));
        }
    }
    if !unknown.is_empty() {
        return Err(back_out("The launcher could not read what the install did.".into()));
    }
    if !changes.is_empty() {
        return Err(back_out(machine_refusal(app, &changes)));
    }
    let Some(entry) = entry else {
        return Err(back_out(format!(
            "Windows Installer finished but {} is not in your own list of programs, so the launcher could not remove it later.",
            app.name
        )));
    };
    let location = Path::new(entry.install_location.trim().trim_matches('"')).to_path_buf();
    let main = icon_path(&entry.display_icon).filter(|icon| icon.is_file()).unwrap_or(location);
    let record = record_of(package, Some(entry), Kind::Msi, main, Vec::new(), Vec::new());
    let version = Some(entry.display_version.as_str()).filter(|version| !version.trim().is_empty());
    if let Err(refused) = accept(&record, version) {
        return Err(back_out(refused));
    }
    let saved = remember(
        paths,
        app,
        Stored {
            kind: "msi".into(),
            folder: PathBuf::new(),
            uninstaller: None,
            product_code: Some(code.clone()),
            tag: package.tag.clone(),
            sha256: package.sha256.clone(),
            machine_scope: false,
        },
    );
    if let Err(why) = saved {
        return Err(back_out(format!("The launcher could not save a record of the install ({why}).")));
    }
    Ok(record)
}

struct MachineMsi<'a> {
    code: &'a str,
    old_code: Option<&'a str>,
    path: &'a str,
}

/// Windows Installer runs the package through its service. A confirmed client exit
/// is followed by a read of the exact product registration in the machine registry.
fn install_machine_msi(
    app: &CraftApp,
    package: &Package,
    paths: &Paths,
    system: &dyn System,
    accept: Accept<'_>,
    msi: MachineMsi<'_>,
) -> Result<Record, String> {
    let code = msi.code;
    let same_product = msi.old_code.is_some_and(|old| old.eq_ignore_ascii_case(code));
    let registered_before = readable(system.machine_product(code))?;
    if (!same_product && registered_before.is_some()) || readable(system.user_entries())?.iter().any(|entry| entry.key.eq_ignore_ascii_case(code)) {
        return Err(format!("{} is already in the list of programs. The launcher did not run its installer.", app.name));
    }
    let args = generic::msi_machine_install_args(msi.path);
    let status = system.run_elevated(&system.msiexec(), &args)?;
    if !matches!(status, 0 | 3010) {
        return Err(format!("Windows Installer stopped with code {status}. Check what it left in Windows Settings, Apps."));
    }
    let entry = system
        .machine_product(code)
        .map_err(|why| format!("Windows Installer finished, but the launcher could not check the product's registration ({why}). Check Windows Settings, Apps."))?
        .ok_or("Windows Installer finished, but the launcher could not find the product in the computer's list of programs. Check Windows Settings, Apps.")?;
    if let Some(before) = registered_before
        && entry.display_version == before.display_version
    {
        return Err("Windows Installer finished, but the registered product version did not change. Check Windows Settings, Apps.".into());
    }
    if let Some(old) = msi.old_code.filter(|_| !same_product)
        && system.machine_product(old)?.is_some()
    {
        return Err("The new MSI is registered, but the previous product is still installed. Check both versions in Windows Settings, Apps.".into());
    }
    let location = PathBuf::from(entry.install_location.trim().trim_matches('"'));
    let main = icon_path(&entry.display_icon)
        .filter(|icon| icon.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe")) && icon.is_file())
        .unwrap_or(location);
    let record = record_of(package, Some(&entry), Kind::Msi, main, Vec::new(), Vec::new());
    let version = Some(entry.display_version.as_str()).filter(|version| !version.trim().is_empty());
    accept(&record, version).map_err(|why| format!("{why} The product is registered for the whole computer. Check Windows Settings, Apps."))?;
    remember(
        paths,
        app,
        Stored {
            kind: "msi".into(),
            folder: PathBuf::new(),
            uninstaller: None,
            product_code: Some(code.into()),
            tag: package.tag.clone(),
            sha256: package.sha256.clone(),
            machine_scope: true,
        },
    )
    .map_err(|why| format!("The launcher could not save the installation record ({why}). The product is registered in Windows Settings, Apps."))?;
    Ok(record)
}

fn remove_machine_msi(code: &str, system: &dyn System) -> Result<(), String> {
    let args = generic::msi_uninstall_args(code).ok_or("The product code is not one Windows Installer takes.")?;
    if system.machine_product(code)?.is_none() {
        return Ok(());
    }
    let status = system.run_elevated(&system.msiexec(), &args)?;
    if !matches!(status, 0 | 3010 | 1605) {
        return Err(format!("Windows Installer stopped with code {status}. Check Windows Settings, Apps."));
    }
    if system.machine_product(code)?.is_some() {
        return Err("Windows Installer finished, but the product is still in the computer's list of programs.".into());
    }
    Ok(())
}

fn remove_msi(code: &str, system: &dyn System) -> Result<(), String> {
    let args = generic::msi_uninstall_args(code).ok_or("The product code is not one Windows Installer takes.")?;
    match system.run(&system.msiexec(), &args)? {
        0 | 3010 => Ok(()),
        other => Err(format!("Windows Installer stopped with code {other}. The app was not removed.")),
    }
}

/// [`remove_msi`] for taking back an install that may not have happened: 1605, "no such product is installed", is
/// then a removal that has nothing to do.
fn remove_msi_if_present(code: &str, system: &dyn System) -> Result<(), String> {
    let args = generic::msi_uninstall_args(code).ok_or("The product code is not one Windows Installer takes.")?;
    match system.run(&system.msiexec(), &args)? {
        0 | 3010 | 1605 => Ok(()),
        other => Err(format!("Windows Installer stopped with code {other}. The app was not removed.")),
    }
}

fn install_zip(
    app: &CraftApp,
    package: &Package,
    staged: &mut Staged,
    paths: &Paths,
    previous: Option<&Record>,
    accept: Accept<'_>,
) -> Result<Record, String> {
    let destination = folder_of(app, paths);
    let archive = staged.finalize(Kind::Zip.staged_name(), package)?;
    let unpacked = staged.dir.join("unpacked");
    std::fs::create_dir(&unpacked).map_err(|e| e.to_string())?;
    let (files, _) = crate::portable::extract(&archive, &unpacked)?;
    // The program is at the root of the ZIP, or of its single wrapper folder.
    let wrapper = {
        let firsts: BTreeSet<&std::ffi::OsStr> = files
            .iter()
            .filter_map(|file| file.components().next().and_then(|part| if let Component::Normal(name) = part { Some(name) } else { None }))
            .collect();
        let all_nested = files.iter().all(|file| file.components().count() > 1);
        if firsts.len() == 1 && all_nested { firsts.into_iter().next().map(PathBuf::from) } else { None }
    };
    let relative = |file: &PathBuf| -> PathBuf { wrapper.as_ref().and_then(|wrap| file.strip_prefix(wrap).ok()).unwrap_or(file).to_path_buf() };
    let files: Vec<PathBuf> = files.iter().map(&relative).collect();
    let programs: Vec<&PathBuf> =
        files.iter().filter(|file| file.components().count() == 1 && file.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))).collect();
    let chosen = match programs.len() {
        1 => programs[0].clone(),
        _ => programs
            .iter()
            .find(|file| file.file_stem().is_some_and(|stem| stem.to_string_lossy().eq_ignore_ascii_case(app.id)))
            .map(|file| (*file).clone())
            .ok_or_else(|| format!("{}'s ZIP does not have one program at its root the launcher can name, so it was not unpacked.", app.name))?,
    };
    std::fs::create_dir_all(paths.apps()).map_err(|e| e.to_string())?;
    let source = match &wrapper {
        Some(wrap) => unpacked.join(wrap),
        None => unpacked.clone(),
    };
    // An update keeps what the person put in the folder: the files the launcher recorded are replaced, nothing else is touched.
    let mut merge = false;
    if let Some(record) = previous {
        if record.dirs.is_empty() || !record.dirs.contains(&destination) {
            return Err(format!("The launcher has no record of the folder it made for {}, so it does not put another copy over it.", app.name));
        }
        // Before anything is removed: a new file may not land on a file the person added.
        no_conflict(&source, &destination, Path::new(""), record)?;
        remove_zip(&destination, record)?;
        merge = std::fs::symlink_metadata(&destination).is_ok();
    } else if std::fs::symlink_metadata(&destination).is_ok() {
        if folder_has_files(&destination)? {
            return Err(format!("{} is already there and the launcher did not put it there. Remove it first.", destination.display()));
        }
        std::fs::remove_dir(&destination).map_err(|e| e.to_string())?;
    }
    if merge {
        merge_into(&source, &destination)?;
    } else {
        std::fs::rename(&source, &destination).map_err(|e| format!("couldn't put {} in place ({e})", destination.display()))?;
    }
    let record = record_of(
        package,
        None,
        Kind::Zip,
        destination.join(&chosen),
        vec![destination.clone()],
        files.iter().map(|file| destination.join(file)).collect(),
    );
    if let Err(refused) = accept(&record, None) {
        let _ = remove_zip(&destination, &record);
        return Err(format!("{refused} The installation was rolled back."));
    }
    let saved = remember(
        paths,
        app,
        Stored {
            kind: "zip".into(),
            folder: destination.clone(),
            uninstaller: None,
            product_code: None,
            tag: package.tag.clone(),
            sha256: package.sha256.clone(),
            machine_scope: false,
        },
    );
    if let Err(why) = saved {
        let _ = remove_zip(&destination, &record);
        return Err(format!("The launcher could not save a record of the install ({why}). It was rolled back."));
    }
    Ok(record)
}

/// Fails when a file of the new copy would land on a file that is in the folder and that the launcher did not record.
fn no_conflict(source: &Path, destination: &Path, relative: &Path, record: &Record) -> Result<(), String> {
    for entry in std::fs::read_dir(source.join(relative)).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let here = relative.join(entry.file_name());
        let target = destination.join(&here);
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_dir() {
            if std::fs::symlink_metadata(&target).is_ok_and(|meta| !meta.is_dir()) {
                return Err(format!("{} is in the way and the launcher did not put it there, so the update did not start.", target.display()));
            }
            no_conflict(source, destination, &here, record)?;
        } else if std::fs::symlink_metadata(&target).is_ok() && !record.files.contains(&target) {
            return Err(format!("{} is a file the launcher did not put there, so the update did not start.", target.display()));
        }
    }
    Ok(())
}

/// Moves the new copy into the folder that still holds the person's own files.
fn merge_into(source: &Path, destination: &Path) -> Result<(), String> {
    std::fs::create_dir_all(destination).map_err(|e| e.to_string())?;
    for entry in std::fs::read_dir(source).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let target = destination.join(entry.file_name());
        let is_dir = entry.file_type().map_err(|e| e.to_string())?.is_dir();
        if is_dir && std::fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_dir()) {
            merge_into(&entry.path(), &target)?;
        } else {
            std::fs::rename(entry.path(), &target).map_err(|e| format!("couldn't put {} in place ({e})", target.display()))?;
        }
    }
    Ok(())
}

/// Removes the files a ZIP install recorded, then the folders that are empty and the app's own folder when the
/// launcher made it. A file the user added, and the folder that holds it, stay.
fn remove_zip(root: &Path, record: &Record) -> Result<(), String> {
    for file in &record.files {
        if !inside(root, file) {
            return Err("An installation record points outside its folder.".into());
        }
        if is_plain_file(file) {
            std::fs::remove_file(file).map_err(|e| e.to_string())?;
        }
    }
    let mut folders: BTreeSet<PathBuf> = BTreeSet::new();
    for file in &record.files {
        folders.extend(file.ancestors().skip(1).take_while(|ancestor| inside(root, ancestor)).map(Path::to_path_buf));
    }
    let mut folders: Vec<PathBuf> = folders.into_iter().collect();
    folders.sort_by_key(|folder| std::cmp::Reverse(folder.components().count()));
    for folder in folders {
        let _ = std::fs::remove_dir(folder);
    }
    if record.dirs.iter().any(|dir| dir == root) {
        let _ = std::fs::remove_dir(root);
    }
    Ok(())
}

/// Removes the copy `record` describes with the uninstaller the install registered (the program of a setup inside the
/// app's own folder, `msiexec /x` for an MSI) or by taking away the files of a ZIP.
pub fn remove(app: &CraftApp, record: &Record, paths: &Paths, system: &dyn System) -> Result<(), String> {
    if !plain_id(app.id) {
        return Err(format!("{} has no name the launcher can use for a folder.", app.name));
    }
    if system.elevated() {
        return Err(format!("The launcher is running with administrator rights. Run it as a normal user to remove {}.", app.name));
    }
    let mut all = load(paths);
    let Some(saved) = all.get(app.id).cloned() else {
        return Err("The launcher has no record of a generic install for this app, so it does not remove anything.".into());
    };
    let kind = Kind::declared(&saved.kind).ok_or("The launcher's record of this install is not one it understands.")?;
    if record.kind != package_kind(kind) {
        return Err("The launcher's record of this install does not match the installed copy, so it does not remove anything.".into());
    }
    match kind {
        Kind::Nsis | Kind::Inno => {
            let folder = folder_of(app, paths);
            if saved.folder != folder {
                return Err("The launcher's record of this install points to another folder, so it does not remove anything.".into());
            }
            let uninstaller = saved.uninstaller.clone().ok_or("The launcher has no uninstaller on record for this app.")?;
            let program = Some(record.path.as_path()).filter(|program| program.extension().is_some() && inside(&folder, program));
            uninstall_with(kind, &folder, &uninstaller, program, saved.machine_scope, system)?;
            if record.dirs.contains(&folder) {
                let _ = std::fs::remove_dir(&folder);
            }
        }
        Kind::Msi => {
            let code = saved.product_code.clone().ok_or("The launcher has no product code on record for this app.")?;
            if saved.machine_scope {
                remove_machine_msi(&code, system)?;
            } else {
                remove_msi(&code, system)?;
                let listed = system.user_entries().map_err(|why| {
                    format!("Windows Installer finished, but the launcher could not check that the app is gone from your list of programs ({why}).")
                })?;
                if listed.iter().any(|entry| entry.key.eq_ignore_ascii_case(&code)) {
                    return Err("Windows Installer finished but the app is still in your list of programs.".into());
                }
            }
        }
        Kind::Zip => {
            let folder = folder_of(app, paths);
            if saved.folder != folder {
                return Err("The launcher's record of this install points to another folder, so it does not remove anything.".into());
            }
            remove_zip(&folder, record)?;
        }
    }
    all.remove(app.id);
    save(paths, &all)
}

/// Windows' own system: real programs, the registry and the folders.
#[cfg(windows)]
pub struct RealSystem;

#[cfg(windows)]
impl System for RealSystem {
    fn elevated(&self) -> bool {
        crate::setup_exe::launcher_is_elevated()
    }

    fn msiexec(&self) -> PathBuf {
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join("System32").join("msiexec.exe")
    }

    fn run(&self, program: &Path, args: &[String]) -> Result<i32, String> {
        // The installer is started inside a Windows job, so every program it starts, and every program those start, is in the job
        // with it. The launcher waits until the job is empty before anybody reads the machine's areas again (a program that outlives
        // the installer can still write). A program started through a service or COM is run by another process and is not in the job.
        let mut command = crate::process::command(program);
        crate::setup_exe::prepare_command(&mut command, args);
        let mut job = RealJob::start(command).map_err(crate::setup_exe::start_error)?;
        wait_for_job(&mut job, &program.to_string_lossy(), crate::setup_exe::LONGEST_RUN, SETTLE_LIMIT, WATCH_STEP, &std::thread::sleep, true)
    }

    fn run_elevated(&self, program: &Path, args: &[String]) -> Result<i32, String> {
        use std::io::{BufRead, BufReader};
        let command = crate::setup_exe::elevated_command(program, args);
        let mut job = RealJob::start(command).map_err(crate::setup_exe::start_error)?;
        let name = program.to_string_lossy();
        let code = wait_for_job(&mut job, &name, crate::setup_exe::LONGEST_RUN, SETTLE_LIMIT, WATCH_STEP, &std::thread::sleep, false)?;
        let mut line = String::new();
        if code == 0
            && let Some(stdout) = job.0.stdout().take()
            && BufReader::new(stdout.take(64)).read_line(&mut line).is_ok()
            && line.ends_with('\n')
            && let Some(result) = elevated_exit(line.trim_end())
        {
            return result;
        }
        Err(elevated_unconfirmed(&mut job, &name, "the process waiting for Windows did not report an exit status"))
    }

    fn user_entries(&self) -> Result<Vec<Registered>, String> {
        use winreg::RegKey;
        use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
        let unreadable = |what: &str, error: std::io::Error| format!("couldn't read {what} ({error})");
        let root = match RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(UNINSTALL, KEY_READ) {
            Ok(root) => root,
            // A list that is not there is an empty one; a list that is there and cannot be opened is not.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(unreadable("your list of programs", error)),
        };
        let mut entries = Vec::new();
        for name in root.enum_keys() {
            let name = name.map_err(|error| unreadable("your list of programs", error))?;
            let key = root
                .open_subkey_with_flags(&name, KEY_READ)
                .map_err(|error| unreadable(&format!("the entry {name} of your list of programs"), error))?;
            entries.push(registered(name, &key));
        }
        Ok(entries)
    }

    fn machine_product(&self, code: &str) -> Result<Option<Registered>, String> {
        use winreg::RegKey;
        use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY};
        if !generic::is_product_code(code) {
            return Err("The Windows Installer product code is invalid.".into());
        }
        let path = format!(r"{UNINSTALL}\{code}");
        for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
            match RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(&path, KEY_READ | view) {
                Ok(key) => return Ok(Some(registered(code.into(), &key))),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(format!("Couldn't read the Windows Installer registration ({error}).")),
            }
        }
        Ok(None)
    }

    fn always_install_elevated(&self) -> bool {
        use winreg::RegKey;
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
        // The policy counts when either side sets it (Windows needs both to elevate; the launcher does not wait for that).
        [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER].into_iter().any(|hive| {
            RegKey::predef(hive)
                .open_subkey_with_flags(r"SOFTWARE\Policies\Microsoft\Windows\Installer", KEY_READ)
                .and_then(|key| key.get_value::<u32, _>("AlwaysInstallElevated"))
                .is_ok_and(|value| value == 1)
        })
    }

    fn machine(&self) -> Result<MachineState, String> {
        use winreg::RegKey;
        use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY};
        let unreadable = |what: &str, error: std::io::Error| format!("couldn't read {what} ({error})");
        let mut state = MachineState::default();
        for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
            match RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(UNINSTALL, KEY_READ | view) {
                Ok(root) => {
                    for name in root.enum_keys() {
                        state.uninstall_keys.insert(name.map_err(|error| unreadable("the computer's list of programs", error))?);
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(unreadable("the computer's list of programs", error)),
            }
        }
        read_registry(&RealRegistry, DEEP_LIMIT, &mut state.details)?;
        for (variable, has_quiet) in AREAS {
            let Some(base) = std::env::var_os(variable) else { continue };
            let rules = if *has_quiet { Rules::programdata() } else { Rules::none() };
            read_tree(&DiskTree, Path::new(&base), &rules, DEEP_LIMIT, &mut state.details)?;
            if *variable == "PUBLIC" {
                continue;
            }
            let items = match std::fs::read_dir(&base) {
                Ok(items) => items,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(unreadable(&format!("{}", base.to_string_lossy()), error)),
            };
            for item in items {
                let item = item.map_err(|error| unreadable(&format!("{}", base.to_string_lossy()), error))?;
                if item.file_type().map_err(|error| unreadable(&format!("{}", base.to_string_lossy()), error))?.is_dir() {
                    state.folders.insert(item.path().to_string_lossy().to_lowercase());
                }
            }
        }
        Ok(state)
    }
}

#[cfg(windows)]
fn registered(name: String, key: &winreg::RegKey) -> Registered {
    let text = |value: &str| key.get_value::<String, _>(value).unwrap_or_default();
    Registered {
        display_name: text("DisplayName"),
        display_version: text("DisplayVersion"),
        install_location: text("InstallLocation"),
        display_icon: text("DisplayIcon"),
        uninstall_string: text("UninstallString"),
        quiet_uninstall_string: text("QuietUninstallString"),
        key: name,
    }
}

#[cfg(windows)]
struct RealRegistry;

#[cfg(windows)]
impl RealRegistry {
    fn view(view: &str) -> u32 {
        use winreg::enums::{KEY_WOW64_32KEY, KEY_WOW64_64KEY};
        if view == "64" { KEY_WOW64_64KEY } else { KEY_WOW64_32KEY }
    }
}

#[cfg(windows)]
impl Registry for RealRegistry {
    fn keys(&self, view: &str) -> std::io::Result<Option<Vec<std::io::Result<String>>>> {
        use winreg::RegKey;
        use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};
        match RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(UNINSTALL, KEY_READ | Self::view(view)) {
            Ok(root) => Ok(Some(root.enum_keys().collect())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn values(&self, view: &str, key: &str) -> std::io::Result<Vec<std::io::Result<(String, String)>>> {
        use winreg::RegKey;
        use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ};
        let root = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(UNINSTALL, KEY_READ | Self::view(view))?;
        let key = root.open_subkey_with_flags(key, KEY_READ | Self::view(view))?;
        Ok(key
            .enum_values()
            .map(|value| {
                value.map(|(name, data)| {
                    let bytes: String = data.bytes.iter().map(|byte| format!("{byte:02x}")).collect();
                    (name, format!("{:?}:{bytes}", data.vtype))
                })
            })
            .collect())
    }
}

#[cfg(windows)]
const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";

#[cfg(test)]
mod tests;
