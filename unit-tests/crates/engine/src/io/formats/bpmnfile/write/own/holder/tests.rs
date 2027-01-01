use diacraft_bpmn::model::{Gateway, Position, Task, Trigger};
use diacraft_bpmn::write::model::{Called, DataKind, Key, NodeKind, Repeats, SubProcess, Work};

use super::{Activity, Holder, Shared};

fn event(position: Position, triggers: &[Trigger], is_parallel: bool, attached_to: Option<Key>) -> Holder {
    Holder::of_node(&NodeKind::Event { position, triggers: triggers.to_vec(), is_parallel, attached_to })
}

fn task(task: Task) -> Holder {
    Holder::Activity(Activity::Task(task))
}

#[test]
fn every_element_says_its_id_name_documentation_and_kind_and_a_page_has_no_name() {
    for row in ["BpmnId", "BpmnName", "BpmnDocumentation", "BpmnElementType"] {
        for holder in [task(Task::Plain), Holder::Lane, Holder::Flow, Holder::Line, Holder::Annotation] {
            assert!(holder.makes_again(row, "x"), "{holder:?} {row}");
        }
    }
    assert!(!Holder::Page.makes_again("BpmnName", "x"));
    assert!(Holder::Page.makes_again("BpmnDocumentation", "x"));
    assert!(!task(Task::Plain).makes_again("Cost", "12"));
}

#[test]
fn a_category_is_named_by_reference_on_flow_elements_only() {
    for holder in [task(Task::Plain), Holder::Flow, Holder::Gateway(Gateway::Parallel), Holder::Data(Shared::Object), Holder::Data(Shared::Store)] {
        assert!(holder.makes_again("BpmnCategories", "a"), "{holder:?}");
    }
    for holder in [Holder::Pool, Holder::Lane, Holder::Line, Holder::Annotation, Holder::Data(Shared::OfProcess { is_input: true }), Holder::Page] {
        assert!(!holder.makes_again("BpmnCategories", "a"), "{holder:?}");
    }
}

#[test]
fn the_task_type_is_said_by_the_element_of_a_task_and_of_a_global_task_only() {
    assert!(task(Task::User).makes_again("BpmnTaskType", "User"));
    assert!(task(Task::Plain).makes_again("BpmnTaskType", "None"));
    assert!(!task(Task::Plain).makes_again("BpmnTaskType", "Abstract"));
    assert!(task(Task::Plain).makes_again("BpmnTaskType", "no item"), "no reader takes the word");
    let sub_process = Holder::Activity(Activity::SubProcess(SubProcess::Plain));
    assert!(!sub_process.makes_again("BpmnTaskType", "User"));
    let call = |task| Holder::Activity(Activity::Call(Called::GlobalTask(task)));
    assert!(call(Task::User).makes_again("BpmnTaskType", "User"));
    assert!(call(Task::Plain).makes_again("BpmnTaskType", "None"));
    assert!(!call(Task::Plain).makes_again("BpmnTaskType", "Abstract"), "the element says `None`");
    assert!(!Holder::Activity(Activity::Call(Called::Nothing)).makes_again("BpmnTaskType", "User"));
    assert!(!Holder::Activity(Activity::Call(Called::Nothing)).makes_again("BpmnActivityType", "Sub-Process"));
    assert!(sub_process.makes_again("BpmnActivityType", "Sub-Process"));
}

#[test]
fn a_reader_fills_the_kind_of_a_call_of_nothing_and_of_no_other_activity() {
    assert_eq!(Holder::Activity(Activity::Call(Called::Nothing)).fills("BpmnActivityType"), Some("Task"));
    assert_eq!(Holder::Activity(Activity::Call(Called::Nothing)).fills("BpmnAdHoc"), None);
    for holder in [task(Task::User), Holder::Activity(Activity::Call(Called::GlobalTask(Task::User))), Holder::Pool, Holder::Page] {
        assert_eq!(holder.fills("BpmnActivityType"), None, "{holder:?}");
    }
}

#[test]
fn a_row_a_persons_task_keeps_for_another_kind_is_not_made_again() {
    for row in ["BpmnState", "BpmnCollection", "BpmnBoundaryType", "BpmnIsATransaction", "BpmnAdHoc", "BpmnSubProcessType", "BpmnGatewayType"] {
        assert!(!task(Task::Plain).makes_again(row, "x"), "{row}");
    }
    let work = Work::Task { task: Task::Plain, script: "".into() };
    let activity = NodeKind::Activity { work, repeats: Repeats::No, is_compensation: false };
    assert_eq!(Holder::of_node(&activity), task(Task::Plain));
}

