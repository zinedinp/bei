//! Recipe categories (`data/<ns>/recipe_category/*.json` of every mod):
//! how the recipe screen lays out recipes of some types, and the items
//! that make them (`data/<ns>/recipe_catalyst/*.json`).

use serde::Deserialize;

use crate::stacks::qualify;

/// What a slot shows of a recipe.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Input,
    Output,
}

/// Slots at `x, y`: one, a `columns x rows` block of consecutive ones, or
/// the crafting grid `grid` that places a shaped recipe as vanilla does.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SlotSpec {
    pub role: Role,
    #[serde(default)]
    pub index: usize,
    pub x: f32,
    pub y: f32,
    #[serde(default)]
    pub grid: Option<[usize; 2]>,
    #[serde(default = "one")]
    pub columns: usize,
    #[serde(default = "one")]
    pub rows: usize,
    /// A 26x26 result frame instead of 18x18.
    #[serde(default)]
    pub big: bool,
}

const fn one() -> usize {
    1
}

/// Which way a progress sprite fills.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    #[default]
    Right,
    Up,
    Left,
    Down,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

/// What a category draws besides its slots.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Widget {
    /// A part of a texture, as `GuiGraphics.blit`, 256x256 unless given.
    Texture {
        texture: String,
        x: f32,
        y: f32,
        u: f32,
        v: f32,
        width: f32,
        height: f32,
        #[serde(default = "texture_size")]
        texture_width: f32,
        #[serde(default = "texture_size")]
        texture_height: f32,
    },
    /// A GUI sprite (`minecraft:container/furnace/lit_progress`).
    Sprite {
        sprite: String,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    /// A sprite filled over `ticks` (or the recipe's value `ticks_value`).
    Progress {
        sprite: String,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        #[serde(default)]
        direction: Direction,
        #[serde(default)]
        ticks: Option<f32>,
        #[serde(default)]
        ticks_value: Option<String>,
    },
    /// A translated text; `%s` takes the recipe's `value`, divided by `divide`.
    Text {
        text: String,
        x: f32,
        y: f32,
        #[serde(default)]
        value: Option<String>,
        #[serde(default = "one_f")]
        divide: f32,
        #[serde(default)]
        align: Align,
        #[serde(default = "gray")]
        color: String,
        #[serde(default)]
        shadow: bool,
    },
    /// The recipe's graph as columns over `width x height`.
    Graph {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        #[serde(default = "graph_color")]
        color: String,
    },
    /// The recipe's entity, turning toward the mouse, with its name.
    Entity {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },
    /// A sprite shown only for a crafting recipe without a shape.
    Shapeless {
        x: f32,
        y: f32,
        #[serde(default = "shapeless_sprite")]
        sprite: String,
    },
}

fn shapeless_sprite() -> String {
    "bei:shapeless".to_owned()
}

const fn texture_size() -> f32 {
    256.0
}

const fn one_f() -> f32 {
    1.0
}

fn gray() -> String {
    "#404040".to_owned()
}

fn graph_color() -> String {
    "#3FA0FF".to_owned()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    title: String,
    icon: String,
    recipe_types: Vec<String>,
    width: f32,
    height: f32,
    #[serde(default)]
    order: i32,
    #[serde(default)]
    slots: Vec<SlotSpec>,
    #[serde(default)]
    widgets: Vec<Widget>,
    /// Vanilla slot frames under the slots.
    #[serde(default = "yes")]
    slot_frames: bool,
}

const fn yes() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq)]
pub struct Category {
    /// `namespace:path` of its file.
    pub id: String,
    /// A translation key.
    pub title: String,
    /// The tab's item.
    pub icon: String,
    pub recipe_types: Vec<String>,
    pub width: f32,
    pub height: f32,
    pub order: i32,
    pub slots: Vec<SlotSpec>,
    pub widgets: Vec<Widget>,
    pub slot_frames: bool,
    /// The items that make its recipes, from the catalyst files.
    pub catalysts: Vec<String>,
}

impl Category {
    /// Parses one category file.
    ///
    /// # Errors
    /// What is wrong with the JSON.
    pub fn parse(id: &str, json: &str) -> Result<Self, String> {
        let raw: Raw = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if raw.width <= 0.0 || raw.height <= 0.0 {
            return Err("width and height must be positive".to_owned());
        }
        Ok(Self {
            id: id.to_owned(),
            title: raw.title,
            icon: qualify(&raw.icon),
            recipe_types: raw.recipe_types.iter().map(|t| qualify(t)).collect(),
            width: raw.width,
            height: raw.height,
            order: raw.order,
            slots: raw.slots,
            widgets: raw.widgets,
            slot_frames: raw.slot_frames,
            catalysts: Vec::new(),
        })
    }

