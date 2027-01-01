use std::sync::Arc;

use diacraft_bpmn::model::Settings;
use diacraft_container::xml::parse;

use super::*;
use crate::bpmnfile::roles::list;

const DATA: &str = r#"<bpsim:BPSimData xmlns:bpsim="http://www.bpsim.org/schemas/2.0"><bpsim:Scenario id="S" name="Base"><bpsim:ElementParameters elementRef="c"/></bpsim:Scenario></bpsim:BPSimData>"#;

/// The data of a file that has the one resource `c`, Clerk, and twice this data.
fn incoming() -> (Incoming, Listed) {
    let resources = [Resource { id: Arc::from("c"), name: Arc::from("Clerk"), is_entity: false, settings: Settings::default() }];
    let data = parse(DATA.as_bytes()).unwrap();
    let names = HashMap::from([("c".to_owned(), Named::Resource(0))]);
    let read = Read { data: vec![data.clone(), data], names, resources: vec![Arc::from("c")] };
    let incoming = Incoming::of(read, &resources);
    let listed = list(&resources, |place| incoming.names_resource(place), &mut Notes::default());
    (incoming, listed)
}

#[test]
fn data_that_the_memory_does_not_hold_leaves_the_drawing_as_it_is_and_is_told() {
    let (incoming, listed) = incoming();
    let (mut doc, mut notes) = (Document::new_blank(), Notes::default());
    incoming.put(&mut doc, &listed, &mut Meter { left: 1_000 }, &mut notes);
    assert!(doc.diacraft.is_none());
    let refused = notes.get(class::SIMULATION_REFUSED).unwrap();
    assert_eq!((refused.count, &refused.cases[..]), (2, &[NO_MEMORY.to_owned()][..]));
    assert_eq!(notes.iter().count(), 1);
}

#[test]
fn data_that_it_holds_is_in_the_drawing_with_its_names() {
    let (incoming, listed) = incoming();
    let (mut doc, mut notes) = (Document::new_blank(), Notes::default());
    incoming.put(&mut doc, &listed, &mut Meter { left: 1_000_000 }, &mut notes);
    let held::Held::Data(simulation) = held::Held::of(&doc) else { panic!("no simulation") };
    let ids: Vec<&str> = simulation.scenarios().iter().map(|head| head.id.as_str()).collect();
    assert_eq!(ids, ["S", "S_1"]);
    assert_eq!(simulation.elements_of("S").collect::<Vec<_>>(), ["r1"]);
    let read = notes.get(class::SCENARIOS_READ).unwrap();
    assert_eq!((read.count, &read.cases[..]), (2, &["Base".to_owned()][..]));
}

/// The entries of a drawing have a limit, but a long text in one of them would stand on every page that shows its element.
#[test]
fn an_entry_is_charged_for_on_each_page_that_shows_its_element() {
    let entry = format!(r#"<bpsim:ElementParameters elementRef=" p "><!--{}--></bpsim:ElementParameters>"#, "x".repeat(1_000));
    let long = DATA.replace(r#"<bpsim:ElementParameters elementRef="c"/>"#, &entry);
    let put = |pages: u32| {
        let names = HashMap::from([("p".to_owned(), Named::Process(0))]);
        let mut incoming = Incoming::of(Read { data: vec![parse(long.as_bytes()).unwrap()], names, resources: Vec::new() }, &[]);
        for page in 1..=pages {
            let made = Made { page, pools: &[], nodes: &[], links: &[], envelopes: &[] };
            incoming.take_page(&Page { process: Some(0), ..Page::default() }, &made);
        }
        let (mut doc, mut notes) = (Document::new_blank(), Notes::default());
        let listed = list(&[], |_| false, &mut Notes::default());
        incoming.put(&mut doc, &listed, &mut Meter { left: 12_000 }, &mut notes);
        (doc.diacraft.is_some(), notes.get(class::SIMULATION_REFUSED).map(|noted| noted.cases.clone()))
    };
    assert_eq!(put(1), (true, None));
    assert_eq!(put(3), (false, Some(vec![NO_MEMORY.to_owned()])));
}

#[test]
fn a_reason_stands_after_a_colon() {
    assert_eq!(clause("The simulation has more than 64 scenarios."), "the simulation has more than 64 scenarios");
    assert_eq!(clause(""), "");
}

#[test]
fn a_case_says_what_of_an_element_is_meant_however_long_its_name_is() {
    assert_eq!(case("t2", "Priority"), "t2: Priority");
    assert_eq!(case("", "Priority"), "Priority");
    assert_eq!(case(&"x".repeat(500), "ProcessingTime"), format!("{}: ProcessingTime", "x".repeat(NAME_CHARS)));
}
