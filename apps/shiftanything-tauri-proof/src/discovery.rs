use serde_json::{Value, json};
use std::sync::OnceLock;

pub fn intents() -> Result<&'static Value, String> {
    static INTENTS: OnceLock<Result<Value, String>> = OnceLock::new();
    INTENTS
        .get_or_init(|| serde_json::from_str(include_str!("../../../crates/core/trova-app.json")).map_err(|error| error.to_string()))
        .as_ref()
        .map(|value| &value["intents"])
        .map_err(Clone::clone)
}

pub fn data() -> Result<Value, String> {
    let mut kits: Value = serde_json::from_str(include_str!("../../../crates/core/kit-di-lavoro.json")).map_err(|error| error.to_string())?;
    let shifter = artcraft_launcher_core::shifter::data()?;
    let profile = |paid: &str| shifter.profile_named(paid).map(|profile| profile.id.as_str());
    // Links are resolved by product name, so every paid product with a profile gets its own button.
    for step in kits["kits"].as_array_mut().into_iter().flatten().filter_map(|kit| kit["steps"].as_array_mut()).flatten() {
        let links: Vec<_> = step["paid"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|paid| json!({"paid": paid, "compare": profile(paid)}))
            .collect();
        step["paid_links"] = Value::Array(links);
    }
    for entry in kits["rankings"].as_array_mut().into_iter().flatten().filter_map(|ranking| ranking["entries"].as_array_mut()).flatten() {
        if entry["compare"].is_null()
            && let Some(id) = entry["paid"].as_str().and_then(profile)
        {
            entry["compare"] = json!(id);
        }
    }
    let rows: Vec<_> = shifter
        .confirmed_alternatives()
        .into_iter()
        .map(|(profile, apps)| json!({"paid": profile.name, "compare": profile.id, "apps": apps}))
        .collect();
    kits["confirmed"] = json!({"checked_on": shifter.checked_on, "rows": rows});
    Ok(json!({"intents": intents()?, "work": kits}))
}

pub fn source_for(app_id: &str, target: &str) -> bool {
    intents().is_ok_and(|intents| {
        intents
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|intent| intent["apps"].as_array())
            .flatten()
            .any(|app| app["id"] == app_id && app["source"] == target)
    }) || artcraft_launcher_core::kits::data().is_ok_and(|data| {
        data.kits.iter().flat_map(|kit| &kit.steps).flat_map(|step| &step.options).any(|option| option.app == app_id && option.source == target)
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn kits_link_every_paid_product_and_rank_every_profile() -> Result<(), String> {
        let data = super::data()?;
        let steps = data["work"]["kits"].as_array().ok_or("kits")?.iter().filter_map(|kit| kit["steps"].as_array()).flatten();
        for step in steps {
            let links = step["paid_links"].as_array().ok_or("a kit step has no paid_links")?;
            assert_eq!(links.len(), step["paid"].as_array().map_or(0, Vec::len));
            for link in links {
                assert!(link["compare"].is_string(), "no SH*FTER link for {}", link["paid"]);
            }
        }
        let rows = data["work"]["confirmed"]["rows"].as_array().ok_or("rows")?;
        assert_eq!(rows.len(), artcraft_launcher_core::shifter::data()?.profiles.len());
        // Profiles added in #21 without evidence yet have an empty row ("not verified", not "no alternative"): the ranking keeps
        // one row per profile, ordered by confirmed alternatives, and the best rows are never empty.
        let counts: Vec<_> = rows.iter().map(|row| row["apps"].as_array().map_or(0, Vec::len)).collect();
        assert!(counts.windows(2).all(|pair| pair[0] >= pair[1]), "rows are ranked by confirmed alternatives");
        assert!(counts.first().is_some_and(|best| *best > 0));
        Ok(())
    }
}
