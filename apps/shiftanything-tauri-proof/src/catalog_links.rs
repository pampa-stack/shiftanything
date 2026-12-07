use artcraft_launcher_core::curated::{App, apps};

pub fn open(app_id: &str, target: &str) -> Result<(), String> {
    dispatch(app_id, target, artcraft_launcher_native::process::open)
}

fn dispatch(app_id: &str, target: &str, opener: impl FnOnce(&std::ffi::OsStr) -> Result<(), String>) -> Result<(), String> {
    let trusted = if let Some(id) = app_id.strip_prefix("survey:") {
        artcraft_launcher_core::kits::data().is_ok_and(|data| data.rankings.iter().any(|ranking| ranking.id == id && ranking.source == target))
    } else if let Some(entry) = artcraft_launcher_core::ai_catalog::entry(app_id) {
        entry.allows_link(target)
    } else if let Some(entry) = artcraft_launcher_core::creator::entry(app_id) {
        entry.allows_link(target)
    } else {
        apps().iter().find(|app| app.id == app_id).is_some_and(|app| allowed(app, target))
    };
    let url = tauri::Url::parse(target).map_err(|_| "Invalid catalog link")?;
    if url.scheme() != "https" || url.host_str().is_none() || !url.username().is_empty() || url.password().is_some() || !trusted {
        return Err("Link is outside this catalog entry".into());
    }
    opener(std::ffi::OsStr::new(url.as_str()))
}

fn allowed(app: &App, target: &str) -> bool {
    let repo = app.repo.trim_end_matches('/');
    [app.repo.as_str(), &app.website, &app.license_url].contains(&target)
        || app.agent.iter().any(|entry| entry.source() == target || entry.repo() == Some(target))
        || app.media_source.as_str() == Some(target)
        || app.review.as_ref().is_some_and(|review| review.source.as_deref() == Some(target) || review.sources.iter().any(|source| source == target))
        || app.stars.as_ref().is_some_and(|stars| stars.source == target || target == format!("{repo}/stargazers"))
        || app.popularity.as_ref().is_some_and(|popularity| popularity.page == target || popularity.source == target)
        || app.release.as_ref().is_some_and(|release| release.source == target)
        || app.platform_support.values().any(|source| source == target)
        || app.distribution.iter().any(|channel| channel.source == target || channel.download_size_source.as_deref() == Some(target))
        || crate::discovery::source_for(&app.id, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A link of a card from the signed file passes `shift_cards::link` and is then opened as the URL parser writes it:
    /// whatever that parser reads as an IP address, a `..` or an escaped dot must already have been refused.
    #[test]
    fn what_the_link_rules_accept_is_what_the_url_parser_reads_as_a_plain_domain() {
        for url in [
            "https://0xc0.168.1.0x1/",
            "https://0x7f.0.0.0x1/",
            "https://1.0x2/",
            "https://127.1/",
            "https://2130706433/",
            "https://1.2.3.4/",
            "https://example.org/a/../../b",
            "https://github.com/a/b/%2e%2e/%2e%2e/c",
            "https://example.org\\@evil.example/",
            "https://user@example.org/",
            "https://example.org:8443/",
            "https://EXAMPLE.org./x",
        ] {
            if artcraft_launcher_core::shift_cards::link(url).is_some() {
                let parsed = tauri::Url::parse(url).expect("an accepted link parses");
                let host = parsed.host_str().unwrap_or_default();
                assert!(host.parse::<std::net::Ipv4Addr>().is_err() && !host.starts_with('['), "{url} is opened as the address {host}");
                assert!(parsed.port().is_none() && parsed.username().is_empty() && !parsed.path().contains("/."), "{url} -> {parsed}");
            }
        }
        // A tiny corpus the rules must accept as they stand, so the test is not satisfied by refusing everything.
        for url in ["https://github.com/a/b", "https://prova.example.org/x?y=1#z"] {
            assert!(artcraft_launcher_core::shift_cards::link(url).is_some(), "{url}");
        }
    }

    #[test]
    fn catalog_link_is_tied_to_the_selected_app() {
        for url in ["https://github.com/cjpais/Handy", "https://github.com/cjpais/Handy/stargazers"] {
            assert_eq!(
                dispatch("handy", url, |opened| {
                    assert_eq!(opened, url);
                    Ok(())
                }),
                Ok(())
            );
        }
        for url in ["https://doop.design/docs/get-started", "https://github.com/doop-design/doop/blob/main/README.md"] {
            assert_eq!(dispatch("doop", url, |_| Ok(())), Ok(()));
            assert!(dispatch("handy", url, |_| unreachable!()).is_err());
        }
        // An AI card opens its repo, its stars page and the official pages of its programs, and nothing else.
        let entry = &artcraft_launcher_core::ai_catalog::catalog().unwrap().entries[0];
        for url in [entry.repo.as_str(), entry.stars.source.as_str()] {
            assert_eq!(dispatch(&entry.id, url, |_| Ok(())), Ok(()), "{url}");
        }
        assert!(dispatch(&entry.id, "https://github.com/cjpais/Handy", |_| unreachable!()).is_err());
        assert!(dispatch("handy", &entry.repo, |_| unreachable!()).is_err());
        // A Creator card (#212) opens only its official channel links, their follower-count sources and its declared country source.
        let creators = artcraft_launcher_core::creator::catalog().unwrap();
        let first_creator = creators.entries.iter().find(|entry| entry.country_source.is_some()).expect("creator with country_source");
        let second_creator = creators.entries.iter().find(|entry| entry.id != first_creator.id).expect("second creator");
        let country_source = first_creator.country_source.as_deref().expect("country_source");
        for url in [first_creator.channels[0].url.as_str(), first_creator.channels[0].followers_source.as_str(), country_source] {
            assert_eq!(dispatch(&first_creator.id, url, |_| Ok(())), Ok(()), "{url}");
        }
        assert!(dispatch(&first_creator.id, &second_creator.channels[0].url, |_| unreachable!()).is_err());
        assert!(dispatch(&second_creator.id, country_source, |_| unreachable!()).is_err());
        assert!(dispatch(&first_creator.id, "https://github.com/cjpais/Handy", |_| unreachable!()).is_err());
        assert!(dispatch("handy", &first_creator.channels[0].url, |_| unreachable!()).is_err());
        for (id, url) in [
            ("handy", "https://github.com/storytold/photocraft"),
            ("missing", "https://github.com/cjpais/Handy"),
            ("handy", "https://github.com/cjpais/Handy/releases/download/v0/fake.dmg"),
            ("handy", "file:///tmp/test"),
        ] {
            assert!(dispatch(id, url, |_| unreachable!("unlisted target reached opener")).is_err());
        }
    }
}
