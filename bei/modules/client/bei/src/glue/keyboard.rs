//! Keyboard selection in the item list (JEI's `IngredientGridKeyboardNavigation`):
//! Enter in the search selects the page's first stack, the arrows and Tab
//! move it, and the lookup keys act on it.

use pumpkin_mod_client::events::{Key, Modifiers};

use super::Action;
use super::state::Bei;
use crate::ingredient::Ingredient;
use crate::list::navigation::next_slot;

const UP: &str = "key.keyboard.up";
const DOWN: &str = "key.keyboard.down";
const LEFT: &str = "key.keyboard.left";
const RIGHT: &str = "key.keyboard.right";
const TAB: &str = "key.keyboard.tab";
/// Enter and the keypad's (`getEnterKey`).
pub const ENTER: [&str; 2] = ["key.keyboard.enter", "key.keyboard.keypad.enter"];
/// The keys a selection takes besides the lookup keys.
pub const KEYS: [&str; 7] = [UP, DOWN, LEFT, RIGHT, TAB, ENTER[0], ENTER[1]];

fn signed(value: usize) -> isize {
    isize::try_from(value).unwrap_or(isize::MAX)
}

impl Bei {
    /// The list index of the selected stack while its page shows (`getFocusedSlot`).
    #[must_use]
    pub fn focused(&self) -> Option<usize> {
        let entry = self.selected?;
        if !self.list_shown() {
            return None;
        }
        let mut page = self.list.shown(self.found.len());
        page.find(|&i| self.found.get(i) == Some(&entry))
    }

    /// The selected stack or fluid while its page shows.
    #[must_use]
    pub fn focused_ingredient(&self) -> Option<Ingredient> {
        self.listed_ingredient(self.focused()?)
    }

    /// Enter in the search (`SearchInputLayer`'s submit): the page's first
    /// stack is selected (`setFocused(true)`) and the search lets go.
    pub(super) fn select_first(&mut self, actions: &mut Vec<Action>) {
        if !self.list_shown() {
            return;
        }
        if let Some(&entry) = self.found.get(self.list.first()) {
            self.selected = Some(entry);
            actions.push(Action::BlurSearch);
        }
    }

    /// `IngredientGridKeyboardNavigation.keyPressed`, and Tab past the
    /// page back to the search (`GuiInputController.resolve`); whether
    /// `key` was taken.
    pub(super) fn navigate_key(&mut self, key: &Key, actions: &mut Vec<Action>) -> bool {
        let columns = signed(self.list.columns());
        let back = key.modifiers.contains(Modifiers::SHIFT);
        let (step, cross) = match key.key.as_str() {
            UP => (-columns, true),
            DOWN => (columns, true),
            LEFT => (-1, false),
            RIGHT => (1, false),
            TAB if back => (-1, true),
            TAB => (1, true),
            _ => return false,
        };
        if !self.navigate(step, cross) && key.key == TAB {
            self.selected = None;
            actions.push(Action::FocusSearch);
        }
        true
    }

    /// `navigate`: on the page, or at its edge onto the next page that way
    /// (no wrapping); whether the selection moved.
    fn navigate(&mut self, step: isize, cross: bool) -> bool {
        let Some(focused) = self.focused() else {
            return false;
        };
        let current = signed(focused - self.list.first());
        if self.select_on_page(current, step, cross) {
            return true;
        }
        let pages = self.list.pages(self.found.len());
        let page = self.list.page;
        if !cross || (step > 0 && page + 1 >= pages) || (step < 0 && page == 0) {
            return false;
        }
        self.list.page = if step > 0 { page + 1 } else { page - 1 };
        let mut edge = if step < 0 {
            signed(self.list.per_page())
        } else {
            -step
        };
        if step.abs() > 1 {
            edge += current % signed(self.list.columns()).max(1);
        }
        self.select_on_page(edge, step, cross)
    }

    /// Selects the filled slot `next_slot` finds on the shown page.
    fn select_on_page(&mut self, current: isize, step: isize, cross: bool) -> bool {
        let (first, count) = (self.list.first(), self.found.len());
        let filled: Vec<bool> = (0..self.list.per_page())
            .map(|k| first + k < count)
            .collect();
        let columns = signed(self.list.columns());
        let next = next_slot(&filled, columns, current, step, cross);
        match next.and_then(|n| self.found.get(first + n)) {
            Some(&entry) => {
                self.selected = Some(entry);
                true
            }
            None => false,
        }
    }
}
