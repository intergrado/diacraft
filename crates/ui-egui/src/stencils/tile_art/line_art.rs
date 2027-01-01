//! The tiles of the built-in line patterns that are made of dashes and dots: each shows the line it makes ([`LinePicture`]), not the one piece that its master holds.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::stencil::store::LinePicture;
use diacraft_engine::stencil::{ensure_master, find_master};
use egui::{Color32, Painter, Rect, Stroke, pos2};

use crate::window::icons;

/// The radius of a dot, in points: wider than the line, so that a dot is seen at one pixel to a point.
const DOT_RADIUS: f32 = 1.4;

/// The pictures worked out for the tiles, by the id of the master: `None` for a line pattern that is no line of dashes and dots.
#[derive(Debug, Default)]
pub(crate) struct LineArts {
    known: BTreeMap<&'static str, Option<Arc<LinePicture>>>,
}

impl LineArts {
    /// The picture of the built-in line pattern `id`; `None` for a pattern that is no line of dashes and dots, and for a master that cannot be had (yet).
    pub(crate) fn of(&mut self, id: &str) -> Option<Arc<LinePicture>> {
        let spec = find_master(id)?;
        if let Some(known) = self.known.get(spec.id) {
            return known.clone();
        }
        let mut doc = Document::new_blank();
        // A master whose stencil's file has not come is asked for again.
        let master = ensure_master(&mut doc, spec).ok()?;
        let picture = LinePicture::of(&doc, master).map(Arc::new);
        self.known.insert(spec.id, picture.clone());
        picture
    }
}

/// Paints `picture` in `ink` along the middle of `rect`, as wide as it.
pub(super) fn paint(painter: &Painter, rect: Rect, picture: &LinePicture, ink: Color32) {
    let y = rect.center().y;
    let x = |share: f64| rect.left() + share as f32 * rect.width();
    for &(from, to) in picture.marks() {
        if to > from {
            painter.line_segment([pos2(x(from), y), pos2(x(to), y)], Stroke::new(icons::STENCIL_STROKE_WIDTH, ink));
        } else {
            painter.circle_filled(pos2(x(from), y), DOT_RADIUS, ink);
        }
    }
}
