//! BEI's glue to Melon: the state behind the panels, what events do to it,
//! and the panel content built from it. Only `host` calls into Melon.

pub mod beside;
pub mod events;
mod overlay_input;
pub mod panels;
mod screen_input;
pub mod state;
#[cfg(test)]
mod tests;

#[cfg(target_family = "wasm")]
mod host;

use pumpkin_mod_client::actions::GhostSlot;
use pumpkin_mod_client::stack::ItemStack;

use crate::cheat::Give;
use crate::text::Lang;

/// The player's side of things, from the host.
pub trait Host: Lang {
    /// The 36 main inventory slots, hotbar first.
    fn main_inventory(&self) -> Vec<ItemStack>;
    fn creative(&self) -> bool;
    fn has_command(&self, name: &str) -> bool;
}

/// What the host is asked to do after events.
#[derive(Clone, Debug)]
pub enum Action {
    Sound(&'static str),
    Place {
        container: u32,
        recipe: u32,
        max: bool,
    },
    Ghost {
        container: u32,
        slots: Vec<GhostSlot>,
    },
    Give(Give),
    FocusSearch,
    SetSearch(String),
    SearchColor(u32),
}

pub const CLICK: &str = "minecraft:ui.button.click";
