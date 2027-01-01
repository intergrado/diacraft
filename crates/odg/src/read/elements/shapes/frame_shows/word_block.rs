//! The cells of a text block whose words stay on one line, or that its style places across the shape, and the place along the height
//! of words whose styles name none.

mod word_margins;

use diacraft_doc::CellName;

use super::shape_read::has_words;
use super::shape_state::ShapeRead;
use super::{FrameShows, number_of};
use crate::error::OdgError;
use crate::ext::names;
use crate::ext::units::more_than_units;
use crate::index::PageShapes;
use crate::read::elements::shapes::Kindof;
use crate::read::styling::styles::Family;
use crate::read::styling::words::{Fit, Holder, MarkupWords, WordBlock, WordsSaid};
use crate::read::values::cells;
use crate::read::values::names::Ns;
use crate::read::{ITEM_BYTES, Reader};
use crate::write::markup::lengths::same;

/// Notes in the page's index what the markup says of the shape's words, for the save that compares the shape with it, and writes the cells it gives a shape that has words. **Their values are those of words as wide as
/// the area**: the reader has no fonts, and the engine works the formulas out when it opens the file.
///
/// Never inlined: the frame of the caller stands on the stack once for each group that a shape is nested in.
#[inline(never)]
pub(super) fn put(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    let paragraph = state.attrs.peek(Ns::Draw, "text-style-name").and_then(|name| state.cx.set.find(r, Family::Paragraph, name, state.cx.file));
    let mut said = state.cx.set.words_of(r, state.graphic, paragraph);
    // Words on a picture do not break at its edge: they are as wide as they are, as the words of a text box that grows with them.
    if state.work.picture_words {
        said.grows_wide = Some(true);
    }
    let down = state.cx.set.down_of(r, state.graphic);
    if down.is_none() {
        place_along_the_height(r, state, said)?;
    }
    word_margins::give(r, state, down.is_some())?;
    let Some(holder) = holder_of(state) else { return Ok(()) };
    // A line or a connector whose words run down has the direction and no block.
    if down.is_some() && matches!(state.kind, Kindof::Line | Kindof::Connector) {
        return Ok(());
    }
    let area = state.work.text_area.take();
    let formulas = area.as_ref().map(|found| found.area.clone());
    let block = WordBlock::of(holder, said, formulas).turned(down);
    if down.is_none() && block.fits_the_contour() {
        fit_the_contour(r, state)?;
    }
    // (A chain that keeps the words of a custom shape on one line counts for a save that writes one in place of the element. The words of a shape that run down are noted whatever its block: a
    // save writes what is edited of them by their side.)
    if block.is_plain() && said.breaks != Some(false) && down.is_none() {
        return Ok(());
    }
    r.take_items(PageShapes::MARKUP_WORDS.div_ceil(ITEM_BYTES))?;
    r.take_bytes(area.as_ref().map_or(0, |found| found.area.bytes()))?;
    let own = state.graphic.and_then(|at| state.cx.set.get(at)).filter(|style| !style.common);
    let says_height = own.is_some_and(|style| style.words.grows_high.is_some());
    let data = own.filter(|_| !state.copy).map(|style| &style.dia.tier2);
    let by_data_alone = data.is_some_and(|pairs| more_than_units(pairs) && !names::leaves_block_to_markup(pairs));
    let flips = flips_of(state);
    if state.shape.text.is_some() && !by_data_alone {
        let (sides, unit) = if down.is_some() {
            let sides = area.as_ref().map_or([state.work.h, 0.0, state.work.h], |area| [area.height, area.bottom, area.top]);
            (sides, state.work.u.height)
        } else {
            let sides = match (&area, holder, state.work.line) {
                (Some(area), ..) => [area.width, area.left, area.right],
                (None, Holder::Connector, Some(line)) => [(line.end.0 - line.begin.0).abs(), 0.0, 0.0],
                _ => [state.work.w, 0.0, state.work.w],
            };
            (sides, state.work.u.width)
        };
        for ((name, text), value) in block.names().into_iter().zip(block.formulas(flips)).zip(block.values(flips, sides)) {
            if let Some(text) = text {
                r.take_cells(1)?;
                let cell = r.forms.cell(&text, value, unit);
                state.sheet.cells.insert(CellName::new(name), cell);
            }
        }
    }
    state.sc.index.note_markup_words(state.id, MarkupWords { block, flips, says_height, by_data_alone });
    Ok(())
}

