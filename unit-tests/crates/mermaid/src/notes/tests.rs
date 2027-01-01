use super::{Notes, class};

#[test]
fn the_classes_come_in_the_order_of_the_table_and_each_is_listed_once() {
    let mut notes = Notes::default();
    notes.count(class::DIRECTIVE_IGNORED, 1);
    notes.count(class::SUBGRAPHS_UNFRAMED, 1);
    assert_eq!(notes.iter().map(|(name, _)| name).collect::<Vec<_>>(), [class::SUBGRAPHS_UNFRAMED, class::DIRECTIVE_IGNORED]);
    let mut all = class::ALL.to_vec();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), class::ALL.len());
}

/// The classes a sequence diagram adds come after the flowchart's, in the order of its table.
#[test]
fn the_classes_of_a_sequence_diagram_are_listed_after_the_flowchart_s() {
    let mut notes = Notes::default();
    notes.count(class::USED_AFTER_DESTROY, 1);
    notes.count(class::PARTICIPANT_TYPE_IGNORED, 1);
    notes.count(class::LAYOUT_REFUSED, 1);
    assert_eq!(
        notes.iter().map(|(name, _)| name).collect::<Vec<_>>(),
        [class::LAYOUT_REFUSED, class::PARTICIPANT_TYPE_IGNORED, class::USED_AFTER_DESTROY]
    );
    let mut all = [class::ALL.as_slice(), class::SEQUENCE.as_slice()].concat();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), class::ALL.len() + class::SEQUENCE.len());
}
