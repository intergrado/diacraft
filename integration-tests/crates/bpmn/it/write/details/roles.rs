//! Who does the work: a name in a row is said once, by the role that said it in the opened file when there is one.

use diacraft_bpmn::write::{Ids, write};

use super::super::model::{Resource, Role, RoleKind};
use super::*;

const CLERK: Key = Key::Resource(1);
const BOSS: Key = Key::Resource(2);

/// A role with an expression, which no row can say.
const GROUP: &str = r#"<bpmn:potentialOwner id="o2"><bpmn:resourceAssignmentExpression><bpmn:formalExpression>group(1)</bpmn:formalExpression></bpmn:resourceAssignmentExpression></bpmn:potentialOwner>"#;

fn role(kind: RoleKind, resource: Key) -> Role {
    Role { kind, resource }
}

fn responsible(resource: Key) -> Role {
    role(RoleKind::Responsible, resource)
}

/// The element of a role `kind` with the attributes `attributes` for the resource that had the id `resource`.
fn kept_role(kind: &str, attributes: &str, resource: &str) -> String {
    format!("<bpmn:{kind} {attributes}><bpmn:resourceRef>{resource}</bpmn:resourceRef></bpmn:{kind}>")
}

/// The role `o1` of V12.
fn team() -> String {
    kept_role("potentialOwner", r#"id="o1" name="team""#, "r1")
}

fn resource(key: Key, name: &str, id: &str) -> Resource {
    let held = held(vec![details(Of::Element, &format!(r#"<details id="{id}"/>"#))], &[]);
    Resource { settings: held, ..make::resource(key, name, false) }
}

/// A file of one user task that keeps `kept` and whose rows give `rows`, with the resources `r1`, a clerk, and `r2`, a boss.
fn worked(kept: &str, rows: Vec<Role>) -> File {
    let mut step = node(1, "Check", make::activity(Work::Task { task: Task::User, script: text("") }));
    step.roles = rows;
    let mut file = nodes(vec![with(step, Of::Element, &format!("<details>{kept}</details>"), &[])]);
    file.resources = vec![resource(CLERK, "Clerk", "r1"), resource(BOSS, "Boss", "r2")];
    file
}

/// The roles in the text of a file, each as its element, its id, its name and what it names.
fn roles(text: &str) -> Vec<String> {
    let root = parse(text.as_bytes()).unwrap();
    let step = all(&root, "bpmn:userTask")[0];
    let is_role = |el: &&El| ["performer", "humanPerformer", "potentialOwner", "resourceRole"].contains(&el.local());
    let said = |el: &El| {
        let named = el.elements().find(|child| child.is("resourceRef")).map_or_else(|| "-".to_owned(), El::text);
        format!("{} {} {} {named}", el.local(), el.attr("id").unwrap_or("-"), el.attr("name").unwrap_or("-"))
    };
    step.elements().filter(is_role).map(said).collect()
}

#[test]
fn each_name_of_a_row_is_said_by_its_kept_role_and_one_with_an_expression_comes_last() {
    let consulted = role(RoleKind::Consulted, BOSS);
    let kept_roles = [GROUP, &team()].concat();
    let own = "resourceRole activity_1_1_consulted_r2 Consulted r2";
    let (text, told) = kept(&worked(&kept_roles, vec![responsible(CLERK), consulted]));
    assert_eq!(roles(&text), ["potentialOwner o1 team r1", own, "potentialOwner o2 - -"]);
    assert_eq!(told, Details { written: 4, left_out: Vec::new() }, "two roles and the ids of two resources");
    assert!(text.contains("group(1)"));

    let (text, told) = kept(&worked(&kept_roles, vec![consulted]));
    assert_eq!(roles(&text), [own, "potentialOwner o2 - -"], "whoever is taken out of a row has no role");
    assert_eq!(told.left_out, [], "and nobody is told");

    let (text, _) = kept(&worked(&kept_roles, vec![responsible(CLERK), responsible(BOSS), consulted]));
    assert_eq!(roles(&text), ["potentialOwner o1 team r1", "performer activity_1_1_responsible_r2 Responsible r2", own, "potentialOwner o2 - -"]);
}

#[test]
fn a_role_says_the_name_of_the_row_that_it_was_read_into_alone() {
    let informed = kept_role("humanPerformer", r#"id="o1" name=" Informed ""#, "r1");
    let (text, _) = kept(&worked(&informed, vec![role(RoleKind::Informed, CLERK)]));
    assert_eq!(roles(&text), ["humanPerformer o1  Informed  r1"]);
    let (text, told) = kept(&worked(&informed, vec![responsible(CLERK)]));
    assert_eq!((roles(&text), told.left_out), (vec!["performer activity_1_1_responsible_r1 Responsible r1".to_owned()], Vec::new()));
}

/// Two roles that name one resource differ in their kind, and the row has the name once.
#[test]
fn two_kept_roles_for_one_name_are_both_there_and_none_is_made() {
    let two = [kept_role("performer", r#"id="p" name="worker""#, "r1"), kept_role("humanPerformer", r#"id="h""#, "r1")].concat();
    let (text, told) = kept(&worked(&two, vec![responsible(CLERK)]));
    assert_eq!(roles(&text), ["performer p worker r1", "humanPerformer h - r1"]);
    assert_eq!(told.left_out, []);
}

#[test]
fn a_role_that_names_what_another_file_has_is_kept_beside_the_rows() {
    let elsewhere = r#"<bpmn:humanPerformer xmlns:o="urn:other" id="h"><bpmn:resourceRef>o:r1</bpmn:resourceRef></bpmn:humanPerformer>"#;
    let (text, told) = kept(&worked(elsewhere, vec![responsible(CLERK)]));
    assert_eq!(roles(&text), ["performer activity_1_1_responsible_r1 Responsible r1", "humanPerformer h - o:r1"]);
    assert_eq!(told.left_out, []);
}

/// What a role asks of its resource comes along, and names the parameter that the resource has.
#[test]
fn a_role_keeps_what_it_asks_of_its_resource() {
    let binding = r#"<bpmn:resourceParameterBinding parameterRef="Region"><bpmn:formalExpression>north</bpmn:formalExpression></bpmn:resourceParameterBinding>"#;
    let owner = format!(r#"<bpmn:potentialOwner id="o1"><bpmn:resourceRef>r1</bpmn:resourceRef>{binding}</bpmn:potentialOwner>"#);
    let mut file = worked(&owner, vec![responsible(CLERK)]);
    let parameter = r#"<details id="r1"><bpmn:resourceParameter id="Region" name="region"/></details>"#;
    file.resources[0].settings = held(vec![details(Of::Element, parameter)], &[]);
    let (text, told) = kept(&file);
    assert_eq!(roles(&text), ["potentialOwner o1 - r1"]);
    assert!(text.contains(binding), "{text}");
    assert_eq!(told.left_out, []);
}

/// The answer to whoever adds the simulation is the id of the element that is in the file.
#[test]
fn the_id_of_a_role_is_that_of_the_kept_one_which_stands_for_it() {
    let file = worked(&team(), vec![responsible(CLERK), responsible(BOSS)]);
    let ids = Ids::of(&file);
    assert_eq!(ids.role(key(1), &responsible(CLERK)), Some("o1"));
    assert_eq!(ids.role(key(1), &responsible(BOSS)), Some("activity_1_1_responsible_r2"));

    // One without an id gets one when the simulation names it, and only then.
    let file = worked(&kept_role("humanPerformer", "", "r1"), vec![responsible(CLERK)]);
    let ids = Ids::of(&file);
    let made = ids.role(key(1), &responsible(CLERK)).unwrap().to_owned();
    assert_eq!(made, "activity_1_1_responsible_r1");
    let last =
        parse(format!(r#"<bpmn:relationship type="BPSimData"><x:e xmlns:x="urn:x" elementRef="{made}"/></bpmn:relationship>"#).as_bytes()).unwrap();
    let written = |last| String::from_utf8(write(&file, &ids, last).unwrap().bytes).unwrap();
    assert_eq!(roles(&written(Some(&last))), [format!("humanPerformer {made} - r1")]);
    assert_eq!(roles(&written(None)), ["humanPerformer - - r1"]);
}

/// A copy has the same rows, and its roles have ids of their own.
#[test]
fn the_roles_of_a_copy_have_new_ids() {
    let mut file = worked(&team(), vec![responsible(CLERK)]);
    let copy = Node {
        common: super::super::model::Common { key: key(2), ..file.pages[0].processes[0].content.nodes[0].common.clone() },
        ..file.pages[0].processes[0].content.nodes[0].clone()
    };
    file.pages[0].processes[0].content.nodes.push(copy);
    file = super::super::drawn(file);
    let ids = Ids::of(&file);
    let of = |shape| ids.role(key(shape), &responsible(CLERK)).unwrap().to_owned();
    assert_eq!((of(1), of(2)), ("o1".to_owned(), "o1_1".to_owned()));
    let (text, told) = kept(&file);
    assert_eq!(all(&parse(text.as_bytes()).unwrap(), "bpmn:potentialOwner").len(), 2);
    assert_eq!(told.left_out, []);
}

/// A resource that is known by the id of another has not its roles.
#[test]
fn a_role_goes_by_the_id_that_the_resource_had() {
    let mut file = worked(&team(), vec![responsible(CLERK)]);
    file.resources[0].name = text("Teller");
    assert_eq!(roles(&kept(&file).0), ["potentialOwner o1 team r1"], "a new name is the same resource");
    file.resources[0].settings = Arc::default();
    let (text, told) = kept(&file);
    assert_eq!(roles(&text), ["performer activity_1_1_responsible_1 Responsible resource_1"]);
    assert_eq!(told.left_out, []);
}

/// Each kept role is looked for once among the rows, whatever their number.
#[test]
fn many_roles_that_name_one_resource_are_all_there() {
    let many: String = (0..2_000).map(|number| kept_role("humanPerformer", &format!(r#"id="h{number}""#), "r1")).collect();
    let (text, told) = kept(&worked(&many, vec![responsible(CLERK)]));
    assert_eq!((roles(&text).len(), told.left_out.len()), (2_000, 0));
}
