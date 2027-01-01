//! The question before a save over a file whose roles a person changed. The row of the element alone says who it has, not the drawing's list of resources, so a role whose
//! resource was taken out of its row is not asked about, and every other that the new file lacks is.

use super::*;

/// A role element that names `resource`. Its `name` says the row it goes into, and any other than the writer's own makes it a technical detail.
fn role(element: &str, name: &str, resource: &str) -> String {
    format!(r#"<{element} name="{name}"><resourceRef>{resource}</resourceRef></{element}>"#)
}

/// A file of the model `Proc` with `resources`, each as its id and its name, and the tasks, each with its roles.
fn worked_with(resources: &[(String, String)], tasks: &[(&str, String)]) -> String {
    let body: String = tasks.iter().map(|(id, roles)| format!(r#"<task id="{id}">{roles}</task>"#)).collect();
    let ids: Vec<&str> = tasks.iter().map(|(id, _)| *id).collect();
    let listed: String = resources.iter().map(|(id, name)| format!(r#"<resource id="{id}" name="{name}"/>"#)).collect();
    once(&model("Proc", r#"name="Proc""#, &body, &ids), "<process ", &format!("{listed}<process "))
}

/// The same with the resources `r1`, a clerk, and `r2`, a boss.
fn worked(tasks: &[(&str, String)]) -> String {
    worked_with(&[("r1", "Clerk"), ("r2", "Boss")].map(|(id, name)| (id.to_owned(), name.to_owned())), tasks)
}

/// Takes the clerk out of the row Responsible of the task `t`.
fn take_out(s: &mut Session) {
    let id = shape_of(doc(s), 1, "t");
    run(s, "bpmn.raci_set", json!({"page": 1, "ids": [id], "remove": {"responsible": ["Clerk"]}}));
}

/// The answer of `command`, which was to ask nothing.
#[track_caller]
fn unasked(s: &mut Session, command: &str, params: &Value) -> Value {
    s.execute(command, params).unwrap_or_else(|refused| panic!("{command} was to ask nothing: {refused:?}"))
}

fn read(path: &str) -> String {
    String::from_utf8(bytes(path)).unwrap()
}

/// `written` with a documentation in the role `element` that names `resource`, as another program may add one, so that the drawing's copy of the role is another.
fn documented(written: &str, element: &str, resource: &str) -> String {
    let start = written.find(&format!("<bpmn:{element} ")).unwrap();
    let at = start + written[start..].find(&format!("<bpmn:resourceRef>{resource}</bpmn:resourceRef>")).unwrap();
    format!("{}<bpmn:documentation>since</bpmn:documentation>{}", &written[..at], &written[at..])
}

/// A check and an export without the technical details count a role as a save does.
#[test]
fn a_role_that_was_taken_out_is_asked_about_by_no_command() {
    let dir = Dir::new();
    let file = worked(&[("t", role("potentialOwner", "team", "r1"))]);
    let (mut s, path) = opened_model(&dir, &file);
    take_out(&mut s);
    let copy = put(&dir, "copy.bpmn", &file);
    unasked(&mut s, "file.check_compatibility", &json!({"path": copy}));
    unasked(&mut s, "file.export", &json!({"path": copy, "details": false}));
    let answer = unasked(&mut s, "file.save_as", &json!({"path": path}));
    assert!(!answer.to_string().contains("bpmn_write_details_left_out"), "{answer}");
    let written = read(&path);
    assert!(!written.contains("potentialOwner") && !written.contains("resourceRef"), "{written}");
}

#[test]
fn of_two_roles_of_a_task_the_one_that_stays_is_written_and_none_is_asked_about() {
    let dir = Dir::new();
    let both = [role("potentialOwner", "team", "r1"), role("humanPerformer", "Consulted", "r2")].concat();
    let (mut s, path) = opened_model(&dir, &worked(&[("t", both)]));
    take_out(&mut s);
    unasked(&mut s, "file.save_as", &json!({"path": path}));
    let written = read(&path);
    assert!(written.contains(r#"<bpmn:humanPerformer name="Consulted">"#) && !written.contains("potentialOwner"), "{written}");
}

#[test]
fn another_task_keeps_its_role_of_the_same_resource() {
    let dir = Dir::new();
    let tasks = [("t", role("potentialOwner", "team", "r1")), ("u", role("potentialOwner", "team", "r1"))];
    let (mut s, path) = opened_model(&dir, &worked(&tasks));
    take_out(&mut s);
    unasked(&mut s, "file.save_as", &json!({"path": path}));
    assert_eq!(read(&path).matches("<bpmn:potentialOwner ").count(), 1);
}

/// The clerk leaves one of two rows. Another program changed the roles of both since, and only the one whose row has the clerk still is asked about.
#[test]
fn of_one_resource_in_two_rows_the_role_that_is_still_said_is_asked_about() {
    let dir = Dir::new();
    let both = [role("potentialOwner", "team", "r1"), role("performer", "Accountable", "r1")].concat();
    let (mut s, path) = opened_model(&dir, &worked(&[("t", both)]));
    let own = dir.path("m.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    run(&mut s, "file.save_as", json!({"path": own}));
    std::fs::write(&path, documented(&documented(&read(&path), "potentialOwner", "r1"), "performer", "r1")).unwrap();
    let mut again = blank_session();
    run(&mut again, "file.open", json!({"path": own}));
    assert_eq!(asked(&mut again, "file.export", json!({"path": path})), ["2 technical details"]);
    take_out(&mut again);
    assert_eq!(asked(&mut again, "file.export", json!({"path": path})), ["1 technical detail"]);
}

/// A row takes 32 names. The role of a 33rd resource never stood in one, so nobody took it out, and the new file lacks it.
#[test]
fn a_role_past_what_a_row_holds_is_asked_about() {
    let resources: Vec<(String, String)> = (1..=33).map(|n| (format!("r{n}"), format!("Name {n}"))).collect();
    let roles: String = resources.iter().map(|(id, _)| role("potentialOwner", "team", id)).collect();
    let dir = Dir::new();
    let (mut s, path) = opened_model(&dir, &worked_with(&resources, &[("t", roles)]));
    // The opening has told of the row too, and the list has its note as another thing.
    assert_eq!(asked(&mut s, "file.save_as", json!({"path": path})), ["1 technical detail", "1 other thing"]);
}
