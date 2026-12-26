//! An event whose file gives a definition at the root and names it: it is written with the reference, and waits for as much as before.

use diacraft_bpmn::model::Kind;

use super::*;

/// The definitions at the root that the events of these tests name, by their places.
const NAMES: [(&str, usize); 2] = [("Clock", 0), ("Alarm", 1)];

fn reference(id: &str) -> String {
    format!("<bpmn:eventDefinitionRef>{id}</bpmn:eventDefinitionRef>")
}

/// A file of one event that starts by `triggers` and refers to the definitions `ids`, beside `own`, the kept parts of its own definitions.
fn started(triggers: &[Trigger], ids: &[&str], own: Vec<Part>) -> File {
    let references: String = ids.iter().map(|id| reference(id)).collect();
    let mut start = node(1, "Go", event(Position::Start, triggers));
    let parts = [vec![details(Of::Element, &format!("<details>{references}</details>"))], own].concat();
    start.common.settings = held(parts, &NAMES);
    let mut file = nodes(vec![start]);
    let clock = r#"<bpmn:timerEventDefinition id="Clock"><bpmn:timeDate>2027-01-01</bpmn:timeDate></bpmn:timerEventDefinition>"#;
    file.roots = vec![rooted(clock, &[]), rooted(r#"<bpmn:signalEventDefinition id="Alarm"/>"#, &[])];
    file
}

/// The definitions and the references of the event in the text of a file, in their order, and the triggers that a reader finds for it.
fn said(text: &str) -> (Vec<String>, Vec<Trigger>) {
    let root = parse(text.as_bytes()).unwrap();
    let start = all(&root, "bpmn:startEvent")[0];
    let of_trigger = start.elements().filter(|child| child.local().contains("EventDefinition") || child.is("eventDefinitionRef"));
    let words = of_trigger.map(|child| if child.is("eventDefinitionRef") { child.text() } else { child.local().replace("EventDefinition", "") });
    let drawing = diacraft_bpmn::read(text.as_bytes(), 1 << 28).unwrap();
    let node = &drawing.pages[0].nodes[0];
    let Kind::Event { trigger, .. } = &node.kind else { panic!("{text}") };
    let triggers = if node.triggers.is_empty() { vec![*trigger] } else { node.triggers.clone() };
    (words.collect(), triggers)
}

#[test]
fn an_event_that_refers_to_one_definition_waits_for_that_one_alone() {
    use Trigger::{Message, Signal, Timer};
    let cases: [(&[Trigger], &[&str], &[&str]); 5] = [
        (&[Timer], &["Clock"], &["Clock"]),
        (&[Timer, Signal], &["Clock", "Alarm"], &["Clock", "Alarm"]),
        (&[Message, Timer], &["Clock"], &["message", "Clock"]),
        (&[Timer, Timer], &["Clock"], &["timer", "Clock"]),
        (&[Signal, Timer, Timer], &["Clock", "Clock"], &["signal", "Clock", "Clock"]),
    ];
    for (triggers, ids, words) in cases {
        let (text, told) = kept(&started(triggers, ids, Vec::new()));
        assert_eq!(said(&text), (words.iter().map(|word| (*word).to_owned()).collect(), triggers.to_vec()), "{text}");
        assert_eq!(told.left_out, [], "{text}");
        assert!(text.contains("2027-01-01"), "{text}");
    }
}

#[test]
fn a_reference_to_what_the_event_waits_for_no_more_is_left_out_and_told() {
    use Trigger::{Message, Signal, Timer};
    let cases: [(&[Trigger], &[&str], &[&str]); 4] = [
        (&[Message], &["Clock"], &["message"]),
        (&[Timer], &["Clock", "Alarm"], &["Clock"]),
        (&[Timer], &["Clock", "Clock"], &["Clock"]),
        (&[Message, Signal], &["Clock", "Alarm"], &["message", "Alarm"]),
    ];
    for (triggers, ids, words) in cases {
        let (text, told) = kept(&started(triggers, ids, Vec::new()));
        assert_eq!(said(&text), (words.iter().map(|word| (*word).to_owned()).collect(), triggers.to_vec()), "{text}");
        assert_eq!(told.left_out, [key(1)], "{text}");
    }
}

#[test]
fn an_event_without_a_trigger_refers_to_none() {
    let (text, told) = kept(&started(&[], &["Clock"], Vec::new()));
    assert_eq!(said(&text), (Vec::new(), vec![Trigger::None]), "{text}");
    assert_eq!(told.left_out, [key(1)]);
}

#[test]
fn the_details_of_the_events_own_definition_stand_before_a_reference_of_the_same_kind() {
    let own = || vec![details(Of::Definition { n: 1, kind: Trigger::Timer }, r#"<details><bpmn:timeCycle>R3/PT10H</bpmn:timeCycle></details>"#)];
    let (text, told) = kept(&started(&[Trigger::Timer, Trigger::Timer], &["Clock"], own()));
    assert_eq!(said(&text).0, ["timer", "Clock"], "{text}");
    assert!(text.contains("R3/PT10H") && text.contains("2027-01-01") && told.left_out.is_empty(), "{told:?}\n{text}");

    let (text, told) = kept(&started(&[Trigger::Timer], &["Clock"], own()));
    assert_eq!(said(&text).0, ["timer"], "{text}");
    assert!(text.contains("R3/PT10H") && !text.contains("2027-01-01"), "{text}");
    assert_eq!(told.left_out, [key(1)]);
}

#[test]
fn an_event_whose_definition_at_the_root_is_gone_has_its_own_again() {
    let mut file = started(&[Trigger::Timer, Trigger::Signal], &["Clock", "Alarm"], Vec::new());
    // The clock lacks what the schema asks for.
    file.roots[0] = rooted(r#"<bpmn:timerEventDefinition id="Clock"><bpmn:task/></bpmn:timerEventDefinition>"#, &[]);
    let (text, told) = kept(&file);
    assert_eq!(said(&text), (vec!["timer".to_owned(), "Alarm".to_owned()], vec![Trigger::Timer, Trigger::Signal]), "{text}");
    assert_eq!(told.left_out, [key(1)]);
}

#[test]
fn a_reference_out_of_the_file_stays_and_says_nothing_of_a_trigger() {
    let mut file = started(&[Trigger::Timer], &[], Vec::new());
    let outside = r#"<details><bpmn:eventDefinitionRef xmlns:o="urn:other">o:Clock</bpmn:eventDefinitionRef></details>"#;
    file.pages[0].processes[0].content.nodes[0].common.settings = held(vec![details(Of::Element, outside)], &NAMES);
    let (text, told) = kept(&file);
    assert_eq!(said(&text), (vec!["timer".to_owned(), "o:Clock".to_owned()], vec![Trigger::Timer]), "{text}");
    assert_eq!(told.left_out, []);
}
