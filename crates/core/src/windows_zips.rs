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
pub const APPS: &[(&str, &str, bool, &str)] = &[("restic-browser", "emuell/restic-browser", false, ""), ("upscayl", "upscayl/upscayl", true, "")];

pub const RECEIPTS: &[Receipt] = &[
    Receipt {
        repo: "upscayl/upscayl",
        tag: "v2.11.5",
        name: "upscayl-2.11.5-win.zip",
        size: 266_427_610,
        sha256: "48733847804d4534b4f35239a1f0513ec86669e0c78b936cdf7c01ec2ff9a966",
    },
    Receipt {
        repo: "upscayl/upscayl",
        tag: "v2.15.0",
        name: "upscayl-2.15.0-win.zip",
        size: 304_247_780,
        sha256: "6aa2f137ce45bac3877c5634bb0829f398ed757cbf4a72ccdef12b7473407823",
    },
    Receipt {
        repo: "emuell/restic-browser",
        tag: "v0.3.2",
        name: "Restic-Browser-v0.3.2-windows.zip",
        size: 2_623_106,
        sha256: "62603e4629895591caec57310a14ee1eaadd641bae08fde5de332062046d253d",
    },
    Receipt {
        repo: "emuell/restic-browser",
        tag: "v0.3.3",
        name: "Restic-Browser-v0.3.3-windows.zip",
        size: 4_137_452,
        sha256: "1a5315992e58cef937278482ed9363c95d72154c908ed53f0fc94b50635989ef",
    },
];

/// The repository, the `.0` spelling and the executable name of an app with a reviewed ZIP.
pub fn recipe_of(id: &str) -> Option<(&'static str, bool, &'static str)> {
    APPS.iter().find(|(app, ..)| *app == id).map(|(_, repo, zero, exe)| (*repo, *zero, *exe))
}

/// The receipts of one release, as `(name, size, sha256)`.
pub fn for_release(repo: &str, tag: &str) -> impl Iterator<Item = (&'static str, u64, &'static str)> {
    let (repo, tag) = (repo.to_owned(), tag.to_owned());
    RECEIPTS.iter().filter(move |receipt| receipt.repo == repo && receipt.tag == tag).map(|receipt| (receipt.name, receipt.size, receipt.sha256))
}
