//! What the list, the recipe slots and lookups hold: an item stack or a
//! fluid (JEI's typed ingredients, `VanillaTypes.ITEM_STACK` and fluids).

use pumpkin_mod_client::panel::{FluidOp, ItemOp, Op};
use pumpkin_mod_client::stack::ItemStack;

use crate::stacks::{same, split_id};

#[derive(Clone, Debug)]
pub enum Ingredient {
    Item(ItemStack),
    /// A fluid by id (`minecraft:water`).
    Fluid(String),
}

impl Ingredient {
    /// `namespace:path` of the item or fluid.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Self::Item(stack) => &stack.id,
            Self::Fluid(id) => id,
        }
    }

    /// The namespace of its id: the mod it comes from.
    #[must_use]
    pub fn namespace(&self) -> &str {
        split_id(self.id()).0
    }

    #[must_use]
    pub const fn stack(&self) -> Option<&ItemStack> {
        match self {
            Self::Item(stack) => Some(stack),
            Self::Fluid(_) => None,
        }
    }

    /// The same item (components count, the count doesn't) or fluid.
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Item(a), Self::Item(b)) => same(a, b),
            (Self::Fluid(a), Self::Fluid(b)) => a == b,
            _ => false,
        }
    }

    /// Drawn at `(x, y)` with a tooltip and `extra` lines under it; an item
    /// with its count and durability when `decorations`.
    #[must_use]
    pub fn op(self, (x, y): (f32, f32), decorations: bool, extra: Vec<String>) -> Op {
        match self {
            Self::Item(stack) => Op::Item(ItemOp {
                stack,
                x,
                y,
                decorations,
                tooltip: true,
                extra,
            }),
            Self::Fluid(fluid) => Op::Fluid(FluidOp {
                fluid,
                x,
                y,
                tooltip: true,
                extra,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::stack;

    #[test]
    fn items_and_fluids_draw_and_compare() {
        let water = Ingredient::Fluid("minecraft:water".into());
        let bucket = Ingredient::Item(stack("water_bucket", 3));
        assert_eq!(water.namespace(), "minecraft");
        assert!(!water.same(&bucket) && water.same(&water.clone()));
        assert!(bucket.same(&Ingredient::Item(stack("water_bucket", 1))));
        assert!(water.stack().is_none());
        assert!(
            matches!(water.op((1.0, 2.0), true, vec!["x".into()]), Op::Fluid(f) if f.fluid == "minecraft:water" && f.extra.len() == 1)
        );
        assert!(matches!(bucket.op((0.0, 0.0), false, Vec::new()), Op::Item(i) if !i.decorations));
    }
}
