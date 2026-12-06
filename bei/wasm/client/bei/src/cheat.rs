//! Cheat mode: a click on the list gives the item. In creative through the
//! creative slots (`SetCreativeModeSlot`), else `/give`, and that only when
//! the server sent the player the command.

use pumpkin_mod_client::stack::ItemStack;

use crate::stacks::is_empty;

/// How the item is given.
#[derive(Clone, Debug)]
pub enum Give {
    /// Into this inventory-menu slot.
    CreativeSlot { slot: u32, stack: ItemStack },
    /// A command without its slash.
    Command(String),
}

/// What the player can do now.
pub struct Player<'a> {
    pub creative: bool,
    pub has_give: bool,
    /// The 36 main slots, hotbar first.
    pub main: &'a [ItemStack],
}

/// Giving `stack`, `count` of it; `None` when the player may not have it
/// or the inventory is full.
#[must_use]
pub fn give(stack: &ItemStack, count: u32, player: &Player) -> Option<Give> {
    if player.creative {
        // The hotbar first, then the rows (`Inventory.getFreeSlot`);
        // the inventory menu puts the hotbar at 36.
        let free = player.main.iter().position(is_empty)?;
        let slot = if free < 9 { 36 + free } else { free };
        let mut given = stack.clone();
        given.count = count.max(1);
        return Some(Give::CreativeSlot {
            slot: u32::try_from(slot).ok()?,
            stack: given,
        });
    }
    // Components are not given along.
    player
        .has_give
        .then(|| Give::Command(format!("give @s {} {}", stack.id, count.max(1))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stacks::stack;

    #[test]
    fn creative_slots_or_the_command() {
        let stone = stack("stone", 1);
        let mut main = vec![stack("dirt", 1); 36];
        let survival = Player {
            creative: false,
            has_give: false,
            main: &main,
        };
        assert!(give(&stone, 64, &survival).is_none());
        let allowed = Player {
            creative: false,
            has_give: true,
            main: &main,
        };
        let Some(Give::Command(command)) = give(&stone, 64, &allowed) else {
            unreachable!("the command is allowed")
        };
        assert_eq!(command, "give @s minecraft:stone 64");
        let full = Player {
            creative: true,
            has_give: false,
            main: &main,
        };
        assert!(give(&stone, 1, &full).is_none(), "nowhere to put it");
        main[12] = stack("air", 0);
        main[3] = stack("air", 0);
        let creative = Player {
            creative: true,
            has_give: false,
            main: &main,
        };
        let Some(Give::CreativeSlot { slot, stack: given }) = give(&stone, 64, &creative) else {
            unreachable!("creative gives")
        };
        assert_eq!((slot, given.count), (39, 64), "hotbar slot 3 first");
        main[3] = stack("dirt", 1);
        let rows = Player {
            creative: true,
            has_give: false,
            main: &main,
        };
        assert!(matches!(
            give(&stone, 1, &rows),
            Some(Give::CreativeSlot { slot: 12, .. })
        ));
    }
}
