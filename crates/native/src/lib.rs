//! ArtCraft Launcher's desktop backend.
//!
//! [`NativeBackend`] runs every slow thing (HTTP, scanning disks, installers) on worker threads
//! and reports back through [`Event`](artcraft_launcher_core::protocol::Event)s, so the UI never
//! waits on it. Release information comes from a [`source::ReleaseSource`]: GitHub today, the
//! ArtCraft catalog API later.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

pub mod agents;
pub mod ai_automation;
pub mod ai_install;
pub mod ai_install_pinned;
pub mod backend;
pub mod desktop_entry;
pub mod detect;
pub mod downloads;
pub mod explain;
pub mod feed_throttle;
pub mod flatpak;
mod github_budget;
pub mod hosted_catalog;
pub mod http;
pub mod install;
pub mod installabili;
pub mod login;
pub mod mac_consent;
pub mod manifest;
#[cfg(any(windows, test))]
mod msi_context;
mod nightly;
mod nightly_fs;
mod nightly_lookup;
mod nightly_profile;
mod nightly_signing;
mod nightly_transaction;
mod nightly_trust;
#[cfg(unix)]
mod nightly_unix;
#[cfg(any(windows, test))]
mod nightly_windows_fence;
#[cfg(all(test, windows))]
mod nightly_windows_mechanics_tests;
pub mod notices;
pub mod packages;
pub mod paths;
pub mod pins;
#[cfg(any(windows, test))]
pub mod portable;
pub mod process;
pub mod proxy;
pub mod queue;
pub mod screenshots;
pub mod self_update;
#[cfg(any(windows, test))]
mod setup_exe;
pub mod shift_catalog;
pub mod shift_releases;
pub mod single_instance;
pub mod snap;
pub mod source;
#[cfg(any(windows, test))]
pub mod windows_generic;

pub use backend::NativeBackend;

/// Unix seconds now.
pub fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

pub mod automation;
