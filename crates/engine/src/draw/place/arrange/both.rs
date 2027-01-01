//! Align Shapes: both directions at once, and the guide that holds them (`docs/commands/shapes.md`, "Aligning in both
//! directions").
//!
//! The first shape named stays. Each other one moves by the edge or middle chosen across the page and down it, as `shape.align` moves it for one of them. **With the guide**, both directions make one
//! guide point at the place of the shape that stays and one direction makes a line guide there, and every shape taking part is held to it, the one that stays among them. A shape that no guide can
//! hold (a line, a member of a group, a turned one whose outline is off the guide, a guarded pin, or one a move lock kept off its guide) is aligned where it can be and listed, not held.

use std::collections::{BTreeSet, HashSet};

use diacraft_doc::{Document, ShapeType};

use super::{Align, Rect, Target, glued_ends, inside_one_of, is_inside, page_points, targets};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::shapes::{ShapesMoved, move_each_held};
use crate::draw::{Problem, SAME_PLACE, units_per_inch};
use crate::snap::guides::{add_guide, add_guide_point};
use crate::snap::hold::{hold_each, holds_across};
use crate::snap::{Anchor, Axis, Hold};

/// The ways chosen in the two directions: `across` the page an edge or middle of the x axis, `down` it one of the y axis. `None` is None in the dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ways {
    pub across: Option<Align>,
    pub down: Option<Align>,
}

/// What [`align_both`] did.
#[derive(Debug, Default)]
pub(crate) struct Aligned {
    /// The shapes that moved, and the shapes the move locks held.
    pub moved: ShapesMoved,
    /// The `ID` of the guide made, when one was.
    pub guide: Option<u32>,
    /// The `ID`s of the shapes held to the guide.
    pub held: Vec<u32>,
    /// The `ID`s of the shapes that took part and are not held.
    pub loose: Vec<u32>,
}

/// What an alignment reads before it moves anything.
struct Plan {
    /// The box of the shape that stays.
    primary: Rect,
    /// How far each shape moves.
    moves: Vec<(u32, P)>,
    /// The shapes a guide may hold: those taking part, but connectors glued at both ends.
    taking: Vec<u32>,
}

/// Aligns the shapes `ids` to the first one named, across the page and down it, and with `guide` makes the guide that holds them, its `ID` above `above`
/// (`Session::id_floor`). With no way chosen nothing is touched and no guide is made.
pub(crate) fn align_both(doc: &mut Document, page: u32, ids: &[u32], ways: Ways, guide: bool, above: u32) -> Result<Aligned, Problem> {
    let plan = plan(doc, page, ids, ways)?;
    if ways.across.is_none() && ways.down.is_none() {
        return Ok(Aligned::default());
    }
    // With one direction, what holds the shapes across the other stays: the move may release a shape whole, and the holds are made again with the new ones.
    let kept = match (guide, ways.across, ways.down) {
        (true, Some(_), None) => holds_across(doc, page, &plan.taking.iter().copied().collect(), Axis::Y),
        (true, None, Some(_)) => holds_across(doc, page, &plan.taking.iter().copied().collect(), Axis::X),
        _ => Vec::new(),
    };
    let moved = if plan.moves.is_empty() { ShapesMoved::default() } else { move_each_held(doc, page, &plan.moves)? };
    if !guide {
        return Ok(Aligned { moved, ..Aligned::default() });
    }
    let (made, mut pairs) = make_guide(doc, page, &plan, ways, above)?;
    let taking: HashSet<u32> = plan.taking.iter().copied().collect();
    pairs.extend(kept.into_iter().filter(|(id, _)| taking.contains(id)));
    let held = hold_each(doc, page, &pairs)?.held;
    let loose = plan.taking.iter().copied().filter(|id| !held.contains(id)).collect();
    Ok(Aligned { moved, guide: Some(made), held, loose })
}

