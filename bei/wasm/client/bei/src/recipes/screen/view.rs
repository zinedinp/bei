//! What the screen shows: a stack's recipes or uses, or every recipe, by
//! category (JEI's `IngredientLookupState`).

use pumpkin_mod_client::stack::ItemStack;

use crate::categories::Categories;
use crate::recipes::index::RecipeIndex;
use crate::stacks::stack;

/// R, U, every recipe (a click on the title, `RecipeGuiLogic.showAllRecipes`)
/// or one recipe (a recipe bookmark, `RecipeGuiLogic.showRecipes`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Making,
    Using,
    All,
    /// The recipe at this index.
    Recipe(usize),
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
        let mut groups: Vec<Group> = Vec::new();
        if mode == Mode::Using {
            for category in categories.catalyst_of(&stack.id) {
                for recipe_type in categories
                    .get(category)
                    .map_or_default(|c| c.recipe_types.as_slice())
                {
                    for recipe in index.of_type(recipe_type) {
                        add(&mut groups, categories, category, recipe);
                    }
                }
            }
        }
        let found = match mode {
            Mode::Making => index.making(stack),
            Mode::Using => index.using(stack),
            Mode::All => (0..index.len()).collect(),
            Mode::Recipe(recipe) => vec![recipe],
        };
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
        (!groups.is_empty()).then(|| Self {
            stack: stack.clone(),
            mode,
            groups,
            category: 0,
            first: 0,
        })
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
