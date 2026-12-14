//! Panel content with region parts for hover ops, vanilla's slot highlight
//! and whole-pixel snapping.

use std::ops::{Deref, DerefMut};

use pumpkin_mod_client::PanelBuilder;
use pumpkin_mod_client::panel_builder::rect;

use crate::units::px;

/// `AbstractContainerScreen.SLOT_HIGHLIGHT_BACK_SPRITE`, under the stack.
pub const HIGHLIGHT_BACK: &str = "minecraft:container/slot_highlight_back";
/// `SLOT_HIGHLIGHT_FRONT_SPRITE`, over it.
pub const HIGHLIGHT_FRONT: &str = "minecraft:container/slot_highlight_front";
/// The low bits of a region id name its group (the region events report).
const GROUP: u32 = 0xFF;

/// The group of region id `id`: the parts of a group act as one for events.
#[must_use]
pub const fn group(id: u32) -> u32 {
    id & GROUP
}

/// A rect `[x, y, width, height]`.
pub type Bounds = [f32; 4];

/// A group for the keys and a controller (26.4's slot navigation): its name
/// and where Tab finds it among the menu's.
pub type Nav = (&'static str, i32);

/// BEI's navigation groups. Beside a menu they come after vanilla's (0 to 11),
/// before the ones Melon makes up (from 100); the recipe screen hides the menu.
pub mod nav {
    use super::Nav;

    /// The menu's "show recipes" areas, right after the menu's own groups.
    pub const SHOW_RECIPES: Nav = ("show_recipes", 12);
    /// The config, bookmark and history buttons.
    pub const BUTTONS: Nav = ("buttons", 20);
    pub const LIST: Nav = ("list", 21);
    pub const BOOKMARKS: Nav = ("bookmarks", 22);
    pub const HISTORY: Nav = ("history", 23);
    /// The recipe screen's category tabs and their page arrows.
    pub const TABS: Nav = ("tabs", 0);
    /// Its category and page arrows.
    pub const ARROWS: Nav = ("arrows", 1);
    /// The recipes' slots and their `+` and bookmark buttons.
    pub const RECIPES: Nav = ("recipes", 2);
    pub const CATALYSTS: Nav = ("catalysts", 3);
    /// The sort toggles.
    pub const OPTIONS: Nav = ("options", 4);
}

/// The builder, a counter for region parts and the GUI scale.
#[derive(Default)]
pub struct Panel {
    builder: PanelBuilder,
    parts: u32,
    /// Window pixels per GUI pixel; 0 leaves positions as they are.
    scale: f32,
}

impl Panel {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// For a GUI drawn at `scale` window pixels per GUI pixel.
    #[must_use]
    pub fn scaled(scale: u32) -> Self {
        Self {
            scale: px(usize::try_from(scale).unwrap_or(1)),
            ..Self::default()
        }
    }

    /// A region id of `group` no other region of this panel has, so hover
    /// ops can tell its parts apart.
    pub const fn part(&mut self, group: u32) -> u32 {
        self.parts += 1;
        group | (self.parts << 8)
    }

    /// Puts the last region in navigation group `nav`.
    pub fn nav(&mut self, (name, order): Nav) -> &mut Self {
        self.builder.nav_group(name, order);
        self
    }

    /// `value` on the nearest window pixel (JEI's `InternalIconButton`).
    #[must_use]
    pub fn snap(&self, value: f32) -> f32 {
        if self.scale > 0.0 {
            (value * self.scale).round() / self.scale
        } else {
            value
        }
    }

    /// Vanilla's slot highlight 4 pixels around `slot`, under the stack or
    /// with `front` over it; while `region` is hovered, or always without one
    /// (a keyboard selection).
    pub fn highlight(&mut self, region: Option<u32>, [x, y, w, h]: Bounds, front: bool) {
        let sprite = if front {
            HIGHLIGHT_FRONT
        } else {
            HIGHLIGHT_BACK
        };
        let at = rect(x - 4.0, y - 4.0, w + 8.0, h + 8.0);
        match region {
            Some(region) => {
                self.builder.hover(region, true, |b| {
                    b.sprite(sprite, at);
                });
            }
            None => {
                self.builder.sprite(sprite, at);
            }
        }
    }
}

impl Deref for Panel {
    type Target = PanelBuilder;

    fn deref(&self) -> &PanelBuilder {
        &self.builder
    }
}

impl DerefMut for Panel {
    fn deref_mut(&mut self) -> &mut PanelBuilder {
        &mut self.builder
    }
}

#[cfg(test)]
mod tests {
    use pumpkin_mod_client::panel::Op;

    use super::*;
    use crate::list::Area;

    #[test]
    fn parts_keep_their_group_and_highlights_hover() {
        let mut b = Panel::scaled(3);
        let (one, two) = (b.part(10), b.part(10));
        assert!(one != two && group(one) == 10 && group(two) == 10);
        assert!(
            (b.snap(5.4) - 16.0 / 3.0).abs() < 1e-5,
            "a third of a pixel"
        );
        assert!((Panel::new().snap(5.5) - 5.5).abs() < f32::EPSILON);
        b.highlight(Some(one), [10.0, 10.0, 16.0, 16.0], false);
        b.highlight(None, [10.0, 10.0, 16.0, 16.0], true);
        let content = b.build();
        assert!(
            matches!(&content.ops[0], Op::Hover(h) if h.region == one && h.hovered && h.count == 1)
        );
        let around = Area::new(6.0, 6.0, 24.0, 24.0);
        assert!(
            matches!(&content.ops[1], Op::Sprite(s) if s.sprite == HIGHLIGHT_BACK && Area::of(&s.rect) == around)
        );
        assert!(
            matches!(&content.ops[2], Op::Sprite(s) if s.sprite == HIGHLIGHT_FRONT && Area::of(&s.rect) == around)
        );
    }
}
