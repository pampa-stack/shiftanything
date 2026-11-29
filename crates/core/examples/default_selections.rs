//! Print the default feature selection of every SH*FTER profile as JSON, so `tools/prove_coppie.py verifica-selezioni` can check that its
//! Python copy of `Profile::default_selection` agrees with the Rust one on the real data.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
fn main() -> Result<(), String> {
    let data = artcraft_launcher_core::shifter::data()?;
    let selections: std::collections::BTreeMap<_, _> =
        data.profiles.iter().map(|profile| (profile.id.clone(), profile.default_selection())).collect();
    println!("{}", serde_json::to_string(&selections).map_err(|error| error.to_string())?);
    Ok(())
}
