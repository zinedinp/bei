//! The recipe screen's `+` button: putting a recipe into the open menu.
//! Only the vanilla way: `PlaceRecipe` for a recipe the server put in its
//! recipe book; any other recipe shows as a ghost, never clicked in.

use std::collections::HashMap;

use pumpkin_mod_client::actions::GhostSlot;
use pumpkin_mod_client::stack::ItemStack;

use super::Recipe;
use crate::layouts::{CraftingLayout, place_in_grid};
use crate::stacks::is_empty;

/// The player's own menu.
const INVENTORY: &str = "minecraft:inventory";

/// What the button does.
#[derive(Clone, Debug)]
pub enum Transfer {
    /// `PlaceRecipe` for the book entry.
    Place { container: u32, recipe: u32 },
    /// Only the ghost: the server didn't send the recipe.
    Ghost {
        container: u32,
        slots: Vec<GhostSlot>,
    },
    /// Shown but off: too large for the inventory's 2x2 grid
    /// (`PlayerRecipeTransferHandler`'s user-facing error).
    TooLarge,
    /// The open menu doesn't make it, or its grid is too small.
    NotHere,
    /// Nothing to place (ores, drops, trades).
    Never,
}

impl Transfer {
    /// The button's choice for `recipe` in a menu with `layout`.
    #[must_use]
    pub fn decide(recipe: &Recipe, layout: Option<&CraftingLayout>, container: u32) -> Self {
        if !recipe.placeable {
            return Self::Never;
        }
        let Some(layout) = layout.filter(|l| l.makes(&recipe.recipe_type)) else {
            return Self::NotHere;
        };
        let filled = recipe.inputs.iter().filter(|s| !s.is_empty()).count();
        let fits = match (layout.grid, recipe.shape) {
            (Some((w, h)), Some((rw, rh))) => rw <= w && rh <= h,
            (Some((w, h)), None) => filled <= w * h,
            (None, _) => recipe.inputs.len() <= layout.inputs.len(),
        };
        if !fits {
            return if layout.menu == INVENTORY {
                Self::TooLarge
            } else {
                Self::NotHere
            };
        }
        match recipe.book_id {
            Some(id) => Self::Place {
                container,
                recipe: id,
            },
            None => Self::Ghost {
                container,
                slots: ghost_slots(recipe, layout),
            },
        }
    }

    /// Whether the button shows.
    #[must_use]
    pub const fn shown(&self) -> bool {
        matches!(
            self,
            Self::Place { .. } | Self::Ghost { .. } | Self::TooLarge
        )
    }
}

/// The menu slots `recipe`'s inputs go to, as vanilla's recipe book places
/// them: a shaped recipe by `PlaceRecipeHelper` in the grid, a shapeless
/// one row by row, loose inputs in order. Empty inputs are left out.
#[must_use]
pub fn ghost_slots(recipe: &Recipe, layout: &CraftingLayout) -> Vec<GhostSlot> {
    let cells: Vec<usize> = match (layout.grid, recipe.shape) {
        (Some(grid), Some(shape)) => place_in_grid(grid, shape, recipe.inputs.len()),
        (Some(grid), None) => place_in_grid(grid, grid, recipe.inputs.len()),
        (None, _) => (0..recipe.inputs.len()).collect(),
    };
    recipe
        .inputs
        .iter()
        .zip(cells)
        .filter(|(slot, _)| !slot.is_empty())
        .filter_map(|(slot, cell)| {
            Some(GhostSlot {
                slot: *layout.inputs.get(cell)?,
                stacks: slot.stacks.clone(),
            })
        })
        .collect()
}

