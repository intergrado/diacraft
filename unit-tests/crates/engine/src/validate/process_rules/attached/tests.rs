//! The table of what may stand on an activity's edge (after section E), for every kind of event on every kind of activity.

use diacraft_bpmn::model::{Repeats, Task};

use super::*;
use crate::solutions::process::graph::Boundary;

const POSITIONS: [Position; 6] = [
    Position::Start,
    Position::StartNonInterrupting,
    Position::Intermediate,
    Position::IntermediateNonInterrupting,
    Position::IntermediateThrowing,
    Position::End,
];

const TRIGGERS: [Trigger; 13] = [
    Trigger::None,
    Trigger::Message,
    Trigger::Timer,
    Trigger::Error,
    Trigger::Escalation,
    Trigger::Cancel,
    Trigger::Compensation,
    Trigger::Conditional,
    Trigger::Link,
    Trigger::Signal,
    Trigger::Terminate,
    Trigger::Multiple,
    Trigger::ParallelMultiple,
];

/// The triggers of the first row of the table, which have both forms.
const IN_BOTH_FORMS: [Trigger; 7] =
    [Trigger::Message, Trigger::Timer, Trigger::Escalation, Trigger::Conditional, Trigger::Signal, Trigger::Multiple, Trigger::ParallelMultiple];

fn sub_process(is_expanded: bool, is_transaction: bool) -> ElementKind {
    let boundary = if is_transaction { Boundary::Transaction } else { Boundary::Default };
    ElementKind::SubProcess { is_expanded, boundary, repeats: Repeats::No, for_compensation: false, is_transaction, is_ad_hoc: false }
}

/// Whether the table lets the event stand on an activity that is an expanded sub-process or none, a transaction or none.
fn is_allowed(position: Position, trigger: Trigger, is_expanded: bool, is_transaction: bool) -> bool {
    match position {
        Position::Start | Position::StartNonInterrupting | Position::End => is_expanded,
        Position::Intermediate => {
            IN_BOTH_FORMS.contains(&trigger)
                || [Trigger::Error, Trigger::Compensation].contains(&trigger)
                || (trigger == Trigger::Cancel && is_transaction)
        }
        Position::IntermediateNonInterrupting => IN_BOTH_FORMS.contains(&trigger),
        Position::IntermediateThrowing => false,
    }
}

/// Whether a rule of `BPMN 2.0` raises an issue on the event where it stands.
fn is_said_already(position: Position, trigger: Trigger, is_transaction: bool) -> bool {
    match position {
        Position::Intermediate => matches!(trigger, Trigger::None | Trigger::Link) || (trigger == Trigger::Cancel && !is_transaction),
        position => position == Position::IntermediateThrowing,
    }
}

#[test]
fn an_attached_event_is_raised_when_the_table_does_not_allow_it_and_no_other_rule_says_so() {
    let task = ElementKind::Task { task: Task::Plain, repeats: Repeats::No, for_compensation: false };
    let activities = [
        (task, false, false),
        (sub_process(false, false), false, false),
        (sub_process(false, true), false, true),
        (sub_process(true, false), true, false),
        (sub_process(true, true), true, true),
    ];
    for (activity, is_expanded, is_transaction) in activities {
        for position in POSITIONS {
            for trigger in TRIGGERS {
                let want = !is_allowed(position, trigger, is_expanded, is_transaction) && !is_said_already(position, trigger, is_transaction);
                assert_eq!(is_raised(ElementKind::Event { position, trigger }, activity), want, "{position:?} {trigger:?} on {activity:?}");
            }
        }
    }
}
