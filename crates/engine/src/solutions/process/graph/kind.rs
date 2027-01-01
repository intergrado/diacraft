//! What a BPMN element is: the figure its categories name, and what its Shape Data rows say of it.

use diacraft_bpmn::model::{Gateway, Position, Repeats, Task, Trigger};
use diacraft_doc::SheetRef;

use super::rows::Rows;
use crate::draw::Reader;
use crate::solutions::process::words::{BY_DATA, BY_EVENT};

/// The row that makes a shape a BPMN element.
const ELEMENT_TYPE: &str = "BpmnElementType";

/// The items of [`ELEMENT_TYPE`].
const FAMILIES: [&str; 8] = ["Sub-Process", "Event", "Gateway", "Process Diagram", "Pool", "Lane", "Artifact", "Connecting Object"];

/// The category word of each figure, and the item of [`ELEMENT_TYPE`] that goes with it.
const FIGURES: [(&str, &str, Figure); 12] = [
    ("Event", "Event", Figure::Event),
    ("Task", "Sub-Process", Figure::Activity),
    ("Collapsed Sub-Process", "Sub-Process", Figure::Activity),
    ("Expanded Sub-Process", "Sub-Process", Figure::Expanded),
    ("Gateway", "Gateway", Figure::Gateway),
    ("Data Object", "Artifact", Figure::Data),
    ("Data Store", "Artifact", Figure::Store),
    ("Message", "Artifact", Figure::Message),
    ("Text Annotation", "Artifact", Figure::Annotation),
    ("Group", "Artifact", Figure::Group),
    ("Pool", "Pool", Figure::Pool),
    ("Swimlane", "Lane", Figure::Lane),
];

/// What a BPMN element is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ElementKind {
    Event {
        position: Position,
        trigger: Trigger,
    },
    Task {
        task: Task,
        repeats: Repeats,
        for_compensation: bool,
    },
    /// A collapsed or an expanded sub-process, and an activity that calls one.
    SubProcess {
        is_expanded: bool,
        boundary: Boundary,
        repeats: Repeats,
        for_compensation: bool,
        is_transaction: bool,
        is_ad_hoc: bool,
    },
    Gateway {
        gateway: Gateway,
        /// Whether an exclusive gateway that decides on data shows its X.
        has_marker: bool,
    },
    Data,
    Store,
    Message,
    Annotation,
    Group,
    Pool,
    Lane,
    /// The categories and the rows fit no one figure.
    Unknown,
}

/// The border of an activity: `BpmnBoundaryType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Boundary {
    Default,
    /// It calls a process or a task that stands elsewhere.
    Call,
    /// An event starts it.
    Event,
    Transaction,
}

/// A figure of the BPMN stencil, as a category names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Figure {
    Event,
    /// A task or a collapsed sub-process: `BpmnActivityType` says which, for a menu item turns the one into the other and leaves the category.
    Activity,
    Expanded,
    Gateway,
    Data,
    Store,
    Message,
    Annotation,
    Group,
    Pool,
    Lane,
}

impl ElementKind {
    /// The kind of the shape `sheet`, on a page or in a master; `None` for a shape that is no BPMN element.
    pub(crate) fn of(reader: &Reader<'_>, sheet: &SheetRef) -> Option<ElementKind> {
        ElementKind::read(&Rows::new(reader, sheet))
    }

    /// The kind of the shape whose rows are `rows`; `None` for a shape that is no BPMN element.
    pub(super) fn read(rows: &Rows<'_, '_>) -> Option<ElementKind> {
        let family = rows.text(ELEMENT_TYPE)?;
        let categories = rows.categories();
        let mut named = FIGURES.iter().filter(|(word, ..)| categories.iter().any(|category| category.eq_ignore_ascii_case(word)));
        let (_, usual, figure) = named.next()?;
        let is_item = FAMILIES.iter().any(|item| item.eq_ignore_ascii_case(&family));
        rows.odd_if(!is_item && !family.is_empty());
        if named.any(|(_, _, other)| other != figure) || (is_item && !usual.eq_ignore_ascii_case(&family)) {
            return Some(ElementKind::Unknown);
        }
        Some(match figure {
            Figure::Event => ElementKind::Event { position: rows.item("BpmnEventType"), trigger: rows.item("BpmnTriggerOrResult") },
            Figure::Activity => activity(rows, &categories),
            Figure::Expanded => sub_process(rows, true),
            Figure::Gateway => gateway(rows),
            Figure::Data => ElementKind::Data,
            Figure::Store => ElementKind::Store,
            Figure::Message => ElementKind::Message,
            Figure::Annotation => ElementKind::Annotation,
            Figure::Group => ElementKind::Group,
            Figure::Pool => ElementKind::Pool,
            Figure::Lane => ElementKind::Lane,
        })
    }

