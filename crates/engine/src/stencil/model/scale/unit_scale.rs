//! The scale of one unit variant, what it rests on and how a size reads.

use super::grade::Grade;
use super::page_sides::PageSides;
use super::{Basis, Ratio};

/// The scale of one unit variant, what it rests on and how a size reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct UnitScale {
    pub ratio: Ratio,
    pub basis: Basis,
    pub grade: Grade,
    /// The `DrawingScaleType` the master page sheet holds, for a scale that two equal cells would not say is one; `None` for every other.
    pub scale_type: Option<f64>,
    /// The `DropOnPageScale` the master's own shape holds, for a thing drawn at its real size; `None` for every other master.
    pub factor: Option<f64>,
    /// The master's sides that are formulas over the page's scale, so that the shape is as large on paper on every page along them.
    pub follows_page: PageSides,
    /// Whether a row says nothing of the units: the master is built for them as one that no row holds.
    pub unsaid: bool,
    /// What the scale rests on, in plain words (a string is data that ships: no requirement id or file name of the specifications, which the export refuses).
    pub source: &'static str,
}

impl UnitScale {
    /// A scale whose masters' sizes are sizes on paper.
    pub(crate) const fn paper(ratio: Ratio, grade: Grade, source: &'static str) -> UnitScale {
        UnitScale { ratio, basis: Basis::Paper, grade, scale_type: None, factor: None, follows_page: PageSides::Neither, unsaid: false, source }
    }

    /// A scale whose masters' sizes are in drawing units.
    pub(crate) const fn drawing(ratio: Ratio, grade: Grade, source: &'static str) -> UnitScale {
        UnitScale { ratio, basis: Basis::Drawing, grade, scale_type: None, factor: None, follows_page: PageSides::Neither, unsaid: false, source }
    }

    /// 1:1, a size on paper and in drawing units alike.
    pub(crate) const fn one(grade: Grade, source: &'static str) -> UnitScale {
        UnitScale {
            ratio: Ratio::ONE,
            basis: Basis::Drawing,
            grade,
            scale_type: None,
            factor: None,
            follows_page: PageSides::Neither,
            unsaid: false,
            source,
        }
    }

    /// This scale on a master page sheet that holds the type `scale_type`, so that the master has a scale at 1:1 too.
    pub(crate) const fn typed(self, scale_type: f64) -> UnitScale {
        UnitScale { scale_type: Some(scale_type), ..self }
    }

    /// This scale for a master whose size along `sides` is a size on paper on every page, held as a formula over the page's scale.
    pub(crate) const fn by_page_formula(self, sides: PageSides) -> UnitScale {
        UnitScale { follows_page: sides, ..self }
    }

    /// A row's word for units it says nothing of: the master is built for them as if no row held it.
    pub(crate) const fn nothing_said() -> UnitScale {
        UnitScale { unsaid: true, ..UnitScale::one(Grade::Unknown, "nothing is said of these units: the master is built as one that no row holds") }
    }

    /// This scale for a master whose own shape holds the `DropOnPageScale` `factor`.
    pub(crate) const fn held(self, factor: f64) -> UnitScale {
        UnitScale { factor: Some(factor), ..self }
    }
}
