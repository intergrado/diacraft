//! The resources, the roles, the categories and what a process says of itself, as the reader gives them (item 6).

use diacraft_bpmn::model::{Role, RoleKind};
use diacraft_bpmn::notes::class;

use super::{diagram, file, link, node, noted, only, process, read, shape};

fn role(tag: &str, name: &str, reference: &str) -> String {
    format!(r#"<{tag} name="{name}"><resourceRef>{reference}</resourceRef></{tag}>"#)
}

#[test]
fn the_resources_are_read_and_the_roles_go_by_their_names() {
    let resources = r#"<resource id="a" name="Ann"/><resource id="b" name="Printer" y:kind="Entity"/>"#;
    let task = [
        r#"<task id="t">"#,
        &role("performer", "Anyone", "a"),
        &role("resourceRole", "Accountable", "b"),
        &role("resourceRole", "Consulted", "a"),
        &role("resourceRole", "Informed", "b"),
        &role("resourceRole", "Simulation", "b"),
        "</task>",
    ]
    .concat();
    let drawing = read(&file(&format!(r#"{resources}<process id="p">{task}</process>"#)));
    let listed: Vec<_> = drawing.resources.iter().map(|one| (one.name.as_ref(), one.is_entity)).collect();
    assert_eq!(listed, [("Ann", false), ("Printer", true)]);
    let role = |kind, resource| Role { kind, resource };
    let kinds = [RoleKind::Responsible, RoleKind::Accountable, RoleKind::Consulted, RoleKind::Informed];
    assert_eq!(node(&drawing, "t").roles, [role(kinds[0], 0), role(kinds[1], 1), role(kinds[2], 0), role(kinds[3], 1)]);
    // The name `Anyone` has no row, so the role is a detail, and with it the id by which it names Ann.
    assert_eq!((drawing.passed_over, noted(&drawing, class::DETAILS_KEPT).0), (0, 2));
}

/// A role that names no resource is a detail of its task, unless it says nothing or lacks what the schema asks for.
#[test]
fn a_role_that_names_nothing_is_told_and_one_that_names_no_resource_is_passed_over() {
    let body = format!(
        r#"<task id="t">{}<performer name="Clerk"/><resourceRole><resourceAssignmentExpression/></resourceRole><performer/></task>"#,
        role("performer", "", "gone")
    );
    let drawing = read(&process(&body));
    assert_eq!(noted(&drawing, class::REFERENCE_UNRESOLVED), (1, vec!["t: resourceRef"]));
    assert_eq!((node(&drawing, "t").roles.len(), drawing.passed_over), (0, 0));
    assert_eq!(noted(&drawing, class::DETAILS_LEFT_OUT), (2, vec!["t: resourceRef", "t: resourceRole"]));
    assert_eq!(noted(&drawing, class::DETAILS_KEPT).0, 2, "that of the clerk, and what is left of the first");
}

#[test]
fn the_categories_of_steps_and_sequence_flows_are_joined_once_each() {
    let categories = r#"<category id="c" name="Area"><categoryValue id="one" value="Sales"/><categoryValue id="same" value="Sales"/></category><category id="d"><categoryValue id="two" value="Red"/></category>"#;
    let body = r#"<task id="a"><categoryValueRef>one</categoryValueRef><categoryValueRef>same</categoryValueRef><categoryValueRef>two</categoryValueRef></task><task id="b"><categoryValueRef>none</categoryValueRef></task><sequenceFlow id="f" sourceRef="a" targetRef="b"><categoryValueRef>two</categoryValueRef></sequenceFlow>"#;
    let drawing = read(&file(&format!(r#"{categories}<process id="p">{body}</process>"#)));
    assert_eq!(node(&drawing, "a").categories.as_ref(), "Area.Sales; Red");
    assert_eq!(node(&drawing, "b").categories.as_ref(), "");
    assert_eq!(link(&drawing, "f").categories.as_ref(), "Red");
    assert_eq!(noted(&drawing, class::REFERENCE_UNRESOLVED), (1, vec!["b: categoryValueRef"]));
    assert_eq!(noted(&drawing, class::NOT_CARRIED), (0, Vec::new()));
}

#[test]
fn a_pool_has_the_name_and_the_type_of_its_process_and_the_page_the_notes_of_its_plane() {
    let model = r#"<collaboration id="c"><documentation>The whole</documentation><participant id="w" name="Shop" processRef="p"/></collaboration>
        <process id="p" name="Orders" processType="Public"><documentation>How</documentation><task id="t"/></process>"#;
    let shapes = shape("w", (0.0, 0.0, 600.0, 300.0));
    let drawing = read(&file(&format!("{model}{}", diagram("c", "", &shapes))));
    let page = only(&drawing);
    assert_eq!(page.documentation.as_ref(), "The whole");
    assert_eq!((page.pools[0].process_name.as_ref(), page.pools[0].is_public), ("Orders", Some(true)));
    assert_eq!(drawing.passed_over, 0, "the type and the notes are both kept");
}

#[test]
fn a_process_type_that_no_pool_takes_is_a_detail() {
    let drawing = read(&process(r#"<task id="t"/>"#).replace(r#"<process id="p">"#, r#"<process id="p" processType="Private">"#));
    assert_eq!((drawing.passed_over, noted(&drawing, class::DETAILS_KEPT).0), (0, 1));
}

#[test]
fn an_activity_holds_each_resource_once_in_a_role_and_thirty_two_at_the_most() {
    let resources: String = (0..40).map(|at| format!(r#"<resource id="r{at}" name="R{at}"/>"#)).collect();
    let roles: String = (0..40).chain(0..40).map(|at| role("performer", "", &format!("r{at}"))).collect();
    let drawing = read(&file(&format!(r#"{resources}<process id="p"><task id="t">{roles}</task></process>"#)));
    let held: Vec<usize> = node(&drawing, "t").roles.iter().map(|role| role.resource).collect();
    assert_eq!(held, (0..32).collect::<Vec<_>>());
    assert_eq!(noted(&drawing, class::NOT_CARRIED), (1, vec!["t: resourceRef"]));
}
