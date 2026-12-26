//! An end of a flow as the rules ask about it.

use diacraft_bpmn::model::{Gateway, Position, Task, Trigger};

use super::fresh::Fresh;
use super::joined::Joined;
use crate::solutions::process::graph::{Boundary, ElementKind, OddKinds, ProcessGraph, Side};

/// The most sub-processes looked at upward from an end: a shape held by more counts as held by none.
const MAX_SCOPES: usize = 64;

/// The shape at an end of a flow. A kind whose row holds a word that is no kind answers no to every question about it.
#[derive(Clone, Copy, Debug)]
pub(super) struct End {
    pub(super) kind: ElementKind,
    /// Its place in `ProcessGraph::elements`; `None` for a shape that is not made yet.
    pub(super) element: Option<usize>,
    /// Its pool, in `ProcessGraph::pools`; `None` for the pool drawn without a boundary.
    pub(super) pool: Option<usize>,
    /// The expanded sub-process in which the flow runs at this end, in `ProcessGraph::elements`.
    pub(super) scope: Option<usize>,
    /// The expanded sub-process on whose edge the event stands.
    pub(super) on_edge_of: Option<usize>,
    /// Whether it starts a process, so that nothing leads into it.
    pub(super) instantiates: bool,
    is_attached: bool,
    odd_kinds: OddKinds,
}

impl End {
    /// The end that is at `joined`, on whose side `side` the flow runs. `None` where there is no element to ask about.
    pub(super) fn of(graph: &ProcessGraph, joined: Joined, side: Side) -> Option<End> {
        match joined {
            Joined::Element(place) => {
                let element = graph.elements.get(place)?;
                Some(End {
                    kind: element.kind,
                    element: Some(place),
                    pool: element.pool,
                    scope: graph.scope_on(place, side),
                    on_edge_of: graph.on_edge_of(place),
                    instantiates: element.instantiates,
                    is_attached: element.attached_to.is_some(),
                    odd_kinds: element.odd_kinds,
                })
            }
            Joined::Fresh(Fresh { kind, pool, scope }) => Some(End {
                kind,
                element: None,
                pool,
                scope,
                on_edge_of: None,
                instantiates: kind.instantiates(),
                is_attached: false,
                odd_kinds: OddKinds::default(),
            }),
            Joined::Plain | Joined::Loose => None,
        }
    }

    /// Whether the command that asks is about to make the shape. A person sets its trigger or its task type next.
    pub(super) fn is_fresh(&self) -> bool {
        self.element.is_none()
    }

    /// The type of an event.
    fn position(&self) -> Option<Position> {
        match self.kind {
            ElementKind::Event { position, .. } if !self.odd_kinds.position => Some(position),
            _ => None,
        }
    }

    /// The trigger or the result of an event.
    pub(super) fn trigger(&self) -> Option<Trigger> {
        match self.kind {
            ElementKind::Event { trigger, .. } if !self.odd_kinds.trigger => Some(trigger),
            _ => None,
        }
    }

    /// The type of a task.
    pub(super) fn task(&self) -> Option<Task> {
        match self.kind {
            ElementKind::Task { task, .. } if !self.odd_kinds.task => Some(task),
            _ => None,
        }
    }

    pub(super) fn is_start(&self) -> bool {
        matches!(self.position(), Some(Position::Start | Position::StartNonInterrupting))
    }

    pub(super) fn is_end(&self) -> bool {
        self.position() == Some(Position::End)
    }

    /// Whether it is an intermediate event that waits for its trigger.
    pub(super) fn is_catching(&self) -> bool {
        matches!(self.position(), Some(Position::Intermediate | Position::IntermediateNonInterrupting))
    }

    /// Whether it is an intermediate event that gives its result.
    pub(super) fn is_throwing(&self) -> bool {
        self.position() == Some(Position::IntermediateThrowing)
    }

    /// Whether the type of the event is a word that is no type.
    pub(super) fn is_of_no_known_type(&self) -> bool {
        matches!(self.kind, ElementKind::Event { .. }) && self.position().is_none()
    }

    /// Whether it is an event attached to an activity, as BPMN 10.5.4 has it. A start or an end event on the edge of an expanded sub-process is none: it has a flow outside and
    /// one inside. Nor is an event of no known type there, which may be one of them.
    pub(super) fn is_boundary_event(&self) -> bool {
        self.is_attached && (self.on_edge_of.is_none() || self.is_catching() || self.is_throwing())
    }

    /// Whether the side of the edge on which the flow runs is known: the type of an event on an edge says it.
    pub(super) fn has_known_scope(&self) -> bool {
        self.on_edge_of.is_none() || !self.is_of_no_known_type()
    }

    /// Whether the flow runs inside the expanded sub-process `sub_process` at this end, in another inside it or not.
    pub(super) fn is_inside(&self, graph: &ProcessGraph, sub_process: usize) -> bool {
        let upward = std::iter::successors(self.scope, |scope| graph.elements.get(*scope)?.scope);
        self.has_known_scope() && upward.take(MAX_SCOPES).any(|scope| scope == sub_process)
    }

    /// Whether it is a gateway that waits for one of several events.
    pub(super) fn is_event_gateway(&self) -> bool {
        matches!(self.kind, ElementKind::Gateway { gateway: Gateway::EventBased | Gateway::ExclusiveEventStart | Gateway::ParallelEventStart, .. })
    }

    /// Whether it is a sub-process that an event starts.
    pub(super) fn is_event_sub_process(&self) -> bool {
        matches!(self.kind, ElementKind::SubProcess { boundary: Boundary::Event, .. })
    }

    /// Whether it is an activity for compensation.
    pub(super) fn is_for_compensation(&self) -> bool {
        matches!(self.kind, ElementKind::Task { for_compensation: true, .. } | ElementKind::SubProcess { for_compensation: true, .. })
    }

    pub(super) fn is_catching_compensation(&self) -> bool {
        self.is_catching() && self.trigger() == Some(Trigger::Compensation)
    }

    pub(super) fn is_note(&self) -> bool {
        self.kind == ElementKind::Annotation
    }

    /// Whether it is a data object, a data store or a message.
    pub(super) fn is_data(&self) -> bool {
        matches!(self.kind, ElementKind::Data | ElementKind::Store | ElementKind::Message)
    }
}
