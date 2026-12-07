//! JEI's icon buttons (`InternalIconButton`, `Textures.getButtonBackground`):
//! a nine-sliced background per state with an icon in the middle.
//!
//! Deviation: JEI swaps to `button_highlight_v2` (a white rim) under the
//! mouse; panels can only wash a region, so hovering lightens the button.

use super::area::Area;
use crate::ui::{BUTTON_HOVER, Panel};

/// How a button looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Not clickable (`active` false).
    Disabled,
    Enabled,
    /// Shown pressed while on (`setForcePressed`).
    On,
    /// Held down under the mouse.
    Held,
}

impl Look {
    const fn sprite(self) -> &'static str {
        match self {
            Self::Disabled => "bei:button_disabled_v2",
            Self::Enabled => "bei:button_enabled_v2",
            Self::On => "bei:button_pressed_v2",
            Self::Held => "bei:button_pressed_highlight_v2",
        }
    }

    const fn pressed(self) -> bool {
        matches!(self, Self::On | Self::Held)
    }
}

/// A GUI sprite and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    pub sprite: &'static str,
    pub w: f32,
    pub h: f32,
}

/// `Textures.getArrowPrevious`.
pub const ARROW_PREVIOUS: Icon = Icon {
    sprite: "bei:icons/arrow_previous_v2",
    w: 9.0,
    h: 7.0,
};
/// `Textures.getArrowNext`.
pub const ARROW_NEXT: Icon = Icon {
    sprite: "bei:icons/arrow_next_v2",
    w: 9.0,
    h: 7.0,
};
pub const CONFIG: Icon = Icon {
    sprite: "bei:icons/config_button",
    w: 16.0,
    h: 16.0,
};
pub const CONFIG_CHEAT: Icon = Icon {
    sprite: "bei:icons/config_button_cheat",
    w: 16.0,
    h: 16.0,
};
pub const BOOKMARKS_ON: Icon = Icon {
    sprite: "bei:icons/bookmark_button_enabled",
    w: 16.0,
    h: 16.0,
};
pub const BOOKMARKS_OFF: Icon = Icon {
    sprite: "bei:icons/bookmark_button_disabled",
    w: 16.0,
    h: 16.0,
};

/// Draws a button over `area` with `icon` centred (half a pixel down and
/// right while pressed) and a region `id` over it; a disabled one takes no hover.
pub fn draw(b: &mut Panel, id: u32, area: Area, look: Look, icon: Icon) {
    if area.is_empty() {
        return;
    }
    b.sprite(look.sprite(), area.rect());
    let shift = if look.pressed() { 0.5 } else { 0.0 };
    let at = Area::new(
        area.x + (area.w - icon.w) / 2.0 + shift,
        area.y + (area.h - icon.h) / 2.0 + shift,
        icon.w,
        icon.h,
    );
    b.sprite(icon.sprite, at.rect());
    let hover = (look != Look::Disabled).then_some(BUTTON_HOVER);
    b.region(id, area.rect(), false, hover);
}

#[cfg(test)]
mod tests {
    use pumpkin_mod_client::panel::Op;

    use super::*;

    #[test]
    fn icon_in_the_middle_and_shifted_when_pressed() {
        let mut b = Panel::new();
        draw(
            &mut b,
            7,
            Area::new(10.0, 20.0, 20.0, 20.0),
            Look::On,
            ARROW_NEXT,
        );
        draw(
            &mut b,
            7,
            Area::new(10.0, 20.0, 20.0, 20.0),
            Look::Disabled,
            CONFIG,
        );
        let content = b.build();
        let sprites: Vec<(&str, f32, f32)> = content
            .ops
            .iter()
            .filter_map(|op| match op {
                Op::Sprite(s) => Some((s.sprite.as_str(), s.rect.x, s.rect.y)),
                _ => None,
            })
            .collect();
        assert_eq!(
            sprites,
            [
                ("bei:button_pressed_v2", 10.0, 20.0),
                ("bei:icons/arrow_next_v2", 16.0, 27.0),
                ("bei:button_disabled_v2", 10.0, 20.0),
                ("bei:icons/config_button", 12.0, 22.0),
            ]
        );
        assert_eq!(content.regions[0].hover, Some(BUTTON_HOVER));
        assert_eq!(content.regions[1].hover, None);
    }
}
