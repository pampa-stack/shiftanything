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

# The processes below $rootPid (children, grandchildren, ...) as @{Id; Start} taken from one look at the process list. A process counts as a
# child only if it started after its parent and not before the job's own child ($rootStart), so a parent id that Windows has given to another
# process later is not followed. Dead parents are still followed: a child keeps the id of the parent that died.
function Get-ProcessTree([int]$rootPid, $rootStart, $known) {
    $all = @(Get-CimInstance -ClassName Win32_Process -ErrorAction SilentlyContinue)
    $byParent = @{}
    foreach ($p in $all) { $k = [int]$p.ParentProcessId; if (-not $byParent.ContainsKey($k)) { $byParent[$k] = @() }; $byParent[$k] += $p }
    $start = @{}; foreach ($p in $all) { $start[[int]$p.ProcessId] = $p.CreationDate }
    $seen = @{}; $found = @()
    $queue = New-Object System.Collections.Queue; $queue.Enqueue($rootPid)
    # Processes found in an earlier round are followed too: when one of them is dead, its children still carry its id. An id that is alive now
    # with another start time was given to a new process, and is not followed.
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

# Stops the job's child powershell and everything that descends from it. A process is stopped only if it still has the start time that the
# look at the process list gave it (a process id that was given to another process in between is left alone). A process that is born while the
# others are being stopped is missed by that look, so the look and the stop are repeated until the tree is empty (at most 5 rounds, in place of
# a Windows Job Object: the child is made by Start-Process and cannot be put in a job object before it runs). Returns the names that were stopped.
function Stop-JobTree([int]$rootPid, $rootStart) {
    $named = @(); $known = @{}
    for ($round = 0; $round -lt 5; $round++) {
        $targets = @(Get-ProcessTree $rootPid $rootStart $known)
        $rootNow = Get-CimInstance -ClassName Win32_Process -Filter "ProcessId=$rootPid" -ErrorAction SilentlyContinue
        if ($rootNow -and $null -ne $rootStart -and $rootNow.CreationDate -eq $rootStart) { $targets = @([pscustomobject]@{ Id = $rootPid; Start = $rootStart }) + $targets }
        if ($targets.Count -eq 0) { break }
        foreach ($t in $targets) { $known[[int]$t.Id] = $t.Start }
        # the job's own child first, so that it makes no new children while the rest is stopped
        foreach ($t in $targets) {
            $now = Get-CimInstance -ClassName Win32_Process -Filter "ProcessId=$($t.Id)" -ErrorAction SilentlyContinue
            if ($now -and $now.CreationDate -eq $t.Start) { $named += "$($now.Name)($($t.Id))"; Stop-Process -Id $t.Id -Force -ErrorAction SilentlyContinue }
        }
        Start-Sleep -Milliseconds 300
    }
    return ($named -join ' ')
}

# Runs one job in a child powershell with a time limit; returns the output text (the partial output plus a TIMEOUT line when it ran out of time).
function Invoke-Job([string]$id, [string]$code, [int]$secs) {
    New-Item -ItemType Directory -Force -Path $jobsDir | Out-Null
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
    $child = Start-Process -FilePath $ps -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-WindowStyle', 'Hidden', '-File', $wrapPath) -PassThru -WindowStyle Hidden
    $null = $child.Handle
    $childStart = $null
    $ci = Get-CimInstance -ClassName Win32_Process -Filter "ProcessId=$($child.Id)" -ErrorAction SilentlyContinue
    if ($ci) { $childStart = $ci.CreationDate }
    $timedOut = $false; $stopped = ''
    $secs = [int][Math]::Min([Math]::Max($secs, 1), $maxSecs)
    $finished = $false
    try { $finished = $child.WaitForExit($secs * 1000) } catch { Write-RunnerLog "WaitForExit failed for job $id : $_" }
    if (-not $finished) {
        $timedOut = $true
        $stopped = Stop-JobTree $child.Id $childStart
        Write-RunnerLog "TIMEOUT job $id after $secs s, stopped: $stopped"
    }
    $text = ''
    try { $text = [IO.File]::ReadAllText($outPath, [System.Text.Encoding]::UTF8) } catch { $text = "ERROR: cannot read the job output: $_`r`n" }
    if ($timedOut) {
        if ($text.Length -gt 0 -and -not $text.EndsWith("`n")) { $text += "`r`n" }
        $text += "TIMEOUT: job $id did not finish in $secs s; the runner stopped its processes: $stopped`r`n"
    } elseif ($text.Length -eq 0) {
        $text = "(no output; exit code $($child.ExitCode))`r`n"
    }
    foreach ($f in @($jobPath, $wrapPath, $outPath)) { Remove-Item -LiteralPath $f -Force -ErrorAction SilentlyContinue }
    return $text
}

if ($JobFile) {
    $secs = if ($TimeoutSecs -gt 0) { [int][Math]::Min($TimeoutSecs, $maxSecs) } else { Get-JobTimeout ([IO.File]::ReadAllText($JobFile)) }
    $t = Invoke-Job ([IO.Path]::GetFileNameWithoutExtension($JobFile)) ([IO.File]::ReadAllText($JobFile)) $secs
    if ($OutFile) { [IO.File]::WriteAllText($OutFile, $t, (New-Object System.Text.UTF8Encoding($false))) } else { $t }
    return
}

Write-RunnerLog 'avvio runner (limite di tempo per job)'
while ($true) {
    try { $j = Invoke-RestMethod -Uri "$relay/job" -TimeoutSec 30 } catch { Start-Sleep 5; continue }
    if (-not $j -or -not $j.id) { Start-Sleep 3; continue }
    $secs = $defaultSecs
    try { $secs = Get-JobTimeout ([string]$j.code); Write-RunnerLog "job $($j.id) (limite $secs s)"; $text = Invoke-Job ([string]$j.id) ([string]$j.code) $secs } catch { $text = "`r`nERROR: the runner could not run the job: " + ($_ | Out-String -Width 400) }
    $body = [System.Text.Encoding]::UTF8.GetBytes($text)
    for ($i = 0; $i -lt 5; $i++) {
        try { Invoke-RestMethod -Method Put -Uri "$relay/out/$($j.id)" -Body $body -ContentType 'application/octet-stream' -TimeoutSec 60 | Out-Null; break } catch { Start-Sleep 3 }
    }
    Write-RunnerLog "fine $($j.id) ($($body.Length) byte)"
}
