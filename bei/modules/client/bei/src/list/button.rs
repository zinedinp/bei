//! JEI's icon buttons (`InternalIconButton`, `Textures.getButtonBackground`):
//! a nine-sliced background per state with an icon in the middle; under the
//! mouse the background swaps to its highlight.

use super::area::Area;
use crate::ui::Panel;

/// How a button looks besides being hovered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Not clickable (`active` false): no highlight.
    Disabled,
    Enabled,
    /// Held down or on (`pressed`, `setForcePressed`).
    Pressed,
}

impl Look {
    /// An active button, pressed or not.
    #[must_use]
    pub const fn of(active: bool, pressed: bool) -> Self {
        match (active, pressed) {
            (false, _) => Self::Disabled,
            (true, false) => Self::Enabled,
            (true, true) => Self::Pressed,
        }
    }

    /// The background and, if it lights up, its highlight.
    const fn sprites(self) -> (&'static str, Option<&'static str>) {
        match self {
            Self::Disabled => ("bei:button_disabled_v2", None),
            Self::Enabled => ("bei:button_enabled_v2", Some("bei:button_highlight_v2")),
            Self::Pressed => (
                "bei:button_pressed_v2",
                Some("bei:button_pressed_highlight_v2"),
            ),
        }
    }
}

/// A GUI sprite and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    pub sprite: &'static str,
    pub w: f32,
    pub h: f32,
}

const fn icon(sprite: &'static str, w: f32, h: f32) -> Icon {
    Icon { sprite, w, h }
}

/// `Textures.getArrowPrevious`.
pub const ARROW_PREVIOUS: Icon = icon("bei:icons/arrow_previous_v2", 9.0, 7.0);
/// `Textures.getArrowNext`.
pub const ARROW_NEXT: Icon = icon("bei:icons/arrow_next_v2", 9.0, 7.0);
pub const CONFIG: Icon = icon("bei:icons/config_button", 16.0, 16.0);
pub const CONFIG_CHEAT: Icon = icon("bei:icons/config_button_cheat", 16.0, 16.0);
pub const BOOKMARKS_ON: Icon = icon("bei:icons/bookmark_button_enabled", 16.0, 16.0);
pub const BOOKMARKS_OFF: Icon = icon("bei:icons/bookmark_button_disabled", 16.0, 16.0);
/// `Textures.getHistoryButtonEnabledIcon`.
pub const HISTORY_ON: Icon = icon("bei:icons/history_button_enabled", 16.0, 16.0);
pub const HISTORY_OFF: Icon = icon("bei:icons/history_button_disabled", 16.0, 16.0);
/// `Textures.getRecipeTransfer`.
pub const TRANSFER: Icon = icon("bei:icons/recipe_transfer", 7.0, 7.0);
pub const BOOKMARK: Icon = icon("bei:icons/recipe_bookmark", 9.0, 9.0);
pub const BOOKMARKS_FIRST: Icon = icon("bei:icons/bookmarks_first", 16.0, 16.0);
pub const CRAFTABLE_FIRST: Icon = icon("bei:icons/craftable_first", 16.0, 16.0);

/// Draws a button over `area` as region `id` (a part of its group) with
/// `icon` centred, half a pixel down and right while pressed, on whole
/// window pixels; the wheel over it goes to its group.
pub fn draw(b: &mut Panel, id: u32, area: Area, look: Look, icon: Icon) {
    if area.is_empty() {
        return;
    }
    let rect = area.rect();
    match look.sprites() {
        (background, Some(highlight)) => {
            b.hover(id, false, |b| {
                b.sprite(background, rect);
            });
            b.hover(id, true, |b| {
                b.sprite(highlight, rect);
            });
        }
        (background, None) => {
            b.sprite(background, rect);
        }
    }
    let shift = if look == Look::Pressed { 0.5 } else { 0.0 };
    let x = b.snap(area.x + (area.w - icon.w) / 2.0 + shift);
    let y = b.snap(area.y + (area.h - icon.h) / 2.0 + shift);
    b.sprite(icon.sprite, Area::new(x, y, icon.w, icon.h).rect());
    b.region(id, rect, true);
}

#[cfg(test)]
mod tests {
    use pumpkin_mod_client::panel::Op;

    use super::*;

    #[test]
    fn icon_in_the_middle_shifted_when_pressed_and_lit_under_the_mouse() {
        let mut b = Panel::scaled(1);
        let area = Area::new(10.0, 20.0, 20.0, 20.0);
        draw(&mut b, 7, area, Look::Pressed, ARROW_NEXT);
        draw(&mut b, 8, area, Look::Disabled, CONFIG);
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
                ("bei:button_pressed_highlight_v2", 10.0, 20.0),
                ("bei:icons/arrow_next_v2", 16.0, 27.0),
                ("bei:button_disabled_v2", 10.0, 20.0),
                ("bei:icons/config_button", 12.0, 22.0),
            ]
        );
        assert!(
            matches!(&content.ops[0], Op::Hover(h) if h.region == 7 && !h.hovered && h.count == 1)
        );
        assert!(matches!(&content.ops[2], Op::Hover(h) if h.region == 7 && h.hovered));
        let ids: Vec<u32> = content.regions.iter().map(|r| r.id).collect();
        assert_eq!(ids, [7, 8], "a disabled button still has its region");
        let mut b = Panel::scaled(1);
        draw(&mut b, 7, area, Look::Enabled, ARROW_NEXT);
        let content = b.build();
        assert!(
            matches!(&content.ops[4], Op::Sprite(s) if (s.rect.x, s.rect.y) == (16.0, 27.0)),
            "5.5 and 6.5 in snap to whole pixels at scale 1"
        );
    }
}
