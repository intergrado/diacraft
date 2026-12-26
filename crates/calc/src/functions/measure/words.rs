//! How wide a text block must be for the words of its text, for a caller that writes a block other programs can use.

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::{Measure, measure};
use crate::eval::values::value::Value;
use crate::eval::{Budget, EvalCtx, EvalOptions, Evaluator};

/// What a word may lack of its room and still have it, in inches of paper: less than the rounding of a cell.
pub(super) const NO_LACK: f64 = 1e-6;

/// How wide the text block of the shape `at` must be for each word of its text to have room, in drawing units, and the steps of `budget` this took. `None` where a block `width` wide has room
/// for each of them, for a shape whose words do not stay whole (`diacraft_doc::text_wrap`), and for a text that cannot be measured.
///
/// The width holds the two margins and one space for the end of the text, as `TEXTWIDTH` does, so it is `TEXTWIDTH(TheText)` for a text that is one word.
pub fn width_for_words(doc: &Document, at: &ShapeRef, width: f64, options: &EvalOptions, budget: &Budget) -> (Option<f64>, u64) {
    let mut ctx = EvalCtx::new(options.clone(), *budget);
    let measured = measure(&mut Evaluator::new(doc, &mut ctx), &SheetRef::Shape(at.clone()), Some(width), Measure::Words);
    let needed = match measured {
        Value::Number(q) if q.stored > width && !ctx.stats.budget_exhausted => Some(q.stored),
        _ => None,
    };
    (needed, ctx.stats.steps)
}
