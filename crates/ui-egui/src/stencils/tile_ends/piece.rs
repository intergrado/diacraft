//! A piece of a mark: points in units of `S`, `x` back from the tip along the line and `y` across it.

use egui::{Color32, Mesh, Painter, Pos2, Shape, Stroke};

use super::Mark;
use super::pattern::{dashes, patterned};
use crate::edit::geom::P;
use crate::stencils::Figure;
use crate::window::widgets::closed_outline::closed_outline;

/// How many sides the polygon that stands for a disc has: a multiple of four, so that its top, bottom, left and right are on it.
const DISC_SIDES: usize = 16;

/// A piece of a mark: points in units of `S`, `x` back from the tip along the line and `y` across it. A closed piece does not repeat its first point.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Piece {
    /// A closed form filled with ink.
    Solid(Vec<(f64, f64)>),
    /// A closed form that is an outline only.
    Hollow(Vec<(f64, f64)>),
    /// Strokes with no closed area.
    Open(Vec<(f64, f64)>),
}

impl Piece {
    pub(super) fn points(&self) -> &[(f64, f64)] {
        match self {
            Piece::Solid(p) | Piece::Hollow(p) | Piece::Open(p) => p,
        }
    }
}

fn triangle(from: f64, len: f64) -> Vec<(f64, f64)> {
    vec![(from, 0.0), (from + len, 1.0), (from + len, -1.0)]
}

/// A head 2 long and `half` across at its back corners, the back cut in to `apex`.
fn head(half: f64, apex: f64) -> Vec<(f64, f64)> {
    vec![(0.0, 0.0), (2.0, half), (apex, 0.0), (2.0, -half)]
}

fn diamond(from: f64) -> Vec<(f64, f64)> {
    vec![(from, 0.0), (from + 2.25, 1.12), (from + 4.5, 0.0), (from + 2.25, -1.12)]
}

/// A disc 1.5 across with its centre `x` back from the tip.
fn disc(x: f64) -> Vec<(f64, f64)> {
    (0..DISC_SIDES)
        .map(|k| {
            let turn = std::f64::consts::TAU * k as f64 / DISC_SIDES as f64;
            (x + 0.75 * turn.cos(), 0.75 * turn.sin())
        })
        .collect()
}

/// A square 1.5 across with its centre `x` back from the tip.
fn square(x: f64) -> Vec<(f64, f64)> {
    vec![(x - 0.75, -0.75), (x + 0.75, -0.75), (x + 0.75, 0.75), (x - 0.75, 0.75)]
}

fn open_head(from: f64, len: f64) -> Vec<(f64, f64)> {
    vec![(from + len, 1.0), (from, 0.0), (from + len, -1.0)]
}

fn bar(x: f64) -> Vec<(f64, f64)> {
    vec![(x, 0.75), (x, -0.75)]
}

fn fork() -> Vec<(f64, f64)> {
    vec![(0.0, 0.75), (1.5, 0.0), (0.0, -0.75)]
}

/// The line run along the axis from the vertex to `to`, where the line of a mark must show between its parts.
fn spine(to: f64) -> Vec<(f64, f64)> {
    vec![(0.0, 0.0), (to, 0.0)]
}

/// A disc at the tip, hollow (31 to 33) or solid (35 to 37), with these bars behind it.
fn disc_and_bars(number: u8, bars: &[f64]) -> Mark {
    let first = if number < 35 { Piece::Hollow(disc(0.75)) } else { Piece::Solid(disc(0.75)) };
    Mark { pieces: std::iter::once(first).chain(bars.iter().map(|x| Piece::Open(bar(*x)))).collect(), stop: 1.5 }
}

