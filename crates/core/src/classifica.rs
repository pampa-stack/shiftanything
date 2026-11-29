//! The Kits ranking as one report: the window draws it and the agent tool serves it, so the two never count twice.
//!
//! `confirmed` is computed here from SH*FTER (`Dataset::confirmed_alternatives`). The surveys are published
//! figures copied from `kit-di-lavoro.json`; this module orders nothing in them. `classifica.json` is the
//! serialized report; the test below fails when it is not what this code computes now.
use std::sync::OnceLock;

use serde::Serialize;

use crate::{
    kits,
    shifter::{self, Text},
};

/// Id of the generated ranking; the published surveys keep their own ids from the kit data.
pub const CONFIRMED: &str = "confirmed";

#[derive(Debug, Serialize)]
pub struct Report {
    /// Day the SH*FTER evidence was checked (the `confirmed` ranking).
    pub shifter_checked_on: String,
    /// Day the kit data and its surveys were checked.
    pub kits_checked_on: String,
    pub rankings: Vec<Ranking>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Counted by this code from the SH*FTER evidence.
    Computed,
    /// Figures of an outside survey, shown as published.
    Published,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    /// A number of catalog apps.
    Count,
    /// A share of the people or companies surveyed, 0 to 100.
    Percent,
}
#[derive(Debug, Serialize)]
pub struct Ranking {
    pub id: String,
    pub kind: Kind,
    pub unit: Unit,
    pub name: Text,
    /// What `value` measures.
    pub metric: Text,
    /// What the ranking covers and what it does not claim.
    pub scope: Text,
    pub publisher: Option<String>,
    pub source: Option<String>,
    pub rows: Vec<Row>,
}
#[derive(Debug, Serialize)]
pub struct Row {
    /// 1 for the first row, in the order the window shows.
    pub position: usize,
    /// The paid software.
    pub paid: String,
    pub value: f64,
    /// Catalog app ids, in the order the window shows.
    pub apps: Vec<String>,
    /// SH*FTER profile to open for this paid software, when there is one (`compare_apps` takes it as `profile_id`).
    pub compare_profile: Option<String>,
}

/// Counts everything again. The window and the example use [`report`]; tests use this to compare with the file.
pub fn build() -> Result<Report, String> {
    let shifter = shifter::data().map_err(str::to_owned)?;
    let kits = kits::data().map_err(str::to_owned)?;
    let confirmed = Ranking {
        id: CONFIRMED.into(),
        kind: Kind::Computed,
        unit: Unit::Count,
        name: Text { it: "Alternative libere confermate".into(), en: "Confirmed open source alternatives".into() },
        metric: Text { it: "Alternative confermate".into(), en: "Confirmed alternatives".into() },
        scope: Text {
            it: "Una riga per ogni software a pagamento di SH*FTER: conta le app del catalogo con almeno una funzione confermata da una fonte. Non misura popolarità né qualità.".into(),
            en: "One row for each paid software in SH*FTER: the catalog apps with at least one feature confirmed by a source. It does not measure popularity or quality.".into(),
        },
        publisher: None,
        source: None,
        rows: shifter
            .confirmed_alternatives()
            .into_iter()
            .enumerate()
            .map(|(index, (profile, apps))| Row {
                position: index + 1,
                paid: profile.name.clone(),
                value: apps.len() as f64,
                apps: apps.into_iter().map(String::from).collect(),
                compare_profile: Some(profile.id.clone()),
            })
            .collect(),
    };
    let surveys = kits.rankings.iter().map(|survey| Ranking {
        id: survey.id.clone(),
        kind: Kind::Published,
        unit: Unit::Percent,
        name: Text { it: survey.name.it.clone(), en: survey.name.en.clone() },
        metric: Text { it: survey.metric.it.clone(), en: survey.metric.en.clone() },
        scope: Text { it: survey.scope.it.clone(), en: survey.scope.en.clone() },
        publisher: Some(survey.publisher.clone()),
        source: Some(survey.source.clone()),
        rows: survey
            .entries
            .iter()
            .enumerate()
            .map(|(index, entry)| Row {
                position: index + 1,
                paid: entry.paid.clone(),
                value: entry.value,
                apps: entry.apps.clone(),
                compare_profile: entry.compare.clone().or_else(|| shifter.profile_named(&entry.paid).map(|profile| profile.id.clone())),
            })
            .collect(),
    });
    Ok(Report {
        shifter_checked_on: shifter.checked_on.clone(),
        kits_checked_on: kits.checked_on.clone(),
        rankings: std::iter::once(confirmed).chain(surveys).collect(),
    })
}

