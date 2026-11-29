//! Prints the Kits ranking report that `tools/mcp_catalogo.py` serves (`crates/core/classifica.json`).
//! Regenerate: `cargo run -p artcraft-launcher-core --example classifica > crates/core/classifica.json`
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
fn main() -> Result<(), String> {
    let report = artcraft_launcher_core::classifica::build()?;
    println!("{}", serde_json::to_string_pretty(&report).map_err(|error| error.to_string())?);
    Ok(())
}
