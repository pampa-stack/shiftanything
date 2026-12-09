# Autostart of the relay runner in the disposable Windows VM A (ticket #491). Run it once in the logged-in session of the VM user,
# by hand or as a relay job. Safe to run again. It needs no administrator rights (the one optional step below only runs when the token is elevated).
#   - adds HKCU\Software\Microsoft\Windows\CurrentVersion\Run\shift-relay-runner, which starts C:\sq\runner-main.ps1 at every logon;
#   - removes the old scheduled task \shift-relay-runner (in VM A it never left the state Queued, see README) after saving its XML;
#   - if the token is elevated, turns off hybrid shutdown (HiberbootEnabled=0), so that a shutdown and power-on is a real boot with a real logon;
#   - stops every OLD runner (a runner has the mutex only since #491; an old one has none and keeps polling the relay with the old code in
#     memory) except this script's own ancestors, and starts the new runner. A script run as a relay job is a child of an old runner: that
#     runner cannot be stopped from here (its job would end with it), so no new runner is started beside it and the script says RESTART_NEEDED:
#     restart the VM for real (shutdown /r, or a QMP reset); the Run key then starts the only runner.
$ErrorActionPreference = 'Stop'
$runner = 'C:\sq\runner-main.ps1'
if (-not (Test-Path -LiteralPath $runner)) { throw "$runner is missing: copy runner-main.ps1 there first" }
$ps = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
$arguments = "-NoProfile -ExecutionPolicy Bypass -WindowStyle Minimized -File $runner"
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
Set-ItemProperty -Path $key -Name 'shift-relay-runner' -Value "`"$ps`" $arguments"
'Run key set: ' + (Get-ItemProperty -Path $key).'shift-relay-runner'
$task = Get-ScheduledTask -TaskPath '\' -TaskName 'shift-relay-runner' -ErrorAction SilentlyContinue
if ($task) {
    Export-ScheduledTask -TaskPath '\' -TaskName 'shift-relay-runner' | Set-Content -LiteralPath 'C:\sq\task-shift-relay-runner.xml' -Encoding Unicode
    Unregister-ScheduledTask -TaskPath '\' -TaskName 'shift-relay-runner' -Confirm:$false
    'old scheduled task removed (XML kept in C:\sq\task-shift-relay-runner.xml)'
}
$elevated = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if ($elevated) {
    try {
        Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Power' -Name 'HiberbootEnabled' -Type DWord -Value 0
        'hybrid shutdown off: HiberbootEnabled=' + (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Power').HiberbootEnabled
    } catch { "NOT_DONE hybrid shutdown could not be turned off: $($_.Exception.Message)" }
} else { 'NOT_DONE hybrid shutdown left as it is (the token is not elevated): after a shutdown (not a restart) the first logon may not run the Run key; use shutdown /r' }
# The processes of this script's own ancestry (a relay job's runner, and so on) are not touched.
$all = @(Get-CimInstance Win32_Process)
$ancestors = @{}; $id = $PID
while ($id -and -not $ancestors.ContainsKey([int]$id)) { $ancestors[[int]$id] = $true; $p = $all | Where-Object { $_.ProcessId -eq $id } | Select-Object -First 1; $id = if ($p) { $p.ParentProcessId } else { 0 } }
$old = @($all | Where-Object { $_.Name -eq 'powershell.exe' -and $_.CommandLine -match 'runner-main\.ps1' -and $_.CommandLine -notmatch 'runner-jobs' -and -not $ancestors.ContainsKey([int]$_.ProcessId) })
foreach ($o in $old) { Stop-Process -Id $o.ProcessId -Force -ErrorAction SilentlyContinue; "old runner stopped: $($o.ProcessId)" }
$parentRunner = @($all | Where-Object { $_.Name -eq 'powershell.exe' -and $_.CommandLine -match 'runner-main\.ps1' -and $_.CommandLine -notmatch 'runner-jobs' -and $ancestors.ContainsKey([int]$_.ProcessId) })
if ($parentRunner.Count) {
    "RESTART_NEEDED run by the runner $($parentRunner[0].ProcessId), which runs this job and cannot be stopped from it (an old one has no mutex): restart the VM for real (shutdown /r or a QMP reset); the Run key then starts the only runner"
} else {
    Start-Process -FilePath $ps -ArgumentList $arguments
    'new runner started'
}
