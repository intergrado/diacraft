//! The text block of an outline that has its label in a part of its box: the front of a cube, the body of a callout, the tab of a frame.

use diacraft_doc::{Cell as ModelCell, Cells};

use crate::error::DrawioError;
use crate::model::figures::lengths::Len;
use crate::model::figures::outlines::Inset;
use crate::model::passes::kit::Forms;
use crate::style::{HAlign, Key, Style};

/// One side of the frame as an axis of the part: how long the part is along it, where it begins and ends from the frame's lower left corner, and its middle.
struct Along {
    pin: &'static str,
    length: Len,
    low: Len,
    high: Len,
    middle: Len,
}

/// The cells of the text block of an outline that has its label in a part of its box of `w` by `h` inches, `inset` from the sides of the shape's frame, whose flips `flip` mirror it
/// with the outline: formulas of the box, so that it stays in that part as the box is resized. A label that does not wrap is as wide as its text, and begins, ends or has its middle
/// where the part does, as it is aligned: a flip along the text is taken back, as for the title of a header ([`header`](super::header)).
pub(super) fn block(
    forms: &mut Forms<'_>,
    cells: &mut Cells,
    style: &Style,
    (w, h): (f64, f64),
    inset: &Inset,
    flip: (bool, bool),
) -> Result<(), DrawioError> {
    let ((wide, high), (middle_x, middle_y)) = (inset.size(), inset.middle());
    let x = Along { pin: "TxtPinX", length: wide, low: inset.left.clone(), high: Len::WIDTH.minus(&inset.right), middle: middle_x };
    let y = Along { pin: "TxtPinY", length: high, low: inset.bottom.clone(), high: Len::HEIGHT.minus(&inset.top), middle: middle_y };
    // A turned label reads from the bottom to the top.
    let (along, mirrored, across) = if style.flag(Key::Horizontal) { (x, flip.0, y) } else { (y, flip.1, x) };
    let width = along.length.value(w, h);
    let width_cell = if style.wraps() {
        along.length.cell(forms, w, h)?
    } else {
        forms.length(&format!("MAX({},TEXTWIDTH(TheText))", along.length.text()), width)?
    };
    cells.put("TxtWidth", width_cell);
    cells.put("TxtHeight", across.length.cell(forms, w, h)?);
    let (pin, own) = match style.align() {
        side @ (HAlign::Left | HAlign::Right) if !style.wraps() => {
            let begins = side == HAlign::Left;
            let place = if begins != mirrored { along.low } else { along.high };
            // The block's own pin: a flip of x mirrors the block with the shape, so it takes the other edge of the block.
            (place, if begins == flip.0 { forms.length("TxtWidth", width)? } else { ModelCell::inches(0.0) })
        }
        _ => (along.middle, forms.length("TxtWidth*0.5", width * 0.5)?),
    };
    cells.put(along.pin, pin.cell(forms, w, h)?);
    cells.put(across.pin, across.middle.cell(forms, w, h)?);
    cells.put("TxtLocPinX", own);
    cells.put("TxtLocPinY", forms.length("TxtHeight*0.5", across.length.value(w, h) * 0.5)?);
    Ok(())
}
