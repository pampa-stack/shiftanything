// Probe for #123 (copy it into crates/core/examples to run it): does the newest REAL release, and a never-seen bump of it, get picked?
use artcraft_launcher_core::platform::{pick_asset, recipe_platform_verified};
use artcraft_launcher_core::release::parse_github_release;
use artcraft_launcher_core::{Arch, Os, PackageKind, Platform};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mac = Platform { os: Os::MacOs, arch: Arch::Arm64 };
    let linux = Platform { os: Os::Linux, arch: Arch::X64 };
    let apps = artcraft_launcher_core::hosted_catalog::apps();
    if args[1] == "list" {
        for app in apps {
            let repo = app.release_repository();
            if repo.contains('/') {
                println!("{}\t{}", app.id, repo);
            }
        }
        return;
    }
    let dir = std::path::Path::new(&args[2]);
    for app in apps {
        let repo = app.release_repository();
        let Ok(body) = std::fs::read_to_string(dir.join(format!("{}.json", app.id))) else { continue };
        let Ok(real) = parse_github_release(&body, repo) else { continue };
        let Some(version) = real.version.clone() else { continue };
        let _ = version;
        // The version as the tag writes it (two-part versions and prefixes included), last number plus one.
        let start = real.tag.find(|c: char| c.is_ascii_digit()).unwrap_or(0);
        let old = real.tag[start..].to_string();
        let digits_end = old.rfind(|c: char| c.is_ascii_digit()).map_or(0, |i| i + 1);
        let digits_start = old[..digits_end].rfind(|c: char| !c.is_ascii_digit()).map_or(0, |i| i + 1);
        let last: u64 = old[digits_start..digits_end].parse().unwrap_or(0);
        let new = format!("{}{}{}", &old[..digits_start], last + 1, &old[digits_end..]);
        let bumped_body = body.replace(&old, &new);
        let Ok(bumped) = parse_github_release(&bumped_body, repo) else { continue };
        let stems: Vec<&str> = app.stems().collect();
        for (label, platform) in [("linux", linux), ("mac", mac)] {
            if !recipe_platform_verified(&stems, platform) {
                continue;
            }
            let kinds: Vec<PackageKind> =
                platform.download_kinds().iter().copied().chain([PackageKind::TarXz]).filter(|k| app.installs(*k)).collect();
            let real_pick = pick_asset(&real, &stems, platform, &kinds).map(|(a, k)| format!("{k:?}:{}", a.name));
            let bump_pick = pick_asset(&bumped, &stems, platform, &kinds).map(|(a, k)| format!("{k:?}:{}", a.name));
            println!(
                "PROBE\t{label}\t{}\t{repo}\t{}\treal={}\tbumped={}",
                app.id,
                real.tag,
                real_pick.as_deref().unwrap_or("-"),
                bump_pick.as_deref().unwrap_or("-")
            );
        }
    }
}
