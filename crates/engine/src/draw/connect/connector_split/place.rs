//! Where a split puts the shape that was dropped on a connector: onto the leg it landed on, then onto a turn of the path or clear of an end shape.
//!
//! * **Across the leg.** The shape's middle goes onto the leg: a level leg gives the shape's `PinY` its y, an upright one its `PinX` its x. A curve or a slanted leg is left.
//! * **A turn.** A middle within [`NEAR_TURN_INCHES`] of a turn of the path, along the leg, goes onto it: of two the nearer, at one distance the one nearer the begin.
//! * **Else an end shape** that the leg touches, its box within [`NEAR_END_INCHES`] of the shape's along the leg: the gap becomes the page's `AvenueSizeX` (a level leg) or
//!   `AvenueSizeY` (an upright one), from the nearer of two, at one distance the begin's. Otherwise the shape stays where it was let go along the leg.
//! * **What moves.** The shape alone, by `PinX` and `PinY`, in the edit of the drop or the move. A move lock holds an axis; a move along the leg that would carry the shape to the
//!   other end shape's box, past the leg's end, or over an end of the connector is not made.

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::{Landing, ON_SIDE, distance, within};
use crate::draw::connectors::connector_info;
use crate::draw::move_lock::MoveLock;
use crate::draw::read::Reader;
use crate::draw::route::P;

/// How near two places along a leg may be and still count as one place: a billionth of a drawing unit, so that a shape whose gap is the wanted one to within the last bits of a
/// float is left where it is.
const SAME: f64 = 1.0e-9;

/// The distance along its leg from a turn under which the shape's middle goes onto the turn, in paper inches (between 1.0 in read near and 1.125 in not).
const NEAR_TURN_INCHES: f64 = 1.0625;

/// The gap along the leg between the boxes of the shape and of an end shape under which the shape is put clear of it, in paper inches (between 1.5 in read
/// near and 1.6 in not).
const NEAR_END_INCHES: f64 = 1.55;

/// The leg of a connector's path a shape landed on: the two corners or ends it runs between, `from` the one nearer the connector's begin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Leg {
    pub from: P,
    pub to: P,
    /// Whether `from` is a turn of the path, and not the connector's begin.
    pub from_turn: bool,
    /// Whether `to` is a turn of the path, and not the connector's end.
    pub to_turn: bool,
    /// The connector's begin and end, which the box of a shape moved along the leg may not hold.
    pub ends: (P, P),
}

/// The places the choice along a leg is made from, in drawing units, growing from the connector's begin to its end.
#[derive(Debug, Clone, Copy)]
struct Along {
    /// The least and the greatest place of the shape's box.
    own: Span,
    /// The places of the leg's two corners, the first nearer the begin.
    leg: Span,
    /// Whether the first corner, then the second, is a turn of the path.
    turns: (bool, bool),
    /// The box of the shape the connector begins at, then of the one it ends at, where the leg touches it.
    shapes: (Option<Span>, Option<Span>),
}

/// A stretch along a leg: its least and its greatest place.
type Span = (f64, f64);

/// The leg of `path`, which runs from the connector's begin to its end, that a shape with its middle at `middle` landed on: the nearest, of two as near the one nearer the
/// begin, where it is level or upright.
pub(super) fn leg_of(path: &[P], middle: P) -> Option<Leg> {
    let corners = corners_of(path);
    let ends = (*corners.first()?, *corners.last()?);
    let (i, from, to) = corners
        .windows(2)
        .enumerate()
        .filter_map(|(i, pair)| Some((i, *pair.first()?, *pair.get(1)?)))
        .min_by(|a, b| distance(middle, a.1, a.2).total_cmp(&distance(middle, b.1, b.2)))?;
    let (level, upright) = ((to.1 - from.1).abs() <= ON_SIDE, (to.0 - from.0).abs() <= ON_SIDE);
    (level != upright).then_some(Leg { from, to, from_turn: i > 0, to_turn: i + 2 < corners.len(), ends })
}

