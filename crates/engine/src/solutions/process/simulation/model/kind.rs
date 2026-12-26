//! What an element of the drawing is to a run.

use diacraft_bpmn::model::{Gateway as Drawn, Position, Repeats, Task, Trigger as Shown};
use diacraft_sim::{Activity, Gateway, Kind, NodeId, Trigger, Unsupported};

use crate::solutions::process::graph::{Boundary, Element, ElementKind};

/// The kind of `element`, `None` for one that no run looks at. `host` is the activity on whose edge it waits, and `has_content` whether something stands in it or on its page.
pub(super) fn of(element: &Element, host: Option<NodeId>, has_content: bool) -> Option<Kind> {
    match element.kind {
        ElementKind::Event { position, trigger } => Some(event(position, trigger, &element.name, host)),
        ElementKind::Task { task, repeats, for_compensation: false } => {
            let receives = matches!(task, Task::Receive | Task::InstantiatingReceive);
            Some(activity(repeats, receives).map_or_else(Kind::Unsupported, Kind::Activity))
        }
        ElementKind::SubProcess { boundary, repeats, for_compensation: false, is_transaction, is_ad_hoc, .. } => {
            Some(sub_process(boundary, repeats, is_transaction, is_ad_hoc, has_content))
        }
        ElementKind::Gateway { gateway, .. } => Some(match gateway {
            Drawn::Exclusive => Kind::Gateway(Gateway::Exclusive),
            Drawn::Inclusive => Kind::Gateway(Gateway::Inclusive),
            Drawn::Parallel => Kind::Gateway(Gateway::Parallel),
            Drawn::EventBased => Kind::Gateway(Gateway::Event),
            Drawn::Complex => Kind::Unsupported(Unsupported::ComplexGateway),
            Drawn::ExclusiveEventStart | Drawn::ParallelEventStart => Kind::Unsupported(Unsupported::StartingGateway),
        }),
        _ => None,
    }
}

fn event(position: Position, shown: Shown, name: &str, host: Option<NodeId>) -> Kind {
    let trigger = match shown {
        Shown::Multiple | Shown::ParallelMultiple => return Kind::Unsupported(Unsupported::MultipleEvent),
        Shown::None => Trigger::None,
        Shown::Message => Trigger::Message,
        Shown::Timer => Trigger::Timer,
        Shown::Error => Trigger::Error,
        Shown::Link => Trigger::Link(name.to_owned()),
        Shown::Signal => Trigger::Signal(name.to_owned()),
        Shown::Terminate => Trigger::Terminate,
        Shown::Escalation | Shown::Cancel | Shown::Compensation | Shown::Conditional => Trigger::Other,
    };
    match (position, host) {
        (Position::Start | Position::StartNonInterrupting, _) => Kind::Start(trigger),
        (Position::Intermediate | Position::IntermediateNonInterrupting, Some(on)) => {
            Kind::Boundary { on, trigger, interrupts: position == Position::Intermediate }
        }
        (Position::Intermediate | Position::IntermediateNonInterrupting, None) => Kind::Catch(trigger),
        (Position::IntermediateThrowing, _) => Kind::Throw(trigger),
        (Position::End, _) => Kind::End(trigger),
    }
}

/// An activity that calls another is one piece of work, whatever it calls.
fn sub_process(boundary: Boundary, repeats: Repeats, is_transaction: bool, is_ad_hoc: bool, has_content: bool) -> Kind {
    let activity = match activity(repeats, false) {
        Ok(activity) => activity,
        Err(why) => return Kind::Unsupported(why),
    };
    match boundary {
        Boundary::Call => Kind::Activity(activity),
        Boundary::Transaction => Kind::Unsupported(Unsupported::Transaction),
        Boundary::Event => Kind::Unsupported(Unsupported::EventSubProcess),
        Boundary::Default if is_transaction => Kind::Unsupported(Unsupported::Transaction),
        Boundary::Default if is_ad_hoc => Kind::Unsupported(Unsupported::AdHoc),
        Boundary::Default if has_content => Kind::SubProcess(activity),
        Boundary::Default => Kind::Activity(activity),
    }
}

/// What an activity does beside its work, refused when it runs several times.
fn activity(repeats: Repeats, receives: bool) -> Result<Activity, Unsupported> {
    match repeats {
        Repeats::No => Ok(Activity { receives, repeats: false }),
        Repeats::Standard => Ok(Activity { receives, repeats: true }),
        Repeats::Parallel | Repeats::Sequential => Err(Unsupported::SeveralInstances),
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/model/kind/tests.rs"]
mod tests;
