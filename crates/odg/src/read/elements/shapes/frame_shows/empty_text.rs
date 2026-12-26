//! What a text with no characters gives the shape: the rows that words typed there are on, and the record that the paragraph kept as markup says them.

use diacraft_doc::{Shape, Sheet, empty_text_record};

use super::super::super::text::TextOut;
use super::rows_of_text;
use super::shape_state::ShapeRead;
use crate::error::OdgError;
use crate::ext::payload::Tier2;
use crate::read::kept::stamps::TextStamps;
use crate::read::values::names::Ns;
use crate::read::{Reader, cost};

/// Puts the rows of the text `t` of the shape in its sheet. The rows of an empty paragraph are noted for [`hold`]. **The empty paragraph of a picture's `draw:image` gives none**: LibreOffice writes
/// one in each.
pub(super) fn put_rows(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, t: &TextOut<'_>, in_image: bool) -> Result<(), OdgError> {
    if t.text.is_some() {
        return rows_of_text(&mut state.sheet, t);
    }
    if in_image || t.paragraphs.iter().chain(&t.characters).all(Vec::is_empty) {
        return Ok(());
    }
    rows_of_text(&mut state.sheet, t)?;
    state.work.empty_rows = true;
    // The row says no more what the style that the shape names for its text says alone, so that style is held whole, as the paragraph's is.
    if let Some(name) = state.attrs.peek(Ns::Draw, "text-style-name") {
        hold_whole(r, name)?;
    }
    Ok(())
}

/// Holds whole the paragraph style `name` that a shape names for its text.
pub(super) fn hold_whole(r: &mut Reader, name: &str) -> Result<(), OdgError> {
    r.take_items(1)?;
    let noted = r.kept_styles.note_paragraph(name);
    r.holds_for_later(usize::from(noted));
    Ok(())
}

/// Rows, or a text, that DiaCraft's data carries are its own to say, and not the empty paragraph's.
pub(super) fn judge(state: &mut ShapeRead<'_, '_, '_, '_>, tier2: &Tier2) {
    state.work.empty_rows &= tier2.text.is_none() && !tier2.carries_text_rows();
}

/// Holds, when the rows of `sheet` are those the empty paragraph of `shape` gave (`given`), the record of that, stamped by them.
pub(super) fn hold(r: &mut Reader, stamps: &mut TextStamps, given: bool, (sheet, shape): (&Sheet, &mut Shape)) -> Result<(), OdgError> {
    if !given || shape.text.is_some() {
        return Ok(());
    }
    let stamp = stamps.empty_text(r, sheet)?;
    r.take_items(cost::HELD)?;
    shape.ext.make_mut().odf.held.push(empty_text_record(stamp));
    Ok(())
}
