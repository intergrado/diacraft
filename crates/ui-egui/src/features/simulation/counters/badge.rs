//! The badge under one element: how many tokens are done there, and of an activity how many are in it and how many wait.
//!
//! Each count has a sign of its own shape, so they are told apart without their colours.

use diacraft_i18n::tl;
use egui::epaint::PathShape;
use egui::{Align2, Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2};

use super::Tally;
use crate::window::i18n::numbers::{grouped, with_decimals};
use crate::window::theme::{self, Tokens};

/// The height of a badge, in points, at every zoom.
pub(super) const HEIGHT: f32 = 15.0;

/// The fewest points to an inch of the page at which badges are drawn: a task as it is dropped, 0.75 inch high, is then half as high again as a badge. A page
/// that is smaller would have them cover its shapes. A letter page that is fitted beside the pane and over the results of the run, as it stands when a run ends, is above it.
pub(super) const LEAST_SCALE: f64 = 30.0;

/// The size of the numbers.
pub(super) const TEXT: f32 = 11.0;

/// The width of a sign.
const SIGN: f32 = 9.0;
/// The room inside each end of a badge, between a sign and its number, and between two counts.
const END: f32 = 5.0;
const GAP: f32 = 3.0;
const BETWEEN: f32 = 7.0;

/// The badge of one element on view.
pub(in super::super) struct Badge {
    /// The shape it stands under.
    pub id: u32,
    pub rect: Rect,
    tally: Tally,
    shown: Shown,
    /// The width of each number that is told.
    widths: [f32; 3],
}

/// How much of a tally a badge tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shown {
    /// The tokens that are done there: an event or a gateway.
    Done,
    /// Those, and the ones inside: an activity.
    Inside,
    /// Those, and the ones that wait: an activity at the level of the resources.
    Waiting,
}

impl Badge {
    /// The badge of the shape `id` with its top middle at `top`. `measure` says how wide a number is.
    pub(super) fn new(id: u32, tally: Tally, shown: Shown, top: Pos2, measure: impl Fn(&str) -> f32) -> Badge {
        let mut widths = [0.0; 3];
        for (width, count) in widths.iter_mut().zip(counts(&tally, shown)) {
            *width = measure(&short(count));
        }
        let told = counts(&tally, shown).count();
        let text: f32 = widths.iter().take(told).sum();
        let parts = f32::from(u8::try_from(told).unwrap_or(3));
        let width = 2.0 * END + text + parts * (SIGN + GAP) + (parts - 1.0).max(0.0) * BETWEEN;
        let rect = Rect::from_center_size(pos2(top.x, top.y + HEIGHT * 0.5), vec2(width, HEIGHT));
        Badge { id, rect, tally, shown, widths }
    }

    pub(super) fn paint(&self, painter: &Painter, t: &Tokens) {
        painter.rect_filled(self.rect, CornerRadius::same(7), t.panel_fill);
        painter.rect_stroke(self.rect, CornerRadius::same(7), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
        let mut left = self.rect.left() + END;
        let middle = self.rect.center().y;
        for (at, (count, width)) in counts(&self.tally, self.shown).zip(self.widths).enumerate() {
            sign(painter, at, pos2(left + SIGN * 0.5, middle), t.text_dim);
            left += SIGN + GAP;
            painter.text(pos2(left, middle), Align2::LEFT_CENTER, short(count), theme::font(TEXT), t.text);
            left += width + BETWEEN;
        }
    }

    /// What the badge tells, a line for each count, with the whole numbers.
    pub(in super::super) fn words(&self) -> String {
        let labels = [
            // i18n: A count of a simulation of a process, under an element of the drawing: the tokens that are done there.
            tl!("Completed: {count}"),
            // i18n: A count of a simulation of a process, under an activity: the tokens that are in it now.
            tl!("Inside: {count}"),
            // i18n: A count of a simulation of a process, under an activity: the tokens that wait for a person or a tool.
            tl!("Waiting: {count}"),
        ];
        counts(&self.tally, self.shown).zip(labels).map(|(count, label)| label.replace("{count}", &grouped(count))).collect::<Vec<_>>().join("\n")
    }
}

/// The counts that `shown` tells of `tally`, in the order of the badge.
fn counts(tally: &Tally, shown: Shown) -> impl Iterator<Item = u64> {
    let told = match shown {
        Shown::Done => 1,
        Shown::Inside => 2,
        Shown::Waiting => 3,
    };
    [tally.completed, tally.inside, tally.waiting].into_iter().take(told)
}

/// `count` as a badge writes it: whole below 10,000, and from there in thousands or millions with one decimal that is cut and not rounded.
fn short(count: u64) -> String {
    let (unit, sign) = match count {
        0..=9_999 => return grouped(count),
        10_000..=999_999 => (1_000, "k"),
        _ => (1_000_000, "M"),
    };
    let (whole, tenth) = (count / unit, count % unit / (unit / 10));
    if tenth == 0 { format!("{}{sign}", grouped(whole)) } else { format!("{}{sign}", with_decimals(whole as f64 + tenth as f64 / 10.0, 1)) }
}

/// A tick for the tokens that are done, a full circle for those inside, and an hourglass for those that wait.
fn sign(painter: &Painter, at: usize, middle: Pos2, ink: Color32) {
    let half = SIGN * 0.5;
    match at {
        0 => {
            let pen = Stroke::new(1.8, ink);
            painter.line_segment([middle + vec2(-half, 0.0), middle + vec2(-half * 0.25, half * 0.65)], pen);
            painter.line_segment([middle + vec2(-half * 0.25, half * 0.65), middle + vec2(half, -half * 0.7)], pen);
        }
        1 => {
            painter.circle_filled(middle, half * 0.75, ink);
        }
        _ => {
            for tip in [vec2(0.0, -half), vec2(0.0, half)] {
                let corners = vec![middle, middle + tip + vec2(-half * 0.75, 0.0), middle + tip + vec2(half * 0.75, 0.0)];
                painter.add(Shape::Path(PathShape::convex_polygon(corners, ink, Stroke::NONE)));
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/counters/badge/tests.rs"]
mod tests;
