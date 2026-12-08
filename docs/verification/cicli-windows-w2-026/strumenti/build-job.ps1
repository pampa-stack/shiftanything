# Builds the verifier example in VM A from the source archive w2-srcN.tgz the host put in the relay (git archive of the committed tree, made by build.sh,
# which refuses a tree with changes). N is the build number and COMMIT the commit the archive was made from; the build writes both, with the SHA-256 of the
# binary it made, to verifyN.built-from, and every cycle job reads that record and refuses a binary that is not the one built (Built-From in w2common.ps1).
$ProgressPreference='SilentlyContinue'; $ErrorActionPreference='Stop'
$N='@@N@@'; $Commit='@@COMMIT@@'; $w='C:\sq\w2'; New-Item -ItemType Directory -Force $w | Out-Null
$d="$w\src$N"
if(Test-Path -LiteralPath $d){ Remove-Item -LiteralPath $d -Recurse -Force }
New-Item -ItemType Directory -Force $d | Out-Null
Invoke-WebRequest "http://10.0.2.2:8765/f/w2-src$N.tgz" -OutFile "$w\src$N.tgz" -UseBasicParsing
tar -xzf "$w\src$N.tgz" -C $d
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
cargo.exe build --release --target x86_64-pc-windows-msvc -p artcraft-launcher-native --example verify_windows_msi > $w\build$N.log 2>&1
if errorlevel 1 (echo W2_BUILD_FAIL) else (echo W2_BUILD_PASS)
"@ | Set-Content "$w\build$N.cmd" -Encoding ASCII
& cmd.exe /c "$w\build$N.cmd" 2>&1
Get-Content "$w\build$N.log" -Tail 12
Remove-Item "$w\src$N.tgz" -Force
$ex="$w\target\x86_64-pc-windows-msvc\release\examples\verify_windows_msi.exe"
if(Test-Path $ex){ Copy-Item $ex "$w\verify$N.exe" -Force
  $sha = (Get-FileHash "$w\verify$N.exe" -Algorithm SHA256).Hash.ToLower()
  $line = "commit=$Commit launcher-binary-sha256=$sha"
  Set-Content -Path "$w\verify$N.built-from" -Value $line -Encoding ASCII
  "BUILT-FROM $line" }
Get-PSDrive C | % { "C_FREE_GB=$([math]::Round($_.Free/1GB,2))" }
