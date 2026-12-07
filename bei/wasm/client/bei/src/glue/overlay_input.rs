//! Mouse and keys on the overlay beside the menu. Presses are remembered
//! and act on release over the same thing, as JEI's do.

use pumpkin_mod_client::events::{Click, Key, Modifiers, MouseButton, Release};
use pumpkin_mod_client::stack::ItemStack;

use super::events::{BOOKMARK_BUTTON, CONFIG, LIST, MARKS};
use super::state::{Bei, Press};
use super::{Action, CLICK, Host};
use crate::cheat::{self, Player};
use crate::list::toggles::Toggles;
use crate::list::{Arrow, Hit};
use crate::recipes::screen::Mode;
use crate::settings::Keys;

/// Moved further than this, a press on a bookmark is a drag.
const DRAG: f32 = 3.0;

impl Bei {
    /// A new search text; clearing it goes back to the first page
    /// (`IngredientListOverlayController.onFilterTextChanged`).
    pub fn set_query(&mut self, query: String) {
        let cleared = !self.query.is_empty() && query.is_empty();
        self.query = query;
        if cleared {
            self.filter();
            self.list.page = 0;
        }
    }

    /// A press on the overlay: remembered until it is let go.
    pub(super) fn overlay_click(&mut self, click: &Click) {
        self.press = None;
        if self.screen.is_some() || self.menu.is_none() {
            return;
        }
        let at = (click.x, click.y);
        let (button, modifiers) = (click.button, click.modifiers);
        self.press = match click.region {
            CONFIG => Some(Press::Config { button, modifiers }),
            BOOKMARK_BUTTON if button == MouseButton::Left => Some(Press::BookmarkButton),
            LIST if self.list_shown() => match self.list.hit(at, self.found.len()) {
                Some(Hit::Arrow(arrow)) if button == MouseButton::Left => Some(Press::Arrow {
                    marks: false,
                    arrow,
                }),
                Some(Hit::Stack(index)) => Some(Press::Stack {
                    index,
                    button,
                    modifiers,
                }),
                _ => None,
            },
            MARKS if self.marks_displayed() => {
                match self.marks_grid.hit(at, self.marks.stacks.len()) {
                    Some(Hit::Arrow(arrow)) if button == MouseButton::Left => {
                        Some(Press::Arrow { marks: true, arrow })
                    }
                    Some(Hit::Stack(index)) => Some(Press::Bookmark {
                        index,
                        at,
                        button,
                        modifiers,
                    }),
                    _ => None,
                }
            }
            _ => None,
        };
    }

    /// Letting go: the press acts when the mouse is still over its target.
    pub(super) fn release(
        &mut self,
        release: &Release,
        host: &dyn Host,
        actions: &mut Vec<Action>,
    ) {
        let Some(press) = self.press.take() else {
            return;
        };
        let at = (release.x, release.y);
        let over = |region: u32| release.region == Some(region);
        match press {
            Press::Arrow { marks, arrow } => {
                let (region, grid, count) = if marks {
                    (MARKS, &mut self.marks_grid, self.marks.stacks.len())
                } else {
                    (LIST, &mut self.list, self.found.len())
                };
                if over(region) && grid.hit(at, count) == Some(Hit::Arrow(arrow)) {
                    actions.push(Action::Sound(CLICK));
                    grid.turn(arrow, count);
                }
            }
            Press::Stack {
                index,
                button,
                modifiers,
            } => {
                let still =
                    over(LIST) && self.list.hit(at, self.found.len()) == Some(Hit::Stack(index));
                if let Some(entry) = self.listed_entry(index).filter(|_| still) {
                    let (stack, max) = (entry.stack.clone(), entry.max_stack);
                    self.click_stack(&stack, max, (button, modifiers), host, actions);
                }
            }
            Press::Bookmark {
                index,
                at: start,
                button,
                modifiers,
            } => self.release_bookmark(
                index,
                (start, at),
                over(MARKS),
                (button, modifiers),
                host,
                actions,
            ),
            Press::Config { button, modifiers } => {
                if over(CONFIG) {
                    self.release_config(button, modifiers, actions);
                }
            }
            Press::BookmarkButton => {
                if over(BOOKMARK_BUTTON) {
                    actions.push(Action::Sound(CLICK));
                    if !self.marks.stacks.is_empty() && self.marks_grid.has_room() {
                        self.toggles.toggle(Toggles::BOOKMARKS);
                    }
                }
            }
        }
    }

