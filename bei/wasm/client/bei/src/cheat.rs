//! Cheat mode: a click on the list gives the item (JEI's `CommandUtil.giveStack`
//! without JEI on the server). In the creative menu it goes onto the mouse
//! (`GiveMode.MOUSE_PICKUP`); elsewhere in creative into the inventory
//! through creative slots (`sendCreativeInventoryActions`); else `/give`,
//! and that only when the server sent the player the command.

use pumpkin_mod_client::stack::ItemStack;

use crate::stacks::is_empty;

/// How the item is given.
#[derive(Clone, Debug)]
pub enum Give {
    /// Onto the mouse in the creative menu.
    Carry(ItemStack),
    /// Into this inventory-menu slot.
    CreativeSlot { slot: u32, stack: ItemStack },
    /// A command without its slash.
    Command(String),
}

/// What the player can do now.
pub struct Player<'a> {
    pub creative: bool,
    /// The creative menu is open.
    pub creative_menu: bool,
    pub has_give: bool,
    /// The 36 main slots, hotbar first.
    pub main: &'a [ItemStack],
}

/// `stack` with `count` of it.
fn sized(stack: &ItemStack, count: u32) -> ItemStack {
    let mut given = stack.clone();
    given.count = count;
    given
}

/// Giving `count` of `stack` (at most `max` to a slot); nothing when the
/// player may not have it. Deviation: what doesn't fit into the inventory
/// is lost, where JEI drops it (a creative slot of -1).
#[must_use]
pub fn give(stack: &ItemStack, count: u32, max: u32, player: &Player) -> Vec<Give> {
    let count = count.max(1);
    if player.creative && player.creative_menu {
        return vec![Give::Carry(sized(stack, count))];
    }
    if player.creative {
        return fill(stack, count, max, player.main);
    }
    // Components are not given along.
    if player.has_give {
        return vec![Give::Command(format!("give @s {} {count}", stack.id))];
    }
    Vec::new()
}

/// `sendCreativeInventoryActions`: onto stacks of the same item with room
/// and into the first empty slot, in inventory order (hotbar first); the
/// inventory menu puts the hotbar at 36.
fn fill(stack: &ItemStack, mut count: u32, max: u32, main: &[ItemStack]) -> Vec<Give> {
    let mut out = Vec::new();
    for (i, current) in main.iter().enumerate() {
        if count == 0 {
            break;
        }
        let put = if is_empty(current) {
            count
        } else if current.id == stack.id && current.count < max {
            (max - current.count).min(count)
        } else {
            continue;
        };
        let held = if is_empty(current) { 0 } else { current.count };
        let slot = if i < 9 { 36 + i } else { i };
        if let Ok(slot) = u32::try_from(slot) {
            out.push(Give::CreativeSlot {
                slot,
                stack: sized(stack, held + put),
            });
        }
        count -= put;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::stack;

    fn player(
        main: &[ItemStack],
        creative: bool,
        creative_menu: bool,
        has_give: bool,
    ) -> Player<'_> {
        Player {
            creative,
            creative_menu,
            has_give,
            main,
        }
    }

    #[test]
    fn mouse_creative_slots_or_the_command() {
        let stone = stack("stone", 1);
        let mut main = vec![stack("dirt", 1); 36];
        assert!(give(&stone, 64, 64, &player(&main, false, false, false)).is_empty());
        let given = give(&stone, 64, 64, &player(&main, false, false, true));
        let [Give::Command(command)] = given.as_slice() else {
            unreachable!("the command is allowed")
        };
        assert_eq!(command, "give @s minecraft:stone 64");
        assert!(
            give(&stone, 1, 64, &player(&main, true, false, false)).is_empty(),
            "nowhere to put it"
        );
        let carried = give(&stone, 16, 64, &player(&main, true, true, false));
        assert!(
            matches!(carried.as_slice(), [Give::Carry(s)] if s.count == 16),
            "onto the mouse"
        );
        main[12] = stack("air", 0);
        main[3] = stack("air", 0);
        let given = give(&stone, 64, 64, &player(&main, true, false, false));
        let [Give::CreativeSlot { slot, stack: given }] = given.as_slice() else {
            unreachable!("creative gives")
        };
        assert_eq!((*slot, given.count), (39, 64), "hotbar slot 3 first");
        main[3] = stack("dirt", 1);
        main[5] = stack("stone", 60);
        let given = give(&stone, 10, 64, &player(&main, true, false, false));
        let slots: Vec<(u32, u32)> = given
            .iter()
            .filter_map(|g| match g {
                Give::CreativeSlot { slot, stack } => Some((*slot, stack.count)),
                _ => None,
            })
            .collect();
        assert_eq!(
            slots,
            [(41, 64), (12, 6)],
            "fills the stack first, then a free slot"
        );
    }
}
