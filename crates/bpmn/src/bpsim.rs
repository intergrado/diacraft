//! The simulation data of a file, in the format BPSim: where it stands, how much of it is taken, and what the file itself calls by the names in it.
//!
//! The crate knows of BPSim its two namespaces, where a scenario and an entry stand, and the attribute that names an element of the file. What a value means is for the crate
//! that reads the drawing's own simulation.
//!
//! **The data is hostile.** Each limit on the data is tested where the data stands in the file, before any of it is copied, and the copy is charged to the memory of the read.
//! Data that is not taken is counted with the reason, and never refuses the file.

mod found;
mod named;
mod part;
mod pass;
mod search;
mod tally;

pub use named::Named;

pub(crate) use found::Found;
pub(crate) use search::Search;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::xml::El;

use crate::names::Names;
use crate::notes::{Notes, class};
use crate::raw::{Owner, Raw};

/// The namespaces of BPSim 2.0 and of BPSim 1.0.
const SPACES: [&str; 2] = ["http://www.bpsim.org/schemas/2.0", "http://www.bpsim.org/schemas/1.0"];

/// The element that holds all of a tool's data.
const DATA: &str = "BPSimData";

/// Why data is not taken when the memory of the read does not hold a copy of it.
const NO_MEMORY: &str = "there is not enough memory for it";

/// Why that of an XPDL file is not.
const IN_XPDL: &str = "simulation data in an XPDL file is not read";

/// What a name takes in the table of them beside its text, in bytes.
const NAME_BYTES: usize = 96;

/// The simulation data of a file.
#[derive(Debug, Default, PartialEq)]
pub struct Simulation {
    /// Each `BPSimData`, of either version, in the order of the file. It has the declarations from further out that its content uses.
    pub data: Vec<El>,
    /// What each `elementRef` in the data names, by its text without blanks at its ends. One that names nothing of the file, or nothing that has values, is not here. Of two
    /// meanings, which a prefix that is declared twice can give one text, the first counts.
    pub names: HashMap<String, Named>,
    /// The id of each resource of the file, in the order of [`Drawing::resources`](crate::Drawing::resources). A selection names a resource by it.
    pub resources: Vec<Arc<str>>,
}

/// Whether `uri` is the namespace of a version of BPSim.
pub(crate) fn is_simulation(uri: &str) -> bool {
    SPACES.contains(&uri)
}

/// The data found in the file that `raw` was read from, copied out of it. What is not taken is told in `notes`.
pub(crate) fn taken(raw: &mut Raw<'_>, notes: &mut Notes) -> Simulation {
    let found = std::mem::take(&mut raw.kept.simulation);
    found.refused.iter().for_each(|why| notes.add(class::SIMULATION_REFUSED, why));
    let mut simulation = Simulation::default();
    for part in found.parts {
        let names = part.references.iter().fold(0, |sum: usize, (text, _)| sum.saturating_add(text.len()).saturating_add(NAME_BYTES));
        if raw.kept.charge(part.bytes().saturating_add(names)).is_err() {
            notes.add(class::SIMULATION_REFUSED, NO_MEMORY);
            continue;
        }
        for (text, id) in &part.references {
            if let Some(named) = id.and_then(|id| named(raw, id)).filter(|_| !simulation.names.contains_key(*text)) {
                simulation.names.insert((*text).to_owned(), named);
            }
        }
        simulation.data.push(part.needs.copy_of(part.el));
    }
    if !simulation.data.is_empty() {
        simulation.resources = raw.resources.iter().map(|resource| Arc::clone(&resource.id)).collect();
    }
    simulation
}

/// Counts the simulation data of an XPDL file, which stands directly in `root`, whose declarations are in scope in `names`. → whether there is any.
pub(crate) fn tell_unread<'a>(root: &'a El, names: &mut Names<'a>, notes: &mut Notes) -> bool {
    let mut is_any = false;
    for el in root.elements().filter(|el| el.local() == DATA) {
        names.enter(el);
        if names.expand(&el.name, false).is_some_and(|(uri, _)| is_simulation(uri)) {
            notes.add(class::SIMULATION_REFUSED, IN_XPDL);
            is_any = true;
        }
        names.leave(el);
    }
    is_any
}

/// What of the file has the id `id`, when it is a thing that may have values.
fn named(raw: &Raw<'_>, id: &str) -> Option<Named> {
    Some(match raw.owners.get(id)? {
        Owner::Node(at) => Named::Node(*at),
        Owner::Flow(at) => Named::Flow(*at),
        Owner::Process(at) => Named::Process(*at),
        Owner::Resource(at) => Named::Resource(*at),
        Owner::Role(at) => {
            let role = raw.roles.get(*at)?;
            let resource = role.reference.as_ref().and_then(|reference| raw.owner(reference));
            Named::Role { number: *at, node: role.node, resource: if let Some(Owner::Resource(at)) = resource { Some(at) } else { None } }
        }
        _ => return None,
    })
}
