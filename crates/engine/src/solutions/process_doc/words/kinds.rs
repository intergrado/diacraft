//! What a BPMN element is, in the report's words: "User Task", "Message Start Event".

use diacraft_bpmn::model::{Gateway, Position, Repeats, Task, Trigger};

use super::{Label, Words};
use crate::solutions::process::graph::{Boundary, ElementKind};

/// The kind of an element, as the heading of one without a name says it.
pub(in crate::solutions::process_doc) fn kind(words: &Words, kind: ElementKind) -> String {
    match kind {
        ElementKind::Event { position, trigger } => event(words, position, trigger),
        ElementKind::Task { task, .. } => words.of(task_label(task)).to_owned(),
        ElementKind::SubProcess { boundary, is_transaction, is_ad_hoc, .. } => {
            words.of(sub_process_label(boundary, is_transaction, is_ad_hoc)).to_owned()
        }
        ElementKind::Gateway { gateway, .. } => words.of(gateway_label(gateway)).to_owned(),
        ElementKind::Data => words.of(Label::DataObject).to_owned(),
        ElementKind::Store => words.of(Label::DataStore).to_owned(),
        ElementKind::Message => words.of(Label::Message).to_owned(),
        ElementKind::Annotation => words.of(Label::TextAnnotation).to_owned(),
        ElementKind::Group => words.of(Label::Group).to_owned(),
        ElementKind::Pool => words.of(Label::Pool).to_owned(),
        ElementKind::Lane => words.of(Label::Lane).to_owned(),
        ElementKind::Unknown => words.of(Label::Shape).to_owned(),
    }
}

/// The kind of an element with its marks after it, as its table says it: "User Task (loop)". The rows these marks are read from are told nowhere else.
pub(in crate::solutions::process_doc) fn kind_with_marks(words: &Words, of: ElementKind) -> String {
    let (repeats, for_compensation, is_ad_hoc) = match of {
        ElementKind::Task { repeats, for_compensation, .. } => (repeats, for_compensation, false),
        ElementKind::SubProcess { repeats, for_compensation, is_ad_hoc, boundary, is_transaction, .. } => {
            (repeats, for_compensation, is_ad_hoc && sub_process_label(boundary, is_transaction, is_ad_hoc) != Label::AdHocSubProcess)
        }
        _ => (Repeats::No, false, false),
    };
    let repeats = match repeats {
        Repeats::No => None,
        Repeats::Standard => Some(Label::Loop),
        Repeats::Parallel => Some(Label::ParallelMultiInstance),
        Repeats::Sequential => Some(Label::SequentialMultiInstance),
    };
    let marks = [repeats, for_compensation.then_some(Label::ForCompensation), is_ad_hoc.then_some(Label::AdHoc)];
    let marks: Vec<&str> = marks.into_iter().flatten().map(|mark| words.of(mark)).collect();
    let kind = kind(words, of);
    if marks.is_empty() { kind } else { format!("{kind} ({})", marks.join(", ")) }
}

fn event(words: &Words, position: Position, trigger: Trigger) -> String {
    let (plain, pattern) = match position {
        Position::Start => (Label::StartEvent, Label::StartEventOf),
        Position::StartNonInterrupting => (Label::NonInterruptingStartEvent, Label::NonInterruptingStartEventOf),
        Position::Intermediate => (Label::IntermediateEvent, Label::IntermediateEventOf),
        Position::IntermediateNonInterrupting => (Label::NonInterruptingEvent, Label::NonInterruptingEventOf),
        Position::IntermediateThrowing => (Label::ThrowingEvent, Label::ThrowingEventOf),
        Position::End => (Label::EndEvent, Label::EndEventOf),
    };
    match trigger_label(trigger) {
        Some(trigger) => words.filled(pattern, words.of(trigger)),
        None => words.of(plain).to_owned(),
    }
}

fn trigger_label(trigger: Trigger) -> Option<Label> {
    Some(match trigger {
        Trigger::None => return None,
        Trigger::Message => Label::TriggerMessage,
        Trigger::Timer => Label::TriggerTimer,
        Trigger::Error => Label::TriggerError,
        Trigger::Escalation => Label::TriggerEscalation,
        Trigger::Cancel => Label::TriggerCancel,
        Trigger::Compensation => Label::TriggerCompensation,
        Trigger::Conditional => Label::TriggerConditional,
        Trigger::Link => Label::TriggerLink,
        Trigger::Signal => Label::TriggerSignal,
        Trigger::Terminate => Label::TriggerTerminate,
        Trigger::Multiple => Label::TriggerMultiple,
        Trigger::ParallelMultiple => Label::TriggerParallelMultiple,
    })
}

fn task_label(task: Task) -> Label {
    match task {
        Task::Plain => Label::Task,
        Task::Service => Label::ServiceTask,
        Task::Send => Label::SendTask,
        Task::Receive => Label::ReceiveTask,
        Task::InstantiatingReceive => Label::InstantiatingReceiveTask,
        Task::User => Label::UserTask,
        Task::Manual => Label::ManualTask,
        Task::Script => Label::ScriptTask,
        Task::BusinessRule => Label::BusinessRuleTask,
    }
}

/// A border says more than a mark: a call is told as a call, whatever its marks are.
fn sub_process_label(boundary: Boundary, is_transaction: bool, is_ad_hoc: bool) -> Label {
    match boundary {
        Boundary::Call => Label::CallActivity,
        Boundary::Event => Label::EventSubProcess,
        Boundary::Transaction => Label::Transaction,
        Boundary::Default if is_transaction => Label::Transaction,
        Boundary::Default if is_ad_hoc => Label::AdHocSubProcess,
        Boundary::Default => Label::SubProcess,
    }
}

fn gateway_label(gateway: Gateway) -> Label {
    match gateway {
        Gateway::Exclusive => Label::ExclusiveGateway,
        Gateway::EventBased => Label::EventBasedGateway,
        Gateway::Inclusive => Label::InclusiveGateway,
        Gateway::Parallel => Label::ParallelGateway,
        Gateway::Complex => Label::ComplexGateway,
        Gateway::ExclusiveEventStart => Label::ExclusiveStartGateway,
        Gateway::ParallelEventStart => Label::ParallelStartGateway,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process_doc/words/kinds/tests.rs"]
mod tests;