/// The mark of a line end number: the kind gives it, in the box. **254, a master used as the end, is drawn as number 4**;
/// 0, and a number that is none of the 45, have none.
pub(super) fn mark(number: u8) -> Option<Mark> {
    let make = |pieces: Vec<Piece>, stop: f64| Some(Mark { pieces, stop });
    let (solid, hollow, open) = (Piece::Solid, Piece::Hollow, Piece::Open);
    match number {
        1 => make(vec![open(open_head(0.0, 1.0))], 0.0),
        2 => make(vec![solid(triangle(0.0, 1.0))], 1.0),
        3 => make(vec![open(open_head(0.0, 2.0))], 0.0),
        4 | 254 => make(vec![solid(triangle(0.0, 2.0))], 2.0),
        5 => make(vec![solid(head(0.995, 1.75))], 1.75),
        6 => make(vec![solid(head(1.01, 2.25))], 2.25),
        7 => make(vec![open(vec![(1.84, 0.96), (0.5, 0.48), (0.08, 0.0), (0.5, -0.48), (1.84, -0.96)])], 0.0),
        8 => make(vec![solid(head(1.0, 1.5))], 1.5),
        9 => make(vec![open(vec![(-1.0, 1.0), (1.0, -1.0)])], 0.0),
        10 | 42 => make(vec![solid(disc(0.0))], 0.75),
        11 => make(vec![solid(square(0.0))], 0.75),
        12 => make(vec![open(open_head(0.0, 3.0))], 0.0),
        13 => make(vec![solid(triangle(0.0, 3.0))], 3.0),
        14 => make(vec![hollow(triangle(0.0, 3.0))], 3.0),
        15 => make(vec![hollow(triangle(0.0, 1.0))], 1.0),
        16 => make(vec![hollow(triangle(0.0, 2.0))], 2.0),
        17 => make(vec![hollow(head(1.0, 1.75))], 1.75),
        18 => make(vec![hollow(head(1.01, 2.25))], 2.25),
        19 => make(vec![hollow(head(1.0, 1.5))], 1.5),
        20 => make(vec![hollow(disc(0.0))], 0.75),
        21 => make(vec![hollow(square(0.0))], 0.75),
        22 => make(vec![hollow(diamond(0.0))], 4.5),
        23 => make(vec![open(vec![(1.5, -1.0), (2.5, 1.0)])], 0.0),
        24 => make(vec![open(bar(1.5))], 0.0),
        25 => make(vec![open(bar(1.5)), open(bar(2.25))], 0.0),
        26 => make(vec![open(bar(1.5)), open(bar(2.25)), open(bar(3.0))], 0.0),
        27 => make(vec![open(fork())], 0.0),
        28 => make(vec![open(fork()), open(bar(2.0))], 0.0),
        29 => make(vec![open(fork()), hollow(disc(2.25))], 3.0),
        30 => make(vec![open(bar(0.75)), open(spine(1.5)), hollow(disc(2.25))], 3.0),
        31 | 35 => Some(disc_and_bars(number, &[2.25])),
        32 | 36 => Some(disc_and_bars(number, &[2.25, 3.0])),
        33 | 37 => Some(disc_and_bars(number, &[2.25, 3.0, 3.75])),
        34 => make(vec![hollow(disc(0.75)), hollow(diamond(1.5))], 6.0),
        38 => make(vec![solid(disc(0.75)), hollow(diamond(1.5))], 6.0),
        39 | 40 => {
            let (first, second) = (triangle(0.0, 2.0), vec![(2.0, 0.0), (4.0, 1.0), (4.0, -1.0)]);
            let paint = |form: Vec<(f64, f64)>| if number == 40 { Piece::Hollow(form) } else { Piece::Solid(form) };
            make(vec![paint(first), paint(second)], 4.0)
        }
        41 => make(vec![hollow(disc(0.75))], 1.5),
        43 => make(vec![open(open_head(0.0, 2.0)), open(open_head(2.0, 2.0))], 0.0),
        44 => make(vec![open(open_head(0.0, 2.0)), open(bar(2.75))], 0.0),
        45 => make(vec![open(open_head(0.0, 2.0)), open(open_head(2.0, 2.0)), open(bar(4.75))], 0.0),
        _ => None,
    }
}

/// A closed polygon's points with the repeated first point left off.
fn ring(points: &[P]) -> &[P] {
    match points.split_last() {
        Some((last, rest)) if points.first() == Some(last) => rest,
        _ => points,
    }
}

// ---- painting --------------------------------------------------------------------------------------------------------------------------

/// The open part of a tile's figure: its lines as the pattern says, then the solid marks filled and the other marks stroked. `at` maps a point of the figure to the tile.
/// **The closed part of a hollow mark is painted with `fill` before its outline** (the inside of a hollow mark takes the fill the drawing's shape has, and a tile's
/// shape has the theme's tile fill, `Tokens::stencil_fill`, the same that the body of a box tile has: transparent in both themes, so the panel shows through).
pub(crate) fn paint(painter: &Painter, figure: &Figure, at: &dyn Fn(&P) -> Pos2, pen: Stroke, fill: Color32) {
    for (place, line) in figure.lines.iter().enumerate() {
        let on_tile = |piece: &Vec<P>| {
            let mut points: Vec<Pos2> = piece.iter().map(at).collect();
            // The painter makes points that are no numbers of a path that starts with one point three times over.
            points.dedup();
            points
        };
        let pieces = figure.accents.outline_of_line(place, line).iter().map(on_tile);
        match dashes(figure.accents.pattern_of_line(place).unwrap_or(figure.pattern)) {
            Some(table) => painter.extend(patterned(pieces.collect(), pen, table)),
            None => painter.extend(pieces.map(|points| Shape::line(points, pen))),
        }
    }
    for (polygon, triangles) in &figure.fills {
        let mut mesh = Mesh::default();
        for p in polygon {
            mesh.colored_vertex(at(p), pen.color);
        }
        for t in triangles {
            let [a, b, c] = t.map(|i| u32::try_from(i).unwrap_or(0));
            mesh.add_triangle(a, b, c);
        }
        painter.add(Shape::mesh(mesh));
        // The outline is drawn as well, in the same ink: the fill's edge is not smoothed, a stroke's is.
        painter.add(closed_outline(ring(polygon).iter().map(at).collect(), pen));
    }
    for mark in &figure.marks {
        let closed = mark.len() > 3 && mark.first() == mark.last();
        if closed && fill.a() > 0 {
            // Every closed mark is a star-shaped polygon from its first point (a head with a hollowed back is not convex, a disc is 16 sides), so a fan from it covers exactly the form.
            let corners: Vec<Pos2> = ring(mark).iter().map(at).collect();
            if let Some((first, rest)) = corners.split_first() {
                for pair in rest.windows(2) {
                    if let [a, b] = pair {
                        painter.add(Shape::convex_polygon(vec![*first, *a, *b], fill, Stroke::NONE));
                    }
                }
            }
        }
        painter.add(if closed { closed_outline(ring(mark).iter().map(at).collect(), pen) } else { Shape::line(mark.iter().map(at).collect(), pen) });
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/tile_ends/piece/tests.rs"]
mod tests;
