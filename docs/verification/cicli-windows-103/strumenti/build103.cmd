@echo off
call C:\VSCommunity\VC\Auxiliary\Build\vcvars64.bat >nul
set "CARGO_HOME=C:\sq\cargo"
set "RUSTUP_HOME=C:\sq\rustup"
set "CARGO_BUILD_JOBS=7"
set "PATH=C:\sq\cargo\bin;%PATH%"
set "CARGO_TARGET_DIR=C:\sq\w103\target"
cd /d C:\sq\w103\src
cargo.exe build --locked --release --target x86_64-pc-windows-msvc -p artcraft-launcher-native --example verify_windows_msi
if errorlevel 1 (echo W103_BUILD_FAIL) else (echo W103_BUILD_PASS)
cargo.exe clippy --locked --target x86_64-pc-windows-msvc -p artcraft-launcher-core -- -D warnings
if errorlevel 1 (echo W103_CORE_CLIPPY_FAIL) else (echo W103_CORE_CLIPPY_PASS)
cargo.exe clippy --locked --no-deps --target x86_64-pc-windows-msvc -p artcraft-launcher-native --example verify_windows_msi -- -D warnings
if errorlevel 1 (echo W103_CLIPPY_FAIL) else (echo W103_CLIPPY_PASS)