    /// A bookmark let go: dropped on another slot it moves there; let go in
    /// place it acts as a list stack.
    fn release_bookmark(
        &mut self,
        from: usize,
        (start, at): ((f32, f32), (f32, f32)),
        over: bool,
        click: (MouseButton, Modifiers),
        host: &dyn Host,
        actions: &mut Vec<Action>,
    ) {
        let count = self.marks.stacks.len();
        if (at.0 - start.0).abs() + (at.1 - start.1).abs() > DRAG {
            if let Some(to) = over.then(|| self.marks_grid.index_at(at, count)).flatten() {
                if let Err(e) = self.marks.move_to(from, to) {
                    eprintln!("BEI: {e}");
                }
                self.marks_changed();
            }
            return;
        }
        if let Some(stack) = self.marks.stacks.get(from).cloned() {
            let max = self.entry_of(&stack).map_or(64, |e| e.max_stack);
            self.click_stack(&stack, max, click, host, actions);
        }
    }

    /// The config button: Control+click toggles cheat mode, Control+right-click
    /// the list waiting for a search. Deviation: a plain click does nothing,
    /// as a module can't open its config screen.
    fn release_config(
        &mut self,
        button: MouseButton,
        modifiers: Modifiers,
        actions: &mut Vec<Action>,
    ) {
        let control = modifiers.contains(Modifiers::CONTROL);
        match button {
            MouseButton::Left => {
                actions.push(Action::Sound(CLICK));
                if control && !self.on(Toggles::OVERLAY_HIDDEN) {
                    self.toggles.toggle(Toggles::CHEATING);
                }
            }
            MouseButton::Right if control && !self.on(Toggles::OVERLAY_HIDDEN) => {
                self.toggles.toggle(Toggles::HIDE_UNTIL_SEARCH);
            }
            _ => {}
        }
    }

    /// A stack clicked (`IngredientCommands`): in edit mode Control hides it
    /// (right: by item); in cheat mode it is given (Shift+click or middle
    /// click a stack of `max`, else one); else its recipes (left) or uses (right).
    fn click_stack(
        &mut self,
        stack: &ItemStack,
        max: u32,
        (button, modifiers): (MouseButton, Modifiers),
        host: &dyn Host,
        actions: &mut Vec<Action>,
    ) {
        let control = modifiers.contains(Modifiers::CONTROL);
        if self.hidden.editing && control && button != MouseButton::Middle {
            if let Err(e) = self.hidden.toggle(stack, button == MouseButton::Right) {
                eprintln!("BEI: {e}");
            }
            return;
        }
        if self.on(Toggles::CHEATING) {
            let many = button == MouseButton::Middle
                || (button == MouseButton::Left && modifiers.contains(Modifiers::SHIFT));
            let main = host.main_inventory();
            let player = Player {
                creative: host.creative(),
                has_give: host.has_command("give"),
                main: &main,
            };
            if let Some(give) = cheat::give(stack, if many { max } else { 1 }, &player) {
                actions.push(Action::Give(give));
                return;
            }
        }
        match button {
            MouseButton::Left => {
                self.show(stack, Mode::Making);
            }
            MouseButton::Right => {
                self.show(stack, Mode::Using);
            }
            MouseButton::Middle => {}
        }
    }

    /// The wheel over the list or the bookmarks turns their page.
    pub(super) fn overlay_scroll(&mut self, region: u32, arrow: Arrow) {
        match region {
            LIST if self.list_shown() => {
                self.list.turn(arrow, self.found.len());
            }
            MARKS if self.marks_displayed() => {
                self.marks_grid.turn(arrow, self.marks.stacks.len());
            }
            _ => {}
        }
    }

    /// The overlay's own keys; whether `key` was one.
    pub(super) fn overlay_key(&mut self, key: &Key, actions: &mut Vec<Action>) -> bool {
        let keys = &self.settings.keys;
        let is = |name: &str| Keys::bound(name) == Some(key.key.as_str());
        let control = key.modifiers.contains(Modifiers::CONTROL);
        if control && is(&keys.toggle) {
            self.toggles.toggle(Toggles::OVERLAY_HIDDEN);
        } else if control && is(&keys.focus_search) && self.search_shown() {
            actions.push(Action::FocusSearch);
        } else if is(&keys.toggle_edit_mode) {
            self.hidden.editing = !self.hidden.editing;
        } else if is(&keys.toggle_cheat_mode) {
            self.toggles.toggle(Toggles::CHEATING);
        } else if self.list_shown() && (is(&keys.list_next_page) || is(&keys.list_previous_page)) {
            let arrow = if is(&keys.list_next_page) {
                Arrow::Forward
            } else {
                Arrow::Back
            };
            self.list.turn(arrow, self.found.len());
        } else {
            return false;
        }
        true
    }
}
