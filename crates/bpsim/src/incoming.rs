//! The data of a file made into the simulation of a drawing: several `BPSimData` into one, version 1.0 into 2.0, and one prefix for all of BPSim.
//!
//! What names an element of the file still does so afterwards. [`Simulation::move_in`] gives each entry the key of its shape, once the drawing has them.

mod activity;
mod ids;
mod joined;
mod moved;
mod old;
mod part;
mod prefixes;
mod tally;

pub use activity::{Activity, Asker};

use diacraft_doc::RawElement;

use crate::error::Unreadable;
use crate::simulation::Simulation;
use ids::Ids;
use joined::Joined;
use part::Part;
use tally::Tally;

/// What the data of a file becomes.
#[derive(Clone, Debug, PartialEq)]
pub struct Incoming {
    /// The scenarios of all data that is taken, in its order. It has none when nothing is taken.
    pub simulation: Simulation,
    /// The values that are taken out of it.
    pub dropped: Vec<Dropped>,
    /// For each data that is not taken the limit it passes, together with what is taken before it.
    pub refused: Vec<Unreadable>,
}

/// Values of one element that are taken out for the same reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dropped {
    /// The element as the data names it, or the scenario when the value is one of its own.
    pub element: String,
    /// The attribute that the version of the standard that is written has no place for.
    pub attribute: &'static str,
    pub count: u64,
}

/// Joins `data`, each a `BPSimData` of 2.0 or 1.0 that stands alone, into one simulation for a drawing whose `Data` element binds `own_prefix` to DiaCraft's namespace.
///
/// A scenario or a calendar whose id an earlier one has gets a new one, and what names it within its own data follows. All that BPSim 2.0 has no place for is taken out and told, and
/// everything else stays as it is, node for node.
pub fn join(own_prefix: &str, data: Vec<RawElement>) -> Incoming {
    let (mut parts, mut refused) = (Vec::new(), Vec::new());
    let mut tally = Tally::default();
    for element in data {
        match Part::read(own_prefix, element).and_then(|part| Ok((tally.with(part.tally)?, part))) {
            Ok((sum, part)) => {
                tally = sum;
                parts.push(part);
            }
            Err(limit) => refused.push(limit),
        }
    }
    let mut ids = Ids::of(parts.iter().map(|part| &part.simulation));
    let mut dropped = Vec::new();
    let mut joined = Joined::new();
    let mut taken = 0_usize;
    for mut part in parts {
        let mut stripped = part.strip();
        ids.settle(&mut part.simulation);
        let Some(data) = part.simulation.into_data() else { continue };
        match joined.add(data) {
            Ok(()) => {
                taken = taken.saturating_add(1);
                dropped.append(&mut stripped);
            }
            Err(limit) => refused.push(limit),
        }
    }
    let simulation = if taken == 0 { Ok(Simulation::new(own_prefix)) } else { joined.into_simulation(own_prefix) };
    match simulation {
        Ok(simulation) => Incoming { simulation, dropped, refused },
        Err(limit) => {
            refused.extend(std::iter::repeat_n(limit, taken));
            Incoming { simulation: Simulation::new(own_prefix), dropped: Vec::new(), refused }
        }
    }
}
