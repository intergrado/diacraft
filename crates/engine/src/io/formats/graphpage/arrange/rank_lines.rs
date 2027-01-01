//! How the connectors of a graph run from rank to rank: the route cells a reader gives them.

use diacraft_layout::Direction;

use crate::draw::{Flow, RouteStyle};

/// How the connectors of a graph run from rank to rank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RankLines {
    /// One straight leg.
    Straight,
    /// Right angles.
    RightAngle,
    /// Curves along right angles.
    Curved,
}

impl RankLines {
    /// `ShapeRouteStyle` and `ConLineRouteExt` of the connectors of a graph. One DiaCraft lays out with its ranks along `ranks` takes the flowchart style of that way, so each line leaves its
    /// shape on the side the next rank is on and enters the next shape on the side it comes from. One whose file places the shapes (`None`) keeps the right angle, whose sides
    /// go by where the shapes stand, and a straight line has no way.
    pub(crate) fn cells(self, ranks: Option<Direction>) -> (f64, f64) {
        let style = match (self, ranks) {
            (RankLines::Straight, _) => RouteStyle::Straight,
            (_, None) => RouteStyle::RightAngle,
            (_, Some(Direction::TopToBottom)) => RouteStyle::Flowchart(Flow::TopToBottom),
            (_, Some(Direction::LeftToRight)) => RouteStyle::Flowchart(Flow::LeftToRight),
            (_, Some(Direction::BottomToTop)) => RouteStyle::Flowchart(Flow::BottomToTop),
            (_, Some(Direction::RightToLeft)) => RouteStyle::Flowchart(Flow::RightToLeft),
        };
        (f64::from(style.code()), if self == RankLines::Curved { 2.0 } else { 1.0 })
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/graphpage/arrange/rank_lines/tests.rs"]
mod tests;
