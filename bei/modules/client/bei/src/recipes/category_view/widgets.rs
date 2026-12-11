//! What a category draws besides its slots: textures, sprites, progress,
//! text, the shapeless icon, graphs and entities.

use pumpkin_mod_client::panel::{EntityOp, Op, ProgressOp, TextOp, TextureOp};
use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::types;

use super::text;
use crate::categories::{Align, Direction, Widget};
use crate::graph;
use crate::recipes::Recipe;
use crate::stacks::split_id;
use crate::text::{Lang, color, number};
use crate::ui::Panel;
use crate::units::{count, px, signed};

const DARK: u32 = 0xFF40_4040;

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

/// Draws `widget` for `recipe` at the corner `(ox, oy)` of a `width` wide category.
pub(super) fn draw_widget(
    b: &mut Panel,
    lang: &dyn Lang,
    widget: &Widget,
    recipe: &Recipe,
    (ox, oy): (f32, f32),
    width: f32,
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
        Widget::Progress { .. } => draw_progress(b, widget, recipe, (ox, oy)),
        Widget::Text {
            x,
            y,
            align: al,
            color: hex,
            shadow,
            ..
        } => {
            if let Some(shown) = text_of(lang, widget, recipe) {
                b.op(text(shown, ox + x, oy + y, color(hex), *shadow, align(*al)));
            }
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
        Widget::Lines {
            x,
            y,
            spacing,
            color: hex,
            ..
        } => draw_lines(b, recipe, (ox + x, oy + y), *spacing, color(hex)),
        Widget::Shapeless { x, y, sprite } if recipe.shapeless() => {
            let (x, y) = (x.unwrap_or(width - 8.0), y.unwrap_or(0.0));
            let at = rect(ox + x, oy + y, 8.0, 8.0);
            b.sprite(sprite, at);
            b.tooltip(at, vec![lang.tr("bei.tooltip.shapeless", &[])]);
        }
        Widget::Shapeless { .. } => {}
    }
}

/// A progress widget: its ticks from the recipe's value, else its own, else 200.
fn draw_progress(b: &mut Panel, widget: &Widget, recipe: &Recipe, (ox, oy): (f32, f32)) {
    let Widget::Progress {
        sprite,
        x,
        y,
        width,
        height,
        direction: dir,
        ticks,
        ticks_value,
        shrink,
        steps,
    } = widget
    else {
        return;
    };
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
        shrink: *shrink,
        steps: steps.clone(),
    }));
}

/// The recipe's text lines from `(x, y)` down, `spacing` apart.
fn draw_lines(b: &mut Panel, recipe: &Recipe, (x, y): (f32, f32), spacing: f32, color: u32) {
    for (i, line) in recipe.lines.iter().enumerate() {
        let line_y = y + px(i) * (9.0 + spacing);
        b.op(text(
            line.clone(),
            x,
            line_y,
            color,
            false,
            types::Align::Left,
        ));
    }
}

/// What a text widget says for `recipe`; `None` without its value.
fn text_of(lang: &dyn Lang, widget: &Widget, recipe: &Recipe) -> Option<String> {
    let Widget::Text {
        text: key,
        value,
        divide,
        format,
        hide_zero,
        fallback,
        single,
        ..
    } = widget
    else {
        return None;
    };
    let Some(name) = value.as_deref() else {
        return Some(lang.tr(key, &[]));
    };
    let Some(value) = recipe.value(name) else {
        return fallback
            .as_ref()
            .map(|f| lang.tr(key, std::slice::from_ref(f)));
    };
    let value = value / divide.max(f32::EPSILON);
    if let Some(single) = single
        .as_deref()
        .filter(|_| (value - 1.0).abs() < f32::EPSILON)
    {
        return Some(lang.tr(single, &[]));
    }
    (!hide_zero || value > 0.0).then(|| lang.tr(key, &[format.show(value)]))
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
