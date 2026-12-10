//! Receipts of the Windows x64 portable ZIPs whose cycle has passed (Windows C lot, 0.26).
//!
//! The same rule as the Windows MSIs, [`crate::linux_receipts`] and [`crate::mac_receipts`], written in
//! `docs/install-sources.md`: a version is installed on Windows only with a receipt for its package (file name,
//! size, SHA-256), added in the same change that records its cycle (install the previous version, open, update,
//! open, remove, with the app's own data kept). The logs are in `docs/verification/cicli-windows-c-026/<app>/`.
//! The executable at the root of the ZIP, after a single wrapper folder is flattened, is `<id>.exe`.

/// One reviewed ZIP: exact repository, release tag, file name, size and SHA-256.
pub struct Receipt {
    pub repo: &'static str,
    pub tag: &'static str,
    pub name: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// The apps that install on Windows x64 from a reviewed portable ZIP: catalog id, repository, whether the
/// executable reports its version with a trailing `.0` (`2.0.0.0` for `2.0.0`), and the executable's name when it is
/// not `<id>.exe` (empty otherwise).
pub const APPS: &[(&str, &str, bool, &str)] = &[];

pub const RECEIPTS: &[Receipt] = &[];

/// The repository, the `.0` spelling and the executable name of an app with a reviewed ZIP.
pub fn recipe_of(id: &str) -> Option<(&'static str, bool, &'static str)> {
    APPS.iter().find(|(app, ..)| *app == id).map(|(_, repo, zero, exe)| (*repo, *zero, *exe))
}

/// The receipts of one release, as `(name, size, sha256)`.
pub fn for_release(repo: &str, tag: &str) -> impl Iterator<Item = (&'static str, u64, &'static str)> {
    let (repo, tag) = (repo.to_owned(), tag.to_owned());
    RECEIPTS.iter().filter(move |receipt| receipt.repo == repo && receipt.tag == tag).map(|receipt| (receipt.name, receipt.size, receipt.sha256))
}
