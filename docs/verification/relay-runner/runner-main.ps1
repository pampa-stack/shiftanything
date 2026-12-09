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
param([string]$JobFile = '', [string]$OutFile = '', [int]$TimeoutSecs = 0)
$ErrorActionPreference = 'Continue'
$ProgressPreference = 'SilentlyContinue'
$relay = 'http://10.0.2.2:8765'
$root = 'C:\sq'
$log = Join-Path $root 'runner-main.log'
$jobsDir = Join-Path $root 'runner-jobs'
$defaultSecs = 600

function Write-RunnerLog([string]$msg) { try { Add-Content -LiteralPath $log -Value "$(Get-Date -Format o) $msg" } catch { } }

function Get-JobTimeout([string]$code) {
    foreach ($line in @(($code -split "`n") | Select-Object -First 8)) {
        if ($line -match '^\s*#\s*runner-timeout-secs:\s*(\d+)\s*$') { $n = [int]$Matches[1]; if ($n -gt 0) { return $n } }
    }
    $file = Join-Path $root 'runner-timeout-secs.txt'
    if (Test-Path -LiteralPath $file) {
        $txt = (Get-Content -LiteralPath $file -TotalCount 1 -ErrorAction SilentlyContinue)
        if ($txt -match '^\s*(\d+)\s*$' -and [int]$Matches[1] -gt 0) { return [int]$Matches[1] }
    }
    if ($env:SHIFT_RUNNER_TIMEOUT_SECS -match '^\d+$' -and [int]$env:SHIFT_RUNNER_TIMEOUT_SECS -gt 0) { return [int]$env:SHIFT_RUNNER_TIMEOUT_SECS }
    return $defaultSecs
}

# The process ids below $rootPid (children, grandchildren, ...). A process counts as a child only if it started after its parent, so a
# parent id that Windows has given to another process later is not followed.
function Get-ProcessTree([int]$rootPid) {
    $all = @(Get-CimInstance -ClassName Win32_Process -ErrorAction SilentlyContinue)
    $byParent = @{}
    foreach ($p in $all) { if (-not $byParent.ContainsKey([int]$p.ParentProcessId)) { $byParent[[int]$p.ParentProcessId] = @() }; $byParent[[int]$p.ParentProcessId] += $p }
    $start = @{}; foreach ($p in $all) { $start[[int]$p.ProcessId] = $p.CreationDate }
    $found = New-Object System.Collections.ArrayList
    $queue = New-Object System.Collections.Queue; $queue.Enqueue($rootPid)
    while ($queue.Count -gt 0) {
        $parent = [int]$queue.Dequeue()
        foreach ($c in @($byParent[$parent])) {
            if ($null -eq $c) { continue }
            $cid = [int]$c.ProcessId
            if ($cid -eq $rootPid -or $found.Contains($cid)) { continue }
            if ($start.ContainsKey($parent) -and $null -ne $start[$parent] -and $null -ne $c.CreationDate -and $c.CreationDate -lt $start[$parent]) { continue }
            [void]$found.Add($cid); $queue.Enqueue($cid)
        }
    }
    return @($found)
}

# Stops the job's child powershell and everything that descends from it, deepest first. Returns a text that names what was stopped.
function Stop-JobTree([int]$rootPid) {
    $ids = @(Get-ProcessTree $rootPid)
    $named = @()
    foreach ($id in (@($ids | Sort-Object -Descending) + @($rootPid))) {
        $p = Get-Process -Id $id -ErrorAction SilentlyContinue
        if ($p) { $named += "$($p.ProcessName)($id)"; Stop-Process -Id $id -Force -ErrorAction SilentlyContinue }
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
    $timedOut = $false; $stopped = ''
    if (-not $child.WaitForExit($secs * 1000)) {
        $timedOut = $true
        $stopped = Stop-JobTree $child.Id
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
    $secs = if ($TimeoutSecs -gt 0) { $TimeoutSecs } else { Get-JobTimeout ([IO.File]::ReadAllText($JobFile)) }
    $t = Invoke-Job ([IO.Path]::GetFileNameWithoutExtension($JobFile)) ([IO.File]::ReadAllText($JobFile)) $secs
    if ($OutFile) { [IO.File]::WriteAllText($OutFile, $t, (New-Object System.Text.UTF8Encoding($false))) } else { $t }
    return
}

Write-RunnerLog 'avvio runner (limite di tempo per job)'
while ($true) {
    try { $j = Invoke-RestMethod -Uri "$relay/job" -TimeoutSec 30 } catch { Start-Sleep 5; continue }
    if (-not $j -or -not $j.id) { Start-Sleep 3; continue }
    $secs = Get-JobTimeout ([string]$j.code)
    Write-RunnerLog "job $($j.id) (limite $secs s)"
    try { $text = Invoke-Job ([string]$j.id) ([string]$j.code) $secs } catch { $text = "`r`nERROR: the runner could not run the job: " + ($_ | Out-String -Width 400) }
    $body = [System.Text.Encoding]::UTF8.GetBytes($text)
    for ($i = 0; $i -lt 5; $i++) {
        try { Invoke-RestMethod -Method Put -Uri "$relay/out/$($j.id)" -Body $body -ContentType 'application/octet-stream' -TimeoutSec 60 | Out-Null; break } catch { Start-Sleep 3 }
    }
    Write-RunnerLog "fine $($j.id) ($($body.Length) byte)"
}
