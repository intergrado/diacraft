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

    /// Records Go To Page, from the page `from` to the page `to`, with nothing selected on either: a step that holds no change of the document `now`, and no bytes. Like every new step it ends
    /// the redo steps.
    pub(super) fn record_page(&mut self, now: &Arc<Document>, from: u32, to: u32) {
        let (before, after) = (Some(Selected::of(from, &[])), Some(Selected::of(to, &[])));
        let (label, doc) = (Arc::from(undo_label::GO_TO_PAGE), Arc::new(Document::clone(now)));
        self.push(Step { number: 0, label, doc, bytes: 0, before, after, named: None, empty: true, fixed: true });
    }
}

impl Session {
    /// Records that the frontend's page on view went from page `from` to page `to`: a step named Go To Page, whose Undo shows `from` again with nothing selected (`edit.undo` answers its
    /// `page` and an empty `selected`) and whose Redo shows `to`. **The drawing does not change**: it stays the very document it was, so it is no more unsaved than before and its revision does not
    /// move. Nothing is recorded when the two are one page, either is gone, no document is open, or an undo group is being made. No command is run, so nothing is journaled.
    pub fn note_page_shown(&mut self, from: u32, to: u32) {
        let there = self.document().is_some_and(|doc| doc.page(from).is_some() && doc.page(to).is_some());
        if from == to || !there || self.group.is_some() {
            return;
        }
        self.record_unchanged_step(|history, doc| history.record_page(doc, from, to));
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
        self.publish_held();
    }
}
