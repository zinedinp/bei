//! What clicks, the wheel and keys do on the recipes screen (the input
//! handlers of JEI's `RecipesGui`).

use pumpkin_mod_client::events::{Click, Key, Modifiers, MouseButton, Scroll};
use pumpkin_mod_client::stack::ItemStack;

use super::state::Bei;
use super::{Action, CLICK, Host};
use crate::list::Arrow;
use crate::recipes::buttons::{Buttons, Kind};
use crate::recipes::screen::{Hit, Mode, RecipesScreen, View};
use crate::recipes::screen_view::{self, Data};
use crate::recipes::transfer::Transfer;

/// Vanilla's inventory key: it closes JEI's recipes too.
pub const INVENTORY_KEY: &str = "key.keyboard.e";

/// Clicks don't need the tabs' mod names.
const fn no_mod_name(_: &str) -> Option<String> {
    None
}

impl Bei {
    /// What the recipe screen is drawn from, `stock` being what the player has.
    fn recipe_data<'a>(&'a self, stock: &'a [ItemStack]) -> Data<'a> {
        Data {
            index: &self.index,
            categories: &self.categories,
            context: self.recipe_context(stock),
            sort: self.recipe_sort,
            mod_name: &no_mod_name,
        }
    }

    /// Opens or turns the recipes screen to `stack`'s recipes or uses.
    pub fn show(&mut self, stack: &ItemStack, mode: Mode) -> bool {
        let Some(view) = View::new(stack, mode, &self.index, &self.categories) else {
            return false;
        };
        self.show_view(view);
        true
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
    fn catalyst_count(&self) -> usize {
        self.screen
            .as_ref()
            .and_then(|s| self.categories.get(s.view.group().category))
            .map_or(0, |c| c.catalysts.len())
    }

    pub(super) fn screen_click(&mut self, click: &Click, host: &dyn Host, actions: &mut Vec<Action>) {
        let Some(screen) = &self.screen else {
            return;
        };
        let at = (click.x, click.y);
        let inside = screen.contains(at, self.catalyst_count());
        let stock = screen.stock();
        let (hit, mut buttons) = {
            let data = self.recipe_data(&stock);
            let buttons = data.buttons(screen);
            let width = data.category(screen).map_or(0.0, |c| {
                host.width(&screen_view::title(host, screen, c).0)
            });
            (screen.hit(at, &buttons, width), buttons)
        };
        let Some(screen) = &mut self.screen else {
            return;
        };
        let used = match hit {
            Hit::Arrow { arrow, category } => {
                let active = if category {
                    screen.has_categories()
                } else {
                    screen.has_pages()
                };
                if active {
                    screen.turn(arrow, category);
                }
                active
            }
            Hit::Tab(group) => {
                screen.select(group);
                true
            }
            Hit::TabArrow(arrow) => {
                screen.turn_tabs(arrow);
                true
            }
            Hit::Sort(i) => {
                self.recipe_sort.toggle(i);
                screen.resort();
                true
            }
            Hit::Button { recipe, kind } if recipe < buttons.len() => {
                let buttons = buttons.swap_remove(recipe);
                match kind {
                    Kind::Transfer => {
                        let max = click.modifiers.contains(Modifiers::SHIFT);
                        self.transfer(buttons, max, actions)
                    }
                    Kind::Bookmark => self.bookmark_recipe(&buttons),
                }
            }
            Hit::Button { .. } => false,
            Hit::Title => {
                if screen.view.mode != Mode::All {
                    self.show_all();
                }
                false
            }
            Hit::Other => {
                if let Some(stack) = click.hovered.as_ref().filter(|_| inside) {
                    let mode = if click.button == MouseButton::Right {
                        Mode::Using
                    } else {
                        Mode::Making
                    };
                    self.show(stack, mode);
                }
                false
            }
        };
        if used {
            actions.push(Action::Sound(CLICK));
        }
    }

    /// The `+`: moves the items and goes back to the menu, as JEI does.
    fn transfer(&mut self, buttons: Buttons, max: bool, actions: &mut Vec<Action>) -> bool {
        if !buttons.can_transfer() {
            return false;
        }
        match buttons.transfer {
            Transfer::Place { container, recipe } => actions.push(Action::Place {
                container,
                recipe,
                max,
            }),
            Transfer::Ghost { container, slots } => actions.push(Action::Ghost { container, slots }),
            _ => return false,
        }
        self.screen = None;
        true
    }

    /// The bookmark button: bookmarks the recipe's output or takes it away.
    fn bookmark_recipe(&mut self, buttons: &Buttons) -> bool {
        let Some(output) = &buttons.output else {
            return false;
        };
        if let Err(e) = self.marks.toggle(output) {
            eprintln!("BEI: {e}");
        }
        self.marks_changed();
        true
    }

    /// A click on the title (`RecipeGuiLogic.showAllRecipes`): every
    /// category, the shown one still selected.
    fn show_all(&mut self) {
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

    /// The wheel over the window turns pages; JEI's Shift turns categories,
    /// but scroll events carry no modifiers.
    pub(super) fn screen_scroll(&mut self, scroll: &Scroll) {
        let count = self.catalyst_count();
        if let Some(screen) = &mut self.screen
            && screen.contains((scroll.x, scroll.y), count)
        {
            screen.turn(Arrow::of_scroll(scroll.lines), false);
        }
    }

    /// The screen's keys (`RecipesGui.keyPressed`); `true` when one was used.
    /// Backspace with no history does nothing, as in JEI.
    pub(super) fn screen_key(&mut self, key: &Key) -> bool {
        let size = self.screen_size();
        let keys = &self.settings.keys;
        let Some(screen) = &mut self.screen else {
            return false;
        };
        if key.key == keys.back {
            screen.back(size);
        } else if key.key == INVENTORY_KEY {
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
        true
    }
}
