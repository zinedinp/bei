//! One recipe drawn as its category lays it out: the widgets, then the
//! slots (`IRecipeCategory.draw` as data), as panel ops.

use pumpkin_mod_client::panel::{CycleOp, ItemOp, Op, TextOp};
use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::types;

use super::index::RecipeIndex;
use super::{Recipe, Slot};
use crate::categories::{Category, Role};
use crate::ingredient::Ingredient;
use crate::layouts::{crafting_index, place_in_grid, shapeless_size};
use crate::stacks::split_id;
use crate::text::{Lang, amount, percent};
use crate::ui::{Panel, nav};
use crate::units::px;

/// `GuiColor.RECIPE_TRANSFER_MISSING_SLOT_HIGHLIGHT`.
const MISSING: u32 = 0x66FF_0000;

/// A slot of the recipe, placed relative to the category's corner; a
/// `render_only` slot's `index` is its spec's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub x: f32,
    pub y: f32,
    pub big: bool,
    pub role: Role,
    pub index: usize,
}

/// A namespace's mod name.
pub type ModName<'a> = &'a dyn Fn(&str) -> Option<String>;

/// What slot tooltips say besides the slot's own lines.
#[derive(Clone, Copy, Default)]
pub struct Tips<'a> {
    /// Names the mod under stacks of one mod, and "Recipe By" under the
    /// outputs of another mod's recipe (JEI's mod name tooltip and
    /// `OutputSlotTooltipCallback`).
    pub mod_name: Option<ModName<'a>>,
    /// Advanced tooltips (F3+H): the recipe's id under its outputs.
    pub advanced: bool,
}

/// A recipe as the screen draws it.
#[derive(Clone, Copy)]
pub struct RecipeView<'a> {
    pub category: &'a Category,
    pub recipe: &'a Recipe,
    /// What `render_only` slots list.
    pub index: &'a RecipeIndex,
    /// The category's corner on the screen.
    pub at: (f32, f32),
    pub tips: Tips<'a>,
}

/// The inputs the player lacks and the `+` region that shows them while
/// hovered (`RecipeTransferErrorMissingSlots.showError`).
#[derive(Clone, Copy, Debug)]
pub struct Lacking<'a> {
    pub inputs: &'a [usize],
    pub plus: u32,
}

