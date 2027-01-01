//! Who does a task: the rows say who, and the role elements of the opened file say it again as they were.

use diacraft_container::xml::{El, parse};

use super::after_edits::changed;
use super::*;

/// The role `o1` of V12, which the row Responsible says.
const TEAM: &str = r#"<bpmn:potentialOwner id="o1" name="team"><bpmn:resourceRef>r1</bpmn:resourceRef></bpmn:potentialOwner>"#;

/// The role that no row can say, and the one that DiaCraft would write by itself.
const GROUP: &str = "<bpmn:potentialOwner><bpmn:resourceAssignmentExpression><bpmn:formalExpression>group(1)</bpmn:formalExpression></bpmn:resourceAssignmentExpression></bpmn:potentialOwner>";
const CONSULTED: &str = r#"<bpmn:resourceRole name="Consulted"><bpmn:resourceRef>r2</bpmn:resourceRef></bpmn:resourceRole>"#;

/// A file of the user task `T` with `roles`, and the resources `r1`, a clerk who has `parameters`, and `r2`, a boss.
fn worked(roles: &str, parameters: &str) -> String {
    let inside = format!(
        concat!(
            r#"<bpmn:resource id="r1" name="Clerk">{}</bpmn:resource><bpmn:resource id="r2" name="Boss"/>"#,
            r#"<bpmn:process id="p"><bpmn:userTask id="T" name="Check">{}</bpmn:userTask></bpmn:process>"#
        ),
        parameters, roles
    );
    composed(&inside, "p", &[("T", 200, 100, 100, 80)], &[])
}

/// The file.
fn v12() -> String {
    worked(&[TEAM, GROUP, CONSULTED].concat(), "")
}

/// The roles of `T` in `file`, each as its element, its name and the name of its resource.
fn roles(file: &str) -> Vec<String> {
    let root = parse(file.as_bytes()).unwrap();
    let task = root.elements().filter(|el| el.is("process")).flat_map(El::elements).find(|el| el.attr("id") == Some("T")).unwrap();
    let resource = |id: String| {
        let found = root.elements().find(|el| el.is("resource") && el.attr("id") == Some(&id));
        found.and_then(|el| el.attr("name")).unwrap_or_else(|| panic!("no resource {id} in {file}")).to_owned()
    };
    let is_role = |el: &&El| ["performer", "humanPerformer", "potentialOwner", "resourceRole"].contains(&el.local());
    let said = |el: &El| {
        let who = el.elements().find(|child| child.is("resourceRef")).map_or_else(|| "-".to_owned(), |named| resource(named.text()));
        format!("{} {} {who}", el.local(), el.attr("name").unwrap_or("-"))
    };
    task.elements().filter(is_role).map(said).collect()
}

/// Gives or takes the resources of the roles of `T`.
fn give(doc: &Document, how: &str, role: &str, name: &str) -> (&'static str, Json) {
    ("bpmn.raci_set", json!({"page": 1, "ids": [shape_of(doc, 1, "T")], how: {role: [name]}}))
}

#[test]
fn v12_the_rows_say_who_and_each_role_is_back_as_the_file_had_it() {
    let dir = Dir::new();
    let (mut s, told) = open(&dir, &v12());
    assert_eq!(noted(&told, "imported", "bpmn_details_left_out"), None);
    let task = shape_of(doc(&s), 1, "T");
    let who = run(&mut s, "bpmn.raci", json!({"page": 1, "ids": [task]}))["activities"][0].clone();
    assert_eq!((&who["responsible"], &who["consulted"]), (&json!(["Clerk"]), &json!(["Boss"])), "{who}");
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert_eq!(roles(&file), ["potentialOwner team Clerk", "resourceRole Consulted Boss", "potentialOwner - -"]);
    let task = flat(part(&file, "T"));
    assert!(task.contains(TEAM) && task.contains(GROUP), "{task}");
    assert_eq!(left(&answer), None);

    let other = Dir::new();
    let (mut again, _) = open(&other, &file);
    assert_eq!(save(&mut again, &other, "out.bpmn").0, file);
}

