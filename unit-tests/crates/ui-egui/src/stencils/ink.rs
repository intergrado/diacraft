//! The ink of what a tile paints, on the pixels of a screen: what a person sees of it, words left out.

use std::sync::Arc;

use egui::epaint::{Mesh, TessellationOptions, Tessellator};
use egui::{Rect, Shape, pos2, vec2};

use super::super::tile_art::paint_art;
use super::super::{Art, Figure};
use crate::window::theme::Tokens;

/// The side of the square a tile's picture is painted in, in points.
pub(in crate::stencils) const SIDE: f32 = 43.2;
/// The scalings of the screens that the pictures are asked on.
pub(in crate::stencils) const SCALINGS: [f32; 5] = [1.0, 1.15, 1.25, 1.5, 2.0];

/// How much ink each pixel of a square piece of a screen has, 0 to 1, from the top row down.
pub(in crate::stencils) struct Ink {
    pub(in crate::stencils) side: usize,
    pub(in crate::stencils) pixels: Vec<f32>,
}

impl Ink {
    /// `shapes`, painted on a square of `side` points of a screen with `scaling` pixels to a point.
    pub(in crate::stencils) fn of(shapes: Vec<Shape>, side: f32, scaling: f32) -> Ink {
        let mut tessellator = Tessellator::new(scaling, TessellationOptions::default(), [1, 1], Vec::new());
        let mut mesh = Mesh::default();
        for shape in shapes.into_iter().filter(|shape| !matches!(shape, Shape::Text(_))) {
            tessellator.tessellate_shape(shape, &mut mesh);
        }
        let side = (side * scaling).ceil() as usize;
        let mut ink = Ink { side, pixels: vec![0.0; side * side] };
        for corners in mesh.indices.as_chunks::<3>().0 {
            ink.fill(corners.map(|at| mesh.vertices[at as usize]).map(|v| (v.pos.x * scaling, v.pos.y * scaling, f32::from(v.color.a()) / 255.0)));
        }
        ink
    }

    /// The tile of `figure`, its picture's square `shift` points from the corner of the screen.
    pub(in crate::stencils) fn of_tile(figure: Figure, scaling: f32, shift: f32) -> Ink {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::fonts::font_definitions());
        ctx.set_pixels_per_point(scaling);
        ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear();
        let art = Art::Outline(Arc::new(figure));
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let painter = ui.ctx().layer_painter(egui::LayerId::background());
            assert!((painter.pixels_per_point() - scaling).abs() < 1.0e-6, "the screen has {} pixels to a point", painter.pixels_per_point());
            paint_art(&painter, Rect::from_min_size(pos2(shift, shift), vec2(SIDE, SIDE)), &art, &Tokens::get(ui.ctx()), true);
        });
        output.textures_delta.clear();
        Ink::of(output.shapes.into_iter().map(|clipped| clipped.shape).collect(), SIDE + 2.0 * shift, scaling)
    }

    /// Paints a triangle over the pixels, each asked at its middle: a hair beside it, so that a pixel on the edge of two triangles is in one of them.
    fn fill(&mut self, [a, b, c]: [(f32, f32, f32); 3]) {
        let whole = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        if whole.abs() < 1.0e-9 {
            return;
        }
        let rows = |of: fn(&(f32, f32, f32)) -> f32| {
            let all = [a, b, c].map(|corner| of(&corner));
            let (lo, hi) = (all.iter().copied().fold(f32::MAX, f32::min), all.iter().copied().fold(f32::MIN, f32::max));
            lo.floor().max(0.0) as usize..(hi.ceil().max(0.0) as usize).min(self.side)
        };
        let (across, down) = (rows(|corner| corner.0), rows(|corner| corner.1));
        for y in down {
            for x in across.clone() {
                let (px, py) = (x as f32 + 0.500_13, y as f32 + 0.500_29);
                let of_b = ((px - a.0) * (c.1 - a.1) - (py - a.1) * (c.0 - a.0)) / whole;
                let of_c = ((b.0 - a.0) * (py - a.1) - (b.1 - a.1) * (px - a.0)) / whole;
                let of_a = 1.0 - of_b - of_c;
                if of_a >= 0.0 && of_b >= 0.0 && of_c >= 0.0 {
                    let over = of_a * a.2 + of_b * b.2 + of_c * c.2;
                    let pixel = &mut self.pixels[y * self.side + x];
                    *pixel = over + *pixel * (1.0 - over);
                }
            }
        }
    }

    /// The ink of the pixel in the column `x` and the row `y`.
    pub(in crate::stencils) fn at(&self, x: usize, y: usize) -> f32 {
        self.pixels[y * self.side + x]
    }

    /// The ink of each column between the rows `from` and `to`, all of it together.
    pub(in crate::stencils) fn columns(&self, from: usize, to: usize) -> Vec<f32> {
        (0..self.side).map(|x| (from..to.min(self.side)).map(|y| self.at(x, y)).sum()).collect()
    }

    /// The ink of each row between the columns `from` and `to`, all of it together.
    pub(in crate::stencils) fn rows(&self, from: usize, to: usize) -> Vec<f32> {
        (0..self.side).map(|y| (from..to.min(self.side)).map(|x| self.at(x, y)).sum()).collect()
    }
}

/// The runs of `along` that have ink, each with where it begins, where it ends and how much ink it has: the marks of a row.
pub(in crate::stencils) fn marks(along: &[f32]) -> Vec<(usize, usize, f32)> {
    let mut found: Vec<(usize, usize, f32)> = Vec::new();
    for (at, ink) in along.iter().enumerate().filter(|(_, ink)| **ink > 0.02) {
        match found.last_mut().filter(|last| last.1 == at) {
            Some(last) => (last.1, last.2) = (at + 1, last.2 + ink),
            None => found.push((at, at + 1, *ink)),
        }
    }
    found
}
