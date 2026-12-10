//! The receipted files the cards weigh (#324), from the receipts in `linux_lot`,
//! `linux_receipts` and `mac_receipts` plus the reviewed Windows installers resolved from
//! the real tags of `curated.json` and `verified-versions.json`: the card of a release with
//! a receipt weighs that file, the one Install takes; without a receipt no file is
//! installable and the card keeps its interval. `tools/aggiorna_release.py` reads the file;
//! a test fails when it drifts.
//!
//! ```sh
//! cargo run -q -p artcraft-launcher-core --example card_weights > crates/core/card-weights.json
//! ```
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

fn main() -> Result<(), String> {
    let exact: Vec<serde_json::Value> = artcraft_launcher_core::platform::card_exact()
        .into_iter()
        .map(|receipt| {
            serde_json::json!({
                "id": receipt.id,
                "platform": receipt.system,
                "tag": receipt.tag,
                "name": receipt.name,
                "size": receipt.size,
                "kind": format!("{:?}", receipt.kind),
            })
        })
        .collect();
    let document = serde_json::json!({"schema": 1, "exact": exact});
    println!("{}", serde_json::to_string_pretty(&document).map_err(|error| error.to_string())?);
    Ok(())
}
