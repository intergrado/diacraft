//! `draw:line-skew` for a right-angled connector: how far each free leg of the route DiaCraft draws stands from where LibreOffice puts it itself.
//!
//! LibreOffice works out the route of a `standard` connector anew and reads nothing of its path but the skew. A route that no skew can say, or whose own route is not known well enough, has
//! none: a value for another route moves a leg to a place a whole shape away. Lengths are hundredths of a millimetre on the paper, y down.

mod bounds;
mod frame;
mod free_legs;
mod own_route;
mod skewed;

pub use self::skewed::skewed_route;

use self::bounds::Bounds;
use self::own_route::OwnRoute;
use super::{HUNDREDTHS_PER_INCH, Seg};
use crate::paper::{of_paper_made, on_paper};
use crate::write::caller_answers::{RouteEnd, RouteWay as Way};

/// The farthest a place or a value may be: 1,000 in.
const MOST: f64 = 1000.0 * HUNDREDTHS_PER_INCH;

/// How far two points of the route may be out of line and still be on one leg: rounding, and no jog a person made.
const IN_LINE: f64 = 0.05;

/// How far an end of the route may be from its glue point.
const AT_POINT: f64 = 2.0;

/// How much larger or smaller than DiaCraft reads them the boxes are taken, for a rule that is about to change: 0.005 cm.
const UNSURE: f64 = 5.0;

/// How far a leg may move by that and still be the same leg: 0.02 cm.
const SAME_LEG: f64 = 20.0;

/// The ids below this are the standard points'.
const STANDARD_POINTS: u32 = 4;

/// One end of a connector.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stand {
    at: Place,
    /// The shape it is glued to; `None` for a free end.
    glue: Option<Glue>,
}

/// What a connector is glued to.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Glue {
    /// The way out of the shape.
    way: Way,
    /// The box of all the shape paints.
    painted: Bounds,
    /// The room the route keeps beside that, and above and below it.
    room: (f64, f64),
}

/// A leg of the route DiaCraft draws.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Leg {
    is_upright: bool,
    /// The x of an upright leg, the y of a level one.
    place: f64,
}

/// A place on the paper.
type Place = (f64, f64);

impl Glue {
    /// The box the route goes round.
    fn outer(&self) -> Bounds {
        self.painted.with_room(self.room)
    }
}

/// `draw:line-skew` for the connector whose route is `route`, on a page `height` inches high, and whose ends stand on `ends`, which it names by the glue points `named` (`None` for the whole of a
/// shape). `None` when LibreOffice draws that route itself, and when no skew says it.
pub(crate) fn line_skew(route: &[Seg], height: f64, ends: &[RouteEnd; 2], named: [Option<u32>; 2]) -> Option<String> {
    let on_page = |at: Place| held((on_paper(at.0) * HUNDREDTHS_PER_INCH, on_paper(height - at.1) * HUNDREDTHS_PER_INCH));
    let mut corners = Vec::new();
    corners.try_reserve_exact(route.len()).ok()?;
    for (i, seg) in route.iter().enumerate() {
        corners.push(match (i, seg) {
            (0, Seg::Move(at)) | (1.., Seg::Line(at)) => on_page(*at)?,
            _ => return None,
        });
    }
    let [start, end] = ends;
    let start = stand((start, named[0]), on_paper(height), *corners.first()?)?;
    let end = stand((end, named[1]), on_paper(height), *corners.last()?)?;
    text(&skews(&corners, &start, &end)?)
}

/// The end `end`, which names the glue point `named`, on a page `height` inches high on the paper, where the route has it at `at`. `None` when that is not where it is glued, and when no way
/// out is known there.
fn stand((end, named): (&RouteEnd, Option<u32>), height: f64, at: Place) -> Option<Stand> {
    let on_page = |x: f64, y: f64| held((x * HUNDREDTHS_PER_INCH, (height - y) * HUNDREDTHS_PER_INCH)).map(rounded);
    let RouteEnd::Glued(end) = end else { return Some(Stand { at: rounded(at), glue: None }) };
    let way = if named.is_none_or(|id| id < STANDARD_POINTS) { end.standard_way } else { end.own_way }?;
    let place = on_page(end.at.0, end.at.1)?;
    let [left, bottom, right, top] = end.painted;
    let painted = Bounds::round(on_page(left, top)?, on_page(right, bottom)?);
    let room = held((end.room.0 * HUNDREDTHS_PER_INCH, end.room.1 * HUNDREDTHS_PER_INCH)).map(rounded)?;
    let is_there = (place.0 - at.0).abs() <= AT_POINT && (place.1 - at.1).abs() <= AT_POINT;
    is_there.then_some(Stand { at: place, glue: Some(Glue { way, painted, room }) })
}

/// A place that is a number and no farther than [`MOST`].
fn held(at: Place) -> Option<Place> {
    let is_held = |v: f64| v.is_finite() && v.abs() <= MOST;
    (is_held(at.0) && is_held(at.1)).then_some(at)
}

