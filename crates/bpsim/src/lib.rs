//! DiaCraft's reader and editor of BPSim 2.0, the standard's data of a process simulation.
//!
//! [`read`] takes the drawing's `Data` element and gives its [`Simulation`]: the scenarios, the settings and the values of each, and what it holds that no run uses. The edits of a
//! [`Simulation`] change one value each and keep everything else node for node, and [`Simulation::into_nodes`] gives the content of the element back. The crate knows no page, no shape and
//! no command: an element of the drawing is a text to it, which [`Key`] spells. [`join`] and [`Simulation::move_in`] make the data of a file of another program
//! into such a simulation.
//!
//! **The data is hostile.** It comes from files and from the clipboard. Every limit is a number of this crate, data past one is kept as it is and not read, and a value that breaks a rule
//! counts as absent and is named by [`Simulation::unread`]. The data is walked once, in a list, and nothing in it is run or fetched.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod date;
pub mod duration;
pub mod number;
pub mod unit;

mod decimal;
mod edit;
mod error;
mod incoming;
mod key;
mod limits;
mod names;
mod needs;
mod read;
mod schema;
mod selection;
mod settings;
mod simulation;
mod tree;
mod value;

#[cfg(not(test))]
mod work;

pub use edit::{Changes, Fate, Taken};
pub use error::{Problem, Unreadable};
pub use incoming::{Activity, Asker, Dropped, Incoming, join};
pub use key::Key;
pub use limits::{
    MAX_ALTERNATIVES, MAX_ARRIVALS, MAX_CALENDAR_BYTES, MAX_COST, MAX_DAYS, MAX_DEPTH, MAX_DESCRIPTION_CHARS, MAX_ELEMENTS, MAX_ENTRIES,
    MAX_NAME_CHARS, MAX_NEEDS_EACH, MAX_POINTS, MAX_QUANTITY, MAX_REPLICATIONS, MAX_SCENARIOS, MAX_SELECTION_CHARS,
};
pub use names::BPSIM_URN;
pub use needs::{Need, Needed, Needs};
pub use read::{Reading, read};
pub use selection::{Choice, Selection};
pub use settings::Settings;
pub use simulation::{Found, Head, Origin, Simulation, Unread};
pub use value::{Name, Value, Why};

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpsim/src/lib/work.rs"]
mod work;
