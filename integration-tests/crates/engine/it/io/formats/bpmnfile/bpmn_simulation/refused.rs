//! Data that is not taken over: the file opens all the same, and the card says why the scenarios are not there.

use super::*;

/// The drawing of a file with the data `inside`, which is refused as a whole for the reason `why`.
fn refused(inside: &str, why: &str) {
    let o = open(&defs(&format!("{PROCESS}{}", related(inside))));
    assert!(element(o.doc()).is_none(), "{why}");
    assert_eq!(o.classes(), ["bpsim_refused"], "{why}");
    assert_eq!(o.noted("bpsim_refused"), (1, vec![why]));
    assert_eq!(o.doc().pages.get(0).unwrap().shapes.len(), 5, "the drawing is whole");
}

#[test]
fn v18_data_past_a_limit_leaves_the_drawing_without_a_simulation() {
    let scenarios: String = (0..65).map(|at| format!(r#"<bpsim:Scenario id="S{at}"/>"#)).collect();
    refused(&data(&scenarios), "the simulation has more than 64 scenarios");
    refused(
        &data(&format!("{}{}", "<acme:a>".repeat(65), "</acme:a>".repeat(65))),
        "the XML elements of the simulation stand more than 64 levels deep",
    );
    let entries = r#"<bpsim:ElementParameters elementRef="t2"/>"#.repeat(100_001);
    refused(&data(&format!(r#"<bpsim:Scenario id="S">{entries}</bpsim:Scenario>"#)), "the simulation has values for more than 100,000 elements");
}

/// The copies of an entry for the pages that show its element count as entries too.
#[test]
fn entries_that_would_pass_the_limit_on_all_pages_together_are_not_taken_over() {
    let diagrams = format!("{}{}", diagram("p", &["t2"]), diagram("p", &["t2"]));
    let entries = r#"<bpsim:ElementParameters elementRef="t2"/>"#.repeat(60_000);
    let o = open(&with_entries(&format!("{PROCESS}{diagrams}"), &entries));
    assert!(element(o.doc()).is_none());
    assert_eq!(o.noted("bpsim_refused"), (1, vec!["the simulation would be larger than DiaCraft reads"]));
    assert_eq!(o.classes(), ["bpsim_refused"], "nothing is told of what is not there");
}

#[test]
fn of_17_parts_with_one_scenario_each_the_last_is_refused() {
    let parts: String = (0..17).map(|at| related(&data(&format!(r#"<bpsim:Scenario id="S" name="N{at}"/>"#)))).collect();
    let o = open(&defs(&format!("{PROCESS}{parts}")));
    let simulation = o.simulation();
    let ids: Vec<&str> = simulation.scenarios().iter().map(|head| head.id.as_str()).collect();
    assert_eq!((ids.len(), ids.first().copied(), ids.last().copied()), (16, Some("S"), Some("S_15")));
    assert_eq!(o.noted("bpsim_scenarios_read"), (16, vec!["N0", "N1", "N2", "N3", "N4"]));
    assert_eq!(o.noted("bpsim_refused"), (1, vec!["the file has more than 16 parts with simulation data"]));
}

/// One data that is too much does not take the others with it.
#[test]
fn the_data_beside_one_that_is_refused_is_taken_over() {
    let many: String = (0..65).map(|at| format!(r#"<bpsim:Scenario id="M{at}"/>"#)).collect();
    let o = open(&defs(&format!("{PROCESS}{}{}", related(&data(&many)), related(&data(r#"<bpsim:Scenario id="S" name="One"/>"#)))));
    assert_eq!(o.noted("bpsim_scenarios_read"), (1, vec!["One"]));
    assert_eq!(o.noted("bpsim_refused"), (1, vec!["the simulation has more than 64 scenarios"]));
}

#[test]
fn a_selection_of_5_000_characters_is_kept_and_not_read() {
    let long = format!("bpsim:getResource('{}',1)", "x".repeat(5_000));
    let model = r#"<bpmn:resource id="c" name="Clerk"/><bpmn:process id="p"><bpmn:task id="t"><bpmn:performer id="perf"><bpmn:resourceRef>c</bpmn:resourceRef></bpmn:performer></bpmn:task></bpmn:process>"#;
    let entry = format!(
        r#"<bpsim:ElementParameters elementRef="perf"><bpsim:ResourceParameters><bpsim:Selection><bpsim:ExpressionParameter value="{long}"/></bpsim:Selection></bpsim:ResourceParameters></bpsim:ElementParameters>"#
    );
    let o = open(&with_entries(model, &entry));
    assert_eq!(named(o.doc()), [format!("{}.r1", o.key(0, "t"))]);
    assert_eq!(o.noted("bpsim_kept_unread"), (1, vec!["perf: Selection"]));
}
