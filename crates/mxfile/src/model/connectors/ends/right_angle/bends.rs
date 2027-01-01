//! The bends of draw.io's route, which stand in place of a connector's waypoints.

use super::tidy;
use crate::read::geom::Pt;

/// draw.io's bends of a connector's route.
pub(in crate::model::connectors::ends) struct Bends {
    points: Vec<Pt>,
    /// A bend beside an end that is nearly level or upright with it is put so.
    squared: bool,
}

impl Bends {
    /// The bends of a route of level and upright legs.
    pub(in crate::model::connectors::ends) fn squared(points: Vec<Pt>) -> Option<Bends> {
        tidy::usable(&points).then_some(Bends { points, squared: true })
    }

    /// The bends of a route with a leg that may slant.
    pub(in crate::model::connectors::ends) fn slanting(points: Vec<Pt>) -> Option<Bends> {
        tidy::usable(&points).then_some(Bends { points, squared: false })
    }

    /// The first bend, which the source aims at, and the last, which the target does.
    pub(in crate::model::connectors::ends) fn aim(&self, source: bool) -> Option<Pt> {
        if source { self.points.first().copied() } else { self.points.last().copied() }
    }

    /// The points as the connector from `begin` to `end` keeps them. A connector with waypoints or a curve (`through`) keeps every bend.
    pub(in crate::model::connectors::ends) fn finish(self, begin: Pt, end: Pt, through: bool) -> Vec<Pt> {
        tidy::tidy(begin, self.points, end, self.squared, through)
    }
}
