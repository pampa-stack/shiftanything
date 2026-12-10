# shift-relay runner for the disposable Windows VM A (ticket #486). Installed as C:\sq\runner-main.ps1 and started at every logon by the Run key
# shift-relay-runner (install-autostart.ps1, ticket #491). It asks the relay on the host (10.0.2.2:8765 = 127.0.0.1:8765 on AX42) for a job and runs it in a CHILD powershell,
# so that a job that does not come back can be stopped without stopping the runner:
#   - every job has a time limit: the job's first lines may say "# runner-timeout-secs: N"; else the number in C:\sq\runner-timeout-secs.txt;
#     else the environment variable SHIFT_RUNNER_TIMEOUT_SECS; else 600 seconds;
#   - at the limit the runner stops ONLY the child powershell it started and the processes that descend from it, writes the output the job
#     had made so far followed by a line that starts with TIMEOUT, sends it, and takes the next job;
#   - an app that an EARLIER job started detached (Start-Process without -Wait) and that is no longer a descendant of a running job is never touched.
# A job that starts an app MUST start it detached and not wait for it: Start-Process -FilePath $exe -PassThru (no -Wait, no WaitForExit),
# never "& $exe" in the job body and never "| Out-Null" on the app.
# Single run, without the relay (used to test this file): runner-main.ps1 -JobFile <job.ps1> -OutFile <out.txt> [-TimeoutSecs N]
param([string]$JobFile = '', [string]$OutFile = '', [long]$TimeoutSecs = 0)
$ErrorActionPreference = 'Continue'
$ProgressPreference = 'SilentlyContinue'
$relay = 'http://10.0.2.2:8765'
$root = 'C:\sq'
$log = Join-Path $root 'runner-main.log'
$jobsDir = Join-Path $root 'runner-jobs'
$defaultSecs = 600

function Write-RunnerLog([string]$msg) { try { Add-Content -LiteralPath $log -Value "$(Get-Date -Format o) $msg" } catch { } }

$maxSecs = 86400   # a limit above one day is cut to one day (also keeps the milliseconds inside Int32)
$maxOutBytes = 5MB # the output sent back is cut here
$cimSecs = 20      # no process-list query waits longer than this
$cleanSecs = 60    # all of the clean-up after a limit gets this many seconds in total
function ConvertTo-Secs([string]$text) {
    $n = [long]0
    if ([long]::TryParse($text, [ref]$n)) { if ($n -gt 0) { return [int][Math]::Min($n, $maxSecs) }; return 0 }
    if ($text -match '^\s*\d+\s*$') { return $maxSecs }   # digits that do not fit a number: the largest limit
    return 0
}

function Get-JobTimeout([string]$code) {
    foreach ($line in @(($code -split "`n") | Select-Object -First 8)) {
        if ($line -match '^\s*#\s*runner-timeout-secs:\s*(\d+)\s*$') { $n = ConvertTo-Secs $Matches[1]; if ($n -gt 0) { return $n } }
    }
    $file = Join-Path $root 'runner-timeout-secs.txt'
    if (Test-Path -LiteralPath $file) {
        $n = ConvertTo-Secs ([string](Get-Content -LiteralPath $file -TotalCount 1 -ErrorAction SilentlyContinue)); if ($n -gt 0) { return $n }
    }
    $n = ConvertTo-Secs ([string]$env:SHIFT_RUNNER_TIMEOUT_SECS); if ($n -gt 0) { return $n }
    return $defaultSecs
}

