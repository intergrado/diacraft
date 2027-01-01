//! **A fitting dropped on a pipe is cut into it**, which is for the pipes of the drain stencil: the part takes the pipe's size, material and service,
//! the middle of its run goes to the pointer's place on the pipe's axis, its outlet looks to the pipe's lower end, the pipe stops at its near face and a copy of the pipe runs on from its
//! far face to where the first ended. All of it is in the drop's one undo step, and where it cannot be done the pipe is as it was and a note says why.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, CellEdit, Document, SheetRef, Value};
use diacraft_units::{Quantity, Unit};

use super::arrive::{ON_END, may_be_joined};
use super::choose::{Role, swapped, turn};
use super::facing::facing;
use super::join::held_by;
use super::parts::{Hold, Part, Parts, find_part, text};
use super::take::{CellChange, How, end_words, taken};
use super::{Point, words};
use crate::draw::connector_split::distance;
use crate::draw::{
    End as LineEnd, EndGlue, Problem, Reader, Which, connector_info, duplicate_shapes, layers, protect, reconnect_connector, settle, units_per_inch,
    write_cells, write_quantity,
};
use crate::schedule::parts::{length, prop, user};
use crate::stencil::hooks::Split;

/// The kinds of part that are cut into a pipe.
const CUT: [&str; 8] =
    ["sanitary-tee", "double-sanitary-tee", "vent-tee", "test-tee", "wye", "double-wye", "combination-wye-eighth-bend", "coupling"];

/// How near a pipe the pointer must be, in inches on paper, where half of the pipe's width is less.
const ON_PIPE: f64 = 0.08;

/// How much two ends may differ in height, as a share of the pipe's length, and still be at one height.
const LEVEL: f64 = 1e-6;

/// A pipe of the page and the places of its two ends.
struct Pipe {
    id: u32,
    begin: Point,
    end: Point,
}

/// Whether the part `id` is one that is cut into a pipe under the point `at`: it then joins no end beside it.
pub(super) fn is_over_pipe(doc: &Document, page: u32, parts: &Parts, id: u32, at: Point) -> bool {
    parts.get(id).is_some_and(is_cut_in) && pipe_under(doc, page, parts, at).is_some()
}

/// Cuts the part `id`, dropped on `page` with the pointer at `at`, into the pipe under it, with new `ID`s above `above`. `Ok(None)` when it is no part that is cut in, the pointer is on
/// no pipe or on a free end; an error says why it cannot be done, and the document is as it was.
pub(in crate::stencil::hooks) fn cut_pipe(doc: &mut Document, page: u32, id: u32, at: Point, above: u32) -> Result<Option<Split>, Problem> {
    if !may_be_joined(doc, page, id) {
        return Ok(None);
    }
    let parts = Parts::read(doc, page, &[id]);
    let near_end = ON_END * units_per_inch(doc, page);
    if parts.nearest_free(at, near_end, &HashSet::from([id])).is_some() {
        return Ok(None);
    }
    let Some(part) = parts.get(id).filter(|part| is_cut_in(part)) else { return Ok(None) };
    let Some(pipe) = pipe_under(doc, page, &parts, at) else { return Ok(None) };
    // Both run ends must look somewhere, and the pipe must have the end whose size the part takes.
    let has_run = [1, 2].iter().all(|number| parts.end((part.id, *number)).is_some_and(|end| end.direction.is_some()));
    if !has_run || parts.end((pipe.id, 1)).is_none() {
        return Ok(None);
    }
    let mut trial = doc.clone();
    let split = cut_into(&mut trial, page, &parts, (part, &pipe), at, above)?;
    *doc = trial;
    Ok(Some(split))
}

fn is_cut_in(part: &Part) -> bool {
    CUT.contains(&part.kind.as_str())
}

/// The nearest pipe whose axis the point `at` is on: within half its width, or [`ON_PIPE`] on paper if that is more.
fn pipe_under(doc: &Document, page: u32, parts: &Parts, at: Point) -> Option<Pipe> {
    let reader = Reader::new(doc);
    let paper = ON_PIPE * units_per_inch(doc, page);
    let mut best: Option<(f64, Pipe)> = None;
    for part in parts.all().iter().filter(|part| part.is_pipe) {
        let sheet = SheetRef::Shape(part.at.clone());
        let place = |x: &str, y: &str| (reader.number(&sheet, x), reader.number(&sheet, y));
        let (begin, end) = (place("BeginX", "BeginY"), place("EndX", "EndY"));
        let far = distance(at, begin, end);
        let reach = (reader.number(&sheet, "Height").abs() / 2.0).max(paper) + 1e-9;
        if far <= reach && best.as_ref().is_none_or(|(least, _)| far < *least) {
            best = Some((far, Pipe { id: part.id, begin, end }));
        }
    }
    best.map(|(_, pipe)| pipe)
}

