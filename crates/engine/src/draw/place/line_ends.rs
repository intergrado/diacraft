//! The ends and the length of a line or a connector, typed: what the Size & Position window's Begin X, Begin Y, End X, End Y and Length fields send
//! (`docs/commands/shapes.md` "The ends and the length of a line").
//!
//! [`set_end`] puts one end at a place on the page ("Resize a 1-D shape by its
//! endpoints"); [`set_length`] moves the free end along the line (as ROTATE-1D-1 turns it). Both take several lines at once ([`set_end_of_each`], [`set_length_of_each`]),
//! and both are the move of `connector.reconnect` to a point
//! ([`reconnect_unsettled`]): the end's cells become plain places, `Width`, `Angle` and the pin follow (a cell that holds a number only is written,
//! [`follow_ends`]), the route and the label are made again, a hand edit is undone, and the place is carried
//! into the groups' frame. A glued end is refused in words:
//! a plain write would break its glue. **The locks** (`draw/protect.rs`): `LockBegin`, `LockEnd`, and `LockWidth` for either
//! end, refuse in words. Auto Size is the command's (`draw::fit_page`, in the same undo step).
//!
//! **A `GUARD` holds its own cell** and nothing is said: of an end's two cells a kept one stays and the other goes to its place; an end with a kept cell takes no
//! glue (the glue would write both). [`move_kept_end`] is that move for `connector.reconnect`.

use diacraft_doc::{CellAddr, CellEdit, Document, SheetRef, Value};

use crate::draw::arrange::{SAME_PLACE, apply, glued_ends};
use crate::draw::connectors::{End, Which, reconnect_unsettled, set_glue};
use crate::draw::drop_scale::exact_length;
use crate::draw::guard_hold::{self, Guarded};
use crate::draw::hand::HAND_EDITED;
use crate::draw::pen::oned::follow_ends;
use crate::draw::place::scan;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::settle::settle;
use crate::draw::{MAX_COORD, Problem, checked, require_shape, write_cells};

/// One end of a line put somewhere: the line, the end and the place in its parent's frame.
struct Move {
    id: u32,
    sheet: SheetRef,
    which: Which,
    to: P,
    /// Which of the end's two cells a guard keeps (x, y): the place has the cell's own value on that axis.
    kept: (bool, bool),
}

/// What several lines given together came to: how many moved, the words of each that was passed over, and the cells a guard kept.
#[derive(Debug, Default)]
pub struct Several {
    pub changed: usize,
    pub passed: Vec<String>,
    pub guarded: Guarded,
}

/// The words for an end that is glued.
fn glued_words(id: u32, which: Which) -> String {
    let end = if which == Which::Begin { "begin" } else { "end" };
    format!(
        crate::said!(
            // i18n: end = begin | end
            "the {end} of shape {id} is glued to a shape and follows it: move the shape, or take the glue off with connector.reconnect to a place first"
        ),
        end = end,
        id = id
    )
}

/// `target`, where an end of line `id` is let go, as the line's cells hold it: a free place is given on the page and is carried down through the groups the line is in.
/// A place at a shape names the shape, and its glue works the cells out.
pub(crate) fn end_in_frame(doc: &Document, page: u32, id: u32, target: End) -> End {
    let (End::Point { x, y }, Ok(at)) = (target, require_shape(doc, page, id)) else { return target };
    let (x, y) = Reader::new(doc).point_from_page(&at, (x, y));
    End::Point { x, y }
}

/// The ends of shape `id` in its parent's frame (where the cells hold them) and its parent's frame to the page, for a shape that is a line.
fn line_of(doc: &Document, page: u32, id: u32) -> Result<(SheetRef, diacraft_doc::ShapeRef, P, P), Problem> {
    let at = require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let reader = Reader::new(doc);
    if !reader.is_one_d(&sheet) {
        return Err(Problem::bad(format!("shape {id} is not a line or a connector")));
    }
    let end = |x: &str, y: &str| (reader.number(&sheet, x), reader.number(&sheet, y));
    let ends = (end("BeginX", "BeginY"), end("EndX", "EndY"));
    Ok((sheet, at, ends.0, ends.1))
}