# A Windows Job Object holds the job's child powershell and every process that child makes (they enter the job by themselves, also when
# their parent has already died, as with "cmd /c start" or an installer that starts itself again). At the limit the whole job is ended with
# TerminateJobObject. KILL_ON_JOB_CLOSE is set while the job runs (if the runner itself dies, the job's processes end with it) and is CLEARED
# when the job ends in time, so that an app the job started detached keeps running.
$jobObjectOk = $false
try {
    if (-not ([System.Management.Automation.PSTypeName]'RunnerJobObject').Type) {
        Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices;
public static class RunnerJobObject {
  [StructLayout(LayoutKind.Sequential)] struct BASIC { public long PerProcessUserTimeLimit; public long PerJobUserTimeLimit; public uint LimitFlags; public UIntPtr MinWs; public UIntPtr MaxWs; public uint ActiveProcessLimit; public UIntPtr Affinity; public uint PriorityClass; public uint SchedulingClass; }
  [StructLayout(LayoutKind.Sequential)] struct IOC { public ulong a, b, c, d, e, f; }
  [StructLayout(LayoutKind.Sequential)] struct EXT { public BASIC Basic; public IOC Io; public UIntPtr ProcMem; public UIntPtr JobMem; public UIntPtr PeakProc; public UIntPtr PeakJob; }
  [DllImport("kernel32.dll", SetLastError = true)] static extern IntPtr CreateJobObject(IntPtr attrs, string name);
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool SetInformationJobObject(IntPtr job, int cls, IntPtr info, uint len);
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool QueryInformationJobObject(IntPtr job, int cls, IntPtr info, uint len, IntPtr ret);
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);
  [DllImport("kernel32.dll", SetLastError = true)] static extern bool TerminateJobObject(IntPtr job, uint code);
  [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
  static bool SetFlags(IntPtr job, uint flags) {
    EXT e = new EXT(); e.Basic.LimitFlags = flags;
    IntPtr p = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(EXT)));
    try { Marshal.StructureToPtr(e, p, false); return SetInformationJobObject(job, 9, p, (uint)Marshal.SizeOf(typeof(EXT))); } finally { Marshal.FreeHGlobal(p); }
  }
  public static IntPtr Create() { IntPtr j = CreateJobObject(IntPtr.Zero, null); if (j == IntPtr.Zero) return IntPtr.Zero; if (!SetFlags(j, 0x2000)) { CloseHandle(j); return IntPtr.Zero; } return j; }
  public static bool Assign(IntPtr job, IntPtr process) { return AssignProcessToJobObject(job, process); }
  public static bool Terminate(IntPtr job) { return TerminateJobObject(job, 1); }
  // The job ended in time: processes that are still in it (a detached app) must live on, so the kill flag is cleared before the handle is closed.
  public static void Release(IntPtr job) { SetFlags(job, 0); CloseHandle(job); }
  public static void Close(IntPtr job) { CloseHandle(job); }
  public static int[] Pids(IntPtr job) {
    int n = 1024; int stride = IntPtr.Size; int size = 8 + n * stride;
    IntPtr buf = Marshal.AllocHGlobal(size);
    try {
      if (!QueryInformationJobObject(job, 3, buf, (uint)size, IntPtr.Zero)) return new int[0];
      int got = Marshal.ReadInt32(buf, 4); int[] r = new int[got];
      for (int i = 0; i < got; i++) r[i] = (int)Marshal.ReadIntPtr(buf, 8 + i * stride).ToInt64();
      return r;
    } finally { Marshal.FreeHGlobal(buf); }
  }
}
"@
    }
    $jobObjectOk = $true
} catch { Write-RunnerLog "job object not available, only the process tree is used: $_" }

# The process list, or $null when the query gave nothing (it times out after $secs seconds; a Windows with no process does not exist).
function Get-ProcessList([int]$secs = $cimSecs) {
    $l = @(Get-CimInstance -ClassName Win32_Process -OperationTimeoutSec ([Math]::Max(1, $secs)) -ErrorAction SilentlyContinue)
    if ($l.Count -eq 0) { return $null }
    return $l
}
# Start times from two sources (the handle, the process list) differ by rounding: they are the same when they are less than a second apart.
function Test-SameStart($a, $b) { return ($null -ne $a -and $null -ne $b -and [Math]::Abs(([datetime]$a - [datetime]$b).TotalSeconds) -lt 1) }
function Get-StartOf([int]$id) { try { return (Get-Process -Id $id -ErrorAction Stop).StartTime } catch { return $null } }

