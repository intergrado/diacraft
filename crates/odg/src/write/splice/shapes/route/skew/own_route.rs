//! The route LibreOffice gives a right-angled connector itself, with no `draw:line-skew`.

use super::bounds::Bounds;
use super::frame::Frame;
use super::free_legs::{FreeLegs, Joined, to_free_point};
use super::{Glue, Place, Stand};

/// How far a point on the edge of a box may be outside it: more than the rounding of both.
const ON_EDGE: f64 = 1.5;

/// A route of upright and level legs in turn, on the page.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct OwnRoute {
    /// The start, a corner between each two legs, and the end. A leg may have no length.
    pub(super) corners: Vec<Place>,
    /// Whether the first leg is upright.
    pub(super) is_upright: bool,
}

impl OwnRoute {
    /// The route between the two ends, with what each shape paints taken as `by` larger on every side. `None` where no rule tells it.
    pub(super) fn between(start: &Stand, end: &Stand, by: f64) -> Option<OwnRoute> {
        let glue = |stand: &Stand| stand.glue.map(|glue| Glue { painted: glue.painted.grown(by), ..glue });
        let (p, q) = (start.at, end.at);
        match (glue(start), glue(end)) {
            (Some(a), Some(b)) => {
                let (frame, comes) = Frame::of(a.way, b.way);
                let joined = Joined::new(frame, (p, &a), (q, &b));
                let legs = joined.free_legs(comes).filter(|_| !joined.goes_round(comes) || !is_astray(start, end))?;
                Some(OwnRoute::of(frame, (p, q), &legs))
            }
            (Some(a), None) => Some(OwnRoute::from_glued((p, &a), q)),
            (None, Some(b)) => Some(OwnRoute::from_glued((q, &b), p).reversed()),
            (None, None) => Some(OwnRoute::between_points(p, q)),
        }
    }

    /// The place of each free leg: the x of an upright one, the y of a level one.
    pub(super) fn free_places(&self) -> Vec<f64> {
        let corners = self.corners.iter().skip(1).take(self.legs().saturating_sub(2));
        corners.enumerate().map(|(i, at)| if self.is_upright == (i % 2 == 1) { at.0 } else { at.1 }).collect()
    }

    /// How many legs it has.
    pub(super) fn legs(&self) -> usize {
        self.corners.len().saturating_sub(1)
    }

    /// The route with its free legs, from the start, moved by `values`: an upright leg to the right and a level one down. A value past the last free leg does nothing.
    pub(super) fn moved(mut self, values: &[f64]) -> OwnRoute {
        let free = self.legs().saturating_sub(2);
        for (i, by) in values.iter().take(free).enumerate() {
            let is_upright = self.is_upright == (i % 2 == 1);
            for corner in self.corners.iter_mut().skip(i.saturating_add(1)).take(2) {
                let place = if is_upright { &mut corner.0 } else { &mut corner.1 };
                *place += by;
            }
        }
        self
    }

    fn from_glued((p, glue): (Place, &Glue), q: Place) -> OwnRoute {
        let frame = Frame::leaving(glue.way);
        OwnRoute::of(frame, (p, q), &to_free_point(frame, p, glue, q))
    }

    /// The route from `p` to `q` on the page that has the free legs `legs` in `frame`.
    fn of(frame: Frame, (p, q): (Place, Place), legs: &FreeLegs) -> OwnRoute {
        let mut corners = vec![p];
        if let FreeLegs::At(places) = legs {
            let (mut pen, last) = (frame.enter(p), frame.enter(q));
            for (i, place) in places.iter().enumerate() {
                pen = if i % 2 == 0 { (*place, pen.1) } else { (pen.0, *place) };
                corners.push(frame.leave(pen));
            }
            corners.push(frame.leave(if places.len() % 2 == 1 { (pen.0, last.1) } else { (last.0, pen.1) }));
        }
        corners.push(q);
        OwnRoute { corners, is_upright: frame.is_across() }
    }

    /// The route between two free ends: one leg half way, across the longer distance.
    fn between_points(p: Place, q: Place) -> OwnRoute {
        let (dx, dy) = ((q.0 - p.0).abs(), (q.1 - p.1).abs());
        if dx == 0.0 || dy == 0.0 {
            return OwnRoute { corners: vec![p, q], is_upright: dx == 0.0 };
        }
        let half = (f64::midpoint(p.0, q.0), f64::midpoint(p.1, q.1));
        let is_upright = dx <= dy;
        let (first, second) = if is_upright { ((p.0, half.1), (q.0, half.1)) } else { ((half.0, p.1), (half.0, q.1)) };
        OwnRoute { corners: vec![p, first, second, q], is_upright }
    }

    /// The same line from its end to its start.
    fn reversed(mut self) -> OwnRoute {
        self.is_upright ^= self.legs().is_multiple_of(2);
        self.corners.reverse();
        self
    }
}

/// Whether a glue point is outside what its own shape paints, or inside what the other one does: a route round both shapes is then not known.
fn is_astray(start: &Stand, end: &Stand) -> bool {
    let (Some(a), Some(b)) = (start.glue, end.glue) else { return false };
    let is_out = |of: Bounds, at: Place| !of.grown(ON_EDGE).holds(at);
    is_out(a.painted, start.at) || is_out(b.painted, end.at) || a.painted.holds(end.at) || b.painted.holds(start.at)
}
