//! Curated workflows and survey samples. These descriptions grant no native capability.
use crate::shifter::Text;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
pub struct Dataset {
    pub checked_on: String,
    pub kits: Vec<Kit>,
    pub rankings: Vec<Ranking>,
}
#[derive(Debug, Deserialize)]
pub struct Kit {
    pub id: String,
    pub name: Text,
    pub description: Text,
    pub steps: Vec<Step>,
}
#[derive(Debug, Deserialize)]
pub struct Step {
    pub id: String,
    pub name: Text,
    pub paid: Vec<String>,
    pub options: Vec<OptionApp>,
}
#[derive(Debug, Deserialize)]
pub struct OptionApp {
    pub app: String,
    pub r#use: Text,
    pub source: String,
}
#[derive(Debug, Deserialize)]
pub struct Ranking {
    pub id: String,
    pub name: Text,
    pub metric: Text,
    pub scope: Text,
    pub source: String,
    pub publisher: String,
    pub entries: Vec<RankingEntry>,
}
#[derive(Debug, Deserialize)]
pub struct RankingEntry {
    pub paid: String,
    pub value: f64,
    pub apps: Vec<String>,
    pub compare: Option<String>,
}
pub fn data() -> Result<&'static Dataset, &'static str> {
    static DATA: OnceLock<Result<Dataset, String>> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../kit-di-lavoro.json")).map_err(|error| error.to_string()))
        .as_ref()
        .map_err(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_paid_product_in_a_kit_is_in_shifter_and_the_ranking_with_its_kit_alternatives() {
        let shifter = crate::shifter::data().unwrap();
        let funzioni = crate::funzioni::load();
        let ranked: std::collections::BTreeMap<_, _> =
            shifter.confirmed_alternatives().into_iter().map(|(profile, apps)| (profile.id.as_str(), apps.len())).collect();
        let mut gaps = BTreeSet::new();
        for (kit, step) in data().unwrap().kits.iter().flat_map(|kit| kit.steps.iter().map(move |step| (kit, step))) {
            let definition = funzioni.step(&kit.id, &step.id);
            let profiles: Vec<_> = step.paid.iter().filter_map(|paid| shifter.profile_named(paid)).collect();
            for paid in step.paid.iter().filter(|paid| shifter.profile_named(paid).is_none()) {
                gaps.insert(format!("{paid}: no profile"));
            }
            // A stage can list several paid products. An alternative is confirmed only when a feature of that stage
            // (not any feature of the product) is supported for one of them (#21).
            for option in step.options.iter().filter(|option| !funzioni.confirmed_on_step(definition, &option.app)) {
                gaps.insert(format!("{}/{}: {} unconfirmed on the stage", kit.id, step.id, option.app));
            }
            for profile in
                profiles.iter().filter(|profile| !step.options.iter().any(|option| funzioni.confirms_phase(definition, &profile.id, &option.app)))
            {
                gaps.insert(format!("{}: no kit alternative confirmed on the stage", profile.name));
            }
            for profile in profiles.iter().filter(|profile| ranked.get(profile.id.as_str()).is_none_or(|apps| *apps == 0)) {
                gaps.insert(format!("{}: missing from the ranking", profile.name));
            }
        }
        assert!(gaps.is_empty(), "{} gaps between kits and SH*FTER: {gaps:#?}", gaps.len());
    }

    #[test]
    fn kits_only_offer_catalog_apps_and_documented_comparisons() {
        let catalog: BTreeSet<_> = crate::curated::apps().iter().map(|app| app.id.as_str()).collect();
        let profiles: BTreeSet<_> = crate::shifter::data().unwrap().profiles.iter().map(|profile| profile.id.as_str()).collect();
        let mut kit_ids = BTreeSet::new();
        for kit in &data().unwrap().kits {
            assert!(kit_ids.insert(&kit.id), "duplicate kit {}", kit.id);
            assert!(!kit.steps.is_empty(), "empty kit {}", kit.id);
            let mut steps = BTreeSet::new();
            for step in &kit.steps {
                assert!(steps.insert(&step.id), "duplicate step {}/{}", kit.id, step.id);
                assert!(!step.paid.is_empty() && !step.options.is_empty(), "empty step {}/{}", kit.id, step.id);
                let mut apps = BTreeSet::new();
                for option in &step.options {
                    assert!(apps.insert(&option.app) && catalog.contains(option.app.as_str()), "invalid option {}", option.app);
                    assert!(option.source.starts_with("https://"), "missing source for {}", option.app);
                }
            }
        }
        for entry in data().unwrap().rankings.iter().flat_map(|ranking| &ranking.entries) {
            assert!(entry.compare.as_deref().is_none_or(|profile| profiles.contains(profile)), "unknown profile for {}", entry.paid);
        }
    }
}
