//! The writes of one run of an action cell, each made the moment its `SETF` is reached, and the drawing as the working-out reads it from then on.

use std::cell::OnceCell;
use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Resolver};
use diacraft_formula::Formula;

use super::{ActionRun, ActionSink};
use crate::eval::calls::setf::{SetfEffect, perform};
use crate::eval::{CellAddress, Env, Evaluator};
use crate::propagate::commit::CommitReport;
use crate::rules::{MAX_SETF_QUEUED, MAX_SETF_WRITES};

/// The drawing as the working-out sees it: the one it began on, and one after each write. Each is kept, so what the working-out holds of an earlier one stays good.
pub(super) struct Snapshot {
    pub(super) doc: Document,
    next: OnceCell<Box<Snapshot>>,
}

/// The writes of a run: where they are made, and what they come to.
pub(crate) struct Writes<'d> {
    now: &'d Snapshot,
    sink: &'d dyn ActionSink,
    /// The formula of the action cell and the context it runs in, whose named cells are worked out again after a write, deepest first.
    root: Arc<Formula>,
    env: Env,
    run: ActionRun,
    seen: HashSet<CellAddress>,
    given_up: bool,
}

impl<'d> Writes<'d> {
    pub(super) fn new(start: &'d Snapshot, sink: &'d dyn ActionSink, root: Arc<Formula>, env: Env) -> Writes<'d> {
        Writes { now: start, sink, root, env, run: ActionRun::default(), seen: HashSet::new(), given_up: false }
    }

    /// What the writes came to, the drawing after them, and whether the sink gave the run up.
    pub(super) fn end(self: Box<Self>) -> (ActionRun, &'d Document, bool) {
        (self.run, &self.now.doc, self.given_up)
    }

    /// Makes one write. → the drawing after it, where it changed.
    fn write(&mut self, effect: SetfEffect) -> Option<&'d Document> {
        if self.given_up {
            return None;
        }
        // No more calls are answered than one working-out queues, so that the walks of the sink are bounded too.
        if self.run.asked.saturating_add(self.run.barred) >= MAX_SETF_QUEUED as u64 {
            self.run.dropped = self.run.dropped.saturating_add(1);
            return None;
        }
        if self.sink.bars(&effect.target) {
            self.run.barred = self.run.barred.saturating_add(1);
            return None;
        }
        self.run.asked = self.run.asked.saturating_add(1);
        if self.run.writes >= MAX_SETF_WRITES {
            self.run.dropped = self.run.dropped.saturating_add(1);
            return None;
        }
        let target = effect.target.clone();
        let before: &'d Document = &self.now.doc;
        let mut after = before.clone();
        let (mut left, mut report) = (1, CommitReport::default());
        if perform(&mut after, vec![effect], &mut left, &mut report).is_empty() {
            self.run.refused = self.run.refused.saturating_add(report.setf_refused);
            return None;
        }
        if !self.sink.follow(before, &mut after, &target) {
            self.given_up = true;
            return None;
        }
        self.run.writes += 1;
        if self.seen.insert(target.clone()) {
            self.run.written.push(target);
        }
        let now: &'d Snapshot = self.now;
        let next: &'d Snapshot = now.next.get_or_init(|| Box::new(first(after)));
        self.now = next;
        Some(&next.doc)
    }
}

/// The drawing the working-out begins on, with room for those that follow it.
pub(super) fn first(doc: Document) -> Snapshot {
    Snapshot { doc, next: OnceCell::new() }
}

/// `effect` handed back where it is for the cell that holds it, and `None` where it was made at once: a `SETF` that the working-out of an action reaches itself writes at that moment.
pub(crate) fn write_now<'d>(ev: &mut Evaluator<'d, '_>, effect: SetfEffect) -> Option<SetfEffect> {
    // The calls of an action's own working-out have a list for its commands, which the working-out of a cell it reads has not (`action::command`).
    if ev.ctx.calls.commands.is_none() {
        return Some(effect);
    }
    let Some(mut writes) = ev.writes.take() else { return Some(effect) };
    if let Some(doc) = writes.write(effect) {
        read_on(ev, doc);
        ev.work_named(&writes.root, &writes.env);
    }
    ev.writes = Some(writes);
    None
}

/// Makes `ev` read `doc`, which holds a write made in the middle of the working-out: nothing it looked up in the drawing before is kept. What it has read stays read.
fn read_on<'d>(ev: &mut Evaluator<'d, '_>, doc: &'d Document) {
    ev.doc = doc;
    ev.res = Resolver::new(doc);
    ev.owners.clear();
    ev.peers.clear();
    ev.stems.clear();
    ev.names = Default::default();
    ev.ties.clear();
    ev.glue.clear();
    ev.row_names.clear();
    ev.row_order.clear();
    ev.scheme_groups.clear();
    ev.document_language = OnceCell::new();
    ev.style_reach = None;
    ev.looks = Default::default();
    ev.universal_texts.clear();
    ev.ctx.next_part(Vec::new());
}
