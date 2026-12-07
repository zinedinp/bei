//! A paged grid of stacks under its page row, placed as JEI's
//! `IngredientGridButtonNavigationLayout` does with the default config:
//! paged, navigation always shown, no background, aligned to the top,
//! shrunk to fit.

use super::area::Area;
use crate::units::{count, px};

/// `IngredientGridLayout.INGREDIENT_WIDTH`: a 16 pixel stack and 1 of padding around.
pub const SLOT: f32 = 18.0;
/// `IngredientGridWithNavigationLayout.NAVIGATION_HEIGHT`.
pub const NAV_HEIGHT: f32 = 20.0;
/// `IngredientGridWithNavigationLayout.BORDER_MARGIN`.
pub const BORDER_MARGIN: f32 = 6.0;
/// `IngredientGridWithNavigationLayout.INNER_PADDING`.
pub const INNER_PADDING: f32 = 2.0;
/// `IngredientGridConfig.minNumColumns`.
pub const MIN_COLUMNS: usize = 2;
/// `IngredientGridConfig.defaultNumRows`.
pub const MAX_ROWS: usize = 16;

/// A page arrow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrow {
    Back,
    Forward,
}

impl Arrow {
    /// The wheel's way: away from the player goes back.
    #[must_use]
    pub fn of_scroll(lines: f32) -> Self {
        if lines > 0.0 {
            Self::Back
        } else {
            Self::Forward
        }
    }
}

/// Which edge the grid keeps to: the list's right (JEI's default), the bookmarks' left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    Right,
    Left,
}

/// What is under a point of the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Arrow(Arrow),
    /// A list index.
    Stack(usize),
    /// The grid's area, nothing on it.
    Area,
}

/// Where the grid lies and which page it shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ItemGrid {
    /// The slots (`ingredientGridArea`); empty without room.
    pub slots: Area,
    /// The page row above the slots; empty without room.
    pub nav: Area,
    columns: usize,
    rows: usize,
    /// The rows before shrinking to fit.
    room: usize,
    pub page: usize,
}

impl ItemGrid {
    /// Fits the grid into `available` (`calculateRectangularLayout`): inset
    /// by the border margin, the page row on top, at most `max_columns` wide
    /// and `MAX_ROWS` high, kept to `side`; then shrunk to `count` stacks.
    pub fn place(&mut self, available: Area, max_columns: usize, side: Side, count_: usize) {
        self.place_rows(available, (max_columns, MAX_ROWS), side, count_);
    }

    /// [`Self::place`] with at most `max_rows` rows.
    pub fn place_rows(
        &mut self,
        available: Area,
        (max_columns, max_rows): (usize, usize),
        side: Side,
        count_: usize,
    ) {
        let inner = available
            .inset(BORDER_MARGIN)
            .crop_top(NAV_HEIGHT + INNER_PADDING);
        let columns = count(inner.w / SLOT).min(max_columns);
        let rows = count(inner.h / SLOT).min(max_rows);
        if columns < MIN_COLUMNS || rows < 1 {
            *self = Self {
                page: self.page,
                ..Self::default()
            };
            return;
        }
        let width = px(columns) * SLOT;
        let x = match side {
            Side::Right => inner.right() - width,
            Side::Left => inner.x,
        };
        self.columns = columns;
        self.room = rows;
        self.slots = Area::new(x, inner.y, width, px(rows) * SLOT);
        // `calculateNavigationArea`: as wide as the slots, above them.
        self.nav = Area::new(x, inner.y - NAV_HEIGHT - INNER_PADDING, width, NAV_HEIGHT);
        self.fit(count_);
    }

    /// `shrinkToFit`: when `count` stacks fit on one page, only the rows they need.
    pub fn fit(&mut self, count_: usize) {
        if !self.has_room() {
            return;
        }
        let needed = count_.max(1).div_ceil(self.columns);
        self.rows = self.room.min(needed.max(1));
        self.slots.h = px(self.rows) * SLOT;
        self.clamp(count_);
    }