#[test]
fn who_works_on_an_activity_is_said_by_its_roles_and_on_nothing_else() {
    for row in ["BpmnResponsible", "BpmnAccountable", "BpmnConsulted", "BpmnInformed"] {
        assert!(task(Task::Plain).makes_again(row, "Clerk"), "{row}");
        assert!(!Holder::Gateway(Gateway::Parallel).makes_again(row, "Clerk"), "{row}");
    }
}

#[test]
fn an_event_says_what_its_element_can_say() {
    let start = event(Position::Start, &[Trigger::Timer], false, None);
    assert!(start.makes_again("BpmnEventType", "Start") && start.makes_again("BpmnTriggerOrResult", "Timer"));
    assert!(start.makes_again("BpmnTriggerOrResult_Start", "Timer"));
    // The rows of the other types hold the trigger once more, and one that says something else is a person's.
    assert!(start.makes_again("BpmnTriggerOrResult_End", "Timer") && start.makes_again("BpmnTriggerOrResult_Intermediate_NonInterrupting", "Timer"));
    assert!(!start.makes_again("BpmnTriggerOrResult_End", "Error") && !start.makes_again("BpmnState", "Timer"));
    // A reader never takes the row of the event's own type, so that a word there that is not the trigger's would be gone from the second file.
    assert!(start.makes_again("BpmnTriggerOrResult_Start", "Error"));
    // Nor a word that is no item of its list.
    assert!(start.makes_again("BpmnEventType", "no item") && start.makes_again("BpmnTriggerOrResult", "no item"));
    // A throwing event without a trigger cannot say that it throws, nor a catching one of its own that it does not interrupt.
    let thrown = event(Position::IntermediateThrowing, &[], false, None);
    assert!(!thrown.makes_again("BpmnEventType", "Intermediate (Throwing)"));
    let caught = event(Position::IntermediateNonInterrupting, &[Trigger::Message], false, None);
    assert!(!caught.makes_again("BpmnEventType", "Intermediate (Non-Interrupting)"));
    let attached = event(Position::IntermediateNonInterrupting, &[Trigger::Message], false, Some(Key::Shape { page: 1, shape: 2 }));
    assert!(attached.makes_again("BpmnEventType", "Intermediate (Non-Interrupting)"));
    let thrown_with = event(Position::IntermediateThrowing, &[Trigger::Message], false, None);
    assert!(thrown_with.makes_again("BpmnEventType", "Intermediate (Throwing)"));
}

#[test]
fn several_triggers_are_multiple_and_parallel_only_on_a_catching_event() {
    let both = [Trigger::Message, Trigger::Signal];
    assert!(event(Position::Start, &both, true, None).makes_again("BpmnTriggerOrResult", "Parallel Multiple"));
    assert!(event(Position::End, &both, true, None).makes_again("BpmnTriggerOrResult", "Multiple"));
    assert!(!event(Position::End, &both, true, None).makes_again("BpmnTriggerOrResult", "Parallel Multiple"));
}

#[test]
fn a_gateway_that_decides_says_how_and_only_the_exclusive_one_its_mark() {
    let exclusive = Holder::Gateway(Gateway::Exclusive);
    assert!(exclusive.makes_again("BpmnGatewayType", "Exclusive") && exclusive.makes_again("BpmnExclusiveType", "Data"));
    assert!(exclusive.makes_again("BpmnMarkerVisible", "true"));
    assert!(!Holder::Gateway(Gateway::Parallel).makes_again("BpmnExclusiveType", "Data"));
    assert!(!Holder::Gateway(Gateway::EventBased).makes_again("BpmnMarkerVisible", "true"));
}

#[test]
fn data_pools_and_connectors_say_their_own_rows() {
    let object = Holder::of_data(&DataKind::Object { is_collection: false, state: "".into(), shared: None });
    assert!(object.makes_again("BpmnState", "x") && !object.makes_again("BpmnDataRole", "Input"));
    assert!(Holder::of_data(&DataKind::Input { is_collection: false, state: "".into() }).makes_again("BpmnDataRole", "Input"));
    assert!(!Holder::of_data(&DataKind::Store { shared: None }).makes_again("BpmnCollection", "true"));
    for row in ["BpmnPoolId", "BpmnPoolName", "BpmnPoolDocumentation", "BPMNPoolLanes", "BPMNLanes", "BpmnMultiInstance"] {
        assert!(Holder::Pool.makes_again(row, "x") && Holder::Lane.makes_again(row, "x"), "{row}");
    }
    assert!(Holder::Flow.makes_again("BpmnConditionType", "None") && Holder::Line.makes_again("BpmnDirection", "One"));
    assert!(Holder::Annotation.makes_again("BpmnText", "x") && Holder::Group.makes_again("BpmnCategoryRef", "x"));
    assert!(Holder::Message { on_a_flow: true }.makes_again("BpmnInitiating", "true"));
    assert!(!Holder::Message { on_a_flow: false }.makes_again("BpmnInitiating", "true"));
}
