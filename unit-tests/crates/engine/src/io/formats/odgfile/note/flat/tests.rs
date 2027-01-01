use diacraft_odg::DataKind;

use super::*;

/// The note of lost data is said first, with the way out, whatever warnings came before it and whatever notes come after it.
#[test]
fn the_note_of_data_a_flat_file_has_no_place_for_is_said_first_with_the_way_out() {
    let mut warnings = vec!["a field was written as text".to_owned()];
    let notes = [SaveNote::MetaNotUpdated, SaveNote::NotInAFlatFile(vec![DataKind::ShapeDataSets, DataKind::LinkedData])];
    assert!(add_warnings(&mut warnings, &notes));
    assert_eq!(
        warnings,
        [
            "The shape data sets and the linked data were not saved: a flat .fodg file has no place for them. Save the drawing as .diacraft, .odg or .vsdx to keep them.",
            "a field was written as text",
            "the file's title, author and dates could not be changed, and stay as they were",
        ]
    );
}

#[test]
fn notes_without_lost_data_are_said_as_they_are_and_nothing_is_lost() {
    let mut warnings = Vec::new();
    assert!(!add_warnings(&mut warnings, &[SaveNote::MetaNotUpdated]));
    assert_eq!(warnings, ["the file's title, author and dates could not be changed, and stay as they were"]);
}
