# runner-timeout-secs: 900
# Guard: this script runs only in the disposable VM A (marker file written by 0-marca-vm-a.ps1 + the machine name), before anything is downloaded or touched.
$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\sq\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\sq\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A: this script only runs in the disposable VM A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
$W = 'C:\sq\w7'; New-Item -ItemType Directory -Force $W, "$W\out" | Out-Null
# w7common.ps1 (from the relay, loopback on the host) is run only when its SHA-256 is the one this proof was made with; it makes the standard user W7Std
# (a random password kept in memory only, never in a file or a command line).
$commonSha = 'c1f4824fd9e652e01bc7801f614a348ea32e90c74e0d0ceaeb82b9d5e1da9611'
if (-not (Test-Path "$W\w7common.ps1") -or (Get-FileHash "$W\w7common.ps1" -Algorithm SHA256).Hash.ToLower() -ne $commonSha) { Invoke-WebRequest 'http://10.0.2.2:8765/f/w7-common.ps1' -OutFile "$W\w7common.ps1" -UseBasicParsing }
if ((Get-FileHash "$W\w7common.ps1" -Algorithm SHA256).Hash.ToLower() -ne $commonSha) { throw 'COMMON_SHA_MISMATCH: w7common.ps1 is not the file this proof was made with' }
$Exe='x'; $ExpectBuilt='x'; $App='x'; $Proc='ShiftAnything'; $Exes=@(); $Names=@(); $Prefix=$null; $Extra=@(); $Like='x'; $ForceClose=$false; $Also=@()
. ([scriptblock]::Create([IO.File]::ReadAllText("$W\w7common.ps1")))
$AppDir = 'C:\Users\W7Std\AppData\Local\ShiftAnything'; $AppExe = "$AppDir\ShiftAnything.exe"
# Only the launcher process of the user W7Std, started from its own folder: the processes of any other user are never touched.
function W7-Launchers { @(Get-CimInstance Win32_Process -Filter "Name='ShiftAnything.exe'" | Where-Object { $_.ExecutablePath -like "$AppDir\*" -and (Invoke-CimMethod -InputObject $_ -MethodName GetOwner).User -eq 'W7Std' }) }
# The standard user is ours only if Std-Ensure made it (its description); otherwise nothing here uses it.
function W7-Mine { $u = Get-LocalUser -Name W7Std -ErrorAction SilentlyContinue; return ($u -and $u.Description -eq 'Standard user of lot W7 cycles') }
# Its registry hive is read only when it is already loaded (the launcher runs as that user); nobody else's NTUSER.DAT is ever loaded.
function W7-Hive { $sid = (Get-LocalUser -Name W7Std).SID.Value; cmd /c "reg query HKU\$sid >nul 2>nul"; if ($LASTEXITCODE -eq 0) { return "HKU\$sid" } else { return $null } }
$setupSha = '61c638ac9a91c0d19abb75355393a0e5bf3dd8868af506457011ce9853849a77'   # SHA256SUMS.txt of release v0.25.0, line of ShiftAnything-0.25.0-windows-x64-setup.exe
Invoke-WebRequest 'http://10.0.2.2:8765/f/p497-setup25.exe' -OutFile "$W\setup25.exe" -UseBasicParsing
$h = (Get-FileHash "$W\setup25.exe" -Algorithm SHA256).Hash.ToLower()
"SETUP_SHA256=$h"
if ($h -ne $setupSha) { throw "SETUP_SHA_MISMATCH: expected $setupSha, got $h; the setup is not run" }
'SETUP_SHA256_OK equal to SHA256SUMS.txt of v0.25.0'
Std-Ensure
"STD_USER_READY $StdUser mine=$(W7-Mine)"
"BEFORE keys: " + ((Std-Uninstall-Keys | % { $_.Key + '/' + $_.DisplayName }) -join '; ')
$t = Get-Date
$code = Std-Run ('"' + "$W\setup25.exe" + '" /S') 600
"SETUP_EXIT=$code SECONDS=$([math]::Round(((Get-Date) - $t).TotalSeconds,1))"
"AFTER keys: " + ((Std-Uninstall-Keys | % { $_.Key + '/' + $_.DisplayName }) -join '; ')
if (-not (Test-Path -LiteralPath $AppExe)) { throw "SETUP_NO_PROGRAM: $AppExe is missing after the setup (profile folders of W7Std: $((Get-ChildItem C:\Users -Directory -Filter 'W7Std*' | % { $_.Name }) -join ', '))" }
"EXE=$AppExe exists=$(Test-Path -LiteralPath $AppExe) FILE_VERSION=$((Get-Item -LiteralPath $AppExe).VersionInfo.FileVersion) SHA256=$((Get-FileHash -LiteralPath $AppExe -Algorithm SHA256).Hash.ToLower())"