fn rounded(at: Place) -> Place {
    (at.0.round(), at.1.round())
}

/// How far each free leg of LibreOffice's own route is to be moved to make it the line through `corners`, from the start, in the page's directions. `None` when that cannot be said.
fn skews(corners: &[Place], start: &Stand, end: &Stand) -> Option<Vec<f64>> {
    let own = OwnRoute::between(start, end, 0.0)?;
    let places = own.free_places();
    for by in [-UNSURE, UNSURE] {
        let near = OwnRoute::between(start, end, by)?;
        let stays = near.free_places().iter().zip(&places).all(|(a, b)| (a - b).abs() <= SAME_LEG);
        if near.legs() != own.legs() || !stays {
            return None;
        }
    }
    let wanted = legs(corners)?;
    // One straight line between two points passes a shape whatever way it leaves it.
    if wanted.len() > 1 && !(leaves(corners.iter(), start) && leaves(corners.iter().rev(), end)) {
        return None;
    }
    let more = own.legs().checked_sub(wanted.len())?;
    if more % 2 == 1 || wanted.first()?.is_upright != own.is_upright {
        return None;
    }
    let aims =
        if more == 0 { wanted.iter().skip(1).take(places.len()).map(|leg| leg.place).collect() } else { laid_together(&own, &places, &wanted) };
    let values: Vec<f64> = aims.iter().zip(&places).map(|(aim, place)| aim - place).map(|v| if v.abs() < 1.0 { 0.0 } else { v.round() }).collect();
    values.iter().all(|v| v.abs() <= MOST).then_some(values)
}

/// Whether the line through `corners`, the first of them at `end`, leaves the shape there by the side LibreOffice leaves it by. A free end is left any way.
fn leaves<'c>(mut corners: impl Iterator<Item = &'c Place>, end: &Stand) -> bool {
    let (Some(glue), Some(from)) = (end.glue, corners.next()) else { return true };
    let first = corners.map(|to| (to.0 - from.0, to.1 - from.1)).find(|by| by.0.abs() > IN_LINE || by.1.abs() > IN_LINE);
    first.is_none_or(|(right, down)| match glue.way {
        Way::Up => down < -IN_LINE,
        Way::Right => right > IN_LINE,
        Way::Down => down > IN_LINE,
        Way::Left => right < -IN_LINE,
    })
}

/// Where the free legs of `own`, now at `places`, are to stand to draw the fewer legs `wanted`: the ones along the first of them on one line, and the one between, which then has no length,
/// between the two ends, where it draws nothing past them.
fn laid_together(own: &OwnRoute, places: &[f64], wanted: &[Leg]) -> Vec<f64> {
    let along = |at: Option<&Place>| at.map_or(0.0, |at| if own.is_upright { at.1 } else { at.0 });
    let across = |at: Option<&Place>| at.map_or(0.0, |at| if own.is_upright { at.0 } else { at.1 });
    let (p, q) = (own.corners.first(), own.corners.last());
    let is_between = |place: &&f64| along(p).min(along(q)) <= **place && **place <= along(p).max(along(q));
    let line = match wanted {
        [_] => places.iter().step_by(2).find(is_between).copied().unwrap_or(f64::midpoint(along(p), along(q))),
        [_, _] => along(q),
        [_, middle, ..] => middle.place,
        [] => 0.0,
    };
    let (low, high) = (across(p).min(across(q)), across(p).max(across(q)));
    places.iter().enumerate().map(|(i, place)| if i % 2 == 0 { line } else { place.max(low).min(high) }).collect()
}

/// The upright and level legs of the line through `corners`, with no leg of no length and none that goes on the one before it. `None` for a line with a slanted leg.
fn legs(corners: &[Place]) -> Option<Vec<Leg>> {
    let mut legs: Vec<Leg> = Vec::new();
    for (from, to) in corners.iter().zip(corners.iter().skip(1)) {
        let (dx, dy) = ((to.0 - from.0).abs(), (to.1 - from.1).abs());
        let leg = match (dx <= IN_LINE, dy <= IN_LINE) {
            (true, true) => continue,
            (true, false) => Leg { is_upright: true, place: from.0.round() },
            (false, true) => Leg { is_upright: false, place: from.1.round() },
            (false, false) => return None,
        };
        if legs.last().is_none_or(|last| last.is_upright != leg.is_upright) {
            legs.push(leg);
        }
    }
    Some(legs)
}

/// The values as the file says them, in centimetres of the drawing. `None` when all are 0.
fn text(values: &[f64]) -> Option<String> {
    let last = values.iter().rposition(|v| *v != 0.0)?;
    let said: Vec<String> = values.iter().take(last.saturating_add(1)).map(|v| format!("{}cm", of_paper_made(*v, 1000.0))).collect();
    Some(said.join(" "))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/shapes/route/skew/tests.rs"]
mod tests;
