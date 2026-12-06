//! One recipe drawn as its category lays it out: the widgets, then the
//! slots (`IRecipeCategory.draw` as data), as panel ops.

use pumpkin_mod_client::panel::{CycleOp, EntityOp, ItemOp, Op, ProgressOp, TextOp, TextureOp};
use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::types;

use super::{Recipe, Slot};
use crate::categories::{Align, Category, Direction, Role, Widget};
use crate::graph;
use crate::layouts::place_in_grid;
use crate::stacks::split_id;
use crate::text::{Lang, amount, color, number, percent};
use crate::ui::{Panel, SLOT_HOVER};
use crate::units::{count, px, signed};

/// Over inputs the player lacks.
const MISSING: u32 = 0x66FF_0000;
const DARK: u32 = 0xFF40_4040;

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
            let shape = recipe.shape.unwrap_or((gw, gh));
            let entries = count_.saturating_sub(spec.index).min(shape.0 * shape.1);
            for (i, cell) in place_in_grid((gw, gh), shape, entries)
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
        draw_widget(b, lang, widget, recipe, (ox, oy));
    }
    for placed in place(category, recipe) {
        let (x, y) = (ox + placed.x, oy + placed.y);
        if category.slot_frames {
            slot_frame(b, (x, y), placed.big);
        }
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

/// A vanilla slot frame: dark top and left, white bottom and right.
fn slot_frame(b: &mut Panel, (x, y): (f32, f32), big: bool) {
    let (x, y, size) = if big {
        (x - 5.0, y - 5.0, 26.0)
    } else {
        (x - 1.0, y - 1.0, 18.0)
    };
    b.fill(rect(x, y, size, size), 0xFF8B_8B8B);
    b.fill(rect(x, y, size - 1.0, 1.0), 0xFF37_3737);
    b.fill(rect(x, y, 1.0, size - 1.0), 0xFF37_3737);
    b.fill(rect(x + 1.0, y + size - 1.0, size - 1.0, 1.0), 0xFFFF_FFFF);
    b.fill(rect(x + size - 1.0, y + 1.0, 1.0, size - 1.0), 0xFFFF_FFFF);
}

const fn align(align: Align) -> types::Align {
    match align {
        Align::Left => types::Align::Left,
        Align::Center => types::Align::Center,
        Align::Right => types::Align::Right,
    }
}

const fn direction(direction: Direction) -> types::Direction {
    match direction {
        Direction::Right => types::Direction::Right,
        Direction::Up => types::Direction::Up,
        Direction::Left => types::Direction::Left,
        Direction::Down => types::Direction::Down,
    }
}

fn draw_widget(
    b: &mut Panel,
    lang: &dyn Lang,
    widget: &Widget,
    recipe: &Recipe,
    (ox, oy): (f32, f32),
) {
    match widget {
        Widget::Texture {
            texture,
            x,
            y,
            u,
            v,
            width,
            height,
            texture_width,
            texture_height,
        } => {
            b.op(Op::Texture(TextureOp {
                texture: texture.clone(),
                rect: rect(ox + x, oy + y, *width, *height),
                uv: rect(*u, *v, *width, *height),
                texture_width: *texture_width,
                texture_height: *texture_height,
            }));
        }
        Widget::Sprite {
            sprite,
            x,
            y,
            width,
            height,
        } => {
            b.sprite(sprite, rect(ox + x, oy + y, *width, *height));
        }
        Widget::Progress {
            sprite,
            x,
            y,
            width,
            height,
            direction: dir,
            ticks,
            ticks_value,
        } => {
            let total = ticks_value
                .as_deref()
                .and_then(|name| recipe.value(name))
                .or(*ticks)
                .unwrap_or(200.0);
            b.op(Op::Progress(ProgressOp {
                sprite: sprite.clone(),
                rect: rect(ox + x, oy + y, *width, *height),
                direction: direction(*dir),
                ticks: u32::try_from(count(total).max(1)).unwrap_or(u32::MAX),
            }));
        }
        Widget::Text {
            text: key,
            x,
            y,
            value,
            divide,
            align: al,
            color: hex,
            shadow,
        } => {
            let shown = match value.as_deref() {
                Some(name) => {
                    let Some(value) = recipe.value(name) else {
                        return;
                    };
                    lang.tr(key, &[number(value / divide.max(f32::EPSILON))])
                }
                None => lang.tr(key, &[]),
            };
            b.op(text(shown, ox + x, oy + y, color(hex), *shadow, align(*al)));
        }
        Widget::Graph {
            x,
            y,
            width,
            height,
            color: hex,
        } => draw_graph(
            b,
            lang,
            recipe,
            [ox + x, oy + y, *width, *height],
            color(hex),
        ),
        Widget::Entity {
            x,
            y,
            width,
            height,
        } => draw_entity(b, lang, recipe, [ox + x, oy + y, *width, *height]),
        Widget::Shapeless { x, y, sprite } => {
            if recipe.shapeless() {
                let at = rect(ox + x, oy + y, 18.0, 15.0);
                b.sprite(sprite, at);
                b.tooltip(at, vec![lang.tr("bei.tooltip.shapeless", &[])]);
            }
        }
    }
}

/// The recipe's graph as columns, its range below, a tooltip per height.
fn draw_graph(
    out: &mut Panel,
    lang: &dyn Lang,
    recipe: &Recipe,
    [x, y, w, h]: [f32; 4],
    color: u32,
) {
    let Some(graph) = &recipe.graph else {
        return;
    };
    out.fill(rect(x, y + h, w, 1.0), DARK);
    out.fill(rect(x - 1.0, y, 1.0, h + 1.0), DARK);
    for column in graph::columns(&graph.values, w, h) {
        out.fill(
            rect(x + column.x, y + h - column.height, 1.0, column.height),
            color,
        );
    }
    let last = graph.start + signed(graph.values.len()) - 1;
    out.op(text(
        graph.start.to_string(),
        x,
        y + h + 2.0,
        DARK,
        false,
        types::Align::Left,
    ));
    out.op(text(
        last.to_string(),
        x + w,
        y + h + 2.0,
        DARK,
        false,
        types::Align::Right,
    ));
    for span in graph::spans(&graph.values, w) {
        let level = graph.start + signed(span.step);
        let line = lang.tr(
            "bei.tooltip.graph",
            &[level.to_string(), number(graph.values[span.step])],
        );
        out.tooltip(
            rect(x + px(span.from), y, px(span.to - span.from), h),
            vec![line],
        );
    }
}

/// The entity turning in a square on the left with its name beside it;
/// only the name when the box is too low for a model.
fn draw_entity(out: &mut Panel, lang: &dyn Lang, recipe: &Recipe, [x, y, w, h]: [f32; 4]) {
    let Some(entity) = &recipe.entity else {
        return;
    };
    let key = recipe.entity_name.clone().unwrap_or_else(|| {
        let (namespace, path) = split_id(entity);
        format!("entity.{namespace}.{path}")
    });
    let name = lang.tr(&key, &[]);
    let middle = y + h / 2.0 - 4.0;
    if h >= 16.0 {
        out.op(Op::Entity(EntityOp {
            entity: entity.clone(),
            rect: rect(x, y, h, h),
        }));
        out.op(Op::Text(TextOp {
            text: name,
            x: x + h + 4.0,
            y: middle,
            color: DARK,
            shadow: false,
            align: types::Align::Left,
            max_width: Some(w - h - 4.0),
        }));
    } else {
        out.op(Op::Text(TextOp {
            text: name,
            x: x + w / 2.0,
            y: middle,
            color: DARK,
            shadow: false,
            align: types::Align::Center,
            max_width: Some(w),
        }));
    }
}

#[cfg(test)]
mod tests;
