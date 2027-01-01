//! A length in paper inches in the units each form takes: twips for Rich Text Format and points for CSS.

/// Twentieths of a point, 1,440 to the inch, to the nearest one.
#[expect(clippy::cast_possible_truncation, reason = "a length is at most 100 inches either way, 144,000 twips")]
pub(super) fn twips(inches: f64) -> i64 {
    if inches.is_finite() { (inches.clamp(-100.0, 100.0) * 1_440.0).round() as i64 } else { 0 }
}

/// Points, to a hundredth.
pub(super) fn points(inches: f64) -> f64 {
    let points = if inches.is_finite() { inches.clamp(-100.0, 100.0) * 72.0 } else { 0.0 };
    (points * 100.0).round() / 100.0
}

/// A CSS length in points, and `0` for none.
pub(super) fn css_length(inches: f64) -> String {
    let points = points(inches);
    if points == 0.0 { "0".to_owned() } else { format!("{points}pt") }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/formatting/copy/units/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/formatting/copy/units/kani_proofs.rs"]
mod kani_proofs;
