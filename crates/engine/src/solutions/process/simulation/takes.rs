//! Which of the eight values a thing of a drawing takes. The commands, a run, an import and the window's marks ask here and nowhere else.

mod links;

pub(crate) use links::Links;

use diacraft_bpmn::model::{LinkKind, Position};
use diacraft_bpsim::Name;

use crate::draw::subprocess::SubProcessLink;
use crate::solutions::process::graph::{Boundary, Connector, ElementKind, ProcessGraph};

/// The values something takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Takes(u8);

impl Takes {
    /// What a resource of the drawing's list takes.
    pub(crate) fn of_resource() -> Takes {
        Takes::of_names(&[Name::Cost, Name::Quantity, Name::UnitCost])
    }

    /// What the flow `flow` takes: a sequence flow a probability, another nothing.
    pub(crate) fn of_flow(flow: &Connector) -> Takes {
        if matches!(flow.kind, LinkKind::Sequence(_)) { Takes::of_names(&[Name::Probability]) } else { Takes::default() }
    }

    /// What a shape of the kind `kind` can take, whatever it is joined to and whatever stands in it.
    pub(crate) fn of_kind(kind: ElementKind) -> Takes {
        match kind {
            ElementKind::Event { position, .. } => match position {
                Position::Start | Position::StartNonInterrupting => Takes::of_names(&[Name::Arrivals, Name::Interval]),
                Position::Intermediate | Position::IntermediateNonInterrupting => Takes::of_names(&[Name::Probability, Name::Interval]),
                Position::IntermediateThrowing | Position::End => Takes::default(),
            },
            ElementKind::Task { .. } | ElementKind::SubProcess { .. } => {
                Takes::of_names(&[Name::Arrivals, Name::Interval, Name::Time, Name::Cost, Name::Needs])
            }
            _ => Takes::default(),
        }
    }

    /// What the element `element` of `graph` takes: what its kind can, less what its place and its content rule out.
    pub(crate) fn of(graph: &ProcessGraph, links: &mut Links<'_>, element: usize) -> Takes {
        let Some(of) = graph.elements.get(element) else { return Takes::default() };
        let mut takes = Takes::of_kind(of.kind);
        match of.kind {
            ElementKind::Event { .. } if of.attached_to.is_none() => takes = takes.without(Name::Probability),
            ElementKind::Task { .. } | ElementKind::SubProcess { .. } => {
                if has_content(graph, links, element) {
                    takes = takes.without(Name::Time).without(Name::Needs);
                }
                if links.leads_to(graph, element) {
                    takes = takes.without(Name::Arrivals).without(Name::Interval);
                }
            }
            _ => {}
        }
        takes
    }

    pub(crate) fn has(self, name: Name) -> bool {
        self.0 & bit(name) != 0
    }

    /// The names, in the order of the specification.
    pub(crate) fn names(self) -> impl Iterator<Item = Name> {
        Name::ALL.into_iter().filter(move |name| self.has(*name))
    }

    fn of_names(names: &[Name]) -> Takes {
        names.iter().fold(Takes::default(), |takes, name| takes.with(*name))
    }

    fn with(self, name: Name) -> Takes {
        Takes(self.0 | bit(name))
    }

    fn without(self, name: Name) -> Takes {
        Takes(self.0 & !bit(name))
    }
}

/// The bit of `name`.
fn bit(name: Name) -> u8 {
    Name::ALL.iter().position(|other| *other == name).map_or(0, |at| 1_u8.checked_shl(u32::try_from(at).unwrap_or(u32::MAX)).unwrap_or(0))
}

/// Whether the activity `element` has content: it is a sub-process, not one that calls another, that holds a flow object or leads to a page that holds one.
fn has_content(graph: &ProcessGraph, links: &mut Links<'_>, element: usize) -> bool {
    let Some(of) = graph.elements.get(element) else { return false };
    let ElementKind::SubProcess { boundary, .. } = of.kind else { return false };
    if boundary == Boundary::Call {
        return false;
    }
    if links.holds_inside(graph, element) {
        return true;
    }
    match of.subprocess {
        SubProcessLink::Page(page) => links.holds_one(page),
        SubProcessLink::Document | SubProcessLink::Missing | SubProcessLink::None => false,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/takes/tests.rs"]
mod tests;
