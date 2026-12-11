//! Mouse and keys on the overlay beside the menu. Presses are remembered
//! and act on release over the same thing, as JEI's do.

use pumpkin_mod_client::events::{Click, Key, Modifiers, MouseButton, Release};
use pumpkin_mod_client::stack::ItemStack;

use pumpkin_mod_client::catalog::FluidEntry;

use super::events::{BOOKMARK_BUTTON, CLICK_AREA, CONFIG, HISTORY, HISTORY_BUTTON, LIST, MARKS};
use super::state::{Bei, Grid, Press};
use super::{Action, CLICK, Host};
use crate::bookmarks::Mark;
use crate::cheat::{self, Player};
use crate::list::toggles::Toggles;
use crate::list::{Arrow, Hit, ItemGrid};
use crate::recipes::RecipeKey;
use crate::recipes::screen::Mode;
use crate::settings::Keys;

/// Moved further than this, a press on a bookmark is a drag.
const DRAG: f32 = 3.0;
/// The creative menu's kind.
const CREATIVE: &str = "minecraft:creative";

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

    /// In cheat mode a click on the lists deletes the stack on the mouse
    /// (JEI's `DeleteItemInputHandler`); Melon does it in the creative menu.
    fn deletes(&self, region: u32, host: &dyn Host) -> bool {
        matches!(region, LIST | MARKS | HISTORY)
            && self.on(Toggles::CHEATING)
            && self.menu.as_ref().is_some_and(|m| m.kind == CREATIVE)
            && host.carried().is_some()
    }

    /// A press on the overlay: remembered until it is let go.
    pub(super) fn overlay_click(
        &mut self,
        click: &Click,
        host: &dyn Host,
        actions: &mut Vec<Action>,
    ) {
        self.press = None;
        if self.screen.is_some() || self.menu.is_none() {
            return;
        }
        if self.deletes(click.region, host) {
            actions.push(Action::ClearCarried);
            return;
        }
        let at = (click.x, click.y);
        let (button, modifiers) = (click.button, click.modifiers);
        let left = button == MouseButton::Left;
        let arrow = |grid, arrow| Press::Arrow { grid, arrow };
        self.press = match click.region {
            CONFIG => Some(Press::Config { button, modifiers }),
            CLICK_AREA if left => self
                .click_areas
                .iter()
                .position(|(area, _)| area.contains(at))
                .map(Press::ClickArea),
            BOOKMARK_BUTTON if left => Some(Press::BookmarkButton),
            HISTORY_BUTTON if left => Some(Press::HistoryButton),
            LIST if self.list_shown() => match self.list.hit(at, self.found.len()) {
                Some(Hit::Arrow(a)) if left => Some(arrow(Grid::List, a)),
                Some(Hit::Stack(index)) => Some(Press::Stack {
                    index,
                    button,
                    modifiers,
                }),
                _ => None,
            },
            MARKS if self.marks_displayed() => match self.marks_grid.hit(at, self.marks.len()) {
                Some(Hit::Arrow(a)) if left => Some(arrow(Grid::Marks, a)),
                Some(Hit::Stack(index)) => Some(Press::Bookmark {
                    index,
                    at,
                    button,
                    modifiers,
                }),
                _ => None,
            },
            HISTORY if self.lookups_displayed() => {
                match self.lookups_grid.hit(at, self.lookups.len()) {
                    Some(Hit::Arrow(a)) if left => Some(arrow(Grid::Lookups, a)),
                    Some(Hit::Stack(index)) => Some(Press::Lookup {
                        index,
                        button,
                        modifiers,
                    }),
                    _ => None,
                }
            }
            _ => None,
        };
    }

    /// A grid's region, the grid and how many stacks it lists.
    fn grid(&mut self, grid: Grid) -> (u32, &mut ItemGrid, usize) {
        match grid {
            Grid::List => (LIST, &mut self.list, self.found.len()),
            Grid::Marks => (MARKS, &mut self.marks_grid, self.marks.len()),
            Grid::Lookups => (HISTORY, &mut self.lookups_grid, self.lookups.len()),
        }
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
            Press::Arrow { grid, arrow } => {
                let (region, grid, count) = self.grid(grid);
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
                if !still {
                    return;
                }
                if let Some(entry) = self.listed_entry(index) {
                    let (stack, max) = (entry.stack.clone(), entry.max_stack);
                    self.click_stack(&stack, None, max, (button, modifiers), host, actions);
                } else if let Some(fluid) = self.listed_fluid(index).cloned() {
                    self.click_fluid(&fluid, (button, modifiers), host, actions);
                }
            }
            Press::ClickArea(i) => {
                let still = self
                    .click_areas
                    .get(i)
                    .filter(|(area, _)| release.region == Some(CLICK_AREA) && area.contains(at));
                if let Some(types) = still.map(|(_, types)| types.clone())
                    && self.show_types(&types)
                {
                    actions.push(Action::Sound(CLICK));
                }
            }
            Press::Lookup {
                index,
                button,
                modifiers,
            } => {
                let count = self.lookups.len();
                let still =
                    over(HISTORY) && self.lookups_grid.hit(at, count) == Some(Hit::Stack(index));
                if let Some(mark) = self.lookups.marks.get(index).cloned().filter(|_| still) {
                    self.click_mark(&mark, (button, modifiers), host, actions);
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
                    if !self.marks.is_empty() && self.marks_grid.has_room() {
                        self.toggles.toggle(Toggles::BOOKMARKS);
                    }
                }
            }
            Press::HistoryButton => {
                if over(HISTORY_BUTTON) {
                    actions.push(Action::Sound(CLICK));
                    self.toggle_history(actions);
                }
            }
            press @ (Press::Screen { .. } | Press::ScreenStack { .. } | Press::Catalyst { .. }) => {
                self.screen_release(press, release, host, actions);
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
        let count = self.marks.len();
        if (at.0 - start.0).abs() + (at.1 - start.1).abs() > DRAG {
            if let Some(to) = over.then(|| self.marks_grid.index_at(at, count)).flatten() {
                if let Err(e) = self.marks.move_to(from, to) {
                    eprintln!("BEI: {e}");
                }
                self.marks_changed();
            }
            return;
        }
        if let Some(mark) = self.marks.marks.get(from).cloned() {
            self.click_mark(&mark, click, host, actions);
        }
    }

    /// A bookmark or history entry clicked: as its stack, but a recipe shows
    /// itself, and Control+click moves it into the open menu (Shift: as
    /// many as can be made), as the recipe's `+` does.
    fn click_mark(
        &mut self,
        mark: &Mark,
        click: (MouseButton, Modifiers),
        host: &dyn Host,
        actions: &mut Vec<Action>,
    ) {
        let (button, modifiers) = click;
        if let Some(recipe) = mark.recipe()
            && button == MouseButton::Left
            && modifiers.contains(Modifiers::CONTROL)
        {
            let max = modifiers.contains(Modifiers::SHIFT);
            if self.transfer_mark(recipe, max, host, actions) {
                actions.push(Action::Sound(CLICK));
                return;
            }
        }
        let stack = mark.stack();
        let max = self.entry_of(stack).map_or(64, |e| e.max_stack);
        self.click_stack(stack, mark.recipe(), max, click, host, actions);
    }

    /// The config button (`ConfigButtonController.onPress`): Control+click
    /// toggles cheat mode, Control+right-click the list waiting for a search,
    /// a click opens the config screen; all only while the overlay shows.
    fn release_config(
        &mut self,
        button: MouseButton,
        modifiers: Modifiers,
        actions: &mut Vec<Action>,
    ) {
        let control = modifiers.contains(Modifiers::CONTROL);
        if button == MouseButton::Left {
            actions.push(Action::Sound(CLICK));
        }
        if self.on(Toggles::OVERLAY_HIDDEN) {
            return;
        }
        match button {
            MouseButton::Left if control => self.toggle_cheating(actions),
            MouseButton::Right if control => self.toggle_waiting(actions),
            MouseButton::Left => actions.push(Action::OpenConfig),
            _ => {}
        }
    }

    /// A stack clicked (`IngredientCommands`): in edit mode Control hides it
    /// (right: by item); in cheat mode it is given (Shift+click or middle
    /// click a stack of `max`, else one); else its recipes (left) or uses
    /// (right), or the bookmarked `recipe` (`RecipeBookmarkElement.show`).
    fn click_stack(
        &mut self,
        stack: &ItemStack,
        recipe: Option<&RecipeKey>,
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
        if self.cheat_give(stack, max, (button, modifiers), host, actions) {
            return;
        }
        match (button, recipe) {
            (MouseButton::Middle, _) => {}
            (_, Some(recipe)) => self.show_recipe(stack, recipe),
            (MouseButton::Left, None) => {
                self.show(stack, Mode::Making);
            }
            (MouseButton::Right, None) => {
                self.show(stack, Mode::Using);
            }
        }
    }

    /// In cheat mode, gives `stack` as the click asks (Shift+click or a
    /// middle click a stack of `max`, else one); whether anything was given.
    fn cheat_give(
        &self,
        stack: &ItemStack,
        max: u32,
        (button, modifiers): (MouseButton, Modifiers),
        host: &dyn Host,
        actions: &mut Vec<Action>,
    ) -> bool {
        if !self.on(Toggles::CHEATING) {
            return false;
        }
        let many = button == MouseButton::Middle
            || (button == MouseButton::Left && modifiers.contains(Modifiers::SHIFT));
        let main = host.main_inventory();
        let player = Player {
            creative: host.creative(),
            creative_menu: self.menu.as_ref().is_some_and(|m| m.kind == CREATIVE),
            has_give: host.has_command("give"),
            main: &main,
        };
        let given = cheat::give(stack, if many { max } else { 1 }, max, &player);
        let gave = !given.is_empty();
        actions.extend(given.into_iter().map(Action::Give));
        gave
    }

    /// A listed fluid clicked: in cheat mode its bucket is given (JEI's
    /// `getCheatItemStack`), else its recipes (left) or uses (right).
    fn click_fluid(
        &mut self,
        fluid: &FluidEntry,
        click: (MouseButton, Modifiers),
        host: &dyn Host,
        actions: &mut Vec<Action>,
    ) {
        if let Some(bucket) = &fluid.bucket
            && self.cheat_give(bucket, 1, click, host, actions)
        {
            return;
        }
        match click.0 {
            MouseButton::Left => {
                self.show_fluid(&fluid.id, Mode::Making);
            }
            MouseButton::Right => {
                self.show_fluid(&fluid.id, Mode::Using);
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
                self.marks_grid.turn(arrow, self.marks.len());
            }
            HISTORY if self.lookups_displayed() => {
                self.lookups_grid.turn(arrow, self.lookups.len());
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
            self.selected = None;
            actions.push(Action::FocusSearch);
        } else if is(&keys.toggle_bookmarks) && self.settings.bookmarks && self.shown() {
            // `BookmarkOverlay`'s toggle key, as its button.
            if !self.marks.is_empty() && self.marks_grid.has_room() {
                self.toggles.toggle(Toggles::BOOKMARKS);
            }
        } else if is(&keys.toggle_edit_mode) {
            self.toggle_editing(actions);
        } else if is(&keys.toggle_cheat_mode) {
            self.toggle_cheating(actions);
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
