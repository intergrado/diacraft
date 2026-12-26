//! What a person is told of a new flow.

use diacraft_bpmn::model::Direction;

use super::*;

/// The words for a person are for the kinds that are no plain arrow.
#[test]
fn a_kind_that_is_no_sequence_flow_has_words() {
    assert_eq!(words_of(FlowKind::Association(Direction::One)), Some("Drawn as an association."));
    assert!(words_of(FlowKind::Message).is_some());
    assert_eq!(words_of(FlowKind::Sequence), None);
}

/// The word of each kind is the one its formula gives, and the formula reads the row that says the kind.
#[test]
fn what_is_heard_of_a_kind_is_in_the_formula_that_follows_the_row() {
    for kind in [FlowKind::Sequence, FlowKind::Message, FlowKind::Association(Direction::One)] {
        assert!(HEARD.contains(&format!("\"{}\"", heard(kind))), "{kind:?}");
    }
    assert!(HEARD.contains(CONNECTING_TYPE));
}
