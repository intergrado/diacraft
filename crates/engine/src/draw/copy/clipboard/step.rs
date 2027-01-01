//! How far a paste or a duplicate with no place goes from where the shapes were.

use diacraft_doc::{Document, SheetRef};

use crate::draw::read::Reader;

/// The share of a page's longer side by which a paste or a duplicate with no place steps, right and down alike.
const STEP_SHARE: f64 = 0.03;
/// The longer side a page with neither a positive `PageWidth` nor a positive `PageHeight` is taken to have, in paper inches: US Letter's, the page
/// DiaCraft shows it as (ours).
const WIDTH_WITHOUT_ONE: f64 = 11.0;

/// The step of a paste or a duplicate with no place on page `page`, in drawing units: [`STEP_SHARE`] of the page's longer side (`PageWidth` or `PageHeight`) as it is
/// now, so an Auto Size page that has grown steps wider. A side that is no positive number does not count. A page with neither steps as one
/// [`WIDTH_WITHOUT_ONE`] long on paper. A number too large to step by is refused where it is used.
pub(crate) fn paste_step(doc: &Document, page: u32) -> f64 {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Page(page);
    let side = |name: &str| {
        let value = reader.number(&sheet, name);
        (value.is_finite() && value > 0.0).then_some(value)
    };
    let longer = match (side("PageWidth"), side("PageHeight")) {
        (Some(width), Some(height)) => width.max(height),
        (Some(width), None) => width,
        (None, Some(height)) => height,
        (None, None) => WIDTH_WITHOUT_ONE * reader.units_per_inch(page),
    };
    STEP_SHARE * longer
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/step/tests.rs"]
mod tests;
