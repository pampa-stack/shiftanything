@echo off
call C:\VSCommunity\VC\Auxiliary\Build\vcvars64.bat >nul
set "CARGO_HOME=C:\sq\cargo"
set "RUSTUP_HOME=C:\sq\rustup"
set "CARGO_BUILD_JOBS=3"
set "PATH=C:\sq\cargo\bin;%PATH%"
set "CARGO_TARGET_DIR=C:\sq\target"
cd /d C:\sq\wax\src
cargo.exe build --locked --release --target x86_64-pc-windows-msvc -p artcraft-launcher-native --example verify_windows_msi
if errorlevel 1 (echo WAX_BUILD_FAIL) else (echo WAX_BUILD_PASS)
cargo.exe clippy --locked --target x86_64-pc-windows-msvc -p artcraft-launcher-core -- -D warnings
if errorlevel 1 (echo WAX_CORE_CLIPPY_FAIL) else (echo WAX_CORE_CLIPPY_PASS)
cargo.exe clippy --locked --no-deps --target x86_64-pc-windows-msvc -p artcraft-launcher-native --example verify_windows_msi -- -D warnings
if errorlevel 1 (echo WAX_CLIPPY_FAIL) else (echo WAX_CLIPPY_PASS)
