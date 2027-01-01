//! What a text with no characters gives the shape: the rows that words typed there are on, and the record that the paragraph kept as markup says them.

use diacraft_doc::{Shape, Sheet, empty_text_record};

use super::super::super::text::TextOut;
use super::rows_of_text;
use super::shape_state::ShapeRead;
use crate::error::OdgError;
use crate::ext::payload::Tier2;
use crate::read::kept::stamps::TextStamps;
use crate::read::styling::styles::{Family, Kind, P};
use crate::read::values::names::Ns;
use crate::read::{Reader, cost};

/// Puts the rows of the text `t` of the shape in its sheet, and the tab stops of its first paragraph's own style. The rows of an empty paragraph are noted for [`hold`]. **The empty paragraph of a picture's `draw:image` gives none**: LibreOffice writes
/// one in each.
pub(super) fn put_rows(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, t: &TextOut<'_>, in_image: bool) -> Result<(), OdgError> {
    super::style_read::own_tab_stops(r, state, t)?;
    if t.text.is_some() {
        rows_of_text(&mut state.sheet, t)?;
        return hold_named_side(r, state);
    }
    if in_image {
        return Ok(());
    }
    // No row says anything, and the style that the shape names keeps its side all the same.
    if t.paragraphs.iter().chain(&t.characters).all(Vec::is_empty) {
        return hold_named_side(r, state);
    }
    rows_of_text(&mut state.sheet, t)?;
    state.work.empty_rows = true;
    // The row says no more what the style that the shape names for its text says alone, so that style is held whole, as the paragraph's is.
    if let Some(name) = state.attrs.peek(Ns::Draw, "text-style-name") {
        hold_whole(r, name)?;
    }
    Ok(())
}

/// Holds whole the paragraph style that the shape names for its text, where the style says a side and the row of the first paragraph says none: that side places a line wider than its area, so a save writes the style as the file had it.
fn hold_named_side(r: &mut Reader, state: &ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    let Some(name) = state.attrs.peek(Ns::Draw, "text-style-name") else { return Ok(()) };
    let mut paragraphs = state.sheet.sections.iter().filter(|section| section.name.as_str() == "Paragraph").flat_map(|section| section.rows.iter());
    if paragraphs.any(|row| row.ix == Some(0) && row.cells.contains_key("HorzAlign")) {
        return Ok(());
    }
    let set = state.cx.set;
    let Some(at) = set.find(r, Family::Paragraph, name, state.cx.file) else { return Ok(()) };
    if set.get(at).is_some_and(|style| !style.common && style.own(Kind::Paragraph, P::TextAlign).is_some()) {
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
