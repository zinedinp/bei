//! A value per height drawn as pixel columns: an ore's blocks per chunk.
//! Each column shows the largest value of the heights it covers.

use crate::units::{count, px};

/// One pixel column's bar: its x offset and height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Column {
    pub x: f32,
    pub height: f32,
}

/// A run of pixel columns over the same height step, for its tooltip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub from: usize,
    pub to: usize,
    pub step: usize,
}

/// The largest value of the steps pixel column `column` of `columns` covers.
fn bucket(values: &[f32], column: usize, columns: usize) -> f32 {
    let start = column * values.len() / columns;
    let end = ((column + 1) * values.len() / columns)
        .max(start + 1)
        .min(values.len());
    values[start.min(values.len() - 1)..end]
        .iter()
        .copied()
        .fold(0.0, f32::max)
}

/// The bars of `values` over `width x height`, scaled to the largest value.
#[must_use]
pub fn columns(values: &[f32], width: f32, height: f32) -> Vec<Column> {
    let peak = values.iter().copied().fold(0.0_f32, f32::max);
    if values.is_empty() || peak <= 0.0 {
        return Vec::new();
    }
    let n = count(width).max(1);
    (0..n)
        .filter_map(|column| {
            let bar = (bucket(values, column, n) / peak * height).round();
            (bar > 0.0).then(|| Column {
                x: px(column),
                height: bar,
            })
        })
        .collect()
}

/// The step under pixel column `column` of a graph `width` wide.
#[must_use]
pub fn step_at(values: &[f32], width: f32, column: usize) -> Option<usize> {
    let n = count(width);
    if values.is_empty() || column >= n {
        return None;
    }
    Some((column * values.len() / n).min(values.len() - 1))
}

/// The runs of pixel columns that show the same step.
#[must_use]
pub fn spans(values: &[f32], width: f32) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    for column in 0..count(width) {
        let Some(step) = step_at(values, width, column) else {
            break;
        };
        match out.last_mut() {
            Some(span) if span.step == step => span.to = column + 1,
            _ => out.push(Span {
                from: column,
                to: column + 1,
                step,
            }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_keep_the_peak() {
        let values = [0.0, 5.0, 1.0, 0.0];
        assert!((bucket(&values, 0, 2) - 5.0).abs() < f32::EPSILON);
        assert!((bucket(&values, 1, 2) - 1.0).abs() < f32::EPSILON);
        assert!(
            (bucket(&values, 3, 8) - 5.0).abs() < f32::EPSILON,
            "more columns than values repeat them"
        );
        let bars = columns(&values, 2.0, 10.0);
        assert_eq!(
            bars,
            [
                Column {
                    x: 0.0,
                    height: 10.0
                },
                Column {
                    x: 1.0,
                    height: 2.0
                }
            ]
        );
        assert_eq!(columns(&[0.0, 0.0], 10.0, 10.0), Vec::<Column>::new());
        assert_eq!(
            columns(&values, 8.0, 10.0).len(),
            4,
            "empty heights draw nothing"
        );
    }

    #[test]
    fn spans_cover_each_step() {
        let values = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(step_at(&values, 40.0, 15), Some(1));
        assert_eq!(step_at(&values, 40.0, 40), None);
        let spans = spans(&values, 40.0);
        assert_eq!(spans.len(), 4);
        assert_eq!(
            spans[1],
            Span {
                from: 10,
                to: 20,
                step: 1
            }
        );
        // More steps than pixels: each pixel names the first step it covers.
        let many: Vec<f32> = (0..100).map(|_| 1.0).collect();
        let narrow = super::spans(&many, 10.0);
        assert_eq!(narrow.len(), 10);
        assert_eq!(
            narrow[3],
            Span {
                from: 3,
                to: 4,
                step: 30
            }
        );
    }
}
