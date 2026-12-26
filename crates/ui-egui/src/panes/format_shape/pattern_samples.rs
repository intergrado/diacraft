//! The samples of the line patterns in the Dash type list. **A pattern that is a line of dashes and dots is drawn as a line has it, and all of them at one scale**, so that
//! two whose repeats differ in length alone are two samples. A pattern with any other mark has none here: the list lays its master's picture side by side.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::stencil::{ensure_master, find_master};
use diacraft_render::PatternDashes;
use egui::{Color32, Painter, Rect, Stroke, pos2};

/// The width of a sample: about what the dashes' own samples take, so the names line up.
pub(super) const SAMPLE_W: f32 = 84.0;

/// The line of the samples, in paper inches: one point thick.
const LINE_WEIGHT: f64 = 1.0 / 72.0;
/// How long one thickness of that line is on a sample, in points: the longest repeats of Custom Line Patterns still show each of their marks, and the shortest their gaps.
const THICKNESS: f64 = 0.4;
/// How thick a dash is drawn, and the radius of a dot: thicker than to scale, so that they are seen.
const DASH_PEN: f32 = 1.5;
const DOT_RADIUS: f32 = 0.8;
/// The most marks of a sample.
const MOST_MARKS: usize = 200;

/// The samples the pane has worked out, by the id of the master: `None` for a pattern that is no line of dashes.
#[derive(Debug, Default)]
pub(crate) struct PatternSamples {
    known: BTreeMap<&'static str, Option<Marks>>,
}

/// The marks of a sample from left to right: where each begins and ends, in points from the sample's left edge. A dot ends where it begins.
pub(super) type Marks = Arc<[(f32, f32)]>;

impl PatternSamples {
    /// The marks of the sample of the built-in master `id`; `None` for a pattern that is no line of dashes, and for a master that cannot be had (yet).
    pub(super) fn of(&mut self, id: &str) -> Option<Marks> {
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
        let end = (at + mark * THICKNESS).min(f64::from(SAMPLE_W));
        out.push((at as f32, end as f32));
        at += (mark + gap) * THICKNESS;
    }
    out.into()
}

/// Paints `marks` in `ink` along the middle of `rect`.
pub(super) fn paint(painter: &Painter, rect: Rect, marks: &[(f32, f32)], ink: Color32) {
    let y = rect.center().y;
    for &(from, to) in marks {
        if to > from {
            painter.line_segment([pos2(rect.left() + from, y), pos2(rect.left() + to, y)], Stroke::new(DASH_PEN, ink));
        } else {
            painter.circle_filled(pos2(rect.left() + from, y), DOT_RADIUS, ink);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/format_shape/pattern_samples/tests.rs"]
mod tests;
