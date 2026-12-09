# Relay runner of the Windows VM A

`runner-main.ps1` is the file `C:\sq\runner-main.ps1` that the Run key `shift-relay-runner` starts at every logon in the disposable Windows VM A (see "Autostart"; the scheduled task of the same name was removed, ticket #491).
It takes the jobs (`jobs/*.ps1` of the relay on the host) one at a time and sends back what each prints (`out/<job id>`).

Why it changed (ticket #486): the old runner ran a job inside its own process, so a job that waited for an app that never ends (the app was
open and ready on the screen) kept the runner busy: no output and no next job from 10:28 to 10:54 UTC on 9 Dec 2026, until the task was
restarted by hand.

## What it does now

- Each job runs in a **child** powershell started by the runner.
- Each job has a **time limit**: 600 seconds by default. A job can ask for another one in its first lines: `# runner-timeout-secs: 1800`.
  Without that line the runner reads the number in `C:\sq\runner-timeout-secs.txt`, then the variable `SHIFT_RUNNER_TIMEOUT_SECS`.
  Jobs that wait long on purpose (an installer, a build, `SHIFT_WINDOWS_MSI_JOB_SECS`) must carry their own line.
- The child is put in a **Windows Job Object** right after `Start-Process`; every process it makes enters the job by itself, also when its
  parent has already died (`cmd /c start`, an installer that starts itself again, a chain that makes a new process of itself).
  At the limit the runner ends the child by its handle, then the whole job object (`TerminateJobObject`), and then, as a reinforcement, repeats
  up to 5 times a look at the process tree and a stop of what is still there (a process is stopped only if it still has the start time the
  look gave it; the child's own start time comes from its handle, not from the process list). It then checks again: the `TIMEOUT` line names only processes that are really gone; any that could not be ended
  (for example a process that runs elevated) are named on a separate line `STILL_RUNNING after the stop`, and processes whose end could not be
  checked because the process list did not answer on a line `NOT_CONFIRMED`. All of this clean-up has one deadline of 60 s from the limit; after
  it the runner gives up and takes the next job. The job's handles are always closed (`finally`).
  The runner writes the output made so far, adds the last line `TIMEOUT: job <id> did not finish in <n> s; the runner stopped its processes: ...`
  and takes the next job. Processes of the user that are not in the job, and an app an earlier job left running detached, are not touched.
- `KILL_ON_JOB_CLOSE` is set while the job runs (if the runner dies, the job's processes end with it) and is **cleared** when the job ends in
  time; otherwise closing the handle would end the app the job started detached, which is the case of #486.
- Limits of the job object: a few milliseconds pass between the start of the child and its entry in the job, and a process the child makes in
  that time is outside it (the tree look-and-stop is the reinforcement for that); processes that a **service** starts for the job (for example
  the msiexec service) are never in the job and are not stopped.
- If the job object is not available (it is written in `C:\sq\runner-main.log`), only the process tree is used.
- The output is written to a file line by line while the job runs, so the part made before a stop is not lost. The runner sends it even when
  the job throws (`ERROR:` line, as before). A job that prints nothing returns `(no output; exit code N)`.

## Rules for jobs

- Start an app **detached**: `Start-Process -FilePath $exe -PassThru`, then read what you need and end. No `-Wait`, no `WaitForExit`, no
  `& $exe` in the job body, no `| Out-Null` on the app (it waits for the app to end). To wait for a thing that must happen, poll with
  your own limit shorter than the job's.
- An installer (`setup.exe /S`) may be waited for with `Start-Process -Wait` only inside the limit the job has.
- If the output file cannot be read (3 tries) the text is an `ERROR` line and the `.out` file is kept.
- If the PUT of the output fails 5 times the runner logs `ERROR ... NOT sent` (not `fine`) and keeps the text in `C:\\sq\\runner-jobs\\<id>.unsent.txt`.
- A limit is cut to 86400 s; a number that does not fit is read as that largest limit, and if the wait itself fails the tree is stopped.
- Limit of the output: at most 5 MB are sent (then `(output cut ...)`); `Out-String -Width 400` breaks a formatted line longer than 400
  characters (plain strings are not changed); lines are written as they are printed, but formatted output (`Format-Table`, `Format-List`) is held by PowerShell until the
  command ends, so a stop can lose that last block. Print with `Write-Output` / `Out-String` in the job when the partial output matters.
- A job no longer shares variables or environment changes with the next one (each is its own process).

## Test

`prove/selftest-runner.ps1` runs fake jobs through the runner's single-run mode (`-JobFile`, `-OutFile`): a job that sleeps past its limit,
a job that starts an app detached, and a bystander process, children born during the stop, huge limits, an orphan made by `cmd /c start`, and a chain that renews itself. It prints PASS or FAIL for each check.

## Installed and tried (9 Dec 2026, VM A)

The selftest gave PASS on all 16 checks (after two reviews of the PR: job object, start time checked before a stop, limit cut to 86400 s, output cap and retries, the output file kept until the PUT worked). Installed as `C:\sq\runner-main.ps1` (the old file is `C:\sq\runner-main.ps1.before486`). Through the
real relay: a job with `# runner-timeout-secs: 10` that sleeps 200 s was stopped after 10 s with the TIMEOUT line, the next job (it starts
notepad detached) was taken at once and returned in 2 s.

## Autostart after a restart (ticket #491, 9 Dec 2026)

**Why the scheduled task stayed `Queued`.** VM A is a Windows image in *audit mode* (a System Preparation dialog is open on the desktop: never press OK, it
would generalize the machine). It signs in by itself as the built-in `Administrator`, whose account is **disabled** (`net user Administrator`: `Account active No`)
but has a session on the console; the token is already elevated. For a task of that user Task Scheduler writes event 325 "queued instance", sometimes 110
"launched", and then never 100/200 (no action starts, no process, no error). Tried on the live VM, all stay `Queued`: the task as it was (`AtLogon`,
`InteractiveToken`, `HighestAvailable`), the same by name, by SID, and with `Limited`; tasks of `SYSTEM` start normally. Ruled out: the clock (the guest
clock jumps back about 9 hours a minute after boot, but a manual start with a steady clock stays `Queued` too), power (`DisallowStartIfOnBatteries` is set,
but the VM has no battery), several instances (`IgnoreNew`, none was running), the "run only if logged on" option (the user is logged on).
Nothing in the task can be changed to fix it without enabling the account, which would change how the image signs in.

**What replaces it.** `install-autostart.ps1` writes `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\shift-relay-runner`
(`powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Minimized -File C:\sq\runner-main.ps1`), saves the XML of the old task to
`C:\sq\task-shift-relay-runner.xml` and removes that task (`-TaskPath '\'`, so no task of another folder is touched). When its token is elevated (it is, in VM A)
it also sets `HiberbootEnabled=0`. It stops every old runner that is not its own ancestor. The runner takes the mutex `Global\shift-relay-runner` with
`WaitOne(0)`: a second copy writes `another runner is already running; this one ends` to `C:\sq\runner-main.log` and ends; if the mutex cannot be made
or opened it writes `cannot take the single-runner mutex (...)` and ends as well (it never polls the relay without holding it); a mutex whose owner died
is taken over. Before this, four runners started by hand ran at once and took each other's jobs.

**The install must end with a real restart.** A runner that was started before #491 has no mutex and keeps polling the relay with the old code in
memory; the Run key never reloads it. When the script is run as a relay job it is a child of such a runner, which cannot be stopped from its own job, so the
script starts no second runner and prints `RESTART_NEEDED`. Restart the VM for real (`shutdown /r /t 20`, or a QMP reset); after it the Run key starts the only runner.
Runners that are not the script's ancestors are stopped by the script itself. Hybrid shutdown (Windows' default "fast startup") makes a shutdown and power-on
a hibernation resume, not a boot, and in this audit-mode image its first logon may not run the Run key (reported in the review of the PR, not tried here, only
`shutdown /r` was): the script turns it off when it can; otherwise restart with `shutdown /r`, never shut down and power on.

Install (from a relay job, the files are put in the relay's `files` folder first):

```powershell
Invoke-WebRequest http://10.0.2.2:8765/f/runner-main.ps1 -OutFile C:\sq\runner-main.ps1 -UseBasicParsing
Invoke-WebRequest http://10.0.2.2:8765/f/install-autostart.ps1 -OutFile C:\sq\install-autostart.ps1 -UseBasicParsing
& C:\sq\install-autostart.ps1      # then: shutdown /r /t 20
```

Tried on 9 Dec 2026 (first version of the script; the review fixes below are tried too, see the end): with the task, after a restart from inside (`shutdown /r /t 25` in a job) no runner and the task `Queued`. With the Run key, two restarts
in a row, nothing touched (no key, no click): the runner started 25 s after the logon and the next relay job came back 36 s and 32 s after the boot; one runner
only. A second copy started by hand ended at once. Not tried: a restart by power loss (`system_reset`), and a VM whose image is not in audit mode.

Review fixes tried on 9 Dec 2026 (VM A): the install script run as a relay job stopped the 2 old-style runners (no mutex) it found and printed `RESTART_NEEDED`
for the one that ran it; it turned off `HiberbootEnabled` (read back as 0) and removed the task with `-TaskPath '\'`; after `shutdown /r` the Run key started
one runner (46 s after the boot) and the next relay job came back. Not tried: a shutdown and power-on (hybrid shutdown, which the review reports as a
risk in this image), a mutex that cannot be created or opened, and a mutex abandoned by a dead owner (the code for both is read, not run).
