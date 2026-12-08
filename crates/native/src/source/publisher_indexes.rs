//! Bounded official indexes; links name versions, never supply trusted package bytes.
use artcraft_launcher_core::{
    curated,
    protocol::Source,
    release::{self, Release},
};

use crate::http::Http;

pub(super) fn source(repo: &str) -> Source {
    if repo == curated::WIRESHARK.repo {
        Source::Wireshark
    } else if repo == curated::LABPLOT.repo {
        Source::Kde
    } else {
        Source::SourceForge
    }
}

pub(super) fn releases(http: &Http, repo: &str, latest_only: bool) -> Result<Vec<Release>, String> {
    let bytes = http.get_publisher_index(repo)?.ok_or("The official release index is unavailable")?;
    let text = std::str::from_utf8(&bytes).map_err(|_| "The official release index is unreadable")?;
    parse(repo, text, latest_only)
}

fn parse(repo: &str, text: &str, latest_only: bool) -> Result<Vec<Release>, String> {
    let base = release::publisher_downloads_url(repo).ok_or("Unsupported release publisher")?;
    let mut releases = if repo == curated::WIRESHARK.repo {
        text.split("href=\"")
            .skip(1)
            .filter_map(|part| {
                let (href, _) = part.split_once('"')?;
                let version = href.strip_prefix("Wireshark%20")?.strip_suffix(".dmg")?;
                release::publisher_mac_release(repo, &format!("v{version}"))
            })
            .collect::<Vec<_>>()
    } else if repo == curated::LABPLOT.repo {
        text.split("href=\"")
            .skip(1)
            .filter_map(|part| {
                let (href, _) = part.split_once('"')?;
                let version = href.strip_prefix("labplot-")?.strip_suffix("-arm64.dmg")?;
                release::publisher_mac_release(repo, &format!("v{version}"))
            })
            .collect::<Vec<_>>()
    } else {
        text.split("<item>")
            .skip(1)
            .filter_map(|item| {
                let (body, _) = item.split_once("</item>")?;
                let (_, after) = body.split_once("<link>")?;
                let (link, _) = after.split_once("</link>")?;
                let (version, file) = link.strip_prefix(base)?.split_once('/')?;
                if file != format!("kid3-{version}-Darwin-arm64.dmg/download") {
                    return None;
                }
                release::publisher_mac_release(repo, &format!("v{version}"))
            })
            .collect::<Vec<_>>()
    };
    releases.sort_by(|left, right| right.version.cmp(&left.version));
    releases.dedup_by(|left, right| left.tag == right.tag);
    let mut iter = releases.into_iter();
    let latest = iter.next().ok_or("The official index advertises no stable Mac version")?;
    // The stable KDE index keeps only the current package; the measured older release is
    // still available from KDE's archive. History never invents an unmeasured package.
    let archived = if repo == curated::LABPLOT.repo && !latest_only {
        release::publisher_mac_release(repo, "v2.12.0").filter(|old| old.version < latest.version && !old.assets.is_empty())
    } else {
        None
    };
    let mut result = vec![latest];
    result.extend(iter.filter(|rel| !latest_only && !rel.assets.is_empty()));
    result.extend(archived);
    result.sort_by(|left, right| right.version.cmp(&left.version));
    result.dedup_by(|left, right| left.tag == right.tag);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wireshark_current_index_rejects_foreign_intel_candidates_and_old_development_versions() {
        let text = r#"<a href="Wireshark%204.6.10.dmg">old</a>
            <a href="Wireshark%205.0.0.dmg">current</a>
            <a href="Wireshark%205.1.0.dmg">future stable after major 5</a>
            <a href="Wireshark%204.7.4.dmg">old development numbering</a>
            <a href="Wireshark%209.0.0rc1.dmg">candidate</a>
            <a href="Wireshark%209.0.0%20Intel%2064.dmg">Intel</a>
            <a href="https://evil.test/Wireshark%209.0.0.dmg">foreign</a>
            <a href="../Wireshark%209.0.0.dmg">escape</a>
            <a href="Wireshark%209.0.0.dmg?query">query</a>
            <a href="Stratoshark%209.0.0.dmg">different app</a>"#;
        let parsed = parse(curated::WIRESHARK.repo, text, false).unwrap();
        assert_eq!(parsed.iter().map(|rel| rel.tag.as_str()).collect::<Vec<_>>(), ["v5.1.0", "v5.0.0", "v4.6.10"]);
        assert!(parsed[0].assets.is_empty());
        assert!(parsed[1..].iter().all(|rel| !rel.assets.is_empty()));
    }

    use artcraft_launcher_core::curated;

    #[test]
    fn sourceforge_ignores_foreign_and_malformed_links_and_exposes_unreviewed_latest() {
        let (app, before, current, next, suffix) = (curated::KID3, "3.10.1", "3.10.2", "3.10.3", "Darwin-arm64");
        let base = release::publisher_downloads_url(app.repo).unwrap();
        let link = |version: &str| format!("{base}{version}/{}-{version}-{suffix}.dmg/download", app.id);
        let good = [before, current, next].map(link);
        let bad = [
            good[2].replace("sourceforge.net", "sourceforge.net.evil.test"),
            good[2].replace("/files/", "/files/../"),
            format!("{}?x=1", good[2]),
            link("1.6.99-beta.1"),
            link("01.6.99"),
            good[2].replace("-arm64", "-x86_64"),
        ];
        let xml = good.iter().chain(bad.iter()).map(|link| format!("<item><link>{link}</link></item>")).collect::<String>();
        let parsed = parse(app.repo, &xml, false).unwrap();
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].version.as_ref(), release::release_tag_version(app.repo, next).as_ref());
        assert!(parsed[0].assets.is_empty());
        assert!(parsed[1..].iter().all(|rel| !rel.assets.is_empty()));
        assert_eq!(parse(app.repo, &xml, true).unwrap().len(), 1);
        assert!(parse(app.repo, &bad.iter().map(|link| format!("<item><link>{link}</link></item>")).collect::<String>(), false).is_err());
    }
    #[test]
    fn kde_relative_arm64_package_and_measured_archived_history_only() {
        let text = r#"<a href="labplot-2.12.1-arm64.dmg">ok</a>
            <a href="labplot-2.12.2-arm64.dmg">new</a>
            <a href="https://evil.test/labplot-9.0.0-arm64.dmg">foreign</a>
            <a href="../labplot-9.0.0-arm64.dmg">escaped</a>
            <a href="labplot-9.0.0-rc.1-arm64.dmg">unstable</a>
            <a href="labplot-9.0.0-x86_64.dmg">Intel</a>"#;
        let parsed = parse(curated::LABPLOT.repo, text, false).unwrap();
        assert_eq!(parsed.iter().map(|rel| rel.tag.as_str()).collect::<Vec<_>>(), ["v2.12.2", "v2.12.1", "v2.12.0"]);
        assert!(parsed[0].assets.is_empty());
        assert!(parsed[2].assets[0].url.starts_with("https://download.kde.org/Attic/labplot/"));
        assert_eq!(parse(curated::LABPLOT.repo, text, true).unwrap().len(), 1);
        assert!(parse("own/foreign", text, false).is_err());
    }
}
