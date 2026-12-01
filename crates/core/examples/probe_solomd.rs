use artcraft_launcher_core::{Arch, Os, Platform};
fn main() {
    for (id, tag, name, size, sha) in [
        ("solomd","v5.4.6","SoloMD_5.4.6_universal.dmg",32661129u64,"98ffdd1c7d051a60268f75cc2899625078acbca2c038ff48d0a83ea203bacd95"),
        ("dashbeam","v0.7.1","DashBeam_0.7.1_aarch64.dmg",16561796u64,"f28bd7219be1670db9b804257ca2ec1f5fa0a2ba6b1b92fe23f975eec4df68af"),
        ("koharu","0.102.1","koharu_0.102.1_aarch64.dmg",207133174u64,"971f57d6e22da47fa0df50f50d8334709e4a94319e794feb46daffb684d5ef26"),
    ] {
        let app = artcraft_launcher_core::CraftApp::by_id(id).unwrap();
        println!("{id} team={:?} kind={:?} parsed={:?}", app.mac_team, app.mac_package_kind(), artcraft_launcher_core::platform::parse_asset_name(name, &[id]));
        let rel = artcraft_launcher_core::release::Release {
            tag: tag.into(), version: artcraft_launcher_core::version::parse(tag.trim_start_matches('v')), prerelease: false, name: String::new(), published_at: None, notes: String::new(), newer_without_package: None,
            html_url: format!("https://github.com/{}/releases/tag/{tag}", app.repo),
            assets: vec![artcraft_launcher_core::release::Asset { name: name.into(), size, sha256: Some(sha.into()), url: format!("https://github.com/{}/releases/download/{tag}/{name}", app.repo) }],
            ..Default::default()
        };
        // version field is private? try pick via platform
        let picked = artcraft_launcher_core::platform::pick_asset(&rel, &[id], Platform{os:Os::MacOs, arch:Arch::Arm64}, &[app.mac_package_kind()]);
        println!("  pick={picked:?} version={:?}", rel.version);
    }
}
