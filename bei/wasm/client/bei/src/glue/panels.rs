//! The two layers' content, built from the state: the list, bookmarks,
//! search field and edit button beside the menu; the recipes screen over it.

use pumpkin_mod_client::panel::{Content, KeyWhen, Op, TextOp};
use pumpkin_mod_client::panel_builder::rect;
use pumpkin_mod_client::stack::ItemStack;
use pumpkin_mod_client::types::Align;

use super::events::{EDIT, LIST, MARKS, SCREEN};
use super::state::Bei;
use crate::list::{self, Shown};
use crate::recipes::screen_view::{self, TransferContext};
use crate::text::Lang;
use crate::ui::{BUTTON_HOVER, Panel};

impl Bei {
    /// The extra tooltip lines of a listed stack: its mod's name in blue
    /// italics (JEI's), and in edit mode how to hide it.
    fn extra(&self, stack: &ItemStack, hide: Option<&String>) -> Vec<String> {
        let mut lines: Vec<String> = self
            .mod_name(stack)
            .map(|name| format!("§9§o{name}"))
            .into_iter()
            .collect();
        lines.extend(hide.map(|h| format!("§7{h}")));
        lines
    }

    /// Beside the menu; `None` clears the layer.
    #[must_use]
    pub fn beside(&self, lang: &dyn Lang) -> Option<Content> {
        if !self.settings.enabled || self.menu.is_none() || self.screen.is_some() {
            return None;
        }
        let keys = &self.settings.keys;
        let mut b = Panel::new();
        b.key(&keys.toggle, true, KeyWhen::Always);
        if self.hidden_by_key {
            return Some(b.build());
        }
        b.key(&keys.focus_search, true, KeyWhen::Always)
            .key(&keys.recipes, false, KeyWhen::OverItem)
            .key(&keys.uses, false, KeyWhen::OverItem)
            .key(&keys.next_page, false, KeyWhen::Always)
            .key(&keys.previous_page, false, KeyWhen::Always);
        if self.settings.bookmarks {
            b.key(&keys.bookmark, false, KeyWhen::OverItem);
        }
        let hide = self
            .hidden
            .editing
            .then(|| lang.tr("bei.tooltip.hide", &[]));
        list::draw(&mut b, LIST, &self.list, self.found.len(), |i| {
            let stack = self.listed(i)?.clone();
            let marked = self.hidden.editing && self.hidden.hides(&stack);
            let extra = self.extra(&stack, hide.as_ref());
            Some(Shown {
                stack,
                extra,
                marked,
            })
        });
        if self.settings.bookmarks {
            let marks = &self.marks.stacks;
            list::draw(&mut b, MARKS, &self.marks_grid, marks.len(), |i| {
                let stack = marks.get(i)?.clone();
                let extra = self.extra(&stack, None);
                Some(Shown {
                    stack,
                    extra,
                    marked: false,
                })
            });
        }
        if let Some(field) = self.field {
            b.field(field, rect4(self.search_rect));
        }
        self.edit_button(&mut b, lang);
        Some(b.build())
    }

    fn edit_button(&self, out: &mut Panel, lang: &dyn Lang) {
        let [x, y, w, h] = self.edit_rect;
        if w <= 0.0 {
            return;
        }
        let fill = if self.hidden.editing {
            0xFFAA_3333
        } else {
            0xFF6F_6F6F
        };
        out.fill(rect(x, y, w, h), 0xFF00_0000);
        out.fill(rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0), fill);
        out.op(Op::Text(TextOp {
            text: "E".to_owned(),
            x: x + w / 2.0,
            y: y + 3.0,
            color: 0xFFFF_FFFF,
            shadow: true,
            align: Align::Center,
            max_width: None,
        }));
        out.tooltip(
            rect(x, y, w, h),
            vec![lang.tr("bei.tooltip.edit_mode", &[])],
        );
        out.region(EDIT, rect(x, y, w, h), false, Some(BUTTON_HOVER));
    }

    /// The recipes screen over the menu; `stock` is what the player has
    /// for recipes. `None` clears the layer.
    #[must_use]
    pub fn over(&self, lang: &dyn Lang, stock: &[ItemStack]) -> Option<Content> {
        let screen = self.screen.as_ref()?;
        let keys = &self.settings.keys;
        let (width, height) = self.screen_size();
        let mut b = Panel::new();
        b.modal()
            .key(&keys.back, false, KeyWhen::Modal)
            .key(&keys.next_page, false, KeyWhen::Modal)
            .key(&keys.previous_page, false, KeyWhen::Modal)
            .key(&keys.recipes, false, KeyWhen::OverItem)
            .key(&keys.uses, false, KeyWhen::OverItem);
        if self.settings.bookmarks {
            b.key(&keys.bookmark, false, KeyWhen::OverItem);
        }
        b.region(SCREEN, rect(0.0, 0.0, width, height), true, None);
        let transfer = TransferContext {
            layout: self.layout.as_ref(),
            container: self.menu.as_ref().map_or(0, |m| m.container),
            stock,
        };
        screen_view::draw(
            &mut b,
            SCREEN,
            lang,
            screen,
            &self.index,
            &self.categories,
            &transfer,
        );
        Some(b.build())
    }
}

const fn rect4([x, y, w, h]: [f32; 4]) -> pumpkin_mod_client::types::Rect {
    rect(x, y, w, h)
}