/// The cut itself, on a copy of the drawing that an error drops.
fn cut_into(doc: &mut Document, page: u32, parts: &Parts, (part, pipe): (&Part, &Pipe), at: Point, above: u32) -> Result<Split, Problem> {
    if !may_move_ends(doc, page, pipe.id) {
        return Err(Problem::bad(words::PIPE_LOCKED));
    }
    take_data(doc, page, parts, part, pipe)?;
    // The outlet looks to the lower end of the pipe on the page, and to its end when both are at one height.
    let (run_x, run_y) = (pipe.end.0 - pipe.begin.0, pipe.end.1 - pipe.begin.1);
    let long = run_x.hypot(run_y);
    let begin_is_low = run_y > LEVEL * long;
    let down = if long > 0.0 {
        let sign = if begin_is_low { -1.0 } else { 1.0 };
        (sign * run_x / long, sign * run_y / long)
    } else {
        (0.0, -1.0)
    };
    face(doc, page, part, down)?;
    stand(doc, page, part, pipe, at)?;
    // End 1 looks down the pipe, so it is the face nearer the pipe's begin only where the begin is the lower end.
    let near = if begin_is_low { 1 } else { 2 };
    let added = run_on(doc, page, pipe, (part.id, near), above)?;
    hold_again(doc, page, parts, (pipe.id, added))?;
    Ok(Split { cut: pipe.id, added })
}

/// Whether both ends of the pipe `id` may be moved: no locked layer and no locked end.
fn may_move_ends(doc: &Document, page: u32, id: u32) -> bool {
    layers::first_locked(doc, page, &[id]).is_ok_and(|locked| locked.is_none())
        && [true, false].into_iter().all(|begin| protect::end_refusal(doc, page, id, begin).is_ok_and(|refused| refused.is_none()))
}

/// Writes the cells `writes` and settles what reads them in the part `id`.
fn apply(doc: &mut Document, page: u32, id: u32, writes: Vec<CellChange>) -> Result<(), Problem> {
    if writes.is_empty() {
        return Ok(());
    }
    let before = doc.clone();
    write_cells(doc, writes)?;
    settle(doc, &before, page, &[id], &[])
}

/// The part takes the size, the material and the service of the pipe; a size it does not have stops the cut.
fn take_data(doc: &mut Document, page: u32, parts: &Parts, part: &Part, pipe: &Pipe) -> Result<(), Problem> {
    let writes = {
        let reader = Reader::new(doc);
        let Some(wanted) = parts.end((pipe.id, 1)).map(|end| end.size) else { return Ok(()) };
        let Some(taken) = taken(&reader, parts, (part.id, 1), (pipe.id, 1), How::DroppedBeside) else { return Ok(()) };
        if taken.drawn.run != wanted {
            return Err(Problem::bad(words::no_size_to_cut(&name_of(&reader, part), &end_words(&reader, parts, (pipe.id, 1), wanted))));
        }
        taken.writes
    };
    apply(doc, page, part.id, writes)
}

/// What the part is called, as its data says it.
fn name_of(reader: &Reader<'_>, part: &Part) -> String {
    text(reader, &SheetRef::Shape(part.at.clone()), &prop("Type")).unwrap_or_default()
}

/// Turns the part so that its outlet looks along `down`, and swaps its sides so that its branches look up.
fn face(doc: &mut Document, page: u32, part: &Part, down: Point) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(part.at.clone());
    let up = (-down.0, -down.1);
    let swap = {
        let reader = Reader::new(doc);
        let now = reader.addr_number(&sheet, &user("Swap")) != 0.0;
        let Some(outlet) = facing(&reader, &sheet, 1) else { return Ok(()) };
        let branches: Vec<(Role, Point)> =
            part.ends.iter().filter(|end| end.number > 2).filter_map(|end| Some((Role::Inlet, facing(&reader, &sheet, end.number)?))).collect();
        let side = swapped(now, outlet, up, &branches);
        (side != now).then_some(side)
    };
    if let Some(side) = swap {
        let value = CellEdit::Value(Value::from_text(if side { "1" } else { "0" }));
        apply(doc, page, part.id, vec![(sheet.clone(), user("Swap"), value)])?;
    }
    let angle = {
        let reader = Reader::new(doc);
        let Some(outlet) = facing(&reader, &sheet, 1) else { return Ok(()) };
        turn(outlet, up)
    };
    let before = doc.clone();
    write_quantity(doc, &sheet, "Angle", &Quantity::new(angle, Unit::Radian))?;
    settle(doc, &before, page, &[part.id], &[])
}

