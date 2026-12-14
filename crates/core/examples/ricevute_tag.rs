//! Prints, as JSON, every release the receipt tables of the core name: `{ "owner/repo": ["tag", ...] }`, sorted.
//! The release feed generator (`tools/feed_rilasci.py`, #661) keeps these releases whatever its window. No network.
//! Run: `cargo run -p artcraft-launcher-core --example ricevute_tag`
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
fn main() -> Result<(), String> {
    let tags = artcraft_launcher_core::release::receipt_tags();
    println!("{}", serde_json::to_string_pretty(&tags).map_err(|error| error.to_string())?);
    Ok(())
}
