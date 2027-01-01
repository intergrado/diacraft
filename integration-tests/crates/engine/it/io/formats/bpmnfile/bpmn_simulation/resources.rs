//! The resources of the data and what the activities need.

use diacraft_bpsim::{Need, Needs};
use diacraft_sim::How;

use super::*;

/// The process with the task `t`, in which `roles` stand, after `resources`.
fn model(resources: &str, roles: &str) -> String {
    format!(r#"{resources}<bpmn:process id="p"><bpmn:task id="t" name="Check">{roles}</bpmn:task></bpmn:process>"#)
}

fn resource(id: &str, name: &str) -> String {
    format!(r#"<bpmn:resource id="{id}" name="{name}"/>"#)
}

fn performer(id: &str, resource: &str) -> String {
    format!(r#"<bpmn:performer id="{id}"><bpmn:resourceRef>{resource}</bpmn:resourceRef></bpmn:performer>"#)
}

/// The entry of `of` that asks for `selection`.
fn asks(of: &str, selection: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{of}"><bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="{selection}"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#
    )
}

/// The entry that says how much there is of the resource `of`.
fn quantity(of: &str, quantity: u32) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{of}"><bpsim:ResourceParameters><bpsim:Quantity><bpsim:NumericParameter value="{quantity}"/></bpsim:Quantity></bpsim:ResourceParameters></bpsim:ElementParameters>"#
    )
}

/// The names in the drawing's list, in their order.
fn list(o: &Opened) -> Vec<String> {
    let row = CellAddr::in_row("User", None, RowKey::name("BpmnResources"), "Value");
    let found = Resolver::new(o.doc()).resolve(&SheetRef::Document, &row).and_then(|found| found.value.cell.and_then(|cell| cell.value.clone()));
    found.map(|names| names.text().split(';').map(str::to_owned).collect()).unwrap_or_default()
}

/// The page of the task and its shape there.
fn task(o: &Opened) -> (u32, u32) {
    let key = o.key(0, "t");
    let (page, shape) = key.strip_prefix('p').and_then(|rest| rest.split_once(".s")).unwrap();
    (page.parse().unwrap(), shape.parse().unwrap())
}

/// What the task needs, a list of a resource and a quantity, when it needs all of them.
fn needs(o: &Opened, responsible: &[u32]) -> Vec<(u32, u32)> {
    let needed = o.simulation().needs("base", task(o), responsible);
    assert_eq!(needed.unread, None);
    let Needs { how, of } = needed.needs;
    assert_eq!(how, How::All);
    of.into_iter().map(|Need { resource, quantity }| (resource, quantity)).collect()
}

