//! BEI's glue to Melon: the state behind the panels, what events do to it,
//! and the panel content built from it. Only `host` calls into Melon.

pub mod beside;
pub mod events;
mod keyboard;
mod overlay_input;
pub mod panels;
mod persist;
mod press;
mod screen_input;
mod screen_press;
pub mod state;
#[cfg(test)]
mod tests;

#[cfg(target_family = "wasm")]
mod host;

use pumpkin_mod_client::actions::GhostSlot;
use pumpkin_mod_client::config::Value;
use pumpkin_mod_client::stack::ItemStack;

use crate::cheat::Give;
use crate::text::Lang;

/// The player's side of things, from the host.
pub trait Host: Lang {
    /// The 36 main inventory slots, hotbar first.
    fn main_inventory(&self) -> Vec<ItemStack>;
    fn creative(&self) -> bool;
    fn has_command(&self, name: &str) -> bool;
    /// The key vanilla's mapping `name` is bound to (`key.inventory`).
    fn bound_key(&self, name: &str) -> Option<String>;
    /// What the open menu's slots hold, by slot index.
    fn menu_slots(&self) -> Vec<ItemStack>;
    /// The stack on the mouse.
    fn carried(&self) -> Option<ItemStack>;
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
    /// Saves an option of BEI's config.
    SetConfig(&'static str, Value),
    /// Melon's config screen of BEI.
    OpenConfig,
    FocusSearch,
    BlurSearch,
    SetSearch(String),
    SearchColor(u32),
    /// Puts the text on the clipboard.
    Clipboard(String),
    /// Deletes the stack on the mouse (creative menu).
    ClearCarried,
}

pub const CLICK: &str = "minecraft:ui.button.click";