/// Moves the part so that the middle of its run is at the place of `at` on the pipe's axis; a run that does not fit between that place and each end stops the cut.
fn stand(doc: &mut Document, page: u32, part: &Part, pipe: &Pipe, at: Point) -> Result<(), Problem> {
    let writes = {
        let reader = Reader::new(doc);
        let points = reader.connection_points_within(&part.at, 8).unwrap_or_default();
        let place = |index: u32| points.iter().find(|point| point.index == index).map(|point| (point.x, point.y));
        let (Some(one), Some(two)) = (place(0), place(1)) else { return Ok(()) };
        let middle = ((one.0 + two.0) / 2.0, (one.1 + two.1) / 2.0);
        let half = (one.0 - two.0).hypot(one.1 - two.1) / 2.0;
        let (run_x, run_y) = (pipe.end.0 - pipe.begin.0, pipe.end.1 - pipe.begin.1);
        let squared = run_x * run_x + run_y * run_y;
        let along = if squared > 0.0 { ((at.0 - pipe.begin.0) * run_x + (at.1 - pipe.begin.1) * run_y) / squared } else { 0.0 };
        let along = along.clamp(0.0, 1.0);
        let foot = (pipe.begin.0 + along * run_x, pipe.begin.1 + along * run_y);
        let fits = |end: Point| (foot.0 - end.0).hypot(foot.1 - end.1) >= half - 1e-9;
        if !(fits(pipe.begin) && fits(pipe.end)) {
            return Err(Problem::bad(words::too_short(&name_of(&reader, part))));
        }
        let sheet = SheetRef::Shape(part.at.clone());
        [("PinX", foot.0 - middle.0), ("PinY", foot.1 - middle.1)]
            .into_iter()
            .map(|(cell, by)| (sheet.clone(), CellAddr::direct(cell), CellEdit::Cell(length(reader.number(&sheet, cell) + by))))
            .collect()
    };
    apply(doc, page, part.id, writes)
}

/// The pipe stops at the near face, the end `near` of the part, and a copy of it runs from the far face to where the pipe ended, glued there as it was. → the copy's `ID`.
fn run_on(doc: &mut Document, page: u32, pipe: &Pipe, (part, near): (u32, u32), above: u32) -> Result<u32, Problem> {
    let old_end = connector_info(doc, page, pipe.id).end;
    let pasted = duplicate_shapes(doc, page, &[pipe.id], (0.0, 0.0), above)?;
    let added = *pasted.ids.first().ok_or_else(|| Problem::failed("the copy of the pipe was not made"))?;
    // The ends of the part are counted from 0 by the glue: the near face is one of the two, the far one the other.
    let face = |number: u32| LineEnd::Shape { id: part, point: Some(number.saturating_sub(1)) };
    let target = match old_end {
        Some(EndGlue::Point { shape, index }) => LineEnd::Shape { id: shape, point: Some(index) },
        Some(EndGlue::Whole { shape }) => LineEnd::Shape { id: shape, point: None },
        None => LineEnd::Point { x: pipe.end.0, y: pipe.end.1 },
    };
    reconnect_connector(doc, page, pipe.id, Which::End, &face(near))?;
    reconnect_connector(doc, page, added, Which::Begin, &face(3_u32.saturating_sub(near)))?;
    reconnect_connector(doc, page, added, Which::End, &target)?;
    Ok(added)
}

/// The parts that held by formulas on the end of the pipe `cut` hold the copy `added` now, which has that end.
fn hold_again(doc: &mut Document, page: u32, parts: &Parts, (cut, added): (u32, u32)) -> Result<(), Problem> {
    let Some((added_at, _)) = find_part(doc, page, added) else { return Ok(()) };
    let mut ids = Vec::new();
    let writes: Vec<CellChange> = {
        let reader = Reader::new(doc);
        let held = parts.all().iter().filter_map(|part| match part.holds_by {
            Some(Hold { own, by, end: 1 }) if by == cut => Some((part, own)),
            _ => None,
        });
        let again = |(part, own): (&Part, u32)| {
            let cells = held_by(&reader, (&part.at, own, false), (added, &added_at, 1))?;
            ids.push(part.id);
            Some(cells)
        };
        held.filter_map(again).flatten().collect()
    };
    if writes.is_empty() {
        return Ok(());
    }
    let before = doc.clone();
    write_cells(doc, writes)?;
    settle(doc, &before, page, &ids, &[])
}
