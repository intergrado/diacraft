//! Where Create from Selection puts what it moves on the new page, and the shape it leaves.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::attached::activity_of;
use super::move_plan::MovePlan;
use crate::draw::container::{Holders, Rect};
use crate::draw::fit_drawing::line_reach;
use crate::draw::layers::page_standing;
use crate::draw::route::P;
use crate::draw::{Problem, Reader, Which, checked, units_per_inch};
use crate::stencil::Units;

/// The part of the gap between the page's edges and the shapes that is a length on paper, in inches.
const PAPER_GAP: f64 = 1.0;
/// The part of the gap that is a length in drawing units, whatever the page's scale.
const DRAWING_GAP: f64 = 0.25;
/// The gap between the page's edges and the frame of a flowchart that is copied, in inches of paper: on a page in US units, and on a metric one, where it is 10 mm.
const FRAME_GAP: f64 = 0.25;
const METRIC_FRAME_GAP: f64 = 10.0 / 25.4;

/// The place of the shape left on the overview.
pub(super) struct StandInPlace {
    /// Its middle.
    pub middle: P,
    /// The shape whose place it takes, which goes; `None` when no flow crosses.
    pub of: Option<u32>,
}

/// The upright box round the shape at `at`, turned or not, on its page. `None` when a corner of it is no number.
fn upright(reader: &Reader<'_>, at: &ShapeRef) -> Option<Rect> {
    let corners = reader.corners(at);
    let start = Rect { x0: f64::INFINITY, y0: f64::INFINITY, x1: f64::NEG_INFINITY, y1: f64::NEG_INFINITY };
    let finite = corners.iter().all(|(x, y)| x.is_finite() && y.is_finite());
    finite.then(|| corners.iter().fold(start, |all, (x, y)| all.union(Rect { x0: *x, y0: *y, x1: *x, y1: *y })))
}

/// The block of the shapes at `shapes`: the smallest upright box round them, each grown on every side by what `reach` says of it. `None` when none of them has a box.
fn block(reader: &Reader<'_>, shapes: &[ShapeRef], reach: impl Fn(&ShapeRef) -> f64) -> Option<Rect> {
    let grown = shapes.iter().filter_map(|at| {
        let (own, by) = (upright(reader, at)?, reach(at));
        Some(Rect { x0: own.x0 - by, y0: own.y0 - by, x1: own.x1 + by, y1: own.y1 + by })
    });
    grown.reduce(Rect::union)
}

/// The middle of the shape left on page `page`, and the shape whose place it takes: the one that a flow which comes in ends at; when none comes in, the one that a flow which goes out
/// begins at; and the middle of the block when no flow crosses. Of several such shapes it is the one that was selected first. An event attached to an activity that goes gives the activity's
/// place.
pub(super) fn stand_in_place(doc: &Document, page: u32, plan: &MovePlan) -> Result<StandInPlace, Problem> {
    let no_place = || Problem::failed("the selected shapes have no place on the page that can be worked out");
    let reader = Reader::new(doc);
    let places: HashMap<u32, &ShapeRef> = plan.shapes.iter().map(|(id, at)| (*id, at)).collect();
    let reached = |which: Which| {
        let mut seen = HashSet::new();
        let ends = plan.crossings.iter().filter(|crossing| crossing.counts && crossing.which == which).map(|crossing| crossing.on);
        ends.filter(|on| seen.insert(*on)).collect::<Vec<u32>>()
    };
    let ends = Some(reached(Which::End)).filter(|ends| !ends.is_empty()).unwrap_or_else(|| reached(Which::Begin));
    if ends.is_empty() {
        return Ok(StandInPlace { middle: block(&reader, &plan.block, |_| 0.0).ok_or_else(no_place)?.centre(), of: None });
    }
    let holders = Holders::read(doc, page)?;
    let mut stands = Vec::with_capacity(ends.len());
    for on in ends {
        let activity = activity_of(&reader, &holders, &plan.events, on, places.get(&on).ok_or_else(no_place)?)?;
        stands.push(activity.filter(|activity| plan.going.contains(activity)).unwrap_or(on));
    }
    let of = first_selected(&holders, plan, &stands)?.ok_or_else(no_place)?;
    let at = places.get(&of).ok_or_else(no_place)?;
    Ok(StandInPlace { middle: upright(&reader, at).ok_or_else(no_place)?.centre(), of: Some(of) })
}

/// The one of `shapes` that was selected first, by itself or with the container that holds it: the first of those that came with one container.
fn first_selected(holders: &Holders<'_>, plan: &MovePlan, shapes: &[u32]) -> Result<Option<u32>, Problem> {
    if let [] | [_] = shapes {
        return Ok(shapes.first().copied());
    }
    let mut rank: HashMap<u32, usize> = plan.named.iter().enumerate().map(|(place, id)| (*id, place)).collect();
    for (place, id) in plan.named.iter().enumerate() {
        let mut work = holders.parts(*id)?;
        while let Some(part) = work.pop() {
            if let Entry::Vacant(slot) = rank.entry(part) {
                slot.insert(place);
                work.extend(holders.parts(part)?);
            }
        }
    }
    Ok(shapes.iter().copied().min_by_key(|shape| rank.get(shape).copied().unwrap_or(usize::MAX)))
}

/// The one shift by which all that moves goes from page `source` to its place on page `target`. Where a flowchart is copied it takes the left and the top edge of the box round the
/// frames `frames` to a quarter of an inch of paper, 10 mm on a metric page, from the page's left and top edge, so that each shape keeps its place in its flowchart. Else it takes those edges of the
/// block, each shape grown by half the thickness of the line it shows, to one inch of paper and a quarter of an inch of the drawing.
pub(super) fn arrival(doc: &Document, source: u32, target: u32, plan: &MovePlan, frames: &[ShapeRef]) -> Result<P, Problem> {
    let reader = Reader::new(doc);
    let to = units_per_inch(doc, target);
    let (corner, gap) = if frames.is_empty() {
        let from = units_per_inch(doc, source);
        // A layer table that is not read hides nothing, as Fit to Drawing takes it.
        let standing = page_standing(doc, source).unwrap_or_default();
        (block(&reader, &plan.block, |at| line_reach(&reader, doc, &standing, at) * from), PAPER_GAP * to + DRAWING_GAP)
    } else {
        let gap = match Units::of_page(doc, target) {
            Units::Us => FRAME_GAP,
            Units::Metric => METRIC_FRAME_GAP,
        };
        (block(&reader, frames, |_| 0.0), gap * to)
    };
    let corner = corner.ok_or_else(|| Problem::failed("the selected shapes have no box on the page that can be worked out"))?;
    let height = reader.number(&SheetRef::Page(target), "PageHeight");
    Ok((checked("dx", gap - corner.x0)?, checked("dy", height - gap - corner.y1)?))
}