/// Puts the end `which` of line `id` at (`x`, `y`) on the page, in the page's drawing units; a coordinate left out keeps its place.
/// → whether anything changed: an end that is at the place already is left alone. An end that is glued is an error.
pub fn set_end(doc: &mut Document, page: u32, id: u32, which: Which, x: Option<f64>, y: Option<f64>) -> Result<bool, Problem> {
    Ok(set_one_end(doc, page, id, which, (x, y))?.changed > 0)
}

/// [`set_end`], with the cells a guard kept.
pub(crate) fn set_one_end(doc: &mut Document, page: u32, id: u32, which: Which, at: (Option<f64>, Option<f64>)) -> Result<Several, Problem> {
    let wanted = end_wanted(at.0, at.1)?;
    one(doc, page, |doc, guarded| plan_end(doc, page, id, which, wanted, guarded))
}

/// [`set_end`] for each line named, each keeping the other coordinate of its end, in one go. A line whose end is glued or
/// locked is passed over, and when none moves and some were passed over, the first one's words are the error.
pub fn set_end_of_each(doc: &mut Document, page: u32, ids: &[u32], which: Which, x: Option<f64>, y: Option<f64>) -> Result<Several, Problem> {
    let wanted = end_wanted(x, y)?;
    several(doc, page, ids, |doc, id, guarded| plan_end(doc, page, id, which, wanted, guarded))
}

/// Gives line `id` the length `length`, in the page's drawing units, keeping its direction and the end that stays. → whether
/// anything changed: a line of that length already is left alone. A length of 0 or less, and a line with both ends glued, are errors.
pub fn set_length(doc: &mut Document, page: u32, id: u32, length: f64) -> Result<bool, Problem> {
    Ok(set_one_length(doc, page, id, length)?.changed > 0)
}

/// [`set_length`], with the cells a guard kept.
pub(crate) fn set_one_length(doc: &mut Document, page: u32, id: u32, length: f64) -> Result<Several, Problem> {
    let length = length_wanted(length)?;
    one(doc, page, |doc, guarded| plan_length(doc, page, id, length, guarded))
}

/// [`set_length`] for each line named, each keeping its own direction and the end that stays. A line glued at both ends, or
/// locked, is passed over, and when none moves and some were passed over, the first one's words are the error.
pub fn set_length_of_each(doc: &mut Document, page: u32, ids: &[u32], length: f64) -> Result<Several, Problem> {
    let length = length_wanted(length)?;
    several(doc, page, ids, |doc, id, guarded| plan_length(doc, page, id, length, guarded))
}

/// Moves the end `which` of line `id` to `target` (drawing units on the page, as [`end_in_frame`] takes it) where a `GUARD` keeps a cell of that end: each cell goes for itself, and
/// the end takes no glue. → whether anything moved.
pub(crate) fn move_kept_end(doc: &mut Document, page: u32, id: u32, which: Which, target: P, guarded: &mut Guarded) -> Result<bool, Problem> {
    let (sheet, at, begin, finish) = line_of(doc, page, id)?;
    let cells = if which == Which::Begin { begin } else { finish };
    let asked = Reader::new(doc).point_from_page(&at, target);
    let (to, kept) = hold_end(&Reader::new(doc), &sheet, id, which, (cells, asked), guarded);
    if same_place(to, cells) {
        return Ok(false);
    }
    apply_moves(doc, page, &[Move { id, sheet, which, to, kept }])?;
    Ok(true)
}

/// Whether a `GUARD` keeps a cell of the end `which` of line `id`.
pub(crate) fn end_is_kept(doc: &Document, page: u32, id: u32, which: Which) -> bool {
    let Ok(at) = require_shape(doc, page, id) else { return false };
    let (reader, sheet) = (Reader::new(doc), SheetRef::Shape(at));
    reader.is_one_d(&sheet) && [which.x_cell(), which.y_cell()].iter().any(|cell| guard_hold::keeps(&reader, &sheet, cell))
}

/// Where an end goes that stands at `cells` and is asked to `asked`, both in the line's parent's frame, with the cells a guard keeps held and noted. → the place, and which cells are kept.
fn hold_end(reader: &Reader<'_>, sheet: &SheetRef, id: u32, which: Which, (cells, asked): (P, P), guarded: &mut Guarded) -> (P, (bool, bool)) {
    let kept = (guard_hold::keeps(reader, sheet, which.x_cell()), guard_hold::keeps(reader, sheet, which.y_cell()));
    for (name, kept, goes) in [(which.x_cell(), kept.0, asked.0 - cells.0), (which.y_cell(), kept.1, asked.1 - cells.1)] {
        if kept && goes.abs() > SAME_PLACE {
            guarded.add(id, name);
        }
    }
    let to = (if kept.0 { cells.0 } else { asked.0 }, if kept.1 { cells.1 } else { asked.1 });
    (to, kept)
}

