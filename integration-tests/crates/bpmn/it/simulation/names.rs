//! What a name in the data stands for in the file.

use diacraft_bpmn::Named;

use super::*;

/// The meaning of `name` in a file whose data names it.
fn named(name: &str) -> Option<Named> {
    let drawing = read(&with_data(&data("S", &entry(name))));
    assert!(drawing.simulation.names.len() <= 1);
    drawing.simulation.names.get(name.trim()).copied()
}

#[test]
fn a_name_is_what_has_that_id_in_the_file() {
    assert_eq!(named("a"), Some(Named::Node(0)));
    assert_eq!(named("b"), Some(Named::Node(1)));
    assert_eq!(named("f"), Some(Named::Flow(0)));
    assert_eq!(named("p"), Some(Named::Process(0)));
    assert_eq!(named("c"), Some(Named::Resource(0)));
    assert_eq!(named("perf"), Some(Named::Role { number: 0, node: 0, resource: Some(0) }));
    // A lane has no values, and nothing has the last two.
    for name in ["lane", "nowhere", ""] {
        assert_eq!(named(name), None, "{name}");
    }
}

/// A prefix that stands for the file's own namespace names its element, and any other names another file's.
#[test]
fn a_prefix_names_the_file_that_holds_the_element() {
    assert_eq!(named("t:a"), Some(Named::Node(0)));
    assert_eq!(named(" t:a "), Some(Named::Node(0)));
    assert_eq!(named("other:a"), None);
    assert_eq!(named("undeclared:a"), None);
    let inner = format!(r#"<sim:BPSimData><sim:Scenario id="S" xmlns:own="urn:t">{}</sim:Scenario></sim:BPSimData>"#, entry("own:b"));
    assert_eq!(read(&with_data(&inner)).simulation.names.get("own:b"), Some(&Named::Node(1)));
}

/// The numbers are those of what the pages show, on each page that shows it.
#[test]
fn the_numbers_are_those_of_the_pages() {
    let diagram = |id: &str| {
        format!(
            r#"<d:BPMNDiagram xmlns:d="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:c="http://www.omg.org/spec/DD/20100524/DC" xmlns:i="http://www.omg.org/spec/DD/20100524/DI" id="D{id}"><d:BPMNPlane id="P{id}" bpmnElement="p"><d:BPMNShape id="s{id}" bpmnElement="a"><c:Bounds x="0" y="0" width="90" height="50"/></d:BPMNShape><d:BPMNShape id="u{id}" bpmnElement="b"><c:Bounds x="200" y="0" width="90" height="50"/></d:BPMNShape><d:BPMNEdge id="e{id}" bpmnElement="f"><i:waypoint x="90" y="25"/><i:waypoint x="200" y="25"/></d:BPMNEdge></d:BPMNPlane></d:BPMNDiagram>"#
        )
    };
    let drawing = read(&file(&format!("{PROCESS}{}{}", diagram("1"), diagram("2"))));
    assert_eq!(drawing.pages.len(), 2);
    for page in &drawing.pages {
        assert_eq!(page.nodes.iter().map(|node| node.number).collect::<Vec<_>>(), [0, 1]);
        assert_eq!(page.links.iter().map(|link| link.number).collect::<Vec<_>>(), [Some(0)]);
        assert_eq!(page.process, Some(0));
    }
    // In a pool the process is the pool's.
    let drawing = read(&file(PROCESS));
    assert_eq!(drawing.pages[0].pools.iter().map(|pool| pool.number).collect::<Vec<_>>(), [Some(0)]);
}

/// The resources are named by their ids, in the order of the drawing's, when there is data that may name them.
#[test]
fn the_ids_of_the_resources_come_with_the_data() {
    let more = r#"<resource id="f" name="Finance"/><resource name="Nobody"/>"#;
    let drawing = read(&file(&format!("{PROCESS}{more}{}", relationship("x", &data("S", "")))));
    let ids: Vec<&str> = drawing.simulation.resources.iter().map(AsRef::as_ref).collect();
    assert_eq!(ids, ["c", "f", ""]);
    assert_eq!(drawing.resources.len(), 3);
}

/// A role without a resource of the file is a role all the same.
#[test]
fn a_role_may_name_no_resource() {
    let process = r#"<process id="p"><task id="a"><performer id="one"/><resourceRole id="two" name="Simulation"><resourceRef>gone</resourceRef></resourceRole></task></process>"#;
    let entries = format!("{}{}", entry("one"), entry("two"));
    let drawing = read(&file(&format!("{process}{}", relationship("x", &data("S", &entries)))));
    for (number, name) in ["one", "two"].into_iter().enumerate() {
        assert_eq!(drawing.simulation.names.get(name), Some(&Named::Role { number, node: 0, resource: None }), "{name}");
    }
}
