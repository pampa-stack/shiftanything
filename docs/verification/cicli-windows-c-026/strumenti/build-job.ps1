# Builds the verifier example in VM A from a source archive the host put in the relay: SRC is the archive name (c026-srcN.tgz), N the build number.
$ProgressPreference='SilentlyContinue'; $ErrorActionPreference='Stop'
$N='@@N@@'; $w='C:\sq\ct026-c'; New-Item -ItemType Directory -Force $w\pkg | Out-Null
$d="$w\src$N"
if(Test-Path -LiteralPath $d){ Remove-Item -LiteralPath $d -Recurse -Force }
New-Item -ItemType Directory -Force $d | Out-Null
Invoke-WebRequest "http://10.0.2.2:8765/f/c026-src$N.tgz" -OutFile "$w\src$N.tgz" -UseBasicParsing
tar -xzf "$w\src$N.tgz" -C $d
# the guest clock differs from the host's: touch every source file so cargo rebuilds
Get-ChildItem $d -Recurse -File | ForEach-Object { $_.LastWriteTime = Get-Date }
@"
@echo off
call C:\VSCommunity\VC\Auxiliary\Build\vcvars64.bat >nul
set "CARGO_HOME=C:\sq\cargo"
set "RUSTUP_HOME=C:\sq\rustup"
set "CARGO_BUILD_JOBS=3"
set "PATH=C:\sq\cargo\bin;%PATH%"
set "CARGO_TARGET_DIR=C:\sq\ct026-second\src\target"
cd /d $d
cargo.exe build --release --target x86_64-pc-windows-msvc -p artcraft-launcher-native --example verify_windows_msi > $w\build$N.log 2>&1
if errorlevel 1 (echo C026_BUILD_FAIL) else (echo C026_BUILD_PASS)
"@ | Set-Content "$w\build$N.cmd" -Encoding ASCII
& cmd.exe /c "$w\build$N.cmd" 2>&1
Get-Content "$w\build$N.log" -Tail 8
Remove-Item "$w\src$N.tgz" -Force
Copy-Item 'C:\sq\ct026-second\src\target\x86_64-pc-windows-msvc\release\examples\verify_windows_msi.exe' "$w\verify$N.exe" -Force
Get-PSDrive C | % { "C_FREE_GB=$([math]::Round($_.Free/1GB,2))" }
