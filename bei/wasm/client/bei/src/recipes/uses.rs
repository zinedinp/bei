//! What items do outside recipes, from the client's item data, as recipes
//! of JEI's vanilla categories: fuels (`FuelRecipeMaker`), compostables
//! (`CompostingRecipeMaker`), anvil and grindstone uses.

use pumpkin_mod_client::item_uses::{Compostable, Fuel, StationUse};
use pumpkin_mod_client::stack::ItemStack;

use super::{Recipe, Slot};
use crate::units::float;

pub const SMELTING_FUEL: &str = "minecraft:smelting_fuel";
pub const SMOKING_FUEL: &str = "minecraft:smoking_fuel";
pub const BLASTING_FUEL: &str = "minecraft:blasting_fuel";
pub const COMPOSTING: &str = "minecraft:compostable";
pub const ANVIL: &str = "minecraft:anvil";
pub const GRINDSTONE: &str = "minecraft:grindstone";

/// `FuelingRecipe`: the item, its burn time and how many standard 200 tick
/// recipes it cooks at `speed`.
fn fuel(recipe_type: &str, item: &ItemStack, burn_ticks: u32, speed: f32) -> Recipe {
    let cooking = if speed > 0.0 {
        (200.0 / speed).ceil().max(1.0)
    } else {
        200.0
    };
    let burn = float(burn_ticks);
    let mut recipe = Recipe::new(recipe_type, vec![Slot::of(vec![item.clone()])], Vec::new());
    recipe.values = vec![
        ("burn_time".to_owned(), burn),
        ("smelt_count".to_owned(), burn / cooking),
    ];
    recipe
}

/// The furnace's fuels, then the smoker's and the blast furnace's (their
/// own burn times), each by burn time as JEI sorts them.
#[must_use]
pub fn fuels(fuels: &[Fuel]) -> Vec<Recipe> {
    let mut furnace: Vec<&Fuel> = fuels.iter().filter(|f| f.burn_ticks > 0).collect();
    furnace.sort_by_key(|f| f.burn_ticks);
    let mut fast: Vec<&Fuel> = fuels.iter().filter(|f| f.fast_burn_ticks > 0).collect();
    fast.sort_by_key(|f| f.fast_burn_ticks);
    let mut out: Vec<Recipe> = furnace
        .iter()
        .map(|f| fuel(SMELTING_FUEL, &f.item, f.burn_ticks, f.speed))
        .collect();
    for recipe_type in [SMOKING_FUEL, BLASTING_FUEL] {
        let list = fast
            .iter()
            .map(|f| fuel(recipe_type, &f.item, f.fast_burn_ticks, f.fast_speed));
        out.extend(list);
    }
    out
}

/// `CompostingRecipe`: the item and its chance in whole percent, floored.
#[must_use]
pub fn compostables(compostables: &[Compostable]) -> Vec<Recipe> {
    compostables
        .iter()
        .map(|c| {
            let mut recipe =
                Recipe::new(COMPOSTING, vec![Slot::of(vec![c.item.clone()])], Vec::new());
            recipe.values = vec![("chance".to_owned(), (c.chance * 100.0).floor())];
            recipe
        })
        .collect()
}

/// `list`'s stack for index `i`: a list of one goes with every index.
fn pick(list: &[ItemStack], i: usize) -> Vec<ItemStack> {
    match list {
        [one] => vec![one.clone()],
        list => list.get(i).cloned().into_iter().collect(),
    }
}

/// A station use as one recipe: left, right, result, cycling together.
fn station(recipe_type: &str, use_: &StationUse, cost: Option<u32>) -> Recipe {
    let mut recipe = Recipe::new(
        recipe_type,
        vec![Slot::of(use_.left.clone()), Slot::of(use_.right.clone())],
        vec![Slot::of(use_.outputs.clone())],
    );
    recipe.id = Some(use_.id.clone());
    recipe.values = cost
        .map(|c| ("cost".to_owned(), float(c)))
        .into_iter()
        .collect();
    recipe
}

