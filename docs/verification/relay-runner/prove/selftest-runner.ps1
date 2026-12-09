# Self-test of runner-main.ps1 in the disposable VM, without the relay: runs fake jobs through the runner's single-run mode and checks
# (1) a job that sleeps past its limit is stopped, its partial output is kept and ends with TIMEOUT, and the processes below the job are gone;
# (2) a job that starts an app detached comes back at once and its app is not stopped;
# (3) a process of the user that is not part of the job (a bystander started here) is still running at the end.
# Needs C:\sq\relay-runner-test\runner-main.ps1 (the file under test). It only stops processes it started itself and removes only its own folder.
$ErrorActionPreference = 'Stop'
$dir = 'C:\sq\relay-runner-test'
$ps = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
function Result([string]$name, [bool]$ok) { "$(if ($ok) { 'PASS' } else { 'FAIL' }) $name" }
Set-Content -LiteralPath "$dir\fake-sleep.ps1" -Encoding ASCII -Value @'
# runner-timeout-secs: 12
"SLEEP_START"
$g = Start-Process -FilePath "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" -ArgumentList '-NoProfile', '-Command', 'Start-Sleep -Seconds 300' -PassThru
"GRANDCHILD_PID=$($g.Id)"
Start-Sleep -Seconds 120
"SLEEP_END_SHOULD_NOT_APPEAR"
'@
Set-Content -LiteralPath "$dir\fake-app.ps1" -Encoding ASCII -Value @'
# runner-timeout-secs: 30
$a = Start-Process -FilePath "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" -ArgumentList '-NoProfile', '-Command', 'Start-Sleep -Seconds 200' -PassThru
"APP_PID=$($a.Id)"
"APP_STARTED_DETACHED"
'@
$bystander = Start-Process -FilePath $ps -ArgumentList '-NoProfile', '-Command', 'Start-Sleep -Seconds 120' -PassThru
"BYSTANDER_PID=$($bystander.Id)"
$t0 = Get-Date
& $ps -NoProfile -ExecutionPolicy Bypass -File "$dir\runner-main.ps1" -JobFile "$dir\fake-sleep.ps1" -OutFile "$dir\sleep.out"
$sleepSecs = [int]((Get-Date) - $t0).TotalSeconds
$so = Get-Content -LiteralPath "$dir\sleep.out" -Raw
"--- sleep.out ($sleepSecs s) ---"; $so
$gpid = [int]([regex]::Match($so, 'GRANDCHILD_PID=(\d+)').Groups[1].Value)
Result 'timeout: partial output kept' ($so -match 'SLEEP_START')
Result 'timeout: TIMEOUT line present' ($so -match '(?m)^TIMEOUT:')
Result 'timeout: job end not reached' ($so -notmatch 'SLEEP_END_SHOULD_NOT_APPEAR')
Result 'timeout: came back long before the 120 s sleep' ($sleepSecs -lt 60)
Result 'timeout: grandchild of the job stopped' (-not (Get-Process -Id $gpid -ErrorAction SilentlyContinue))
$t1 = Get-Date
& $ps -NoProfile -ExecutionPolicy Bypass -File "$dir\runner-main.ps1" -JobFile "$dir\fake-app.ps1" -OutFile "$dir\app.out"
$appSecs = [int]((Get-Date) - $t1).TotalSeconds
$ao = Get-Content -LiteralPath "$dir\app.out" -Raw
"--- app.out ($appSecs s) ---"; $ao
$apid = [int]([regex]::Match($ao, 'APP_PID=(\d+)').Groups[1].Value)
Result 'detached app: output returned' ($ao -match 'APP_STARTED_DETACHED' -and $ao -notmatch 'TIMEOUT')
Result 'detached app: job returned long before the app would end' ($appSecs -lt 40)
Result 'detached app: the app is still running' ([bool](Get-Process -Id $apid -ErrorAction SilentlyContinue))
Result 'bystander still running' ([bool](Get-Process -Id $bystander.Id -ErrorAction SilentlyContinue))
# (4) children that are born while the tree is being stopped do not escape: a job whose child makes a new sleeping child every 0.2 s
# (every one of these processes has RUNNER486 in its command line, so they can be counted);
# (5) a limit that does not fit a number (a huge directive, a huge -TimeoutSecs) does not throw and does not leave the job alive.
Set-Content -LiteralPath "$dir\spawn-RUNNER486.ps1" -Encoding ASCII -Value @'
while ($true) { Start-Process -FilePath "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" -ArgumentList '-NoProfile', '-File', 'C:\sq\relay-runner-test\sleeper-RUNNER486.ps1' -WindowStyle Hidden; Start-Sleep -Milliseconds 200 }
'@
Set-Content -LiteralPath "$dir\sleeper-RUNNER486.ps1", "$dir\chain-RUNNER486.ps1", "$dir\fake-orphan.ps1", "$dir\fake-chain.ps1", "$dir\orphan.out", "$dir\chain.out" -Encoding ASCII -Value 'Start-Sleep -Seconds 300'
Set-Content -LiteralPath "$dir\fake-spawn.ps1" -Encoding ASCII -Value @'
# runner-timeout-secs: 8
"SPAWN_START"
Start-Process -FilePath "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" -ArgumentList '-NoProfile', '-File', 'C:\sq\relay-runner-test\spawn-RUNNER486.ps1' -WindowStyle Hidden
Start-Sleep -Seconds 100
'@
& $ps -NoProfile -ExecutionPolicy Bypass -File "$dir\runner-main.ps1" -JobFile "$dir\fake-spawn.ps1" -OutFile "$dir\spawn.out"
Start-Sleep -Seconds 2
$left = @(Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*RUNNER486*' })
"--- spawn.out ---"; Get-Content -LiteralPath "$dir\spawn.out" -Raw
Result 'late children: TIMEOUT written' ((Get-Content -LiteralPath "$dir\spawn.out" -Raw) -match '(?m)^TIMEOUT:')
Result "late children: no process of the job left ($($left.Count) found)" ($left.Count -eq 0)
foreach ($l in $left) { Stop-Process -Id $l.ProcessId -Force -ErrorAction SilentlyContinue }
Set-Content -LiteralPath "$dir\fake-huge.ps1" -Encoding ASCII -Value @'
# runner-timeout-secs: 99999999999999999999999
"HUGE_OK"
'@
Set-Content -LiteralPath "$dir\fake-quick.ps1" -Encoding ASCII -Value '"QUICK_OK"'
& $ps -NoProfile -ExecutionPolicy Bypass -File "$dir\runner-main.ps1" -JobFile "$dir\fake-huge.ps1" -OutFile "$dir\huge.out" 2>&1 | Out-String
& $ps -NoProfile -ExecutionPolicy Bypass -File "$dir\runner-main.ps1" -JobFile "$dir\fake-quick.ps1" -OutFile "$dir\quick.out" -TimeoutSecs 99999999999 2>&1 | Out-String
$ho = Get-Content -LiteralPath "$dir\huge.out" -Raw; $qo = Get-Content -LiteralPath "$dir\quick.out" -Raw
Result 'huge limit: directive with a number that does not fit is accepted, job ran' ($ho -match 'HUGE_OK' -and $ho -notmatch 'TIMEOUT' -and $ho -notmatch 'ERROR')
Result 'huge limit: -TimeoutSecs beyond Int32 is accepted, job ran' ($qo -match 'QUICK_OK' -and $qo -notmatch 'TIMEOUT' -and $qo -notmatch 'ERROR')
# (6) an orphan whose parent is already dead ("cmd /c start") and (7) a chain that makes a new process of itself every 0.7 s are both ended
# with the job (the job object holds every process the job's child makes, also those whose parent has gone).
Set-Content -LiteralPath "$dir\chain-RUNNER486.ps1" -Encoding ASCII -Value @'
Start-Sleep -Milliseconds 700
Start-Process -FilePath "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" -ArgumentList '-NoProfile', '-File', 'C:\sq\relay-runner-test\chain-RUNNER486.ps1' -WindowStyle Hidden
'@
Set-Content -LiteralPath "$dir\fake-orphan.ps1" -Encoding ASCII -Value @'
# runner-timeout-secs: 8
"ORPHAN_START"
cmd.exe /c start "" /min powershell.exe -NoProfile -File C:\sq\relay-runner-test\sleeper-RUNNER486.ps1
Start-Sleep -Seconds 100
'@
Set-Content -LiteralPath "$dir\fake-chain.ps1" -Encoding ASCII -Value @'
# runner-timeout-secs: 8
"CHAIN_START"
Start-Process -FilePath "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe" -ArgumentList '-NoProfile', '-File', 'C:\sq\relay-runner-test\chain-RUNNER486.ps1' -WindowStyle Hidden
Start-Sleep -Seconds 100
'@
foreach ($n in 'orphan', 'chain') {
  & $ps -NoProfile -ExecutionPolicy Bypass -File "$dir\runner-main.ps1" -JobFile "$dir\fake-$n.ps1" -OutFile "$dir\$n.out"
  Start-Sleep -Seconds 3
  $left = @(Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*RUNNER486*' })
  $o = Get-Content -LiteralPath "$dir\$n.out" -Raw
  "--- $n.out ---"; $o
  Result "${n}: TIMEOUT written, nothing reported as still running" ($o -match '(?m)^TIMEOUT:' -and $o -notmatch 'STILL_RUNNING')
  Result "${n}: no process of the job left ($($left.Count) found)" ($left.Count -eq 0)
  foreach ($l in $left) { Stop-Process -Id $l.ProcessId -Force -ErrorAction SilentlyContinue }
}
# (8) the detached app of the earlier job (started above) is still alive after the five timeouts of the jobs that came after it
Result 'detached app of an earlier job survives the timeouts of later jobs' ([bool](Get-Process -Id $apid -ErrorAction SilentlyContinue))
# clean up what this test started, by id
foreach ($id in @($apid, $bystander.Id)) { Stop-Process -Id $id -Force -ErrorAction SilentlyContinue }
Remove-Item -LiteralPath "$dir\fake-sleep.ps1", "$dir\fake-app.ps1", "$dir\sleep.out", "$dir\app.out", "$dir\spawn.out", "$dir\huge.out", "$dir\quick.out", "$dir\fake-spawn.ps1", "$dir\fake-huge.ps1", "$dir\fake-quick.ps1", "$dir\spawn-RUNNER486.ps1", "$dir\sleeper-RUNNER486.ps1" -Force -ErrorAction SilentlyContinue
"SELFTEST_DONE"
