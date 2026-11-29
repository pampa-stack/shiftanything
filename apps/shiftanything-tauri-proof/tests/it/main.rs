//! The programs `pkexec` runs, started the way `pkexec` starts them.
#![cfg(target_os = "linux")]
use std::process::Command;

const PACKAGE_CHANGED_EXIT_CODE: i32 = 65;

/// The root half checks its arguments before it opens, copies or installs anything, so it can run here
/// without root: a hash that is not a SHA-256 stands for a package that no longer matches the signed one.
#[test]
fn a_package_that_does_not_match_the_signed_hash_exits_with_its_own_code() -> Result<(), std::io::Error> {
    let output = Command::new(env!("CARGO_BIN_EXE_shiftanything-tauri-proof"))
        .args(["--install-update-deb", "/nonexistent/shiftanything.deb", "not-a-sha256", "0.22.0"])
        .output()?;
    assert_eq!(output.status.code(), Some(PACKAGE_CHANGED_EXIT_CODE), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stderr).contains("package_changed"));
    Ok(())
}