/// The corners of `path`: its first point, each point where it turns or doubles back and its last, with repeats and the points of one straight run left out.
fn corners_of(path: &[P]) -> Vec<P> {
    let mut out: Vec<P> = Vec::with_capacity(path.len());
    for &p in path {
        if out.last().is_some_and(|q| (p.0 - q.0).hypot(p.1 - q.1) <= ON_SIDE) {
            continue;
        }
        // The point before the last is no corner where the run from the one before it goes straight on to `p`.
        if let [.., a, b] = out.as_slice()
            && distance(*b, *a, p) <= ON_SIDE
        {
            out.pop();
        }
        out.push(p);
    }
    out
}

/// Puts shape `id` of page `page`, which just landed on the connector of `landing`, where a split leaves it. The shape is moved on a copy of the document that
/// replaces `doc` only when the move works: a shape whose cells a `GUARD` protects, or any other refusal, leaves it where it was let go.
pub(super) fn put_on_line(doc: &mut Document, page: u32, id: u32, landing: &Landing) {
    let Some(at) = crate::draw::page_index::find_shape(doc, page, id) else { return };
    let Some((dx, dy)) = shift(doc, page, &at, landing) else { return };
    let mut moved = doc.clone();
    if crate::draw::move_shapes(&mut moved, page, &[id], dx, dy).is_ok_and(|count| count > 0) {
        *doc = moved;
    }
}

/// The distance, on the page, that the shape at `at` is moved: onto the leg of `landing`, and along it onto a turn or clear of an end shape; `None` where it stays (no leg, nothing
/// to move, or its move locks hold both axes).
fn shift(doc: &Document, page: u32, at: &ShapeRef, landing: &Landing) -> Option<P> {
    let leg = landing.leg?;
    let reader = Reader::new(doc);
    let corners = reader.corners(at);
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    // The leg's way, from the connector's begin to its end: along x for a level leg, along y for an upright one.
    let (run_x, run_y) = (leg.to.0 - leg.from.0, leg.to.1 - leg.from.1);
    let (way, across) = if run_y.abs() <= ON_SIDE {
        ((run_x.signum(), 0.0), (0.0, leg.from.1 - middle.1))
    } else {
        ((0.0, run_y.signum()), (leg.from.0 - middle.0, 0.0))
    };
    let locks = MoveLock::of(&reader, &SheetRef::Shape(at.clone()));
    let moved_by = |along: f64| locks.hold((across.0 + way.0 * along, across.1 + way.1 * along)).0;
    let along = along_the_leg(doc, &reader, page, landing.connector, &leg, &corners, way)
        .filter(|along| !holds_an_end(&corners, moved_by(*along), leg.ends))
        .unwrap_or(0.0);
    let kept = moved_by(along);
    (kept.0.is_finite() && kept.1.is_finite() && kept != (0.0, 0.0)).then_some(kept)
}

/// Whether the box of `corners` moved by `by` holds an end of the connector, which would leave a part of the split with no length.
fn holds_an_end(corners: &[P; 4], by: P, ends: (P, P)) -> bool {
    let moved = corners.map(|p| (p.0 + by.0, p.1 + by.1));
    within(&moved, ends.0) || within(&moved, ends.1)
}

/// How far along `leg` (in its way `way`, a unit step along one axis) the shape with box `corners` goes, or `None` where it stays. The places are read off the page and the
/// glue of `connector`, and the bounds, on paper, are given in drawing units.
fn along_the_leg(doc: &Document, reader: &Reader<'_>, page: u32, connector: u32, leg: &Leg, corners: &[P; 4], way: P) -> Option<f64> {
    let info = connector_info(doc, page, connector);
    let place = |p: P| p.0 * way.0 + p.1 * way.1;
    let first = info.begin.filter(|_| !leg.from_turn).and_then(|glue| span_of_shape(doc, reader, page, glue.shape(), way));
    let last = info.end.filter(|_| !leg.to_turn).and_then(|glue| span_of_shape(doc, reader, page, glue.shape(), way));
    let along = Along { own: span(corners, way)?, leg: (place(leg.from), place(leg.to)), turns: (leg.from_turn, leg.to_turn), shapes: (first, last) };
    // A page whose spacing cannot be read moves no shape from an end shape.
    let avenue = spacing(doc, page).map_or(f64::NAN, |(x, y)| if way.0 != 0.0 { x } else { y });
    let unit = reader.units_per_inch(page);
    along_choice(&along, NEAR_TURN_INCHES * unit, NEAR_END_INCHES * unit, avenue)
}

