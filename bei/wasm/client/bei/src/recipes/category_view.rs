//! One recipe drawn as its category lays it out: the widgets, then the
//! slots (`IRecipeCategory.draw` as data), as panel ops.

use pumpkin_mod_client::panel::{CycleOp, ItemOp, Op, TextOp};
use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::types;

use super::{Recipe, Slot};
use crate::categories::{Category, Role};
use crate::layouts::{crafting_index, place_in_grid, shapeless_size};
use crate::text::{Lang, amount, percent};
use crate::ui::{Panel, SLOT_HOVER};
use crate::units::px;

/// Over inputs the player lacks.
const MISSING: u32 = 0x66FF_0000;

/// A slot of the recipe, placed relative to the category's corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub x: f32,
    pub y: f32,
    pub big: bool,
    pub role: Role,
    pub index: usize,
}

/// Where each of the recipe's slots goes in `category`.
#[must_use]
pub fn place(category: &Category, recipe: &Recipe) -> Vec<Placed> {
    let mut out = Vec::new();
    for spec in &category.slots {
        let count_ = match spec.role {
            Role::Input => recipe.inputs.len(),
            Role::Output => recipe.outputs.len(),
        };
        let at = |i: usize, column: usize, row: usize| Placed {
            x: spec.x + px(column) * 18.0,
            y: spec.y + px(row) * 18.0,
            big: spec.big,
            role: spec.role,
            index: i,
        };
        if let Some([gw, gh]) = spec.grid {
            for (i, cell) in grid_cells((gw, gh), recipe, count_.saturating_sub(spec.index))
                .into_iter()
                .enumerate()
            {
                out.push(at(spec.index + i, cell % gw.max(1), cell / gw.max(1)));
            }
            continue;
        }
        let columns = spec.columns.max(1);
        for i in 0..columns * spec.rows.max(1) {
            if spec.index + i < count_ {
                out.push(at(spec.index + i, i % columns, i / columns));
            }
        }
    }
    out
}

/// The cells of a `grid` the recipe's `inputs` go to: JEI's
/// `CraftingGridHelper` for 3x3, vanilla's placement for other grids.
fn grid_cells(grid: (usize, usize), recipe: &Recipe, inputs: usize) -> Vec<usize> {
    if grid == (3, 3) {
        let side = shapeless_size(inputs);
        let shape = recipe.shape.unwrap_or((side, side));
        return (0..inputs.min(shape.0 * shape.1))
            .map(|i| crafting_index(i, shape))
            .take_while(|&cell| cell < 9)
            .collect();
    }
    let shape = recipe.shape.unwrap_or(grid);
    place_in_grid(grid, shape, inputs.min(shape.0 * shape.1))
}

/// The slot `placed` points at.
#[must_use]
pub fn slot<'a>(recipe: &'a Recipe, placed: &Placed) -> Option<&'a Slot> {
    match placed.role {
        Role::Input => recipe.inputs.get(placed.index),
        Role::Output => recipe.outputs.get(placed.index),
    }
}

/// A slot's grey tooltip lines after the item's own: amount, chance and notes.
#[must_use]
pub fn slot_lines(lang: &dyn Lang, slot: &Slot) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some((lo, hi)) = slot.amount {
        lines.push(lang.tr("bei.tooltip.amount", &[amount(lo, hi)]));
    }
    if let Some(chance) = slot.chance {
        lines.push(lang.tr("bei.tooltip.chance", &[percent(chance)]));
    }
    lines.extend(slot.notes.iter().map(|n| lang.tr(n, &[])));
    lines.into_iter().map(|l| format!("§7{l}")).collect()
}

/// Draws `recipe` at `(ox, oy)` with slot regions `region`; `missing` inputs get a red wash.
pub fn draw(
    b: &mut Panel,
    region: u32,
    lang: &dyn Lang,
    category: &Category,
    recipe: &Recipe,
    (ox, oy): (f32, f32),
    missing: &[usize],
) {
    for widget in &category.widgets {
        widgets::draw_widget(b, lang, widget, recipe, (ox, oy), category.width);
    }
    slot_backgrounds(b, category, recipe, (ox, oy));
    for placed in place(category, recipe) {
        let (x, y) = (ox + placed.x, oy + placed.y);
        let Some(slot) = slot(recipe, &placed) else {
            continue;
        };
        if placed.role == Role::Input && missing.contains(&placed.index) {
            b.fill(rect(x, y, 16.0, 16.0), MISSING);
        }
        let extra = slot_lines(lang, slot);
        match slot.stacks.as_slice() {
            [] => {}
            [stack] => {
                b.op(Op::Item(ItemOp {
                    stack: stack.clone(),
                    x,
                    y,
                    decorations: slot.amount.is_none(),
                    tooltip: true,
                    extra,
                }));
            }
            stacks => {
                b.op(Op::Cycle(CycleOp {
                    stacks: stacks.to_vec(),
                    x,
                    y,
                    period: 20,
                    tooltip: true,
                    extra,
                }));
            }
        }
        if !slot.is_empty() {
            b.region(region, rect(x, y, 16.0, 16.0), true, Some(SLOT_HOVER));
        }
        // A range replaces the count (`1-3`).
        if let Some((lo, hi)) = slot.amount {
            b.op(text(
                amount(lo, hi),
                x + 17.0,
                y + 9.0,
                0xFFFF_FFFF,
                true,
                types::Align::Right,
            ));
        }
    }
}

fn text(text: String, x: f32, y: f32, color: u32, shadow: bool, align: types::Align) -> Op {
    Op::Text(TextOp {
        text,
        x,
        y,
        color,
        shadow,
        align,
        max_width: None,
    })
}

/// `setStandardSlotBackground` and `setOutputSlotBackground`: every cell of
/// a grid, the filled slots of other blocks.
fn slot_backgrounds(b: &mut Panel, category: &Category, recipe: &Recipe, (ox, oy): (f32, f32)) {
    for spec in &category.slots {
        if !spec.frame.unwrap_or(category.slot_frames) {
            continue;
        }
        let (columns, cells) = if let Some([gw, gh]) = spec.grid {
            (gw.max(1), gw * gh)
        } else {
            let len = match spec.role {
                Role::Input => recipe.inputs.len(),
                Role::Output => recipe.outputs.len(),
            };
            let columns = spec.columns.max(1);
            (columns, len.saturating_sub(spec.index).min(columns * spec.rows.max(1)))
        };
        for i in 0..cells {
            let x = ox + spec.x + px(i % columns) * 18.0;
            let y = oy + spec.y + px(i / columns) * 18.0;
            if spec.big {
                b.sprite("bei:output_slot", rect(x - 5.0, y - 5.0, 26.0, 26.0));
            } else {
                b.sprite("bei:slot", rect(x - 1.0, y - 1.0, 18.0, 18.0));
            }
        }
    }
}

#[cfg(test)]
mod tests;
mod widgets;