/// Reads the shapes named: the one that stays, how far each other one goes and which a guide may hold. Guides named are left out, and fewer than two shapes are refused in words.
fn plan(doc: &Document, page: u32, ids: &[u32], ways: Ways) -> Result<Plan, Problem> {
    let reader = Reader::new(doc);
    let mut all = targets(doc, &reader, page, ids)?;
    all.retain(|t| !doc.shape(&t.at).is_some_and(|s| s.kind == ShapeType::Guide));
    let Some((first, rest)) = all.split_first().filter(|(_, rest)| !rest.is_empty()) else {
        return Err(Problem::failed("Align Shapes needs two shapes or more: a guide is not counted"));
    };
    let primary = Rect::of(page_points(&reader, first))?;
    let paths: BTreeSet<Vec<u32>> = all.iter().map(|t| t.at.path.clone()).collect();
    let mut moves = Vec::with_capacity(rest.len());
    let mut taking: Vec<u32> = (!glued_both(doc, page, first)).then_some(first.id).into_iter().collect();
    for t in rest.iter().filter(|t| !inside_one_of(&t.at, &paths) && !is_inside(&first.at, &t.at)) {
        let shift = shift_of(ways, &primary, &Rect::of(page_points(&reader, t))?);
        if shift.0 != 0.0 || shift.1 != 0.0 {
            moves.push((t.id, shift));
        }
        if !glued_both(doc, page, t) {
            taking.push(t.id);
        }
    }
    Ok(Plan { primary, moves, taking })
}

/// Whether a connector or line has both ends glued: it has nothing to move and no guide holds it.
fn glued_both(doc: &Document, page: u32, t: &Target) -> bool {
    let (begin, end) = glued_ends(doc, page, t.id);
    t.one_d && begin && end
}

/// The distance that takes a box `r` to the primary's in the ways chosen; a difference of no more than [`SAME_PLACE`] is none.
fn shift_of(ways: Ways, primary: &Rect, r: &Rect) -> P {
    let tidy = |x: f64| if x.abs() > SAME_PLACE { x } else { 0.0 };
    let dx = ways.across.map_or(0.0, |way| way.shift(primary, r).0);
    let dy = ways.down.map_or(0.0, |way| way.shift(primary, r).1);
    (tidy(dx), tidy(dy))
}

/// Where the edge or middle `way` of `rect` is, on its axis, and which part of a box it is.
fn place_of(way: Align, rect: &Rect) -> (Axis, Anchor, f64) {
    let middle = rect.middle();
    match way {
        Align::Left => (Axis::X, Anchor::Low, rect.x0),
        Align::Center => (Axis::X, Anchor::Middle, middle.0),
        Align::Right => (Axis::X, Anchor::High, rect.x1),
        Align::Top => (Axis::Y, Anchor::High, rect.y1),
        Align::Middle => (Axis::Y, Anchor::Middle, middle.1),
        Align::Bottom => (Axis::Y, Anchor::Low, rect.y0),
    }
}

/// Makes the guide of the ways chosen at the place of the shape that stays, and the holds of every shape taking part to it: a guide point for two directions and a line guide for one. → the
/// guide's `ID` and the holds.
fn make_guide(doc: &mut Document, page: u32, plan: &Plan, ways: Ways, above: u32) -> Result<(u32, Vec<(u32, Hold)>), Problem> {
    let k = units_per_inch(doc, page);
    let places: Vec<(Axis, Anchor, f64)> = [ways.across, ways.down]
        .into_iter()
        .flatten()
        .map(|way| place_of(way, &plan.primary))
        .map(|(axis, anchor, at)| (axis, anchor, at / k))
        .collect();
    let made = match places.as_slice() {
        [(_, _, x), (_, _, y)] => add_guide_point(doc, page, *x, *y, above)?.id,
        [(axis, _, at)] => add_guide(doc, page, *axis, *at, above)?.id,
        _ => return Err(Problem::failed("no direction was chosen")),
    };
    let pairs =
        plan.taking.iter().flat_map(|id| places.iter().map(|&(axis, anchor, line)| (*id, Hold { guide: made, axis, anchor, line }))).collect();
    Ok((made, pairs))
}
