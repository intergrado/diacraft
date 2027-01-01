//! The way a picture is drawn so that its file is not past a limit: the way for its number of shapes first, then ways with smaller tiles, and with
//! the smallest tiles fewer colours.

use diacraft_help::sheet::{STEPS, Step, first_step};

use super::draw::Drawing;
use crate::previews::picture;

/// The colour counts: every way of drawing takes the first, and the last way takes the others too.
const COLOURS: [usize; 3] = [64, 32, 16];

/// A picture that is within its limit, with what was drawn.
pub(super) struct Fitted {
    pub(super) png: Vec<u8>,
    pub(super) step: Step,
    pub(super) drawing: Drawing,
}

/// The first picture of `shapes` shapes that takes at most `most` bytes, `draw` drawing one way at a time; an error when none does.
pub(super) fn within(shapes: usize, most: usize, mut draw: impl FnMut(Step) -> Result<Drawing, String>) -> Result<Fitted, String> {
    let mut least = 0;
    for (index, &step) in STEPS.iter().enumerate().skip(first_step(shapes)) {
        let drawing = draw(step)?;
        let colours = if index + 1 == STEPS.len() { &COLOURS[..] } else { &COLOURS[..1] };
        for &count in colours {
            let png = picture::encode_transparent(drawing.width, drawing.height, &drawing.rgba, count)?;
            if png.len() <= most {
                return Ok(Fitted { png, step, drawing });
            }
            least = png.len();
        }
    }
    Err(format!("the picture takes {least} bytes with the smallest tiles, past the limit of {most}"))
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft-stencil-gen/src/sheets/fit/tests.rs"]
mod tests;
