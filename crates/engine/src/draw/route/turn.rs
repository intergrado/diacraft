//! How the lines of a routing style turn (`docs/commands/connectors.md`, "Where a line turns"): the one table of the end that a middle
//! leg stands near, by the style, the way the line runs and where the two shapes stand. How far from that end it stands is [`Lengths::turn`](super::Lengths::turn).

mod beside;
mod last_leg;
mod stand;

pub(super) use beside::beside;
pub(in crate::draw) use stand::Stand;

use super::{Axis, ZlegEnd, across};
use crate::draw::style::{Flow, RouteStyle};

/// Both edges of the room in which an upright line turns near its end lie lower by this share of the shortest side of the boxes.
const EDGE_SHARE: f64 = 3.0 / 16.0;

/// How far the upper edge lies above the page's space between shapes, for boxes of no size, in inches on paper.
const PAST_AVENUE: f64 = 0.25;

/// A line to a free place nearer than this along its flow has one bend, in inches on paper.
const CLOSE: f64 = 0.25;

/// A flowchart's or an organization chart's line that is longer than this many turns keeps the whole of its turn before its end.
const KEPT_TURNS: f64 = 4.0 / 3.0;

/// A length this near an edge is on it, in drawing units: a pin and a width read from cells do not add up to it exactly.
pub(super) const ON_EDGE: f64 = 1.0e-6;

/// How the lines of one connector turn, told in the frame its route is made in: the page's, or that of the group it is in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::draw) struct Turning {
    pub(in crate::draw) style: RouteStyle,
    /// The route is the polygon that a curve is drawn along.
    pub(in crate::draw) is_curved: bool,
    /// The axis of the frame that stands upright on the page: x in a group turned by a quarter, else y.
    pub(in crate::draw) upright: Axis,
    /// `AvenueSizeX` of the page, in drawing units.
    pub(in crate::draw) avenue: f64,
    /// The drawing units to an inch on paper.
    pub(in crate::draw) per_inch: f64,
}

impl Turning {
    /// The axis of the frame that the style flows along, for the styles whose lines go along their flow in four points: a flowchart's, an organization chart's and the simple ones with a
    /// direction. `None` for every other style.
    pub(in crate::draw) fn flow(&self) -> Option<Axis> {
        match self.style {
            RouteStyle::Flowchart(flow) | RouteStyle::OrgChart(flow) | RouteStyle::Simple(flow) => Some(self.axis_of(flow)),
            _ => None,
        }
    }

    pub(in crate::draw) fn is_flowchart(&self) -> bool {
        matches!(self.style, RouteStyle::Flowchart(_))
    }

    /// Whether the leg between a turn to one side and a turn to the other stands half way between the two shapes: with the simple styles that have a direction.
    pub(in crate::draw) fn turns_half_way(&self) -> bool {
        matches!(self.style, RouteStyle::Simple(_))
    }

    /// The axis of the frame that `flow` runs along on the page.
    fn axis_of(&self, flow: Flow) -> Axis {
        if flow.way().horizontal() { across(self.upright) } else { self.upright }
    }

    /// The end that the middle leg of a line along `run` between two shapes that face each other stands near, the shapes standing as `stand` says; `is_on_sides` for the line that the routing
    /// style draws between the wholes of two shapes. `None` for a line that turns half way.
    pub(in crate::draw) fn near(&self, run: Axis, stand: Stand, is_on_sides: bool) -> Option<ZlegEnd> {
        let is_upright = run == self.upright;
        let is_late = match self.style {
            RouteStyle::Flowchart(flow) => self.is_late_across(run, self.axis_of(flow), stand),
            RouteStyle::OrgChart(flow) => run == self.axis_of(flow),
            RouteStyle::SimpleLevelFirst | RouteStyle::SimpleUprightFirst if is_on_sides => is_upright,
            RouteStyle::RightAngle | RouteStyle::Network | RouteStyle::SimpleLevelFirst | RouteStyle::SimpleUprightFirst => {
                let upper = self.avenue + PAST_AVENUE * self.per_inch - EDGE_SHARE * stand.side;
                is_upright && is_past_the_lower_edge(stand) && stand.room < upper - ON_EDGE
            }
            RouteStyle::Tree(_) | RouteStyle::Simple(_) | RouteStyle::Straight | RouteStyle::CentreToCentre => return None,
        };
        Some(end_or_begin(is_late))
    }

