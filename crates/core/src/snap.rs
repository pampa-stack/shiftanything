//! Store routes reviewed for amd64, strict confinement and a stable channel.
use crate::{Arch, Os, Platform, curated::App};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Deserialize)]
pub struct Recipe {
    pub repo: String,
    pub name: String,
    pub track: String,
    pub publisher: String,
    #[serde(default)]
    pub app: Option<String>,
}

impl Recipe {
    pub fn command(&self) -> String {
        self.app.as_ref().map_or_else(|| self.name.clone(), |app| format!("{}.{app}", self.name))
    }
}

static RECIPES: LazyLock<BTreeMap<String, Recipe>> = LazyLock::new(|| {
    let mut routes: BTreeMap<String, Recipe> = serde_json::from_str(include_str!("../../../tools/snap_verificati.json")).unwrap_or_default();
    let cards = crate::curated::bundled();
    routes.retain(|id, recipe| cards.iter().any(|card| &card.id == id && matches_card(recipe, card)));
    routes
});

fn matches_card(recipe: &Recipe, card: &App) -> bool {
    !card.remote
        && card.delivery == "desktop"
        && card.repo.trim_end_matches('/').eq_ignore_ascii_case(recipe.repo.trim_end_matches('/'))
        && card.distribution.iter().any(|channel| {
            channel.platform == "linux"
                && channel.manager == "snap"
                && channel.id == recipe.name
                && channel.source.strip_prefix("https://snapcraft.io/") == Some(recipe.name.as_str())
        })
}

pub fn approved(card: &App) -> bool {
    RECIPES.get(&card.id).is_some_and(|recipe| matches_card(recipe, card))
}

pub fn supported(platform: Platform) -> bool {
    platform == (Platform { os: Os::Linux, arch: Arch::X64 })
}

pub fn recipes() -> impl Iterator<Item = (&'static str, &'static Recipe)> {
    RECIPES.iter().map(|(id, recipe)| (id.as_str(), recipe))
}

pub fn recipe(id: &str) -> Option<&'static Recipe> {
    RECIPES.get(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_remote_card_cannot_borrow_a_bundled_snap_recipe() {
        let mut card = crate::curated::bundled_values().into_iter().find(|card| card["id"] == "glow").unwrap();
        assert!(approved(&serde_json::from_value(card.clone()).unwrap()));
        card["repo"] = "https://github.com/another/glow".into();
        assert!(!approved(&serde_json::from_value(card.clone()).unwrap()));
        card["repo"] = "https://github.com/charmbracelet/glow".into();
        card["remote"] = true.into();
        assert!(!approved(&serde_json::from_value(card).unwrap()));
    }
}
