# Builds the verifier example in VM A from the source archive w6-srcN.tgz the host put in the relay (git archive of the committed tree, made by build.sh,
# which refuses a tree with changes). N is the build number and COMMIT the commit the archive was made from; the build writes both, with the SHA-256 of the
# binary it made, to verifyN.exe.built-from, and every cycle job reads that record and refuses a binary that is not the one built (Built-From in w6common.ps1).
$ProgressPreference='SilentlyContinue'; $ErrorActionPreference='Stop'
$N='@@N@@'; $Commit='@@COMMIT@@'; $w='C:\sq\w6'
# The number and the commit go into paths and a record: only what build.sh checks is accepted here too.
if ($N -notmatch '^[0-9]{1,6}$') { throw "BUILD_REFUSED bad build number [$N]" }
if ($Commit -notmatch '^[0-9a-f]{40}$') { throw "BUILD_REFUSED bad commit [$Commit]" }
New-Item -ItemType Directory -Force $w | Out-Null
$d="$w\src$N"
# Nothing of an earlier build with this number survives: the old binary, its record and the cargo output are deleted before cargo runs, so a failed build
# can never leave a binary that is then recorded with the new commit.
$ex="$w\target\x86_64-pc-windows-msvc\release\examples\verify_windows_standard.exe"
foreach ($old in "$w\verify$N.exe", "$w\verify$N.exe.built-from", "$w\build$N.log", $ex) { if (Test-Path -LiteralPath $old -PathType Leaf) { Remove-Item -LiteralPath $old -Force } }
if (Test-Path -LiteralPath $d -PathType Container) { if ($d -ne "$w\src$N") { throw 'BUILD_REFUSED unexpected source folder' }; Remove-Item -LiteralPath $d -Recurse -Force }
New-Item -ItemType Directory -Force $d | Out-Null
Invoke-WebRequest "http://10.0.2.2:8765/f/w6-src$N.tgz" -OutFile "$w\src$N.tgz" -UseBasicParsing
tar -xzf "$w\src$N.tgz" -C $d
if ($LASTEXITCODE -ne 0) { throw 'BUILD_FAILED the source archive did not unpack' }
# the guest clock differs from the host's: touch every source file so cargo rebuilds
Get-ChildItem $d -Recurse -File | ForEach-Object { $_.LastWriteTime = Get-Date }
if(-not (Test-Path "$w\target")){ robocopy C:\sq\ct026-second\src\target "$w\target" /E /NFL /NDL /NJH /NJS /NP | Out-Null }
@"
@echo off
call C:\VSCommunity\VC\Auxiliary\Build\vcvars64.bat >nul
set "CARGO_HOME=C:\sq\cargo"
set "RUSTUP_HOME=C:\sq\rustup"
set "CARGO_BUILD_JOBS=4"
set "PATH=C:\sq\cargo\bin;%PATH%"
set "CARGO_TARGET_DIR=$w\target"
cd /d $d
cargo.exe build --release --target x86_64-pc-windows-msvc -p artcraft-launcher-native --example verify_windows_standard > $w\build$N.log 2>&1
set CARGO_EXIT=%errorlevel%
if not "%CARGO_EXIT%"=="0" (echo W6_BUILD_FAIL) else (echo W6_BUILD_PASS)
exit /b %CARGO_EXIT%
"@ | Set-Content "$w\build$N.cmd" -Encoding ASCII
& cmd.exe /c "$w\build$N.cmd" 2>&1
$cargoExit = $LASTEXITCODE
Get-Content "$w\build$N.log" -Tail 12
Remove-Item "$w\src$N.tgz" -Force
# Cargo's exit code decides: a build that failed, or that left no binary, is no build, whatever else is in the target folder.
if ($cargoExit -ne 0) { throw "BUILD_FAILED cargo exited with $cargoExit; no verifier was made" }
if (-not (Test-Path -LiteralPath $ex -PathType Leaf)) { throw 'BUILD_FAILED cargo reported success but made no verifier' }
Copy-Item -LiteralPath $ex -Destination "$w\verify$N.exe" -Force
$sha = (Get-FileHash "$w\verify$N.exe" -Algorithm SHA256).Hash.ToLower()
$line = "commit=$Commit launcher-binary-sha256=$sha"
Set-Content -Path "$w\verify$N.exe.built-from" -Value $line -Encoding ASCII
"BUILT-FROM $line"
Get-PSDrive C | % { "C_FREE_GB=$([math]::Round($_.Free/1GB,2))" }
