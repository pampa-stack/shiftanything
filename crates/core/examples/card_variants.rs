//! The install variants and receipted files the cards weigh (#324), from the receipts in
//! `linux_lot`, `linux_receipts` and `mac_receipts`: the launcher itself keeps installing only
//! a file with a receipt for its version, while the card of a release with a receipt weighs that
//! file and the card of a newer release weighs the file of the same variant. `tools/aggiorna_release.py`
//! reads the file; a test fails when it drifts from the receipts.
//!
//! ```sh
//! cargo run -q -p artcraft-launcher-core --example card_variants > crates/core/card-variants.json
//! ```
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

fn main() -> Result<(), String> {
    let variants: Vec<serde_json::Value> = artcraft_launcher_core::platform::card_variants()
        .into_iter()
        .map(|variant| {
            serde_json::json!({
                "id": variant.id,
                "platform": variant.system,
                "prefix": variant.prefix,
                "suffix": variant.suffix,
                "kind": format!("{:?}", variant.kind),
            })
        })
        .collect();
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
    let document = serde_json::json!({"schema": 1, "variants": variants, "exact": exact});
    println!("{}", serde_json::to_string_pretty(&document).map_err(|error| error.to_string())?);
    Ok(())
}
