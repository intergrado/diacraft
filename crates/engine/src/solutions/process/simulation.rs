//! The simulation of a drawing: its scenarios, in DiaCraft's data as BPSim's own XML, and what becomes of them when the drawing changes; and the way from a page of
//! BPMN shapes to a run of it.
//!
//! The scenarios are content and no setting: an edit of them is a step of the history, and Undo and Redo take them with the rest of the document. A run writes nothing. [`prepare()`] makes plain
//! values of a page and a scenario, [`check`] says in words what is wrong with them, a [`Run`] steps through them, and [`tables`] lays out what came of it.

pub(crate) mod answer;
pub(crate) mod carry;
pub(crate) mod export;
pub(crate) mod follow;
pub(crate) mod held;
pub(crate) mod rows;
pub(crate) mod takes;
pub(crate) mod value;
pub(crate) mod words;

mod left_out;
mod model;
mod pages;
mod places;
mod prepare;
mod scenario;
mod sheet;
mod there;
mod ways;

pub use diacraft_sim::{
    Activity, Cell, Column, Counts, Distribution, Ended, Fault, Finding, FindingKind, Flow, FlowId, FlowRule, Gateway, How, Input, Kind, Level,
    Limit, Message, MessageId, Model, Move, Need, Needs, Node, NodeData, NodeId, NodeResult, NotRun, Note, NoteKind, Place as At, Point, Process,
    ProcessId, ProcessResult, Progress, Refusal, RefusalKind, Resource, ResourceId, ResourceResult, Results, Run, Scenario, Span, Spread, Table,
    TableName, Ticks, TimeUnit, Timing, Trigger, Unsupported, Weight, check, limits, shares, tables,
};
pub use left_out::{LeftOut, LeftOutKind};
pub use places::Place;
pub use prepare::{Prepared, prepare};
pub use sheet::{Measure, SheetColumn, SimulationSheet, sheet};
pub use ways::{Way, WayTo, Ways, gateway_ways};

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process/simulation/fixtures.rs"]
mod fixtures;