#[test]
fn v16_a_performer_that_asks_for_another_resource_is_written_as_a_drawing_says_it() {
    let resources = format!("{}{}", resource("c", "Clerk; day"), resource("f", "Finance"));
    let o = open(&with_entries(&model(&resources, &performer("perf", "c")), &asks("perf", "bpsim:getResource('Finance',2)")));
    assert_eq!(list(&o), ["Clerk, day", "Finance"]);
    let key = o.key(0, "t");
    let entries = format!("{}{}", asks(&format!("{key}.r2"), "bpsim:getResource('r2',2)"), asks(&format!("{key}.r1"), "bpsim:getResource('r1',0)"));
    let declared = r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0">"#;
    let whole = format!(r#"{declared}<bpsim:Scenario id="base" name="Base">{entries}</bpsim:Scenario></bpsim:BPSimData>"#);
    assert_eq!(held(o.doc()), expected(&whole));
    assert_eq!(needs(&o, &[1]), [(2, 2)]);
    assert_eq!(o.classes(), ["bpsim_scenarios_read"]);
}

/// A resource is named by its id, else by a name that it alone has.
#[test]
fn a_selection_on_the_activity_itself_says_all_that_it_needs() {
    let resources = [resource("c", "Clerk"), resource("f", "Finance"), resource("Clerk", "Boss")].concat();
    let o = open(&with_entries(&model(&resources, &performer("perf", "c")), &asks("t", "bpsim:getResource('Clerk',4)")));
    assert_eq!(needs(&o, &[1]), [(3, 4)], "the id stands before the name");
}

/// A performer who refers to a resource stands in Responsible, with data and without.
#[test]
fn a_performer_is_responsible_whether_the_file_has_data_or_not() {
    let model = model(&resource("c", "Clerk"), &performer("perf", "c"));
    let row = CellAddr::in_row("Property", None, RowKey::name("BpmnResponsible"), "Value");
    for text in [defs(&model), with_entries(&model, &quantity("c", 3))] {
        let o = open(&text);
        let (page, shape) = task(&o);
        let shape = SheetRef::Shape(o.doc().find_shape(Owner::Page(page), shape).unwrap());
        let found = Resolver::new(o.doc()).resolve(&shape, &row).and_then(|found| found.value.cell.and_then(|cell| cell.value.clone()));
        assert_eq!(found.unwrap().text(), "Clerk", "{text}");
        assert_eq!(list(&o), ["Clerk"]);
    }
}

#[test]
fn two_resources_with_one_name_stay_two_when_the_data_names_them() {
    let twice = format!("{}{}", resource("a", "Clerk"), resource("b", "clerk"));
    let entries = format!("{}{}", quantity("a", 1), quantity("b", 5));
    let o = open(&with_entries(&model(&twice, ""), &entries));
    assert_eq!(list(&o), ["Clerk", "clerk 2"]);
    let simulation = o.simulation();
    let quantity_of = |key: &str| simulation.value("base", key, Name::Quantity).map(|found| found.value);
    assert_eq!([quantity_of("r1"), quantity_of("r2")], [Some(Value::Quantity(1)), Some(Value::Quantity(5))]);
    // Without data that names them they are one, as they are in the drawing's list.
    assert_eq!(list(&open(&defs(&model(&twice, "")))), ["Clerk"]);
}

/// The number after a repeated name never makes the name of another resource of it.
#[test]
fn a_number_after_a_name_passes_over_the_names_of_the_file() {
    let three = [resource("a", "Clerk"), resource("b", "Clerk"), resource("d", "Clerk 2")].concat();
    let entries = [quantity("a", 1), quantity("b", 2), quantity("d", 3)].concat();
    let o = open(&with_entries(&model(&three, ""), &entries));
    assert_eq!(list(&o), ["Clerk", "Clerk 3", "Clerk 2"]);
}

#[test]
fn a_name_that_the_list_cannot_hold_is_mended() {
    let long = "x".repeat(200);
    let resources = [resource("a", &long), resource("b", &long), resource("d", "Clerk; night")].concat();
    let entries = [quantity("a", 1), quantity("b", 2), quantity("d", 3)].concat();
    let o = open(&with_entries(&model(&resources, ""), &entries));
    assert_eq!(list(&o), ["x".repeat(100), format!("{} 2", "x".repeat(98)), "Clerk, night".to_owned()]);
}

#[test]
fn a_resource_without_a_name_and_one_past_the_most_of_the_list_lose_their_values_and_are_told() {
    let nameless = format!(r#"<bpmn:resource id="n"/>{}"#, resource("c", "Clerk"));
    let o = open(&with_entries(&model(&nameless, ""), &format!("{}{}", quantity("n", 1), quantity("c", 2))));
    assert_eq!(named(o.doc()), ["r1"]);
    assert_eq!(o.noted("bpsim_not_carried"), (1, vec!["n"]));
    let many: String = (0..257).map(|at| resource(&format!("c{at}"), &format!("Clerk {at}"))).collect();
    let entries: String = (0..257).map(|at| quantity(&format!("c{at}"), 1)).collect();
    let o = open(&with_entries(&model(&many, ""), &entries));
    assert_eq!((list(&o).len(), named(o.doc()).len()), (256, 256));
    assert_eq!(o.noted("bpsim_not_carried"), (1, vec!["c256"]));
}

#[test]
fn a_mixture_of_all_and_any_is_kept_and_told() {
    let resources = format!("{}{}", resource("c", "Clerk"), resource("f", "Finance"));
    let any = asks("one", "bpsim:orResource([bpsim:getResource('c',1),bpsim:getResource('f',1)])");
    let entries = format!("{any}{}", asks("two", "bpsim:getResource('f',2)"));
    let o = open(&with_entries(&model(&resources, &format!("{}{}", performer("one", "c"), performer("two", "f"))), &entries));
    let key = o.key(0, "t");
    assert_eq!(named(o.doc()), [format!("{key}.r1"), format!("{key}.r2")]);
    assert_eq!(o.noted("bpsim_kept_unread"), (2, vec!["one: Selection", "two: Selection"]));
}

/// An export of what was opened, opened again, needs the same.
#[test]
fn a_model_that_goes_out_and_comes_back_needs_the_same() {
    let resources = format!("{}{}", resource("c", "Clerk"), resource("f", "Finance"));
    let mut o = open(&with_entries(
        &model(&resources, &performer("perf", "c")),
        &format!("{}{}", asks("perf", "bpsim:getResource('f',2)"), quantity("f", 3)),
    ));
    let path = o.dir.path("again.bpmn");
    run(&mut o.s, "file.export", json!({"path": path}));
    let again = open(&std::fs::read_to_string(&path).unwrap());
    assert_eq!((list(&again), needs(&again, &[1])), (list(&o), needs(&o, &[1])));
    assert_eq!(again.simulation().value("base", "r2", Name::Quantity).map(|found| found.value), Some(Value::Quantity(3)));
    assert!(!again.classes().contains(&"bpsim_not_carried") && !again.classes().contains(&"bpsim_refused"), "{}", again.told);
}
