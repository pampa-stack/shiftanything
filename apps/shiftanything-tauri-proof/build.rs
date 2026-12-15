use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

fn main() {
    // The test download endpoint must never ship: debug assertions alone are not a safe line (a release
    // profile can switch them on), so the build script also refuses it in the release profile.
    assert!(
        std::env::var_os("CARGO_FEATURE_CATALOG_TEST_ENDPOINT").is_none() || std::env::var("PROFILE").as_deref() != Ok("release"),
        "the catalog-test-endpoint feature must not be enabled in a release build"
    );
    check_catalog();
    check_update_key();
    // Signed launcher updates exist where an installed package can be replaced safely.
    println!("cargo::rustc-check-cfg=cfg(signed_updates)");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if os == "macos" || os == "linux" || (os == "windows" && std::env::var_os("CARGO_FEATURE_WINDOWS_LIFECYCLE").is_some()) {
        println!("cargo::rustc-cfg=signed_updates");
    }
    // Windows does not allow * in file names: tauri.windows.conf.json is the one source of the Windows product name,
    // which the NSIS setup uses for the install folder and the uninstall registry key.
    println!("cargo:rerun-if-changed=tauri.windows.conf.json");
    let windows = fs::read_to_string("tauri.windows.conf.json").expect("read Windows Tauri config");
    let windows = serde_json::from_str::<serde_json::Value>(&windows).expect("parse Windows Tauri config");
    let product = windows["productName"].as_str().expect("Windows productName");
    assert_eq!(windows["mainBinaryName"].as_str(), Some(product), "Windows mainBinaryName must equal productName");
    println!("cargo::rustc-env=SHIFT_WINDOWS_PRODUCT={product}");
    tauri_build::build()
}

/// A launcher trusts the update key compiled into it, so a package built with a stale or mistyped key could never
/// update again. When a build sets the key, it must be the one `packaging/updater-public-key.txt` records.
fn check_update_key() {
    let path = "../../packaging/updater-public-key.txt";
    println!("cargo:rerun-if-changed={path}");
    println!("cargo:rerun-if-env-changed=SHIFT_LAUNCHER_UPDATE_PUBKEY");
    if let Some(compiled) = std::env::var_os("SHIFT_LAUNCHER_UPDATE_PUBKEY") {
        let expected = fs::read_to_string(path).expect("read updater public key");
        assert!(
            compiled.to_str().map(str::trim) == Some(expected.trim()),
            "SHIFT_LAUNCHER_UPDATE_PUBKEY differs from {path}: build with the current updater key"
        );
    }
}

fn check_catalog() {
    let catalog_path = "../../crates/core/curated.json";
    println!("cargo:rerun-if-changed={catalog_path}");
    let catalog = fs::read_to_string(catalog_path).expect("read Rust catalog");
    let apps = serde_json::from_str::<Vec<serde_json::Value>>(&catalog).expect("parse Rust catalog");
    let mut ids: BTreeSet<_> = apps.iter().map(|app| app["id"].as_str().expect("app ID")).collect();
    assert_eq!(ids.len(), apps.len(), "duplicate app ID in Rust catalog");
    // The AI section (#115) is drawn into the same pages: its entries have a card, a row and a detail template too.
    let ai_path = "../../crates/core/ai.json";
    println!("cargo:rerun-if-changed={ai_path}");
    let ai = fs::read_to_string(ai_path).expect("read AI catalog");
    let ai = serde_json::from_str::<serde_json::Value>(&ai).expect("parse AI catalog");
    let ai_entries = ai["entries"].as_array().expect("AI entries");
    let ai_ids: Vec<&str> = ai_entries.iter().map(|entry| entry["id"].as_str().expect("AI entry ID")).collect();
    for id in &ai_ids {
        assert!(ids.insert(*id), "AI entry {id} has the ID of an app or of another entry");
    }

    for name in ["index", "it", "en"] {
        let path = format!("frontend/{name}.html");
        println!("cargo:rerun-if-changed={path}");
        let page = fs::read_to_string(&path).expect("read catalog page");
        let prefix = " data-app=\"";
        let mut actual = BTreeMap::new();
        for entry in page.split(prefix).skip(1) {
            let (id, _) = entry.split_once('"').expect("catalog element ID");
            *actual.entry(id).or_insert(0) += 1;
        }
        let expected = ids.iter().map(|&id| (id, 2)).collect();
        assert!(
            actual == expected,
            "{path} disagrees with the Rust catalog at {prefix}. Refresh with tools/export_tauri_proof.py <design-dir> --catalog-only."
        );
        // The detail templates are not in the page (#704): it lists their IDs, and they load from frontend/details/ when one opens.
        assert!(!page.contains("<template id=\"app-detail-"), "{path} holds detail templates: run tools/dettagli_a_parte.py");
        let list_start = page.find("data-detail-ids>").expect("detail ID list in the page") + "data-detail-ids>".len();
        let list_end = page[list_start..].find("</script>").expect("end of the detail ID list") + list_start;
        let listed = serde_json::from_str::<Vec<String>>(&page[list_start..list_end]).expect("parse the detail ID list");
        let listed: BTreeSet<&str> = listed.iter().map(String::as_str).collect();
        assert!(
            listed == ids,
            "{path} lists other detail IDs than the Rust catalog. Refresh with tools/export_tauri_proof.py <design-dir> --catalog-only."
        );
    }
}
