//! One painted path of a drawing, and what it covers of another.
//!
//! The questions are answered on the runs cut into short lines, in the units of the file. `grain`, a 400th of the longer side of the box, is the
//! finest thing that is told apart.

use crate::generators::icons::svg::{Pt, Run, Seg};

/// How many lines a curve is cut into.
const PIECES: u32 = 16;
/// The most points between two ends of a line.
const MOST_STEPS: f64 = 400.0;

/// One painted path of a drawing.
pub(super) struct Part {
    /// Its place in the file, from the back.
    pub(super) at: usize,
    /// What fills it, before anything is found hidden.
    pub(super) fill: Option<Ink>,
    /// Whether its fill lies on the same fill and shows nothing.
    pub(super) unseen_fill: bool,
    pub(super) stroke: Option<Stroke>,
    pub(super) runs: Vec<Run>,
    /// The width of its stroke in the units of the file, 0 for none.
    width: f64,
    grain: f64,
    /// Its runs cut into lines, each closed for a filled path.
    lines: Vec<Vec<At>>,
    /// Points along its runs, close enough that nothing worth a look lies between two.
    points: Vec<At>,
    /// Its box with its stroke: left, top, right, bottom.
    reach: [f64; 4],
}

/// What paints a fill or a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ink {
    /// The fill of the shape.
    Fill,
    /// The colour of the shape's line.
    Line,
    /// A colour of the drawing's own.
    Colour([u8; 3]),
}

/// A stroke: its width is a share of the shape's own line, or inches for a colour of the drawing's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stroke {
    pub(super) ink: Ink,
    pub(super) width: f64,
    pub(super) dashed: bool,
}

type At = (f64, f64);

impl Part {
    pub(super) fn new(at: usize, (fill, stroke): (Option<Ink>, Option<Stroke>), width: f64, runs: Vec<Run>, grain: f64) -> Part {
        let lines: Vec<Vec<At>> = runs.iter().map(flattened).collect();
        let points = lines.iter().flat_map(|line| spaced(line, grain * 2.0)).collect();
        let mut reach = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for (x, y) in lines.iter().flatten() {
            let half = width / 2.0;
            reach = [reach[0].min(x - half), reach[1].min(y - half), reach[2].max(x + half), reach[3].max(y + half)];
        }
        Part { at, fill, unseen_fill: false, stroke, runs, width, grain, lines, points, reach }
    }

    /// Whether the path takes a fill that shows.
    pub(super) fn fills(&self) -> bool {
        self.fill.is_some() && !self.unseen_fill
    }

    /// Whether what this part paints and what `other` paints share a place, so that their order shows.
    pub(super) fn meets(&self, other: &Part) -> bool {
        let near = (self.width + other.width) / 2.0 + self.grain / 5.0;
        self.near(other)
            && ((self.fill.is_some() && other.points.iter().any(|p| self.holds_point(*p, 0.0)))
                || (other.fill.is_some() && self.points.iter().any(|p| other.holds_point(*p, 0.0)))
                || self.points.iter().any(|p| other.distance(*p) <= near))
    }

    /// Whether the fills of the two parts share a place that their strokes leave open.
    pub(super) fn overlaps(&self, other: &Part) -> bool {
        let depth = 0.45 * (self.width + other.width) + self.finest(other);
        self.near(other) && (self.lines == other.lines || self.holds_a_point_of(other, depth) || other.holds_a_point_of(self, depth))
    }

    /// Whether the fill of this part hides a piece of the stroke of `other`.
    pub(super) fn hides_line(&self, other: &Part) -> bool {
        other.stroke.is_some() && self.near(other) && self.holds_a_point_of(other, self.shown_past(other))
    }

    /// Whether the fill of this part shows nothing, given the parts `before` it: it lies whole on a fill of the same ink, and no line runs between.
    pub(super) fn lies_unseen(&self, before: &[Part]) -> bool {
        if self.fill.is_none() || self.stroke.is_none() {
            return false;
        }
        for other in before.iter().rev().filter(|other| self.near(other)) {
            if other.fill.is_some() && self.overlaps(other) {
                return other.fill == self.fill && other.holds_whole(self);
            }
            if self.hides_line(other) {
                return false;
            }
        }
        false
    }

