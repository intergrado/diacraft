//! The sketch generator: a pure function from the rows of a shape's
//! `Geometry` sections to the hand-drawn line and fill outline, and the number of points it moved.
//!
//! The drawing is made in the shape's frame, before zoom, page transform or any output's units, and from the cells, the shape's ID and the
//! rows alone, so the window at any zoom, every export and every thread count draw the same curves. No clock, thread or machine
//! takes part. Nothing here reads a cell or draws: the frame clamps the cells ([`Cells::clamped`]) and hands over the sections
//! (`Frame::sketch_of` in `effects.rs`). Each row is a side, and each side is cut into equal steps (`outline.rs`, `steps.rs`). A stroke of
//! the pen runs through one to four sides, and its points move by the shape's running numbers (`strokes.rs`, `numbers.rs`); a B-spline runs
//! over them (`spline.rs`). A shape moves at most [`MAX_POINTS`], line and fill outline together: one that needs more is refused
//! ([`TooManyPoints`]) before any point is made.

mod cells;
mod numbers;
mod outline;
mod rounding;
mod side;
mod spline;
mod steps;
mod strokes;

pub use cells::Cells;
use numbers::Numbers;
use outline::{Run, runs};
use strokes::{Change, Stroke};

use crate::painting::line::ends::Tips;
use diacraft_geom::GeomRow;
use kurbo::{BezPath, Size};

/// Most points a sketch moves in one shape.
pub(crate) const MAX_POINTS: usize = 2_800;

/// A `Geometry` section as the sketch reads it: its rows, and whether its line and its fill are painted.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Section<'a> {
    pub rows: &'a [GeomRow],
    pub stroke: bool,
    pub fill: bool,
}

/// What draws one shape by hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sketcher {
    pub cells: Cells,
    /// The shape's ID on its page, which the sequence of its numbers starts at with `SketchSeed`.
    pub id: u32,
    /// Whether the line has a mark at either end (`BeginArrow` or `EndArrow`): each open path is then one stroke.
    pub headed: bool,
}

/// The sides of every section of a shape, and the points their painted parts move.
#[derive(Clone, Debug)]
pub(crate) struct Plan {
    sections: Vec<(Vec<Run>, bool, bool)>,
    pub points: usize,
}

/// A shape drawn by hand.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sketched {
    /// The strokes of the line, each a path of its own.
    pub stroke: BezPath,
    /// The outline of the fill, a ring a section.
    pub fill: BezPath,
    /// Where the line ends of `stroke` sit: the two ends of each open path as it is drawn.
    pub tips: Tips,
}

/// A shape that needs more points than it may move: it is not sketched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TooManyPoints;

impl Sketcher {
    /// The sides of `sections`, of a shape of `size` whose corners are rounded to `rounding`, counted and not yet drawn, so that a frame can
    /// charge the points as work first.
    ///
    /// # Errors
    ///
    /// [`TooManyPoints`] when the painted parts need more than [`MAX_POINTS`].
    pub(crate) fn plan(&self, sections: &[Section<'_>], size: Size, rounding: f64) -> Result<Plan, TooManyPoints> {
        let mut points = 0_usize;
        let mut out = Vec::with_capacity(sections.len());
        for section in sections {
            let found = runs(section.rows, size, rounding, self.cells.amount);
            let channels = usize::from(section.stroke) + usize::from(section.fill);
            let sides = found.iter().flat_map(|run| &run.sides);
            points = sides.fold(points, |total, side| total.saturating_add(side.steps.saturating_add(1).saturating_mul(channels)));
            if points > MAX_POINTS {
                return Err(TooManyPoints);
            }
            out.push((found, section.stroke, section.fill));
        }
        Ok(Plan { sections: out, points })
    }

    /// The hand-drawn line and fill outline of `plan`. The numbers go on from path to path and from section to section, through those that
    /// are not painted too.
    pub(crate) fn draw(&self, plan: &Plan) -> Sketched {
        let mut numbers = Numbers::start(self.cells.seed, self.id);
        let change = Change { line: self.cells.line_change, fill: self.cells.fill_change };
        let (mut stroke, mut fill) = (BezPath::new(), BezPath::new());
        let (mut begins, mut ends) = (Vec::new(), Vec::new());
        for (found, line, filled) in &plan.sections {
            let mut ring = false;
            for run in found {
                let headed = self.headed && !run.closed;
                if !(*line || *filled) {
                    strokes::pass_over(&run.sides, &mut numbers, headed);
                    continue;
                }
                let strokes = strokes::of_path(&run.sides, &mut numbers, change, headed);
                if *line {
                    draw_line(&strokes, &mut stroke);
                    if !run.closed {
                        begins.extend(strokes.first().and_then(|s| s.line.first().copied()));
                        ends.extend(strokes.last().and_then(|s| s.line.last().copied()));
                    }
                }
                if *filled {
                    ring |= draw_ring(&strokes, ring, &mut fill);
                }
            }
            if ring {
                fill.close_path();
            }
        }
        Sketched { stroke, fill, tips: Tips::new(begins, ends) }
    }
}

/// Each stroke as a curve of its own.
fn draw_line(strokes: &[Stroke], out: &mut BezPath) {
    for stroke in strokes {
        let Some(&first) = stroke.line.first() else { continue };
        out.move_to(first);
        spline::clamped(&stroke.line, out);
    }
}

/// The strokes of one path on the ring of its section, which goes on straight to a path that is not its first. Says whether there is a ring.
fn draw_ring(strokes: &[Stroke], open: bool, out: &mut BezPath) -> bool {
    let Some(&first) = strokes.first().and_then(|s| s.fill.first()) else { return false };
    if open {
        out.line_to(first);
    } else {
        out.move_to(first);
    }
    for stroke in strokes {
        spline::clamped(&stroke.fill, out);
    }
    true
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/effects/sketch/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/render/src/painting/effects/sketch/kani_proofs.rs"]
mod kani_proofs;
