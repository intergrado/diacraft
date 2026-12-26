use super::*;
use crate::solutions::process::graph::ProcessGraph;
use crate::solutions::process::graph::tests::{data, drop_at, element, put, session, text};

/// The kinds that are not known of `master`, whose row `row` holds `value`, and whether the element says that a word is odd.
fn read_with(master: &str, row: &str, value: &str) -> (OddKinds, bool) {
    let mut s = session();
    let id = drop_at(&mut s, master, 4.0, 5.0);
    let mut doc = s.document().unwrap().clone();
    put(&mut doc, id, &data(row), text(value));
    let graph = ProcessGraph::read(&doc, 1).unwrap();
    let element = element(&graph, id);
    (element.odd_kinds, element.odd_words)
}

#[test]
fn a_word_that_is_no_item_makes_the_kind_of_its_own_row_unknown_and_no_other() {
    let known = OddKinds::default();
    for (master, row, expected) in [
        ("start-event", "BpmnEventType", OddKinds { position: true, ..known }),
        ("start-event", "BpmnTriggerOrResult", OddKinds { trigger: true, ..known }),
        ("task", "BpmnTaskType", OddKinds { task: true, ..known }),
        // No rule asks for the first item of these rows.
        ("task", "BpmnLoopType", known),
        ("gateway", "BpmnGatewayType", known),
    ] {
        assert_eq!(read_with(master, row, "Orbit"), (expected, true), "{master} {row}");
    }
}

#[test]
fn an_item_in_another_case_and_an_empty_row_are_known() {
    for (master, row, value) in
        [("start-event", "BpmnEventType", "END"), ("start-event", "BpmnTriggerOrResult", ""), ("task", "BpmnTaskType", " receive ")]
    {
        assert_eq!(read_with(master, row, value), (OddKinds::default(), false), "{row} {value:?}");
    }
}
