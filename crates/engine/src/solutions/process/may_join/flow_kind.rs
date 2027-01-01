//! The three kinds of BPMN flow.

use diacraft_bpmn::model::{Condition, Direction, LinkKind};

use crate::solutions::process::words::Word;

/// A kind of flow, as a command asks for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FlowKind {
    Sequence,
    Message,
    Association(Direction),
}

impl FlowKind {
    /// The fixed word a program is told.
    pub(crate) fn word(self) -> &'static str {
        match self {
            FlowKind::Sequence => "sequence",
            FlowKind::Message => "message",
            FlowKind::Association(_) => "association",
        }
    }

    /// The word of the row `BpmnConnectingObjectType` of such a flow.
    pub(crate) fn row_word(self) -> &'static str {
        let kind = match self {
            FlowKind::Sequence => LinkKind::Sequence(Condition::None),
            FlowKind::Message => LinkKind::Message,
            FlowKind::Association(direction) => LinkKind::Association(direction),
        };
        kind.word()
    }
}

impl From<LinkKind> for FlowKind {
    /// The kind that a flow of the page is asked about by. A data association is an association.
    fn from(kind: LinkKind) -> FlowKind {
        match kind {
            LinkKind::Sequence(_) => FlowKind::Sequence,
            LinkKind::Message => FlowKind::Message,
            LinkKind::Association(direction) => FlowKind::Association(direction),
            LinkKind::Data => FlowKind::Association(Direction::One),
        }
    }
}
