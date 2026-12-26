//! The limits of a simulation: what a model and a scenario may hold, and how far a run goes. No limit is a time of the clock on the wall.
//!
//! The counts of elements, flows, processes and nested sub-processes are those of the reader of BPMN files. The limits of values are those of the reader
//! of a drawing's simulation data.

/// Most elements of a model.
pub const MAX_NODES: usize = 5_000;

/// Most sequence flows of a model.
pub const MAX_FLOWS: usize = 8_000;

/// Most message flows of a model.
pub const MAX_MESSAGES: usize = 8_000;

/// Most processes of a model: one for each pool, and one for what stands in no pool.
pub const MAX_PROCESSES: usize = 256;

/// Most levels of sub-processes, one inside the next.
pub const MAX_NESTING: usize = 32;

/// Most resources of a scenario, as many as the list of a drawing holds.
pub const MAX_RESOURCES: usize = 256;

/// Most needs of one activity.
pub const MAX_NEEDS_EACH: usize = 32;

/// Most needs of all activities together.
pub const MAX_NEEDS: usize = 20_000;

/// Most characters of the name of a process, an element, a signal, a link or a resource.
pub const MAX_NAME_CHARS: usize = 255;

/// Most characters of a name inside a sentence. A longer name is cut there.
pub const MAX_WORDS_NAME_CHARS: usize = 64;

/// Most findings of a check. Of more, those that stop a run are kept first.
pub const MAX_FINDINGS: usize = 1_000;

/// Most points of a distribution.
pub const MAX_POINTS: usize = 1_000;

/// Largest number of arrivals of one element.
pub const MAX_ARRIVALS: u32 = 1_000_000_000;

/// Largest quantity of a resource, and of one need.
pub const MAX_QUANTITY: u32 = 1_000_000;

/// Largest cost of any kind.
pub const MAX_COST: f64 = 1e15;

/// Longest time, in days: 100 years.
pub const MAX_DAYS: u64 = 36_500;

/// Most trials of a binomial distribution, and the largest mean of a Poisson distribution.
pub const MAX_TRIALS: u32 = 1_000_000;

/// Most exponential parts of an Erlang distribution.
pub const MAX_PARTS: u32 = 1_000;

/// Most tokens one run makes.
pub const MAX_TOKENS: u64 = 1_000_000;

/// Most events one run works through.
pub const MAX_EVENTS: u64 = 20_000_000;
