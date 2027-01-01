//! The simulation of a drawing as a BPMN file carries it: one `relationship` that holds the `BPSimData`, in the ids of the file.
//!
//! It works on a copy of the data and changes no drawing. It knows no BPMN: whoever makes the file answers for its ids through [`Ids`] and [`IdSet`].

mod added;
mod named;
mod relationship;

use std::collections::BTreeSet;

use diacraft_bpsim::Key;
use diacraft_container::xml::El;
use diacraft_doc::Document;

use super::written::Class;
use crate::draw::Problem;
use crate::solutions::process::graph::ProcessGraph;
use crate::solutions::process::simulation::held::Held;

/// The id of the `relationship`.
const RELATIONSHIP_ID: &str = "relationship_bpsim";

/// The ids of the file being made.
pub(super) trait Ids {
    /// The reference to the element of `key` as the file spells it, `None` when the file holds no element for it.
    fn reference(&self, key: Key) -> Option<String>;

    /// The reference to `definitions`.
    fn definitions(&self) -> String;

    /// Whether the page with this `ID` is in the file.
    fn holds_page(&self, page: u32) -> bool;
}

/// Every id that the file uses.
pub(super) trait IdSet {
    fn is_taken(&self, id: &str) -> bool;
}

/// What the file must hold for the simulation beside what the drawing gives it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Wanted {
    /// The roles that have an entry, as `(page, shape, resource)`.
    pub(super) roles: Vec<(u32, u32, u32)>,
}

/// What goes into the file, and what the person is told.
#[derive(Debug, Default)]
pub(super) struct Output {
    /// The last child of `definitions`.
    pub(super) relationship: Option<El>,
    /// One case of a class of the summary each.
    pub(super) notes: Vec<(Class, String)>,
}

impl Wanted {
    /// What the simulation of `doc` asks of the file, `None` when it has no scenario that is read.
    pub(super) fn of(doc: &Document) -> Option<Wanted> {
        let Held::Data(simulation) = Held::of(doc) else { return None };
        if simulation.scenarios().is_empty() {
            return None;
        }
        let mut roles = BTreeSet::new();
        for head in simulation.scenarios() {
            for element in simulation.elements_of(&head.id) {
                if let Some(Key::Role { page, id, resource }) = Key::read(element) {
                    roles.insert((page, id, resource));
                }
            }
        }
        Some(Wanted { roles: roles.into_iter().collect() })
    }
}

/// The simulation of `doc` for the file of `ids`, whose ids `used` holds. A drawing without a scenario gives nothing.
pub(super) fn write(doc: &Document, ids: &dyn Ids, used: &dyn IdSet) -> Result<Output, Problem> {
    let simulation = match Held::of(doc) {
        Held::Absent => return Ok(Output::default()),
        Held::Unreadable(_) => return Ok(left_out(doc)),
        Held::Data(simulation) => simulation,
    };
    if simulation.scenarios().is_empty() {
        return Ok(Output::default());
    }
    let graphs: Vec<ProcessGraph> =
        doc.pages.iter().filter(|page| ids.holds_page(page.id)).map(|page| ProcessGraph::read(doc, page.id)).collect::<Result<_, _>>()?;
    let mut copy = simulation;
    let mut output = Output::default();
    let fitted = added::rows(doc, &mut copy, &graphs, ids)
        .and_then(|()| added::intervals(&mut copy, &graphs, ids))
        .and_then(|()| named::in_the_file(doc, &mut copy, ids, &mut output.notes));
    if fitted.is_err() {
        return Ok(left_out(doc));
    }
    let id = free_id(used);
    copy.rename_taken_ids(&|taken| taken == id || used.is_taken(taken));
    output.relationship = relationship::element(doc, copy, &id, &ids.definitions());
    Ok(output)
}

/// The output of a simulation that does not go into the file: it is past a limit, or of another version.
fn left_out(doc: &Document) -> Output {
    let class = if doc.diacraft_is_of_another_version() { Class::SimulationDropped } else { Class::SimulationTooLarge };
    Output { relationship: None, notes: vec![(class, String::new())] }
}

/// The id of the `relationship`, with a number after it when the file has that id already.
fn free_id(used: &dyn IdSet) -> String {
    let mut id = RELATIONSHIP_ID.to_owned();
    let mut number = 0_u32;
    while used.is_taken(&id) && number < u32::MAX {
        number = number.saturating_add(1);
        id = format!("{RELATIONSHIP_ID}_{number}");
    }
    id
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/simulation_out/tests.rs"]
mod tests;
