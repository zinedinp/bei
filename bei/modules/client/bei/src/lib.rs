//! BEI's client module: the item list beside menus with its search,
//! bookmarks and edit mode, and the recipe screen (R, U) with transfer,
//! cheat mode and the resource categories (ores, drops, trades).

pub mod bookmarks;
pub mod categories;
pub mod cheat;
pub mod edit_mode;
pub mod glue;
pub mod graph;
pub mod ingredient;
pub mod layouts;
pub mod list;
pub mod recipes;
pub mod search;
pub mod settings;
pub mod stacks;
pub mod text;
pub mod ui;
pub mod units;

#[cfg(test)]
mod shipped;
