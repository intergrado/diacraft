//! Which kinds of an element are not known, since the row that says each holds a word that is none of its items.

use diacraft_bpmn::model::{Position, Task, Trigger};

use super::rows::Rows;

/// The kinds of one element that no test may ask for. The kinds of the other rows are the plain ones in such a case, which no test asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct OddKinds {
    /// The type of an event.
    pub(crate) position: bool,
    /// The trigger or the result of an event.
    pub(crate) trigger: bool,
    /// The type of a task.
    pub(crate) task: bool,
}

impl OddKinds {
    pub(super) fn read(rows: &Rows<'_, '_>) -> OddKinds {
        OddKinds {
            position: rows.is_odd::<Position>("BpmnEventType"),
            trigger: rows.is_odd::<Trigger>("BpmnTriggerOrResult"),
            task: rows.is_odd::<Task>("BpmnTaskType"),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/graph/odd_kinds/tests.rs"]
mod tests;
