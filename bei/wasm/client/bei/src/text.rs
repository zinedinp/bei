//! Translations and number formats for what BEI writes.

/// Text in the player's language.
pub trait Lang {
    /// `key` translated, `%s` filled from `args`; the key when missing.
    fn tr(&self, key: &str, args: &[String]) -> String;

    /// `text`'s width in GUI pixels; six per character unless the host measures.
    fn width(&self, text: &str) -> f32 {
        crate::units::px(text.chars().count()) * 6.0
    }
}

/// Up to two decimals, without trailing zeros.
#[must_use]
pub fn number(value: f32) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// `2`, or `1-3`.
#[must_use]
pub fn amount(lo: f32, hi: f32) -> String {
    if (hi - lo).abs() < f32::EPSILON {
        number(lo)
    } else {
        format!("{}-{}", number(lo), number(hi))
    }
}

#[must_use]
pub fn percent(chance: f32) -> String {
    format!("{}%", number(chance * 100.0))
}

/// `#rrggbb` or `#aarrggbb` as ARGB; opaque white when it isn't one.
#[must_use]
pub fn color(text: &str) -> u32 {
    let hex = text.trim_start_matches('#');
    match (hex.len(), u32::from_str_radix(hex, 16)) {
        (6, Ok(rgb)) => 0xFF00_0000 | rgb,
        (8, Ok(value)) => value,
        _ => 0xFFFF_FFFF,
    }
}

/// The key itself, `%s` replaced by the arguments: a stand-in language for tests.
#[cfg(test)]
pub struct Keys;

#[cfg(test)]
impl Lang for Keys {
    fn tr(&self, key: &str, args: &[String]) -> String {
        if args.is_empty() {
            key.to_owned()
        } else {
            format!("{key}({})", args.join(","))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(amount(1.0, 3.0), "1-3");
        assert_eq!(amount(2.0, 2.0), "2");
        assert_eq!(percent(0.125), "12.5%");
        assert_eq!(color("#FF0000"), 0xFFFF_0000);
        assert_eq!(color("#80FF0000"), 0x80FF_0000);
        assert_eq!(color("red"), 0xFFFF_FFFF);
    }
}