# Processes below $rootPid taken from one look at the process list, as @{Id; Start}. This is the second line of defence, next to the job object
# (and the only one when the job object is not available). A process counts only if it started after the job's own child ($rootStart, when
# it could be read) and after its parent; ids found in earlier rounds ($known) are followed too, also when they are dead, unless the id now
# belongs to a process with another start time.
function Get-ProcessTree([int]$rootPid, $rootStart, $known, $all) {
    if ($null -eq $all) { return @() }
    $byParent = @{}
    foreach ($p in $all) { $k = [int]$p.ParentProcessId; if (-not $byParent.ContainsKey($k)) { $byParent[$k] = @() }; $byParent[$k] += $p }
    $start = @{}; foreach ($p in $all) { $start[[int]$p.ProcessId] = $p.CreationDate }
    $seen = @{}; $found = @()
    $queue = New-Object System.Collections.Queue; $queue.Enqueue($rootPid)
    foreach ($k in @($known.Keys)) { if (-not ($start.ContainsKey([int]$k) -and $start[[int]$k] -ne $known[$k])) { $queue.Enqueue([int]$k) } }
    while ($queue.Count -gt 0) {
        $parent = [int]$queue.Dequeue()
        foreach ($c in @($byParent[$parent])) {
            if ($null -eq $c) { continue }
            $cid = [int]$c.ProcessId
            if ($cid -eq $rootPid -or $seen.ContainsKey($cid) -or $null -eq $c.CreationDate) { continue }
            if ($null -ne $rootStart -and $c.CreationDate -lt $rootStart) { continue }
            if ($parent -ne $rootPid -and $start.ContainsKey($parent) -and $null -ne $start[$parent] -and $c.CreationDate -lt $start[$parent]) { continue }
            $seen[$cid] = $true; $found += [pscustomobject]@{ Id = $cid; Start = $c.CreationDate }; $queue.Enqueue($cid)
        }
    }
    return $found
}

# Ends the job. Order: (1) the job's child powershell, by the handle the runner holds, and the job object (neither needs a process-list query;
# the names of what is in the job are read first with Get-Process); (2) up to 5 rounds of look-and-stop over the process tree as reinforcement;
# (3) a last check. All of it has ONE deadline ($cleanSecs seconds from the limit); when it has passed the runner gives up and goes on.
# Returns @{Stopped; Alive; Unconfirmed}: processes really gone, processes still running, and processes whose end could not be checked
# (the process list did not answer).
function Stop-JobTree($child, $childStart, $jobHandle) {
    $deadline = (Get-Date).AddSeconds($cleanSecs)
    $left = { [int][Math]::Max(1, [Math]::Min($cimSecs, ($deadline - (Get-Date)).TotalSeconds)) }
    $seen = @{}   # id -> @{Name; Start}
    $note = { param($id, $name, $start) if (-not $seen.ContainsKey([int]$id)) { $seen[[int]$id] = @{ Name = $name; Start = $start } } }
    & $note $child.Id 'powershell.exe' $childStart
    if ($jobHandle -ne [IntPtr]::Zero) {
        foreach ($id in [RunnerJobObject]::Pids($jobHandle)) {
            $gp = Get-Process -Id $id -ErrorAction SilentlyContinue
            $st = $null; if ($gp) { try { $st = $gp.StartTime } catch { } }
            & $note $id $(if ($gp) { $gp.ProcessName + '.exe' } else { 'process' }) $st
        }
    }
    if (-not $child.HasExited) {
        try { $child.Kill() } catch { if ($jobHandle -eq [IntPtr]::Zero) { Stop-Process -Id $child.Id -Force -ErrorAction SilentlyContinue } }
    }
    if ($jobHandle -ne [IntPtr]::Zero) { [void][RunnerJobObject]::Terminate($jobHandle) }
    $known = @{}
    for ($round = 0; $round -lt 5 -and (Get-Date) -lt $deadline; $round++) {
        $all = Get-ProcessList (& $left)
        $targets = @(Get-ProcessTree $child.Id $childStart $known $all)
        if ($targets.Count -eq 0) { break }
        foreach ($t in $targets) {
            if ((Get-Date) -ge $deadline) { break }
            $known[[int]$t.Id] = $t.Start
            $pr = $all | Where-Object { [int]$_.ProcessId -eq [int]$t.Id } | Select-Object -First 1
            & $note $t.Id $(if ($pr) { $pr.Name } else { 'process' }) $t.Start
            $st = Get-StartOf $t.Id
            if ($null -eq $st -or (Test-SameStart $st $t.Start)) { Stop-Process -Id $t.Id -Force -ErrorAction SilentlyContinue }
        }
        Start-Sleep -Milliseconds 300
    }
    Start-Sleep -Milliseconds 300
    $after = Get-ProcessList (& $left)
    $stopped = @(); $alive = @(); $unconfirmed = @()
    $afterStart = @{}; if ($null -ne $after) { foreach ($p in $after) { $afterStart[[int]$p.ProcessId] = $p.CreationDate } }
    foreach ($id in $seen.Keys) {
        $v = $seen[$id]; $label = "$($v.Name)($id)"
        if ($id -eq $child.Id) { if ($child.HasExited) { $stopped += $label } else { $alive += $label }; continue }
        if ($null -eq $after) { $unconfirmed += $label; continue }
        $still = $afterStart.ContainsKey([int]$id) -and ($null -eq $v.Start -or (Test-SameStart $afterStart[[int]$id] $v.Start))
        if ($still) { $alive += $label } else { $stopped += $label }
    }
    return @{ Stopped = ($stopped -join ' '); Alive = ($alive -join ' '); Unconfirmed = ($unconfirmed -join ' ') }
}

