//! The recipes screen's layer, built from the state; the overlay beside
//! the menu is in `beside`.

use pumpkin_mod_client::panel::{Content, KeyWhen};
use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::stack::ItemStack;

use super::events::SCREEN;
use super::state::Bei;
use crate::recipes::buttons::Context;
use crate::recipes::screen_view::{self, Data};
use crate::settings::Keys;
use crate::text::Lang;
use crate::ui::Panel;

impl Bei {
    /// What the recipe screen's buttons work with; `stock` is what the player has.
    #[must_use]
    pub fn recipe_context<'a>(&'a self, stock: &'a [ItemStack]) -> Context<'a> {
        Context {
            layout: self.layout.as_ref(),
            container: self.menu.as_ref().map_or(0, |m| m.container),
            stock,
            marks: &self.marks,
            bookmarks: self.settings.bookmarks,
        }
    }

    /// The key vanilla's inventory is bound to, when it is a keyboard key:
    /// it closes the recipes (`RecipesGui`'s "Close inventory" command).
    #[must_use]
    pub fn inventory_key(&self) -> Option<&str> {
        Keys::bound(&self.inventory_key).filter(|k| k.starts_with("key.keyboard."))
    }

    /// The mod name of `namespace`: an item's from there, else the namespace
    /// capitalised, as JEI's `ModHelper.getModNameForModId` names unknown mods.
    #[must_use]
    pub fn namespace_mod_name(&self, namespace: &str) -> String {
        if let Some(entry) = self.entries.iter().find(|e| e.namespace == namespace) {
            return entry.mod_name.clone();
        }
        let mut chars = namespace.chars();
        chars
            .next()
            .map_or_default(|first| first.to_uppercase().chain(chars).collect())
    }

    /// The panel for the open menu's GUI scale.
    #[must_use]
    pub fn panel(&self) -> Panel {
        self.menu
            .as_ref()
            .map_or_else(Panel::new, |m| Panel::scaled(m.gui_scale))
    }

    /// The recipes screen in place of the menu (JEI's `RecipesGui` replaces
    /// the screen; Melon draws a screen's background under it); `stock` is
    /// what the player has for recipes. `None` clears the layer.
    #[must_use]
    pub fn over(&self, lang: &dyn Lang, stock: &[ItemStack]) -> Option<Content> {
        let screen = self.screen.as_ref()?;
        screen.set_stock(stock);
        let keys = &self.settings.keys;
        let (width, height) = self.screen_size();
        let mut b = self.panel();
        b.hides_menu()
            .key(&keys.back, false, KeyWhen::Modal)
            .key(&keys.next_page, false, KeyWhen::Modal)
            .key(&keys.previous_page, false, KeyWhen::Modal)
            .key(&keys.recipes, false, KeyWhen::OverItem)
            .key(&keys.uses, false, KeyWhen::OverItem);
        if let Some(inventory) = self.inventory_key() {
            b.key(inventory, false, KeyWhen::Modal);
        }
        if self.settings.bookmarks {
            b.key(&keys.bookmark, false, KeyWhen::OverItem);
        }
        if let Some(key) = Keys::bound(&keys.copy_id) {
            b.key(key, true, KeyWhen::OverItem);
        }
        // Takes the clicks around the window; nothing for the keys.
        b.region(SCREEN, rect(0.0, 0.0, width, height), true)
            .nav_skip();
        let mod_name = |namespace: &str| Some(self.namespace_mod_name(namespace));
        let data = Data {
            index: &self.index,
            categories: &self.categories,
            context: self.recipe_context(stock),
            sort: self.settings.sort,
            mod_name: &mod_name,
            held: self.screen_held(),
            advanced: self.advanced,
        };
        screen_view::draw(&mut b, SCREEN, lang, screen, &data);
        Some(b.build())
    }
}
