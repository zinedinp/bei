//! Crafting layouts (`data/<ns>/crafting_layout/*.json` of every mod):
//! which slots of a menu are its input grid, result and inventory, so the
//! menu counts as a crafting menu. BEI ships vanilla's menus in this format.

use pumpkin_mod_client::types::Rect;
use serde::Deserialize;

use crate::list::Area;
use crate::stacks::qualify;

/// Vanilla's container screens are 176 wide (`imageWidth`).
const MENU_WIDTH: f32 = 176.0;

/// A "show recipes" area of the menu (JEI's `addRecipeClickArea`): a click
/// there shows every recipe of `recipe_types`, else the layout's.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClickArea {
    /// From the menu's top left corner, in GUI pixels.
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub recipe_types: Vec<String>,
}

impl ClickArea {
    /// Where it is on the screen for a menu box `rect` (with the recipe
    /// book on the left when it is open) of a `width` wide menu.
    #[must_use]
    pub fn area(&self, rect: &Rect, width: f32) -> Area {
        let left = rect.x + rect.width - width;
        Area::new(left + self.x, rect.y + self.y, self.width, self.height)
    }

    /// The recipe types it shows: its own, else the layout's.
    #[must_use]
    pub fn types(&self, layout: &CraftingLayout) -> Vec<String> {
        if self.recipe_types.is_empty() {
            layout.recipe_types.clone()
        } else {
            self.recipe_types.iter().map(|t| qualify(t)).collect()
        }
    }
}

/// The mod whose layouts count as vanilla's: any other mod's win.
pub const BASE_OWNER: &str = "bei";

/// One menu's crafting slots.
#[derive(Clone, Debug, PartialEq)]
pub struct CraftingLayout {
    /// The mod that ships it.
    pub owner: String,
    /// `namespace:path` of the file.
    pub id: String,
    /// The menu type (`minecraft:crafting`, `minecraft:inventory` for the player's own).
    pub menu: String,
    /// Only menus with this title: shown text or translation key.
    pub title: Option<String>,
    /// The input slots, row by row.
    pub inputs: Vec<u32>,
    /// The grid's width and height; `None` for loose inputs.
    pub grid: Option<(usize, usize)>,
    pub result: Option<u32>,
    /// The first inventory slot and the inventory's slot count.
    pub inventory: (u32, u32),
    /// The recipe types this menu makes.
    pub recipe_types: Vec<String>,
    /// The vanilla recipe book shown beside it.
    pub book: Option<String>,
    /// Its "show recipes" areas.
    pub click_areas: Vec<ClickArea>,
    /// The menu's own width, without the recipe book: click areas are placed from its right edge.
    pub menu_width: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    menu: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    grid: Option<RawGrid>,
    #[serde(default)]
    inputs: Option<Vec<u32>>,
    #[serde(default)]
    result: Option<u32>,
    inventory: RawInventory,
    #[serde(default)]
    recipe_types: Vec<String>,
    #[serde(default)]
    book: Option<String>,
    #[serde(default)]
    click_areas: Vec<ClickArea>,
    #[serde(default = "menu_width")]
    menu_width: f32,
}

