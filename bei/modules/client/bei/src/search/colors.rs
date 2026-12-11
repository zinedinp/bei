//! Colour names for `^` searches (JEI's `ColorNamer`): each main colour of an
//! icon is named after the nearest of the sixteen dye colours.

/// The dye colours as vanilla tints with them (`DyeColor.getTextureDiffuseColor`),
/// named without spaces so a search word holds a whole name.
const NAMES: [(&str, u32); 16] = [
    ("white", 0xF9_FFFE),
    ("orange", 0xF9_801D),
    ("magenta", 0xC7_4EBD),
    ("lightblue", 0x3A_B3DA),
    ("yellow", 0xFE_D83D),
    ("lime", 0x80_C71F),
    ("pink", 0xF3_8BAA),
    ("gray", 0x47_4F52),
    ("lightgray", 0x9D_9D97),
    ("cyan", 0x16_9C9C),
    ("purple", 0x89_32B8),
    ("blue", 0x3C_44AA),
    ("brown", 0x83_5432),
    ("green", 0x5E_7C16),
    ("red", 0xB0_2E26),
    ("black", 0x1D_1D21),
];

fn channels(rgb: u32) -> [i64; 3] {
    [(rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF].map(i64::from)
}

/// `ColorUtil.slowPerceptualColorDistanceSquared`: the "redmean" weighting
/// of RGB, close to how far apart colours look.
fn distance(a: u32, b: u32) -> i64 {
    let ([ar, ag, ab], [br, bg, bb]) = (channels(a), channels(b));
    let mean = i64::midpoint(ar, br);
    let (r, g, b) = (ar - br, ag - bg, ab - bb);
    (((512 + mean) * r * r) >> 8) + 4 * g * g + (((767 - mean) * b * b) >> 8)
}

/// The dye colour nearest to `rgb`.
#[must_use]
pub fn name(rgb: u32) -> &'static str {
    NAMES
        .iter()
        .min_by_key(|(_, dye)| distance(rgb & 0xFF_FFFF, *dye))
        .map_or("white", |(name, _)| name)
}

/// Whether one of `colors` is named with `word` in it.
#[must_use]
pub fn matches(colors: &[u32], word: &str) -> bool {
    colors.iter().any(|&c| name(c).contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_get_the_nearest_dye_name() {
        assert_eq!(name(0xFF_0000), "red");
        assert_eq!(name(0x00_00FF), "blue");
        assert_eq!(name(0xFF_FFFF), "white");
        assert_eq!(name(0x00_0000), "black");
        assert!(matches(&[0x3F_76E4], "blue"), "water's tint");
        assert_eq!(name(0xD4_5A12), "orange", "lava");
        assert!(
            matches(&[0x10_1010, 0xA0_A0A0], "gray"),
            "light gray holds gray"
        );
        assert!(!matches(&[0xFF_0000], "blue"));
        assert!(!matches(&[], "red"));
    }
}