/// Whether two places are one.
fn same_place(a: P, b: P) -> bool {
    (a.0 - b.0).abs() <= SAME_PLACE && (a.1 - b.1).abs() <= SAME_PLACE
}

/// Plans one move and makes it: a refusal is the error.
fn one(doc: &mut Document, page: u32, plan: impl FnOnce(&Document, &mut Guarded) -> Result<Option<Move>, Problem>) -> Result<Several, Problem> {
    let mut guarded = Guarded::default();
    let Some(planned) = plan(doc, &mut guarded)? else { return Ok(Several { guarded, ..Several::default() }) };
    apply_moves(doc, page, &[planned])?;
    Ok(Several { changed: 1, passed: Vec::new(), guarded })
}

/// Plans a move for each line of `ids`, each once, and makes them together. A line the plan refuses for the state of the drawing is passed
/// over; a fault of the call (a shape that is not there or is no line) stops it.
fn several(
    doc: &mut Document,
    page: u32,
    ids: &[u32],
    plan: impl Fn(&Document, u32, &mut Guarded) -> Result<Option<Move>, Problem>,
) -> Result<Several, Problem> {
    let mut moves = Vec::new();
    let mut passed = Vec::new();
    let mut guarded = Guarded::default();
    for id in scan::distinct(ids) {
        match plan(doc, id, &mut guarded) {
            Ok(Some(planned)) => moves.push(planned),
            Ok(None) => {}
            Err(problem) if problem.bad_params => return Err(problem),
            Err(problem) => passed.push(problem.message),
        }
    }
    // A line a guard holds is no error, whatever else was passed over.
    if let Some(first) = passed.first().filter(|_| moves.is_empty() && guarded.is_empty()) {
        return Err(Problem::failed(first.clone()));
    }
    let changed = moves.len();
    if changed > 0 {
        apply_moves(doc, page, &moves)?;
    }
    Ok(Several { changed, passed, guarded })
}

/// The coordinates asked for an end, checked.
fn end_wanted(x: Option<f64>, y: Option<f64>) -> Result<(Option<f64>, Option<f64>), Problem> {
    if x.is_none() && y.is_none() {
        return Err(Problem::bad("give `x`, `y` or both"));
    }
    Ok((x.map(|v| checked("x", v)).transpose()?, y.map(|v| checked("y", v)).transpose()?))
}

/// The move that puts the end `which` of line `id` at `wanted`. `None` where it is there already, or a guard holds it there.
fn plan_end(
    doc: &Document,
    page: u32,
    id: u32,
    which: Which,
    wanted: (Option<f64>, Option<f64>),
    guarded: &mut Guarded,
) -> Result<Option<Move>, Problem> {
    let (sheet, at, begin, finish) = line_of(doc, page, id)?;
    let (begin_glued, end_glued) = glued_ends(doc, page, id);
    if if which == Which::Begin { begin_glued } else { end_glued } {
        return Err(Problem::failed(glued_words(id, which)));
    }
    // `LockBegin`, `LockEnd`, and a line's `LockWidth`, leave the end where it is.
    if let Some(refusal) = crate::draw::protect::end_refusal(doc, page, id, which == Which::Begin)? {
        return Err(refusal);
    }
    let reader = Reader::new(doc);
    let cells = if which == Which::Begin { begin } else { finish };
    // The place on the page with the coordinates given, and then in the frame the cells are in.
    let now = reader.parent_to_page(&at, cells);
    let asked = reader.point_from_page(&at, (wanted.0.unwrap_or(now.0), wanted.1.unwrap_or(now.1)));
    let (to, kept) = hold_end(&reader, &sheet, id, which, (cells, asked), guarded);
    Ok((!same_place(to, cells)).then_some(Move { id, sheet, which, to, kept }))
}

