//! What the names in the data become.

use super::*;

/// The names of the entries of the drawing, once each entry of the file is for one of `names`.
fn keys(model: &str, names: &[&str]) -> (Opened, Vec<String>) {
    let entries: String = names.iter().map(|name| cost(name, 1)).collect();
    let o = open(&with_entries(model, &entries));
    let keys = named(o.doc());
    (o, keys)
}

#[test]
fn an_event_a_flow_and_a_process_have_values_too() {
    let (o, keys) = keys(PROCESS, &["s", "f1", "e", "p"]);
    assert_eq!(keys, [o.key(0, "s"), o.key(0, "f1"), o.key(0, "e"), format!("p{}", o.doc().pages.get(0).unwrap().id)]);
    assert_eq!(o.noted("bpsim_not_carried").0, 0);
}

#[test]
fn a_process_with_a_pool_is_the_frame_of_the_pool() {
    let model = r#"<bpmn:collaboration id="c"><bpmn:participant id="shop" name="Shop" processRef="p"/></bpmn:collaboration><bpmn:process id="p"><bpmn:task id="t"/></bpmn:process>"#;
    let (o, keys) = keys(model, &["p", "shop"]);
    assert_eq!(keys, [o.key(0, "shop")]);
    // The participant is no process, though the frame is its shape.
    assert_eq!(o.noted("bpsim_not_carried"), (1, vec!["shop"]));
}

#[test]
fn a_prefix_of_the_file_before_a_name_is_read_as_the_file_reads_it() {
    let text = with_entries(PROCESS, &format!("{}{}", cost("t:t2", 1), cost("other:t2", 2))).replacen(
        "<bpmn:definitions ",
        r#"<bpmn:definitions xmlns:t="urn:t" "#,
        1,
    );
    let o = open(&text);
    assert_eq!(named(o.doc()), [o.key(0, "t2")]);
    assert_eq!(o.noted("bpsim_not_carried"), (1, vec!["other:t2"]));
}

#[test]
fn data_without_a_prefix_is_read_alike() {
    let inside = r#"<BPSimData xmlns="http://www.bpsim.org/schemas/2.0"><Scenario id="S" name="One"><ElementParameters elementRef="t2"><CostParameters><FixedCost><NumericParameter value="3"/></FixedCost></CostParameters></ElementParameters></Scenario></BPSimData>"#;
    let o = open(&defs(&format!("{PROCESS}{}", related(inside))));
    let entry = cost(&o.key(0, "t2"), 3);
    let whole = format!(
        r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0"><bpsim:Scenario id="S" name="One">{entry}</bpsim:Scenario></bpsim:BPSimData>"#
    );
    assert_eq!(held(o.doc()), expected(&whole));
}

/// The places: any `relationship` whatever its type, `definitions` itself, a process and a collaboration. Of two scenarios with one id the later gets another, and what names it
/// in its own data follows.
#[test]
fn the_scenarios_of_every_place_are_joined_and_each_has_an_id_of_its_own() {
    let one = |id: &str, name: &str| data(&format!(r#"<bpsim:Scenario id="S1" name="{name}"/><bpsim:Scenario id="{id}" inherits="S1"/>"#));
    let extension = |data: &str| format!("<bpmn:extensionElements>{data}</bpmn:extensionElements>");
    let model = format!(
        r#"{}<bpmn:collaboration id="c">{}<bpmn:participant id="shop" processRef="p"/></bpmn:collaboration><bpmn:process id="p">{}<bpmn:task id="t"/></bpmn:process>{}"#,
        extension(&one("A", "Definitions")),
        extension(&one("B", "Collaboration")),
        extension(&one("C", "Process")),
        related(&one("D", "Relationship")).replace(r#"type="BPSimData""#, r#"type="urn:any""#),
    );
    let o = open(&defs(&model));
    let simulation = o.simulation();
    let heads: Vec<(&str, Option<&str>)> = simulation.scenarios().iter().map(|head| (head.id.as_str(), head.inherits.as_deref())).collect();
    assert_eq!(
        heads,
        [
            ("S1", None),
            ("A", Some("S1")),
            ("S1_1", None),
            ("B", Some("S1_1")),
            ("S1_2", None),
            ("C", Some("S1_2")),
            ("S1_3", None),
            ("D", Some("S1_3"))
        ]
    );
    let names: Vec<&str> = simulation.scenarios().iter().step_by(2).map(|head| head.name.as_str()).collect();
    assert_eq!(names, ["Definitions", "Collaboration", "Process", "Relationship"]);
    assert_eq!(o.noted("bpsim_scenarios_read").0, 8);
}
