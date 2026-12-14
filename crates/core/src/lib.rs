//! ArtCraft Launcher core: everything that is pure data and logic.
//!
//! No I/O lives here, so the desktop shell, the web build and the tests share it unchanged:
//! the Craft App Suite catalog, version handling, GitHub release parsing, choosing the right
//! download for a platform, and turning "what's installed" plus "what's released" into a status.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

pub mod agent_control;
pub mod ai_catalog;
pub mod ai_install;
pub mod archivi_linux;
pub mod args;
pub mod auto_check;
pub mod catalog;
pub mod creator;
pub mod details;
pub mod distro;
pub mod feed;
pub mod flathub;
pub mod hosted_catalog;
pub mod linux_lot;
pub mod linux_receipts;
pub mod live_update;
pub mod mac_consent;
pub mod mac_receipts;
pub mod mcp_config;
pub mod nightly;
pub mod notices;
pub mod pending;
pub mod platform;
pub mod protocol;
pub mod release;
pub mod rollback;
pub mod shift_cards;
pub mod shift_catalog;
pub mod shift_releases;
pub mod snap;
pub mod standard;
pub mod status;
pub mod time;
pub mod verified_versions;
pub mod version;
pub mod windows_generic;
pub mod windows_setups;
pub mod windows_zips;

pub use catalog::{CraftApp, SUITE};
pub use platform::{Arch, Os, PackageKind, Platform};
pub use release::{Asset, Release};
pub use status::{AppStatus, InstallSource, Installed, Latest, LeftAlone, UnknownOrigin};

pub mod curated;

pub mod automation;

pub mod shifter;

pub mod kits;

pub mod classifica;

#[cfg(test)]
mod funzioni;

pub mod explain;

/// Scoped overrides for integration tests; never present in ordinary product builds.
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub mod test_windows {
    use std::cell::Cell;

    thread_local! { static GENERIC_APP: Cell<Option<&'static str>> = const { Cell::new(None) }; }

    /// Restore the previous test-only Windows policy when the scenario ends.
    pub struct GenericAppGuard(Option<&'static str>, std::marker::PhantomData<std::rc::Rc<()>>);

    impl Drop for GenericAppGuard {
        fn drop(&mut self) {
            GENERIC_APP.with(|current| current.set(self.0));
        }
    }

    /// Treat only `id` as a generic Windows app on this test thread.
    pub fn generic_app(id: &'static str) -> GenericAppGuard {
        GenericAppGuard(GENERIC_APP.with(|current| current.replace(Some(id))), std::marker::PhantomData)
    }

    pub(crate) fn matches(id: &str) -> bool {
        GENERIC_APP.with(|current| current.get() == Some(id))
    }
}
