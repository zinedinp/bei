//! BEI's own data files parse as the module reads them.

use std::path::{Path, PathBuf};

use crate::categories::Categories;
use crate::layouts::Layouts;

fn files(kind: &str) -> Vec<(String, String)> {
    let dir: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../data/bei")
        .join(kind);
    let mut out: Vec<(String, String)> = std::fs::read_dir(&dir).map_or_default(|entries| {
        entries
            .filter_map(Result::ok)
            .filter_map(|e| {
                let path = e.path();
                let id = format!("bei:{}", path.file_stem()?.to_str()?);
                Some((id, std::fs::read_to_string(&path).ok()?))
            })
            .collect()
    });
    out.sort();
    out
}

#[test]
fn shipped_layouts_categories_and_catalysts_parse() {
    let layouts = files("crafting_layout");
    assert_eq!(layouts.len(), 10);
    let (parsed, errors) = Layouts::parse(
        layouts
            .iter()
            .map(|(id, json)| ("bei", id.as_str(), json.as_str())),
    );
    assert_eq!(errors, Vec::<String>::new());
    let id = |menu: &str| {
        parsed
            .for_menu(menu, "", &str::to_owned)
            .map(|l| l.id.clone())
    };
    assert_eq!(id("minecraft:inventory").as_deref(), Some("bei:inventory"));
    assert_eq!(id("minecraft:crafter_3x3").as_deref(), Some("bei:crafter"));
    let table = parsed.for_menu("minecraft:crafting", "", &str::to_owned);
    assert_eq!(
        table.map(|l| (l.grid, l.inputs.len(), l.inventory)),
        Some((Some((3, 3)), 9, (10, 36)))
    );
    let brewing = parsed.for_menu("minecraft:brewing_stand", "", &str::to_owned);
    assert_eq!(brewing.map(|l| l.inputs.clone()), Some(vec![3, 0, 1, 2]));
    let categories = files("recipe_category");
    let catalysts = files("recipe_catalyst");
    let (parsed, errors) = Categories::parse(
        categories
            .iter()
            .map(|(id, json)| (id.as_str(), json.as_str())),
        catalysts
            .iter()
            .map(|(id, json)| (id.as_str(), json.as_str())),
    );
    assert_eq!(errors, Vec::<String>::new());
    assert_eq!(parsed.list().len(), categories.len());
    assert!(parsed.list().iter().all(|c| {
        !c.catalysts.is_empty()
            || c.recipe_types
                .iter()
                .any(|t| t.starts_with("melon:") || t == crate::recipes::info::INFORMATION)
    }));
    let information = parsed.for_type(crate::recipes::info::INFORMATION);
    let lines = information.and_then(|i| parsed.get(i)?.lines_box());
    assert_eq!(lines, Some((160.0, 9)), "JEI's info page: nine lines");
    assert_eq!(
        parsed.list().last().map(|c| c.id.as_str()),
        Some("bei:information"),
        "the last tab, as JEI's"
    );
}

#[test]
fn shipped_click_areas_name_shown_types() {
    let (layouts, _) = Layouts::parse(
        files("crafting_layout")
            .iter()
            .map(|(id, json)| ("bei", id.as_str(), json.as_str())),
    );
    let categories = files("recipe_category");
    let (parsed, _) = Categories::parse(
        categories
            .iter()
            .map(|(id, json)| (id.as_str(), json.as_str())),
        [],
    );
    let furnace = layouts.for_menu("minecraft:furnace", "", &str::to_owned);
    let areas = furnace.map_or_default(|l| l.click_areas.clone());
    assert_eq!(areas.len(), 1);
    let types = furnace.map_or_default(|l| areas[0].types(l));
    let ids: Vec<&str> = types
        .iter()
        .filter_map(|t| Some(parsed.get(parsed.for_type(t)?)?.id.as_str()))
        .collect();
    assert_eq!(ids, ["bei:smelting", "bei:smelting_fuel"]);
    for menu in [
        "minecraft:crafting",
        "minecraft:inventory",
        "minecraft:brewing_stand",
    ] {
        let layout = layouts.for_menu(menu, "", &str::to_owned);
        assert!(
            layout.is_some_and(|l| l
                .click_areas
                .iter()
                .all(|a| { a.types(l).iter().all(|t| parsed.for_type(t).is_some()) })
                && !l.click_areas.is_empty()),
            "{menu}"
        );
    }
}