    #[must_use]
    pub fn shows(&self, recipe_type: &str) -> bool {
        self.recipe_types.iter().any(|t| t == recipe_type)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCatalyst {
    category: String,
    items: Vec<String>,
}

/// Every mod's categories, by order then id.
#[derive(Debug, Default)]
pub struct Categories {
    list: Vec<Category>,
}

impl Categories {
    /// Categories and catalysts from `(id, json)` files; what is wrong, by file.
    #[must_use]
    pub fn parse<'a>(
        categories: impl IntoIterator<Item = (&'a str, &'a str)>,
        catalysts: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> (Self, Vec<String>) {
        let mut errors = Vec::new();
        let mut list: Vec<Category> = categories
            .into_iter()
            .filter_map(|(id, json)| {
                Category::parse(id, json)
                    .map_err(|e| errors.push(format!("{id}: {e}")))
                    .ok()
            })
            .collect();
        list.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        for (id, json) in catalysts {
            let raw: RawCatalyst = match serde_json::from_str(json) {
                Ok(raw) => raw,
                Err(e) => {
                    errors.push(format!("{id}: {e}"));
                    continue;
                }
            };
            let target = qualify(&raw.category);
            let Some(category) = list.iter_mut().find(|c| c.id == target) else {
                errors.push(format!("{id}: catalysts for the unknown category {target}"));
                continue;
            };
            for item in raw.items {
                let item = qualify(&item);
                if !category.catalysts.contains(&item) {
                    category.catalysts.push(item);
                }
            }
        }
        (Self { list }, errors)
    }

    #[must_use]
    pub fn list(&self) -> &[Category] {
        &self.list
    }

    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Category> {
        self.list.get(index)
    }

    /// The first category that shows `recipe_type`.
    #[must_use]
    pub fn for_type(&self, recipe_type: &str) -> Option<usize> {
        self.list.iter().position(|c| c.shows(recipe_type))
    }

    /// The categories `item` is a catalyst of.
    pub fn catalyst_of<'a>(&'a self, item: &'a str) -> impl Iterator<Item = usize> + 'a {
        self.list
            .iter()
            .enumerate()
            .filter(move |(_, c)| c.catalysts.iter().any(|i| i == item))
            .map(|(i, _)| i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CRAFTING: &str = r##"{
        "title": "bei.category.crafting", "icon": "crafting_table",
        "recipe_types": ["crafting"], "width": 116, "height": 54, "order": 5,
        "slots": [
            {"role": "input", "x": 1, "y": 1, "grid": [3, 3]},
            {"role": "output", "x": 95, "y": 19, "big": true}
        ],
        "widgets": [
            {"type": "texture", "texture": "minecraft:gui/container/crafting_table.png",
             "x": 0, "y": 0, "u": 29, "v": 16, "width": 116, "height": 54},
            {"type": "shapeless", "x": 97, "y": 0},
            {"type": "text", "text": "t", "x": 0, "y": 0, "value": "cooking_time", "divide": 20, "color": "#FF0000"},
            {"type": "progress", "sprite": "s", "x": 0, "y": 0, "width": 4, "height": 4, "direction": "up", "ticks": 300}
        ]
    }"##;

    #[test]
    fn categories_parse_sort_and_take_catalysts() {
        let smelting = r#"{"title": "s", "icon": "furnace", "recipe_types": ["smelting"], "width": 82, "height": 54}"#;
        let (categories, errors) = Categories::parse(
            [("bei:crafting", CRAFTING), ("bei:smelting", smelting)],
            [
                (
                    "bei:crafting",
                    r#"{"category": "bei:crafting", "items": ["crafting_table", "crafter", "crafting_table"]}"#,
                ),
                (
                    "bei:nothing",
                    r#"{"category": "bei:nothing", "items": ["stone"]}"#,
                ),
            ],
        );
        assert_eq!(errors.len(), 1, "{errors:?}");
        let [smelting, crafting] = categories.list() else {
            unreachable!("two categories")
        };
        assert_eq!(smelting.id, "bei:smelting", "order 0 before 5");
        assert!(smelting.slot_frames);
        assert_eq!(crafting.icon, "minecraft:crafting_table");
        assert!(crafting.shows("minecraft:crafting"));
        assert_eq!(crafting.slots[0].grid, Some([3, 3]));
        assert_eq!(crafting.slots[1].columns, 1);
        assert!(crafting.slots[1].big);
        assert_eq!(
            crafting.catalysts,
            ["minecraft:crafting_table", "minecraft:crafter"]
        );
        assert!(
            matches!(&crafting.widgets[1], Widget::Shapeless { sprite, .. } if sprite == "bei:shapeless")
        );
        assert!(
            matches!(&crafting.widgets[2], Widget::Text { divide, align: Align::Left, color, .. } if (*divide - 20.0).abs() < 0.1 && color == "#FF0000")
        );
        assert!(matches!(
            &crafting.widgets[3],
            Widget::Progress {
                direction: Direction::Up,
                ticks: Some(_),
                ..
            }
        ));
        assert_eq!(
            categories
                .catalyst_of("minecraft:crafter")
                .collect::<Vec<_>>(),
            [1]
        );
        assert_eq!(categories.for_type("minecraft:smelting"), Some(0));
        assert_eq!(categories.for_type("minecraft:brewing"), None);
    }

    #[test]
    fn bad_categories_are_refused() {
        let (categories, errors) = Categories::parse(
            [
                ("a", &*CRAFTING.replace("\"shapeless\"", "\"hologram\"")),
                ("b", &*CRAFTING.replace("\"height\": 54,", "\"height\": 0,")),
            ],
            [],
        );
        assert_eq!(categories.list(), &[] as &[Category]);
        assert_eq!(errors.len(), 2);
    }
}
