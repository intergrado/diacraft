//! The data made fit to stand in another file.

use diacraft_container::xml::{parse, write_element};
use diacraft_sheetxml::passthrough::{raw_element, to_tree};

use crate::{Reading, Simulation, read};

fn simulation(scenarios: &str) -> Simulation {
    let text = format!(
        r#"<dc:Data xmlns:dc="urn:app.diacraft:extension" dc:version="1"><dc:simulation><bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0">{scenarios}</bpsim:BPSimData></dc:simulation></dc:Data>"#
    );
    match read(&raw_element(&parse(text.as_bytes()).unwrap())) {
        Reading::Data(simulation) => simulation,
        other => panic!("{other:?}"),
    }
}

fn text(simulation: Simulation) -> String {
    let mut out = Vec::new();
    write_element(&mut out, &to_tree(&simulation.into_data().unwrap())).unwrap();
    String::from_utf8(out).unwrap()
}

/// An entry of `element` with a fixed cost of `cost`.
fn entry(element: &str, cost: &str) -> String {
    format!(
        r#"<bpsim:ElementParameters elementRef="{element}"><bpsim:CostParameters><bpsim:FixedCost><bpsim:NumericParameter value="{cost}"/></bpsim:FixedCost></bpsim:CostParameters></bpsim:ElementParameters>"#
    )
}

#[test]
fn the_data_alone_is_the_element_with_its_scenarios() {
    let scenario = r#"<bpsim:Scenario id="S1"/>"#;
    let expected = format!(r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0">{scenario}</bpsim:BPSimData>"#);
    assert_eq!(text(simulation(scenario)), expected);
    assert!(Simulation::new("dc").into_data().is_none());
}

#[test]
fn a_scenario_and_a_calendar_that_take_a_taken_id_get_another_and_what_names_them_follows() {
    let scenarios = concat!(
        r#"<bpsim:Scenario id="S1"><bpsim:ElementParameters elementRef="a"><bpsim:TimeParameters><bpsim:ProcessingTime>"#,
        r#"<bpsim:NumericParameter value="1" validFor="night"/></bpsim:ProcessingTime></bpsim:TimeParameters></bpsim:ElementParameters>"#,
        r#"<bpsim:Calendar id="night">x</bpsim:Calendar></bpsim:Scenario>"#,
        r#"<bpsim:Scenario id="S2" inherits="S1"/><bpsim:Scenario id="S3" result="S1"/><bpsim:Scenario id="S1_1"/>"#
    );
    let mut found = simulation(scenarios);
    assert!(found.rename_taken_ids(&|id| id == "S1" || id == "night"));
    let ids: Vec<(&str, Option<&str>)> = found.scenarios().iter().map(|head| (head.id.as_str(), head.inherits.as_deref())).collect();
    assert_eq!(ids, [("S1_2", None), ("S2", Some("S1_2")), ("S3", None), ("S1_1", None)]);
    let written = text(found);
    assert!(written.contains(r#"result="S1_2""#), "{written}");
    assert!(written.contains(r#"<bpsim:Calendar id="night_1">"#), "{written}");
    assert!(written.contains(r#"validFor="night_1""#), "{written}");
}

#[test]
fn ids_that_are_free_stay() {
    let mut found = simulation(r#"<bpsim:Scenario id="S1" modified="2026-01-05T08:00:00Z"/>"#);
    let before = found.clone();
    assert!(!found.rename_taken_ids(&|_| false));
    assert_eq!(found, before);
}

#[test]
fn of_two_elements_that_are_one_the_first_keeps_its_values_and_a_difference_is_told() {
    let one = format!(r#"<bpsim:Scenario id="S1">{}{}</bpsim:Scenario>"#, entry("a", "1"), entry("b", "2"));
    let same = format!(r#"<bpsim:Scenario id="S2">{}{}</bpsim:Scenario>"#, entry("a", "3"), entry("b", "3"));
    let alone = format!(r#"<bpsim:Scenario id="S3">{}</bpsim:Scenario>"#, entry("b", "4"));
    let mut found = simulation(&format!("{one}{same}{alone}"));
    assert!(found.join_entries("a", "b"));
    let left: Vec<Vec<&str>> = ["S1", "S2", "S3"].iter().map(|id| found.elements_of(id).collect()).collect();
    assert_eq!(left, [vec!["a"], vec!["a"], vec!["b"]]);
    let mut equal = simulation(&same);
    assert!(!equal.join_entries("a", "b"), "equal values are no difference");
}