    /// `IngredientGridWithNavigationLayout.hasRoom`.
    #[must_use]
    pub fn has_room(&self) -> bool {
        !self.slots.is_empty() && !self.nav.is_empty()
    }

    /// The slots and the page row (`backgroundArea` without a background).
    #[must_use]
    pub fn background(&self) -> Area {
        self.slots.union(self.nav)
    }

    #[must_use]
    pub const fn columns(&self) -> usize {
        self.columns
    }

    #[must_use]
    pub const fn per_page(&self) -> usize {
        self.columns * self.rows
    }

    /// `IngredientGridPageState.getPageCount`.
    #[must_use]
    pub fn pages(&self, count: usize) -> usize {
        count.div_ceil(self.per_page().max(1)).max(1)
    }

    /// Keeps the page within `count` items.
    pub fn clamp(&mut self, count: usize) {
        self.page = self.page.min(self.pages(count) - 1);
    }

    /// One page on, wrapping (`IngredientGridWithNavigationController.nextPage`);
    /// whether it turned.
    pub fn turn(&mut self, arrow: Arrow, count: usize) -> bool {
        let pages = self.pages(count);
        if pages <= 1 {
            return false;
        }
        self.page = match arrow {
            Arrow::Forward => (self.page + 1) % pages,
            Arrow::Back => (self.page + pages - 1) % pages,
        };
        true
    }

    /// The page showing list index `index`.
    pub fn show_index(&mut self, index: usize, count: usize) {
        self.page = index / self.per_page().max(1);
        self.clamp(count);
    }

    /// The first list index on the shown page.
    #[must_use]
    pub const fn first(&self) -> usize {
        self.page * self.per_page()
    }

    /// The back and next buttons (`PageNavigation.updateBounds`).
    #[must_use]
    pub fn buttons(&self) -> [Area; 2] {
        let size = self.nav.h.min((self.nav.w / 2.0).floor());
        [self.nav.keep_left(size), self.nav.keep_right(size)]
    }

    /// The top-left of slot `i` of the page (its 18 pixel area).
    #[must_use]
    pub fn cell(&self, i: usize) -> (f32, f32) {
        let columns = self.columns.max(1);
        (
            self.slots.x + px(i % columns) * SLOT,
            self.slots.y + px(i / columns) * SLOT,
        )
    }

    /// The list index under `(mx, my)`, if one of `count` lies there.
    #[must_use]
    pub fn index_at(&self, (mx, my): (f32, f32), count_: usize) -> Option<usize> {
        if !self.slots.contains((mx, my)) {
            return None;
        }
        let column = count((mx - self.slots.x) / SLOT);
        let row = count((my - self.slots.y) / SLOT);
        let index = self.first() + row * self.columns + column;
        (index < count_).then_some(index)
    }

    /// What lies at `at` with `count` stacks listed; `None` outside.
    #[must_use]
    pub fn hit(&self, at: (f32, f32), count_: usize) -> Option<Hit> {
        if !self.background().contains(at) {
            return None;
        }
        let [back, next] = self.buttons();
        if self.pages(count_) > 1 {
            if back.contains(at) {
                return Some(Hit::Arrow(Arrow::Back));
            }
            if next.contains(at) {
                return Some(Hit::Arrow(Arrow::Forward));
            }
        }
        Some(self.index_at(at, count_).map_or(Hit::Area, Hit::Stack))
    }

