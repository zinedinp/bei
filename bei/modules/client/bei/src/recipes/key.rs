//! What names a recipe across sessions, for recipe bookmarks and the lookup
//! history (JEI's `IRecipeCategory.getIdentifier` with the recipe type).

use serde::{Deserialize, Serialize};

use super::{Recipe, Slot};
use crate::stacks::Stored;

/// A recipe's type, id and stacks.
///
/// Deviation: JEI names a recipe by its id alone. Ores, drops and trades
/// share ids (a trade's is its profession) and brewing has none, so the
/// first stack of every slot (`stacks`) has to match as well.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeKey {
    #[serde(rename = "type")]
    pub recipe_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default)]
    pub stacks: String,
}

/// The first stack of each slot, `id` or `id#components`, joined by `,`;
/// `fluid:id` for a slot of a fluid alone.
fn slots(slots: &[Slot]) -> String {
    let first = slots.iter().map(|s| match (s.stacks.first(), &s.fluid) {
        (Some(stack), _) => {
            let stored = Stored::of(stack);
            if stored.components.is_empty() {
                stored.id
            } else {
                format!("{}#{}", stored.id, stored.components)
            }
        }
        (None, Some(fluid)) => format!("fluid:{fluid}"),
        (None, None) => String::new(),
    });
    first.collect::<Vec<_>>().join(",")
}

/// `inputs>outputs`, with `@entity` when the recipe has one.
fn signature(recipe: &Recipe) -> String {
    let mut out = format!("{}>{}", slots(&recipe.inputs), slots(&recipe.outputs));
    if let Some(entity) = &recipe.entity {
        out.push('@');
        out.push_str(entity);
    }
    out
}

impl RecipeKey {
    #[must_use]
    pub fn of(recipe: &Recipe) -> Self {
        Self {
            recipe_type: recipe.recipe_type.clone(),
            id: recipe.id.clone(),
            stacks: signature(recipe),
        }
    }

    /// Whether `recipe` is the one named; the stacks are compared last.
    #[must_use]
    pub fn matches(&self, recipe: &Recipe) -> bool {
        self.recipe_type == recipe.recipe_type
            && self.id == recipe.id
            && self.stacks == signature(recipe)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::stack;

    #[test]
    fn keys_name_one_recipe() {
        let mut potion = stack("potion", 1);
        potion.components = vec![0xAB];
        let brew = Recipe::new(
            "minecraft:brewing",
            vec![
                Slot::of(vec![stack("nether_wart", 1)]),
                Slot::of(vec![potion]),
            ],
            vec![Slot::of(vec![stack("potion", 1)])],
        );
        let key = RecipeKey::of(&brew);
        assert_eq!(
            key.stacks,
            "minecraft:nether_wart,minecraft:potion#ab>minecraft:potion"
        );
        assert!(key.matches(&brew));
        let mut trade = brew.clone();
        trade.entity = Some("minecraft:villager".into());
        assert!(!key.matches(&trade), "the entity counts");
        let mut other = brew;
        other.id = Some("x".into());
        assert!(!key.matches(&other), "the id counts");
        let json = serde_json::to_string(&key).unwrap_or_default();
        assert!(
            json.contains("\"type\"") && !json.contains("\"id\""),
            "{json}"
        );
    }
}
