//! The samples of the line patterns in the Dash type list. **A pattern that is a line of dashes and dots is drawn as a line has it, and all of them at one scale**, so that
//! two whose repeats differ in length alone are two samples. A pattern with any other mark has none here: the list lays its master's picture side by side.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::stencil::{ensure_master, find_master};
use diacraft_render::PatternDashes;
use egui::{Color32, Painter, Rect, Stroke, pos2, vec2};

/// The width of a sample: about what the dashes' own samples take, so the names line up.
pub(crate) const SAMPLE_W: f32 = 84.0;

/// The line of the samples, in paper inches: one point thick.
const LINE_WEIGHT: f64 = 1.0 / 72.0;
/// How long one thickness of that line is on a sample, in points: the longest repeats of Custom Line Patterns still show each of their marks, and the shortest their gaps.
const THICKNESS: f64 = 0.4;
/// How thick a dash is drawn, and the radius of a dot: thicker than to scale, so that they are seen.
const DASH_PEN: f32 = 1.5;
const DOT_RADIUS: f32 = 0.8;
/// The most marks of a sample.
const MOST_MARKS: usize = 200;
/// A mark of less than this many thicknesses of the line is a dot: the reading of its piece can leave a dot a rounding of a length.
const NOUGHT: f64 = 1.0e-6;
/// A dash of which the sample's end leaves less than this many points is left out: nobody sees it, and it is no dot.
const SHORTEST: f64 = 0.3;

/// The samples the pane has worked out, by the id of the master: `None` for a pattern that is no line of dashes.
#[derive(Debug, Default)]
pub(crate) struct PatternSamples {
    known: BTreeMap<&'static str, Option<Marks>>,
}

/// The marks of a sample from left to right: where each begins and ends, in points from the sample's left edge. A dot ends where it begins.
pub(crate) type Marks = Arc<[(f32, f32)]>;

impl PatternSamples {
    /// The marks of the sample of the built-in master `id`; `None` for a pattern that is no line of dashes, and for a master that cannot be had (yet).
    pub(crate) fn of(&mut self, id: &str) -> Option<Marks> {
        let spec = find_master(id)?;
        if let Some(known) = self.known.get(spec.id) {
            return known.clone();
        }
        let mut doc = Document::new_blank();
        // A master whose stencil's file has not come is asked for again.
        let master = ensure_master(&mut doc, spec).ok()?;
        let list = PatternDashes::of(&doc, master).and_then(|dashes| dashes.on_line(LINE_WEIGHT, 1.0));
        let marks = list.map(|list| marks(&list));
        self.known.insert(spec.id, marks.clone());
        marks
    }
}

/// The marks of a sample of the line whose marks and gaps are `list`, in thicknesses of the line and a mark first.
fn marks(list: &[f64]) -> Marks {
    let (mut at, mut out) = (0.0_f64, Vec::new());
    for [mark, gap] in list.as_chunks::<2>().0.iter().cycle().take(MOST_MARKS) {
        if at >= f64::from(SAMPLE_W) {
            break;
        }
        let long = if *mark < NOUGHT { 0.0 } else { mark * THICKNESS };
        let end = (at + long).min(f64::from(SAMPLE_W));
        if long == 0.0 || end - at >= SHORTEST {
            out.push((at as f32, end as f32));
        }
        at += (mark + gap) * THICKNESS;
    }
    out.into()
}

/// The square of a dot whose left edge is at `left` on the line at `line_y`, with its edges on whole pixels of a screen of `scale` pixels to a point.
fn dot_square(left: f32, line_y: f32, scale: f32) -> Rect {
    let side_pixels = (2.0 * DOT_RADIUS * scale).round().max(1.0);
    let left_pixels = (left * scale).round();
    let top_pixels = ((line_y * scale).round() - side_pixels / 2.0).round();
    Rect::from_min_size(pos2(left_pixels / scale, top_pixels / scale), vec2(side_pixels / scale, side_pixels / scale))
}

/// Paints `marks` in `ink` along the middle of `rect`.
pub(crate) fn paint(painter: &Painter, rect: Rect, marks: &[(f32, f32)], ink: Color32) {
    let scale = painter.pixels_per_point();
    let y = (rect.center().y * scale).round() / scale;
    for &(from, to) in marks {
        if to > from {
            painter.line_segment([pos2(rect.left() + from, y), pos2(rect.left() + to, y)], Stroke::new(DASH_PEN, ink));
        } else {
            painter.rect_filled(dot_square(rect.left() + from, y, scale), 0.0, ink);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/format_shape/pattern_samples/tests.rs"]
mod tests;
