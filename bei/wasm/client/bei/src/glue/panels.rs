//! The recipes screen's layer, built from the state; the overlay beside
//! the menu is in `beside`.

use pumpkin_mod_client::panel::{Content, KeyWhen};
use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::stack::ItemStack;

use super::events::SCREEN;
use super::screen_input::INVENTORY_KEY;
use super::state::Bei;
use crate::recipes::buttons::Context;
use crate::recipes::screen_view::{self, Data};
use crate::text::Lang;
use crate::ui::Panel;

/// Vanilla's `renderTransparentBackground` behind a screen, without its gradient.
const DIM: u32 = 0xC810_1010;

impl Bei {
    /// What the recipe screen's buttons work with; `stock` is what the player has.
    #[must_use]
    pub fn recipe_context<'a>(&'a self, stock: &'a [ItemStack]) -> Context<'a> {
        Context {
            layout: self.layout.as_ref(),
            container: self.menu.as_ref().map_or(0, |m| m.container),
            stock,
            marks: &self.marks.stacks,
            bookmarks: self.settings.bookmarks,
        }
    }

    /// The recipes screen over the menu; `stock` is what the player has
    /// for recipes. `None` clears the layer.
    #[must_use]
    pub fn over(&self, lang: &dyn Lang, stock: &[ItemStack]) -> Option<Content> {
        let screen = self.screen.as_ref()?;
        screen.set_stock(stock);
        let keys = &self.settings.keys;
        let (width, height) = self.screen_size();
        let mut b = Panel::new();
        b.modal()
            .key(&keys.back, false, KeyWhen::Modal)
            .key(&keys.next_page, false, KeyWhen::Modal)
            .key(&keys.previous_page, false, KeyWhen::Modal)
            .key(INVENTORY_KEY, false, KeyWhen::Modal)
            .key(&keys.recipes, false, KeyWhen::OverItem)
            .key(&keys.uses, false, KeyWhen::OverItem);
        if self.settings.bookmarks {
            b.key(&keys.bookmark, false, KeyWhen::OverItem);
        }
        b.fill(rect(0.0, 0.0, width, height), DIM);
        b.region(SCREEN, rect(0.0, 0.0, width, height), true, None);
        let mod_name = |namespace: &str| {
            self.entries
                .iter()
                .find(|e| e.namespace == namespace)
                .map(|e| e.mod_name.clone())
        };
        let data = Data {
            index: &self.index,
            categories: &self.categories,
            context: self.recipe_context(stock),
            sort: self.recipe_sort,
            mod_name: &mod_name,
        };
        screen_view::draw(&mut b, SCREEN, lang, screen, &data);
        Some(b.build())
    }
}
