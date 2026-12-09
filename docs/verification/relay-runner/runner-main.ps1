# shift-relay runner for the disposable Windows VM A (ticket #486). Installed as C:\sq\runner-main.ps1 and started by the scheduled task
# shift-relay-runner. It asks the relay on the host (10.0.2.2:8765 = 127.0.0.1:8765 on AX42) for a job and runs it in a CHILD powershell,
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

function Get-ProcessList { return @(Get-CimInstance -ClassName Win32_Process -OperationTimeoutSec $cimSecs -ErrorAction SilentlyContinue) }

# Processes below $rootPid taken from one look at the process list, as @{Id; Start}. This is the second line of defence, next to the job object
# (and the only one when the job object is not available). A process counts only if it started after the job's own child ($rootStart, when
# it could be read) and after its parent; ids found in earlier rounds ($known) are followed too, also when they are dead, unless the id now
# belongs to a process with another start time.
function Get-ProcessTree([int]$rootPid, $rootStart, $known, $all) {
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

# Ends the job. Order: (1) the job's child powershell, by the handle the runner holds (no process-list query needed); (2) the job object;
# (3) up to 5 rounds of look-and-stop over the process tree as reinforcement. Then every process that was seen is checked again.
# Returns @{Stopped; Alive} with the names of the processes that are really gone and of those that are still running.
function Stop-JobTree($child, $childStart, $jobHandle) {
    $seen = @{}   # id -> @{Name; Start}
    $note = { param($id, $name, $start) if (-not $seen.ContainsKey([int]$id)) { $seen[[int]$id] = @{ Name = $name; Start = $start } } }
    & $note $child.Id 'powershell.exe' $childStart
    $all = Get-ProcessList
    $byId = @{}; foreach ($p in $all) { $byId[[int]$p.ProcessId] = $p }
    if ($jobHandle -ne [IntPtr]::Zero) { foreach ($id in [RunnerJobObject]::Pids($jobHandle)) { $pr = $byId[[int]$id]; & $note $id $(if ($pr) { $pr.Name } else { 'process' }) $(if ($pr) { $pr.CreationDate } else { $null }) } }
    try { $child.Kill() } catch { }
    if ($jobHandle -ne [IntPtr]::Zero) { [void][RunnerJobObject]::Terminate($jobHandle) }
    $known = @{}
    for ($round = 0; $round -lt 5; $round++) {
        $all = Get-ProcessList
        $targets = @(Get-ProcessTree $child.Id $childStart $known $all)
        if ($targets.Count -eq 0) { break }
        foreach ($t in $targets) {
            $known[[int]$t.Id] = $t.Start
            $pr = $all | Where-Object { [int]$_.ProcessId -eq [int]$t.Id } | Select-Object -First 1
            & $note $t.Id $(if ($pr) { $pr.Name } else { 'process' }) $t.Start
            $now = Get-CimInstance -ClassName Win32_Process -Filter "ProcessId=$($t.Id)" -OperationTimeoutSec $cimSecs -ErrorAction SilentlyContinue
            if ($now -and $now.CreationDate -eq $t.Start) { Stop-Process -Id $t.Id -Force -ErrorAction SilentlyContinue }
        }
        Start-Sleep -Milliseconds 300
    }
    Start-Sleep -Milliseconds 300
    $after = Get-ProcessList
    $afterStart = @{}; foreach ($p in $after) { $afterStart[[int]$p.ProcessId] = $p.CreationDate }
    $stopped = @(); $alive = @()
    foreach ($id in $seen.Keys) {
        $v = $seen[$id]
        $still = $afterStart.ContainsKey([int]$id) -and ($null -eq $v.Start -or $afterStart[[int]$id] -eq $v.Start)
        if ($still) { $alive += "$($v.Name)($id)" } else { $stopped += "$($v.Name)($id)" }
    }
    return @{ Stopped = ($stopped -join ' '); Alive = ($alive -join ' ') }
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
    $child = Start-Process -FilePath $ps -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-WindowStyle', 'Hidden', '-File', $wrapPath) -PassThru -WindowStyle Hidden
    $null = $child.Handle
    # A few milliseconds pass between the start of the child and its entry in the job; a process the child makes in that time is outside the
    # job (the tree look-and-stop covers it).
    if ($jobHandle -ne [IntPtr]::Zero) {
        $assigned = $false
        try { $assigned = [RunnerJobObject]::Assign($jobHandle, $child.Handle) } catch { }
        if (-not $assigned) { Write-RunnerLog "job $id : the child could not be put in the job object, only the process tree is used"; [RunnerJobObject]::Close($jobHandle); $jobHandle = [IntPtr]::Zero }
    }
    $childStart = $null
    $ci = Get-CimInstance -ClassName Win32_Process -Filter "ProcessId=$($child.Id)" -OperationTimeoutSec $cimSecs -ErrorAction SilentlyContinue
    if ($ci) { $childStart = $ci.CreationDate }
    $timedOut = $false; $res = $null
    $secs = [int][Math]::Min([Math]::Max($secs, 1), $maxSecs)
    $finished = $false
    try { $finished = $child.WaitForExit($secs * 1000) } catch { Write-RunnerLog "WaitForExit failed for job $id : $_" }
    if (-not $finished) {
        $timedOut = $true
        $res = Stop-JobTree $child $childStart $jobHandle
        Write-RunnerLog "TIMEOUT job $id after $secs s, stopped: $($res.Stopped) still running: $($res.Alive)"
        if ($jobHandle -ne [IntPtr]::Zero) { [RunnerJobObject]::Close($jobHandle) }
    } elseif ($jobHandle -ne [IntPtr]::Zero) {
        [RunnerJobObject]::Release($jobHandle)   # in time: what the job left running (a detached app) is not touched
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
    if ($null -eq $text) { $text = "ERROR: the runner could not read the job output file $outPath`r`n" }
    if ($timedOut) {
        if ($text.Length -gt 0 -and -not $text.EndsWith("`n")) { $text += "`r`n" }
        $text += "TIMEOUT: job $id did not finish in $secs s; the runner stopped its processes: $($res.Stopped)`r`n"
        if ($res.Alive) { $text += "STILL_RUNNING after the stop (could not be ended): $($res.Alive)`r`n" }
    } elseif ($text.Length -eq 0) {
        $text = "(no output; exit code $($child.ExitCode))`r`n"
    }
    return $text
}

if ($JobFile) {
    $secs = if ($TimeoutSecs -gt 0) { [int][Math]::Min($TimeoutSecs, $maxSecs) } else { Get-JobTimeout ([IO.File]::ReadAllText($JobFile)) }
    $jid = [IO.Path]::GetFileNameWithoutExtension($JobFile)
    $t = Invoke-Job $jid ([IO.File]::ReadAllText($JobFile)) $secs
    if ($OutFile) { [IO.File]::WriteAllText($OutFile, $t, (New-Object System.Text.UTF8Encoding($false))) } else { $t }
    Remove-JobFiles $jid
    return
}

Write-RunnerLog 'avvio runner (limite di tempo per job)'
while ($true) {
    try { $j = Invoke-RestMethod -Uri "$relay/job" -TimeoutSec 30 } catch { Start-Sleep 5; continue }
    if (-not $j -or -not $j.id) { Start-Sleep 3; continue }
    $jid = [string]$j.id
    $secs = $defaultSecs
    try { $secs = Get-JobTimeout ([string]$j.code); Write-RunnerLog "job $jid (limite $secs s)"; $text = Invoke-Job $jid ([string]$j.code) $secs } catch { $text = "`r`nERROR: the runner could not run the job: " + ($_ | Out-String -Width 400) }
    $sent = $false; $size = 0
    for ($i = 0; $i -lt 5 -and -not $sent; $i++) {
        try {
            $body = [System.Text.Encoding]::UTF8.GetBytes($text); $size = $body.Length
            Invoke-RestMethod -Method Put -Uri "$relay/out/$jid" -Body $body -ContentType 'application/octet-stream' -TimeoutSec 60 | Out-Null; $sent = $true
        } catch { Start-Sleep 3 }
    }
    if ($sent) { Write-RunnerLog "fine $jid ($size byte)"; Remove-JobFiles $jid }
    else {
        $keep = Join-Path $jobsDir (($jid -replace '[^A-Za-z0-9._-]', '_') + '.unsent.txt')
        try { [IO.File]::WriteAllText($keep, $text, (New-Object System.Text.UTF8Encoding($false))) } catch { }
        Write-RunnerLog "ERROR output of job $jid NOT sent (5 tries); kept in $keep"
    }
}
