//! The spacing cells that a new page holds beside its space between shapes: `BlockSize`, `LineToNode` and `LineToLine`. The usual values of its units, those of a scaled page, and which of them
//! the page writes (`templates/README.md`).

use diacraft_units::Unit;

use crate::draw::routing::{DEFAULT_LINE_TO_LINE, DEFAULT_LINE_TO_NODE, DEFAULT_SHAPE_SIZE};
use crate::stencil::Units;

/// Two lengths closer than this share of the larger one are the same.
const SAME: f64 = 1.0e-6;

/// The block size and the line spaces of a new page, each across and up: in millimetres on a metric page and in inches on a US one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spaces {
    pub units: Units,
    /// `BlockSizeX` and `BlockSizeY`: the average shape size.
    pub block: (f64, f64),
    /// `LineToNodeX` and `LineToNodeY`: connector to shape.
    pub line_to_node: (f64, f64),
    /// `LineToLineX` and `LineToLineY`: connector to connector.
    pub line_to_line: (f64, f64),
}

impl Spaces {
    pub const fn mm(block: (f64, f64), line_to_node: (f64, f64), line_to_line: (f64, f64)) -> Spaces {
        Spaces { units: Units::Metric, block, line_to_node, line_to_line }
    }

    pub const fn inches(block: (f64, f64), line_to_node: (f64, f64), line_to_line: (f64, f64)) -> Spaces {
        Spaces { units: Units::Us, block, line_to_node, line_to_line }
    }

    /// The usual ones of a page in `units`.
    pub const fn usual(units: Units) -> Spaces {
        match units {
            Units::Metric => Spaces::mm((5.0, 5.0), (2.5, 2.5), (2.5, 2.5)),
            Units::Us => Spaces::inches((0.25, 0.25), (0.125, 0.125), (0.125, 0.125)),
        }
    }

    /// The usual ones for a page in `units` whose space between shapes is `between`, in drawing units as inches, at `k` drawing units to a paper unit: where that space is the usual one times
    /// the scale, they are times the scale too, along the same axis; else they are as such.
    pub(crate) fn for_between(units: Units, between: (f64, f64), k: f64) -> Spaces {
        let usual = Spaces::usual(units);
        let factor = |space: f64| if is_same(space, usual_between(units) * k) { k } else { 1.0 };
        let (x, y) = (factor(between.0), factor(between.1));
        let times = |(a, b): (f64, f64)| (a * x, b * y);
        Spaces { units, block: times(usual.block), line_to_node: times(usual.line_to_node), line_to_line: times(usual.line_to_line) }
    }

    /// The cells that a new page with these holds, at `k` drawing units to a paper inch, each with its name, its length and the unit of that length. A metric page holds all six, so that another
    /// program reads the same; a US page only the ones that differ from what it reads without them: a block size of 0.25 in on paper, and line spaces of 0.125 in of the drawing.
    pub(crate) fn written(self, k: f64) -> impl Iterator<Item = (&'static str, f64, Unit)> {
        let unit = match self.units {
            Units::Metric => Unit::Millimetre,
            Units::Us => Unit::Inch,
        };
        [
            ("BlockSizeX", self.block.0, DEFAULT_SHAPE_SIZE * k),
            ("BlockSizeY", self.block.1, DEFAULT_SHAPE_SIZE * k),
            ("LineToNodeX", self.line_to_node.0, DEFAULT_LINE_TO_NODE),
            ("LineToNodeY", self.line_to_node.1, DEFAULT_LINE_TO_NODE),
            ("LineToLineX", self.line_to_line.0, DEFAULT_LINE_TO_LINE),
            ("LineToLineY", self.line_to_line.1, DEFAULT_LINE_TO_LINE),
        ]
        .into_iter()
        .filter(move |&(_, length, unread)| self.units == Units::Metric || !is_same(unit.to_internal(length), unread))
        .map(move |(name, length, _)| (name, length, unit))
    }
}

/// The usual space between shapes of a new page in `units`, in inches: 7.5 mm or 0.375 in.
pub(crate) fn usual_between(units: Units) -> f64 {
    match units {
        Units::Metric => Unit::Millimetre.to_internal(7.5),
        Units::Us => 0.375,
    }
}

fn is_same(a: f64, b: f64) -> bool {
    (a - b).abs() <= SAME * a.abs().max(b.abs())
}
