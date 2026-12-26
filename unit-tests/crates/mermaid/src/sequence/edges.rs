//! The edge cases and the parts of the syntax that no vector holds.

use super::{ids, messages, noted, sequence, texts, whole};
use crate::{Block, NotePlace, Step};

#[test]
fn a_header_alone_and_participants_with_no_message_are_diagrams() {
    let empty = sequence("");
    assert!(empty.participants.is_empty() && empty.steps.is_empty());
    let found = sequence("participant A\nparticipant B");
    assert_eq!((ids(&found), found.steps.len()), (vec!["A", "B"], 0));
}

#[test]
fn a_later_declaration_changes_a_participant_only_with_a_label() {
    let found = sequence("A->>B: x\nparticipant A");
    assert_eq!((found.participants[0].label.as_str(), found.participants[0].is_actor), ("A", false));
    let found = sequence("A->>B: x\nactor A");
    assert!(!found.participants[0].is_actor);
    let found = sequence("A->>B: x\nactor A as Ann");
    assert_eq!((ids(&found), found.participants[0].label.as_str(), found.participants[0].is_actor), (vec!["A", "B"], "Ann", true));
}

/// A bar may start before its participant is named, and an id that nothing names is counted.
#[test]
fn activations_are_read_with_their_participants() {
    let found = sequence("activate B\nA->>+B: x\nB-->>-A: y\ndeactivate B\nactivate Z\ndeactivate Z");
    let [Step::Activate(first), Step::Message(call), Step::Message(reply), Step::Deactivate(last)] = &found.steps[..] else {
        panic!("{:?}", found.steps)
    };
    assert_eq!((*first, *last), (1, 1));
    assert_eq!((call.activates, call.deactivates, reply.activates, reply.deactivates), (true, false, false, true));
    assert_eq!(noted(&found, "mermaid_activation_ignored"), (1, vec!["Z".to_owned()]));
    assert_eq!(ids(&found), ["A", "B"]);
}

#[test]
fn a_bar_opened_twice_is_closed_twice() {
    let found = sequence("A->>+J: 1\nA->>+J: 2\nJ-->>-A: 3\nJ-->>-A: 4");
    assert_eq!(messages(&found).len(), 4);
    assert_eq!(noted(&found, "mermaid_activation_ignored").0, 0);
}

#[test]
fn a_block_with_nothing_in_it_is_read() {
    let found = sequence("loop\nend");
    assert_eq!(found.steps, [Step::Open { block: Block::Loop, label: String::new(), is_divided: false }, Step::Close]);
}

#[test]
fn a_minus_after_an_arrow_ends_a_bar_and_reads_no_cross() {
    let found = sequence("activate B\nB-->>-xA: y");
    assert_eq!(ids(&found), ["B", "xA"]);
    assert!(messages(&found)[0].deactivates);
    assert_eq!(noted(&found, "mermaid_arrow_approximated").0, 0);
}

#[test]
fn link_is_an_id_before_an_arrow_and_a_menu_before_a_participant() {
    let found = sequence("link->>A: x\nlink A: docs @ https://example.com\nlinks B: {\"a\": \"b\"}\nproperties C: {}\ndetails D: id");
    assert_eq!(ids(&found), ["link", "A", "B", "C", "D"]);
    assert_eq!(noted(&found, "mermaid_click_ignored").0, 4);
    assert_eq!(messages(&found).len(), 1);
}

#[test]
fn a_central_connection_is_a_plain_message_and_is_counted() {
    let found = sequence("A->>()B: x\nA()->>B: y\nA->>+()B: z");
    assert_eq!(ids(&found), ["A", "B"]);
    assert_eq!(noted(&found, "mermaid_arrow_approximated"), (3, vec!["()".to_owned()]));
}

#[test]
fn notes_stand_left_right_or_over() {
    let found = sequence("Note left of A: l\nNOTE Right Of B: r\nnote over C: o\nnote over A,C : both");
    let places: Vec<_> = found.steps.iter().filter_map(|step| if let Step::Note(note) = step { Some(note.place.clone()) } else { None }).collect();
    assert_eq!(places, [NotePlace::LeftOf(0), NotePlace::RightOf(1), NotePlace::Over(2, None), NotePlace::Over(0, Some(2))]);
    assert_eq!(ids(&found), ["A", "B", "C"]);
}

#[test]
fn a_highlight_holds_statements_and_keeps_its_colour_as_it_is_written() {
    let found = sequence("rect rgba(0, 0, 255, .1)\nA->>B: x\nend\nrect\nend\nrect #ff0000\nend");
    assert_eq!(found.steps[0], Step::Highlight(Some("rgba(0, 0, 255, .1)".to_owned())));
    assert_eq!(found.steps.iter().filter(|step| **step == Step::Highlight(None)).count(), 2);
    assert_eq!(found.steps.iter().filter(|step| **step == Step::Close).count(), 3);
}

#[test]
fn statements_end_at_a_line_end_or_a_semicolon_and_may_follow_the_header() {
    let found = whole("sequenceDiagram A->>B: x; B->>A: y ;; # nothing\n%% c\n\nA->>B: z # tail");
    assert_eq!(texts(&found), ["x", "y", "z"]);
}

#[test]
fn keywords_are_read_in_any_letter_case() {
    let found = sequence("LOOP t\nPARTICIPANT B\nEND\nAutoNumber\nACTIVATE B\nA->>B: x\nDeactivate B");
    assert_eq!(texts(&found), ["1. x"]);
}

#[test]
fn a_title_stands_from_its_statement_or_else_from_the_front_matter() {
    assert_eq!(sequence("title Login").heading.as_deref(), Some("Login"));
    assert_eq!(sequence("title: Log in #59; now").heading.as_deref(), Some("Log in ; now"));
    let found = whole("---\ntitle: \"Front\"\n---\nsequenceDiagram\nA->>B: x");
    assert_eq!(found.heading.as_deref(), Some("Front"));
    assert_eq!(noted(&found, "mermaid_config_ignored").0, 0);
    let found = whole("---\ntitle: Front\n---\nsequenceDiagram\ntitle Text\nA->>B: x");
    assert_eq!(found.heading.as_deref(), Some("Text"));
    assert_eq!(noted(&found, "mermaid_config_ignored"), (1, vec!["title".to_owned()]));
}

#[test]
fn the_accessible_description_may_be_several_lines() {
    let found = sequence("accDescr { one\ntwo }\nA->>B: x\naccDescr: three");
    assert_eq!(found.description.as_deref(), Some("three"));
    assert_eq!(sequence("accDescr {\n one\n two\n}").description.as_deref(), Some("one\ntwo"));
}