/// The length asked for, checked.
fn length_wanted(length: f64) -> Result<f64, Problem> {
    if !length.is_finite() || length <= 0.0 || length > MAX_COORD {
        return Err(Problem::bad(format!("`length` must be more than 0 and at most {MAX_COORD}")));
    }
    Ok(length)
}

/// The move that gives line `id` the length `length`. `None` where it has it already, or a guard holds the end that would move.
fn plan_length(doc: &Document, page: u32, id: u32, length: f64, guarded: &mut Guarded) -> Result<Option<Move>, Problem> {
    let (sheet, _, begin, finish) = line_of(doc, page, id)?;
    let (begin_glued, end_glued) = glued_ends(doc, page, id);
    if begin_glued && end_glued {
        return Err(Problem::failed(format!("both ends of shape {id} are glued: the shapes it joins set its length")));
    }
    let (dx, dy) = (finish.0 - begin.0, finish.1 - begin.1);
    let now = dx.hypot(dy);
    if (now - length).abs() <= SAME_PLACE {
        return Ok(None);
    }
    // The direction from the begin to the end; a line of no length has none by its ends and keeps its `Angle`.
    let direction = if now > SAME_PLACE {
        (dx / now, dy / now)
    } else {
        let angle = Reader::new(doc).number(&sheet, "Angle");
        (angle.cos(), angle.sin())
    };
    // The end that is not glued moves; with the end glued it is the begin, else the end.
    let (which, to) = if end_glued {
        (Which::Begin, (finish.0 - direction.0 * length, finish.1 - direction.1 * length))
    } else {
        (Which::End, (begin.0 + direction.0 * length, begin.1 + direction.1 * length))
    };
    let to = (checked("length", to.0)?, checked("length", to.1)?);
    // The end that moves is held by its own lock, and a line's `LockWidth` keeps its length.
    if let Some(refusal) = crate::draw::protect::end_refusal(doc, page, id, which == Which::Begin)? {
        return Err(refusal);
    }
    let cells = if which == Which::Begin { begin } else { finish };
    let (to, kept) = hold_end(&Reader::new(doc), &sheet, id, which, (cells, to), guarded);
    Ok((!same_place(to, cells)).then_some(Move { id, sheet, which, to, kept }))
}

/// Puts each end where its move says, in its line's parent's frame, with the cells of the frame that follow the ends, and settles the lines.
fn apply_moves(doc: &mut Document, page: u32, moves: &[Move]) -> Result<(), Problem> {
    let before = doc.clone();
    for planned in moves {
        let mut frame = Vec::new();
        {
            let reader = Reader::new(doc);
            let end = |x: &str, y: &str| (reader.number(&planned.sheet, x), reader.number(&planned.sheet, y));
            let ends = match planned.which {
                Which::Begin => [planned.to, end("EndX", "EndY")],
                Which::End => [end("BeginX", "BeginY"), planned.to],
            };
            follow_ends(&reader, &planned.sheet, ends, &mut frame);
        }
        apply(doc, frame)?;
        if planned.kept == (false, false) {
            reconnect_unsettled(doc, page, planned.id, planned.which, &End::Point { x: planned.to.0, y: planned.to.1 })?;
        } else {
            write_free_cell(doc, page, planned)?;
        }
    }
    let ids: Vec<u32> = moves.iter().map(|planned| planned.id).collect();
    settle(doc, &before, page, &ids, &[])
}

/// The write of an end one of whose cells a guard keeps: the other takes its value, the end lets go of any glue, and a hand edit of the path is undone. Nothing is
/// written where the guard keeps both.
fn write_free_cell(doc: &mut Document, page: u32, planned: &Move) -> Result<(), Problem> {
    let free = match planned.kept {
        (true, false) => (planned.which.y_cell(), planned.to.1),
        (false, true) => (planned.which.x_cell(), planned.to.0),
        _ => return Ok(()),
    };
    let mut writes = vec![(planned.sheet.clone(), CellAddr::direct(free.0), CellEdit::Cell(exact_length(free.1)))];
    if (Reader::new(doc).number(&planned.sheet, "ConFixedCode") - HAND_EDITED).abs() < 0.5 {
        writes.push((planned.sheet.clone(), CellAddr::direct("ConFixedCode"), CellEdit::Value(Value::from_text("0"))));
    }
    write_cells(doc, writes)?;
    set_glue(doc, page, planned.id, planned.which, None)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/place/line_ends/tests.rs"]
mod tests;
