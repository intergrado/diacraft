//! A flow of a BPMN page: its kind, and what its ends are glued to.

use diacraft_bpmn::model::LinkKind;

use super::rows::Rows;

/// The row that makes a connector a flow.
pub(crate) const CONNECTING_TYPE: &str = "BpmnConnectingObjectType";

/// A connector that is a sequence flow, a message flow or an association.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Connector {
    /// The `ID` of the shape.
    pub(crate) shape: u32,
    /// A data association is told as the association it is in the rows, for they say no more.
    pub(crate) kind: LinkKind,
    pub(crate) name: String,
    /// What its begin is glued to; `None` for a loose end.
    pub(crate) from: Option<Reached>,
    pub(crate) to: Option<Reached>,
    /// Whether a kind row holds a word that is none of its items: the row's first item is told for it.
    pub(crate) odd_words: bool,
}

/// What an end of a flow is glued to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Reached {
    /// The nearest BPMN element upward from the shape, itself included, in `ProcessGraph::elements`. `None` for a shape that is in none.
    pub(crate) element: Option<usize>,
    /// The `ID` of the shape that is glued.
    pub(crate) shape: u32,
}

/// The kind of the flow whose rows are `rows`; `None` for a connector that is a plain line.
pub(super) fn kind_of(rows: &Rows<'_, '_>) -> Option<LinkKind> {
    rows.text(CONNECTING_TYPE)?;
    Some(match rows.item(CONNECTING_TYPE) {
        LinkKind::Sequence(_) => LinkKind::Sequence(rows.item("BpmnConditionType")),
        LinkKind::Association(_) => LinkKind::Association(rows.item("BpmnDirection")),
        kind => kind,
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/graph/connector/tests.rs"]
mod tests;