    /// Whether it is a task or a sub-process: what a person or a system does, and so what has roles.
    pub(crate) fn is_activity(self) -> bool {
        matches!(self, ElementKind::Task { .. } | ElementKind::SubProcess { .. })
    }

    /// Whether it is an event, an activity or a gateway: what a sequence flow joins.
    pub(crate) fn is_flow_object(self) -> bool {
        matches!(self, ElementKind::Event { .. } | ElementKind::Task { .. } | ElementKind::SubProcess { .. } | ElementKind::Gateway { .. })
    }

    pub(crate) fn is_expanded(self) -> bool {
        matches!(self, ElementKind::SubProcess { is_expanded: true, .. })
    }

    /// Whether the kind alone says that the shape starts a process: an Instantiating Receive task, or an event-based gateway that instantiates.
    pub(crate) fn instantiates(self) -> bool {
        matches!(
            self,
            ElementKind::Task { task: Task::InstantiatingReceive, .. }
                | ElementKind::Gateway { gateway: Gateway::ExclusiveEventStart | Gateway::ParallelEventStart, .. }
        )
    }

    /// Whether the kind says it, or the row `BpmnInstantiate` of a Receive task.
    pub(super) fn is_told_to_instantiate(self, rows: &Rows<'_, '_>) -> bool {
        self.instantiates() || (matches!(self, ElementKind::Task { task: Task::Receive, .. }) && rows.is_true("BpmnInstantiate"))
    }

    /// Whether an event is glued to it: a task or a collapsed sub-process.
    pub(crate) fn takes_events(self) -> bool {
        matches!(self, ElementKind::Task { .. } | ElementKind::SubProcess { is_expanded: false, .. })
    }
}

/// A shape of the category `Task` or `Collapsed Sub-Process`. Its `BpmnActivityType` says which it is, and its category where that row says nothing.
fn activity(rows: &Rows<'_, '_>, categories: &[String]) -> ElementKind {
    let is_collapsed = rows
        .says_second("BpmnActivityType", "Task", "Sub-Process")
        .unwrap_or_else(|| !categories.iter().any(|category| category.eq_ignore_ascii_case("Task")));
    if is_collapsed {
        return sub_process(rows, false);
    }
    match rows.item("BpmnBoundaryType") {
        // The border of a task has these two items alone.
        Boundary::Call => sub_process(rows, false),
        boundary => {
            rows.odd_if(boundary != Boundary::Default);
            ElementKind::Task {
                task: rows.item("BpmnTaskType"),
                repeats: rows.item("BpmnLoopType"),
                for_compensation: rows.is_true("BpmnIsForCompensation"),
            }
        }
    }
}

fn sub_process(rows: &Rows<'_, '_>, is_expanded: bool) -> ElementKind {
    ElementKind::SubProcess {
        is_expanded,
        boundary: rows.item("BpmnBoundaryType"),
        repeats: rows.item("BpmnLoopType"),
        for_compensation: rows.is_true("BpmnIsForCompensation"),
        is_transaction: rows.is_true("BpmnIsATransaction"),
        is_ad_hoc: rows.is_true("BpmnAdHoc"),
    }
}

fn gateway(rows: &Rows<'_, '_>) -> ElementKind {
    let gateway = match rows.item("BpmnGatewayType") {
        Gateway::Exclusive if rows.says_second("BpmnExclusiveType", BY_DATA, BY_EVENT) == Some(true) => Gateway::EventBased,
        gateway => gateway,
    };
    ElementKind::Gateway { gateway, has_marker: gateway == Gateway::Exclusive && rows.is_true("BpmnMarkerVisible") }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/graph/kind/tests.rs"]
mod tests;
