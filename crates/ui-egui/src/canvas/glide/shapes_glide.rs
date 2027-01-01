//! Shapes on their way from where they stood to where a command put them.

use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::doc::Document;
use diacraft_render::{Part, View as Seen};
use kurbo::{Rect, Vec2};

use super::moves::Moves;
use super::pace::{FRAME, LASTS, WAITS_FOR_THE_PAGE, along, share};
use crate::canvas::picture::Want;
use crate::canvas::render_worker::{Apart, Earlier};
use crate::edit::geom::P;

/// Shapes on their way from where they stood to where a command put them. **The drawing holds them at the new places from the start**: this is what is painted meanwhile.
pub(super) struct ShapesGlide {
    pub(super) goal: Goal,
    pub(super) moves: Moves,
    /// The drawing before the command, for the look of what was redrawn, and how far its page was carried since, in inches.
    before: (Arc<Document>, P),
    /// When the command ran, by the window's clock.
    asked: Duration,
    /// The view its pictures were asked for; `None` until they were.
    pub(super) seen: Option<Want>,
    /// When its pictures had come and the shapes set out.
    pub(super) began: Option<Duration>,
    /// The share of the way that is done in the frame being painted.
    pub(super) along: f64,
}

/// What a glide is at in one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Step {
    /// Its pictures are awaited for this long at the most.
    Waits(Duration),
    /// This share of the way is done, and the next frame is due after so long; `None` when only the page's own picture is missing.
    On(f64, Option<Duration>),
    Over,
}

/// The drawing, the page and the revision of it that a glide leads to: with any other on the screen it is over.
pub(super) type Goal = (u64, u32, u64);

impl ShapesGlide {
    pub(super) fn new(goal: Goal, moves: Moves, (before, carried): (Document, P), asked: Duration) -> ShapesGlide {
        ShapesGlide { goal, moves, before: (Arc::new(before), carried), asked, seen: None, began: None, along: 0.0 }
    }

    /// The page in the parts that move by themselves, drawn through `view`, in at most `time`: a part for each way, and the last for what was redrawn.
    pub(super) fn apart(&self, view: &Seen, most: u32, time: Option<Duration>) -> Apart {
        let pixels_per_inch = view.to_px.as_coeffs()[0];
        let whole = Rect::new(0.0, 0.0, f64::from(view.width), f64::from(view.height));
        let ways = self.moves.ways.iter().map(|way| {
            // What of the shapes, where they stand now, is in view at some time: the view, and the view as far away as they come from.
            let (x, y) = (-way.back.0 * pixels_per_inch, way.back.1 * pixels_per_inch);
            Part { group: None, shapes: way.shapes.clone(), within: whole.union(whole + Vec2::new(x, y)) }
        });
        let redrawn = &self.moves.redrawn;
        let last = (!redrawn.is_empty()).then(|| Part { group: None, shapes: redrawn.clone(), within: whole });
        let (doc, carried) = &self.before;
        let before = last.as_ref().map(|_| Earlier { doc: Arc::clone(doc), carried: *carried, shapes: redrawn.clone() });
        Apart { parts: ways.chain(last).collect(), before, ground: true, most, time }
    }

    /// What is due at `now`, when the pictures may take `patience` and the page's own picture is there or not.
    pub(super) fn step(&self, now: Duration, patience: Duration, page_is_there: bool) -> Step {
        let Some(began) = self.began else {
            let left = patience.saturating_sub(now.saturating_sub(self.asked));
            return if left.is_zero() { Step::Over } else { Step::Waits(left) };
        };
        let passed = now.saturating_sub(began);
        if passed < LASTS {
            return Step::On(along(share(passed)), Some(FRAME.min(LASTS.saturating_sub(passed))));
        }
        if page_is_there || passed >= LASTS.saturating_add(WAITS_FOR_THE_PAGE) { Step::Over } else { Step::On(1.0, None) }
    }
}

/// How far a part that comes from `back` (inches from its place) is from its place once the share `along` of the way is done.
pub(super) fn still_away(back: P, along: f64) -> P {
    (back.0 * (1.0 - along), back.1 * (1.0 - along))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/glide/shapes_glide/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/canvas/glide/shapes_glide/kani_proofs.rs"]
mod kani_proofs;
