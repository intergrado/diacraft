use serde_json::json;

use super::*;

const PLAIN: ElementKind = ElementKind::Task { task: Task::Plain, repeats: Repeats::No, for_compensation: false };

fn sub_process(boundary: Boundary, repeats: Repeats, is_transaction: bool, is_ad_hoc: bool) -> ElementKind {
    ElementKind::SubProcess { is_expanded: false, boundary, repeats, for_compensation: false, is_transaction, is_ad_hoc }
}

#[test]
fn a_kind_is_told_in_the_words_of_the_notation() {
    let words = Words::default();
    for (of, told) in [
        (PLAIN, "Task"),
        (ElementKind::Task { task: Task::BusinessRule, repeats: Repeats::No, for_compensation: false }, "Business Rule Task"),
        (ElementKind::Event { position: Position::Start, trigger: Trigger::None }, "Start Event"),
        (ElementKind::Event { position: Position::Start, trigger: Trigger::Message }, "Message Start Event"),
        (ElementKind::Event { position: Position::IntermediateThrowing, trigger: Trigger::Link }, "Throwing Link Intermediate Event"),
        (
            ElementKind::Event { position: Position::IntermediateNonInterrupting, trigger: Trigger::Timer },
            "Non-Interrupting Timer Intermediate Event",
        ),
        (ElementKind::Event { position: Position::End, trigger: Trigger::Terminate }, "Terminate End Event"),
        (ElementKind::Gateway { gateway: Gateway::Exclusive, has_marker: true }, "Exclusive Gateway"),
        (ElementKind::Gateway { gateway: Gateway::EventBased, has_marker: false }, "Event-Based Gateway"),
        (sub_process(Boundary::Default, Repeats::No, false, false), "Sub-Process"),
        (sub_process(Boundary::Default, Repeats::No, true, true), "Transaction"),
        (sub_process(Boundary::Default, Repeats::No, false, true), "Ad-Hoc Sub-Process"),
        (sub_process(Boundary::Call, Repeats::No, false, false), "Call Activity"),
        (sub_process(Boundary::Event, Repeats::No, false, false), "Event Sub-Process"),
        (ElementKind::Store, "Data Store"),
        (ElementKind::Unknown, "Shape"),
    ] {
        assert_eq!(kind(&words, of), told);
    }
}

#[test]
fn the_marks_of_an_activity_stand_after_its_kind_and_none_is_said_twice() {
    let words = Words::default();
    let task = ElementKind::Task { task: Task::User, repeats: Repeats::Sequential, for_compensation: true };
    assert_eq!(kind_with_marks(&words, task), "User Task (sequential multi-instance, compensation)");
    assert_eq!(kind_with_marks(&words, PLAIN), "Task");
    assert_eq!(kind_with_marks(&words, sub_process(Boundary::Default, Repeats::Standard, false, true)), "Ad-Hoc Sub-Process (loop)");
    assert_eq!(
        kind_with_marks(&words, sub_process(Boundary::Event, Repeats::Parallel, false, true)),
        "Event Sub-Process (parallel multi-instance, ad hoc)"
    );
}

#[test]
fn a_kind_is_told_in_the_words_a_caller_gives() {
    let words = Words::with(&json!({"start_event_of": "Startereignis: {}", "trigger_message": "Nachricht"})).unwrap();
    assert_eq!(kind(&words, ElementKind::Event { position: Position::Start, trigger: Trigger::Message }), "Startereignis: Nachricht");
}
