# Relay runner of the Windows VM A

`runner-main.ps1` is the file `C:\sq\runner-main.ps1` that the scheduled task `shift-relay-runner` runs in the disposable Windows VM A.
It takes the jobs (`jobs/*.ps1` of the relay on the host) one at a time and sends back what each prints (`out/<job id>`).

Why it changed (ticket #486): the old runner ran a job inside its own process, so a job that waited for an app that never ends (the app was
open and ready on the screen) kept the runner busy: no output and no next job from 10:28 to 10:54 UTC on 9 Dec 2026, until the task was
restarted by hand.

## What it does now

- Each job runs in a **child** powershell started by the runner.
- Each job has a **time limit**: 600 seconds by default. A job can ask for another one in its first lines: `# runner-timeout-secs: 1800`.
  Without that line the runner reads the number in `C:\sq\runner-timeout-secs.txt`, then the variable `SHIFT_RUNNER_TIMEOUT_SECS`.
  Jobs that wait long on purpose (an installer, a build, `SHIFT_WINDOWS_MSI_JOB_SECS`) must carry their own line.
- At the limit the runner stops **only** that child and the processes below it (found by parent id, children that started after their
  parent; every process is stopped only if it still has the start time the look at the process list gave it, and the look and the stop are
  repeated up to 5 times so that children born during the stop do not escape - chosen in place of a Windows Job Object because the child is
  made by Start-Process and cannot be put in a job before it runs), writes the output made so far, adds a last line `TIMEOUT: job <id> did not finish in <n> s; the runner stopped its processes: ...`
  and takes the next job. Processes of the user that are not below the job, and an app an earlier job left running detached, are not touched.
- The output is written to a file line by line while the job runs, so the part made before a stop is not lost. The runner sends it even when
  the job throws (`ERROR:` line, as before). A job that prints nothing returns `(no output; exit code N)`.

## Rules for jobs

- Start an app **detached**: `Start-Process -FilePath $exe -PassThru`, then read what you need and end. No `-Wait`, no `WaitForExit`, no
  `& $exe` in the job body, no `| Out-Null` on the app (it waits for the app to end). To wait for a thing that must happen, poll with
  your own limit shorter than the job's.
- An installer (`setup.exe /S`) may be waited for with `Start-Process -Wait` only inside the limit the job has.
- A limit is cut to 86400 s; a number that does not fit is read as that largest limit, and if the wait itself fails the tree is stopped.
- Limit of the output: lines are written as they are printed, but formatted output (`Format-Table`, `Format-List`) is held by PowerShell until the
  command ends, so a stop can lose that last block. Print with `Write-Output` / `Out-String` in the job when the partial output matters.
- A job no longer shares variables or environment changes with the next one (each is its own process).

## Test

`prove/selftest-runner.ps1` runs fake jobs through the runner's single-run mode (`-JobFile`, `-OutFile`): a job that sleeps past its limit,
a job that starts an app detached, and a bystander process. It prints PASS or FAIL for each check.

## Installed and tried (9 Dec 2026, VM A)

The selftest gave PASS on all 11 checks (after the review of the PR: start time checked before a stop, repeated look-and-stop, limit cut to 86400 s). Installed as `C:\sq\runner-main.ps1` (the old file is `C:\sq\runner-main.ps1.before486`). Through the
real relay: a job with `# runner-timeout-secs: 10` that sleeps 200 s was stopped after 10 s with the TIMEOUT line, the next job (it starts
notepad detached) was taken at once and returned in 2 s.

Open point: the scheduled task `shift-relay-runner` stays in state `Queued` and does not start the runner by itself (a stop and start did
not change it). The runner in use was started by hand in the logged-in session (`powershell -File C:\sq\runner-main.ps1`). After a VM
restart the runner must be started again until the task is repaired.