function Remove-JobFiles([string]$id) {
    $safe = ($id -replace '[^A-Za-z0-9._-]', '_')
    foreach ($f in @("$safe.ps1", "$safe.run.ps1", "$safe.out")) { Remove-Item -LiteralPath (Join-Path $jobsDir $f) -Force -ErrorAction SilentlyContinue }
}

# Runs one job in a child powershell with a time limit; returns the output text (the partial output plus a TIMEOUT line when it ran out of time).
# The job's files stay in $jobsDir until the caller has sent the text (Remove-JobFiles).
function Invoke-Job([string]$id, [string]$code, [int]$secs) {
    [void](New-Item -ItemType Directory -Force -Path $jobsDir)
    $safe = ($id -replace '[^A-Za-z0-9._-]', '_')
    $jobPath = Join-Path $jobsDir "$safe.ps1"; $wrapPath = Join-Path $jobsDir "$safe.run.ps1"; $outPath = Join-Path $jobsDir "$safe.out"
    [IO.File]::WriteAllText($jobPath, $code, (New-Object System.Text.UTF8Encoding($true)))
    [IO.File]::WriteAllText($outPath, '', (New-Object System.Text.UTF8Encoding($false)))
    # The wrapper writes every line of the job's output to the file as it comes, so that the output made before a stop is kept.
    $wrap = @"
`$ErrorActionPreference = 'Continue'
`$ProgressPreference = 'SilentlyContinue'
`$f = '$($outPath.Replace("'", "''"))'
function Add-Out([string]`$t) { [IO.File]::AppendAllText(`$f, `$t, (New-Object System.Text.UTF8Encoding(`$false))) }
try { & '$($jobPath.Replace("'", "''"))' *>&1 | Out-String -Stream -Width 400 | ForEach-Object { Add-Out (`$_ + "``r``n") } }
catch { Add-Out ("``r``nERROR: " + (`$_ | Out-String -Width 400)) }
"@
    [IO.File]::WriteAllText($wrapPath, $wrap, (New-Object System.Text.UTF8Encoding($true)))
    $ps = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
    $jobHandle = [IntPtr]::Zero
    if ($jobObjectOk) { try { $jobHandle = [RunnerJobObject]::Create() } catch { $jobHandle = [IntPtr]::Zero } }
    $timedOut = $false; $res = $null; $runnerErr = $null; $exitCode = $null; $child = $null
    try {
        $child = Start-Process -FilePath $ps -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-WindowStyle', 'Hidden', '-File', $wrapPath) -PassThru -WindowStyle Hidden
        $null = $child.Handle
        # A few milliseconds pass between the start of the child and its entry in the job; a process the child makes in that time is outside the
        # job (the tree look-and-stop covers it).
        if ($jobHandle -ne [IntPtr]::Zero) {
            $assigned = $false
            try { $assigned = [RunnerJobObject]::Assign($jobHandle, $child.Handle) } catch { }
            if (-not $assigned) { Write-RunnerLog "job $id : the child could not be put in the job object, only the process tree is used"; [RunnerJobObject]::Close($jobHandle); $jobHandle = [IntPtr]::Zero }
        }
        # The start time comes from the handle; the process list is asked only when the handle does not give it.
        $childStart = $null
        try { $childStart = $child.StartTime } catch { }
        if ($null -eq $childStart) {
            $ci = Get-CimInstance -ClassName Win32_Process -Filter "ProcessId=$($child.Id)" -OperationTimeoutSec $cimSecs -ErrorAction SilentlyContinue
            if ($ci) { $childStart = $ci.CreationDate }
        }
        $secs = [int][Math]::Min([Math]::Max($secs, 1), $maxSecs)
        $finished = $false
        try { $finished = $child.WaitForExit($secs * 1000) } catch { Write-RunnerLog "WaitForExit failed for job $id : $_" }
        if (-not $finished) {
            $timedOut = $true
            $res = Stop-JobTree $child $childStart $jobHandle
            Write-RunnerLog "TIMEOUT job $id after $secs s, stopped: $($res.Stopped) still running: $($res.Alive) not confirmed: $($res.Unconfirmed)"
        } else {
            try { $exitCode = $child.ExitCode } catch { }
            if ($jobHandle -ne [IntPtr]::Zero) { [RunnerJobObject]::Release($jobHandle); $jobHandle = [IntPtr]::Zero }   # in time: a detached app is not touched
        }
    } catch {
        $runnerErr = $_ | Out-String -Width 400
        Write-RunnerLog "runner error in job $id : $runnerErr"
    } finally {
        # an open job handle at this point means the job did not end in time or the runner failed: closing it ends what is in the job
        if ($jobHandle -ne [IntPtr]::Zero) { [RunnerJobObject]::Close($jobHandle); $jobHandle = [IntPtr]::Zero }
        if ($child) { $child.Dispose() }
    }
    $text = $null
    for ($try = 0; $try -lt 3 -and $null -eq $text; $try++) {
        try {
            $fs = New-Object System.IO.FileStream($outPath, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::ReadWrite)
            try {
                $len = $fs.Length; $n = [int][Math]::Min($len, $maxOutBytes); $buf = New-Object byte[] $n
                $read = 0; while ($read -lt $n) { $r = $fs.Read($buf, $read, $n - $read); if ($r -le 0) { break }; $read += $r }
                $text = [System.Text.Encoding]::UTF8.GetString($buf, 0, $read)
                if ($len -gt $maxOutBytes) { $text += "`r`n(output cut: the job printed $len bytes, the limit is $maxOutBytes)`r`n" }
            } finally { $fs.Dispose() }
        } catch { Start-Sleep -Milliseconds 300 }
    }
    $script:keepOut = $false
    if ($null -eq $text) { $text = "ERROR: the runner could not read the job output file $outPath`r`n"; $script:keepOut = $true }
    if ($runnerErr) { $text += "`r`nERROR: the runner failed while it ran the job: $runnerErr`r`n" }
    if ($timedOut) {
        if ($text.Length -gt 0 -and -not $text.EndsWith("`n")) { $text += "`r`n" }
        $text += "TIMEOUT: job $id did not finish in $secs s; the runner stopped its processes: $($res.Stopped)`r`n"
        if ($res.Alive) { $text += "STILL_RUNNING after the stop (could not be ended): $($res.Alive)`r`n" }
        if ($res.Unconfirmed) { $text += "NOT_CONFIRMED (the process list did not answer, they may still run): $($res.Unconfirmed)`r`n" }
    } elseif ($text.Length -eq 0) {
        $text = "(no output; exit code $exitCode)`r`n"
    }
    return $text
}

if ($JobFile) {
    $secs = if ($TimeoutSecs -gt 0) { [int][Math]::Min($TimeoutSecs, $maxSecs) } else { Get-JobTimeout ([IO.File]::ReadAllText($JobFile)) }
    $jid = [IO.Path]::GetFileNameWithoutExtension($JobFile)
    $t = Invoke-Job $jid ([IO.File]::ReadAllText($JobFile)) $secs
    if ($OutFile) { [IO.File]::WriteAllText($OutFile, $t, (New-Object System.Text.UTF8Encoding($false))) } else { $t }
    if (-not $script:keepOut) { Remove-JobFiles $jid }
    return
}

# One runner at a time (ticket #491): runners started by hand or by an autostart that fires twice would take each other's jobs, and an old
# copy still holds the old code in memory. The mutex is taken with WaitOne(0): a mutex whose owner died without releasing it is taken over
# (AbandonedMutexException), a mutex that a live runner holds makes this one write a line in the log and end, and if the mutex cannot be
# made or opened at all this one ends too (it never enters the loop without holding the mutex). The mutex is released when this process ends.
try {
    $m = New-Object System.Threading.Mutex($false, 'Global\shift-relay-runner')
    $mine = $false
    try { $mine = $m.WaitOne(0) } catch [System.Threading.AbandonedMutexException] { $mine = $true }
    if (-not $mine) { $m.Dispose(); Write-RunnerLog 'another runner is already running; this one ends'; return }
    $script:instanceMutex = $m
} catch {
    Write-RunnerLog "cannot take the single-runner mutex ($($_.Exception.Message)); this one ends"
    return
}
Write-RunnerLog 'avvio runner (limite di tempo per job)'
while ($true) {
    try { $j = Invoke-RestMethod -Uri "$relay/job" -TimeoutSec 30 } catch { Start-Sleep 5; continue }
    if (-not $j -or -not $j.id) { Start-Sleep 3; continue }
    $jid = [string]$j.id
    $script:keepOut = $false
    $secs = $defaultSecs
    try { $secs = Get-JobTimeout ([string]$j.code); Write-RunnerLog "job $jid (limite $secs s)"; $text = Invoke-Job $jid ([string]$j.code) $secs } catch { $text = "`r`nERROR: the runner could not run the job: " + ($_ | Out-String -Width 400) }
    $sent = $false; $size = 0
    for ($i = 0; $i -lt 5 -and -not $sent; $i++) {
        try {
            $body = [System.Text.Encoding]::UTF8.GetBytes($text); $size = $body.Length
            Invoke-RestMethod -Method Put -Uri "$relay/out/$jid" -Body $body -ContentType 'application/octet-stream' -TimeoutSec 60 | Out-Null; $sent = $true
        } catch { Start-Sleep 3 }
    }
    if ($sent) { Write-RunnerLog "fine $jid ($size byte)"; if (-not $script:keepOut) { Remove-JobFiles $jid } }
    else {
        $keep = Join-Path $jobsDir (($jid -replace '[^A-Za-z0-9._-]', '_') + '.unsent.txt')
        try { [IO.File]::WriteAllText($keep, $text, (New-Object System.Text.UTF8Encoding($false))) } catch { }
        Write-RunnerLog "ERROR output of job $jid NOT sent (5 tries); kept in $keep"
    }
}
