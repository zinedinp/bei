//! Clicks on the recipes screen: a press is remembered and acts when let go
//! over the same part (JEI's `IconButton` presses and `InputAction.within`
//! of its tabs, title and slots, in the order of `RecipesGui.inputHandler`).

use pumpkin_mod_client::events::{Click, Modifiers, MouseButton, Release};

use super::events::SCREEN;
use super::state::{Bei, Press};
use super::{Action, CLICK, Host};
use crate::ingredient::Ingredient;
use crate::recipes::buttons::{Buttons, Kind};
use crate::recipes::category_view::{self, RecipeView, Tips};
use crate::recipes::layout::{self, Rect, SIDE_SLOT};
use crate::recipes::screen::{Hit, Mode};
use crate::recipes::screen_view;

/// What a slot of the screen is.
#[derive(Clone, Debug)]
enum Spot {
    /// A recipe's slot, with the fluid it stands for.
    Slot(Option<String>),
    /// A catalyst of this category.
    Catalyst(usize),
}

impl Bei {
    /// What is at `at` on the screen, and the page's recipes' buttons.
    fn screen_hit(&self, at: (f32, f32), host: &dyn Host) -> Option<(Hit, Vec<Buttons>)> {
        let screen = self.screen.as_ref()?;
        let stock = screen.stock();
        let data = self.recipe_data(&stock);
        let buttons = data.buttons(screen);
        let width = data
            .category(screen)
            .map_or(0.0, |c| host.width(&screen_view::title(host, screen, c).0));
        Some((screen.hit(at, &buttons, width), buttons))
    }

    /// The slot of the screen at `at`: a recipe's, with its fluid, or a catalyst's.
    fn slot_at(&self, at: (f32, f32)) -> Option<(Rect, Spot)> {
        let screen = self.screen.as_ref()?;
        let shown = screen.view.group().category;
        let category = self.categories.get(shown)?;
        let slots = screen.shown().into_iter().flat_map(|(i, r)| {
            let at = screen.recipe_at(i);
            let index = &self.index;
            index.get(r).into_iter().flat_map(move |recipe| {
                let view = RecipeView {
                    category,
                    recipe,
                    index,
                    at,
                    tips: Tips::default(),
                };
                category_view::place(category, recipe)
                    .into_iter()
                    .map(move |p| {
                        // Only a slot drawn as its fluid: a bucket is pressed as the item.
                        let fluid = category_view::slot(&view, &p)
                            .filter(|s| s.stacks.is_empty())
                            .and_then(|s| s.fluid.clone());
                        ([at.0 + p.x, at.1 + p.y, 16.0, 16.0], Spot::Slot(fluid))
                    })
            })
        });
        let catalysts = screen
            .catalysts(category.catalysts.len())
            .into_iter()
            .flat_map(|(tab, per_column)| {
                (0..category.catalysts.len()).map(move |i| {
                    let (x, y) = layout::catalyst(tab, per_column, i);
                    ([x, y, SIDE_SLOT, SIDE_SLOT], Spot::Catalyst(shown))
                })
            });
        slots
            .chain(catalysts)
            .find(|&(r, _)| layout::contains(r, at))
    }

    /// A press on the screen: remembered for the release.
    pub(super) fn screen_click(&mut self, click: &Click, host: &dyn Host) {
        self.press = None;
        let at = (click.x, click.y);
        let Some((hit, _)) = self.screen_hit(at, host) else {
            return;
        };
        let inside = self
            .screen
            .as_ref()
            .is_some_and(|s| s.contains(at, self.catalyst_count()));
        let button = click.button;
        self.press = match hit {
            Hit::Other if inside => match self.slot_at(at) {
                // JEI shows a catalyst's own category.
                Some((rect, Spot::Catalyst(category))) => Some(Press::Catalyst { category, rect }),
                Some((rect, Spot::Slot(Some(fluid)))) => Some(Press::ScreenStack {
                    ingredient: Ingredient::Fluid(fluid),
                    rect: Some(rect),
                    button,
                }),
                spot => click.hovered.clone().map(|stack| Press::ScreenStack {
                    ingredient: Ingredient::Item(stack),
                    rect: spot.map(|(rect, _)| rect),
                    button,
                }),
            },
            Hit::Other => None,
            hit if button == MouseButton::Left => Some(Press::Screen {
                hit,
                modifiers: click.modifiers,
            }),
            _ => None,
        };
    }

    /// Letting go of a screen press: it acts over the same part.
    pub(super) fn screen_release(
        &mut self,
        press: Press,
        release: &Release,
        host: &dyn Host,
        actions: &mut Vec<Action>,
    ) {
        if release.region != Some(SCREEN) {
            return;
        }
        let at = (release.x, release.y);
        match press {
            Press::ScreenStack {
                ingredient,
                rect,
                button,
            } => {
                let over = match rect {
                    Some(rect) => layout::contains(rect, at),
                    None => self
                        .screen
                        .as_ref()
                        .is_some_and(|s| s.contains(at, self.catalyst_count())),
                };
                if over {
                    let mode = if button == MouseButton::Right {
                        Mode::Using
                    } else {
                        Mode::Making
                    };
                    self.lookup(&ingredient, mode);
                }
            }
            Press::Catalyst { category, rect } => {
                if layout::contains(rect, at) {
                    self.show_categories(&[category]);
                }
            }
            Press::Screen { hit, modifiers } => {
                let Some((now, buttons)) = self.screen_hit(at, host) else {
                    return;
                };
                if now == hit && self.screen_act(hit, buttons, modifiers, actions) {
                    actions.push(Action::Sound(CLICK));
                }
            }
            _ => {}
        }
    }

    /// What a part of the screen does when clicked; `true` when it clicks.
    fn screen_act(
        &mut self,
        hit: Hit,
        mut buttons: Vec<Buttons>,
        modifiers: Modifiers,
        actions: &mut Vec<Action>,
    ) -> bool {
        let Some(screen) = &mut self.screen else {
            return false;
        };
        match hit {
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
                screen.resort();
                self.toggle_sort(i, actions);
                true
            }
            Hit::Button { recipe, kind } if recipe < buttons.len() => {
                let buttons = buttons.swap_remove(recipe);
                match kind {
                    Kind::Transfer => {
                        self.transfer(buttons, modifiers.contains(Modifiers::SHIFT), actions)
                    }
                    Kind::Bookmark => self.bookmark_recipe(buttons),
                }
            }
            Hit::Title => {
                if screen.view.mode != Mode::All {
                    self.show_all();
                }
                false
            }
            Hit::Button { .. } | Hit::Other => false,
        }
    }

    /// The part of the screen held down, for its pressed look.
    #[must_use]
    pub fn screen_held(&self) -> Option<Hit> {
        match self.press {
            Some(Press::Screen { hit, .. }) => Some(hit),
            _ => None,
        }
    }
}
