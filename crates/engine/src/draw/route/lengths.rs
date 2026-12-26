//! The lengths the routes of a page are made with.

use diacraft_doc::Document;

use super::{Dir, P, STANDOFF, length_of, routing};
use crate::draw::read::{Reader, units_per_inch};
use crate::draw::route_clear::CLEARANCE;

/// How far a middle leg of a bridge goes past both standoff points when it has to go around (rule 6), in paper inches.
const JOG: f64 = STANDOFF;

/// What a bend costs in a bridge, in the units of length (paper inches): fewer bends win among bridges of about one length.
const BEND_COST: f64 = 0.5;

/// The lengths the routes of a page are made with, in its drawing units: each is a length on paper times the page's drawing scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lengths {
    /// The standoff of a leg along x and of one along y: [`STANDOFF`], and no less than the page's Connector to shape on that axis.
    pub(super) standoff: P,
    /// How far a middle leg goes past what it goes round (rules 6 and 7).
    pub(super) jog: f64,
    /// How near a box a middle leg of a way round may lie.
    pub(super) clearance: f64,
    /// What a bend costs, in units of length.
    pub(super) bend: f64,
}

impl Lengths {
    /// The lengths of a page of `per_inch` drawing units to a paper inch whose Connector to shape is `node`, in drawing units.
    pub(super) fn new(per_inch: f64, node: P) -> Lengths {
        let standoff = STANDOFF * per_inch;
        Lengths {
            standoff: (standoff.max(node.0), standoff.max(node.1)),
            jog: JOG * per_inch,
            clearance: CLEARANCE * per_inch,
            bend: BEND_COST * per_inch,
        }
    }

    /// The lengths of page `page`, read once for the routes made on it.
    pub(super) fn of(doc: &Document, page: u32) -> Lengths {
        let reader = Reader::new(doc);
        Lengths::new(units_per_inch(doc, page), routing::node_for_routes(&reader, page))
    }

    /// What the route `points` costs: its length, and [`Lengths::bend`] for each corner.
    #[expect(clippy::cast_precision_loss, reason = "a route has at most eight points, exact in f64")]
    pub(super) fn price(&self, points: &[P]) -> f64 {
        length_of(points) + self.bend * points.len().saturating_sub(2) as f64
    }

    /// The standoff of a leg that leaves along `way`.
    pub(super) fn standoff(&self, way: Dir) -> f64 {
        if way.horizontal() { self.standoff.0 } else { self.standoff.1 }
    }
}