#[test]
fn v12_who_is_taken_out_of_the_row_has_no_role_and_who_is_added_gets_one() {
    let (file, answer) = changed(&v12(), |doc| vec![give(doc, "remove", "responsible", "Clerk")]);
    assert_eq!(roles(&file), ["resourceRole Consulted Boss", "potentialOwner - -"]);
    assert_eq!(left(&answer), None);

    let (file, answer) = changed(&v12(), |doc| vec![give(doc, "add", "responsible", "Boss")]);
    assert_eq!(roles(&file), ["potentialOwner team Clerk", "performer Responsible Boss", "resourceRole Consulted Boss", "potentialOwner - -"]);
    assert_eq!(left(&answer), None);
}

/// A person who takes a name out of a row knows what goes, and a save over the opened file does not ask about the role that said it.
#[test]
fn v12_who_is_taken_out_of_the_row_is_not_asked_about_before_a_save() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &v12());
    let (command, params) = give(doc(&s), "remove", "responsible", "Clerk");
    run(&mut s, command, params);
    let (file, _) = save(&mut s, &dir, "m.bpmn");
    assert_eq!(roles(&file), ["resourceRole Consulted Boss", "potentialOwner - -"]);
}

/// The role names the resource and not the word, so another name for the resource changes nothing in it.
#[test]
fn a_resource_that_gets_another_name_keeps_its_role() {
    let (file, answer) = changed(&v12(), |_| vec![("bpmn.resource_set", json!({"resource": 1, "name": "Case Clerk"}))]);
    assert_eq!(roles(&file), ["potentialOwner team Case Clerk", "resourceRole Consulted Boss", "potentialOwner - -"]);
    assert!(flat(part(&file, "T")).contains(TEAM), "{file}");
    assert_eq!(left(&answer), None);
}

#[test]
fn a_role_keeps_its_name_and_what_it_asks_of_its_resource() {
    let asks = r#"<bpmn:resourceParameterBinding parameterRef="Region"><bpmn:formalExpression>north</bpmn:formalExpression></bpmn:resourceParameterBinding></bpmn:potentialOwner>"#;
    let owner = TEAM.replace("</bpmn:potentialOwner>", asks);
    let parameter = r#"<bpmn:resourceParameter id="Region" name="region"/>"#;
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &worked(&owner, parameter));
    let (file, answer) = save(&mut s, &dir, "out.bpmn");
    assert!(flat(part(&file, "T")).contains(&owner), "{file}");
    assert!(flat(part(&file, "r1")).contains(parameter), "{file}");
    assert_eq!(left(&answer), None);
}

/// Two kinds of role may name one resource, and the row has the name once.
#[test]
fn a_performer_and_a_human_performer_for_one_resource_are_both_back() {
    let two = concat!(
        r#"<bpmn:performer id="a" name="worker"><bpmn:resourceRef>r1</bpmn:resourceRef></bpmn:performer>"#,
        r#"<bpmn:humanPerformer id="b"><bpmn:resourceRef>r1</bpmn:resourceRef></bpmn:humanPerformer>"#
    );
    let file = worked(two, "");
    let (saved, answer) = changed(&file, |_| Vec::new());
    assert_eq!(roles(&saved), ["performer worker Clerk", "humanPerformer - Clerk"]);
    assert_eq!(left(&answer), None);
    let (saved, answer) = changed(&file, |doc| vec![give(doc, "remove", "responsible", "Clerk")]);
    assert_eq!(roles(&saved), [""; 0]);
    assert_eq!(left(&answer), None);
}

/// An expression may be a secret, and so may the name of a role.
#[test]
fn no_answer_holds_what_a_role_says() {
    let dir = Dir::new();
    let (mut s, told) = open(&dir, &v12().replace("group(1)", SECRET).replace("team", SECRET));
    let (file, whole) = save(&mut s, &dir, "whole.bpmn");
    assert_eq!(file.matches(SECRET).count(), 2, "{file}");
    let task = shape_of(doc(&s), 1, "T");
    run(&mut s, "bpmn.raci_set", json!({"page": 1, "ids": [task], "responsible": []}));
    let (file, less) = save(&mut s, &dir, "less.bpmn");
    assert_eq!(file.matches(SECRET).count(), 1, "{file}");
    for answer in [told, whole, less] {
        assert!(!answer.to_string().contains(SECRET), "{answer}");
    }
}
