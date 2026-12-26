use diacraft_bpsim::{Name, Value};

use super::super::fixtures::{cost, data, drawing, simulation, text, with, with_entries};
use super::*;

/// The simulation of `doc`, which can be read.
fn read_of(doc: &Document) -> Simulation {
    match Held::of(doc) {
        Held::Data(simulation) => simulation,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_drawing_without_a_simulation_has_none_and_gets_no_data() {
    let mut doc = drawing();
    assert_eq!(Held::of(&doc), Held::Absent);
    assert_eq!(put(&mut doc, Simulation::new("dc")), Ok(false));
    assert!(doc.diacraft.is_none());
    assert!(doc.set_diacraft_child("snap", Some(&[("glue", "0")])));
    assert_eq!(Held::of(&doc), Held::Absent);
    assert_eq!(named(&doc).count(), 0);
}

#[test]
fn bpsim_v1_the_first_value_makes_the_element_and_the_last_scenario_takes_it_out() {
    let mut doc = drawing();
    let mut simulation = Simulation::new("dc");
    let scenario = simulation.add_scenario(None, None).unwrap();
    simulation.set(&scenario, "p0.s1", &Value::Arrivals(1000)).unwrap();
    assert_eq!(put(&mut doc, simulation.clone()), Ok(true));
    let expected = concat!(
        r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0"><bpsim:Scenario id="S1" name="Scenario 1" vendor="DiaCraft">"#,
        r#"<bpsim:ScenarioParameters seed="1" baseTimeUnit="min" baseCurrencyUnit="USD"/><bpsim:ElementParameters elementRef="p0.s1">"#,
        r#"<bpsim:ControlParameters><bpsim:TriggerCount><bpsim:NumericParameter value="1000"/></bpsim:TriggerCount></bpsim:ControlParameters>"#,
        r#"</bpsim:ElementParameters><bpsim:VendorExtension name="app.diacraft"><dc:scenario level="1"/></bpsim:VendorExtension>"#,
        "</bpsim:Scenario></bpsim:BPSimData>",
    );
    assert_eq!(text(&doc), data("1", expected));
    let made = doc.diacraft.clone();
    assert_eq!(read_of(&doc), simulation);
    // The same again is no change, and the drawing holds the very element it had.
    assert_eq!(put(&mut doc, simulation.clone()), Ok(false));
    assert!(Arc::ptr_eq(made.as_ref().unwrap(), doc.diacraft.as_ref().unwrap()));
    assert!(simulation.clear(&scenario, "p0.s1", Name::Arrivals).unwrap());
    assert_eq!(put(&mut doc, simulation.clone()), Ok(true));
    assert_eq!(named(&doc).count(), 0);
    assert!(simulation.delete_scenario(&scenario).unwrap());
    assert_eq!(put(&mut doc, simulation), Ok(true));
    assert!(doc.diacraft.is_none(), "{}", text(&doc));
}

#[test]
fn data_of_a_newer_version_is_not_read_and_an_edit_is_refused_in_words() {
    let newer = data("2", &simulation(&[cost("p0.s1")]));
    let mut doc = with(drawing(), &newer);
    let words = "This drawing's DiaCraft data is from a newer version. It is kept as it is.";
    assert_eq!(Held::of(&doc), Held::Unreadable(words.to_owned()));
    assert_eq!(put(&mut doc, Simulation::new("dc")), Err(Problem::failed(words)));
    assert_eq!(text(&doc), newer);
}

#[test]
fn data_past_a_limit_is_not_read_and_says_why() {
    let doc = with(drawing(), &data("1", &simulation(&vec![String::new(); 65])));
    assert_eq!(Held::of(&doc), Held::Unreadable("The simulation has more than 64 scenarios.".to_owned()));
}

#[test]
fn data_of_another_vocabulary_is_no_scenario_and_stays_beside_the_first_one() {
    let older =
        r#"<BPSimData xmlns="http://www.bpsim.org/schemas/1.0"><Scenario id="S1"><ElementParameters elementRef="p0.s1"/></Scenario></BPSimData>"#;
    let mut doc = with(drawing(), &data("1", older));
    let mut simulation = read_of(&doc);
    assert!(simulation.scenarios().is_empty());
    assert_eq!(put(&mut doc, simulation.clone()), Ok(false));
    simulation.add_scenario(Some("Today"), None).unwrap();
    assert_eq!(put(&mut doc, simulation), Ok(true));
    // The element of the older version keeps its default namespace: no name in it has another prefix than it had.
    assert!(text(&doc).starts_with(data("1", older).strip_suffix("</dc:simulation></dc:Data>").unwrap()), "{}", text(&doc));
    assert_eq!(read_of(&doc).scenarios()[0].name, "Today");
}

#[test]
fn every_entry_is_named_in_every_scenario_whatever_its_name_is() {
    let entries = [cost("p0.s2"), cost("x"), cost("p0.s2.r2")];
    let doc = with(drawing(), &data("1", &simulation(&[entries.concat(), cost("r1")])));
    assert_eq!(named(&doc).collect::<Vec<_>>(), ["p0.s2", "x", "p0.s2.r2", "r1"]);
    assert_eq!(named(&with_entries(&[])).count(), 0);
}
