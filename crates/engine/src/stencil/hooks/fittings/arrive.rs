//! When a drain part joins another: dropped with the pointer on a free end, or dropped or moved so that a free end of its own comes beside one.

use std::collections::HashSet;

use diacraft_doc::{Document, SheetRef};

use super::choose::own_end;
use super::cut::is_over_pipe;
use super::join::join;
use super::parts::{EndRef, MAX_CHAIN, Parts, find_part};
use super::take::How;
use super::{Arrived, Point};
use crate::draw::{Problem, Reader, fit_page, layers, units_per_inch};

/// How far from an end the pointer may be for the part it drops to join that end, in inches on paper.
pub(super) const ON_END: f64 = 0.15;

/// How far apart two ends may be to be joined, in inches on paper: as for ducts.
const BESIDE: f64 = 0.08;

/// The most parts that one edit joins: one that moves more joins none.
const MAX_ARRIVING: usize = 64;

/// The cells whose locks keep a part from being joined.
const LOCKS: [&str; 3] = ["LockMoveX", "LockMoveY", "LockRotate"];

/// The part `id`, just dropped on `page` with the pointer at `at`, joins the free end under the pointer, else one that an end of its own fell beside. With `fit` a page of Auto Size
/// grows to hold it where it went.
pub(in crate::stencil::hooks) fn dropped(doc: &mut Document, page: u32, id: u32, at: Point, fit: bool) -> Result<Arrived, Problem> {
    let mut arrived = Arrived::default();
    if !may_be_joined(doc, page, id) {
        return Ok(arrived);
    }
    let mut parts = Parts::read(doc, page, &[id]);
    let own = HashSet::from([id]);
    let under = parts.nearest_free(at, ON_END * units_per_inch(doc, page), &own);
    match under {
        Some((_, to)) => {
            let free: Vec<u32> = free_ends(&parts, id).map(|(number, _)| number).collect();
            if let Some(number) = own_end(parts.role(to), &free) {
                join(doc, page, &mut parts, ((id, number), to), How::OnEnd, &mut arrived);
            }
        }
        // A part that is cut into the pipe under the pointer joins no end beside it.
        None if is_over_pipe(doc, page, &parts, id, at) => {}
        None => beside(doc, page, &mut parts, id, &own, How::DroppedBeside, &mut arrived),
    }
    if fit && !arrived.fitted.is_empty() {
        fit_page(doc, page, &[id])?;
    }
    Ok(arrived)
}

/// The parts among `ids`, just moved on `page`, join the free ends that an end of theirs came beside. A part that was not moved stays, and so does one that is held by another still: it
/// went with that one.
pub(in crate::stencil::hooks) fn moved(doc: &mut Document, page: u32, ids: &[u32]) -> Arrived {
    let mut arrived = Arrived::default();
    // One more than may join tells that there are too many.
    let named: Vec<u32> = ids.iter().copied().filter(|id| find_part(doc, page, *id).is_some()).take(MAX_ARRIVING + 1).collect();
    if named.is_empty() || named.len() > MAX_ARRIVING {
        return arrived;
    }
    let mut parts = Parts::read(doc, page, &named);
    // What hangs on a part that was moved was moved with it.
    let mut went = parts.hanging_on(&named, usize::MAX).unwrap_or_default();
    went.extend(&named);
    for id in named {
        let is_held = parts.get(id).is_none_or(|part| part.holds_by.is_some());
        // A chain too long to follow counts as a loop.
        if is_held || parts.hanging_on(&[id], MAX_CHAIN).is_none() || !may_be_joined(doc, page, id) {
            continue;
        }
        beside(doc, page, &mut parts, id, &went, How::Moved, &mut arrived);
    }
    arrived
}

/// The free ends of the part `id`: their numbers and places.
fn free_ends(parts: &Parts, id: u32) -> impl Iterator<Item = (u32, Point)> {
    parts.get(id).into_iter().flat_map(|part| part.ends.iter()).filter(|end| end.is_free).map(|end| (end.number, end.place))
}

/// Joins the part `id` by the nearest pair of a free end of its own and one of a part that is not among `but`; a pipe by each of its ends.
fn beside(doc: &mut Document, page: u32, parts: &mut Parts, id: u32, but: &HashSet<u32>, how: How, arrived: &mut Arrived) {
    let near = BESIDE * units_per_inch(doc, page);
    let most = if parts.get(id).is_some_and(|part| part.is_pipe) { 2 } else { 1 };
    for _ in 0..most {
        let mut best: Option<(f64, EndRef, EndRef)> = None;
        for (number, place) in free_ends(parts, id) {
            if let Some((far, to)) = parts.nearest_free(place, near, but)
                && best.is_none_or(|(least, ..)| far < least)
            {
                best = Some((far, (id, number), to));
            }
        }
        let Some((_, own, to)) = best else { return };
        if !join(doc, page, parts, (own, to), how, arrived) {
            return;
        }
    }
}

/// Whether the shape `id` is a part that a join may move: at the top of the page, with no lock on its place or its turn, and on no locked layer.
pub(super) fn may_be_joined(doc: &Document, page: u32, id: u32) -> bool {
    let Some((at, _)) = find_part(doc, page, id) else { return false };
    let (reader, sheet) = (Reader::new(doc), SheetRef::Shape(at));
    LOCKS.iter().all(|lock| reader.number(&sheet, lock) == 0.0) && layers::first_locked(doc, page, &[id]).is_ok_and(|locked| locked.is_none())
}
