//! The overlay's switches (JEI's `ClientToggleState` and the options that
//! start them), as a flag set.

use std::ops::BitOr;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Toggles(u8);

impl Toggles {
    pub const NONE: Self = Self(0);
    /// Control+O hid the overlay (`isOverlayEnabled` false).
    pub const OVERLAY_HIDDEN: Self = Self(1);
    /// `isCheatItemsEnabled`.
    pub const CHEATING: Self = Self(1 << 1);
    /// `isBookmarkEnabled`.
    pub const BOOKMARKS: Self = Self(1 << 2);
    /// `hideIngredientsWhenNotSearching`.
    pub const HIDE_UNTIL_SEARCH: Self = Self(1 << 3);
    /// `isEditModeEnabled`, as an option.
    pub const EDIT_MODE: Self = Self(1 << 4);
    /// `lookupHistoryEnabled`.
    pub const HISTORY: Self = Self(1 << 5);

    #[must_use]
    pub const fn contains(self, flag: Self) -> bool {
        self.0 & flag.0 == flag.0
    }

    pub const fn set(&mut self, flag: Self, on: bool) {
        if on {
            self.0 |= flag.0;
        } else {
            self.0 &= !flag.0;
        }
    }

    pub const fn toggle(&mut self, flag: Self) {
        self.0 ^= flag.0;
    }
}

impl BitOr for Toggles {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_toggle_contains() {
        let mut t = Toggles::CHEATING | Toggles::BOOKMARKS;
        assert!(t.contains(Toggles::CHEATING) && !t.contains(Toggles::EDIT_MODE));
        t.toggle(Toggles::CHEATING);
        t.set(Toggles::EDIT_MODE, true);
        assert_eq!(t, Toggles::BOOKMARKS | Toggles::EDIT_MODE);
    }
}
