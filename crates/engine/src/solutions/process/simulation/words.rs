//! The words a person reads of what has a value and of the values themselves.

use diacraft_bpmn::model::{LinkKind, Position};
use diacraft_bpsim::{Name, Problem};

use crate::error::shown;
use crate::solutions::process::graph::{Boundary, ElementKind};

/// Why an edit of the simulation is refused, in words that hold the names and ids of its scenarios made safe to show ([`shown`]): they come from a call or a file.
pub(crate) fn refusal(problem: Problem) -> String {
    let safe = |name: String| shown(&name);
    let shows = match problem {
        Problem::NoScenario(id) => Problem::NoScenario(safe(id)),
        Problem::Output(name) => Problem::Output(safe(name)),
        Problem::NameTaken(name) => Problem::NameTaken(safe(name)),
        Problem::Inherited { name, by } => Problem::Inherited { name: safe(name), by: safe(by) },
        other => other,
    };
    shows.to_string()
}

/// What the value `name` is called in a sentence.
pub(crate) fn value_words(name: Name) -> &'static str {
    match name {
        Name::Arrivals => crate::said!("arrivals"),
        Name::Probability => crate::said!("probability"),
        Name::Interval => crate::said!("arrival interval"),
        Name::Time => crate::said!("processing time"),
        Name::Cost => crate::said!("fixed cost"),
        Name::Needs => crate::said!("resources needed"),
        Name::Quantity => crate::said!("quantity"),
        Name::UnitCost => crate::said!("cost per time unit"),
    }
}

/// BPSim's name of the parameter that holds the value `name`.
pub(crate) fn parameter(name: Name) -> &'static str {
    match name {
        Name::Arrivals => "TriggerCount",
        Name::Probability => "Probability",
        Name::Interval => "InterTriggerTimer",
        Name::Time => "ProcessingTime",
        Name::Cost => "FixedCost",
        Name::Needs => "Selection",
        Name::Quantity => "Quantity",
        Name::UnitCost => "UnitCost",
    }
}

/// What an element of the kind `kind` is called, with its article.
pub(crate) fn element_words(kind: ElementKind) -> &'static str {
    match kind {
        ElementKind::Event { position: Position::Start | Position::StartNonInterrupting, .. } => "A start event",
        ElementKind::Event { position: Position::Intermediate | Position::IntermediateNonInterrupting, .. } => "An intermediate event",
        ElementKind::Event { position: Position::IntermediateThrowing, .. } => "A throwing event",
        ElementKind::Event { position: Position::End, .. } => "An end event",
        ElementKind::Task { .. } => "A task",
        ElementKind::SubProcess { boundary: Boundary::Call, .. } => "A call activity",
        ElementKind::SubProcess { .. } => "A sub-process",
        ElementKind::Gateway { .. } => "A gateway",
        ElementKind::Data => "A data object",
        ElementKind::Store => "A data store",
        ElementKind::Message => "A message",
        ElementKind::Annotation => "A text annotation",
        ElementKind::Group => "A group",
        ElementKind::Pool => "A pool",
        ElementKind::Lane => "A lane",
        ElementKind::Unknown => "This shape",
    }
}

/// What a flow of the kind `kind` is called, with its article.
pub(crate) fn flow_words(kind: LinkKind) -> &'static str {
    match kind {
        LinkKind::Sequence(_) => "A sequence flow",
        LinkKind::Message => "A message flow",
        _ => "An association",
    }
}

/// `An end event takes no processing time.`
pub(crate) fn takes_no(what: &str, name: Name) -> String {
    format!(
        // i18n: what = A start event | An intermediate event | A throwing event | An end event | A task | A call activity | A sub-process | A gateway | A data object | A data store | A message | A text annotation | A group | A pool | A lane | This shape | A sequence flow | A message flow | An association
        crate::said!("{what} takes no {words}."),
        what = what,
        words = value_words(name)
    )
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/words/tests.rs"]
mod tests;
