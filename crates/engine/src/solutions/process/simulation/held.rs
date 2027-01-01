//! The simulation a drawing holds: the element `simulation` of DiaCraft's data read, and put back.

use std::sync::Arc;

use diacraft_bpsim::{Reading, Simulation, read};
use diacraft_doc::{Document, RawElement, RawNode, local_name};

use crate::draw::Problem;

/// The child of DiaCraft's data that holds the simulation.
const CHILD: &str = "simulation";

/// Why the data of another version is neither read nor changed.
const NEWER: &str = "This drawing's DiaCraft data is from a newer version. It is kept as it is.";

/// What is said of a simulation past a limit of the read.
const TOO_LARGE: &str = crate::said!("This drawing's simulation is larger than DiaCraft reads. It is kept as it is.");

/// The simulation of a drawing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Held {
    /// The drawing has none.
    Absent,
    /// It is kept as it is, for this reason. It is not told, and an edit of it is refused in these words.
    Unreadable(String),
    /// It may have no scenario: what it holds then is another's, and stays beside the first one that is made.
    Data(Simulation),
}

impl Held {
    /// The simulation of `doc`. A drawing without one costs a look at the children of its data.
    pub(crate) fn of(doc: &Document) -> Held {
        let Some(data) = doc.diacraft.as_deref() else { return Held::Absent };
        if doc.diacraft_is_of_another_version() {
            return Held::Unreadable(NEWER.to_owned());
        }
        match read(data) {
            Reading::Nothing => Held::Absent,
            Reading::Unreadable(limit) => Held::Unreadable(limit.to_string()),
            Reading::Data(simulation) => Held::Data(simulation),
        }
    }
}

/// The prefix that the data of `doc` binds to DiaCraft's namespace, or that it will bind when `doc` has none yet.
pub(crate) fn prefix_of(doc: &Document) -> &str {
    doc.diacraft.as_deref().and_then(|data| data.name.split_once(':')).map_or("dc", |(prefix, _)| prefix)
}

/// A simulation with no scenario for `doc`.
pub(crate) fn empty_for(doc: &Document) -> Simulation {
    Simulation::new(prefix_of(doc))
}

/// The refusal to read or change a simulation of `doc` that is held unread, for the reason `why`.
pub(crate) fn refusal(doc: &Document, why: String) -> Problem {
    let why = if doc.diacraft_is_of_another_version() { why } else { TOO_LARGE.to_owned() };
    Problem::failed(why)
}

/// Makes `simulation`, an edit of the one that `doc` holds, the simulation of `doc`. One with nothing in it takes the element out. → whether that changed anything.
///
/// # Errors
/// DiaCraft's data is of another version. The caller has read the simulation with [`Held::of`], so it holds none that was not read.
pub(crate) fn put(doc: &mut Document, simulation: Simulation) -> Result<bool, Problem> {
    let nodes = simulation.into_nodes();
    let before = doc.diacraft.clone();
    if !doc.set_diacraft_child_as_given(CHILD, (!nodes.is_empty()).then_some(nodes)) {
        return Err(Problem::failed(NEWER));
    }
    let same = match (&before, &doc.diacraft) {
        (Some(before), Some(now)) => Arc::ptr_eq(before, now),
        (before, now) => before.is_none() && now.is_none(),
    };
    Ok(!same)
}

/// The name of the element that each entry of the simulation of `doc` has values for, as it is written: every one a read would give, found with no read. It may give more, for it looks at
/// no namespace and at no limit.
pub(super) fn named(doc: &Document) -> impl Iterator<Item = &str> {
    let simulations = doc.diacraft.as_deref().into_iter().flat_map(elements).filter(|el| local_name(&el.name) == CHILD);
    let scenarios = simulations.flat_map(elements).flat_map(elements);
    scenarios.flat_map(elements).filter_map(|entry| entry.attrs.get("elementRef"))
}

/// The elements directly in `el`.
fn elements(el: &RawElement) -> impl Iterator<Item = &RawElement> {
    el.children.iter().filter_map(|node| match node {
        RawNode::Element(el) => Some(el),
        _ => None,
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/held/tests.rs"]
mod tests;
