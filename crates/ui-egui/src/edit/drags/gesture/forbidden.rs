//! The shape under a connector's end that is dragged, and whether the end may join it: asked of the engine once as the pointer comes onto a shape, and kept until it comes onto
//! another or the drawing changes. While the end may not, the status bar says why.

use diacraft_engine::FlowAsk;
use diacraft_engine::doc::Document;
use diacraft_engine::draw;

use super::{Gesture, Mode, Target, Which};
use crate::app::DiacraftApp;
use crate::edit::drags::live_ends::end_of;

/// The question of one drag about the shape under its end.
#[derive(Clone, Debug)]
pub(in crate::edit) struct Forbidden {
    page: u32,
    /// The drawing's generation and revision that the page was read and the answer given at.
    drawing: (u64, u64),
    ask: FlowAsk,
    /// The shape under the end, whether it was asked about or not.
    under: Option<u32>,
    /// Why BPMN does not let the end join it, in words.
    words: Option<&'static str>,
}

impl Forbidden {
    /// The questions of a drag on the page `page`.
    pub(super) fn on(page: u32) -> Forbidden {
        Forbidden { page, drawing: (0, 0), ask: FlowAsk::on(page), under: None, words: None }
    }

    /// The shape that the end may not join, and why.
    pub(in crate::edit) fn refused(&self) -> Option<(u32, &'static str)> {
        self.under.zip(self.words)
    }

    /// Asks about the shape `shape` for the drag `mode`, and counts what that reads.
    fn question(&self, doc: &Document, mode: &Mode, shape: u32) -> Option<&'static str> {
        let had_read = self.ask.has_read();
        let words = match *mode {
            // A connector of the master selected is of the master's own kind, which the engine judges when it is made.
            Mode::Join { from, master: None } => self.of_new(doc, begin_of(from), shape),
            Mode::Arrow { from, .. } => self.of_new(doc, Some(from), shape),
            Mode::Reshape { id, end } => self.of_end(doc, id, end, shape),
            _ => None,
        };
        if !had_read && self.ask.has_read() {
            crate::work::count(|w| w.process_reads += 1);
        }
        words
    }

    /// Why a new connector from `from` to `to` is refused.
    fn of_new(&self, doc: &Document, from: Option<u32>, to: u32) -> Option<&'static str> {
        let ends = [from, Some(to)];
        if from == Some(to) || !self.ask.concerns(doc, ends) {
            return None;
        }
        crate::work::count(|w| w.flow_asks += 1);
        self.ask.new_flow(doc, ends)
    }

    /// Why the end `end` of the flow `id` may not go to `to`.
    fn of_end(&self, doc: &Document, id: u32, end: Which, to: u32) -> Option<&'static str> {
        let which = match end {
            Which::Begin => draw::Which::Begin,
            Which::End => draw::Which::End,
        };
        if !self.ask.concerns_end(doc, id, which, to) {
            return None;
        }
        crate::work::count(|w| w.flow_asks += 1);
        self.ask.moved_end(doc, id, which, to)
    }
}

impl Gesture {
    /// Asks again when the shape under the dragged end, or the drawing, is another than at the last call.
    fn ask_forbidden(&mut self, doc: &Document, drawing: (u64, u64)) {
        // A program may edit while a person drags: what was read of the drawing before is of no use then.
        if self.forbidden.drawing != drawing {
            self.forbidden = Forbidden { drawing, ..Forbidden::on(self.forbidden.page) };
        }
        let under = end_of(self).0.glued().map(|(id, _)| id).filter(|_| self.active);
        if under == self.forbidden.under {
            return;
        }
        let words = under.and_then(|shape| self.forbidden.question(doc, &self.mode, shape));
        (self.forbidden.under, self.forbidden.words) = (under, words);
    }
}

impl DiacraftApp {
    /// Asks, as a connector's end is dragged, whether the shape under it may be joined, and has the status bar say why not while the pointer is there.
    pub(super) fn ask_forbidden(&mut self) {
        let drawing = (self.ui.generation, self.session.revision());
        let Some(doc) = self.session.document() else { return };
        let Some(gesture) = self.ui.edit.gesture.as_mut() else { return };
        let before = gesture.forbidden.refused();
        gesture.ask_forbidden(doc, drawing);
        match gesture.forbidden.refused() {
            after if after == before => {}
            Some((_, words)) => self.set_held_notice(words),
            None => self.clear_held_notice(),
        }
    }

    /// Whether the drag ends on a shape that the end may not join: nothing is sent, and the status bar keeps the words.
    pub(in crate::edit::drags) fn keeps_the_refusal(&mut self, gesture: &Gesture) -> bool {
        let Some((_, words)) = gesture.forbidden.refused() else { return false };
        self.set_refusal_notice(words);
        true
    }

    /// The shape that the end of a connector being dragged may not join and why, which the sign over the page marks.
    pub fn forbidden_sign(&self) -> Option<(u32, &'static str)> {
        self.ui.edit.gesture.as_ref()?.forbidden.refused()
    }
}

/// The shape, or the connector, that a connector's beginning is glued to.
fn begin_of(from: Target) -> Option<u32> {
    match from {
        Target::Shape(id) | Target::Point { id, .. } | Target::Along { id, .. } => Some(id),
        Target::Free(_) => None,
    }
}
