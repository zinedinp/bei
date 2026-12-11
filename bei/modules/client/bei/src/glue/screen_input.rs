//! What the recipes screen shows and its keys and wheel (the logic of JEI's
//! `RecipesGui` and `RecipeGuiLogic`); its clicks are in `screen_press`.

use pumpkin_mod_client::events::{Key, Modifiers, Scroll};
use pumpkin_mod_client::stack::ItemStack;

use super::Action;
use super::state::Bei;
use crate::bookmarks::{Mark, RecipeMark};
use crate::ingredient::Ingredient;
use crate::list::Arrow;
use crate::recipes::RecipeKey;
use crate::recipes::buttons::Buttons;
use crate::recipes::screen::{Mode, RecipesScreen, View};
use crate::recipes::screen_view::Data;
use crate::recipes::transfer::Transfer;

/// Clicks don't need the tabs' mod names.
const fn no_mod_name(_: &str) -> Option<String> {
    None
}

impl Bei {
    /// What the recipe screen is drawn from, `stock` being what the player has.
    pub(super) fn recipe_data<'a>(&'a self, stock: &'a [ItemStack]) -> Data<'a> {
        Data {
            index: &self.index,
            categories: &self.categories,
            context: self.recipe_context(stock),
            sort: self.settings.sort,
            mod_name: &no_mod_name,
            held: None,
            advanced: self.advanced,
        }
    }

    /// The recipes (R) or uses (U) of a stack or fluid.
    pub fn lookup(&mut self, ingredient: &Ingredient, mode: Mode) -> bool {
        match ingredient {
            Ingredient::Item(stack) => self.show(stack, mode),
            Ingredient::Fluid(fluid) => self.show_fluid(fluid, mode),
        }
    }

    /// Opens or turns the recipes screen to fluid `fluid`'s recipes or uses.
    /// Deviation: the lookup history keeps items only.
    pub fn show_fluid(&mut self, fluid: &str, mode: Mode) -> bool {
        let Some(view) = View::of_fluid(fluid, mode, &self.index, &self.categories) else {
            return false;
        };
        self.show_view(view);
        true
    }

    /// Every recipe of `recipe_types`' categories (`IRecipesGui.showTypes`):
    /// a menu's click area.
    pub fn show_types(&mut self, recipe_types: &[String]) -> bool {
        let mut shown: Vec<usize> = Vec::new();
        for category in recipe_types
            .iter()
            .filter_map(|t| self.categories.for_type(t))
        {
            if !shown.contains(&category) {
                shown.push(category);
            }
        }
        self.show_categories(&shown)
    }

    /// Every recipe of `shown` categories: a catalyst shows its category.
    pub fn show_categories(&mut self, shown: &[usize]) -> bool {
        let Some(view) = View::of_categories(shown, &self.index, &self.categories) else {
            return false;
        };
        self.show_view(view);
        true
    }

    /// Opens or turns the recipes screen to `stack`'s recipes or uses; the
    /// stack goes into the lookup history (`RecipeGuiLogic.showFocus`).
    pub fn show(&mut self, stack: &ItemStack, mode: Mode) -> bool {
        let Some(view) = View::new(stack, mode, &self.index, &self.categories) else {
            return false;
        };
        self.show_view(view);
        if matches!(mode, Mode::Making | Mode::Using) {
            self.remember(Mark::item(stack));
        }
        true
    }

    /// Shows the recipe `key` names, alone (`RecipeGuiLogic.showRecipes`), and
    /// puts it into the lookup history; `stack`'s recipes when it is gone.
    pub fn show_recipe(&mut self, stack: &ItemStack, key: &RecipeKey) {
        let Some(found) = self.index.by_key(key) else {
            self.show(stack, Mode::Making);
            return;
        };
        let mark = self.index.get(found).and_then(RecipeMark::of);
        let view = View::new(stack, Mode::Recipe(found), &self.index, &self.categories);
        if let Some(view) = view {
            self.show_view(view);
            if let Some(mark) = mark {
                self.remember(Mark::Recipe(mark));
            }
        }
    }

    /// `LookupHistory.add`.
    fn remember(&mut self, mark: Mark) {
        if let Err(e) = self.lookups.add(mark) {
            eprintln!("BEI: {e}");
        }
        self.lookups_grid.fit(self.lookups.len());
    }

