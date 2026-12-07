//! The overlay's switches, saved as options with `config.set` as JEI saves
//! its config values. The settings change at once, so the `config` event
//! that follows changes nothing.

use pumpkin_mod_client::config::Value;

use super::Action;
use super::state::Bei;
use crate::list::toggles::Toggles;
use crate::settings::{CheatMode, SWITCHES};

impl Bei {
    /// `CheatModeUtil.toggleCheatMode`, saved as `cheat`. Deviation: JEI
    /// keeps cheat mode for the session only.
    pub(super) fn toggle_cheating(&mut self, actions: &mut Vec<Action>) {
        let on = !self.on(Toggles::CHEATING);
        self.toggles.set(Toggles::CHEATING, on);
        self.settings.cheat = if on { CheatMode::Give } else { CheatMode::Off };
        let value = if on { "give" } else { "off" };
        actions.push(Action::SetConfig("cheat", Value::Text(value.to_owned())));
    }

    /// `toggleEditModeEnabled`, saved as `edit_mode`. Deviation: JEI keeps
    /// edit mode for the session only.
    pub(super) fn toggle_editing(&mut self, actions: &mut Vec<Action>) {
        self.hidden.editing = !self.hidden.editing;
        let on = self.hidden.editing;
        self.save_start(Toggles::EDIT_MODE, on, actions);
    }

    /// The list waiting for a search (`hideIngredientsWhenNotSearching`).
    pub(super) fn toggle_waiting(&mut self, actions: &mut Vec<Action>) {
        self.toggles.toggle(Toggles::HIDE_UNTIL_SEARCH);
        let on = self.on(Toggles::HIDE_UNTIL_SEARCH);
        self.save_start(Toggles::HIDE_UNTIL_SEARCH, on, actions);
    }

    /// The lookup history (`lookupHistoryEnabled`).
    pub(super) fn toggle_history(&mut self, actions: &mut Vec<Action>) {
        self.toggles.toggle(Toggles::HISTORY);
        let on = self.on(Toggles::HISTORY);
        self.save_start(Toggles::HISTORY, on, actions);
        self.place();
    }

    /// Sort option `i` of `RecipeOptionButtons` (`recipeSorterStages`).
    pub(super) fn toggle_sort(&mut self, i: usize, actions: &mut Vec<Action>) {
        self.settings.sort.toggle(i);
        let id = if i == 0 {
            "recipe_sort_bookmarks"
        } else {
            "recipe_sort_craftable"
        };
        let on = self.settings.sort.get(i);
        actions.push(Action::SetConfig(id, Value::Boolean(on)));
    }

    /// Keeps `flag` of the saved switches `on`, as its option.
    fn save_start(&mut self, flag: Toggles, on: bool, actions: &mut Vec<Action>) {
        self.settings.start.set(flag, on);
        if let Some(&(_, id)) = SWITCHES.iter().find(|(f, _)| *f == flag) {
            actions.push(Action::SetConfig(id, Value::Boolean(on)));
        }
    }
}
