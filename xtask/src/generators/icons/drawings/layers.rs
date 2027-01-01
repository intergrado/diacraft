//! The layers of a drawing: its paths sorted by look, from back to front, so that each layer can be one shape.
//!
//! A shape has one fill and one line for all its paths, fills them together by the even-odd rule, so that two areas that overlap would leave a hole,
//! and may draw its lines over its fills. So a path goes into the nearest earlier layer that paints as it does, overlaps none of its areas and hides
//! none of its lines, with nothing painted between that it would cover; else it starts a layer.

use super::file::Drawing;
use super::part::{Ink, Part, Stroke};

/// Paths that one fill and one line paint.
pub(super) struct Layer<'a> {
    /// What fills the paths that are filled, `None` where none is.
    pub(super) fill: Option<Ink>,
    /// What draws the paths that are drawn, `None` where none is.
    pub(super) stroke: Option<Stroke>,
    pub(super) parts: Vec<&'a Part>,
}

impl<'a> Layer<'a> {
    fn of(part: &'a Part) -> Layer<'a> {
        let mut layer = Layer { fill: None, stroke: None, parts: Vec::new() };
        layer.add(part);
        layer
    }

    fn add(&mut self, part: &'a Part) {
        if part.fills() {
            self.fill = part.fill;
        }
        self.stroke = part.stroke.or(self.stroke);
        self.parts.push(part);
    }

    /// Whether the layer's fill and line paint `part` as it is painted, with no hole and no line over it that it hides.
    fn takes(&self, part: &Part) -> bool {
        let same_fill = !part.fills() || self.fill.is_none() || self.fill == part.fill;
        let same_line = part.stroke.is_none() || self.stroke.is_none() || self.stroke == part.stroke;
        same_fill && same_line && (!part.fills() || self.parts.iter().all(|held| !(held.fills() && part.overlaps(held)) && !part.hides_line(held)))
    }
}

/// The parts of a drawing with the fills that show nothing marked: a detail that lies on its body stays one shape with it.
pub(super) fn marked(mut parts: Vec<Part>) -> Vec<Part> {
    for at in 0..parts.len() {
        let (before, rest) = parts.split_at_mut(at);
        if let Some(part) = rest.first_mut() {
            part.unseen_fill = part.lies_unseen(before);
        }
    }
    parts
}

/// The layers of `drawing`, from back to front.
pub(super) fn of(drawing: &Drawing) -> Vec<Layer<'_>> {
    let mut layers: Vec<Layer<'_>> = Vec::new();
    for part in &drawing.parts {
        let mut into = None;
        for (at, layer) in layers.iter().enumerate().rev() {
            if layer.takes(part) {
                into = Some(at);
                break;
            }
            if layer.parts.iter().any(|held| part.meets(held)) {
                break;
            }
        }
        match into.and_then(|at| layers.get_mut(at)) {
            Some(layer) => layer.add(part),
            None => layers.push(Layer::of(part)),
        }
    }
    layers
}

#[cfg(test)]
#[path = "../../../../../unit-tests/xtask/src/generators/icons/drawings/layers/tests.rs"]
mod tests;
