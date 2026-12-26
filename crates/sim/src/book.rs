//! What a run writes down, from which its results are made.

mod element;
mod process;
mod tally;

pub(crate) use element::{ElementRecord, Role, roles};
pub(crate) use process::ProcessRecord;

use crate::ids::{FlowId, NodeId, Position as _, ProcessId};
use crate::level::Level;
use crate::model::Model;
use crate::results::{Note, ResourceResult, Results, build};
use crate::run::{Counts, Ended};
use crate::scenario::Scenario;
use crate::time::Ticks;

/// The figures of one run, kept element by element and process by process as tokens move: counts, times, waits and costs.
///
/// A count, a time, a wait or a cost is in the results when it comes about at the end of the warm-up or later. How far the run has come is told
/// of the whole of it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Book {
    /// When the warm-up ends.
    warm_up: Ticks,
    processes: Vec<ProcessRecord>,
    elements: Vec<ElementRecord>,
    flows: Vec<u64>,
}

impl Book {
    /// An empty book for `model`.
    pub(crate) fn new(model: &Model, scenario: &Scenario, level: Level) -> Self {
        // Level 1 has no clock and reads no warm-up.
        let warm_up = scenario.warm_up.filter(|_| level > Level::Validation).map_or(Ticks::ZERO, |span| Ticks::of(span.value, span.unit));
        let elements = model
            .nodes
            .iter()
            .zip(roles(model))
            .enumerate()
            .map(|(at, (node, role))| ElementRecord::new(node.process, role, scenario.nodes.get(at).and_then(|data| data.fixed_cost)));
        let processes = vec![ProcessRecord::default(); model.processes.len()];
        Self { warm_up, processes, elements: elements.collect(), flows: vec![0; model.flows.len()] }
    }

    /// A token arrived in `process`.
    pub(crate) fn created(&mut self, process: ProcessId, now: Ticks) {
        self.process(process, now, ProcessRecord::created);
    }

    /// A token came to `node`.
    pub(crate) fn entered(&mut self, node: NodeId, now: Ticks) {
        self.element(node, now, ElementRecord::entered);
    }

    /// A token at `node` waits no more: its work starts, `waited` after it came. It comes once for each token at every element, at an event or a
    /// gateway with no time waited, and the figures of waiting are those of activities without content.
    pub(crate) fn started(&mut self, node: NodeId, now: Ticks, waited: Ticks) {
        self.element(node, now, |element, counted| element.started(waited, counted));
    }

    /// A token went along `flow`.
    pub(crate) fn went(&mut self, flow: FlowId, now: Ticks) {
        let counted = self.counted(now);
        if let Some(count) = self.flows.get_mut(flow.at()) {
            *count += u64::from(counted);
        }
    }

    /// A token is done at `node`, `spent` after it came.
    pub(crate) fn left(&mut self, node: NodeId, now: Ticks, spent: Ticks) {
        self.element(node, now, |element, counted| element.left(spent, counted));
    }

    /// A token reached an end event at the top level of `process`.
    pub(crate) fn at_end(&mut self, process: ProcessId, now: Ticks) {
        self.process(process, now, ProcessRecord::at_end);
    }

    /// The last token of one arrival in `process` ended, `spent` after the arrival.
    pub(crate) fn completed(&mut self, process: ProcessId, now: Ticks, spent: Ticks) {
        self.process(process, now, |record, counted| record.completed(spent, counted));
    }

    /// The counts of `node` at this moment.
    pub(crate) fn counts(&self, node: NodeId) -> Counts {
        self.elements.get(node.at()).map(ElementRecord::counts).unwrap_or_default()
    }

    /// How many tokens arrived in all processes, and how many of them are done.
    ///
    /// Both are of the whole run, the warm-up among it, for they tell how far the run has come. The results and the counts of an element begin at the end
    /// of the warm-up.
    pub(crate) fn created_and_completed(&self) -> (u64, u64) {
        self.processes.iter().map(ProcessRecord::progress).fold((0, 0), |(created, completed), (more, done)| (created + more, completed + done))
    }

    /// The results of the run when it has come to `at`, with what the resources and the run itself have to say.
    pub(crate) fn results(&self, level: Level, at: Ticks, ended: Option<Ended>, resources: Vec<ResourceResult>, notes: Vec<Note>) -> Results {
        build::results(self, level, at, ended, resources, notes)
    }

    /// The record of each element, in the model's order.
    pub(crate) fn elements(&self) -> &[ElementRecord] {
        &self.elements
    }

    /// The record of each process, in the model's order.
    pub(crate) fn processes(&self) -> &[ProcessRecord] {
        &self.processes
    }

    /// The tokens that went along each sequence flow.
    pub(crate) fn flows(&self) -> &[u64] {
        &self.flows
    }

    /// Whether what comes about at `now` is in the results.
    fn counted(&self, now: Ticks) -> bool {
        now >= self.warm_up
    }

    fn element(&mut self, node: NodeId, now: Ticks, change: impl FnOnce(&mut ElementRecord, bool)) {
        let counted = self.counted(now);
        if let Some(record) = self.elements.get_mut(node.at()) {
            change(record, counted);
        }
    }

    fn process(&mut self, process: ProcessId, now: Ticks, change: impl FnOnce(&mut ProcessRecord, bool)) {
        let counted = self.counted(now);
        if let Some(record) = self.processes.get_mut(process.at()) {
            change(record, counted);
        }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/sim/src/book/tests.rs"]
mod tests;
