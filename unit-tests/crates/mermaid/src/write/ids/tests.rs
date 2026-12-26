use super::{has_form, is_plain_id};

#[test]
fn a_plain_id_is_ascii_that_starts_with_a_letter_and_is_no_word_of_the_syntax() {
    for id in ["A", "a1", "node_2", "n", "nx1", "N12", "Ends", "myStyle", "classdef2", &"a".repeat(64)] {
        assert!(is_plain_id(id), "{id}");
    }
    for id in [
        "",
        "1a",
        "_a",
        "a-b",
        "a b",
        "é",
        "end",
        "End",
        "STYLE",
        "Subgraph",
        "swimlane",
        "v",
        "br",
        "td",
        "xstyle",
        "aclassDef",
        "mermaid",
        &"a".repeat(65),
    ] {
        assert!(!is_plain_id(id), "{id}");
    }
}

#[test]
fn the_number_of_a_shape_is_written_but_is_no_name_to_take() {
    for id in ["n0", "n12", "n999999"] {
        assert!(has_form(id) && !is_plain_id(id), "{id}");
    }
}