/// The inputs `stock` can't fill, one item per input (`StackedItemContents.canCraft`
/// without its search for the best assignment: an input takes the first stack it accepts).
/// Vanilla skips damaged, enchanted and renamed stacks (`isUsableForCrafting`); components
/// are opaque here, so a stack with any components only fills an input asking for exactly them.
#[must_use]
pub fn missing(recipe: &Recipe, stock: &[ItemStack]) -> Vec<usize> {
    let mut counts: HashMap<(&str, &[u8]), u32> = HashMap::new();
    for stack in stock.iter().filter(|s| !is_empty(s)) {
        *counts
            .entry((stack.id.as_str(), stack.components.as_slice()))
            .or_default() += stack.count;
    }
    let mut out = Vec::new();
    for (i, slot) in recipe
        .inputs
        .iter()
        .enumerate()
        .filter(|(_, s)| !s.is_empty())
    {
        let taken = slot.stacks.iter().find_map(|s| {
            let count = counts
                .get_mut(&(s.id.as_str(), s.components.as_slice()))
                .filter(|c| **c > 0)?;
            *count -= 1;
            Some(())
        });
        if taken.is_none() {
            out.push(i);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipes::Slot;
    use crate::stacks::stack;

    fn layout(json: &str) -> CraftingLayout {
        CraftingLayout::parse("bei", "bei:x", json).unwrap_or_else(|e| unreachable!("{e}"))
    }

    fn crafting() -> CraftingLayout {
        layout(
            r#"{"menu": "crafting", "grid": {"width": 3, "height": 3, "first_slot": 1}, "result": 0, "inventory": {"first_slot": 10}, "recipe_types": ["crafting"]}"#,
        )
    }

    fn inventory() -> CraftingLayout {
        layout(
            r#"{"menu": "inventory", "grid": {"width": 2, "height": 2, "first_slot": 1}, "result": 0, "inventory": {"first_slot": 9}, "recipe_types": ["crafting"]}"#,
        )
    }

    fn shaped(w: usize, h: usize, id: &str) -> Recipe {
        let mut recipe = Recipe::new(
            "minecraft:crafting",
            (0..w * h).map(|_| Slot::of(vec![stack(id, 1)])).collect(),
            vec![Slot::of(vec![stack("x", 1)])],
        );
        recipe.shape = Some((w, h));
        recipe.placeable = true;
        recipe
    }

    #[test]
    fn known_recipes_place_others_ghost() {
        let furnace = layout(
            r#"{"menu": "furnace", "grid": {"width": 1, "height": 1, "first_slot": 0}, "result": 2, "inventory": {"first_slot": 3}, "recipe_types": ["smelting"]}"#,
        );
        let mut table = shaped(2, 2, "oak_planks");
        assert!(matches!(
            Transfer::decide(&table, Some(&crafting()), 3),
            Transfer::Ghost { container: 3, .. }
        ));
        table.book_id = Some(12);
        assert!(matches!(
            Transfer::decide(&table, Some(&crafting()), 3),
            Transfer::Place {
                container: 3,
                recipe: 12
            }
        ));
        assert!(matches!(
            Transfer::decide(&table, Some(&furnace), 3),
            Transfer::NotHere
        ));
        assert!(matches!(
            Transfer::decide(&table, None, 3),
            Transfer::NotHere
        ));
        assert!(
            matches!(
                Transfer::decide(&shaped(3, 3, "planks"), Some(&inventory()), 0),
                Transfer::TooLarge
            ),
            "3x3 doesn't fit 2x2"
        );
        assert!(Transfer::TooLarge.shown());
        table.placeable = false;
        assert!(matches!(
            Transfer::decide(&table, Some(&crafting()), 3),
            Transfer::Never
        ));
        assert!(!Transfer::NotHere.shown());
    }

    #[test]
    fn ghosts_sit_where_vanilla_places_them() {
        let slots = |recipe: &Recipe, layout: &CraftingLayout| {
            ghost_slots(recipe, layout)
                .iter()
                .map(|g| g.slot)
                .collect::<Vec<_>>()
        };
        // A torch (1x2) takes the middle column of the table, the left one of the 2x2 grid.
        assert_eq!(slots(&shaped(1, 2, "coal"), &crafting()), [2, 5]);
        assert_eq!(slots(&shaped(1, 2, "coal"), &inventory()), [1, 3]);
        let mut gappy = shaped(3, 1, "stick");
        gappy.inputs[1] = Slot::default();
        assert_eq!(
            slots(&gappy, &crafting()),
            [4, 6],
            "empty inputs stay empty"
        );
        let mut shapeless = shaped(1, 1, "dye");
        shapeless.inputs.push(Slot::of(vec![stack("wool", 1)]));
        shapeless.shape = None;
        assert_eq!(slots(&shapeless, &crafting()), [1, 2]);
        let brewing = layout(
            r#"{"menu": "brewing_stand", "inputs": [3, 0, 1, 2], "inventory": {"first_slot": 5}, "recipe_types": ["brewing"]}"#,
        );
        let mut brew = Recipe::new(
            "minecraft:brewing",
            vec![
                Slot::of(vec![stack("nether_wart", 1)]),
                Slot::of(vec![stack("potion", 1)]),
            ],
            Vec::new(),
        );
        brew.placeable = true;
        assert_eq!(slots(&brew, &brewing), [3, 0]);
        let Transfer::Ghost { slots: ghost, .. } = Transfer::decide(&brew, Some(&brewing), 7)
        else {
            unreachable!("brewing has no book entry")
        };
        assert_eq!(ghost[0].stacks[0].id, "minecraft:nether_wart");
    }

    #[test]
    fn missing_inputs() {
        let mut recipe = shaped(2, 2, "oak_planks");
        recipe.inputs[3] = Slot::of(vec![stack("oak_planks", 1), stack("birch_planks", 1)]);
        assert_eq!(missing(&recipe, &[stack("oak_planks", 3)]), [3]);
        assert_eq!(
            missing(&recipe, &[stack("oak_planks", 3), stack("birch_planks", 4)]),
            Vec::<usize>::new()
        );
        assert_eq!(missing(&recipe, &[stack("air", 0)]).len(), 4);
        let mut renamed = stack("oak_planks", 64);
        renamed.components = vec![5];
        assert_eq!(
            missing(&recipe, &[renamed]).len(),
            4,
            "not a plain ingredient"
        );
    }
}
