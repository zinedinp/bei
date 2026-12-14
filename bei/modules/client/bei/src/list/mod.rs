//! The grids beside the menu, the item list and the bookmarks, with their
//! page rows, the search bar and the buttons, drawn as panel ops after
//! JEI's `IngredientGridWithNavigation` and `IngredientListOverlay`.

pub mod area;
pub mod button;
pub mod grid;
pub mod layout;
pub mod navigation;
pub mod search_bar;
pub mod tips;
pub mod toggles;

use pumpkin_mod_client::panel::{Op, TextOp};
use pumpkin_mod_client::stack::ItemStack;
use pumpkin_mod_client::types::Align;

pub use area::Area;
pub use grid::{Arrow, Hit, ItemGrid, Side};

use crate::ingredient::Ingredient;
use crate::ui::{Nav, Panel};
use crate::units::px;
use button::{ARROW_NEXT, ARROW_PREVIOUS, Look};
use grid::SLOT;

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
/// A glyph of the page text: digits and `/` advance 6 pixels in vanilla's font.
const DIGIT: f32 = 6.0;

/// How edit mode hides a stack: by itself, by its item (wildcard), or both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hidden {
    pub single: bool,
    pub wildcard: bool,
}

/// One shown stack or fluid: it, its extra tooltip lines, how edit mode
/// marks it, and whether it stands for a recipe.
pub struct Shown {
    pub ingredient: Ingredient,
    pub extra: Vec<String>,
    pub hidden: Hidden,
    pub recipe: bool,
}

/// Over a recipe bookmark's stack.
///
/// Deviation: JEI's `RecipeBookmarkIcon` draws the category's icon at half
/// size in the bottom right; panels can't scale items, so JEI's 9x9 recipe
/// bookmark sprite sits there instead.
const RECIPE_MARK: &str = "bei:icons/recipe_bookmark";

/// What a grid's page shows besides its stacks.
#[derive(Clone, Copy, Debug, Default)]
pub struct Page {
    /// How many stacks the grid lists.
    pub count: usize,
    /// A page button held down.
    pub held: Option<Arrow>,
    /// The list index the keyboard selected: highlighted instead of the
    /// slot under the mouse (`IngredientGrid.getHighlightedSlot`).
    pub focused: Option<usize>,
}

/// The page of `grid` and its page row, as parts of region group `id`;
/// `stack` gives list entry `i`. The slot under the mouse gets vanilla's
/// highlight behind and over its stack (`IngredientGrid.drawContents`).
pub fn draw(
    b: &mut Panel,
    (id, nav): (u32, Nav),
    grid: &ItemGrid,
    page: Page,
    stack: impl Fn(usize) -> Option<Shown>,
) {
    if !grid.has_room() {
        return;
    }
    // The wheel over the gaps; the keys go to the slots.
    b.region(id, grid.background().rect(), true).nav_skip();
    for (i, index) in grid.shown(page.count).enumerate() {
        let Some(shown) = stack(index) else {
            continue;
        };
        let (sx, sy) = grid.cell(i);
        let cell = [sx, sy, SLOT, SLOT];
        let part = b.part(id);
        // `None`: no highlight; `Some(None)`: always (the selection).
        let highlight = match page.focused {
            Some(focused) if focused == index => Some(None),
            Some(_) => None,
            None => Some(Some(part)),
        };
        if let Some(when) = highlight {
            b.highlight(when, cell, false);
        }
        mark_hidden(b, (sx + 1.0, sy + 1.0), shown.hidden);
        let recipe = shown.recipe;
        b.op(shown.ingredient.op((sx + 1.0, sy + 1.0), true, shown.extra));
        if recipe {
            b.sprite(RECIPE_MARK, Area::new(sx + 8.0, sy + 8.0, 9.0, 9.0).rect());
        }
        if let Some(when) = highlight {
            b.highlight(when, cell, true);
        }
        b.region(part, Area::new(sx, sy, SLOT, SLOT).rect(), true);
        b.nav(nav);
    }
    navigation(b, (id, nav), grid, page.count, page.held);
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
fn navigation(
    b: &mut Panel,
    (id, nav): (u32, Nav),
    grid: &ItemGrid,
    count: usize,
    held: Option<Arrow>,
) {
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
        let look = Look::of(pages > 1, held == Some(arrow));
        let part = b.part(id);
        button::draw(b, part, area, look, icon);
        b.nav(nav);
    }
}

/// `GuiColor.LOOKUP_HISTORY_LINE`.
const HISTORY_LINE: u32 = 0xFF95_9595;
/// `LookupHistoryOverlay.drawLineSegment`'s dashes and the room between them.
const DASH: f32 = 8.0;
const DASH_GAP: f32 = 6.0;

/// `LookupHistoryOverlay.drawLine` without exclusion areas: a dashed line 3
/// pixels above `area`, the lookup history's grid without a background.
pub fn history_line(b: &mut Panel, area: Area) {
    let (x1, x2, y) = (area.x, area.right(), area.y - 3.0);
    let width = x2 - x1;
    if width <= 0.0 {
        return;
    }
    let dash = |b: &mut Panel, from: f32, to: f32| {
        b.fill(Area::new(from, y, to - from, 1.0).rect(), HISTORY_LINE);
    };
    if width < 2.0 * DASH + DASH_GAP {
        dash(b, x1, (x1 + DASH).min(x2));
        return;
    }
    let count = crate::units::count(width / (DASH + DASH_GAP)) + 1;
    let interval = (width - DASH) / px(count - 1);
    for i in 0..count {
        let x = x1 + px(i) * interval;
        dash(b, x.clamp(x1, x2).floor(), (x + DASH).clamp(x1, x2).floor());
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
