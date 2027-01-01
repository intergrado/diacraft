//! What a move takes along besides the shapes it names, for the picture of a drag: all that the release moves with them, and where each goes.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::{MoveLock, left_of};
use crate::draw::connect::attached;
use crate::draw::container::glued_at_both_ends;
use crate::draw::data_graphic;
use crate::draw::guard_hold::Guarded;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scan;
use crate::draw::shapes::MovePlan;

/// Where an inch to the right and an inch up take a shape that no lock holds.
pub(super) const FREE: [P; 2] = [(1.0, 0.0), (0.0, 1.0)];

/// The shapes that a move of `ids` takes along and that it does not name, each with where an inch to the right and an inch up on the page take it. **This is the one place that says what goes along
/// in the picture of a drag**, and it asks the edits that move them:
///
/// * the members of a container, the items of a list and the callouts are the followers of the move's own plan ([`MovePlan`]). A connector with both ends glued is not among them: no cell of it is
///   written, and it goes or is laid anew by the shapes at its ends;
/// * what stands on a timeline, and the parts of a chart whose frame is moved, are those of `schedule::follow`;
/// * the events attached to an activity and the data graphics of a shape follow by their formulas. They are left out where a lock holds any shape of the move, since where they go is then their
///   shape's to say.
///
/// A move that would be refused takes along what stands on a timeline alone. With the shapes come the cells a guard keeps of the move.
pub(super) fn taken_along(doc: &Document, page: u32, ids: &[u32]) -> (Vec<(u32, [P; 2])>, Guarded) {
    let mut guarded = Guarded::default();
    let Ok(named) = scan::Named::of(doc, page, ids.iter().copied()) else { return (Vec::new(), guarded) };
    let mut moved: Vec<(u32, ShapeRef)> = ids.iter().filter_map(|id| Some((*id, named.get(*id)?.clone()))).collect();
    let mut known: HashSet<u32> = moved.iter().map(|(id, _)| *id).collect();
    let mut along: Vec<(u32, [P; 2])> = Vec::new();
    let mut is_free = true;
    if let (Ok(right), Ok(up)) = (MovePlan::of(doc, page, ids, FREE[0]), MovePlan::of(doc, page, ids, FREE[1])) {
        is_free = right.locked.is_empty() && up.locked.is_empty() && right.guarded.is_empty() && up.guarded.is_empty();
        guarded.merge(right.guarded);
        guarded.merge(up.guarded);
        // The rule is linear, so the two distances say where any other takes a shape. One that a guard leaves on either axis stays.
        let up: HashMap<u32, P> = up.paths.into_iter().skip(up.named).map(|(id, _, d)| (id, d)).collect();
        let glued = glued_at_both_ends(doc, page);
        for (id, at, right) in right.paths.into_iter().skip(right.named) {
            let Some(up) = up.get(&id).filter(|_| !glued.contains(&id) && known.insert(id)) else { continue };
            is_free &= [right, *up] == FREE;
            along.push((id, [right, *up]));
            moved.push((id, at));
        }
    }
    let reader = Reader::new(doc);
    for (id, at) in crate::schedule::follow::along(doc, page, &moved) {
        if !known.insert(id) {
            continue;
        }
        let lock = MoveLock::of(&reader, &SheetRef::Shape(at.clone()));
        let goes = FREE.map(|d| left_of(&reader, &at, lock, d));
        is_free &= goes == FREE;
        along.push((id, goes));
        moved.push((id, at));
    }
    if is_free {
        along.extend(by_formulas(doc, page, moved).into_iter().filter(|id| known.insert(*id)).map(|id| (id, FREE)));
    }
    (along, guarded)
}

/// The shapes that follow the shapes `moved` by their formulas, and those: the events attached to them and their data graphics.
fn by_formulas(doc: &Document, page: u32, moved: Vec<(u32, ShapeRef)>) -> Vec<u32> {
    let ids: Vec<u32> = moved.iter().map(|(id, _)| *id).collect();
    let events = attached::with_events(doc, page, &ids).and_then(|ids| scan::named(doc, page, &ids)).map(|(_, shapes)| shapes);
    let with_graphics = data_graphic::with_graphics(doc, page, events.unwrap_or(moved));
    with_graphics.map_or_else(|_| Vec::new(), |shapes| shapes.into_iter().map(|(id, _)| id).collect())
}