/// Where each of the recipe's slots goes in `category`.
#[must_use]
pub fn place(category: &Category, recipe: &Recipe) -> Vec<Placed> {
    let mut out = Vec::new();
    for (n, spec) in category.slots.iter().enumerate() {
        let count_ = match spec.role {
            Role::Input => recipe.inputs.len(),
            Role::Output => recipe.outputs.len(),
            Role::RenderOnly => {
                out.push(Placed {
                    x: spec.x,
                    y: spec.y,
                    big: spec.big,
                    role: spec.role,
                    index: n,
                });
                continue;
            }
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
pub fn slot<'a>(view: &RecipeView<'a>, placed: &Placed) -> Option<&'a Slot> {
    match placed.role {
        Role::Input => view.recipe.inputs.get(placed.index),
        Role::Output => view.recipe.outputs.get(placed.index),
        Role::RenderOnly => {
            let spec = view.category.slots.get(placed.index)?;
            view.index.list(spec.recipe_type.as_deref()?)
        }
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

/// The tooltip lines BEI adds under slot `slot` of `view`, in JEI's order:
/// the amount, chance and notes, "Accepts any" a tag, who made an output's
/// recipe and its id, then the stacks' mod.
#[must_use]
pub fn slot_tips(lang: &dyn Lang, view: &RecipeView, role: Role, slot: &Slot) -> Vec<String> {
    let mut lines = slot_lines(lang, slot);
    if let Some(tag) = &slot.tag {
        lines.push(format!(
            "§7{}",
            lang.tr("bei.tooltip.recipe.tag", &[format!("#{tag}")])
        ));
    }
    // A bucket drawn for its fluid says which.
    if let (Some(fluid), false) = (&slot.fluid, slot.stacks.is_empty()) {
        let (namespace, path) = split_id(fluid);
        let name = lang.tr(&format!("block.{namespace}.{path}"), &[]);
        lines.push(format!(
            "§7{}",
            lang.tr("bei.tooltip.recipe.fluid", &[name])
        ));
    }
    let tips = view.tips;
    let id = view.recipe.id.as_deref().filter(|_| role == Role::Output);
    let one_mod = slot.stacks.split_first().is_some_and(|(first, rest)| {
        rest.iter()
            .all(|s| split_id(&s.id).0 == split_id(&first.id).0)
    });
    let namespace = slot.stacks.first().map(|s| split_id(&s.id).0);
    if let (Some(id), Some(mod_name)) = (id, tips.mod_name) {
        let by = split_id(id).0;
        let made = slot.first().map(|i| i.namespace().to_owned());
        if made.as_deref() != Some(by)
            && let Some(name) = mod_name(by)
        {
            lines.push(format!("§7{}", lang.tr("bei.tooltip.recipe.by", &[name])));
        }
    }
    if let Some(id) = id.filter(|_| tips.advanced) {
        lines.push(format!(
            "§8{}",
            lang.tr("bei.tooltip.recipe.id", &[id.to_owned()])
        ));
    }
    if let (true, Some(namespace), Some(mod_name)) = (one_mod, namespace, tips.mod_name)
        && let Some(name) = mod_name(namespace)
    {
        lines.push(format!("§9§o{name}"));
    }
    lines
}

/// Draws `view` with slot regions as parts of `region`: each filled slot
/// lights up under the mouse as `RecipeSlot.draw` does; `lacking` inputs get
/// a red wash over them while the `+` is hovered.
pub fn draw(
    b: &mut Panel,
    region: u32,
    lang: &dyn Lang,
    view: &RecipeView,
    lacking: Option<Lacking>,
) {
    let RecipeView {
        category,
        recipe,
        at: (ox, oy),
        ..
    } = *view;
    for widget in &category.widgets {
        widgets::draw_widget(b, lang, widget, recipe, (ox, oy), category.width);
    }
    slot_backgrounds(b, category, recipe, (ox, oy));
    for placed in place(category, recipe) {
        let (x, y) = (ox + placed.x, oy + placed.y);
        let Some(slot) = slot(view, &placed).filter(|s| !s.is_empty()) else {
            continue;
        };
        let mut extra = slot_tips(lang, view, placed.role, slot);
        let spec = category.slots.get(placed.index);
        let note = spec
            .filter(|_| placed.role == Role::RenderOnly)
            .and_then(|s| s.note.as_deref());
        if let Some(note) = note {
            extra.insert(0, format!("§6§o{}", lang.tr(note, &[])));
        }
        let part = b.part(region);
        let bounds = [x, y, 16.0, 16.0];
        b.highlight(Some(part), bounds, false);
        // A fluid is drawn when no item stands for it; its bucket otherwise,
        // as the slot takes the bucket.
        match (&slot.fluid, slot.stacks.as_slice()) {
            (Some(fluid), []) => {
                b.op(Ingredient::Fluid(fluid.clone()).op((x, y), false, extra));
            }
            (_, [stack]) => {
                b.op(Op::Item(ItemOp {
                    stack: stack.clone(),
                    x,
                    y,
                    decorations: slot.amount.is_none(),
                    tooltip: true,
                    extra,
                }));
            }
            (_, stacks) => {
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
        b.highlight(Some(part), bounds, true);
        if let Some(lacking) = lacking
            && placed.role == Role::Input
            && lacking.inputs.contains(&placed.index)
        {
            b.hover(lacking.plus, true, |b| {
                b.fill(rect(x, y, 16.0, 16.0), MISSING);
            });
        }
        b.region(part, rect(x, y, 16.0, 16.0), true);
        b.nav(nav::RECIPES);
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
                Role::RenderOnly => spec.index + 1,
            };
            let columns = spec.columns.max(1);
            (
                columns,
                len.saturating_sub(spec.index)
                    .min(columns * spec.rows.max(1)),
            )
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