    /// Shows `view` with the categories the open menu makes first.
    fn show_view(&mut self, mut view: View) {
        let context = self.recipe_context(&[]);
        view.prefer(|c| self.categories.get(c).is_some_and(|c| context.makes(c)));
        let size = self.screen_size();
        match &mut self.screen {
            Some(screen) => screen.show(view, size),
            None => self.screen = Some(RecipesScreen::new(view, size)),
        }
    }

    /// The catalysts the shown category has.
    pub(super) fn catalyst_count(&self) -> usize {
        self.screen
            .as_ref()
            .and_then(|s| self.categories.get(s.view.group().category))
            .map_or(0, |c| c.catalysts.len())
    }

    /// The `+`: moves the items and goes back to the menu, as JEI does.
    pub(super) fn transfer(
        &mut self,
        buttons: Buttons,
        max: bool,
        actions: &mut Vec<Action>,
    ) -> bool {
        if !buttons.can_transfer() {
            return false;
        }
        match buttons.transfer {
            Transfer::Place { container, recipe } => actions.push(Action::Place {
                container,
                recipe,
                max,
            }),
            Transfer::Ghost { container, slots } => {
                actions.push(Action::Ghost { container, slots });
            }
            _ => return false,
        }
        self.screen = None;
        true
    }

    /// Control+click on a recipe bookmark: moves the recipe into the open
    /// menu as its `+` would; `false` when the menu can't take it.
    pub(super) fn transfer_mark(
        &mut self,
        key: &RecipeKey,
        max: bool,
        host: &dyn super::Host,
        actions: &mut Vec<Action>,
    ) -> bool {
        let stock = self.stock(host.main_inventory(), &host.menu_slots());
        let Some(recipe) = self.index.by_key(key).and_then(|i| self.index.get(i)) else {
            return false;
        };
        let buttons = self.recipe_context(&stock).buttons(recipe);
        self.transfer(buttons, max, actions)
    }

    /// The bookmark button: bookmarks the recipe or takes it away
    /// (`RecipeBookmarkButtonController.onPress`).
    pub(super) fn bookmark_recipe(&mut self, buttons: Buttons) -> bool {
        let Some(mark) = buttons.mark else {
            return false;
        };
        if let Err(e) = self.marks.toggle(Mark::Recipe(mark)) {
            eprintln!("BEI: {e}");
        }
        self.marks_changed();
        true
    }

    /// A click on the title (`RecipeGuiLogic.showAllRecipes`): every
    /// category, the shown one still selected.
    pub(super) fn show_all(&mut self) {
        let Some(shown) = self.screen.as_ref().map(|s| s.view.group().category) else {
            return;
        };
        let Some(mut view) = View::all(&self.index, &self.categories) else {
            return;
        };
        view.focus(shown);
        let size = self.screen_size();
        if let Some(screen) = &mut self.screen {
            screen.show(view, size);
        }
    }

    /// The wheel over the window turns pages, with Shift categories
    /// (`RecipeCategoryScrollInputHandler`).
    pub(super) fn screen_scroll(&mut self, scroll: &Scroll) {
        let count = self.catalyst_count();
        if let Some(screen) = &mut self.screen
            && screen.contains((scroll.x, scroll.y), count)
            && scroll.lines.abs() > 0.0
        {
            let category = scroll.modifiers.contains(Modifiers::SHIFT);
            screen.turn(Arrow::of_scroll(scroll.lines), category);
        }
    }

    /// The screen's keys (`RecipesGui.registerInputCommands`); `true` when
    /// one was used. Backspace with no history does nothing, as in JEI.
    pub(super) fn screen_key(&mut self, key: &Key) -> bool {
        let size = self.screen_size();
        let inventory = self.inventory_key() == Some(key.key.as_str());
        let keys = &self.settings.keys;
        let Some(screen) = &mut self.screen else {
            return false;
        };
        if key.key == keys.back {
            screen.back(size);
        } else if inventory {
            self.screen = None;
        } else if key.key == keys.next_page || key.key == keys.previous_page {
            let arrow = if key.key == keys.next_page {
                Arrow::Forward
            } else {
                Arrow::Back
            };
            screen.turn(arrow, key.modifiers.contains(Modifiers::SHIFT));
        } else {
            return false;
        }
        self.press = None;
        true
    }
}
