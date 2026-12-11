//! Recipes by what they make (R) and what they use (U).

use std::collections::HashMap;

use pumpkin_mod_client::stack::ItemStack;

use super::{Recipe, RecipeKey, Slot};
use crate::stacks::same;

#[derive(Default)]
pub struct RecipeIndex {
    recipes: Vec<Recipe>,
    by_output: HashMap<String, Vec<usize>>,
    by_input: HashMap<String, Vec<usize>>,
    /// The same for the fluids slots stand for.
    fluid_outputs: HashMap<String, Vec<usize>>,
    fluid_inputs: HashMap<String, Vec<usize>>,
    /// The first input of every recipe of a type, for `render_only` slots.
    lists: HashMap<String, Slot>,
}

impl RecipeIndex {
    #[must_use]
    pub fn new(recipes: Vec<Recipe>) -> Self {
        let mut by_output: HashMap<String, Vec<usize>> = HashMap::new();
        let mut by_input: HashMap<String, Vec<usize>> = HashMap::new();
        let mut fluid_outputs: HashMap<String, Vec<usize>> = HashMap::new();
        let mut fluid_inputs: HashMap<String, Vec<usize>> = HashMap::new();
        let push = |map: &mut HashMap<String, Vec<usize>>, id: &str, i: usize| {
            let list = map.entry(id.to_owned()).or_default();
            if list.last() != Some(&i) {
                list.push(i);
            }
        };
        let add = |map: &mut HashMap<String, Vec<usize>>, slots: &[Slot], i: usize| {
            for stack in slots.iter().flat_map(|s| &s.stacks) {
                push(map, &stack.id, i);
            }
        };
        let fluids = |map: &mut HashMap<String, Vec<usize>>, slots: &[Slot], i: usize| {
            for fluid in slots.iter().filter_map(|s| s.fluid.as_deref()) {
                push(map, fluid, i);
            }
        };
        for (i, recipe) in recipes.iter().enumerate() {
            add(&mut by_output, &recipe.outputs, i);
            add(&mut by_input, &recipe.inputs, i);
            fluids(&mut fluid_outputs, &recipe.outputs, i);
            fluids(&mut fluid_inputs, &recipe.inputs, i);
        }
        Self {
            recipes,
            by_output,
            by_input,
            fluid_outputs,
            fluid_inputs,
            lists: HashMap::new(),
        }
    }

