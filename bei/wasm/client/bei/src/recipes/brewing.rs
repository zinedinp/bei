//! How many brews a potion is from a water bottle (JEI's `BrewingRecipeUtil`),
//! kept as each brewing recipe's `brewing_steps` value.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};

use pumpkin_mod_client::stack::ItemStack;

use super::Recipe;

pub const BREWING: &str = "minecraft:brewing";
/// The value the brewing category's "Steps" text shows.
pub const STEPS: &str = "brewing_steps";
const POTION: &str = "minecraft:potion";

/// A potion as JEI's `UidContext.Recipe` tells them apart: item and components.
type Uid<'a> = (&'a str, &'a [u8]);

fn uid(stack: &ItemStack) -> Uid<'_> {
    (stack.id.as_str(), stack.components.as_slice())
}

/// Sets `brewing_steps` on every brewing recipe whose output a water bottle
/// leads to (`BrewingRecipeUtil.getBrewingSteps`): the fewest brews from it.
/// Brewing recipes take `[ingredient, potions...]`; the rest show "?".
///
/// Deviation: components are opaque to modules, so the water bottle is
/// found as a plain potion that brewing recipes take and none makes.
pub fn add_steps(recipes: &mut [Recipe]) {
    let steps = {
        let brewing = recipes.iter().filter(|r| r.recipe_type == BREWING);
        let mut next: HashMap<Uid, Vec<Uid>> = HashMap::new();
        let mut made: Vec<Uid> = Vec::new();
        for recipe in brewing {
            let Some(output) = recipe.outputs.first().and_then(|s| s.stacks.first()) else {
                continue;
            };
            made.push(uid(output));
            for input in recipe.inputs.iter().skip(1).flat_map(|s| &s.stacks) {
                next.entry(uid(input)).or_default().push(uid(output));
            }
        }
        let mut steps: HashMap<Uid, usize> = next
            .keys()
            .filter(|&&(id, _)| id == POTION)
            .filter(|potion| !made.contains(potion))
            .map(|&water| (water, 0))
            .collect();
        let mut queue: VecDeque<Uid> = steps.keys().copied().collect();
        while let Some(potion) = queue.pop_front() {
            let step = steps.get(&potion).copied().unwrap_or_default() + 1;
            for &brewed in next.get(&potion).map_or_default(Vec::as_slice) {
                if let Entry::Vacant(free) = steps.entry(brewed) {
                    free.insert(step);
                    queue.push_back(brewed);
                }
            }
        }
        recipes
            .iter()
            .map(|r| {
                let output = r.outputs.first().and_then(|s| s.stacks.first());
                (r.recipe_type == BREWING)
                    .then(|| output.and_then(|o| steps.get(&uid(o)).copied()))
                    .flatten()
            })
            .collect::<Vec<_>>()
    };
    for (recipe, steps) in recipes.iter_mut().zip(steps) {
        if let Some(steps) = steps {
            recipe.values.retain(|(name, _)| name != STEPS);
            recipe
                .values
                .push((STEPS.to_owned(), crate::units::px(steps)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipes::Slot;
    use crate::stacks::stack;

    fn potion(item: &str, kind: u8) -> ItemStack {
        let mut s = stack(item, 1);
        s.components = vec![kind];
        s
    }

    fn brew(ingredient: &str, from: ItemStack, to: ItemStack) -> Recipe {
        Recipe::new(
            BREWING,
            vec![Slot::of(vec![stack(ingredient, 1)]), Slot::of(vec![from])],
            vec![Slot::of(vec![to])],
        )
    }

    #[test]
    fn steps_count_brews_from_water() {
        let (water, awkward, speed, long) = (0, 1, 2, 3);
        let mut recipes = vec![
            brew("sugar", potion("potion", awkward), potion("potion", speed)),
            brew(
                "nether_wart",
                potion("potion", water),
                potion("potion", awkward),
            ),
            brew("redstone", potion("potion", speed), potion("potion", long)),
            brew(
                "gunpowder",
                potion("potion", long),
                potion("splash_potion", long),
            ),
            // A loop back to awkward doesn't shorten anything.
            brew(
                "glowstone",
                potion("potion", long),
                potion("potion", awkward),
            ),
            // From a potion nothing makes but which isn't plain: no steps.
            brew(
                "sugar",
                potion("lingering_potion", 9),
                potion("lingering_potion", 8),
            ),
            Recipe::new("minecraft:crafting", Vec::new(), Vec::new()),
        ];
        add_steps(&mut recipes);
        let steps: Vec<Option<f32>> = recipes.iter().map(|r| r.value(STEPS)).collect();
        assert_eq!(
            steps,
            [
                Some(2.0),
                Some(1.0),
                Some(3.0),
                Some(4.0),
                Some(1.0),
                None,
                None
            ]
        );
    }
}
