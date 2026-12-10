# runner-timeout-secs: 1500
# Prova canali terzi con hash: installa e rimuove cloudcompare dal file indicato dal
# manifest winget (dentro il dominio dell'autore, con SHA-256), come utente standard W7Std.
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\sq\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\sq\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A: this script only runs in the disposable VM A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
$W = 'C:\sq\w7'; New-Item -ItemType Directory -Force $W, "$W\out" | Out-Null
$commonSha = 'c1f4824fd9e652e01bc7801f614a348ea32e90c74e0d0ceaeb82b9d5e1da9611'
if (-not (Test-Path "$W\w7common.ps1") -or (Get-FileHash "$W\w7common.ps1" -Algorithm SHA256).Hash.ToLower() -ne $commonSha) { Invoke-WebRequest 'http://10.0.2.2:8765/f/w7-common.ps1' -OutFile "$W\w7common.ps1" -UseBasicParsing }
if ((Get-FileHash "$W\w7common.ps1" -Algorithm SHA256).Hash.ToLower() -ne $commonSha) { throw 'COMMON_SHA_MISMATCH: w7common.ps1 is not the file this proof was made with' }
. ([scriptblock]::Create([IO.File]::ReadAllText("$W\w7common.ps1")))
$T = 'C:\sq\terzi'; New-Item -ItemType Directory -Force $T | Out-Null
Invoke-WebRequest 'http://10.0.2.2:8765/f/terzi-vws.exe' -OutFile "$T\vws.exe" -UseBasicParsing
Invoke-WebRequest 'http://10.0.2.2:8765/f/terzi-entry-cloudcompare.json' -OutFile "$T\entry.json" -UseBasicParsing
Invoke-WebRequest 'http://10.0.2.2:8765/f/terzi-rel-cloudcompare.json' -OutFile "$T\release.json" -UseBasicParsing
Std-Ensure
"STD_USER_READY $StdUser"
Set-Content "$T\run.cmd" "@echo off`r`nset SHIFT_WINDOWS_MSI_QA=disposable-vm`r`nset SHIFT_STANDARD_ENTRY=$T\entry.json`r`nset SHIFT_STANDARD_RELEASE=$T\release.json`r`n`"$T\vws.exe`" %*`r`n"
"BEFORE keys: " + ((Std-Uninstall-Keys | ForEach-Object { $_.Key + '/' + $_.DisplayName }) -join '; ')
$code = Std-Run "$T\run.cmd cloudcompare detect > $T\detect-before.log 2>&1" 300
"DETECT_BEFORE_EXIT: $code"; Get-Content "$T\detect-before.log" -Raw
$code = Std-Run "$T\run.cmd cloudcompare install > $T\install.log 2>&1" 1200
"INSTALL_EXIT: $code"; Get-Content "$T\install.log" -Raw
"AFTER_INSTALL keys: " + ((Std-Uninstall-Keys | ForEach-Object { $_.Key + '/' + $_.DisplayName }) -join '; ')
$code = Std-Run "$T\run.cmd cloudcompare detect > $T\detect-after.log 2>&1" 300
"DETECT_AFTER_EXIT: $code"; Get-Content "$T\detect-after.log" -Raw
$code = Std-Run "$T\run.cmd cloudcompare uninstall > $T\uninstall.log 2>&1" 1200
"UNINSTALL_EXIT: $code"; Get-Content "$T\uninstall.log" -Raw
"AFTER_UNINSTALL keys: " + ((Std-Uninstall-Keys | ForEach-Object { $_.Key + '/' + $_.DisplayName }) -join '; ')
'== DONE cloudcompare'
