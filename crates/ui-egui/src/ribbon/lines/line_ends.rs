//! The line ends the arrow menus offer: the 45 marks `format.shape` takes (`begin_arrow` and `end_arrow`, 0 to 45), each with a name and a
//! picture, both **ours**.
//!
//! **The names** say the kind of mark in DiaCraft's words (the specification names each by its kind, and no vendor's label is used). **The pictures** are the page's own
//! marks ([`diacraft_render::line_end_art`]), so a menu's picture and the line on the page agree. A mark's tip is on the end of the line and its body lies back along it.
//! **A hollow mark's closed part is painted with the fill the caller gives** (the tile fill of the theme, transparent) before its outline.

use diacraft_geom::LineEndOutline;
use diacraft_i18n::n_;
use diacraft_render::{LineEndForm, LineEndPaint, LineEndPiece};
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2};

use crate::window::widgets::closed_outline::closed_outline;
use crate::window::widgets::filled_polygon::filled_polygon;

/// The caption of each line end, by its number. Ours.
pub(crate) const NAMES: [&str; 46] = [
    // i18n: No mark at the end of a line.
    n_!("None"),
    n_!("Open head, short"),
    n_!("Triangle, short"),
    n_!("Open head"),
    n_!("Triangle"),
    n_!("Triangle, hollowed back"),
    n_!("Triangle, bulging back"),
    n_!("Open head, curved"),
    n_!("Slender head, hollowed back"),
    n_!("Slanted stroke through the end"),
    n_!("Disc"),
    n_!("Square"),
    n_!("Open head, long"),
    n_!("Long triangle"),
    n_!("Long triangle, hollow"),
    n_!("Triangle, short, hollow"),
    n_!("Triangle, hollow"),
    n_!("Triangle, hollowed back, hollow"),
    n_!("Triangle, bulging back, hollow"),
    n_!("Slender head, hollowed back, hollow"),
    n_!("Disc, hollow"),
    n_!("Square, hollow"),
    n_!("Long diamond, hollow"),
    n_!("Slanted stroke across"),
    n_!("One crossbar"),
    n_!("Two crossbars"),
    n_!("Three crossbars"),
    n_!("Fork"),
    n_!("Fork and crossbar"),
    n_!("Fork and disc"),
    n_!("Crossbar and disc"),
    n_!("Disc and crossbar, hollow"),
    n_!("Disc and two crossbars, hollow"),
    n_!("Disc and three crossbars, hollow"),
    n_!("Disc and long diamond, hollow"),
    n_!("Disc and crossbar"),
    n_!("Disc and two crossbars"),
    n_!("Disc and three crossbars"),
    n_!("Disc and long diamond"),
    n_!("Two triangles"),
    n_!("Two triangles, hollow"),
    n_!("Disc at the end, hollow"),
    n_!("Disc, second form"),
    n_!("Two open heads"),
    n_!("Open head and crossbar"),
    n_!("Two open heads and crossbar"),
];

/// How near the painted points of an outline with arcs stay to it, in units of the mark's size.
const FLATNESS: f64 = 0.002;

/// A closed form.
enum Form {
    Poly(Vec<At>),
    /// Centre `x` back from the tip, and radius.
    Disc(f32, f32),
    /// Centre `x` back from the tip, and half side.
    Square(f32, f32),
    /// The page's outline with arcs, made into points when it is painted.
    Outline(LineEndOutline),
}

/// One piece of a mark.
enum Piece {
    /// Filled in the line's colour.
    Solid(Form),
    /// An outline with nothing inside.
    Ring(Form),
    /// Strokes with no closed area.
    Open(Vec<At>),
    /// The page's stroke with arcs.
    Bent(LineEndOutline),
}

/// A mark: its pieces, and how far from the tip the shaft stops (0 for an open mark, whose line runs on to the tip).
pub(crate) struct Art {
    pieces: Vec<Piece>,
    stop: f32,
}

/// A point of a mark: along the line back from the tip, and across it, in units of the mark's size.
type At = (f32, f32);

impl Art {
    /// How far back from the tip the shaft stops, in units of the mark's size.
    pub(crate) fn stop(&self) -> f32 {
        self.stop
    }
}

/// The points of an outline with arcs, a closed one's first point not repeated.
fn flat(outline: &LineEndOutline) -> Vec<At> {
    let mut points: Vec<At> = outline.points(FLATNESS).iter().map(|p| point(&(p.x, p.y))).collect();
    if outline.closed {
        points.pop();
    }
    points
}

/// A number of the page's mark as a picture's.
#[expect(clippy::cast_possible_truncation, reason = "a mark's numbers are a few units at most")]
fn narrow(value: f64) -> f32 {
    value as f32
}

/// A point of the page's mark as a picture's.
fn point(&(along, across): &(f64, f64)) -> At {
    (narrow(along), narrow(across))
}