/// Gives a shape with words the place along its height that LibreOffice gives them, where no cell and no style sheet of the shape holds it: the top where no style says a
/// height, and the height that `standard` says where the shape comes to it by the chain alone. The cell is the shape's own, worked out on every read and no data of DiaCraft's, which is laid over it. The
/// root keeps the middle, for the shapes that a person draws afterwards. A shape that DiaCraft drew ([`names::marks_drawn`]) keeps the middle.
fn place_along_the_height(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, said: WordsSaid) -> Result<(), OdgError> {
    let is_held = said.fit == Some(Fit::Stretch) || state.sheet.cells.contains_key("VerticalAlign");
    if is_held || !takes_a_height(state) || is_drawn_by_us(state) || !state.shape.text.as_deref().is_some_and(has_words) {
        return Ok(());
    }
    let value = match state.cx.set.height_of_standard(r, state.graphic) {
        Some(height) => {
            let value = f64::from(height.across());
            // The root, or the style sheet of the words, may show that place already.
            let link = state.sheet.links.text.or(state.sheet.links.line).unwrap_or(0);
            if state.cx.sheets.number(link, "VerticalAlign").is_some_and(|shown| same(shown, value)) {
                return Ok(());
            }
            value
        }
        None if said.height.is_none() => 0.0,
        None => return Ok(()),
    };
    r.take_cells(1)?;
    state.sheet.cells.insert(CellName::new("VerticalAlign"), cells::plain(value));
    r.take_items(1)?;
    if value == 0.0 {
        state.sc.index.note_top_words(state.id);
    }
    Ok(())
}

/// Gives a shape whose words fit its contour the top of its height and no margin at its sides, where LibreOffice has them: cells of the shape's own, worked out on every read and no data of
/// DiaCraft's. A shape that DiaCraft drew ([`names::marks_drawn`]) keeps what it says.
fn fit_the_contour(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    if is_drawn_by_us(state) || !state.shape.text.as_deref().is_some_and(has_words) {
        return Ok(());
    }
    r.take_cells(3)?;
    for name in ["VerticalAlign", "LeftMargin", "RightMargin"] {
        state.sheet.cells.insert(CellName::new(name), cells::plain(0.0));
    }
    r.take_items(1)?;
    state.sc.index.note_top_words(state.id);
    Ok(())
}

/// Whether the shape's own style holds the data of a shape that DiaCraft drew.
fn is_drawn_by_us(state: &ShapeRead<'_, '_, '_, '_>) -> bool {
    state.graphic.and_then(|at| state.cx.set.get(at)).is_some_and(|style| !style.common && style.dia.drawn)
}

/// Whether the words of the shape have a place along its height that LibreOffice starts at the top: not those of a line, of a connector, of a group's face,
/// of a picture or of an object.
fn takes_a_height(state: &ShapeRead<'_, '_, '_, '_>) -> bool {
    match state.kind {
        Kindof::Line | Kindof::Connector | Kindof::Group | Kindof::Object(_) => false,
        Kindof::Frame => matches!(state.shows, Some(FrameShows::Text(_))) || state.work.picture_words,
        _ => !is_face(state),
    }
}

/// Whether the shape is the face of a group.
fn is_face(state: &ShapeRead<'_, '_, '_, '_>) -> bool {
    state.graphic.and_then(|at| state.cx.set.get(at)).is_some_and(|style| !style.common && style.dia.face.is_some())
}

/// The kind of element that holds the shape's words; `None` where they are left as they are: a group's, on its face too, an object's that is kept, and those that DiaCraft put in a picture.
fn holder_of(state: &ShapeRead<'_, '_, '_, '_>) -> Option<Holder> {
    if state.object.is_some() || is_face(state) {
        return None;
    }
    match state.kind {
        Kindof::Custom => Some(Holder::Custom),
        Kindof::Frame => (matches!(state.shows, Some(FrameShows::Text(_))) || state.work.picture_words).then_some(Holder::TextBox),
        Kindof::Connector => Some(Holder::Connector),
        Kindof::Group | Kindof::Object(_) => None,
        _ => Some(Holder::Plain),
    }
}

/// The shape's mirrors, left to right and top to bottom.
fn flips_of(state: &ShapeRead<'_, '_, '_, '_>) -> (bool, bool) {
    let flip = |name| number_of(&state.sheet, name) == Some(1.0);
    (flip("FlipX"), flip("FlipY"))
}
