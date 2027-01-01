//! The sketch cells of a shape as a drawing uses them, clamped. The engine says the cells to a caller through the same readers.

/// The most `SketchAmount`; an amount above it, or below 0, is this one.
const MAX_AMOUNT: f64 = 25.0;
/// What a change below 0 or above 1 draws as.
const CHANGE_OUT_OF_RANGE: f64 = 0.1414;
/// The largest seed: one above it counts as 0.
const MAX_SEED: f64 = 2_147_483_647.0;
/// What an amount that is not a number draws as.
const AMOUNT_OF_NO_NUMBER: u8 = 5;
/// The most the line widens, in inches: 50 pt.
const MAX_LINE_WEIGHT_IN: f64 = 50.0 / 72.0;

/// The sketch cells of a shape as a drawing uses them, clamped. The file keeps what it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cells {
    /// `SketchAmount`: how finely each side is cut, 0 to 25.
    pub amount: u8,
    /// `SketchLineChange`: how far the points of the line move, in inches of the drawing over the steps of their side, 0 to 1.
    pub line_change: f64,
    /// `SketchFillChange`: the same for the fill outline.
    pub fill_change: f64,
    /// `SketchLineWeight`: what the line widens by, 0 to 50 pt, in drawing units as the cell holds it (the page's scale brings it to paper).
    pub line_weight: f64,
    /// `SketchSeed`: its whole part modulo 65,536.
    pub seed: u16,
}

impl Cells {
    /// The cells clamped from the numbers the sheet holds. A value that is not a finite number (an error value among them) draws as 5 for
    /// the amount and 0 for the rest.
    #[must_use]
    pub fn clamped(amount: f64, line_change: f64, fill_change: f64, line_weight: f64, seed: f64) -> Cells {
        Cells {
            amount: Cells::amount_of(amount),
            line_change: Cells::change_of(line_change),
            fill_change: Cells::change_of(fill_change),
            line_weight: Cells::line_weight_of(line_weight),
            seed: Cells::seed_of(seed),
        }
    }

    /// The whole part of `SketchAmount`; one above 25 or below 0 is 25, and no number is 5.
    #[must_use]
    pub fn amount_of(amount: f64) -> u8 {
        if !amount.is_finite() {
            return AMOUNT_OF_NO_NUMBER;
        }
        let whole = amount.trunc();
        let held = if (0.0..=MAX_AMOUNT).contains(&whole) { whole } else { MAX_AMOUNT };
        held as u8
    }

    /// `SketchLineChange` or `SketchFillChange`: one from 0 to 1 is itself, another is 0.1414, and no number is 0.
    #[must_use]
    pub fn change_of(change: f64) -> f64 {
        match change {
            v if !v.is_finite() => 0.0,
            v if (0.0..=1.0).contains(&v) => v,
            _ => CHANGE_OUT_OF_RANGE,
        }
    }

    /// `SketchLineWeight` in inches, held to 0 to 50 pt; no number is 0.
    #[must_use]
    pub fn line_weight_of(weight: f64) -> f64 {
        if weight.is_finite() { weight.clamp(0.0, MAX_LINE_WEIGHT_IN) } else { 0.0 }
    }

    /// The whole part of `SketchSeed` modulo 65,536, a negative one's remainder from 0 up; one above 2^31 - 1 counts as 0.
    #[must_use]
    pub fn seed_of(seed: f64) -> u16 {
        let whole = seed.trunc();
        if whole.is_finite() && whole <= MAX_SEED { whole.rem_euclid(65_536.0) as u16 } else { 0 }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/effects/sketch/cells/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/render/src/painting/effects/sketch/cells/kani_proofs.rs"]
mod kani_proofs;
