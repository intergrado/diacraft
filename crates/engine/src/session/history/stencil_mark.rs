//! The steps of a drawing's history that stand for a step of a stencil's own. A stencil open for editing keeps the documents of its steps itself, and the drawing's history, the
//! one a person sees, has a step for each of them with a **mark**: the stencil's id.
//!
//! The marks of a stencil and its steps are the same in number and order, in each direction. So what one of the two lists lets go of, always the oldest first, is known by counting
//! ([`surplus`]). A step may hold a change of the drawing beside its mark, as the one that takes shapes off the page into a master does. One that holds none goes with its mark.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::Document;

use super::{History, Step, changes_drawing};

impl History {
    /// How many steps were ever made: the number of the one made last. It only grows, also at the limit of steps.
    pub(in crate::session) fn made(&self) -> u64 {
        self.made
    }

    /// The names of the steps made since [`History::made`] was `made` and still held, the oldest first.
    pub(in crate::session) fn labels_since(&self, made: u64) -> Vec<Arc<str>> {
        self.undo.iter().filter(|step| step.number > made).map(|step| Arc::clone(&step.label)).collect()
    }

    /// Records a step named `label` that stands for one step of the stencil `stencil` and holds no change of the drawing `now`: an undo of it leaves the drawing and the selection as they are.
    pub(in crate::session) fn record_mark(&mut self, label: Arc<str>, now: &Arc<Document>, stencil: &Arc<str>) {
        self.push(Step { stencil: Some(Arc::clone(stencil)), fixed: true, ..self.empty_step(label, now) });
    }

    /// Makes the undo step `number` stand for one step of the stencil `stencil` too. `false`, with nothing changed, when no step has the number or it stands for one already.
    pub(in crate::session) fn mark_step(&mut self, number: u64, stencil: &Arc<str>) -> bool {
        let Some(step) = self.undo.iter_mut().rev().find(|step| step.number == number && step.stencil.is_none()) else { return false };
        step.stencil = Some(Arc::clone(stencil));
        true
    }

    /// The stencil one step of which the next step of an undo (`undo`) or a redo stands for.
    pub(in crate::session) fn next_mark(&self, undo: bool) -> Option<&Arc<str>> {
        self.next(undo).and_then(|step| step.stencil.as_ref())
    }

    /// Whether the next step of an undo (`undo`) or a redo changes the document.
    pub(in crate::session) fn next_changes_drawing(&self, undo: bool) -> bool {
        self.next(undo).is_some_and(changes_drawing)
    }

    fn next(&self, undo: bool) -> Option<&Step> {
        if undo { self.undo.last() } else { self.redo.last() }
    }

    /// The stencils that have marks, each with how many the undo steps hold and how many the redo steps.
    pub(in crate::session) fn marks(&self) -> BTreeMap<Arc<str>, (usize, usize)> {
        let mut marks: BTreeMap<Arc<str>, (usize, usize)> = BTreeMap::new();
        for stencil in self.undo.iter().filter_map(|step| step.stencil.as_ref()) {
            marks.entry(Arc::clone(stencil)).or_default().0 += 1;
        }
        for stencil in self.redo.iter().filter_map(|step| step.stencil.as_ref()) {
            marks.entry(Arc::clone(stencil)).or_default().1 += 1;
        }
        marks
    }

    /// Takes the oldest `undo` marks of `stencil` off the undo steps, and the `redo` farthest off the redo steps. A step that held no change of the drawing goes with its mark, its document to
    /// `cut` ([`History::take_cut`]), and any other stays without it.
    pub(in crate::session) fn let_go_of_marks(&mut self, stencil: &str, undo: usize, redo: usize) {
        for (steps, held, mut left) in [(&mut self.undo, &mut self.undo_bytes, undo), (&mut self.redo, &mut self.redo_bytes, redo)] {
            steps.retain_mut(|step| {
                if left == 0 || step.stencil.as_deref() != Some(stencil) {
                    return true;
                }
                left -= 1;
                step.stencil = None;
                if changes_drawing(step) {
                    return true;
                }
                *held = held.saturating_sub(step.bytes);
                self.cut.push(Arc::clone(&step.doc));
                false
            });
        }
    }

    /// Lets go of the oldest `undo` undo steps and the `redo` farthest redo steps: the documents go to `cut` ([`History::take_cut`]).
    pub(in crate::session) fn let_go_of_oldest(&mut self, undo: usize, redo: usize) {
        for (steps, held, going) in [(&mut self.undo, &mut self.undo_bytes, undo), (&mut self.redo, &mut self.redo_bytes, redo)] {
            for step in steps.drain(..going.min(steps.len())) {
                *held = held.saturating_sub(step.bytes);
                self.cut.push(step.doc);
            }
        }
    }
}

/// How many of the oldest go for a stencil's `marks` in the drawing's history and its own `steps` to be as many again → from the marks, and from the steps. One of the two is always 0.
pub(in crate::session) fn surplus(marks: usize, steps: usize) -> (usize, usize) {
    (marks.saturating_sub(steps), steps.saturating_sub(marks))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/history/stencil_mark/tests.rs"]
mod tests;
