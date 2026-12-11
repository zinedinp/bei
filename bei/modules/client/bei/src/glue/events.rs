//! What each event does to BEI's state, and what it asks the host to do.

use pumpkin_mod_client::events::{Event, FieldKey, Key, Modifiers, Scroll};

use super::keyboard::ENTER;
use super::state::Bei;
use super::{Action, CLICK, Host};
use crate::bookmarks::Mark;
use crate::ingredient::Ingredient;
use crate::list::Arrow;
use crate::recipes::screen::Mode;
use crate::settings::Keys;
use crate::ui::group;

/// Panel region groups: a region id is one of these with a part number
/// above (`ui::group`).
pub const LIST: u32 = 1;
pub const MARKS: u32 = 2;
pub const CONFIG: u32 = 3;
pub const BOOKMARK_BUTTON: u32 = 4;
pub const HISTORY: u32 = 5;
pub const HISTORY_BUTTON: u32 = 6;
/// The menu's "show recipes" areas.
pub const CLICK_AREA: u32 = 7;
pub const SCREEN: u32 = 10;

impl Bei {
    /// Applies `event`; what the host should do. Data events (`config`,
    /// `language`, `recipes`) are the host side's.
    pub fn handle(&mut self, event: Event, host: &dyn Host) -> Vec<Action> {
        let mut actions = Vec::new();
        let event = by_group(event);
        if matches!(event, Event::Click(_)) {
            // A click ends the keyboard selection (`GuiInputController.mousePressed`).
            self.selected = None;
        }
        match event {
            Event::Menu(info) => {
                if let Some(key) = host.bound_key("key.inventory") {
                    self.inventory_key = key;
                }
                let translate = |key: &str| host.tr(key, &[]);
                self.layout = self
                    .layouts
                    .for_menu(&info.kind, &info.title, &translate)
                    .cloned();
                self.menu = Some(info);
                self.place();
            }
            Event::MenuClosed => {
                self.menu = None;
                self.layout = None;
                self.screen = None;
                self.press = None;
                self.selected = None;
            }
            Event::Resized(size) => {
                if let Some(menu) = &mut self.menu {
                    menu.screen = size;
                }
                self.place();
            }
            Event::Click(click) if click.region == SCREEN => {
                self.screen_click(&click, host);
            }
            Event::Click(click) => self.overlay_click(&click, host, &mut actions),
            Event::Release(release) => self.release(&release, host, &mut actions),
            Event::Scroll(scroll) => self.scroll(&scroll),
            Event::Key(key) => self.key(&key, &mut actions),
            Event::Escape => self.screen = None,
            Event::FieldChanged(change) if Some(change.field) == self.field => {
                if self.recalled.take().as_deref() != Some(change.value.as_str()) {
                    self.history.reset();
                }
                self.set_query(change.value);
            }
            Event::FieldKey(key) if Some(key.field) == self.field => {
                self.field_key(&key, &mut actions);
            }
            _ => {}
        }
        if self.settings.enabled {
            self.filter();
            actions.extend(self.search_color_change().map(Action::SearchColor));
        }
        actions
    }

    fn field_key(&mut self, key: &FieldKey, actions: &mut Vec<Action>) {
        let alt = key.modifiers.contains(Modifiers::ALT);
        let by = match key.key.as_str() {
            "key.keyboard.enter" | "key.keyboard.keypad.enter" => {
                self.history.remember(&self.query);
                self.select_first(actions);
                return;
            }
            "key.keyboard.up" if alt => 1,
            "key.keyboard.down" if alt => -1,
            _ => return,
        };
        if let Some(text) = self.history.recall(by) {
            self.recalled = Some(text.clone());
            self.set_query(text.clone());
            actions.push(Action::SetSearch(text));
        }
    }

    fn scroll(&mut self, scroll: &Scroll) {
        match scroll.region {
            SCREEN => self.screen_scroll(scroll),
            _ => self.overlay_scroll(scroll.region, Arrow::of_scroll(scroll.lines)),
        }
    }

    fn key(&mut self, key: &Key, actions: &mut Vec<Action>) {
        let keys = self.settings.keys.clone();
        let is = |name: &str| key.key == name;
        if !self.settings.enabled
            || (self.screen.is_none() && self.menu.as_ref().is_some_and(|m| m.typing))
        {
            return;
        }
        let focused = self.focused_ingredient();
        if focused.is_some() && self.navigate_key(key, actions) {
            return;
        }
        if self.screen.is_none() && self.overlay_key(key, actions) {
            return;
        }
        if self.screen_key(key) {
            return;
        }
        // A keyboard selection comes before the mouse (`IngredientFocusSource`).
        let enter = focused.is_some() && ENTER.contains(&key.key.as_str());
        let Some(ingredient) = focused.or_else(|| key.hovered.clone().map(Ingredient::Item)) else {
            return;
        };
        let control = key.modifiers.contains(Modifiers::CONTROL);
        if control && Keys::bound(&keys.copy_id) == Some(key.key.as_str()) {
            // JEI's copy recipe id, for the ingredient.
            actions.push(Action::Clipboard(ingredient.id().to_owned()));
            actions.push(Action::Sound(CLICK));
        } else if is(&keys.recipes) || enter {
            self.lookup(&ingredient, Mode::Making);
        } else if is(&keys.uses) {
            self.lookup(&ingredient, Mode::Using);
        } else if is(&keys.bookmark)
            && self.settings.bookmarks
            && let Some(stack) = ingredient.stack()
        {
            if let Err(e) = self.marks.toggle(Mark::item(stack)) {
                eprintln!("BEI: {e}");
            }
            self.marks_changed();
        }
    }
}

/// `event` with the group of its region in place of the part.
fn by_group(event: Event) -> Event {
    match event {
        Event::Click(mut click) => {
            click.region = group(click.region);
            Event::Click(click)
        }
        Event::Release(mut release) => {
            release.region = release.region.map(group);
            Event::Release(release)
        }
        Event::Scroll(mut scroll) => {
            scroll.region = group(scroll.region);
            Event::Scroll(scroll)
        }
        event => event,
    }
}
