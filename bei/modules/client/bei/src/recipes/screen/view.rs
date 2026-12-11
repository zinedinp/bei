//! What the screen shows: a stack's recipes or uses, or every recipe, by
//! category (JEI's `IngredientLookupState`).

use pumpkin_mod_client::stack::ItemStack;

use crate::categories::Categories;
use crate::recipes::index::RecipeIndex;
use crate::stacks::{same, stack};

/// R, U, every recipe (a click on the title, `RecipeGuiLogic.showAllRecipes`),
/// one recipe (a recipe bookmark, `RecipeGuiLogic.showRecipes`) or every
/// recipe of some categories (a catalyst or a menu's click area,
/// `IRecipesGui.showTypes`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Making,
    Using,
    All,
    /// The recipe at this index.
    Recipe(usize),
    Categories,
}

/// One category's recipes.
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
    /// The fluid looked up instead of `stack`.
    pub fluid: Option<String>,
    pub mode: Mode,
    pub groups: Vec<Group>,
    /// The shown group.
    pub category: usize,
    /// The page's first recipe (`ILookupState.getRecipeIndex`).
    pub first: usize,
}

/// Adds `recipe` to `category`'s group.
fn add(groups: &mut Vec<Group>, categories: &Categories, category: usize, recipe: usize) {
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
        let whole: Vec<usize> = if mode == Mode::Using {
            categories.catalyst_of(&stack.id).collect()
        } else {
            Vec::new()
        };
        let found = match mode {
            Mode::Making => index.making(stack),
            Mode::Using => index.using(stack),
            Mode::All => (0..index.len()).collect(),
            Mode::Recipe(recipe) => vec![recipe],
            Mode::Categories => Vec::new(),
        };
        Self::build(
            (stack.clone(), None, mode),
            &whole,
            found,
            index,
            categories,
        )
    }

    /// The recipes that make (R) or use (U) fluid `fluid`.
    #[must_use]
    pub fn of_fluid(
        fluid: &str,
        mode: Mode,
        index: &RecipeIndex,
        categories: &Categories,
    ) -> Option<Self> {
        let found = match mode {
            Mode::Making => index.making_fluid(fluid),
            Mode::Using => index.using_fluid(fluid),
            _ => return None,
        };
        let focus = (stack("air", 0), Some(fluid.to_owned()), mode);
        Self::build(focus, &[], found, index, categories)
    }

    /// Every recipe of `shown` categories (`IRecipesGui.showTypes`).
    #[must_use]
    pub fn of_categories(
        shown: &[usize],
        index: &RecipeIndex,
        categories: &Categories,
    ) -> Option<Self> {
        let focus = (stack("air", 0), None, Mode::Categories);
        Self::build(focus, shown, Vec::new(), index, categories)
    }

    /// Groups every recipe of `whole` categories, then `found` by category.
    fn build(
        (stack, fluid, mode): (ItemStack, Option<String>, Mode),
        whole: &[usize],
        found: Vec<usize>,
        index: &RecipeIndex,
        categories: &Categories,
    ) -> Option<Self> {
        let mut groups: Vec<Group> = Vec::new();
        for &category in whole {
            for recipe_type in categories
                .get(category)
                .map_or_default(|c| c.recipe_types.as_slice())
            {
                for recipe in index.of_type(recipe_type) {
                    add(&mut groups, categories, category, recipe);
                }
            }
        }
        for recipe in found {
            if let Some(category) = index
                .get(recipe)
                .and_then(|r| categories.for_type(&r.recipe_type))
            {
                add(&mut groups, categories, category, recipe);
            }
        }
        // Tabs in category order, as JEI registers them.
        groups.sort_by_key(|g| g.category);
        (!groups.is_empty()).then_some(Self {
            stack,
            fluid,
            mode,
            groups,
            category: 0,
            first: 0,
        })
    }

    /// The same lookup: Backspace doesn't go back to it.
    #[must_use]
    pub fn same_as(&self, other: &Self) -> bool {
        let categories = |v: &Self| v.groups.iter().map(|g| g.category).collect::<Vec<_>>();
        self.mode == other.mode
            && same(&self.stack, &other.stack)
            && self.fluid == other.fluid
            && (self.mode != Mode::Categories || categories(self) == categories(other))
    }

    /// Every category's recipes (`RecipeGuiLogic.showAllRecipes`).
    #[must_use]
    pub fn all(index: &RecipeIndex, categories: &Categories) -> Option<Self> {
        Self::new(&stack("air", 0), Mode::All, index, categories)
    }

    /// `RecipeSortUtil.sortRecipeCategories`: the categories the open menu
    /// makes first, the first one shown.
    pub fn prefer(&mut self, makes: impl Fn(usize) -> bool) {
        self.groups.sort_by_key(|g| !makes(g.category));
        self.category = 0;
        self.first = 0;
    }

    /// Shows `category`'s group when there is one; `false` when there isn't.
    pub fn focus(&mut self, category: usize) -> bool {
        let Some(i) = self.groups.iter().position(|g| g.category == category) else {
            return false;
        };
        if i != self.category {
            self.category = i;
            self.first = 0;
        }
        true
    }

    #[must_use]
    pub fn group(&self) -> &Group {
        &self.groups[self.category.min(self.groups.len() - 1)]
    }
}
