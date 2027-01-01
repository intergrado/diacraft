//! Keeping with a step of the history what was selected before it and just after it, and the step that a change of the page on view is.
//!
//! **The selection is the frontend's**, so the frontend says it, for a step it names by its number ([`Session::note_selection`]). A command that knows what an Undo of its step selects keeps it
//! itself, and what it kept stays: a Delete and a Cut keep the shapes they were given, a drop that nothing is selected. So a session with no window answers for those three.
//! **The page on view is the frontend's too**, and it says that it changed ([`Session::note_page_shown`]).

use std::sync::Arc;

use diacraft_doc::Document;

use super::{History, Selected, Step, StepMark, lists_bytes};
use crate::session::{Session, undo_label};

impl History {
    /// Keeps with the step `number` what was selected `before` it, unless the step keeps it already, and just `after` it, in place of what it kept; `None` changes nothing. The step is charged
    /// for its lists, and the oldest steps past the bytes allowed go. Nothing happens when no step has the number, or the step is one whose two ends are its own (Go To Page).
    pub(super) fn note_selection(&mut self, number: u64, before: Option<Selected>, after: Option<Selected>) {
        for (steps, held) in [(&mut self.undo, &mut self.undo_bytes), (&mut self.redo, &mut self.redo_bytes)] {
            let Some(step) = steps.iter_mut().rev().find(|step| step.number == number) else { continue };
            if step.fixed {
                break;
            }
            let was = lists_bytes(step.before.as_ref(), step.after.as_ref());
            step.before = step.before.take().or(before);
            step.after = after.or(step.after.take());
            let now = lists_bytes(step.before.as_ref(), step.after.as_ref());
            step.bytes = step.bytes.saturating_sub(was).saturating_add(now);
            *held = held.saturating_sub(was).saturating_add(now);
            break;
        }
        self.trim();
    }

    /// The newest step that changed the drawing, its number and its name: the changes of page and the steps of stencils that follow it are passed over, as they change nothing of it. `None`
    /// while a step is to be redone.
    fn newest_change(&self) -> Option<(u64, &Arc<str>)> {
        if !self.redo.is_empty() {
            return None;
        }
        self.undo.iter().rev().find(|step| !(step.fixed && step.empty)).map(|step| (step.number, &step.label))
    }

    /// Records the change of page `name` (Go To Page, or the name of the keys that turned), from the page `from` to the page `to`, with nothing selected on either: a step that holds no change of
    /// the document `now`, and no bytes. Like every new step it ends the redo steps.
    pub(super) fn record_page(&mut self, now: &Arc<Document>, name: &str, from: u32, to: u32) {
        let (before, after) = (Some(Selected::of(from, &[])), Some(Selected::of(to, &[])));
        self.push(Step { before, after, fixed: true, ..self.empty_step(Arc::from(name), now) });
    }
}

impl Session {
    /// Records that the frontend's page on view went from page `from` to page `to`: a step named Go To Page, whose Undo shows `from` again with nothing selected (`edit.undo` answers its
    /// `page` and an empty `selected`) and whose Redo shows `to`. **The drawing does not change**: it stays the very document it was, so it is no more unsaved than before and its revision does not
    /// move. Nothing is recorded when the two are one page, either is gone, no document is open, or an undo group is being made. No command is run, so nothing is journaled.
    pub fn note_page_shown(&mut self, from: u32, to: u32) {
        self.note_page_shown_as(from, to, undo_label::GO_TO_PAGE);
    }

    /// [`Session::note_page_shown`] for a change of page made by keys that have a name of their own: the step is called `name` (Next Page and Previous Page).
    pub fn note_page_shown_as(&mut self, from: u32, to: u32, name: &'static str) {
        let there = self.document().is_some_and(|doc| doc.page(from).is_some() && doc.page(to).is_some());
        if from == to || !there || self.group.is_some() {
            return;
        }
        let document = self.active_document().clone();
        self.record_unchanged_step(&document, |history, doc| history.record_page(doc, name, from, to));
    }

    /// The newest step of the active document that changed it, as a mark that no other step has, and the step's name: a frontend that keeps what that step did takes it again only while
    /// the mark is still this. A change of the page on view after the step changes nothing and is passed over, and so is a step of a stencil. `None` while a step is to be redone, and with none
    /// in the history.
    pub fn newest_change(&self) -> Option<(StepMark, Arc<str>)> {
        let (made, label) = self.state.as_ref()?.history.newest_change()?;
        Some((StepMark { document: self.active_document().clone(), made }, Arc::clone(label)))
    }

    /// How far the history of the active document has come: `None` with no document open. The marks taken before and after a command say which steps it made ([`StepMark::since`]).
    pub fn step_mark(&self) -> Option<StepMark> {
        let made = self.state.as_ref()?.history.made;
        Some(StepMark { document: self.active_document().clone(), made })
    }

    /// Tells the history of the active document what was selected `before` the step `step` and just `after` it, for its Undo and its Redo to answer. It is for a frontend that has a
    /// selection: the engine has none. A `before` that the step's command kept itself stays, `None` changes nothing, and a number that no step has does nothing. No command is run, so
    /// nothing is journaled, and neither the drawing nor its revision changes.
    pub fn note_selection(&mut self, step: u64, before: Option<Selected>, after: Option<Selected>) {
        let Some(state) = self.state.as_mut() else { return };
        state.history.note_selection(step, before, after);
        let cut = state.history.take_cut();
        if cut.is_empty() {
            return;
        }
        Session::credit_history_cut(state, None, &self.shadow, cut, false);
        self.settle_stencil_marks();
        self.publish_held();
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/history/step_selection/tests.rs"]
mod tests;
