//! One BPMN element of a page.

use super::kind::ElementKind;
use super::odd_kinds::OddKinds;
use crate::draw::subprocess::SubProcessLink;

/// A shape that is a BPMN element, and where it stands. The places of other things are places in the lists of the graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Element {
    /// The `ID` of the shape.
    pub(crate) shape: u32,
    pub(crate) kind: ElementKind,
    pub(crate) name: String,
    /// The pool whose frame holds it, in `ProcessGraph::pools`; a frame is in its own. `None` for the pool drawn without a boundary.
    pub(crate) pool: Option<usize>,
    /// The nearest lane that holds it, in `ProcessGraph::lanes`.
    pub(crate) lane: Option<usize>,
    /// The nearest expanded sub-process that holds it, in `ProcessGraph::elements`. One on whose edge it stands holds it too.
    pub(crate) scope: Option<usize>,
    /// The activity an event is attached to, in `ProcessGraph::elements`.
    pub(crate) attached_to: Option<usize>,
    /// Which page it leads to as its sub-process page. A member of a group leads nowhere.
    pub(crate) subprocess: SubProcessLink,
    /// Whether it is inside a group. It then stands where the group stands.
    pub(crate) is_member: bool,
    /// Whether it starts a process, so that nothing leads into it: a task that is received to begin one, or a gateway that waits for its first event.
    pub(crate) instantiates: bool,
    /// Whether a kind row holds a word that is none of its items: the row's first item is told for it.
    pub(crate) odd_words: bool,
    /// The kinds that are such a first item, and so are not known.
    pub(crate) odd_kinds: OddKinds,
}
