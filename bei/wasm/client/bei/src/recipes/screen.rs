//! The recipes of a stack (R) or its uses (U), one category at a time with
//! tabs on the left, catalysts on the right, and a history for Backspace
//! (JEI's `RecipesGui`): the state and where things are.

use pumpkin_mod_client::stack::ItemStack;

use super::index::RecipeIndex;
use crate::categories::Categories;
use crate::list::Arrow;
use crate::stacks::same;
use crate::units::{count, px};

/// Space around a recipe; the `+` button sits in it.
pub const PAD: f32 = 18.0;
pub const HEADER: f32 = 40.0;
pub const GAP: f32 = 8.0;
pub const TAB: (f32, f32) = (35.0, 27.0);
pub const ARROW: (f32, f32) = (12.0, 17.0);
pub const BUTTON: f32 = 12.0;

/// R or U.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Making,
    Using,
}

/// One category's recipes for the stack.
#[derive(Clone, Debug)]
pub struct Group {
    pub category: usize,
    pub width: f32,
    pub height: f32,
    /// Indices into the recipe index.
    pub recipes: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct View {
    pub stack: ItemStack,
    pub mode: Mode,
    pub groups: Vec<Group>,
    pub category: usize,
    pub page: usize,
}

impl View {
    /// What `mode` finds for `stack`, by category; a catalyst's uses start
    /// with all recipes of its categories. `None` when nothing is found.
    #[must_use]
    pub fn new(
        stack: &ItemStack,
        mode: Mode,
        index: &RecipeIndex,
        categories: &Categories,
    ) -> Option<Self> {
        let mut groups: Vec<Group> = Vec::new();
        let mut add = |category: usize, recipe: usize| {
            if let Some(group) = groups.iter_mut().find(|g| g.category == category) {
                if !group.recipes.contains(&recipe) {
                    group.recipes.push(recipe);
                }
            } else if let Some(c) = categories.get(category) {
                groups.push(Group {
                    category,
                    width: c.width,
                    height: c.height,
                    recipes: vec![recipe],
                });
            }
        };
        if mode == Mode::Using {
            for category in categories.catalyst_of(&stack.id) {
                for recipe_type in categories
                    .get(category)
                    .map_or_default(|c| c.recipe_types.as_slice())
                {
                    for recipe in index.of_type(recipe_type) {
                        add(category, recipe);
                    }
                }
            }
        }
        let found = match mode {
            Mode::Making => index.making(stack),
            Mode::Using => index.using(stack),
        };
        for recipe in found {
            if let Some(category) = index
                .get(recipe)
                .and_then(|r| categories.for_type(&r.recipe_type))
            {
                add(category, recipe);
            }
        }
        // Tabs in category order, as JEI sorts them.
        groups.sort_by_key(|g| g.category);
        (!groups.is_empty()).then(|| Self {
            stack: stack.clone(),
            mode,
            groups,
            category: 0,
            page: 0,
        })
    }

    #[must_use]
    pub fn group(&self) -> &Group {
        &self.groups[self.category.min(self.groups.len() - 1)]
    }
}

/// What a point of the screen is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// A page arrow; of the categories with `category`.
    Arrow {
        arrow: Arrow,
        category: bool,
    },
    Tab(usize),
    /// The `+` of the page's recipe.
    Button(usize),
    /// Anything else: an item there is shown.
    Other,
}

pub struct RecipesScreen {
    pub view: View,
    history: Vec<View>,
    /// `[x, y, w, h]` of the panel.
    pub rect: [f32; 4],
}

