//! What an association of the drawing is in the file: the drawing has one kind of row for an association and for data that goes into a step or comes out of it.

use diacraft_bpmn::model::{Direction, Trigger};
use diacraft_bpmn::write::catches;

use crate::solutions::process::graph::{Element, ElementKind};

/// What an end of an association is, as far as data can go there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    /// A data object or a data store.
    Data,
    /// An activity: data goes into it and comes out of it.
    Activity,
    /// An event that waits for what starts it: data comes out of it.
    Catching,
    /// An event that brings something about: data goes into it.
    Throwing,
    /// Anything else: a gateway, a message, a text annotation, a group, a pool, a lane or a flow.
    Other,
}

/// What an association is in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Said {
    /// Data that goes into the target, which holds it.
    InputOfTarget,
    /// Data that comes out of the source, which holds it.
    OutputOfSource,
    Association,
}

impl Side {
    /// The side of `element`. `is_attached` says whether the file has the activity that an event is attached to.
    pub(super) fn of(element: &Element, is_attached: bool) -> Side {
        match element.kind {
            ElementKind::Data | ElementKind::Store => Side::Data,
            ElementKind::Task { .. } | ElementKind::SubProcess { .. } => Side::Activity,
            ElementKind::Event { position, trigger } => {
                if catches(position, is_attached, trigger != Trigger::None) {
                    Side::Catching
                } else {
                    Side::Throwing
                }
            }
            _ => Side::Other,
        }
    }

    fn gives_data(self) -> bool {
        matches!(self, Side::Activity | Side::Catching)
    }

    fn takes_data(self) -> bool {
        matches!(self, Side::Activity | Side::Throwing)
    }
}

/// What an association from `from` to `to` with the direction `direction` is.
pub(super) fn said(from: Side, to: Side, direction: Direction) -> Said {
    match direction {
        Direction::One if from == Side::Data && to.takes_data() => Said::InputOfTarget,
        Direction::One if from.gives_data() && to == Side::Data => Said::OutputOfSource,
        _ => Said::Association,
    }
}

/// Whether an association with the direction `direction` between data and a sequence flow from `source` to `target` stands for two: the data comes out of the one and goes into the other.
/// Which way the line itself runs says nothing.
pub(super) fn goes_along(source: Side, target: Side, direction: Direction) -> bool {
    direction == Direction::One && source.gives_data() && target.takes_data()
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/associations/tests.rs"]
mod tests;
