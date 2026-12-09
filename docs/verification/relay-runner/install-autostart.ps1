# Autostart of the relay runner in the disposable Windows VM A (ticket #491). Run it once in the logged-in session of the VM user
# (it needs no administrator rights: it writes only the user's own Run key). Safe to run again.
#   - adds HKCU\Software\Microsoft\Windows\CurrentVersion\Run\shift-relay-runner, which starts C:\sq\runner-main.ps1 at every logon;
#   - removes the old scheduled task shift-relay-runner (in VM A it never left the state Queued, see README) after saving its XML;
#   - starts the runner now if it is not running (a second copy ends by itself: the runner takes a mutex).
$ErrorActionPreference = 'Stop'
$runner = 'C:\sq\runner-main.ps1'
if (-not (Test-Path -LiteralPath $runner)) { throw "$runner is missing: copy runner-main.ps1 there first" }
$ps = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
$arguments = "-NoProfile -ExecutionPolicy Bypass -WindowStyle Minimized -File $runner"
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
Set-ItemProperty -Path $key -Name 'shift-relay-runner' -Value "`"$ps`" $arguments"
$task = Get-ScheduledTask -TaskName 'shift-relay-runner' -ErrorAction SilentlyContinue
if ($task) {
    Export-ScheduledTask -TaskName 'shift-relay-runner' | Set-Content -LiteralPath 'C:\sq\task-shift-relay-runner.xml' -Encoding Unicode
    Unregister-ScheduledTask -TaskName 'shift-relay-runner' -Confirm:$false
    'old scheduled task removed (XML kept in C:\sq\task-shift-relay-runner.xml)'
}
Start-Process -FilePath $ps -ArgumentList $arguments
'Run key set: ' + (Get-ItemProperty -Path $key).'shift-relay-runner'
