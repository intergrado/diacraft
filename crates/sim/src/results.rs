//! What a run found out.

pub(crate) mod build;
mod node;
mod note;
mod process;
mod resource;
mod spread;

pub use node::NodeResult;
pub use note::{Note, NoteKind};
pub use process::ProcessResult;
pub use resource::ResourceResult;
pub use spread::Spread;

use crate::level::Level;
use crate::run::Ended;
use crate::time::Ticks;

/// The results of a run, each list in the order of the model's or the scenario's. What its level does not look at is empty.
#[derive(Clone, Debug, PartialEq)]
pub struct Results {
    pub level: Level,
    /// The run's length.
    pub at: Ticks,
    /// How it ended, or none while it still runs.
    pub ended: Option<Ended>,
    pub processes: Vec<ProcessResult>,
    pub nodes: Vec<NodeResult>,
    /// How many tokens went along each sequence flow.
    pub flows: Vec<u64>,
    pub resources: Vec<ResourceResult>,
    /// What a person should know of the run beside its numbers.
    pub notes: Vec<Note>,
}
