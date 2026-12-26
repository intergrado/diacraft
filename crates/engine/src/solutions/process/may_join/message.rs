//! The refusals of a message flow, in the order in which they are tried.

use diacraft_bpmn::model::Trigger;

use super::Row;
use super::end::End;
use super::pair::Pair;
use super::reason::{Reason, Said};
use crate::solutions::process::graph::ElementKind;

/// The refusal for an event without a message has two rows, for its words name what the message is to the event. The words of what sends come first.
pub(super) const ROWS: &[Row] = &[
    Row { reason: Reason::NotAMessageEnd, needs_both: false, applies: not_a_message_end },
    Row { reason: Reason::MessageOutOfStart, needs_both: false, applies: message_out_of_start },
    Row { reason: Reason::MessageIntoEnd, needs_both: false, applies: message_into_end },
    Row { reason: Reason::MessageDirection, needs_both: false, applies: message_direction },
    Row { reason: Reason::EventWithoutMessage(Said::Result), needs_both: false, applies: result_without_message },
    Row { reason: Reason::EventWithoutMessage(Said::Trigger), needs_both: false, applies: trigger_without_message },
    Row { reason: Reason::SamePool, needs_both: true, applies: same_pool },
];

fn not_a_message_end(pair: &Pair<'_>) -> bool {
    pair.any(|end| end.is_data() || end.is_note() || matches!(end.kind, ElementKind::Gateway { .. } | ElementKind::Lane | ElementKind::Group))
}

fn message_out_of_start(pair: &Pair<'_>) -> bool {
    pair.from.is_some_and(|from| from.is_start())
}

fn message_into_end(pair: &Pair<'_>) -> bool {
    pair.to.is_some_and(|to| to.is_end())
}

fn message_direction(pair: &Pair<'_>) -> bool {
    pair.from.is_some_and(|from| from.is_catching()) || pair.to.is_some_and(|to| to.is_throwing())
}

fn result_without_message(pair: &Pair<'_>) -> bool {
    pair.any(|end| lacks_a_message(end) && has_a_result(end))
}

fn trigger_without_message(pair: &Pair<'_>) -> bool {
    pair.any(|end| lacks_a_message(end) && !has_a_result(end))
}

/// Whether it is an event that neither waits for a message nor sends one. A person sets the trigger of a new event next.
fn lacks_a_message(end: &End) -> bool {
    end.trigger().is_some_and(|trigger| match trigger {
        Trigger::Message | Trigger::Multiple | Trigger::ParallelMultiple => false,
        Trigger::None => !end.is_fresh(),
        _ => true,
    })
}

fn has_a_result(end: &End) -> bool {
    end.is_end() || end.is_throwing()
}

fn same_pool(pair: &Pair<'_>) -> bool {
    pair.both().is_some_and(|(from, to)| from.pool == to.pool)
}