/// How far along the leg the shape goes, or `None` where it stays: its middle onto the nearer turn within `near_turn` of it, else its side `avenue` from the nearer end shape
/// whose box is within `near_end` of its own. A move from an end shape that would carry the far side of the shape to the other end shape's box, or past the leg's end, is not
/// made. All are places and lengths in drawing units.
fn along_choice(at: &Along, near_turn: f64, near_end: f64, avenue: f64) -> Option<f64> {
    let middle = (at.own.0 + at.own.1) / 2.0;
    let turn = [(at.turns.0, at.leg.0), (at.turns.1, at.leg.1)]
        .into_iter()
        .filter(|(turns, place)| *turns && (middle - place).abs() < near_turn - SAME)
        .map(|(_, place)| place)
        .reduce(|a, b| if (middle - b).abs() < (middle - a).abs() - SAME { b } else { a });
    if let Some(turn) = turn {
        return a_move(turn - middle);
    }
    let near = |gap: f64| gap < near_end - SAME;
    let begin = at.shapes.0.map(|first| at.own.0 - first.1).filter(|gap| near(*gap));
    let end = at.shapes.1.map(|last| last.0 - at.own.1).filter(|gap| near(*gap));
    let along = match (begin, end) {
        (Some(begin), Some(end)) if end < begin - SAME => from_end(at, end, avenue),
        (Some(begin), _) => from_begin(at, begin, avenue),
        (None, Some(end)) => from_end(at, end, avenue),
        (None, None) => None,
    }?;
    a_move(along)
}

/// The move that leaves a gap of `avenue` to the shape the connector begins at, from a gap of `gap`, where the far side of the shape stops short of the other end shape's box
/// and of the leg's end.
fn from_begin(at: &Along, gap: f64, avenue: f64) -> Option<f64> {
    let along = avenue - gap;
    let limit = at.shapes.1.map_or(at.leg.1, |last| at.leg.1.min(last.0));
    (avenue > 0.0 && at.own.1 + along < limit - ON_SIDE).then_some(along)
}

/// As [`from_begin`], from the shape the connector ends at.
fn from_end(at: &Along, gap: f64, avenue: f64) -> Option<f64> {
    let along = gap - avenue;
    let limit = at.shapes.0.map_or(at.leg.0, |first| at.leg.0.max(first.1));
    (avenue > 0.0 && at.own.0 + along > limit + ON_SIDE).then_some(along)
}

/// `along` where it is a move at all.
fn a_move(along: f64) -> Option<f64> {
    (along.is_finite() && along.abs() > SAME).then_some(along)
}

/// The page's `AvenueSizeX` and `AvenueSizeY` in drawing units, or `None` where they cannot be read.
fn spacing(doc: &Document, page: u32) -> Option<P> {
    crate::draw::relayout::spacing_of(doc, page).ok()
}

/// The span of the box of shape `id` of page `page` along the unit step `way`: its least and greatest place along it.
fn span_of_shape(doc: &Document, reader: &Reader<'_>, page: u32, id: u32, way: P) -> Option<Span> {
    let at = crate::draw::page_index::find_shape(doc, page, id)?;
    span(&reader.corners(&at), way)
}

/// The span of `points` along the unit step `way`: the least and the greatest of their places along it, or `None` where one is not finite.
fn span(points: &[P], way: P) -> Option<Span> {
    let mut places = points.iter().map(|p| p.0 * way.0 + p.1 * way.1);
    let first = places.next().filter(|place| place.is_finite())?;
    places.try_fold((first, first), |(low, high), place| place.is_finite().then_some((low.min(place), high.max(place))))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/connector_split/place/tests.rs"]
mod tests;
