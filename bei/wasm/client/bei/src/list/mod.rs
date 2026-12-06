//! The grids beside the menu: the item list and the bookmarks, drawn as
//! panel ops with a highlighting region per slot and arrow.

pub mod grid;

use pumpkin_mod_client::panel::{ItemOp, Op, TextOp};
use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::stack::ItemStack;
use pumpkin_mod_client::types::Align;

pub use grid::{Arrow, Hit, ItemGrid};

use crate::ui::{BUTTON_HOVER, Panel, SLOT_HOVER};

pub const PAGE_BACK: &str = "minecraft:recipe_book/page_backward";
pub const PAGE_FORWARD: &str = "minecraft:recipe_book/page_forward";
/// Over a stack that edit mode hides.
const HIDDEN_WASH: u32 = 0x60FF_0000;

/// One shown stack: the stack, its extra tooltip lines, and whether it is washed red.
pub struct Shown {
    pub stack: ItemStack,
    pub extra: Vec<String>,
    pub marked: bool,
}

/// The page row and the page of `grid` with `count` stacks, all as region
/// `id`; `stack` gives list entry `i`.
pub fn draw(
    b: &mut Panel,
    id: u32,
    grid: &ItemGrid,
    count: usize,
    stack: impl Fn(usize) -> Option<Shown>,
) {
    let [left, top, width, height] = grid.area;
    b.region(id, rect(left, top, width, height), true, None);
    if grid.per_page() == 0 {
        return;
    }
    let pages = grid.pages(count);
    if pages > 1 {
        for (sprite, (ax, ay)) in [PAGE_BACK, PAGE_FORWARD].into_iter().zip(grid.arrows()) {
            let at = rect(ax, ay, grid::ARROW.0, grid::ARROW.1);
            b.sprite(sprite, at);
            b.region(id, at, true, Some(BUTTON_HOVER));
        }
        b.op(Op::Text(TextOp {
            text: format!("{}/{pages}", grid.page + 1),
            x: grid.middle(),
            y: top + 5.0,
            color: 0xFFFF_FFFF,
            shadow: true,
            align: Align::Center,
            max_width: None,
        }));
    }
    for (i, index) in grid.shown(count).enumerate() {
        let Some(shown) = stack(index) else {
            continue;
        };
        let (sx, sy) = grid.cell(i);
        let slot = rect(sx + 1.0, sy + 1.0, 16.0, 16.0);
        b.op(Op::Item(ItemOp {
            stack: shown.stack,
            x: sx + 1.0,
            y: sy + 1.0,
            decorations: true,
            tooltip: true,
            extra: shown.extra,
        }));
        if shown.marked {
            b.fill(slot, HIDDEN_WASH);
        }
        b.region(id, slot, true, Some(SLOT_HOVER));
    }
}

/// The stacks on the shown page, for warming their icons.
#[must_use]
pub fn page_stacks(
    grid: &ItemGrid,
    count: usize,
    stack: impl Fn(usize) -> Option<ItemStack>,
) -> Vec<ItemStack> {
    grid.shown(count).filter_map(stack).collect()
}