impl RecipesScreen {
    #[must_use]
    pub fn new(view: View, screen: (f32, f32)) -> Self {
        let mut this = Self {
            view,
            history: Vec::new(),
            rect: [0.0; 4],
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

    /// Places the panel on a `screen` sized GUI.
    pub fn layout(&mut self, (sw, sh): (f32, f32)) {
        let width = self
            .view
            .groups
            .iter()
            .map(|g| g.width)
            .fold(176.0 - 2.0 * PAD, f32::max)
            + 2.0 * PAD;
        let height = (sh - 24.0).clamp(120.0, 340.0);
        self.rect = [
            ((sw - width) / 2.0).floor(),
            ((sh - height) / 2.0).floor(),
            width,
            height,
        ];
    }

    #[must_use]
    pub fn per_page(&self) -> usize {
        let h = self.view.group().height;
        count((self.rect[3] - HEADER - 4.0 + GAP) / (h + GAP)).max(1)
    }

    #[must_use]
    pub fn pages(&self) -> usize {
        self.view
            .group()
            .recipes
            .len()
            .div_ceil(self.per_page())
            .max(1)
    }

    /// Next or previous page, or with `category` category.
    pub fn turn(&mut self, arrow: Arrow, category: bool) {
        let step = |at: usize, len: usize| match arrow {
            Arrow::Forward => (at + 1) % len.max(1),
            Arrow::Back => (at + len.max(1) - 1) % len.max(1),
        };
        if category {
            self.view.category = step(self.view.category, self.view.groups.len());
            self.view.page = 0;
        } else {
            self.view.page = step(self.view.page, self.pages());
        }
    }

    pub fn select(&mut self, tab: usize) {
        if tab < self.view.groups.len() {
            self.view.category = tab;
            self.view.page = 0;
        }
    }

    /// The recipes on the page: their place on it and their index.
    #[must_use]
    pub fn shown(&self) -> Vec<(usize, usize)> {
        let per_page = self.per_page();
        self.view
            .group()
            .recipes
            .iter()
            .skip(self.view.page * per_page)
            .take(per_page)
            .copied()
            .enumerate()
            .collect()
    }

    /// The top-left of the `i`th recipe on the page.
    #[must_use]
    pub fn recipe_at(&self, i: usize) -> (f32, f32) {
        let [x, y, w, _] = self.rect;
        let group = self.view.group();
        (
            x + ((w - group.width) / 2.0).floor(),
            y + HEADER + px(i) * (group.height + GAP),
        )
    }

    #[must_use]
    pub fn button_at(&self, i: usize) -> (f32, f32) {
        let (x, y) = self.recipe_at(i);
        let group = self.view.group();
        (x + group.width + 3.0, y + group.height - BUTTON)
    }

    /// Category back and forward, then page back and forward.
    #[must_use]
    pub fn arrows(&self) -> [((f32, f32), Arrow, bool); 4] {
        let [x, y, w, _] = self.rect;
        let (left, right) = (x + 6.0, x + w - 6.0 - ARROW.0);
        [
            ((left, y + 4.0), Arrow::Back, true),
            ((right, y + 4.0), Arrow::Forward, true),
            ((left, y + 21.0), Arrow::Back, false),
            ((right, y + 21.0), Arrow::Forward, false),
        ]
    }

    #[must_use]
    pub fn tab_at(&self, i: usize) -> (f32, f32) {
        let [x, y, ..] = self.rect;
        (x - 30.0, y + 3.0 + px(i) * TAB.1)
    }

    #[must_use]
    pub fn tabs_shown(&self) -> usize {
        count((self.rect[3] - 6.0) / TAB.1).min(self.view.groups.len())
    }

    #[must_use]
    pub fn catalyst_at(&self, i: usize) -> (f32, f32) {
        let [x, y, w, _] = self.rect;
        (x + w + 4.0, y + 4.0 + px(i) * 18.0)
    }

    /// What is at `(mx, my)`; `buttons` says which page recipes have a `+`.
    #[must_use]
    pub fn hit(&self, (mx, my): (f32, f32), buttons: &[bool]) -> Hit {
        let inside =
            |(x, y): (f32, f32), (w, h): (f32, f32)| mx >= x && mx < x + w && my >= y && my < y + h;
        for (at, arrow, category) in self.arrows() {
            if inside(at, ARROW) {
                return Hit::Arrow { arrow, category };
            }
        }
        for i in 0..self.tabs_shown() {
            if inside(self.tab_at(i), (TAB.0 - 5.0, TAB.1)) {
                return Hit::Tab(i);
            }
        }
        for (i, _) in buttons.iter().enumerate().filter(|(_, b)| **b) {
            if inside(self.button_at(i), (BUTTON, BUTTON)) {
                return Hit::Button(i);
            }
        }
        Hit::Other
    }
}

#[cfg(test)]
mod tests;
