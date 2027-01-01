//! The drawing scale of a sheet as a drop and a paste read it: the ratio of its two scale cells, and whether it has a scale at all.

use super::scale_of;

/// How near to 1 the ratio of a sheet that holds no type must be for the sheet to have no scale.
const ONE_TO_ONE: f64 = 1.0e-9;

/// The drawing scale of a sheet (a page's, or a master's page sheet) as a drop and a paste read it: `PageScale` over `DrawingScale`, and whether
/// the sheet **has** a scale. Its `DrawingScaleType` says which: 0 is a sheet with no scale, which counts as 1:1 whatever the two cells hold, and every other type has one,
/// at 1:1 too. A sheet that holds no type has a scale when the ratio of its two cells is not 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SheetScale {
    /// `PageScale` over `DrawingScale`: 1 for a sheet of type 0.
    pub ratio: f64,
    /// Whether the sheet has a scale.
    pub scaled: bool,
}

impl SheetScale {
    /// A sheet with no scale: a blank page, and a built-in master drawn at its own size.
    pub(crate) const NONE: SheetScale = SheetScale { ratio: 1.0, scaled: false };

    /// The scale of a sheet that holds the type `kind` and the scale cells `paper` and `drawing`, each read by [`super::usable_length`].
    pub(crate) fn of_cells(kind: Option<f64>, paper: Option<f64>, drawing: Option<f64>) -> SheetScale {
        if kind == Some(0.0) {
            return SheetScale::NONE;
        }
        let ratio = scale_of(paper, drawing);
        SheetScale { ratio, scaled: kind.is_some() || (ratio - 1.0).abs() > ONE_TO_ONE }
    }

    /// A ratio that is a factor and no sheet's scale, such as a shape's `DropOnPageScale`: it has no scale, so the range of eight counts for it.
    pub(crate) fn factor(ratio: f64) -> SheetScale {
        SheetScale { ratio, scaled: false }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/drop_scale/sheet_scale/tests.rs"]
mod tests;
