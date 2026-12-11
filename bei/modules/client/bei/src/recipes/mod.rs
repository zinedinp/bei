//! Recipes as the recipe screen shows them: the client's recipe registry,
//! fuels, compostables, anvil and grindstone uses, and with the resource
//! categories ores, drops and trades.

pub mod brewing;
pub mod buttons;
pub mod category_view;
pub mod index;
pub mod info;
pub mod key;
pub mod layout;
pub mod order;
pub mod resources;
pub mod screen;
pub mod screen_view;
pub mod transfer;
pub mod uses;

use pumpkin_mod_client::registry;
use pumpkin_mod_client::stack::ItemStack;

pub use key::RecipeKey;

use crate::ingredient::Ingredient;

pub const CRAFTING: &str = "minecraft:crafting";

/// Whether the config's `hidden` recipes hold a recipe with `id`: by id, or
/// `namespace:*` for all of a mod's.
#[must_use]
pub fn hidden(id: Option<&str>, hidden: &[String]) -> bool {
    let Some(id) = id else {
        return false;
    };
    hidden.iter().any(|h| match h.strip_suffix(":*") {
        Some(namespace) => id.split_once(':').is_some_and(|(n, _)| n == namespace),
        None => h == id,
    })
}

/// One slot: the stacks it cycles through, and what is known about how many come out.
#[derive(Clone, Debug, Default)]
pub struct Slot {
    pub stacks: Vec<ItemStack>,
    /// The chance it is there at all, below 1.
    pub chance: Option<f32>,
    /// How many, as a range when it varies.
    pub amount: Option<(f32, f32)>,
    /// Extra tooltip lines, as translation keys.
    pub notes: Vec<String>,
    /// The tag the slot accepts (`minecraft:planks`), when the recipe names one.
    pub tag: Option<String>,
    /// The fluid it stands for (`minecraft:water`): drawn as the fluid when
    /// `stacks` is empty, else its bucket among `stacks` is drawn.
    pub fluid: Option<String>,
}

impl Slot {
    #[must_use]
    pub fn of(stacks: Vec<ItemStack>) -> Self {
        Self {
            stacks,
            ..Self::default()
        }
    }

    /// A slot of `fluid` alone.
    #[must_use]
    pub fn of_fluid(fluid: &str) -> Self {
        Self {
            fluid: Some(fluid.to_owned()),
            ..Self::default()
        }
    }

    /// Neither stacks nor a fluid.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.stacks.is_empty() && self.fluid.is_none()
    }

    /// The slot as drawn and looked up: its first stack, else its fluid.
    #[must_use]
    pub fn first(&self) -> Option<Ingredient> {
        match (self.stacks.first(), &self.fluid) {
            (Some(stack), _) => Some(Ingredient::Item(stack.clone())),
            (None, fluid) => fluid.clone().map(Ingredient::Fluid),
        }
    }

    #[must_use]
    pub fn has(&self, id: &str) -> bool {
        self.stacks.iter().any(|s| s.id == id)
    }
}

/// A value plotted over heights: an ore's blocks per chunk.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Graph {
    /// The y of `values[0]`.
    pub start: i32,
    pub values: Vec<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct Recipe {
    /// `minecraft:crafting`...; categories list these.
    pub recipe_type: String,
    pub id: Option<String>,
    /// A shaped recipe's `width * height`, row by row.
    pub inputs: Vec<Slot>,
    pub outputs: Vec<Slot>,
    pub shape: Option<(usize, usize)>,
    /// Numbers widgets show: `cooking_time` (ticks), `experience`, `level`...
    pub values: Vec<(String, f32)>,
    pub graph: Option<Graph>,
    /// The entity it is about (drops, trades).
    pub entity: Option<String>,
    /// The translation key naming the entity, when not the entity's own.
    pub entity_name: Option<String>,
    /// The server's recipe book id: only those are placed.
    pub book_id: Option<u32>,
    /// A recipe of the registry: it can go into a menu (as a ghost at least).
    pub placeable: bool,
    /// Text a `lines` widget shows, one line each (an information page).
    pub lines: Vec<String>,
}

impl Recipe {
    #[must_use]
    pub fn new(recipe_type: &str, inputs: Vec<Slot>, outputs: Vec<Slot>) -> Self {
        Self {
            recipe_type: recipe_type.to_owned(),
            inputs,
            outputs,
            ..Self::default()
        }
    }

    /// One of the registry's.
    #[must_use]
    pub fn of_registry(recipe: registry::Recipe) -> Self {
        let slots = |list: Vec<registry::RecipeSlot>| {
            list.into_iter()
                .map(|s| Slot {
                    stacks: s.stacks,
                    tag: s.tag,
                    fluid: s.fluid,
                    ..Slot::default()
                })
                .collect()
        };
        Self {
            recipe_type: recipe.recipe_type,
            id: recipe.id,
            inputs: slots(recipe.inputs),
            outputs: slots(recipe.outputs),
            shape: recipe
                .shape
                .and_then(|(w, h)| Some((usize::try_from(w).ok()?, usize::try_from(h).ok()?))),
            values: recipe.values,
            book_id: recipe.book_id,
            placeable: true,
            ..Self::default()
        }
    }

    #[must_use]
    pub fn value(&self, name: &str) -> Option<f32> {
        self.values.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }

    /// A crafting recipe without a shape.
    #[must_use]
    pub fn shapeless(&self) -> bool {
        self.recipe_type == CRAFTING && self.shape.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_by_id_or_namespace() {
        let hide = ["minecraft:stick".to_owned(), "create:*".to_owned()];
        assert!(hidden(Some("minecraft:stick"), &hide));
        assert!(!hidden(Some("minecraft:sticky_piston"), &hide));
        assert!(hidden(Some("create:crushing/ore"), &hide));
        assert!(!hidden(Some("created:x"), &hide));
        assert!(!hidden(None, &hide), "recipes without ids stay");
    }
}
