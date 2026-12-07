//! The overlay beside the menu, built from the state (JEI's
//! `IngredientListOverlay` and `BookmarkOverlay`): the list, the search bar
//! and the config button on the right, the bookmarks and their button on
//! the left.

use pumpkin_mod_client::panel::{Content, KeyWhen};
use pumpkin_mod_client::stack::ItemStack;

use super::events::{BOOKMARK_BUTTON, CONFIG, LIST, MARKS};
use super::state::{Bei, Press};
use crate::list::button::{self, BOOKMARKS_OFF, BOOKMARKS_ON, CONFIG_CHEAT, Look};
use crate::list::toggles::Toggles;
use crate::list::{self, Arrow, Hidden, Shown, search_bar, tips};
use crate::settings::Keys;
use crate::text::Lang;
use crate::ui::Panel;

impl Bei {
    /// The extra tooltip lines of a listed stack: its mod's name in blue
    /// italics, and in edit mode how to hide it.
    fn extra(&self, stack: &ItemStack, edit: &[String]) -> Vec<String> {
        let mut lines: Vec<String> = self
            .mod_name(stack)
            .map(|name| format!("§9§o{name}"))
            .into_iter()
            .collect();
        if self.hidden.editing {
            lines.extend_from_slice(edit);
        }
        lines
    }

    /// The page button held down on the list (`marks` false) or the bookmarks.
    fn held(&self, marks: bool) -> Option<Arrow> {
        match self.press {
            Some(Press::Arrow { marks: m, arrow }) if m == marks => Some(arrow),
            _ => None,
        }
    }

    /// Beside the menu; `None` clears the layer.
    #[must_use]
    pub fn beside(&self, lang: &dyn Lang) -> Option<Content> {
        if !self.settings.enabled || self.menu.is_none() || self.screen.is_some() {
            return None;
        }
        let mut b = Panel::new();
        self.keys(&mut b);
        let edit = tips::edit_mode(lang);
        if self.list_shown() {
            let held = self.held(false);
            list::draw(&mut b, LIST, &self.list, (self.found.len(), held), |i| {
                let stack = self.listed(i)?.clone();
                let hidden = if self.hidden.editing {
                    self.hidden.modes(&stack)
                } else {
                    Hidden::default()
                };
                let extra = self.extra(&stack, &edit);
                Some(Shown {
                    stack,
                    extra,
                    hidden,
                })
            });
        }
        if self.search_shown()
            && let Some(field) = self.field
        {
            search_bar::draw(&mut b, field, self.search_rect);
        }
        self.config_button(&mut b, lang);
        if self.marks_displayed() {
            let marks = &self.marks.stacks;
            let held = self.held(true);
            list::draw(&mut b, MARKS, &self.marks_grid, (marks.len(), held), |i| {
                let stack = marks.get(i)?.clone();
                let extra = self.extra(&stack, &edit);
                Some(Shown {
                    stack,
                    extra,
                    hidden: Hidden::default(),
                })
            });
        }
        if self.settings.bookmarks {
            self.bookmark_button(&mut b, lang);
        }
        Some(b.build())
    }

    /// The keys the overlay takes now.
    fn keys(&self, b: &mut Panel) {
        let keys = &self.settings.keys;
        b.key(&keys.toggle, true, KeyWhen::Always);
        for key in [&keys.toggle_edit_mode, &keys.toggle_cheat_mode] {
            if let Some(key) = Keys::bound(key) {
                b.key(key, false, KeyWhen::Always);
            }
        }
        if !self.shown() {
            return;
        }
        if self.search_shown() {
            b.key(&keys.focus_search, true, KeyWhen::Always);
        }
        b.key(&keys.recipes, false, KeyWhen::OverItem)
            .key(&keys.uses, false, KeyWhen::OverItem);
        if self.list_shown() {
            for key in [&keys.list_next_page, &keys.list_previous_page] {
                if let Some(key) = Keys::bound(key) {
                    b.key(key, false, KeyWhen::Always);
                }
            }
        }
        if self.settings.bookmarks {
            b.key(&keys.bookmark, false, KeyWhen::OverItem);
        }
    }

    /// `ConfigButtonController`: Control+click toggles cheat mode.
    fn config_button(&self, b: &mut Panel, lang: &dyn Lang) {
        let area = self.config_rect;
        if area.is_empty() {
            return;
        }
        let look = if matches!(self.press, Some(Press::Config { .. })) {
            Look::Held
        } else {
            Look::Enabled
        };
        let icon = if self.on(Toggles::CHEATING) {
            CONFIG_CHEAT
        } else {
            button::CONFIG
        };
        button::draw(b, CONFIG, area, look, icon);
        let state = tips::ConfigState {
            hidden_by: self
                .on(Toggles::OVERLAY_HIDDEN)
                .then_some(self.settings.keys.toggle.as_str()),
            room: self.list.has_room(),
            waiting: self.waiting(),
            toggles: self.toggles,
        };
        b.tooltip(area.rect(), tips::config(lang, &state));
    }

    /// `BookmarkButtonController`: shows or hides the bookmarks.
    fn bookmark_button(&self, b: &mut Panel, lang: &dyn Lang) {
        let area = self.marks_button;
        if area.is_empty() {
            return;
        }
        let on = self.shown() && self.on(Toggles::BOOKMARKS);
        let look = if self.press == Some(Press::BookmarkButton) {
            Look::Held
        } else if on {
            Look::On
        } else {
            Look::Enabled
        };
        button::draw(
            b,
            BOOKMARK_BUTTON,
            area,
            look,
            if on { BOOKMARKS_ON } else { BOOKMARKS_OFF },
        );
        let key = Keys::bound(&self.settings.keys.bookmark);
        let lines = tips::bookmarks(lang, on, self.marks_grid.has_room(), key);
        b.tooltip(area.rect(), lines);
    }
}
