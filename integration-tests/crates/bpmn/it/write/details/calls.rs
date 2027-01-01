//! The global tasks that several activities call: one element that all of them name, with what the first of them holds of it.

use super::super::model::Called;
use super::*;

/// What a file says of a global task that no activity has a row for.
const CALLED: &str = r#"<details id="G" name="Check"><bpmn:ioSpecification id="Io"><bpmn:dataInput id="In"/><bpmn:inputSet><bpmn:dataInputRefs>In</bpmn:dataInputRefs></bpmn:inputSet><bpmn:outputSet/></bpmn:ioSpecification></details>"#;

/// An activity that calls a global task of the type `task`, of which it holds `text`.
fn call(shape: u32, task: Task, text: &str) -> Node {
    with(node(shape, "Sign", make::activity(Work::Call(Called::GlobalTask(task)))), Of::Behind, text, &[])
}

/// What each call of `file` names, the global tasks of the file by their names and ids, and what is told.
fn called(file: &File) -> (Vec<String>, Vec<(String, String)>, Details) {
    let (text, told) = kept(file);
    let root = parse(text.as_bytes()).unwrap();
    let calls = all(&root, "bpmn:callActivity").iter().map(|call| call.attr("calledElement").unwrap().to_owned()).collect();
    let tasks = root.elements().filter(|el| el.local().starts_with("global"));
    (calls, tasks.map(|el| (el.local().to_owned(), el.attr("id").unwrap().to_owned())).collect(), told)
}

fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter().map(|(name, id)| ((*name).to_owned(), (*id).to_owned())).collect()
}

#[test]
fn calls_that_hold_one_id_share_one_global_task_with_all_in_it() {
    let file = nodes(vec![call(2, Task::Plain, CALLED), call(1, Task::Plain, CALLED), call(3, Task::Plain, CALLED)]);
    let (calls, tasks, told) = called(&file);
    assert_eq!((calls, tasks), (vec!["G".to_owned(); 3], pairs(&[("globalTask", "G")])));
    assert_eq!(told, Details { written: 3, left_out: Vec::new() });
    let root = root(&file);
    let task = by_id(&root, "G");
    assert_eq!((task.attr("name"), all(task, "bpmn:dataInputRefs")[0].text()), (Some("Check"), "In".to_owned()));
}

#[test]
fn a_call_of_another_type_of_task_has_a_global_task_of_its_own() {
    let plain = || call(1, Task::Plain, CALLED);
    let other = node(2, "Sign", make::activity(Work::Call(Called::GlobalTask(Task::Script))));
    let (calls, tasks, told) = called(&nodes(vec![plain(), other]));
    assert_eq!(calls, ["G", "activity_1_2_called"]);
    assert_eq!(tasks, pairs(&[("globalTask", "G"), ("globalScriptTask", "activity_1_2_called")]));
    assert_eq!(told.left_out, []);
    // One of the same id, as after a change of the type alone, is another element with another id.
    let (calls, tasks, _) = called(&nodes(vec![plain(), call(2, Task::User, r#"<details id="G"/>"#)]));
    assert_eq!((calls, tasks), (vec!["G".to_owned(), "G_1".to_owned()], pairs(&[("globalTask", "G"), ("globalUserTask", "G_1")])));
}

#[test]
fn of_two_calls_that_say_different_things_of_one_global_task_the_first_has_it_and_the_other_is_told() {
    let other = r#"<details id="G" name="s3cret"/>"#;
    let (calls, tasks, told) = called(&nodes(vec![call(5, Task::User, other), call(4, Task::User, CALLED)]));
    assert_eq!((calls, tasks), (vec!["G".to_owned(); 2], pairs(&[("globalUserTask", "G")])));
    assert_eq!(told, Details { written: 3, left_out: vec![key(5)] });
}

/// A call that is called as its global task is keeps no name of that, and one with another name does. Both say what the task is called.
#[test]
fn calls_of_two_names_say_the_same_of_one_global_task() {
    let named = |shape: u32, name: &str, text: &str| {
        with(node(shape, name, make::activity(Work::Call(Called::GlobalTask(Task::Plain)))), Of::Behind, text, &[])
    };
    let unnamed = CALLED.replace(r#" name="Check""#, "");
    for steps in [[named(1, "Check", &unnamed), named(2, "Look", CALLED)], [named(1, "Look", CALLED), named(2, "Check", &unnamed)]] {
        let file = nodes(steps.into());
        let (_, tasks, told) = called(&file);
        assert_eq!((tasks, told.left_out), (pairs(&[("globalTask", "G")]), Vec::new()));
        assert_eq!(by_id(&root(&file), "G").attr("name"), Some("Check"));
    }
    // The first call has got another name since, and the task with it.
    let (_, _, told) = called(&nodes(vec![named(1, "Verify", &unnamed), named(2, "Look", CALLED)]));
    assert_eq!(told.left_out, [key(2)]);
}

#[test]
fn calls_that_keep_no_id_have_a_global_task_each() {
    let one = r#"<details name="Check"/>"#;
    let (calls, tasks, told) = called(&nodes(vec![call(1, Task::Plain, one), call(2, Task::Plain, one)]));
    assert_eq!(calls, ["activity_1_1_called", "activity_1_2_called"]);
    assert_eq!((tasks.len(), told), (2, Details { written: 2, left_out: Vec::new() }));
}

/// The work goes by the calls and not by their pairs.
#[test]
fn many_calls_share_one_global_task() {
    let calls = (1..=2_000).map(|shape| call(shape, Task::Plain, CALLED)).collect();
    let (calls, tasks, told) = called(&nodes(calls));
    assert!(calls.iter().all(|call| call == "G"), "{calls:?}");
    assert_eq!((calls.len(), tasks.len(), told.left_out.len()), (2_000, 1, 0));
}
