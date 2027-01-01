//! What each kind of element is to a run.

use super::*;
use crate::solutions::process::simulation::fixtures::{CALL, COLLAPSED, EXPANDED, element};

const HOST: NodeId = NodeId(4);

/// The kind of an element called `A` that waits on nothing and holds nothing.
fn alone(kind: ElementKind) -> Option<Kind> {
    of(&element(1, kind, "A"), None, false)
}

fn event_of(position: Position, trigger: Shown, host: Option<NodeId>) -> Kind {
    of(&element(1, ElementKind::Event { position, trigger }, "A"), host, false).unwrap()
}

fn gateway(gateway: Drawn) -> ElementKind {
    ElementKind::Gateway { gateway, has_marker: false }
}

fn task(task: Task, repeats: Repeats) -> ElementKind {
    ElementKind::Task { task, repeats, for_compensation: false }
}

#[test]
fn an_event_is_a_start_a_catch_a_throw_or_an_end_by_its_position() {
    assert_eq!(event_of(Position::Start, Shown::Timer, None), Kind::Start(Trigger::Timer));
    assert_eq!(event_of(Position::StartNonInterrupting, Shown::None, None), Kind::Start(Trigger::None));
    assert_eq!(event_of(Position::Intermediate, Shown::Message, None), Kind::Catch(Trigger::Message));
    assert_eq!(event_of(Position::IntermediateThrowing, Shown::Message, None), Kind::Throw(Trigger::Message));
    assert_eq!(event_of(Position::End, Shown::Terminate, None), Kind::End(Trigger::Terminate));
}

#[test]
fn a_waiting_event_on_an_edge_interrupts_unless_it_is_drawn_as_one_that_does_not() {
    let on_edge = |interrupts: bool| Kind::Boundary { on: HOST, trigger: Trigger::Error, interrupts };
    assert_eq!(event_of(Position::Intermediate, Shown::Error, Some(HOST)), on_edge(true));
    assert_eq!(event_of(Position::IntermediateNonInterrupting, Shown::Error, Some(HOST)), on_edge(false));
}

#[test]
fn signals_and_links_go_by_the_name_of_the_event_and_triggers_without_a_rule_of_their_own_are_one() {
    assert_eq!(event_of(Position::End, Shown::Signal, None), Kind::End(Trigger::Signal("A".to_owned())));
    assert_eq!(event_of(Position::Intermediate, Shown::Link, None), Kind::Catch(Trigger::Link("A".to_owned())));
    for shown in [Shown::Escalation, Shown::Cancel, Shown::Compensation, Shown::Conditional] {
        assert_eq!(event_of(Position::Intermediate, shown, None), Kind::Catch(Trigger::Other), "{shown:?}");
    }
}

#[test]
fn what_the_simulation_does_not_run_is_kept_as_such() {
    for (kind, what) in [
        (ElementKind::Event { position: Position::Start, trigger: Shown::Multiple }, Unsupported::MultipleEvent),
        (ElementKind::Event { position: Position::End, trigger: Shown::ParallelMultiple }, Unsupported::MultipleEvent),
        (gateway(Drawn::Complex), Unsupported::ComplexGateway),
        (gateway(Drawn::ExclusiveEventStart), Unsupported::StartingGateway),
        (gateway(Drawn::ParallelEventStart), Unsupported::StartingGateway),
        (task(Task::Plain, Repeats::Parallel), Unsupported::SeveralInstances),
        (task(Task::Plain, Repeats::Sequential), Unsupported::SeveralInstances),
        (with(EXPANDED, |boundary, _, _| *boundary = Boundary::Transaction), Unsupported::Transaction),
        (with(COLLAPSED, |_, is_transaction, _| *is_transaction = true), Unsupported::Transaction),
        (with(EXPANDED, |_, _, is_ad_hoc| *is_ad_hoc = true), Unsupported::AdHoc),
        (with(EXPANDED, |boundary, _, _| *boundary = Boundary::Event), Unsupported::EventSubProcess),
    ] {
        assert_eq!(alone(kind), Some(Kind::Unsupported(what)), "{kind:?}");
    }
}

/// The sub-process `kind` after `change` of its border and its two marks.
fn with(mut kind: ElementKind, change: impl FnOnce(&mut Boundary, &mut bool, &mut bool)) -> ElementKind {
    if let ElementKind::SubProcess { boundary, is_transaction, is_ad_hoc, .. } = &mut kind {
        change(boundary, is_transaction, is_ad_hoc);
    }
    kind
}

#[test]
fn a_sub_process_with_content_is_run_through_and_one_without_is_a_piece_of_work() {
    let plain = Activity::default();
    for kind in [EXPANDED, COLLAPSED] {
        assert_eq!(of(&element(1, kind, "A"), None, true), Some(Kind::SubProcess(plain)));
        assert_eq!(alone(kind), Some(Kind::Activity(plain)));
    }
    assert_eq!(of(&element(1, CALL, "A"), None, true), Some(Kind::Activity(plain)), "a call activity is one piece of work, whatever it calls");
}

#[test]
fn a_task_says_whether_it_receives_and_whether_it_has_a_loop_marker() {
    let activity = |receives: bool, repeats: bool| Some(Kind::Activity(Activity { receives, repeats }));
    assert_eq!(alone(task(Task::User, Repeats::No)), activity(false, false));
    assert_eq!(alone(task(Task::Send, Repeats::Standard)), activity(false, true));
    assert_eq!(alone(task(Task::Receive, Repeats::No)), activity(true, false));
    assert_eq!(alone(task(Task::InstantiatingReceive, Repeats::No)), activity(true, false));
}

#[test]
fn the_four_gateways_that_run_are_themselves() {
    for (drawn, run) in [
        (Drawn::Exclusive, Gateway::Exclusive),
        (Drawn::Inclusive, Gateway::Inclusive),
        (Drawn::Parallel, Gateway::Parallel),
        (Drawn::EventBased, Gateway::Event),
    ] {
        assert_eq!(alone(gateway(drawn)), Some(Kind::Gateway(run)));
    }
}

#[test]
fn what_is_no_step_of_the_process_and_what_takes_work_back_is_nothing_to_a_run() {
    let undoes = ElementKind::Task { task: Task::Plain, repeats: Repeats::No, for_compensation: true };
    for kind in [
        ElementKind::Data,
        ElementKind::Store,
        ElementKind::Message,
        ElementKind::Annotation,
        ElementKind::Group,
        ElementKind::Pool,
        ElementKind::Lane,
        ElementKind::Unknown,
        undoes,
    ] {
        assert_eq!(alone(kind), None, "{kind:?}");
    }
}