/// A closed form of the page's mark as a picture's.
fn form_of(form: &LineEndForm) -> Form {
    match form {
        LineEndForm::Poly(points) => Form::Poly(points.iter().map(point).collect()),
        LineEndForm::Disc(x, r) => Form::Disc(narrow(*x), narrow(*r)),
        LineEndForm::Square(x, half) => Form::Square(narrow(*x), narrow(*half)),
        LineEndForm::Outline(outline) => Form::Outline(outline.clone()),
    }
}

/// The art of line end `number`: the page's mark; `None` for 0 (no mark) and for a number past 45.
pub(crate) fn art(number: u8) -> Option<Art> {
    let page = diacraft_render::line_end_art(i64::from(number))?;
    let pieces = page
        .pieces
        .iter()
        .map(|piece| match piece {
            LineEndPiece::Open(points) => Piece::Open(points.iter().map(point).collect()),
            LineEndPiece::Bent(outline) => Piece::Bent(outline.clone()),
            LineEndPiece::Closed(form, LineEndPaint::Solid) => Piece::Solid(form_of(form)),
            LineEndPiece::Closed(form, LineEndPaint::Ring) => Piece::Ring(form_of(form)),
        })
        .collect();
    Some(Art { pieces, stop: narrow(page.stop) })
}

/// Paints `art` with its tip at `tip`, its body lying back along the line in direction `back` (1 to the right, -1 to the left), one unit being `unit` points.
/// **The closed part of a hollow mark is painted with `fill` before its outline**: the picture has no shape to take a fill from, so it takes the fill the theme gives a tile
/// (`Tokens::stencil_fill`, transparent in both themes), as the Shapes window's tiles do (`tile_ends.rs`).
pub(crate) fn paint(painter: &Painter, tip: Pos2, back: f32, unit: f32, art: &Art, ink: Color32, fill: Color32) {
    let at = |(along, across): At| pos2(tip.x + back * along * unit, tip.y + across * unit);
    let stroke = Stroke::new(1.3, ink);
    for piece in &art.pieces {
        match piece {
            Piece::Open(points) => {
                painter.add(Shape::line(points.iter().map(|p| at(*p)).collect(), stroke));
            }
            Piece::Bent(outline) => {
                painter.add(Shape::line(flat(outline).iter().map(|p| at(*p)).collect(), stroke));
            }
            Piece::Solid(form) => paint_form(painter, form, &at, unit, Some(ink), Stroke::NONE),
            Piece::Ring(form) => {
                if fill.a() > 0 {
                    paint_form(painter, form, &at, unit, Some(fill), Stroke::NONE);
                }
                paint_form(painter, form, &at, unit, None, stroke);
            }
        }
    }
}

fn paint_form(painter: &Painter, form: &Form, at: &impl Fn(At) -> Pos2, unit: f32, fill: Option<Color32>, stroke: Stroke) {
    match form {
        // The sides curve in, so the fill is cut into triangles; and they meet head on at the tip, where the painter's closed path would spike.
        Form::Outline(outline) => {
            let points: Vec<Pos2> = flat(outline).iter().map(|p| at(*p)).collect();
            match fill {
                Some(fill) => {
                    painter.add(filled_polygon(&points, fill));
                    // The edge of a mesh is jagged: a stroke one pixel wide over it smooths it.
                    painter.add(closed_outline(points, Stroke::new(painter.pixels_per_point().recip(), fill)));
                }
                None => {
                    painter.add(closed_outline(points, stroke));
                }
            }
        }
        Form::Poly(points) => {
            let points: Vec<Pos2> = points.iter().map(|p| at(*p)).collect();
            if let Some(fill) = fill {
                // Every polygon here is star-shaped from its first point (a head with a hollowed back is not convex), so a fan from it covers exactly the form.
                if let Some((first, rest)) = points.split_first() {
                    for pair in rest.windows(2) {
                        if let [a, b] = pair {
                            painter.add(Shape::convex_polygon(vec![*first, *a, *b], fill, Stroke::NONE));
                        }
                    }
                }
            } else {
                painter.add(Shape::closed_line(points, stroke));
            }
        }
        Form::Disc(x, r) => match fill {
            Some(fill) => {
                painter.circle_filled(at((*x, 0.0)), r * unit, fill);
            }
            None => {
                painter.circle_stroke(at((*x, 0.0)), r * unit, stroke);
            }
        },
        Form::Square(x, half) => {
            let rect = Rect::from_two_pos(at((x - half, -half)), at((x + half, *half)));
            match fill {
                Some(fill) => {
                    painter.rect_filled(rect, 0.0, fill);
                }
                None => {
                    painter.rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Middle);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/ribbon/lines/line_ends/tests.rs"]
mod tests;
