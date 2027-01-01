//! The margins of the words of a shape whose styles leave a padding out: those of LibreOffice, a reader default worked out
//! again on every read and no data of DiaCraft's. The root keeps DiaCraft's own, for the shapes that a person draws afterwards.
//!
//! **The chain that names a margin** is the shape's own style and its parents, then `standard` where the chain came to no common graphic style. Each side
//! is by itself: the nearest style of the chain that names it wins. Where the chain came to a common graphic style, the default graphic style counts next,
//! and then no margin; where it came to none, the default graphic style does not count.

use diacraft_doc::{Cell, CellName};

use super::super::FrameShows;
use super::super::shape_read::has_words;
use super::super::shape_state::ShapeRead;
use super::{is_drawn_by_us, is_face};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::elements::shapes::Kindof;
use crate::read::styling::props::{Serves, TURNS, View, padding};
use crate::read::styling::styles::P;
use crate::read::styling::words::unstated_margin;
use crate::read::values::cells;
use crate::write::markup::lengths::same;

/// The margin cells that LibreOffice gives a shape with words, where the cells and the style sheets of the model give another. `down` says that the words run
/// from top to bottom, whose paddings have turned.
pub(super) fn give(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, down: bool) -> Result<(), OdgError> {
    if !takes_margins(state) || is_drawn_by_us(state) || !state.shape.text.as_deref().is_some_and(has_words) {
        return Ok(());
    }
    let (view, reached) = chain(r, state)?;
    // A margin that no cell of the shape says comes from the style sheet of its words, and the root after that.
    let link = state.sheet.links.text.or(state.sheet.links.line).unwrap_or(0);
    let mut given = 0;
    for (side_bit, (name, turned, level)) in TURNS.into_iter().enumerate() {
        let side = if down { turned } else { level };
        let value = padding(r, &view, side).unwrap_or_else(|| unstated(side, reached));
        let held = state.sheet.cells.get(name).and_then(number_of);
        let shown = held.or_else(|| state.cx.sheets.number(link, name));
        if shown.zip(number_of(&value)).is_some_and(|(shown, wanted)| same(shown, wanted)) {
            continue;
        }
        r.take_cells(1)?;
        state.sheet.cells.insert(CellName::new(name), value);
        given |= 1 << side_bit;
    }
    if given != 0 {
        r.take_items(1)?;
        state.sc.index.note_default_margins(state.id, given);
    }
    Ok(())
}

/// The styles of the shape's chain, the default graphic style among them only where the chain reached a common style, and whether it did.
fn chain<'c>(r: &mut Reader, state: &mut ShapeRead<'_, 'c, '_, '_>) -> Result<(View<'c>, bool), OdgError> {
    let cx = &mut *state.cx;
    let set = cx.set;
    let standard = set.standard_after(r, state.graphic);
    let linked = state.graphic.and_then(|at| cx.res.link(r, set, at));
    let reached = linked.is_some() || standard.is_some();
    let mut layers = Vec::new();
    for at in [state.graphic, standard].into_iter().flatten() {
        layers.push((cx.res.resolved(r, set, at)?, Serves::All));
    }
    if reached {
        layers.extend(cx.sheets.defaults.iter().cloned());
    }
    Ok((View { set, layers }, reached))
}

fn unstated(side: P, reached: bool) -> Cell {
    let across = matches!(side, P::PaddingLeft | P::PaddingRight);
    cells::length(unstated_margin(across, reached), Some("CM"))
}

fn number_of(cell: &Cell) -> Option<f64> {
    cell.value.as_ref()?.number()
}

/// Whether the words of the shape have margins of their own: not those of a line or a connector (item 3), of a group, its face among them, of an object, but a caption's, nor of the
/// words that DiaCraft put in a picture.
fn takes_margins(state: &ShapeRead<'_, '_, '_, '_>) -> bool {
    match state.kind {
        Kindof::Line | Kindof::Connector | Kindof::Group => false,
        Kindof::Object(name) => name == "caption",
        Kindof::Frame => matches!(state.shows, Some(FrameShows::Text(_))) || state.work.picture_words,
        _ => !is_face(state),
    }
}
