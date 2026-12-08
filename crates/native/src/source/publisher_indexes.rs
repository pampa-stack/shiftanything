//! Bounded official indexes; links name versions, never supply trusted package bytes.
use artcraft_launcher_core::{
    protocol::Source,
    release::{self, Release},
};

use crate::http::Http;

pub(super) fn source(_repo: &str) -> Source {
    Source::SourceForge
}

pub(super) fn releases(http: &Http, repo: &str, latest_only: bool) -> Result<Vec<Release>, String> {
    let bytes = http.get_publisher_index(repo)?.ok_or("The official release index is unavailable")?;
    let text = std::str::from_utf8(&bytes).map_err(|_| "The official release index is unreadable")?;
    parse(repo, text, latest_only)
}

fn parse(repo: &str, text: &str, latest_only: bool) -> Result<Vec<Release>, String> {
    let base = release::publisher_downloads_url(repo).ok_or("Unsupported release publisher")?;
    let mut releases = text
        .split("<item>")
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
        .collect::<Vec<_>>();
    releases.sort_by(|left, right| right.version.cmp(&left.version));
    releases.dedup_by(|left, right| left.tag == right.tag);
    let mut iter = releases.into_iter();
    let latest = iter.next().ok_or("The official index advertises no stable Mac version")?;
    let mut result = vec![latest];
    result.extend(iter.filter(|rel| !latest_only && !rel.assets.is_empty()));
    result.sort_by(|left, right| right.version.cmp(&left.version));
    result.dedup_by(|left, right| left.tag == right.tag);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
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
}
