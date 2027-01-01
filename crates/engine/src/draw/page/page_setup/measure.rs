//! The measure a page added without `like` takes from the drawing's first page that is not a background: its units, size, orientation, drawing scale and the printer paper the size is
//! printed on. Its spacing cells come with `take_spaces`; nothing else of that page: no shadow, ruler or grid.

use diacraft_doc::{Document, SheetRef};

use super::{Geometry, Put, SIZE_CELLS, apply, custom_label, geometry, held, is, number_if_set};
use crate::draw::Problem;
use crate::draw::paper;
use crate::draw::read::Reader;

/// What goes with the size and the scale: the family of the scale, and the paper the size is printed on with the way it is held.
const PAPER_CELLS: [&str; 3] = ["DrawingScaleType", "PaperKind", "PrintPageOrientation"];

/// `DrawingSizeType` of a page whose size follows the printer's paper (0) or its shapes (1).
const FOLLOWING: [f64; 2] = [0.0, 1.0];

/// Gives the page `to` the measure of the page `from`, as fixed numbers. A page `from` with no size (`PageWidth` or `PageHeight` not above 0) gives nothing, and `to` stays as it is.
pub(crate) fn take_measure(doc: &mut Document, from: u32, to: u32) -> Result<(), Problem> {
    let puts: Vec<Put> = {
        let reader = Reader::new(doc);
        let Ok(measure) = geometry(doc, &reader, from) else { return Ok(()) };
        let sheet = SheetRef::Page(from);
        let mut puts = held(&reader, &sheet, &SIZE_CELLS);
        puts.extend(held(&reader, &sheet, &PAPER_CELLS));
        // The page added has a fixed size: one that follows the printer or its shapes is labelled for the size it has now.
        if let Some(kind) = number_if_set(&reader, &sheet, "DrawingSizeType") {
            let following = FOLLOWING.iter().any(|&value| is(kind, value));
            puts.push(Put::plain("DrawingSizeType", if following { fixed_label(&measure) } else { kind }));
        }
        puts
    };
    apply(doc, to, &puts)?;
    Ok(())
}

/// The `DrawingSizeType` of a fixed page of `measure`'s size: that of the named size it is on paper, else of a size of its own.
fn fixed_label(measure: &Geometry) -> f64 {
    paper::size_named(measure.width / measure.k, measure.height / measure.k)
        .map_or_else(|| custom_label(measure.k), |named| f64::from(named.size_type))
}
