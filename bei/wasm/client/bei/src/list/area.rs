//! A rectangle in GUI pixels with the operations of JEI's `ImmutableRect2i`
//! that the overlay layout uses.

use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::types::Rect;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Area {
    pub const EMPTY: Self = Self::new(0.0, 0.0, 0.0, 0.0);

    #[must_use]
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// A host rectangle, on whole pixels like JEI's integer bounds.
    #[must_use]
    pub fn of(r: &Rect) -> Self {
        Self::new(r.x.floor(), r.y.floor(), r.width.floor(), r.height.floor())
    }

    #[must_use]
    pub const fn rect(self) -> Rect {
        rect(self.x, self.y, self.w, self.h)
    }

    #[must_use]
    pub fn is_empty(self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }

    #[must_use]
    pub fn right(self) -> f32 {
        self.x + self.w
    }

    #[must_use]
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }

    #[must_use]
    pub fn contains(self, (x, y): (f32, f32)) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    /// `insetBy`: at most half the width and half the height.
    #[must_use]
    pub fn inset(self, by: f32) -> Self {
        let by = by.min((self.w / 2.0).floor()).min((self.h / 2.0).floor());
        Self::new(
            self.x + by,
            self.y + by,
            self.w - 2.0 * by,
            self.h - 2.0 * by,
        )
    }

    #[must_use]
    pub fn crop_top(self, by: f32) -> Self {
        let by = by.min(self.h);
        Self::new(self.x, self.y + by, self.w, self.h - by)
    }

    #[must_use]
    pub fn crop_bottom(self, by: f32) -> Self {
        Self::new(self.x, self.y, self.w, self.h - by.min(self.h))
    }

    #[must_use]
    pub fn crop_right(self, by: f32) -> Self {
        Self::new(self.x, self.y, self.w - by.min(self.w), self.h)
    }

    /// `keepBottom`: unchanged when it is no taller than `h`.
    #[must_use]
    pub fn keep_bottom(self, h: f32) -> Self {
        if h >= self.h {
            return self;
        }
        Self::new(self.x, self.bottom() - h, self.w, h)
    }

    #[must_use]
    pub fn keep_left(self, w: f32) -> Self {
        Self::new(self.x, self.y, w.min(self.w), self.h)
    }

    #[must_use]
    pub fn keep_right(self, w: f32) -> Self {
        if w >= self.w {
            return self;
        }
        Self::new(self.right() - w, self.y, w, self.h)
    }

    /// `matchWidthAndX`.
    #[must_use]
    pub const fn match_x(self, other: Self) -> Self {
        Self::new(other.x, self.y, other.w, self.h)
    }

    /// `MathUtil.union`: an empty side gives the other.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        let (right, bottom) = (
            self.right().max(other.right()),
            self.bottom().max(other.bottom()),
        );
        Self::new(x, y, right - x, bottom - y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crops_insets_and_unions() {
        let a = Area::new(10.0, 20.0, 100.0, 50.0);
        assert_eq!(a.inset(6.0), Area::new(16.0, 26.0, 88.0, 38.0));
        assert_eq!(
            Area::new(0.0, 0.0, 5.0, 40.0).inset(6.0).w,
            1.0,
            "at most half"
        );
        assert_eq!(a.crop_bottom(22.0).h, 28.0);
        assert_eq!(a.crop_top(60.0), Area::new(10.0, 70.0, 100.0, 0.0));
        assert_eq!(a.keep_bottom(20.0), Area::new(10.0, 50.0, 100.0, 20.0));
        assert_eq!(a.keep_right(20.0).x, 90.0);
        assert_eq!(a.union(Area::EMPTY), a);
        assert_eq!(
            a.union(Area::new(0.0, 0.0, 5.0, 5.0)),
            Area::new(0.0, 0.0, 110.0, 70.0)
        );
        assert!(a.contains((10.0, 20.0)) && !a.contains((110.0, 20.0)));
    }
}