/// The report, built once.
pub fn report() -> Result<&'static Report, &'static str> {
    static REPORT: OnceLock<Result<Report, String>> = OnceLock::new();
    REPORT.get_or_init(build).as_ref().map_err(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// What the agent tool serves is the file next to this crate's data; it must be what the code computes now.
    #[test]
    fn the_file_the_agent_tool_serves_is_what_the_core_computes() {
        let served: serde_json::Value = serde_json::from_str(include_str!("../classifica.json")).unwrap();
        let computed = serde_json::to_value(build().unwrap()).unwrap();
        assert!(
            served == computed,
            "crates/core/classifica.json is out of date: run `cargo run -p artcraft-launcher-core --example classifica > crates/core/classifica.json`"
        );
    }

    #[test]
    fn the_confirmed_ranking_is_the_core_count_row_for_row() {
        let report = build().unwrap();
        let confirmed = &report.rankings[0];
        assert_eq!((confirmed.id.as_str(), confirmed.kind), (CONFIRMED, Kind::Computed));
        let direct = shifter::data().unwrap().confirmed_alternatives();
        assert_eq!(confirmed.rows.len(), direct.len());
        for (row, (profile, apps)) in confirmed.rows.iter().zip(direct) {
            assert_eq!((row.paid.as_str(), row.value as usize), (profile.name.as_str(), apps.len()));
            assert_eq!(row.apps.iter().map(String::as_str).collect::<Vec<_>>(), apps);
            assert_eq!(row.compare_profile.as_deref(), Some(profile.id.as_str()));
        }
        assert!(confirmed.rows.windows(2).all(|pair| pair[0].value >= pair[1].value), "most alternatives first");
        assert!(confirmed.rows.iter().enumerate().all(|(index, row)| row.position == index + 1));
    }

    #[test]
    fn surveys_keep_the_published_figures_and_order() {
        let report = build().unwrap();
        let kits = kits::data().unwrap();
        assert_eq!(report.rankings.len(), kits.rankings.len() + 1);
        for (ranking, survey) in report.rankings[1..].iter().zip(&kits.rankings) {
            assert_eq!((ranking.id.as_str(), ranking.kind, ranking.unit), (survey.id.as_str(), Kind::Published, Unit::Percent));
            let rows: Vec<_> = ranking.rows.iter().map(|row| (row.paid.as_str(), row.value, &row.apps)).collect();
            assert_eq!(rows, survey.entries.iter().map(|entry| (entry.paid.as_str(), entry.value, &entry.apps)).collect::<Vec<_>>());
        }
        let ids: Vec<_> = report.rankings.iter().map(|ranking| ranking.id.as_str()).collect();
        assert_eq!(ids.iter().collect::<std::collections::BTreeSet<_>>().len(), ids.len(), "ranking ids are unique");
    }

    /// A paid name must find one profile only, or the compare button could open another product's page.
    #[test]
    fn no_name_or_alias_belongs_to_two_profiles() {
        let mut owners = BTreeMap::new();
        for profile in &shifter::data().unwrap().profiles {
            for name in std::iter::once(&profile.name).chain(&profile.aliases) {
                let owner = owners.entry(shifter::normalize(name)).or_insert(profile.id.as_str());
                assert_eq!(*owner, profile.id, "{name} is claimed by {owner} and {}", profile.id);
            }
        }
    }

    #[test]
    fn a_survey_row_opens_the_profile_of_its_paid_product() {
        let report = build().unwrap();
        for row in report.rankings[1..].iter().flat_map(|ranking| &ranking.rows) {
            if let Some(profile) = &row.compare_profile {
                assert!(
                    shifter::data().unwrap().profiles.iter().any(|known| &known.id == profile),
                    "{} points at unknown profile {profile}",
                    row.paid
                );
            }
        }
        let design = report.rankings.iter().find(|ranking| ranking.id == "design-it").unwrap();
        assert!(design.rows.iter().any(|row| row.paid == "Figma" && row.compare_profile.as_deref() == Some("figma")));
    }
}
