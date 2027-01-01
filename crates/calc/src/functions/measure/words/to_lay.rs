//! What a shape's text is laid out from, for a caller that reads the lines themselves and not only the size that `TEXTWIDTH` and `TEXTHEIGHT` give.

use std::sync::Arc;

use diacraft_doc::{Document, ShapeRef, SheetRef, Text};
use diacraft_fonts::FontDb;
use diacraft_text::{BlockFormat, Run, limits};

use crate::eval::{Budget, EvalCtx, EvalOptions, Evaluator};

/// The runs of a shape's text with their formats, the format of its block, the faces and the scale of its page: what [`diacraft_text::lay_out`] takes.
pub struct TextToLay {
    /// The runs, one of no characters for a shape with no text, whose line has the look of the shape's first format rows.
    pub runs: Vec<Run>,
    /// The margins and alignment of the block, its direction as the shape has it.
    pub block: BlockFormat,
    pub fonts: Arc<FontDb>,
    /// The paper length of one drawing length on the shape's page: `PageScale` over `DrawingScale`.
    pub scale: f64,
}

/// What the text of the shape `at` is laid out from. `None` for a shape that is not there, for a text too long to lay out, and for a format cell the evaluator cannot work out.
pub fn text_to_lay(doc: &Document, at: &ShapeRef, options: &EvalOptions, budget: &Budget) -> Option<TextToLay> {
    let mut ctx = EvalCtx::new(options.clone(), *budget);
    let ev = &mut Evaluator::new(doc, &mut ctx);
    let sheet = SheetRef::Shape(at.clone());
    let text = ev.text_to_measure(at).ok()?;
    let scale = ev.page_scale(at.owner).ok()?;
    let block = ev.block_format(&sheet).ok()?;
    let empty = Text::default();
    let built = ev.build_runs(&sheet, text.as_deref().unwrap_or(&empty)).ok()?;
    let too_long = built.chars > limits::MAX_CHARS;
    let fonts = ev.fonts();
    ev.ctx.release_bytes(built.held);
    (!too_long).then_some(TextToLay { runs: built.runs, block, fonts, scale })
}
