//! Copy it into crates/core/examples/ to run it, and remove it after (it is not part of the build): recipe_platform_verified for every catalog app on every platform.
fn main() {
    use artcraft_launcher_core::{Arch, Os, Platform, curated, platform};
    for app in curated::apps() {
        let recipe = curated::NATIVE_APPS.iter().find(|recipe| recipe.id == app.id);
        let stems: Vec<&str> = recipe.map_or_else(|| vec![app.id.as_str()], |recipe| recipe.stems().collect());
        let mut line = app.id.to_string();
        for os in [Os::MacOs, Os::Windows, Os::Linux] {
            for arch in [Arch::Arm64, Arch::X64] {
                line.push_str(&format!(" {}", u8::from(platform::recipe_platform_verified(&stems, Platform { os, arch }))));
            }
        }
        println!("{line}");
    }
}
