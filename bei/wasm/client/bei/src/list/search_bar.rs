//! JEI's search bar (`GuiTextFieldFilter`): a borderless field on
//! `search_background_v2`.
//!
//! The host's field draws vanilla's bordered `EditBox` (text 4 pixels in,
//! centred; a grey frame, white while focused). Placed over the whole bar it
//! puts the text where JEI's does; the frame is then painted over with the
//! rims of `search_background_v2`, which is otherwise black inside.

use super::area::Area;
use crate::ui::Panel;

/// `search_background_v2`'s outer rim.
const RIM: u32 = 0xFF00_0000;
/// Its bevel: light top and left, dark bottom and right, mid in two corners.
const LIGHT: u32 = 0xFFAC_ACAC;
const MID: u32 = 0xFF67_6767;
const DARK: u32 = 0xFF56_5655;

/// The field `field` over `bar`, framed as JEI's search bar.
pub fn draw(b: &mut Panel, field: u32, bar: Area) {
    if bar.is_empty() {
        return;
    }
    let Area { x, y, w, h } = bar;
    b.field(field, bar.rect());
    let mut fill = |x, y, w, h, color| {
        b.fill(Area::new(x, y, w, h).rect(), color);
    };
    fill(x, y, w, 1.0, RIM);
    fill(x, y + h - 1.0, w, 1.0, RIM);
    fill(x, y + 1.0, 1.0, h - 2.0, RIM);
    fill(x + w - 1.0, y + 1.0, 1.0, h - 2.0, RIM);
    fill(x + 1.0, y + 1.0, w - 3.0, 1.0, LIGHT);
    fill(x + w - 2.0, y + 1.0, 1.0, 1.0, MID);
    fill(x + 1.0, y + 2.0, 1.0, h - 4.0, LIGHT);
    fill(x + 1.0, y + h - 2.0, 1.0, 1.0, MID);
    fill(x + 2.0, y + h - 2.0, w - 3.0, 1.0, DARK);
    fill(x + w - 2.0, y + 2.0, 1.0, h - 4.0, DARK);
}

#[cfg(test)]
mod tests {
    use pumpkin_mod_client::panel::Op;

    use super::*;

    #[test]
    fn rims_cover_the_frame_but_not_the_text() {
        let mut b = Panel::new();
        let bar = Area::new(472.0, 334.0, 142.0, 20.0);
        draw(&mut b, 5, bar);
        let content = b.build();
        assert!(
            matches!(&content.ops[0], Op::Field(f) if f.field == 5 && Area::of(&f.rect) == bar)
        );
        let fills: Vec<Area> = content
            .ops
            .iter()
            .filter_map(|op| match op {
                Op::Fill(f) => Some(Area::new(f.rect.x, f.rect.y, f.rect.width, f.rect.height)),
                _ => None,
            })
            .collect();
        assert_eq!(fills.len(), 10);
        // The text: 4 in, (20 - 8) / 2 down, 8 high, up to 4 before the end.
        let text = Area::new(476.0, 340.0, 134.0, 8.0);
        assert!(fills.iter().all(|f| !overlaps(*f, text)));
        // Every rim pixel is painted: 2 rings.
        let ring = 2.0 * (142.0 + 20.0) - 4.0 + 2.0 * (140.0 + 18.0) - 4.0;
        assert_eq!(fills.iter().map(|f| f.w * f.h).sum::<f32>(), ring);
    }

    fn overlaps(a: Area, b: Area) -> bool {
        a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
    }
}
