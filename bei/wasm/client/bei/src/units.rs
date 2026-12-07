//! GUI pixels and counts, converted without lossy casts.

/// `floor(value)` as a count: 0 below one, at most `u16::MAX`.
#[must_use]
pub fn count(value: f32) -> usize {
    let floored = value.floor();
    if floored.is_nan() || floored < 1.0 {
        return 0;
    }
    let capped = floored.min(f32::from(u16::MAX));
    // Bit by bit from the top: the largest `n` with `n <= capped`.
    let n = (0..16).rev().fold(0u16, |n, bit| {
        let next = n | (1 << bit);
        if f32::from(next) <= capped { next } else { n }
    });
    usize::from(n)
}

/// A count as GUI pixels (exact up to `u16::MAX`).
#[must_use]
pub fn px(value: usize) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

/// A `u32` as a float, exact below 2^24.
#[must_use]
pub fn float(value: u32) -> f32 {
    let high = u16::try_from(value >> 16).unwrap_or(u16::MAX);
    let low = u16::try_from(value & 0xFFFF).unwrap_or(0);
    f32::from(high) * 65_536.0 + f32::from(low)
}

/// A signed count as a number to show.
#[must_use]
pub fn signed(value: usize) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_floor_and_saturate() {
        assert_eq!(count(3.99), 3);
        assert_eq!(count(0.5), 0);
        assert_eq!(count(-4.0), 0);
        assert_eq!(count(f32::NAN), 0);
        assert_eq!(count(1e9), usize::from(u16::MAX));
        assert!((px(7) - 7.0).abs() < f32::EPSILON);
        assert!((float(70_000) - 70_000.0).abs() < f32::EPSILON);
    }
}
