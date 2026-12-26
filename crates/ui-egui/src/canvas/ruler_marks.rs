//! The marks on the rulers that say where a moving shape is: on each ruler three dotted lines, for the near edge, the middle and the far edge of the box that
//! is dragged.

use egui::{Color32, Painter, Rect, pos2};

use crate::app::DiacraftApp;
use crate::canvas::grid::RULER_THICKNESS;
use crate::canvas::view::View;
use crate::edit::geom::P;

/// How long a dot of a mark is, and the gap after it, in device pixels.
const DOT: f32 = 1.0;
/// How much of the ruler's thickness the mark of the middle takes, so that it is told from the edges.
const MIDDLE_LENGTH: f32 = 0.55;
/// The most dots of one mark, so that a hostile scale of the screen cannot ask for any number.
const MOST_DOTS: u16 = 400;

/// The three places of a box on each axis, in paper inches: `x` is left, middle and right, `y` is bottom, middle and top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RulerMarks {
    pub x: [f64; 3],
    pub y: [f64; 3],
}

/// One line of a mark on a ruler: the device pixel it stands on, along the ruler, and the share of the ruler's thickness it takes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Line {
    pixel: f32,
    share: f32,
}

impl RulerMarks {
    /// The places of the box from `lo` to `hi`, or `None` for one that is not a number.
    pub(crate) fn of(lo: P, hi: P) -> Option<RulerMarks> {
        let along = |near: f64, far: f64| (near.is_finite() && far.is_finite()).then_some([near, near.midpoint(far), far]);
        Some(RulerMarks { x: along(lo.0, hi.0)?, y: along(lo.1, hi.1)? })
    }
}

impl DiacraftApp {
    /// Where the marks stand now: none with the rulers off, with nothing dragged, and while the drawing area shows another page the shapes are carried over.
    pub(crate) fn ruler_marks(&self) -> Option<RulerMarks> {
        let away = self.is_moving_shapes(None) && self.ui.tabs.transfer_preview(self.clock.now()).is_some();
        if !self.ui.show_rulers || away {
            return None;
        }
        let (lo, hi) = self.moving_box()?;
        RulerMarks::of(lo, hi)
    }

    /// Paints the marks over the ticks of the two rulers round the drawing area `area`.
    pub(crate) fn paint_ruler_marks(&self, painter: &Painter, colour: Color32, view: &View, area: Rect) {
        let Some(marks) = self.ruler_marks() else { return };
        let ppp = painter.ctx().pixels_per_point();
        let top = Rect::from_min_max(pos2(area.left(), area.top() - RULER_THICKNESS), pos2(area.right(), area.top()));
        let left = Rect::from_min_max(pos2(area.left() - RULER_THICKNESS, area.top()), pos2(area.left(), area.bottom()));
        let across = lines(marks.x.map(|x| view.to_screen(area, (x, 0.0)).x), (top.left(), top.right()), ppp);
        let up = lines(marks.y.map(|y| view.to_screen(area, (0.0, y)).y), (left.top(), left.bottom()), ppp);
        let device = |rect: Rect| Rect::from_min_max((rect.min.to_vec2() / ppp).to_pos2(), (rect.max.to_vec2() / ppp).to_pos2());
        for line in across {
            for (from, to) in dots(top.bottom() * ppp, line.share * RULER_THICKNESS * ppp) {
                painter.rect_filled(device(Rect::from_min_max(pos2(line.pixel, from), pos2(line.pixel + 1.0, to))), 0.0, colour);
            }
        }
        for line in up {
            for (from, to) in dots(left.right() * ppp, line.share * RULER_THICKNESS * ppp) {
                painter.rect_filled(device(Rect::from_min_max(pos2(from, line.pixel), pos2(to, line.pixel + 1.0))), 0.0, colour);
            }
        }
    }
}

/// The lines of one ruler for the screen places `at` of near edge, middle and far edge, along a ruler from `ends.0` to `ends.1` in points: a place off the ruler has none, and two
/// that fall on one device pixel are one line, the longer.
fn lines(at: [f32; 3], ends: (f32, f32), ppp: f32) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::with_capacity(3);
    for (index, place) in at.into_iter().enumerate() {
        if !(ends.0..ends.1).contains(&place) {
            continue;
        }
        let line = Line { pixel: (place * ppp).floor(), share: if index == 1 { MIDDLE_LENGTH } else { 1.0 } };
        match lines.iter_mut().find(|other| other.pixel == line.pixel) {
            Some(other) => other.share = other.share.max(line.share),
            None => lines.push(line),
        }
    }
    lines
}

/// The dots of a line that runs `length` device pixels back from `end`, each as its start and end.
fn dots(end: f32, length: f32) -> impl Iterator<Item = (f32, f32)> {
    let end = end.round();
    let back = end - length.round();
    let ends = (0..MOST_DOTS).map(move |n| end - 2.0 * DOT * f32::from(n));
    ends.take_while(move |to| *to > back).map(move |to| ((to - DOT).max(back), to))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/canvas/ruler_marks/tests.rs"]
mod tests;
