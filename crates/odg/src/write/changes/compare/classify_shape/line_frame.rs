//! What a save does for a two-ended shape that has another frame between the same two ends, as one whose width was typed over has.

use std::sync::Arc;

use diacraft_doc::{CellName, Sheet};

use super::super::{Home, Node, Pair, rounded};
use crate::ext::fingerprint::OutlineKind;
use crate::ext::line_cells::{FROM_THE_ENDS, is_from_the_ends};
use crate::ext::tier3::Natives;
use crate::write::elements::own;
use crate::write::splice::shapes::route::LineFrame;

/// The cells that say how large the frame of a line is and where in it the line's pin is, and nothing of where it is in its group. The others of a member are the save's own matter
/// ([`crate::ext::line_place::LinePlace`]).
pub(in crate::write::changes::compare) const SIZE_OF_THE_FRAME: [&str; 4] = ["Width", "Height", "LocPinX", "LocPinY"];

/// How far two numbers of a turn and a scale may be apart and be the same one.
const SAME_TURN: f64 = 1e-8;

/// **The cells of the frame that the two ends do not say ride in DiaCraft's data**, where they are other numbers than the baseline's: the local pin of a line whose width was typed over keeps its
/// formula, and the reader gives that formula the middle of the way between the ends.
pub(in crate::write::changes::compare) fn frame_cells(pair: &Pair<'_>, one_d: bool, delta: Option<own::Tier2Delta>) -> Option<own::Tier2Delta> {
    if !one_d {
        return delta;
    }
    let of_the_page = pair.doc.home == Home::Page && !pair.moved;
    let names: &[&str] = if of_the_page { &FROM_THE_ENDS } else { &SIZE_OF_THE_FRAME };
    unsaid_by_the_ends(&pair.base.shape.sheet, &pair.doc.shape.sheet, names, delta)
}

/// `delta` with each cell of `names` that is another number in `now` than in `was` and that the two ends do not say in both.
fn unsaid_by_the_ends(was: &Arc<Sheet>, now: &Arc<Sheet>, names: &[&str], delta: Option<own::Tier2Delta>) -> Option<own::Tier2Delta> {
    if Arc::ptr_eq(was, now) {
        return delta;
    }
    let differs = |name: &str| match (was.cell(name).is_some(), own::cell_number(was, name), own::cell_number(now, name)) {
        (true, Some(old), Some(new)) => !rounded(old, new),
        _ => false,
    };
    let mut carried = delta;
    for name in names.iter().filter(|name| differs(name) && !(is_from_the_ends(was, name) && is_from_the_ends(now, name))) {
        let key = CellName::new(name);
        if let Some(cell) = now.cells.get(&key) {
            own::carry(carried.get_or_insert_default(), &key, Some(cell));
        }
    }
    carried
}

/// Whether the frame that draws the two-ended shape is another on the page than the baseline's: its map, or its size, which the rows of its geometry may be measured by. The two ends may be where they
/// were.
pub(in crate::write::changes::compare) fn is_reframed(was: &Node<'_>, now: &Node<'_>) -> bool {
    let (b, d) = (&was.shape.sheet, &now.shape.sheet);
    if Arc::ptr_eq(b, d) && was.outer == now.outer {
        return false;
    }
    let size = |name: &str| match (own::cell_number(b, name), own::cell_number(d, name)) {
        (Some(was), Some(now)) => !rounded(was, now),
        (was, now) => was.is_some() != now.is_some(),
    };
    let map = |node: &Node<'_>| LineFrame::of(&node.shape.sheet, &node.outer).map(|frame| frame.map());
    let moved = match (map(was), map(now)) {
        (Some(p), Some(q)) => {
            let turned = [(p.a, q.a), (p.b, q.b), (p.c, q.c), (p.d, q.d)].iter().any(|(p, q)| (p - q).abs() > SAME_TURN);
            turned || !rounded(p.e, q.e) || !rounded(p.f, q.f)
        }
        (p, q) => p.is_some() != q.is_some(),
    };
    moved || size("Width") || size("Height")
}

/// Whether the file has the shape as the outline it draws, a `draw:polyline` or a `draw:path`.
pub(in crate::write::changes::compare) fn is_outlined(natives: Option<&Natives>) -> bool {
    natives.and_then(|natives| natives.outline).is_some_and(|outline| matches!(outline.kind, OutlineKind::Path | OutlineKind::Points))
}

/// Whether the outline that the file has a two-ended shape as is drawn elsewhere now, wherever its ends are: its frame is another on the page ([`is_reframed`]).
pub(in crate::write::changes::compare) fn is_drawn_elsewhere(pair: &Pair<'_>) -> bool {
    is_outlined(pair.natives.as_ref()) && is_reframed(pair.base, pair.doc)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/changes/compare/classify_shape/line_frame/tests.rs"]
mod tests;
