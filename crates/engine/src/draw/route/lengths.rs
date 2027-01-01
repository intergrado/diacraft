//! The lengths a route is made with.

use super::turn::ON_EDGE;
use super::{Dir, P, STANDOFF, length_of};
use crate::draw::route_clear::CLEARANCE;

/// What a bend costs in a bridge, in the units of length (paper inches): fewer bends win among bridges of about one length.
const BEND_COST: f64 = 0.5;

/// What a bend costs, in the same units, in a way round two shapes between their connection points.
const BEND_BETWEEN_POINTS: f64 = 0.3;

/// The most of the page's space between shapes that its Connector to shape counts for where a line has little room to turn.
const NODE_SHARE: f64 = 1.0 / 3.0;

/// The least distance by which a line goes out before it turns on a page that has a color scheme, and by which a level or an upright one steps out of its own line, in inches on paper.
pub(super) const LEAST_STEP: f64 = 0.176;

/// Two thirds of the least step, in inches on paper: on a page that has a color scheme the least that a line asks for past its turn, and the distance off one line from which on two free places are no
/// longer nearly level or nearly upright.
pub(super) const LEAST_LEG: f64 = LEAST_STEP / 1.5;

/// The most halves a turn is taken to: any line longer than nothing has room for one long before.
const MAX_HALVES: usize = 64;

/// The lengths a route is made with, in the drawing units of its page: each is a length on paper times the page's drawing scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lengths {
    /// The standoff of a leg along x and of one along y.
    pub(super) standoff: P,
    /// The page's Connector to shape along x and along y: what a line that turns asks for past its turn, and how far off its own shape one to a free place in the shape runs.
    pub(super) node: P,
    /// How far an upright leg, and how far a level one, goes past what it goes round (rules 6 and 7).
    pub(super) jog: P,
    /// How near a box a middle leg of a way round may lie.
    pub(super) clearance: f64,
    /// What a bend costs, in units of length.
    pub(super) bend: f64,
}

impl Lengths {
    /// The lengths of a line that turns by its style on a page of `per_inch` drawing units to a paper inch, whose space between shapes is `avenue` and whose Connector to shape is `node`,
    /// in drawing units: every distance is half the space between shapes.
    pub(in crate::draw) fn of_turns(per_inch: f64, avenue: P, node: P) -> Lengths {
        let half = (avenue.0 / 2.0, avenue.1 / 2.0);
        Lengths {
            standoff: half,
            node: (node.0.min(avenue.0 * NODE_SHARE), node.1.min(avenue.1 * NODE_SHARE)),
            jog: half,
            clearance: (CLEARANCE * per_inch).min(half.0).min(half.1),
            bend: BEND_COST * per_inch,
        }
    }

    /// The same lengths where a line goes out by `least` or more (a page's [`LEAST_STEP`] in drawing units, 0 on a page with none), and asks for two thirds of that or more past its turn. How near a box a
    /// way round may lie goes by the page's space between shapes alone.
    pub(super) fn no_less_than(self, least: f64) -> Lengths {
        let to = |(x, y): P, least: f64| (x.max(least), y.max(least));
        Lengths { standoff: to(self.standoff, least), node: to(self.node, least * LEAST_LEG / LEAST_STEP), jog: to(self.jog, least), ..self }
    }

    /// The lengths of a line of an `.odg` drawing: every distance is a quarter inch on paper, and the standoff no less than the page's Connector to shape.
    pub(super) fn of_quarter_inches(per_inch: f64, node: P) -> Lengths {
        let quarter = STANDOFF * per_inch;
        Lengths {
            standoff: (quarter.max(node.0), quarter.max(node.1)),
            node,
            jog: (quarter, quarter),
            clearance: CLEARANCE * per_inch,
            bend: BEND_COST * per_inch,
        }
    }

    /// The same lengths with the price of a bend of a way round two shapes between their connection points.
    pub(super) fn between_points(self) -> Lengths {
        Lengths { bend: self.bend * (BEND_BETWEEN_POINTS / BEND_COST), ..self }
    }

    /// The same lengths with every distance of a line half as long: what it goes out by, and what it stays off a shape.
    pub(super) fn halved(self) -> Lengths {
        let half = |(x, y): P| (x / 2.0, y / 2.0);
        Lengths { standoff: half(self.standoff), node: half(self.node), jog: half(self.jog), clearance: self.clearance / 2.0, ..self }
    }

    /// The same lengths in a frame whose x is the page's y.
    pub(super) fn changed_over(self) -> Lengths {
        let over = |(x, y): P| (y, x);
        Lengths { standoff: over(self.standoff), node: over(self.node), jog: over(self.jog), ..self }
    }

    /// What the route `points` costs: its length, and [`Lengths::bend`] for each corner.
    #[expect(clippy::cast_precision_loss, reason = "a route has at most eight points, exact in f64")]
    pub(super) fn price(&self, points: &[P]) -> f64 {
        length_of(points) + self.bend * points.len().saturating_sub(2) as f64
    }

    /// The standoff of a leg that leaves along `way`.
    pub(in crate::draw) fn standoff(&self, way: Dir) -> f64 {
        if way.horizontal() { self.standoff.0 } else { self.standoff.1 }
    }

    /// Whether a line that leaves along `way` and runs `length` to its end has room for a full turn.
    pub(super) fn has_room(&self, way: Dir, length: f64) -> bool {
        self.standoff(way) + self.node_of(way) < length - ON_EDGE
    }

    /// How far from an end the middle leg of a line stands that leaves along `way` and runs `length` to its end: the standoff, halved together with what the line asks for past its turn until
    /// the two fit.
    pub(super) fn turn(&self, way: Dir, length: f64) -> f64 {
        let (mut turn, mut node) = (self.standoff(way), self.node_of(way));
        // A line shorter than an edge is wide has room for a share of its own length.
        let room = length - ON_EDGE.min(length / 4.0);
        for _ in 0..MAX_HALVES {
            if turn + node < room {
                break;
            }
            (turn, node) = (turn / 2.0, node / 2.0);
        }
        turn
    }

    /// Whether a line that leaves along `way` and runs `length` to its end has room for its turn once that is halved, together with what the line asks for past it, twice at the most.
    pub(in crate::draw) fn has_room_halved(&self, way: Dir, length: f64) -> bool {
        (self.standoff(way) + self.node_of(way)) / 4.0 < length - ON_EDGE
    }

    /// The part of its lengths that a line keeps whose leg stands between two boxes with `room` between them, the leg a standoff along `aside` off each: 1, halved until the two have room.
    pub(in crate::draw) fn share_between(&self, aside: Dir, room: f64) -> f64 {
        let mut share = 1.0;
        for _ in 0..MAX_HALVES {
            if 2.0 * self.standoff(aside) * share <= room + ON_EDGE {
                break;
            }
            share /= 2.0;
        }
        share
    }

    /// The Connector to shape of a leg that leaves along `way`.
    pub(super) fn node_of(&self, way: Dir) -> f64 {
        if way.horizontal() { self.node.0 } else { self.node.1 }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/lengths/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/lengths/kani_proofs.rs"]
mod kani_proofs;
