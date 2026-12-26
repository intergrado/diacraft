//! The items of a part's menu that join it without a pointer and let it go: Join to Nearest End, Join by Next End and Let Go. Each is one undo step, the step of the
//! menu item, and the rows that show them are the masters' own (`family_plumbing/menu.rs`).

use std::collections::HashSet;

use diacraft_doc::{Document, SheetRef};

use super::arrive::may_be_joined;
use super::choose::own_end;
use super::join::join;
use super::parts::{EndRef, MAX_CHAIN, Parts, find_part, named, names_one};
use super::take::How;
use super::{Arrived, Point, let_go, words};
use crate::draw::actions::{Handler, Teller};
use crate::draw::{Problem, units_per_inch, write_cells};

/// How far from an end of its own a free end may be for Join to Nearest End, in inches on paper.
const REACH: f64 = 2.0;

pub(crate) const JOIN_NEAREST: Teller = Teller { key: "dwv_join_nearest", word: "join_nearest", run: join_nearest };
pub(crate) const NEXT_END: Teller = Teller { key: "dwv_next_end", word: "next_end", run: next_end };
pub(crate) const LET_GO: Handler = Handler { key: "dwv_let_go", word: "let_go", run: let_go_of };

/// Joins the part to the free end that is nearest to one of its own, as a drop there would, within [`REACH`]; a pipe glues the nearest of its free ends. → what is said of the sizes.
fn join_nearest(doc: &mut Document, page: u32, id: u32) -> Result<Vec<String>, Problem> {
    may_join(doc, page, id)?;
    let mut parts = Parts::read(doc, page, &[id]);
    // What hangs on the part may not hold it; a chain too long to follow counts as a loop.
    let Some(mut but) = parts.hanging_on(&[id], MAX_CHAIN) else { return Err(Problem::bad(words::HELD_BY_THIS)) };
    but.insert(id);
    let reach = REACH * units_per_inch(doc, page);
    let free: Vec<(u32, Point)> =
        parts.get(id).into_iter().flat_map(|part| part.ends.iter()).filter(|end| end.is_free).map(|end| (end.number, end.place)).collect();
    let Some((own, to)) = nearest_pair(&parts, &free, reach, &but) else {
        let held = nearest_pair(&parts, &free, reach, &HashSet::from([id])).is_some();
        return Err(Problem::bad(if held { words::HELD_BY_THIS } else { words::NONE_NEAR }));
    };
    let Some(part) = parts.get(id) else { return Ok(Vec::new()) };
    let (number, how) = if part.is_pipe {
        (own, How::DroppedBeside)
    } else {
        let numbers: Vec<u32> = free.iter().map(|(number, _)| *number).collect();
        let Some(number) = own_end(parts.role(to), &numbers) else { return Err(Problem::bad(words::NONE_NEAR)) };
        (number, How::OnEnd)
    };
    joined(doc, page, &mut parts, ((id, number), to), how)
}

/// The pair of an end of `free` and an end of a part that is not among `but` that are nearest to each other, at most `reach` apart.
fn nearest_pair(parts: &Parts, free: &[(u32, Point)], reach: f64, but: &HashSet<u32>) -> Option<(u32, EndRef)> {
    let mut best: Option<(f64, u32, EndRef)> = None;
    for (number, place) in free {
        if let Some((far, to)) = parts.nearest_free(*place, reach, but)
            && best.is_none_or(|(least, ..)| far < least)
        {
            best = Some((far, *number, to));
        }
    }
    best.map(|(_, number, to)| (number, to))
}

/// Moves a joined part round its place: it is held there by the next of its own ends that is free, in the order of its ends.
fn next_end(doc: &mut Document, page: u32, id: u32) -> Result<Vec<String>, Problem> {
    may_join(doc, page, id)?;
    let mut parts = Parts::read(doc, page, &[id]);
    let Some((part, hold)) = parts.get(id).and_then(|part| Some((part, part.holds_by?))) else { return Err(Problem::bad(words::NOT_JOINED)) };
    let free = |after: bool| part.ends.iter().filter(move |end| end.is_free && (end.number > hold.own) == after).map(|end| end.number);
    let Some(next) = free(true).chain(free(false)).next() else { return Err(Problem::bad(words::NO_OTHER_END)) };
    joined(doc, page, &mut parts, ((id, next), (hold.by, hold.end)), How::Moved)
}

/// The join of `own` to `to`, and what is said of it; a join that could not be made refuses the item in those words.
fn joined(doc: &mut Document, page: u32, parts: &mut Parts, pair: (EndRef, EndRef), how: How) -> Result<Vec<String>, Problem> {
    let mut arrived = Arrived::default();
    if join(doc, page, parts, pair, how, &mut arrived) {
        return Ok(arrived.notes);
    }
    let why = arrived.notes.into_iter().next().unwrap_or_else(|| words::NONE_NEAR.to_owned());
    Err(Problem::bad(why))
}

/// Refuses a part that a join may not move.
fn may_join(doc: &Document, page: u32, id: u32) -> Result<(), Problem> {
    if may_be_joined(doc, page, id) { Ok(()) } else { Err(Problem::bad(words::PART_LOCKED)) }
}

/// The part lets go of the one that holds it, where it stands (without a move).
fn let_go_of(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let writes = {
        let Some((at, shape)) = find_part(doc, page, id) else { return Ok(()) };
        let Some(by) = named(&shape).map(|hold| hold.by).or_else(|| names_one(&shape)) else { return Err(Problem::bad(words::NOT_JOINED)) };
        let_go::writes(&SheetRef::Shape(at), &shape, None, by)
    };
    write_cells(doc, writes)
}
