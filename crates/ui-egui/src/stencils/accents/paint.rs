//! How the accents of a figure are painted on its tile.

use egui::emath::Rot2;
use egui::epaint::TextShape;
use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontFamily, FontId, Mesh, Painter, Pos2, Shape, Stroke};

use super::super::Figure;
use super::super::tile_ends::{dashes, patterned};
use super::Word;
use crate::edit::geom::P;
use crate::window::fonts::strong_family;
use crate::window::theme::faded;
use crate::window::widgets::closed_outline::closed_outline;

/// How much of the ink a pale tint has.
const TINT: f32 = 0.25;

/// Fills the parts of `figure` that are solid with `ink` and the tinted ones with a pale tint of it. `at` maps a point of the figure to the tile. Their outlines are drawn over them, so the
/// edges of the fill, which are not smoothed, do not show.
pub(crate) fn paint_fills(painter: &Painter, figure: &Figure, at: &dyn Fn(&P) -> Pos2, ink: Color32) {
    let accents = &figure.accents;
    let fills = accents.tinted.iter().map(|area| (area, faded(ink, TINT))).chain(accents.solid.iter().map(|area| (area, ink)));
    for (area, colour) in fills {
        let Some((points, triangles)) = figure.areas.get(*area) else { continue };
        let mut mesh = Mesh::default();
        for p in points {
            mesh.colored_vertex(at(p), colour);
        }
        for t in triangles {
            let [a, b, c] = t.map(|i| u32::try_from(i).unwrap_or(0));
            mesh.add_triangle(a, b, c);
        }
        painter.add(Shape::mesh(mesh));
    }
}

/// The outline of the closed part `area` of `figure`, whose ring is `ring`: broken if its line is, and without the bridges between its parts.
pub(crate) fn outline(figure: &Figure, area: usize, ring: &Vec<P>, at: &dyn Fn(&P) -> Pos2, pen: Stroke) -> Vec<Shape> {
    let drawn = figure.accents.outline_of_area(area, ring);
    let paths = drawn.iter().map(|path| path.iter().map(at).collect::<Vec<Pos2>>());
    if let Some(table) = figure.accents.pattern_of_area(area).and_then(dashes) {
        return patterned(paths.collect(), pen, table);
    }
    let whole = drawn.first().is_some_and(|path| std::ptr::eq(path, ring));
    let is_ring = |path: &[Pos2]| path.len() > 3 && path.first() == path.last();
    paths.map(|path| if whole || is_ring(&path) { closed_outline(path, pen) } else { Shape::line(path, pen) }).collect()
}

/// Writes the words of `figure`, a unit of which is `side` points long, in `ink`.
pub(in super::super) fn paint_words(painter: &Painter, figure: &Figure, at: &dyn Fn(&P) -> Pos2, side: f32, ink: Color32) {
    for word in &figure.accents.words {
        let galley = painter.layout_job(written(word, side, ink));
        let middle = at(&word.at);
        // The painter turns the letters clockwise about their upper left corner.
        let turn = -word.angle as f32;
        let corner = middle - Rot2::from_angle(turn) * (galley.size() * 0.5);
        painter.add(TextShape::new(corner, galley, ink).with_angle(turn));
    }
}

/// `word` set in the window's own face, in the size the figure gives it to the nearest half point.
fn written(word: &Word, side: f32, ink: Color32) -> LayoutJob {
    let size = ((word.size as f32 * side * 2.0).round() * 0.5).clamp(1.0, 200.0);
    let family = if word.strong { strong_family() } else { FontFamily::Proportional };
    let underline = if word.underlined { Stroke::new(0.7, ink) } else { Stroke::NONE };
    LayoutJob::single_section(word.text.clone(), TextFormat { font_id: FontId::new(size, family), color: ink, underline, ..TextFormat::default() })
}
