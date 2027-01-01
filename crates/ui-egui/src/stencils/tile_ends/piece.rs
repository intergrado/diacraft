//! A piece of a mark: points in units of `S`, `x` back from the tip along the line and `y` across it.

use diacraft_render::{LineEndForm, LineEndPaint, LineEndPiece};
use egui::{Color32, Mesh, Painter, Pos2, Shape, Stroke};

use super::Mark;
use super::pattern::{dashes, patterned};
use crate::edit::geom::P;
use crate::stencils::Figure;
use crate::window::widgets::closed_outline::closed_outline;
use crate::window::widgets::filled_polygon::filled_polygon;

/// How many sides the polygon that stands for a disc has: a multiple of four, so that its top, bottom, left and right are on it.
const DISC_SIDES: usize = 16;

/// How near the points of an outline with arcs stay to it, in units of the mark's size.
const FLATNESS: f64 = 0.002;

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

/// The corners of a closed form: a disc stands as a polygon of [`DISC_SIDES`] sides, an outline with arcs as points on it.
fn corners(form: &LineEndForm) -> Vec<(f64, f64)> {
    match form {
        LineEndForm::Poly(points) => points.clone(),
        LineEndForm::Disc(x, r) => (0..DISC_SIDES)
            .map(|k| {
                let turn = std::f64::consts::TAU * k as f64 / DISC_SIDES as f64;
                (x + r * turn.cos(), r * turn.sin())
            })
            .collect(),
        LineEndForm::Square(x, half) => vec![(x - half, -half), (x + half, -half), (x + half, *half), (x - half, *half)],
        LineEndForm::Outline(outline) => {
            let mut points: Vec<(f64, f64)> = outline.points(FLATNESS).iter().map(|p| (p.x, p.y)).collect();
            points.pop();
            points
        }
    }
}

/// The mark of a line end number: the page's own ([`diacraft_render::line_end_art`]). **254, a master used as the end, is drawn as number 4**; 0, and a number that
/// is none of the 45, have none.
pub(super) fn mark(number: u8) -> Option<Mark> {
    let page = diacraft_render::line_end_art(if number == 254 { 4 } else { i64::from(number) })?;
    let pieces = page
        .pieces
        .iter()
        .map(|piece| match piece {
            LineEndPiece::Open(points) => Piece::Open(points.clone()),
            LineEndPiece::Bent(outline) => Piece::Open(outline.points(FLATNESS).iter().map(|p| (p.x, p.y)).collect()),
            LineEndPiece::Closed(form, LineEndPaint::Solid) => Piece::Solid(corners(form)),
            LineEndPiece::Closed(form, LineEndPaint::Ring) => Piece::Hollow(corners(form)),
        })
        .collect();
    Some(Mark { pieces, stop: page.stop })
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
            Some(table) => painter.extend(patterned(pieces.collect(), pen, table, painter.pixels_per_point())),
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
            // A head with curved sides is not convex, nor star-shaped from its tip.
            painter.add(filled_polygon(&ring(mark).iter().map(at).collect::<Vec<Pos2>>(), fill));
        }
        painter.add(if closed { closed_outline(ring(mark).iter().map(at).collect(), pen) } else { Shape::line(mark.iter().map(at).collect(), pen) });
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/stencils/tile_ends/piece/tests.rs"]
mod tests;
