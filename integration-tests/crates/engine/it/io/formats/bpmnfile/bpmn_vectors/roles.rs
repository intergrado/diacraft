//! The resources, roles, categories and process properties of a BPMN file in the drawing (item 6).

use diacraft_doc::{CellAddr, Lookup, RowKey, SheetRef};

use super::*;

const ROWS: [&str; 4] = ["BpmnResponsible", "BpmnAccountable", "BpmnConsulted", "BpmnInformed"];

/// The model `resources` and the process `p` with `body`.
fn with_resources(resources: &str, body: &str) -> String {
    defs(&format!(r#"{resources}<bpmn:process id="p">{body}</bpmn:process>"#))
}

fn resource(id: &str, name: &str) -> String {
    format!(r#"<bpmn:resource id="{id}" name="{name}"/>"#)
}

/// A role of the element `tag` named `name` that names the resource `reference`.
fn role(tag: &str, name: &str, reference: &str) -> String {
    format!(r#"<bpmn:{tag} name="{name}"><bpmn:resourceRef>{reference}</bpmn:resourceRef></bpmn:{tag}>"#)
}

fn list(o: &Opened, row: &str) -> String {
    value_of(o.doc(), &SheetRef::Document, &user_row(row))
}

fn has_rows(o: &Opened, of: &str) -> bool {
    matches!(o.shape(o.of(of)).sheet.lookup(&CellAddr::in_row("Property", None, RowKey::name(ROWS[0]), "Value")), Lookup::Found(_))
}

/// The way in: the roles of an activity and the list of the drawing.
#[test]
fn v21_the_resources_make_the_list_and_the_roles_the_four_rows_of_an_activity() {
    let resources = [
        resource("resource_1", "Clerk"),
        r#"<bpmn:resource id="resource_3" name="Printer" diacraft:kind="Entity"/>"#.to_owned(),
        resource("resource_other_1", "Boss"),
    ]
    .concat();
    let task = [
        r#"<bpmn:task id="t" name="Check">"#,
        &role("performer", "Responsible", "resource_1"),
        &role("performer", "Responsible", "resource_1"),
        &role("resourceRole", "Informed", "resource_3"),
        &role("resourceRole", "Informed", "resource_other_1"),
        &role("resourceRole", "Simulation", "resource_3"),
        "</bpmn:task>",
    ]
    .concat();
    let o = open(&with_resources(&resources, &task));
    assert_eq!(o.rows("t", ROWS), ["Clerk", "", "", "Printer;Boss"]);
    assert_eq!(list(&o, "BpmnResources"), "Clerk;Printer;Boss");
    assert_eq!([list(&o, "BpmnResource_1"), list(&o, "BpmnResource_1_Kind")], ["Clerk", "Role"]);
    assert_eq!([list(&o, "BpmnResource_3"), list(&o, "BpmnResource_3_Kind")], ["Printer", "Entity"], "a resource keeps the number that its id says");
    assert_eq!(
        [list(&o, "BpmnResource_2"), list(&o, "BpmnResource_4"), list(&o, "BpmnResourceNext")],
        ["", "", "4"],
        "and a name that had none has none"
    );
    let id = o.of("t");
    let cell = |name: &str| o.cell(id, &CellAddr::in_row("Property", None, RowKey::name("BpmnResponsible"), name));
    assert_eq!([cell("Label"), cell("Type"), cell("Format")], ["Responsible", "4", "Clerk;Printer;Boss"]);
    o.assert_noted("bpmn_reference_unresolved", 0, &[]);
}

/// Item 6: the numbers that the ids of a file say are kept, and each other resource gets the lowest that no id says.
#[test]
fn a_resource_without_a_number_in_its_id_gets_one_that_no_id_says() {
    let resources = [("clerk", "Clerk"), ("resource_2", "Printer"), ("resource_02", "Scale"), ("resource_1000001", "Van"), ("resource_1", "Till")];
    let given: String = resources.into_iter().map(|(id, name)| resource(id, name)).collect();
    let o = open(&with_resources(&given, r#"<bpmn:task id="t"/>"#));
    assert_eq!(list(&o, "BpmnResources"), "Clerk;Printer;Scale;Van;Till");
    let numbered: Vec<String> = (1..=6).map(|number| list(&o, &format!("BpmnResource_{number}"))).collect();
    assert_eq!(numbered, ["Till", "Printer", "Clerk", "Scale", "Van", ""]);
    assert_eq!(list(&o, "BpmnResourceNext"), "6");
}

#[test]
fn two_performers_and_two_resource_roles_go_into_their_rows() {
    let resources = [resource("a", "Ann"), resource("b", "Bo"), resource("c", "Cy"), resource("d", "Di")].concat();
    let task = [
        r#"<bpmn:subProcess id="t">"#,
        &role("humanPerformer", "Anyone", "a"),
        &role("potentialOwner", "", "b"),
        &role("resourceRole", "Accountable", "c"),
        &role("resourceRole", "Consulted", "d"),
        "</bpmn:subProcess>",
    ]
    .concat();
    let o = open(&with_resources(&resources, &task));
    assert_eq!(o.rows("t", ROWS), ["Ann;Bo", "Cy", "Di", ""]);
}

#[test]
fn a_role_without_a_resource_makes_no_row_and_one_that_names_none_is_told() {
    let body = format!(
        r#"<bpmn:task id="t"><bpmn:performer name="Clerk"/><bpmn:resourceRole><bpmn:resourceAssignmentExpression/></bpmn:resourceRole></bpmn:task><bpmn:task id="u">{}</bpmn:task>"#,
        role("performer", "", "gone")
    );
    let o = open(&with_resources("", &body));
    assert!(!has_rows(&o, "t") && !has_rows(&o, "u"));
    o.assert_noted("bpmn_reference_unresolved", 1, &["u: resourceRef"]);
    assert_eq!(list(&o, "BpmnResources"), "");
}

#[test]
fn two_resources_of_one_name_are_one_and_the_list_holds_two_hundred_and_fifty_six() {
    let same = [resource("a", "Clerk"), resource("b", " clerk "), resource("c", "A;B")].concat();
    let body = format!(r#"<bpmn:task id="t">{}{}{}</bpmn:task>"#, role("performer", "", "a"), role("performer", "", "b"), role("performer", "", "c"));
    let o = open(&with_resources(&same, &body));
    assert_eq!(o.rows("t", ["BpmnResponsible"]), ["Clerk;A,B"]);
    assert_eq!(list(&o, "BpmnResources"), "Clerk;A,B");
    let many: String = (1..=257).map(|at| resource(&format!("r{at}"), &format!("R{at}"))).collect();
    let body = format!(r#"<bpmn:task id="t">{}{}</bpmn:task>"#, role("performer", "", "r256"), role("performer", "", "r257"));
    let o = open(&with_resources(&many, &body));
    assert_eq!(o.rows("t", ["BpmnResponsible"]), ["R256"]);
    assert_eq!([list(&o, "BpmnResource_256"), list(&o, "BpmnResource_257"), list(&o, "BpmnResourceNext")], ["R256", "", "257"]);
    o.assert_noted("bpmn_not_carried", 1, &["resource R257"]);
}

#[test]
fn the_categories_of_a_step_and_a_flow_are_their_row() {
    let categories = r#"<bpmn:category id="c" name="Area"><bpmn:categoryValue id="one" value="Sales"/><bpmn:categoryValue id="same" value="Sales"/></bpmn:category><bpmn:category id="d"><bpmn:categoryValue id="two" value="Red"/></bpmn:category>"#;
    let body = r#"<bpmn:task id="a"><bpmn:categoryValueRef>one</bpmn:categoryValueRef><bpmn:categoryValueRef>same</bpmn:categoryValueRef><bpmn:categoryValueRef>two</bpmn:categoryValueRef></bpmn:task>
        <bpmn:task id="b"><bpmn:categoryValueRef>none</bpmn:categoryValueRef></bpmn:task><bpmn:sequenceFlow id="f" sourceRef="a" targetRef="b"><bpmn:categoryValueRef>two</bpmn:categoryValueRef></bpmn:sequenceFlow>"#;
    let o = open(&defs(&format!(r#"{categories}<bpmn:process id="p">{body}</bpmn:process>"#)));
    let held = ["a", "b", "f"].map(|of| o.rows(of, ["BpmnCategories"]));
    assert_eq!(held, [["Area.Sales; Red"], [""], ["Red"]]);
    o.assert_noted("bpmn_reference_unresolved", 1, &["b: categoryValueRef"]);
    assert!(!o.classes().contains(&"bpmn_not_carried".to_owned()), "{:?}", o.classes());
}

/// The model of one pool `pw` with the process `p` of two lanes, and a diagram whose plane names `plane`.
fn pooled(plane: &str) -> String {
    let model = r#"<bpmn:collaboration id="c"><bpmn:documentation>The whole</bpmn:documentation><bpmn:participant id="pw" name="Shop" processRef="p"/></bpmn:collaboration>
        <bpmn:process id="p" name="Orders" processType="Public"><bpmn:documentation>How orders go</bpmn:documentation><bpmn:laneSet><bpmn:lane id="one"/><bpmn:lane id="two"/></bpmn:laneSet></bpmn:process>"#;
    let shapes = [shape("pw", [0.0, 0.0, 600.0, 300.0]), shape("one", [30.0, 0.0, 570.0, 150.0]), shape("two", [30.0, 150.0, 570.0, 150.0])].concat();
    defs(&format!("{model}{}", diagram_of(plane, "", &shapes)))
}

fn page_description(o: &Opened) -> String {
    o.page_cell(1, &CellAddr::in_row("Property", None, RowKey::name("BpmnDocumentation"), "Value"))
}

#[test]
fn the_name_type_and_lanes_of_a_process_are_rows_of_the_frame() {
    let o = open(&pooled("c"));
    assert_eq!(o.rows("pw", ["BpmnProcessRef_Name", "BpmnProcessRef_ProcessType", "BPMNLanes"]), ["Orders", "Abstract", "2"]);
    assert_eq!(page_description(&o), "The whole");
    // The notes of the process stand on no shape and no page, so they are a technical detail.
    o.assert_noted("bpmn_not_carried", 0, &[]);
}

#[test]
fn the_notes_of_what_the_plane_names_are_the_description_of_the_page() {
    let o = open(&pooled("p"));
    assert_eq!(page_description(&o), "How orders go");
    // Those of the collaboration are a technical detail.
    o.assert_noted("bpmn_not_carried", 0, &[]);
    let body = r#"<bpmn:subProcess id="s"><bpmn:task id="t"/></bpmn:subProcess>"#;
    let diagram = format!(
        r#"<bpmndi:BPMNDiagram documentation="Inside"><bpmndi:BPMNPlane bpmnElement="s">{}</bpmndi:BPMNPlane></bpmndi:BPMNDiagram>"#,
        shape("t", [0.0, 0.0, 100.0, 80.0])
    );
    let o = open(&process(body).replace("</bpmn:definitions>", &format!("{diagram}</bpmn:definitions>")));
    assert_eq!(page_description(&o), "Inside");
}

#[test]
fn a_file_with_none_of_this_has_no_list_no_rows_of_roles_and_no_description() {
    let o = open(&defs(V1));
    assert_eq!([list(&o, "BpmnResources"), list(&o, "BpmnResourceNext"), page_description(&o)], ["", "", ""]);
    assert!(!has_rows(&o, "t"));
}