    /// The list indices on the shown page.
    #[must_use]
    pub fn shown(&self, count_: usize) -> std::ops::Range<usize> {
        let first = self.first().min(count_);
        first..(first + self.per_page()).min(count_)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The right of a 640x360 GUI beside the survival inventory, minus the search row.
    fn inventory_right() -> Area {
        Area::new(408.0, 0.0, 232.0, 360.0 - 22.0)
    }

    #[test]
    fn placed_like_jei_beside_the_inventory() {
        let mut grid = ItemGrid::default();
        grid.place(inventory_right(), 9, Side::Right, 5000);
        assert_eq!(
            grid.slots,
            Area::new(472.0, 28.0, 162.0, 288.0),
            "9x16, right"
        );
        assert_eq!(grid.nav, Area::new(472.0, 6.0, 162.0, 20.0));
        assert_eq!(grid.per_page(), 144);
        assert_eq!(grid.pages(5000), 35);
        let [back, next] = grid.buttons();
        assert_eq!((back, next.x), (Area::new(472.0, 6.0, 20.0, 20.0), 614.0));
        let mut marks = ItemGrid::default();
        marks.place(Area::new(0.0, 0.0, 232.0, 338.0), 9, Side::Left, 3);
        assert_eq!(
            marks.slots,
            Area::new(6.0, 28.0, 162.0, 18.0),
            "one row fits 3"
        );
        assert_eq!(marks.background(), Area::new(6.0, 6.0, 162.0, 40.0));
    }

    #[test]
    fn narrow_and_short_areas() {
        let mut grid = ItemGrid::default();
        grid.place(
            Area::new(0.0, 0.0, 12.0 + 3.0 * SLOT + 5.0, 400.0),
            9,
            Side::Right,
            99,
        );
        assert_eq!(grid.per_page(), 48, "3 columns, 16 rows at most");
        grid.place(
            Area::new(0.0, 0.0, 12.0 + SLOT + 17.0, 400.0),
            9,
            Side::Right,
            99,
        );
        assert!(!grid.has_room(), "fewer than two columns");
        grid.place(
            Area::new(0.0, 0.0, 200.0, 12.0 + 22.0 + 17.0),
            9,
            Side::Right,
            99,
        );
        assert!(!grid.has_room(), "no whole row");
        assert_eq!(grid.pages(10), 10, "no slots: never a division by zero");
    }

    #[test]
    fn pages_and_hits() {
        let mut grid = ItemGrid::default();
        grid.place(
            Area::new(
                100.0,
                10.0,
                12.0 + 4.0 * SLOT + 5.0,
                12.0 + 22.0 + 3.0 * SLOT,
            ),
            9,
            Side::Right,
            25,
        );
        assert_eq!(grid.per_page(), 12);
        assert_eq!(grid.pages(25), 3);
        assert!(grid.turn(Arrow::Back, 25));
        assert_eq!(grid.page, 2);
        assert_eq!(grid.shown(25), 24..25);
        let (x, y) = grid.cell(0);
        assert_eq!(grid.index_at((x + 1.0, y + 1.0), 25), Some(24));
        assert_eq!(grid.index_at((x + 19.0, y + 1.0), 25), None, "past the end");
        assert!(grid.turn(Arrow::Forward, 25));
        assert_eq!(grid.page, 0);
        assert_eq!(grid.hit((x + 19.0, y + 19.0), 25), Some(Hit::Stack(5)));
        let [back, next] = grid.buttons();
        assert_eq!(
            grid.hit((back.x + 1.0, back.y + 1.0), 25),
            Some(Hit::Arrow(Arrow::Back))
        );
        assert_eq!(
            grid.hit((next.x + 1.0, next.y + 1.0), 25),
            Some(Hit::Arrow(Arrow::Forward))
        );
        assert_eq!(
            grid.hit((back.x + 1.0, back.y + 1.0), 5),
            Some(Hit::Area),
            "one page: inactive"
        );
        assert!(!grid.turn(Arrow::Forward, 5));
        assert_eq!(grid.hit((0.0, 0.0), 25), None);
        grid.page = 9;
        grid.clamp(25);
        assert_eq!(grid.page, 2);
        grid.show_index(13, 25);
        assert_eq!(grid.page, 1);
    }
}
