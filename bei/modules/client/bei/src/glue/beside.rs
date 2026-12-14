//! The overlay beside the menu, built from the state (JEI's
//! `IngredientListOverlay` and `BookmarkOverlay`): the list, the search bar
//! and the config button on the right, the bookmarks, the lookup history
//! and their buttons on the left.

use pumpkin_mod_client::catalog::FluidEntry;
use pumpkin_mod_client::panel::{Content, KeyWhen};
use pumpkin_mod_client::stack::ItemStack;

use super::events::{BOOKMARK_BUTTON, CLICK_AREA, CONFIG, HISTORY, HISTORY_BUTTON, LIST, MARKS};
use super::keyboard::KEYS;
use super::state::{Bei, Grid, Press};
use crate::bookmarks::{Mark, RecipeMark};
use crate::ingredient::Ingredient;
use crate::list::button::{self, BOOKMARKS_OFF, BOOKMARKS_ON, CONFIG_CHEAT, Look};
use crate::list::button::{HISTORY_OFF, HISTORY_ON};
use crate::list::toggles::Toggles;
use crate::list::{self, Arrow, Hidden, Page, Shown, search_bar, tips};
use crate::settings::Keys;
use crate::stacks::split_id;
use crate::text::Lang;
use crate::ui::{Panel, nav};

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

    /// The extra tooltip lines of a listed fluid: its id with advanced
    /// tooltips (the host names it and its mod).
    fn fluid_extra(&self, fluid: &FluidEntry) -> Vec<String> {
        if self.advanced {
            vec![format!("§8{}", fluid.id)]
        } else {
            Vec::new()
        }
    }

    /// The page button of `grid` held down.
    fn held(&self, grid: Grid) -> Option<Arrow> {
        match self.press {
            Some(Press::Arrow { grid: g, arrow }) if g == grid => Some(arrow),
            _ => None,
        }
    }

    /// "Recipe By" a mod other than the stack's (`RecipeBookmarkElement.getTooltip`).
    fn recipe_by(&self, lang: &dyn Lang, mark: &RecipeMark) -> Option<String> {
        let (namespace, _) = split_id(mark.key.id.as_deref()?);
        (mark.output && namespace != split_id(&mark.stack.id).0).then(|| {
            let name = self.namespace_mod_name(namespace);
            format!("§7{}", lang.tr("bei.tooltip.recipe.by", &[name]))
        })
    }

    /// A bookmark or history entry as shown.
    fn mark_shown(&self, lang: &dyn Lang, mark: &Mark, edit: &[String]) -> Shown {
        let stack = mark.stack().clone();
        let mut extra = self.extra(&stack, edit);
        if let Mark::Recipe(recipe) = mark {
            extra.splice(0..0, self.recipe_by(lang, recipe));
        }
        Shown {
            ingredient: Ingredient::Item(stack),
            extra,
            hidden: Hidden::default(),
            recipe: mark.recipe().is_some(),
        }
    }

    /// Beside the menu; `None` clears the layer.
    #[must_use]
    pub fn beside(&self, lang: &dyn Lang) -> Option<Content> {
        if !self.settings.enabled || self.menu.is_none() || self.screen.is_some() {
            return None;
        }
        let mut b = self.panel();
        self.keys(&mut b);
        let edit = tips::edit_mode(lang);
        if self.list_shown() {
            let page = Page {
                count: self.found.len(),
                held: self.held(Grid::List),
                focused: self.focused(),
            };
            list::draw(&mut b, (LIST, nav::LIST), &self.list, page, |i| {
                let Some(stack) = self.listed(i).cloned() else {
                    let fluid = self.listed_fluid(i)?;
                    return Some(Shown {
                        ingredient: Ingredient::Fluid(fluid.id.clone()),
                        extra: self.fluid_extra(fluid),
                        hidden: Hidden::default(),
                        recipe: false,
                    });
                };
                let hidden = if self.hidden.editing {
                    self.hidden.modes(&stack)
                } else {
                    Hidden::default()
                };
                let extra = self.extra(&stack, &edit);
                Some(Shown {
                    ingredient: Ingredient::Item(stack),
                    extra,
                    hidden,
                    recipe: false,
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
            let marks = &self.marks.marks;
            let page = Page {
                count: marks.len(),
                held: self.held(Grid::Marks),
                focused: None,
            };
            list::draw(
                &mut b,
                (MARKS, nav::BOOKMARKS),
                &self.marks_grid,
                page,
                |i| Some(self.mark_shown(lang, marks.get(i)?, &edit)),
            );
        }
        if self.lookups_displayed() {
            let lookups = &self.lookups.marks;
            let page = Page {
                count: lookups.len(),
                held: self.held(Grid::Lookups),
                focused: None,
            };
            let grid = &self.lookups_grid;
            list::draw(&mut b, (HISTORY, nav::HISTORY), grid, page, |i| {
                Some(self.mark_shown(lang, lookups.get(i)?, &edit))
            });
            list::history_line(&mut b, grid.background());
        }
        if self.settings.bookmarks {
            self.bookmark_button(&mut b, lang);
        }
        self.history_button(&mut b, lang);
        self.click_areas(&mut b, lang);
        Some(b.build())
    }

    /// The menu's "show recipes" areas (`GuiClickableArea`): a tooltip and a
    /// region each, lit under the mouse.
    fn click_areas(&self, b: &mut Panel, lang: &dyn Lang) {
        for (area, _) in &self.click_areas {
            let part = b.part(CLICK_AREA);
            b.tooltip(area.rect(), vec![lang.tr("bei.tooltip.show.recipes", &[])]);
            b.region(part, area.rect(), false);
            b.nav(nav::SHOW_RECIPES);
        }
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
        if let Some(key) = Keys::bound(&keys.copy_id) {
            b.key(key, true, KeyWhen::OverItem);
        }
        if self.list_shown() {
            for key in [&keys.list_next_page, &keys.list_previous_page] {
                if let Some(key) = Keys::bound(key) {
                    b.key(key, false, KeyWhen::Always);
                }
            }
        }
        if self.settings.bookmarks {
            b.key(&keys.bookmark, false, KeyWhen::OverItem);
            if let Some(key) = Keys::bound(&keys.toggle_bookmarks) {
                b.key(key, false, KeyWhen::Always);
            }
        }
        if self.focused().is_some() {
            let lookups = [&keys.recipes, &keys.uses, &keys.bookmark];
            for key in KEYS.into_iter().chain(lookups.map(String::as_str)) {
                b.key(key, false, KeyWhen::Always);
            }
            if let Some(key) = Keys::bound(&keys.copy_id) {
                b.key(key, true, KeyWhen::Always);
            }
        }
    }

    /// `ConfigButtonController`: Control+click toggles cheat mode.
    fn config_button(&self, b: &mut Panel, lang: &dyn Lang) {
        let area = self.config_rect;
        if area.is_empty() {
            return;
        }
        let look = Look::of(true, matches!(self.press, Some(Press::Config { .. })));
        let icon = if self.on(Toggles::CHEATING) {
            CONFIG_CHEAT
        } else {
            button::CONFIG
        };
        button::draw(b, CONFIG, area, look, icon);
        b.nav(nav::BUTTONS);
        let state = tips::ConfigState {
            hidden_by: self
                .on(Toggles::OVERLAY_HIDDEN)
                .then_some(self.settings.keys.toggle.as_str()),
            room: self.list.has_room(),
            waiting: self.waiting(),
            toggles: self.toggles,
            cheat_key: Keys::bound(&self.settings.keys.toggle_cheat_mode),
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
        let look = Look::of(
            true,
            on || matches!(self.press, Some(Press::BookmarkButton)),
        );
        button::draw(
            b,
            BOOKMARK_BUTTON,
            area,
            look,
            if on { BOOKMARKS_ON } else { BOOKMARKS_OFF },
        );
        b.nav(nav::BUTTONS);
        let key = Keys::bound(&self.settings.keys.bookmark);
        let lines = tips::bookmarks(lang, on, self.marks_grid.has_room(), key);
        b.tooltip(area.rect(), lines);
    }

    /// `LookupHistoryButtonController`: shows or hides the lookup history.
    fn history_button(&self, b: &mut Panel, lang: &dyn Lang) {
        let area = self.history_button;
        if area.is_empty() {
            return;
        }
        let on = self.on(Toggles::HISTORY);
        let look = Look::of(true, on || matches!(self.press, Some(Press::HistoryButton)));
        button::draw(
            b,
            HISTORY_BUTTON,
            area,
            look,
            if on { HISTORY_ON } else { HISTORY_OFF },
        );
        b.nav(nav::BUTTONS);
        b.tooltip(area.rect(), tips::history(lang, on));
    }
}