    /// The end whose shape a line stands beside with its leg along `leg`, the one between a turn to one side and a turn to the other, which has `turns` turns before it and after it. `stand` is where
    /// the two shapes stand, seen along the leg. An upright leg stands beside the begin's shape and a level one beside the end's, where the line goes round both, and where the shapes share no more
    /// along the leg than the lower edge allows. Where they share more, it goes by the one shape that the line goes round, with two turns or three, and by the style. `None` for a style that turns half
    /// way, and for a line of other turns.
    pub(in crate::draw) fn beside(&self, leg: Axis, stand: Stand, turns: (usize, usize)) -> Option<ZlegEnd> {
        let by_way = end_or_begin(leg != self.upright);
        let (round, other, count) = match turns {
            (count @ (2 | 3), 1) => (ZlegEnd::Begin, ZlegEnd::End, count),
            (1, count @ (2 | 3)) => (ZlegEnd::End, ZlegEnd::Begin, count),
            (2 | 3, 2 | 3) => (by_way, by_way, 2),
            _ => return None,
        };
        match self.style {
            RouteStyle::Tree(_) | RouteStyle::Simple(_) | RouteStyle::Straight | RouteStyle::CentreToCentre => None,
            _ if is_past_the_lower_edge(stand) => Some(by_way),
            RouteStyle::RightAngle | RouteStyle::Network => Some(if count == 2 { round } else { other }),
            RouteStyle::SimpleLevelFirst | RouteStyle::SimpleUprightFirst => Some(if count == 2 { by_way } else { other }),
            RouteStyle::Flowchart(_) | RouteStyle::OrgChart(_) => Some(other),
        }
    }

    /// [`Turning::near`] for a line of four points with a free end, of a style that flows along `flow`; `is_from_point` where it runs from a connection point to a free place. Across its flow
    /// every such style is a flowchart's.
    pub(in crate::draw) fn near_free(&self, run: Axis, flow: Axis, stand: Stand, is_from_point: bool) -> Option<ZlegEnd> {
        match self.style {
            RouteStyle::OrgChart(_) if run == flow => Some(ZlegEnd::End),
            RouteStyle::Simple(_) if run == flow => None,
            _ => Some(end_or_begin(!is_from_point && self.is_late_across(run, flow, stand))),
        }
    }

    /// Whether a line along `run` turns near its end on a flowchart that flows along `flow`: only one that runs upright on a level flow does, where the boxes do not overlap by more than the
    /// lower edge.
    fn is_late_across(&self, run: Axis, flow: Axis, stand: Stand) -> bool {
        run == self.upright && flow != run && is_past_the_lower_edge(stand)
    }

    /// Whether a line of `length` between ends of which one is on no point, with too little room for its turn, `turn`, keeps the whole of it before its end.
    pub(in crate::draw) fn keeps_its_turn(&self, stand: Stand, length: f64, turn: f64) -> bool {
        let is_kept = matches!(self.style, RouteStyle::Flowchart(_) | RouteStyle::OrgChart(_));
        is_kept && stand.room >= -ON_EDGE && length > KEPT_TURNS * turn + ON_EDGE
    }

    /// Whether a line along `run` between a connection point and a free place beside its shape has one bend, of a style that flows along `flow`. Across a level flow it has where the end is
    /// free, and across an upright one where the begin is: as read, the two are no mirror image of each other.
    pub(in crate::draw) fn bends_beside(&self, run: Axis, flow: Axis, stand: Stand, is_begin_free: bool) -> bool {
        flow != run && stand.room >= -ON_EDGE && is_begin_free == (flow == self.upright)
    }

    /// Whether a line to or from a free place that runs `length` along its flow is too short for a middle leg, and has one bend.
    pub(in crate::draw) fn is_close(&self, length: f64) -> bool {
        length < CLOSE * self.per_inch - ON_EDGE
    }
}

/// Whether the boxes stand far enough apart, or overlap by little enough, for an upright line between them to turn near its end.
fn is_past_the_lower_edge(stand: Stand) -> bool {
    stand.room > -EDGE_SHARE * stand.side + ON_EDGE
}

fn end_or_begin(is_late: bool) -> ZlegEnd {
    if is_late { ZlegEnd::End } else { ZlegEnd::Begin }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/turn/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/turn/kani_proofs.rs"]
mod kani_proofs;