    /// Collects the slots `render_only` slots of `types` show: the first
    /// stack of the first input of each recipe of the type, in order.
    #[must_use]
    pub fn with_lists<'a>(mut self, types: impl IntoIterator<Item = &'a str>) -> Self {
        for recipe_type in types {
            if self.lists.contains_key(recipe_type) {
                continue;
            }
            let stacks = self
                .recipes
                .iter()
                .filter(|r| r.recipe_type == recipe_type)
                .filter_map(|r| r.inputs.first()?.stacks.first().cloned())
                .collect();
            self.lists.insert(recipe_type.to_owned(), Slot::of(stacks));
        }
        self
    }

    /// What a `render_only` slot of `recipe_type` shows.
    #[must_use]
    pub fn list(&self, recipe_type: &str) -> Option<&Slot> {
        self.lists.get(recipe_type).filter(|s| !s.is_empty())
    }

    #[must_use]
    pub fn get(&self, i: usize) -> Option<&Recipe> {
        self.recipes.get(i)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.recipes.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.recipes.is_empty()
    }

    /// The recipes that make `stack` (R).
    #[must_use]
    pub fn making(&self, stack: &ItemStack) -> Vec<usize> {
        self.find(&self.by_output, stack, |r| &r.outputs)
    }

    /// The recipes that use `stack` (U).
    #[must_use]
    pub fn using(&self, stack: &ItemStack) -> Vec<usize> {
        self.find(&self.by_input, stack, |r| &r.inputs)
    }

    /// The recipes that make fluid `id`.
    #[must_use]
    pub fn making_fluid(&self, id: &str) -> Vec<usize> {
        self.fluid_outputs.get(id).cloned().unwrap_or_default()
    }

    /// The recipes that use fluid `id`.
    #[must_use]
    pub fn using_fluid(&self, id: &str) -> Vec<usize> {
        self.fluid_inputs.get(id).cloned().unwrap_or_default()
    }

    /// The recipe `key` names.
    #[must_use]
    pub fn by_key(&self, key: &RecipeKey) -> Option<usize> {
        self.recipes.iter().position(|r| key.matches(r))
    }

    /// The recipes of `recipe_type`: a catalyst's uses list them all.
    pub fn of_type<'a>(&'a self, recipe_type: &'a str) -> impl Iterator<Item = usize> + 'a {
        self.recipes
            .iter()
            .enumerate()
            .filter(move |(_, r)| r.recipe_type == recipe_type)
            .map(|(i, _)| i)
    }

    /// By item; a stack with components keeps only the recipes with that
    /// exact stack, when any (a potion's own recipes).
    fn find(
        &self,
        map: &HashMap<String, Vec<usize>>,
        stack: &ItemStack,
        slots: impl Fn(&Recipe) -> &[Slot],
    ) -> Vec<usize> {
        let found: Vec<usize> = map.get(&stack.id).cloned().unwrap_or_default();
        if stack.components.is_empty() {
            return found;
        }
        let exact = |i: &usize| {
            slots(&self.recipes[*i])
                .iter()
                .flat_map(|s| &s.stacks)
                .any(|s| same(s, stack))
        };
        if found.iter().any(exact) {
            found.into_iter().filter(exact).collect()
        } else {
            found
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::stack;

    fn recipe(kind: &str, inputs: &[&[&str]], output: &str) -> Recipe {
        let slot = |ids: &[&str]| Slot::of(ids.iter().map(|id| stack(id, 1)).collect());
        Recipe::new(
            kind,
            inputs.iter().map(|ids| slot(ids)).collect(),
            vec![slot(&[output])],
        )
    }

    #[test]
    fn making_using_and_types() {
        let mut awkward = stack("potion", 1);
        awkward.components = vec![1];
        let mut brew = Recipe::new(
            "minecraft:brewing",
            vec![
                Slot::of(vec![stack("nether_wart", 1)]),
                Slot::of(vec![stack("potion", 1)]),
            ],
            vec![Slot::of(vec![awkward.clone()])],
        );
        brew.placeable = true;
        let index = RecipeIndex::new(vec![
            recipe(
                "minecraft:crafting",
                &[&["oak_planks", "birch_planks"][..]; 4],
                "crafting_table",
            ),
            recipe(
                "minecraft:crafting",
                &[&["oak_planks", "birch_planks"], &["oak_planks"]],
                "stick",
            ),
            recipe("minecraft:smelting", &[&["iron_ore"]], "iron_ingot"),
            brew,
        ]);
        assert_eq!(index.making(&stack("crafting_table", 1)), [0]);
        assert_eq!(
            index.using(&stack("birch_planks", 1)),
            [0, 1],
            "each recipe once"
        );
        assert_eq!(index.using(&stack("diamond", 1)), Vec::<usize>::new());
        assert_eq!(
            index.of_type("minecraft:crafting").collect::<Vec<_>>(),
            [0, 1]
        );
        let mut other = stack("potion", 1);
        other.components = vec![2];
        assert_eq!(index.making(&awkward), [3], "exact components");
        assert_eq!(
            index.making(&other),
            [3],
            "no exact match: every potion recipe"
        );
        assert_eq!(index.len(), 4);
    }

    #[test]
    fn fluids_find_their_recipes() {
        let mut water = Slot::of(vec![stack("water_bucket", 1)]);
        water.fluid = Some("minecraft:water".into());
        let index = RecipeIndex::new(vec![
            Recipe::new(
                "minecraft:crafting",
                vec![water.clone(), Slot::of(vec![stack("sand", 1)])],
                vec![Slot::of(vec![stack("clay_ball", 1)])],
            ),
            Recipe::new("bei:information", vec![water.clone()], vec![water]),
        ]);
        assert_eq!(index.using_fluid("minecraft:water"), [0, 1]);
        assert_eq!(index.making_fluid("minecraft:water"), [1]);
        assert_eq!(
            index.using(&stack("water_bucket", 1)),
            [0, 1],
            "the bucket too"
        );
        assert_eq!(index.making_fluid("minecraft:lava"), Vec::<usize>::new());
    }
}
