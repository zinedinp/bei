//! The recipes of a stack (R), its uses (U) or every recipe, one category
//! at a time with tabs above, catalysts on the left and a history for
//! Backspace (JEI's `RecipesGui` and `RecipeGuiLogic`): the state and
//! where things are.

mod hit;
mod view;

use std::cell::RefCell;
use std::ops::Range;

pub use hit::Hit;
pub use view::{Group, Mode, View};

use pumpkin_mod_client::stack::ItemStack;

use super::layout::{self, Grid, Rect, RecipeBox, Tabs};
use crate::list::Arrow;
use crate::stacks::same;
use crate::units::px;

/// The side buttons JEI sizes the page for: transfer and bookmark.
const SIDE_BUTTONS: usize = 2;

pub struct RecipesScreen {
    pub view: View,
    history: Vec<View>,
    size: (f32, f32),
    /// `RecipesGui.idealArea`: the header and the tabs hang on it.
    pub ideal: Rect,
    /// `RecipesGui.area`: the ideal area, widened for wide recipes.
    pub rect: Rect,
    pub grid: Grid,
    pub tabs: Tabs,
    /// The tab page shown (`RecipeGuiTabs.pageNumber`).
    pub tab_page: usize,
    /// The group's recipes in page order, sorted on first sight and kept
    /// until the category, view or menu changes (`LazyRecipeLayoutList`).
    order: RefCell<Option<Vec<usize>>>,
    /// What the player had when the screen was last drawn: clicks act on what shows.
    stock: RefCell<Vec<ItemStack>>,
}

impl RecipesScreen {
    #[must_use]
    pub fn new(view: View, screen: (f32, f32)) -> Self {
        let mut this = Self {
            view,
            history: Vec::new(),
            size: screen,
            ideal: [0.0; 4],
            rect: [0.0; 4],
            grid: Grid::default(),
            tabs: Tabs::new([0.0; 4], 1),
            tab_page: 0,
            order: RefCell::new(None),
            stock: RefCell::new(Vec::new()),
        };
        this.layout(screen);
        this
    }

    /// Shows `view`, keeping the current one for Backspace unless it is the same.
    pub fn show(&mut self, view: View, screen: (f32, f32)) {
        let same_view = self.view.mode == view.mode && same(&self.view.stack, &view.stack);
        let old = std::mem::replace(&mut self.view, view);
        if !same_view {
            self.history.push(old);
        }
        self.layout(screen);
    }

    /// Backspace: the view before; `false` when there is none.
    pub fn back(&mut self, screen: (f32, f32)) -> bool {
        let Some(view) = self.history.pop() else {
            return false;
        };
        self.view = view;
        self.layout(screen);
        true
    }

    /// `RecipesGui.updateSize` and `updateLayout` on a `screen` sized GUI;
    /// the page order is sorted again.
    pub fn layout(&mut self, screen: (f32, f32)) {
        self.size = screen;
        self.ideal = layout::ideal_area(screen);
        let header = layout::header(self.ideal);
        let available = layout::layouts_area(self.ideal, header);
        let recipe = self.recipe_box();
        let width = recipe.total_width(SIDE_BUTTONS);
        self.grid = Grid::calculate((available[2], available[3]), (width, recipe.bordered().1));
        self.rect = layout::fit_area(self.ideal, screen.0, width);
        self.tabs = Tabs::new(self.ideal, self.view.groups.len());
        self.tab_page = self.view.category / self.tabs.per_page;
        self.order.replace(None);
    }

    /// The shown category's recipe frame.
    #[must_use]
    pub fn recipe_box(&self) -> RecipeBox {
        let group = self.view.group();
        RecipeBox {
            width: group.width,
            height: group.height,
        }
    }

    #[must_use]
    pub const fn per_page(&self) -> usize {
        self.grid.per_page()
    }

    /// `IngredientLookupState.pageCount`.
    #[must_use]
    pub fn pages(&self) -> usize {
        let count = self.view.group().recipes.len();
        if count <= 1 {
            1
        } else {
            count.div_ceil(self.per_page().max(1))
        }
    }

    #[must_use]
    pub fn page(&self) -> usize {
        self.view.first / self.per_page().max(1)
    }

    /// More than one category (`RecipeGuiLogic.hasMultipleCategories`).
    #[must_use]
    pub fn has_categories(&self) -> bool {
        self.view.groups.len() > 1
    }

    /// `RecipeGuiLogic.hasMultiplePages`.
    #[must_use]
    pub fn has_pages(&self) -> bool {
        self.view.group().recipes.len() > self.per_page()
    }

