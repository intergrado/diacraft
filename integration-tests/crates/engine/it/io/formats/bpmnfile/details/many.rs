//! An event of more definitions than a holder is fitted with: which of its settings and technical details are told to be left out.

use super::*;

/// How many definitions the event has: one more than a holder is fitted with.
const DEFINITIONS: usize = 65;

/// A file of an intermediate event `E` with [`DEFINITIONS`] timer definitions, each with a setting of another program; the first has a technical detail when `detail` is true.
fn event_of(detail: bool) -> String {
    let date = r#"<bpmn:timeDate xsi:type="bpmn:tFormalExpression">2027-03-01T08:00:00Z</bpmn:timeDate>"#;
    let timer = |at: usize| {
        let inside = if detail && at == 0 { date } else { "" };
        format!(r#"<bpmn:timerEventDefinition acme:zone="UTC">{inside}</bpmn:timerEventDefinition>"#)
    };
    let timers: String = (0..DEFINITIONS).map(timer).collect();
    let inside = format!(r#"<bpmn:process id="p"><bpmn:intermediateCatchEvent id="E">{timers}</bpmn:intermediateCatchEvent></bpmn:process>"#);
    composed(&inside, "p", &[("E", 100, 100, 36, 36)], &[]).replace("<bpmn:definitions ", r#"<bpmn:definitions xmlns:acme="urn:example:acme" "#)
}

/// The count of settings that a save says it left out.
fn settings_left(answer: &Json) -> Option<u64> {
    noted(answer, "written", "bpmn_write_settings_left_out").map(|(count, _)| count)
}

/// The count of technical details that a save says it left out.
fn details_left(answer: &Json) -> Option<u64> {
    left(answer).map(|(count, _)| count)
}

#[test]
fn an_event_of_many_definitions_tells_of_its_settings_and_only_the_details_it_has() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &event_of(false));
    let (_, answer) = save(&mut s, &dir, "settings.bpmn");
    assert_eq!((settings_left(&answer), details_left(&answer)), (Some(1), None), "{answer}");

    let (mut s, _) = open(&dir, &event_of(true));
    let (_, answer) = save(&mut s, &dir, "both.bpmn");
    assert_eq!((settings_left(&answer), details_left(&answer)), (Some(1), Some(1)), "{answer}");
}
