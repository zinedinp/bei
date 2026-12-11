//! Recipe categories (`data/<ns>/recipe_category/*.json` of every mod):
//! how the recipe screen lays out recipes of some types, and the items
//! that make them (`data/<ns>/recipe_catalyst/*.json`).

use serde::Deserialize;

use crate::stacks::{qualify, split_id};
use crate::text::number;

/// The font's line height.
const LINE: f32 = 9.0;

/// What a slot shows of a recipe.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Input,
    Output,
    /// JEI's `RENDER_ONLY`: the first inputs of every recipe of the slot's
    /// `recipe_type`, not an input of the recipe (a furnace's fuels).
    RenderOnly,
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
    /// The output slot's 26x26 background instead of the 18x18 one.
    #[serde(default)]
    pub big: bool,
    /// Draws the slot background or not, whatever `slot_frames` says.
    #[serde(default)]
    pub frame: Option<bool>,
    /// A `render_only` slot's recipe type.
    #[serde(default)]
    pub recipe_type: Option<String>,
    /// A translation key heading the slot's tooltip lines in gold italics.
    #[serde(default)]
    pub note: Option<String>,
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

/// How a text widget writes its number.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NumberFormat {
    /// Up to two decimals: `1.5`, `2`.
    #[default]
    Plain,
    /// Java's `int` division: `7`.
    Integer,
    /// Java's `Float.toString`: `1.0`, `0.35`.
    Float,
}

impl NumberFormat {
    #[must_use]
    pub fn show(self, value: f32) -> String {
        match self {
            Self::Plain => number(value),
            Self::Integer => number(value.trunc()),
            Self::Float => {
                let text = number(value);
                if text.contains('.') {
                    text
                } else {
                    format!("{text}.0")
                }
            }
        }
    }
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
    /// A sprite filled over `ticks` (or the recipe's value `ticks_value`);
    /// `shrink` empties it instead, `steps` jumps through set lengths.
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
        #[serde(default)]
        shrink: bool,
        #[serde(default)]
        steps: Vec<f32>,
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
        format: NumberFormat,
        /// Nothing shows while the value is zero or less.
        #[serde(default)]
        hide_zero: bool,
        /// Takes `%s` when the recipe lacks the value; without it the text is left out.
        #[serde(default)]
        fallback: Option<String>,
        /// The text instead while the value is exactly 1 ("Smelts 1 item").
        #[serde(default)]
        single: Option<String>,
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
    /// The recipe's text lines (an information page), `spacing` apart,
    /// wrapped to `width` (default: the rest of the category).
    Lines {
        x: f32,
        y: f32,
        #[serde(default)]
        width: Option<f32>,
        #[serde(default = "line_spacing")]
        spacing: f32,
        #[serde(default = "black")]
        color: String,
    },
    /// `ShapelessIcon`: 8x8, only for a crafting recipe without a shape;
    /// the top right corner unless placed.
    Shapeless {
        #[serde(default)]
        x: Option<f32>,
        #[serde(default)]
        y: Option<f32>,
        #[serde(default = "shapeless_sprite")]
        sprite: String,
    },
}

fn shapeless_sprite() -> String {
    "bei:icons/shapeless_icon_v2".to_owned()
}

const fn texture_size() -> f32 {
    256.0
}

const fn one_f() -> f32 {
    1.0
}

const fn line_spacing() -> f32 {
    2.0
}

fn black() -> String {
    "#000000".to_owned()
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
    /// JEI's slot backgrounds under the slots.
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
        if raw
            .slots
            .iter()
            .any(|s| s.role == Role::RenderOnly && s.recipe_type.is_none())
        {
            return Err("a render_only slot needs a recipe_type".to_owned());
        }
        Ok(Self {
            id: id.to_owned(),
            title: raw.title,
            icon: qualify(&raw.icon),
            recipe_types: raw.recipe_types.iter().map(|t| qualify(t)).collect(),
            width: raw.width,
            height: raw.height,
            order: raw.order,
            slots: raw
                .slots
                .into_iter()
                .map(|mut slot| {
                    slot.recipe_type = slot.recipe_type.map(|t| qualify(&t));
                    slot
                })
                .collect(),
            widgets: raw.widgets,
            slot_frames: raw.slot_frames,
            catalysts: Vec::new(),
        })
    }

    #[must_use]
    pub fn shows(&self, recipe_type: &str) -> bool {
        self.recipe_types.iter().any(|t| t == recipe_type)
    }

    /// The recipe types its `render_only` slots list.
    pub fn listed_types(&self) -> impl Iterator<Item = &str> {
        self.slots.iter().filter_map(|s| s.recipe_type.as_deref())
    }

    /// Its `lines` widget's width and how many lines fit under it, at least one.
    #[must_use]
    pub fn lines_box(&self) -> Option<(f32, usize)> {
        self.widgets.iter().find_map(|w| match w {
            Widget::Lines {
                x,
                y,
                width,
                spacing,
                ..
            } => {
                let width = width.unwrap_or(self.width - x).max(1.0);
                let fit = ((self.height - y + spacing) / (LINE + spacing)).floor();
                Some((width, crate::units::count(fit).max(1)))
            }
            _ => None,
        })
    }

    /// Whether `name` names it: its id, or its path alone (`smelting`).
    #[must_use]
    pub fn named(&self, name: &str) -> bool {
        self.id == name || (!name.contains(':') && split_id(&self.id).1 == name)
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

    /// Leaves out the `disabled` categories and puts those in `order`
    /// first, in that order (JEI's category sort order and hidden categories).
    pub fn configure(&mut self, order: &[String], disabled: &[String]) {
        self.list.retain(|c| !disabled.iter().any(|d| c.named(d)));
        let rank = |c: &Category| order.iter().position(|o| c.named(o)).unwrap_or(usize::MAX);
        self.list.sort_by(|a, b| {
            rank(a)
                .cmp(&rank(b))
                .then(a.order.cmp(&b.order))
                .then_with(|| a.id.cmp(&b.id))
        });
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
mod tests;
