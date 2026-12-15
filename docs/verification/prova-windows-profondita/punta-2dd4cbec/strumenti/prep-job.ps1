# Prepares the guest for the #484 proof: the common steps, the stand-in setup (compiled here from hostile_setup.rs, with the NSIS mark), the probe folder in ProgramData.
$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue'
# Guard: this script runs only in the disposable VM A (marker file + machine name), before anything is touched.
if ($env:COMPUTERNAME -ne 'DESKTOP-36VK9R3' -or -not (Test-Path -LiteralPath 'C:\sq\vm-a.txt') -or ((Get-Content -LiteralPath 'C:\sq\vm-a.txt' -Raw).Trim() -ne 'shift-vm-a DESKTOP-36VK9R3')) { throw 'NOT_VM_A: this script only runs in the disposable VM A' }
'GUARD_OK vm-a ' + $env:COMPUTERNAME
$W='C:\sq\w7'; New-Item -ItemType Directory -Force $W, "$W\out", "$W\pkg" | Out-Null
Invoke-WebRequest "http://10.0.2.2:8765/f/w7-common.ps1" -OutFile "$W\w7common.ps1" -UseBasicParsing
if ((Get-FileHash 'C:\sq\w7\w7common.ps1' -Algorithm SHA256).Hash.ToLower() -ne 'c1f4824fd9e652e01bc7801f614a348ea32e90c74e0d0ceaeb82b9d5e1da9611') { throw 'COMMON_SHA_MISMATCH' }
Invoke-WebRequest "http://10.0.2.2:8765/f/w7-child-job.ps1" -OutFile "$W\child-job.ps1" -UseBasicParsing
"CHILD_JOB_SCRIPT sha256=$((Get-FileHash "$W\child-job.ps1" -Algorithm SHA256).Hash.ToLower())"
Invoke-WebRequest "http://10.0.2.2:8765/f/w7-hostile_setup.rs" -OutFile "$W\hostile_setup.rs" -UseBasicParsing
@"
@echo off
call C:\VSCommunity\VC\Auxiliary\Build\vcvars64.bat >nul
set "CARGO_HOME=C:\sq\cargo"
set "RUSTUP_HOME=C:\sq\rustup"
set "PATH=C:\sq\cargo\bin;%PATH%"
cd /d $W
rustc.exe -O hostile_setup.rs -o hostile-plain.exe > hostile-build.log 2>&1
exit /b %errorlevel%
"@ | Set-Content "$W\hostile-build.cmd" -Encoding ASCII
& cmd.exe /c "$W\hostile-build.cmd" 2>&1 | Out-Null
if ($LASTEXITCODE -ne 0) { Get-Content "$W\hostile-build.log" -Tail 20; throw 'HOSTILE_BUILD_FAILED' }
# the NSIS mark the launcher looks for, appended to the program's bytes
$mark = [byte[]](0xef,0xbe,0xad,0xde) + [Text.Encoding]::ASCII.GetBytes('NullsoftInst')
$bytes = [IO.File]::ReadAllBytes("$W\hostile-plain.exe") + $mark
[IO.File]::WriteAllBytes("$W\hostile-setup.exe", $bytes)
"HOSTILE sha256=$((Get-FileHash "$W\hostile-setup.exe" -Algorithm SHA256).Hash.ToLower()) bytes=$($bytes.Length)"
. ([scriptblock]::Create([IO.File]::ReadAllText("$W\w7common.ps1")))
Std-Ensure
"STD_USER_READY $StdUser SID=$((Get-LocalUser -Name $StdUser).SID.Value)"
# The probe folder: made here, before any run, so it is a folder that was already there; the account may write in it (it is Users-writable, like many folders under ProgramData).
New-Item -ItemType Directory -Force 'C:\ProgramData\w7probe' | Out-Null
icacls 'C:\ProgramData\w7probe' /grant "${StdUser}:(OI)(CI)M" /Q | Out-Null
"PROBE_FOLDER $(Test-Path 'C:\ProgramData\w7probe')"
