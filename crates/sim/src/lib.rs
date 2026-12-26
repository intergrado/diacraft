//! DiaCraft's simulation of a BPMN process, on plain values.
//!
//! A [`Model`] is the process as it is drawn: its elements and flows. A [`Scenario`] is what is assumed of it: arrivals, times, probabilities,
//! resources and costs. [`check`] says in words what is wrong with the two and what is missing, a [`Run`] works through the events of the process,
//! and [`tables`] lays its [`Results`] out in rows.
//!
//! The crate knows no DiaCraft type. It reads no clock and no file, starts no thread and walks no list whose order is chance, so the same model,
//! scenario and seed give the same results on every machine and in the browser.
//!
//! **Models are hostile.** Every limit is a number in [`limits`], a model past one is refused in words that name it, and every walk goes by a list
//! and never by recursion.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod limits;

mod book;
mod check;
mod graph;
mod ids;
mod level;
mod model;
mod pools;
mod random;
mod results;
mod run;
mod scenario;
mod table;
#[cfg(not(test))]
mod tally;
mod time;
mod words;

pub use check::{Finding, FindingKind, Input, Place, Refusal, RefusalKind, Weight, check, shares};
pub use ids::{FlowId, MessageId, NodeId, ProcessId, ResourceId};
pub use level::Level;
pub use model::{Activity, Flow, FlowRule, Gateway, Kind, Message, Model, Node, Process, Trigger, Unsupported};
pub use results::{NodeResult, Note, NoteKind, ProcessResult, ResourceResult, Results, Spread};
pub use run::{Counts, Ended, Limit, Move, NotRun, Progress, Run, racing_gateways};
pub use scenario::{Distribution, Fault, How, Need, Needs, NodeData, Point, Resource, Scenario, Span, Timing};
pub use table::{Cell, Column, Table, TableName, tables};
pub use time::{Ticks, TimeUnit};

#[cfg(test)]
#[path = "../../../unit-tests/crates/sim/src/lib/tally.rs"]
mod tally;

#[cfg(test)]
#[path = "../../../unit-tests/crates/sim/test_support.rs"]
mod test_support;