const fn menu_width() -> f32 {
    MENU_WIDTH
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGrid {
    width: u32,
    height: u32,
    first_slot: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawInventory {
    first_slot: u32,
    #[serde(default = "player_slots")]
    count: u32,
}

const fn player_slots() -> u32 {
    36
}

impl CraftingLayout {
    /// Parses one file; `grid` and `inputs` exclude each other.
    ///
    /// # Errors
    /// What is wrong with the JSON.
    pub fn parse(owner: &str, id: &str, json: &str) -> Result<Self, String> {
        let raw: Raw = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let (inputs, grid) = match (raw.grid, raw.inputs) {
            (Some(g), None) => (
                (g.first_slot..g.first_slot + g.width * g.height).collect(),
                Some((
                    usize::try_from(g.width).unwrap_or(0),
                    usize::try_from(g.height).unwrap_or(0),
                )),
            ),
            (None, Some(inputs)) => (inputs, None),
            (Some(_), Some(_)) => return Err("give grid or inputs, not both".to_owned()),
            (None, None) => return Err("a layout needs grid or inputs".to_owned()),
        };
        Ok(Self {
            owner: owner.to_owned(),
            id: id.to_owned(),
            menu: qualify(&raw.menu),
            title: raw.title,
            inputs,
            grid,
            result: raw.result,
            inventory: (raw.inventory.first_slot, raw.inventory.count),
            recipe_types: raw.recipe_types.iter().map(|t| qualify(t)).collect(),
            book: raw.book.as_deref().map(qualify),
            click_areas: raw.click_areas,
            menu_width: raw.menu_width,
        })
    }

    #[must_use]
    pub fn makes(&self, recipe_type: &str) -> bool {
        self.recipe_types.iter().any(|t| t == recipe_type)
    }

    fn title_matches(&self, title: &str, translate: &dyn Fn(&str) -> String) -> bool {
        self.title
            .as_deref()
            .is_none_or(|want| want == title || translate(want) == title)
    }
}

/// Every mod's layouts.
#[derive(Clone, Debug, Default)]
pub struct Layouts {
    list: Vec<CraftingLayout>,
}

impl Layouts {
    /// The layouts of `files` (`owner, id, json`); the broken ones with their errors.
    #[must_use]
    pub fn parse<'a>(
        files: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>,
    ) -> (Self, Vec<String>) {
        let mut errors = Vec::new();
        let list = files
            .into_iter()
            .filter_map(|(owner, id, json)| {
                CraftingLayout::parse(owner, id, json)
                    .map_err(|e| errors.push(format!("{id}: {e}")))
                    .ok()
            })
            .collect();
        (Self { list }, errors)
    }

    /// The layout of an open `menu` titled `title`: a titled one first, then
    /// another mod's, then BEI's own (vanilla's). `translate` turns a title key into text.
    #[must_use]
    pub fn for_menu(
        &self,
        menu: &str,
        title: &str,
        translate: &dyn Fn(&str) -> String,
    ) -> Option<&CraftingLayout> {
        let of_menu = |l: &&CraftingLayout| l.menu == menu && l.title_matches(title, translate);
        let list = || self.list.iter().filter(of_menu);
        list()
            .find(|l| l.title.is_some())
            .or_else(|| list().find(|l| l.owner != BASE_OWNER))
            .or_else(|| list().next())
    }
}

/// Vanilla's `PlaceRecipeHelper.placeRecipe`: the grid cell of each of a
/// `recipe` sized shape's `entries` cells, row by row, in a `grid`; a
/// recipe under half the grid's size is centred.
#[must_use]
pub fn place_in_grid(grid: (usize, usize), recipe: (usize, usize), entries: usize) -> Vec<usize> {
    let ((grid_w, grid_h), (recipe_w, recipe_h)) = (grid, recipe);
    let mut out = Vec::with_capacity(entries);
    let mut index = 0;
    let mut y = 0;
    // `recipe < grid / 2` and `floor(grid / 2 - recipe / 2)` in whole numbers.
    let centre_y = 2 * recipe_h < grid_h;
    let start_y = (grid_h.saturating_sub(recipe_h)) / 2;
    let centre_x = 2 * recipe_w < grid_w;
    let start_x = (grid_w.saturating_sub(recipe_w)) / 2;
    while y < grid_h {
        if centre_y && start_y > y {
            index += grid_w;
            y += 1;
        }
        for x in 0..grid_w {
            if out.len() == entries {
                return out;
            }
            let (span, add) = if centre_x {
                (start_x + recipe_w, start_x <= x && x < start_x + recipe_w)
            } else {
                (recipe_w, x < recipe_w)
            };
            if add {
                out.push(index);
            } else if span == x {
                index += grid_w - x;
                break;
            }
            index += 1;
        }
        y += 1;
    }
    out
}

/// JEI's `CraftingGridHelper.getShapelessSize`: the square a shapeless recipe fills.
#[must_use]
pub const fn shapeless_size(inputs: usize) -> usize {
    match inputs {
        0 | 1 => 1,
        2..=4 => 2,
        _ => 3,
    }
}

/// JEI's `CraftingGridHelper.getCraftingIndex`: the 3x3 cell of input `i`
/// of a `width x height` recipe. JEI centres thin recipes, vanilla doesn't.
#[must_use]
pub fn crafting_index(i: usize, (width, height): (usize, usize)) -> usize {
    if width == 1 {
        if height == 3 || height == 2 {
            i * 3 + 1
        } else {
            4
        }
    } else if height == 1 || (width == 3 && height == 2) {
        i + 3
    } else if width == 2 {
        i + usize::from(i > 1) + usize::from(i > 3)
    } else {
        i
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jei_places_small_recipes_in_the_middle() {
        let cells = |shape, n| (0..n).map(|i| crafting_index(i, shape)).collect::<Vec<_>>();
        assert_eq!(cells((1, 2), 2), [1, 4], "a stick in the middle column");
        assert_eq!(cells((1, 1), 1), [4]);
        assert_eq!(cells((3, 1), 3), [3, 4, 5], "a slab in the middle row");
        assert_eq!(cells((2, 2), 4), [0, 1, 3, 4]);
        assert_eq!(cells((2, 3), 6), [0, 1, 3, 4, 6, 7]);
        assert_eq!(cells((3, 2), 6), [3, 4, 5, 6, 7, 8]);
        assert_eq!(cells((3, 3), 9), (0..9).collect::<Vec<_>>());
        assert_eq!([1, 2, 4, 5, 9].map(shapeless_size), [1, 2, 2, 3, 3]);
    }

    const INVENTORY: &str = r#"{"menu": "inventory", "grid": {"width": 2, "height": 2, "first_slot": 1}, "result": 0,
        "inventory": {"first_slot": 9}, "recipe_types": ["crafting"], "book": "crafting"}"#;

    #[test]
    fn layouts_parse_with_qualified_names() -> Result<(), String> {
        let inventory = CraftingLayout::parse("bei", "bei:inventory", INVENTORY)?;
        assert_eq!(inventory.menu, "minecraft:inventory");
        assert_eq!(inventory.inputs, [1, 2, 3, 4]);
        assert_eq!(inventory.grid, Some((2, 2)));
        assert_eq!(inventory.inventory, (9, 36));
        assert!(inventory.makes("minecraft:crafting"));
        assert_eq!(inventory.book.as_deref(), Some("minecraft:crafting"));
        assert_eq!(inventory.click_areas, []);
        let press = CraftingLayout::parse(
            "m",
            "m:press",
            r#"{"menu": "generic_9x3", "inputs": [0, 1], "inventory": {"first_slot": 27, "count": 27}, "recipe_types": ["m:pressing"]}"#,
        )?;
        assert_eq!(
            (press.grid, press.result, press.inventory),
            (None, None, (27, 27))
        );
        let both = r#"{"menu": "crafting", "inputs": [0], "grid": {"width": 1, "height": 1, "first_slot": 0}, "inventory": {"first_slot": 1}}"#;
        assert!(CraftingLayout::parse("m", "m:x", both).is_err());
        assert!(
            CraftingLayout::parse(
                "m",
                "m:x",
                r#"{"menu": "crafting", "inventory": {"first_slot": 1}}"#
            )
            .is_err()
        );
        let unknown =
            r#"{"menu": "crafting", "inputs": [0], "inventory": {"first_slot": 1}, "slots": 3}"#;
        assert!(CraftingLayout::parse("m", "m:x", unknown).is_err());
        Ok(())
    }

    #[test]
    fn click_areas_sit_on_the_menu_right_of_the_book() -> Result<(), String> {
        let json = r#"{"menu": "furnace", "grid": {"width": 1, "height": 1, "first_slot": 0},
            "inventory": {"first_slot": 3}, "recipe_types": ["smelting"],
            "click_areas": [{"x": 78, "y": 32, "width": 28, "height": 23},
                            {"x": 1, "y": 2, "width": 3, "height": 4, "recipe_types": ["smelting_fuel"]}]}"#;
        let furnace = CraftingLayout::parse("bei", "bei:furnace", json)?;
        let [arrow, fuel] = furnace.click_areas.as_slice() else {
            unreachable!("two areas")
        };
        let menu = Rect {
            x: 125.0,
            y: 37.0,
            width: 176.0,
            height: 166.0,
        };
        assert_eq!(
            arrow.area(&menu, furnace.menu_width),
            Area::new(203.0, 69.0, 28.0, 23.0)
        );
        // With the recipe book open, the box starts at the book.
        let with_book = Rect {
            x: 48.0,
            width: 330.0,
            ..menu
        };
        assert_eq!(arrow.area(&with_book, 176.0).x, 280.0);
        assert_eq!(arrow.types(&furnace), ["minecraft:smelting"]);
        assert_eq!(fuel.types(&furnace), ["minecraft:smelting_fuel"]);
        Ok(())
    }

    #[test]
    fn titled_then_other_mods_then_bei() {
        let crafting = r#"{"menu": "crafting", "grid": {"width": 3, "height": 3, "first_slot": 1}, "inventory": {"first_slot": 10}}"#;
        let titled = r#"{"menu": "crafting", "title": "m.bench", "grid": {"width": 2, "height": 2, "first_slot": 1}, "inventory": {"first_slot": 5}}"#;
        let (layouts, errors) = Layouts::parse([
            ("bei", "bei:crafting", crafting),
            ("m", "m:crafting", crafting),
            ("m", "m:bench", titled),
            ("m", "m:broken", "{"),
        ]);
        assert_eq!(errors.len(), 1);
        let translate = |key: &str| {
            if key == "m.bench" {
                "Bench".to_owned()
            } else {
                key.to_owned()
            }
        };
        let id = |title: &str| {
            layouts
                .for_menu("minecraft:crafting", title, &translate)
                .map(|l| l.id.clone())
        };
        assert_eq!(id("Bench").as_deref(), Some("m:bench"));
        assert_eq!(id("Crafting").as_deref(), Some("m:crafting"));
        let (base, _) = Layouts::parse([("bei", "bei:crafting", crafting)]);
        assert_eq!(
            base.for_menu("minecraft:crafting", "x", &translate)
                .map(|l| l.owner.as_str()),
            Some("bei")
        );
        assert!(
            base.for_menu("minecraft:furnace", "x", &translate)
                .is_none()
        );
    }

    #[test]
    fn place_in_grid_centres_what_is_under_half_the_grid() {
        assert_eq!(place_in_grid((3, 3), (1, 1), 1), [4]);
        assert_eq!(place_in_grid((3, 3), (1, 3), 3), [1, 4, 7]);
        assert_eq!(place_in_grid((3, 3), (3, 1), 3), [3, 4, 5]);
        assert_eq!(place_in_grid((3, 3), (2, 2), 4), [0, 1, 3, 4]);
        assert_eq!(place_in_grid((3, 3), (3, 3), 9), (0..9).collect::<Vec<_>>());
        assert_eq!(
            place_in_grid((3, 3), (1, 2), 2),
            [1, 4],
            "a ladder sits in the middle column"
        );
        assert_eq!(place_in_grid((2, 2), (1, 2), 2), [0, 2]);
        assert_eq!(place_in_grid((2, 2), (2, 2), 4), [0, 1, 2, 3]);
        assert_eq!(place_in_grid((1, 1), (1, 1), 1), [0]);
    }
}