    /// Next or previous page (`IngredientLookupState.nextPage`), or with
    /// `category` category (`nextRecipeCategory`); both wrap around.
    pub fn turn(&mut self, arrow: Arrow, category: bool) {
        if category {
            let len = self.view.groups.len().max(1);
            let to = match arrow {
                Arrow::Forward => (self.view.category + 1) % len,
                Arrow::Back => (self.view.category + len - 1) % len,
            };
            self.select(to);
            return;
        }
        let per_page = self.per_page().max(1);
        let start = self.view.first - self.view.first % per_page;
        self.view.first = match arrow {
            Arrow::Forward if start + per_page < self.view.group().recipes.len() => {
                start + per_page
            }
            Arrow::Forward => 0,
            Arrow::Back if start >= per_page => start - per_page,
            Arrow::Back => (self.pages() - 1) * per_page,
        };
    }

    /// Shows group `tab` (`IngredientLookupState.moveToRecipeCategoryIndex`).
    pub fn select(&mut self, tab: usize) {
        if tab < self.view.groups.len() && tab != self.view.category {
            self.view.category = tab;
            self.view.first = 0;
            self.layout(self.size);
        }
    }

    /// The tabs' page arrows (`RecipeGuiTabs.nextPage`), wrapping around.
    pub const fn turn_tabs(&mut self, arrow: Arrow) {
        let pages = self.tabs.pages;
        self.tab_page = match arrow {
            Arrow::Forward => (self.tab_page + 1) % pages,
            Arrow::Back => (self.tab_page + pages - 1) % pages,
        };
    }

    /// The groups whose tabs show.
    #[must_use]
    pub fn tabs_shown(&self) -> Range<usize> {
        let start = self.tab_page * self.tabs.per_page;
        start.min(self.view.groups.len())
            ..(start + self.tabs.per_page).min(self.view.groups.len())
    }

    /// Group `group`'s tab, when its page shows.
    #[must_use]
    pub fn tab_rect(&self, group: usize) -> Option<Rect> {
        let shown = self.tabs_shown();
        shown
            .contains(&group)
            .then(|| self.tabs.tab(group - shown.start))
    }

    /// The group's recipes in page order: sorted once [`Self::set_order`] ran.
    #[must_use]
    pub fn order(&self) -> Vec<usize> {
        self.order
            .borrow()
            .clone()
            .unwrap_or_else(|| self.view.group().recipes.clone())
    }

    #[must_use]
    pub fn is_sorted(&self) -> bool {
        self.order.borrow().is_some()
    }

    /// Keeps `order` as the page order until the category, view or menu changes.
    pub fn set_order(&self, order: Vec<usize>) {
        self.order.replace(Some(order));
    }

    /// Sorts the page order again on the next draw (a sort option changed).
    pub fn resort(&mut self) {
        self.order.replace(None);
        self.view.first = 0;
    }

    /// What the player had at the last draw.
    #[must_use]
    pub fn stock(&self) -> Vec<ItemStack> {
        self.stock.borrow().clone()
    }

    pub fn set_stock(&self, stock: &[ItemStack]) {
        self.stock.replace(stock.to_vec());
    }

    /// The recipes on the page: their place on it and their index.
    #[must_use]
    pub fn shown(&self) -> Vec<(usize, usize)> {
        self.order()
            .into_iter()
            .skip(self.page() * self.per_page())
            .take(self.per_page())
            .enumerate()
            .collect()
    }

    /// The corner of the `i`th recipe on the page, inside its border.
    #[must_use]
    pub fn recipe_at(&self, i: usize) -> (f32, f32) {
        let header = layout::header(self.ideal);
        let area = layout::layouts_area(self.rect, header);
        let recipe = self.recipe_box();
        let (x, y) = self.grid.recipe_at(i, area, recipe, recipe.total_width(SIDE_BUTTONS));
        (x + layout::RECIPE_BORDER, y + layout::RECIPE_BORDER)
    }

    /// The category arrows, then the page arrows, back first.
    #[must_use]
    pub fn arrows(&self) -> [Rect; 4] {
        layout::arrows(self.ideal)
    }

    /// The title's area.
    #[must_use]
    pub fn title(&self) -> Rect {
        layout::title_area(self.ideal)
    }

    /// The catalysts' tab and rows for `count` catalysts.
    #[must_use]
    pub fn catalysts(&self, count: usize) -> Option<(Rect, usize)> {
        layout::catalysts(count, self.rect)
    }

    /// The sort options' tab.
    #[must_use]
    pub fn options(&self) -> Rect {
        layout::options(self.rect)
    }

    /// `RecipesGui.isMouseOver`: the window, its tabs, catalysts or options.
    #[must_use]
    pub fn contains(&self, at: (f32, f32), catalysts: usize) -> bool {
        let tabs = self.tabs_shown();
        let row = [
            self.tabs.x,
            self.tabs.y,
            px(tabs.end - tabs.start) * layout::TAB,
            layout::TAB,
        ];
        let navigation = self.tabs.pages > 1 && layout::contains(self.tabs.navigation, at);
        [Some(self.rect), Some(row), Some(self.options())]
            .into_iter()
            .chain([self.catalysts(catalysts).map(|(r, _)| r)])
            .flatten()
            .any(|r| layout::contains(r, at))
            || navigation
    }
}

#[cfg(test)]
mod tests;
