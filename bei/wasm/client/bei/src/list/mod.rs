//! The grids beside the menu, the item list and the bookmarks, with their
//! page rows, the search bar and the buttons, drawn as panel ops after
//! JEI's `IngredientGridWithNavigation` and `IngredientListOverlay`.

pub mod area;
pub mod button;
pub mod grid;
pub mod layout;
pub mod search_bar;
pub mod tips;
pub mod toggles;

use pumpkin_mod_client::panel::{ItemOp, Op, TextOp};
use pumpkin_mod_client::stack::ItemStack;
use pumpkin_mod_client::types::Align;

pub use area::Area;
pub use grid::{Arrow, Hit, ItemGrid, Side};

use crate::ui::Panel;
use crate::units::px;
use button::{ARROW_NEXT, ARROW_PREVIOUS, Look};

pub const PAGE_BACK: &str = "minecraft:recipe_book/page_backward";
pub const PAGE_FORWARD: &str = "minecraft:recipe_book/page_forward";
/// `EDIT_MODE_HIDDEN_INGREDIENT_OVERLAY`.
const HIDDEN_SINGLE: u32 = 0xDDFF_0000;
/// `EDIT_MODE_HIDDEN_WILDCARD_OVERLAY`.
const HIDDEN_WILDCARD: u32 = 0xDDFF_A500;
/// `PAGE_NAVIGATION_BACKGROUND`.
const NAV_BACKGROUND: u32 = 0x3000_0000;
/// `PAGE_NAVIGATION_TEXT`.
const NAV_TEXT: u32 = 0xFFFF_FFFF;
/// Over the slot under the mouse. Deviation: vanilla's `slot_highlight_back`
/// (white at 0x60 behind the stack) and `_front` (0x20 over it) as one wash,
/// since a region can only be washed over everything.
pub const SLOT_HIGHLIGHT: u32 = 0x60FF_FFFF;
/// A glyph of the page text: digits and `/` advance 6 pixels in vanilla's font.
const DIGIT: f32 = 6.0;

/// How edit mode hides a stack: by itself, by its item (wildcard), or both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hidden {
    pub single: bool,
    pub wildcard: bool,
}

/// One shown stack: the stack, its extra tooltip lines, and how edit mode marks it.
pub struct Shown {
    pub stack: ItemStack,
    pub extra: Vec<String>,
    pub hidden: Hidden,
}

/// The page of `grid` with `count` stacks and its page row, all as region
/// `id`; `stack` gives list entry `i`, `held` is a page button held down.
pub fn draw(
    b: &mut Panel,
    id: u32,
    grid: &ItemGrid,
    (count, held): (usize, Option<Arrow>),
    stack: impl Fn(usize) -> Option<Shown>,
) {
    if !grid.has_room() {
        return;
    }
    b.region(id, grid.background().rect(), true, None);
    for (i, index) in grid.shown(count).enumerate() {
        let Some(shown) = stack(index) else {
            continue;
        };
        let (sx, sy) = grid.cell(i);
        mark_hidden(b, (sx + 1.0, sy + 1.0), shown.hidden);
        b.op(Op::Item(ItemOp {
            stack: shown.stack,
            x: sx + 1.0,
            y: sy + 1.0,
            decorations: true,
            tooltip: true,
            extra: shown.extra,
        }));
        b.region(
            id,
            Area::new(sx, sy, grid::SLOT, grid::SLOT).rect(),
            true,
            Some(SLOT_HIGHLIGHT),
        );
    }
    navigation(b, id, grid, count, held);
}

/// `IngredientListRenderer.renderEditMode`: under the stack at `(x, y)`.
fn mark_hidden(b: &mut Panel, (x, y): (f32, f32), hidden: Hidden) {
    match (hidden.single, hidden.wildcard) {
        (true, true) => {
            b.fill(Area::new(x, y, 16.0, 8.0).rect(), HIDDEN_WILDCARD);
            b.fill(Area::new(x, y + 8.0, 16.0, 8.0).rect(), HIDDEN_SINGLE);
        }
        (false, true) => {
            b.fill(Area::new(x, y, 16.0, 16.0).rect(), HIDDEN_WILDCARD);
        }
        (true, false) => {
            b.fill(Area::new(x, y, 16.0, 16.0).rect(), HIDDEN_SINGLE);
        }
        (false, false) => {}
    }
}

/// `PageNavigation.draw`: the buttons, inactive on a single page, and
/// "page/pages" between them on a dark wash, when the text fits.
fn navigation(b: &mut Panel, id: u32, grid: &ItemGrid, count: usize, held: Option<Arrow>) {
    let [back, next] = grid.buttons();
    let pages = grid.pages(count);
    b.fill(
        Area::new(back.right(), back.y, next.x - back.right(), back.h).rect(),
        NAV_BACKGROUND,
    );
    let text = format!("{}/{pages}", grid.page + 1);
    let width = DIGIT * px(text.len());
    if width <= grid.nav.w - back.w - next.w {
        // `MathUtil.centerTextArea`; the host centres by `floor(width / 2)`, the same on an even row.
        b.op(Op::Text(TextOp {
            text,
            x: grid.nav.x + (grid.nav.w / 2.0).floor(),
            y: grid.nav.y + ((grid.nav.h - 9.0) / 2.0).round(),
            color: NAV_TEXT,
            shadow: true,
            align: Align::Center,
            max_width: None,
        }));
    }
    for (area, arrow, icon) in [
        (back, Arrow::Back, ARROW_PREVIOUS),
        (next, Arrow::Forward, ARROW_NEXT),
    ] {
        let look = if pages <= 1 {
            Look::Disabled
        } else if held == Some(arrow) {
            Look::Held
        } else {
            Look::Enabled
        };
        button::draw(b, id, area, look, icon);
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
