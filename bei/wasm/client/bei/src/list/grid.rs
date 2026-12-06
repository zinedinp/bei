//! A paged grid of stacks under a page row (JEI's `IngredientGrid`): the
//! item list on the right and the bookmarks on the left.

use crate::units::{count, px};

pub const SLOT: f32 = 18.0;
/// The page row: arrows and "page/pages".
pub const NAV: f32 = 20.0;
pub const ARROW: (f32, f32) = (12.0, 17.0);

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
    /// `[x, y, w, h]` of the whole area, page row included.
    pub area: [f32; 4],
    columns: usize,
    rows: usize,
    pub page: usize,
}

impl ItemGrid {
    /// Fits the grid into `area`: as many whole slots as fit, at most
    /// `max_columns` wide, centred.
    pub fn place(&mut self, area: [f32; 4], max_columns: usize) {
        let [_, _, w, h] = area;
        self.area = area;
        self.columns = count(w / SLOT).min(max_columns);
        self.rows = count((h - NAV) / SLOT);
    }

    #[must_use]
    pub const fn per_page(&self) -> usize {
        self.columns * self.rows
    }

    #[must_use]
    pub fn pages(&self, count: usize) -> usize {
        count.div_ceil(self.per_page().max(1)).max(1)
    }

    /// Keeps the page within `count` items.
    pub fn clamp(&mut self, count: usize) {
        self.page = self.page.min(self.pages(count) - 1);
    }

    /// One page on, wrapping (`IngredientGridWithNavigation.nextPage`).
    pub fn turn(&mut self, arrow: Arrow, count: usize) {
        let pages = self.pages(count);
        self.page = match arrow {
            Arrow::Forward => (self.page + 1) % pages,
            Arrow::Back => (self.page + pages - 1) % pages,
        };
    }

    /// The left and top of the slots, centred in the area.
    #[must_use]
    pub fn origin(&self) -> (f32, f32) {
        let [x, y, w, _] = self.area;
        let used = px(self.columns) * SLOT;
        ((x + (w - used) / 2.0).floor(), y + NAV)
    }

    /// The top-left of slot `i` of the page.
    #[must_use]
    pub fn cell(&self, i: usize) -> (f32, f32) {
        let (x, y) = self.origin();
        let columns = self.columns.max(1);
        (x + px(i % columns) * SLOT, y + px(i / columns) * SLOT)
    }

    /// The list index under `(mx, my)`, if one of `count` lies there.
    #[must_use]
    pub fn index_at(&self, (mx, my): (f32, f32), count_: usize) -> Option<usize> {
        let (x, y) = self.origin();
        if self.columns == 0 || mx < x || my < y {
            return None;
        }
        let (column, row) = (count((mx - x) / SLOT), count((my - y) / SLOT));
        if column >= self.columns || row >= self.rows {
            return None;
        }
        let index = self.page * self.per_page() + row * self.columns + column;
        (index < count_).then_some(index)
    }

    #[must_use]
    pub fn contains(&self, (mx, my): (f32, f32)) -> bool {
        let [x, y, w, h] = self.area;
        mx >= x && mx < x + w && my >= y && my < y + h
    }

    /// The top-left of the back and forward arrows.
    #[must_use]
    pub fn arrows(&self) -> [(f32, f32); 2] {
        let (x, _) = self.origin();
        let right = x + px(self.columns) * SLOT;
        let y = self.area[1] + 1.0;
        [(x, y), (right - ARROW.0, y)]
    }

    /// What lies at `at` with `count` stacks listed; `None` outside.
    #[must_use]
    pub fn hit(&self, at: (f32, f32), count_: usize) -> Option<Hit> {
        if !self.contains(at) {
            return None;
        }
        let [back, forward] = self.arrows();
        let over =
            |(x, y): (f32, f32)| at.0 >= x && at.0 < x + ARROW.0 && at.1 >= y && at.1 < y + ARROW.1;
        if self.pages(count_) > 1 {
            if over(back) {
                return Some(Hit::Arrow(Arrow::Back));
            }
            if over(forward) {
                return Some(Hit::Arrow(Arrow::Forward));
            }
        }
        Some(self.index_at(at, count_).map_or(Hit::Area, Hit::Stack))
    }

    /// The list indices on the shown page.
    #[must_use]
    pub fn shown(&self, count_: usize) -> std::ops::Range<usize> {
        let first = (self.page * self.per_page()).min(count_);
        first..(first + self.per_page()).min(count_)
    }

    /// The middle of the slots, for the page text.
    #[must_use]
    pub fn middle(&self) -> f32 {
        self.origin().0 + px(self.columns) * SLOT / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_and_hits() {
        let mut grid = ItemGrid::default();
        grid.place([100.0, 10.0, 18.0 * 4.0 + 5.0, NAV + 18.0 * 3.0], 9);
        assert_eq!(grid.per_page(), 12);
        assert_eq!(grid.pages(25), 3);
        grid.turn(Arrow::Back, 25);
        assert_eq!(grid.page, 2);
        assert_eq!(grid.shown(25), 24..25);
        let (x, y) = grid.origin();
        assert_eq!(grid.index_at((x + 1.0, y + 1.0), 25), Some(24));
        assert_eq!(grid.index_at((x + 19.0, y + 1.0), 25), None, "past the end");
        grid.turn(Arrow::Forward, 25);
        assert_eq!(grid.page, 0);
        assert_eq!(grid.index_at((x + 19.0, y + 19.0), 25), Some(5));
        assert_eq!(grid.hit((x + 19.0, y + 19.0), 25), Some(Hit::Stack(5)));
        let [back, forward] = grid.arrows();
        assert_eq!(
            grid.hit((back.0 + 1.0, back.1 + 1.0), 25),
            Some(Hit::Arrow(Arrow::Back))
        );
        assert_eq!(
            grid.hit((forward.0 + 1.0, forward.1 + 1.0), 25),
            Some(Hit::Arrow(Arrow::Forward))
        );
        assert_eq!(
            grid.hit((back.0 + 1.0, back.1 + 1.0), 5),
            Some(Hit::Area),
            "one page: no arrows"
        );
        assert_eq!(grid.hit((0.0, 0.0), 25), None);
        grid.page = 9;
        grid.clamp(25);
        assert_eq!(grid.page, 2);
    }

    #[test]
    fn columns_are_capped() {
        let mut grid = ItemGrid::default();
        grid.place([0.0, 0.0, 400.0, NAV + 36.0], 9);
        assert_eq!(grid.per_page(), 18);
        grid.place([0.0, 0.0, -5.0, 10.0], 9);
        assert_eq!(grid.per_page(), 0);
        assert_eq!(
            grid.pages(10),
            10,
            "no slots: one item a page, never a division by zero"
        );
    }
}