    /// Whether the area of `other` lies in this one's.
    fn holds_whole(&self, other: &Part) -> bool {
        let edge = self.grain * 0.4;
        other.points.iter().all(|p| self.holds_point(*p, 0.0) || self.distance(*p) <= edge) && !other.holds_a_point_of(self, other.shown_past(self))
    }

    /// How deep in this part's area a line of `other` has to run to show past this part's own stroke.
    fn shown_past(&self, other: &Part) -> f64 {
        ((self.width - other.width) / 2.0).max(0.0) + self.finest(other)
    }

    /// The finest difference that is told apart between two parts.
    fn finest(&self, other: &Part) -> f64 {
        0.05 * self.width.max(other.width) + self.grain / 4.0
    }

    fn near(&self, other: &Part) -> bool {
        let ([l, t, r, b], [ol, ot, or, ob]) = (self.reach, other.reach);
        l < or && ol < r && t < ob && ot < b
    }

    fn holds_a_point_of(&self, other: &Part, depth: f64) -> bool {
        other.points.iter().any(|p| self.holds_point(*p, depth))
    }

    /// Whether `p` is in the area, more than `depth` from its edge (the even-odd rule).
    fn holds_point(&self, p: At, depth: f64) -> bool {
        let crossed = self.lines.iter().map(|line| crossings(line, p)).sum::<usize>();
        crossed % 2 == 1 && (depth <= 0.0 || self.distance(p) > depth)
    }

    /// How far `p` is from the runs.
    fn distance(&self, p: At) -> f64 {
        self.lines.iter().flat_map(|line| line.windows(2)).fold(f64::INFINITY, |least, ends| match ends {
            [a, b] => least.min(from_line(p, *a, *b)),
            _ => least,
        })
    }
}

/// A run cut into lines.
fn flattened(run: &Run) -> Vec<At> {
    let of = |p: Pt| (p.x, p.y);
    let mut out = vec![of(run.start)];
    let mut pen = of(run.start);
    for seg in &run.segs {
        let (first, second, end) = match *seg {
            Seg::Line(p) => {
                pen = of(p);
                out.push(pen);
                continue;
            }
            Seg::Quad(a, p) => {
                let third = |from: f64, to: f64| from + (to - from) * 2.0 / 3.0;
                ((third(pen.0, a.x), third(pen.1, a.y)), (third(p.x, a.x), third(p.y, a.y)), of(p))
            }
            Seg::Cubic(a, b, p) => (of(a), of(b), of(p)),
        };
        for piece in 1..=PIECES {
            let t = f64::from(piece) / f64::from(PIECES);
            let u = 1.0 - t;
            let on = |a: f64, b: f64, c: f64, d: f64| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
            out.push((on(pen.0, first.0, second.0, end.0), on(pen.1, first.1, second.1, end.1)));
        }
        pen = end;
    }
    out
}

/// Points along `line`, at most `step` apart.
fn spaced(line: &[At], step: f64) -> Vec<At> {
    let mut out = Vec::new();
    for ends in line.windows(2) {
        let [a, b] = ends else { continue };
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let count = ((dx * dx + dy * dy).sqrt() / step).ceil().clamp(1.0, MOST_STEPS);
        let mut n = 0.0;
        while n < count {
            out.push((a.0 + dx * n / count, a.1 + dy * n / count));
            n += 1.0;
        }
    }
    out.extend(line.last());
    out
}

/// How many times the closed `line` crosses the ray from `p` to the right.
fn crossings(line: &[At], p: At) -> usize {
    let closing = line.last().zip(line.first()).map(|(a, b)| [*a, *b]);
    let pairs = line.windows(2).filter_map(|ends| <[At; 2]>::try_from(ends).ok()).chain(closing);
    pairs.filter(|[a, b]| (a.1 > p.1) != (b.1 > p.1) && a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) > p.0).count()
}

/// How far `p` is from the line from `a` to `b`.
fn from_line(p: At, a: At, b: At) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let along = if length == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0) };
    let (x, y) = (p.0 - a.0 - along * dx, p.1 - a.1 - along * dy);
    (x * x + y * y).sqrt()
}