/// `AnvilRecipeMaker`'s recipes with their level cost (`container.repair.cost`).
///
/// Deviation: JEI shows the cost of the shown book level as the slots
/// cycle; a text can't follow a cycle here, so a use whose levels cost
/// differently becomes one recipe per level.
#[must_use]
pub fn anvil(uses: &[StationUse]) -> Vec<Recipe> {
    let mut out = Vec::new();
    for use_ in uses {
        let first = use_.costs.first().copied();
        if use_.costs.iter().all(|&c| Some(c) == first) {
            out.push(station(ANVIL, use_, first));
            continue;
        }
        for (i, &cost) in use_.costs.iter().enumerate() {
            let one = StationUse {
                id: use_.id.clone(),
                left: pick(&use_.left, i),
                right: pick(&use_.right, i),
                outputs: pick(&use_.outputs, i),
                costs: vec![cost],
            };
            out.push(station(ANVIL, &one, Some(cost)));
        }
    }
    out
}

/// `GrindstoneRecipeMaker`'s repairs and disenchanting.
#[must_use]
pub fn grindstone(uses: &[StationUse]) -> Vec<Recipe> {
    uses.iter().map(|u| station(GRINDSTONE, u, None)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::stack;

    fn station_use(right: &[&str], outputs: &[&str], costs: &[u32]) -> StationUse {
        let stacks = |ids: &[&str]| ids.iter().map(|id| stack(id, 1)).collect();
        StationUse {
            id: "book/minecraft:iron_sword/minecraft:sharpness".to_owned(),
            left: vec![stack("iron_sword", 1)],
            right: stacks(right),
            outputs: stacks(outputs),
            costs: costs.to_vec(),
        }
    }

    #[test]
    fn fuels_smelt_by_speed_and_sort_by_burn_time() {
        let fuel = |id: &str, burn, fast| Fuel {
            item: stack(id, 1),
            burn_ticks: burn,
            speed: 1.0,
            fast_burn_ticks: fast,
            fast_speed: 2.0,
        };
        let recipes = fuels(&[fuel("coal", 1600, 800), fuel("stick", 100, 50)]);
        let kinds: Vec<&str> = recipes.iter().map(|r| r.recipe_type.as_str()).collect();
        assert_eq!(
            kinds,
            [
                SMELTING_FUEL,
                SMELTING_FUEL,
                SMOKING_FUEL,
                SMOKING_FUEL,
                BLASTING_FUEL,
                BLASTING_FUEL
            ]
        );
        assert!(
            recipes[0].inputs[0].has("minecraft:stick"),
            "the shortest first"
        );
        assert_eq!(recipes[1].value("smelt_count"), Some(8.0));
        assert_eq!(recipes[0].value("smelt_count"), Some(0.5));
        assert_eq!(recipes[3].value("burn_time"), Some(800.0));
        assert_eq!(
            recipes[3].value("smelt_count"),
            Some(8.0),
            "twice as fast, half as long"
        );
    }

    #[test]
    fn compost_chances_floor_like_java() {
        let compost = compostables(&[Compostable {
            item: stack("cactus", 1),
            chance: 0.65,
        }]);
        assert_eq!(compost[0].value("chance"), Some(65.0));
        assert_eq!(compost[0].recipe_type, COMPOSTING);
    }

    #[test]
    fn anvil_costs_per_shown_level() {
        let repair = station_use(&["iron_ingot"], &["iron_sword"], &[3]);
        let books = station_use(&["book_1", "book_2"], &["sword_1", "sword_2"], &[2, 5]);
        let recipes = anvil(&[repair, books]);
        assert_eq!(recipes.len(), 3, "the books split by level");
        assert_eq!(recipes[0].value("cost"), Some(3.0));
        assert!(
            recipes[2].inputs[1].has("minecraft:book_2")
                && recipes[2].outputs[0].has("minecraft:sword_2")
        );
        assert!(
            recipes[2].inputs[0].has("minecraft:iron_sword"),
            "one left goes with every level"
        );
        assert_eq!(recipes[2].value("cost"), Some(5.0));
        let same = station_use(&["book_1", "book_2"], &["sword_1", "sword_2"], &[4, 4]);
        assert_eq!(
            anvil(&[same])[0].inputs[1].stacks.len(),
            2,
            "one cost: they cycle"
        );
        let grind = grindstone(&[station_use(&[], &["iron_sword"], &[])]);
        assert!(grind[0].inputs[1].is_empty() && grind[0].values.is_empty());
    }
}
