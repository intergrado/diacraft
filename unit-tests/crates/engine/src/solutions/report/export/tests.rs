use super::*;

/// The notes of the fields that the writer guarded or cut, one sentence for one field and another for more.
fn notes_of(guarded: usize, cut: usize) -> Vec<String> {
    let mut out = Exported::default();
    writer_notes(Written { bytes: Vec::new(), records: 1, guarded, cut }, &mut out);
    out.notes
}

#[test]
fn the_fields_a_quote_was_put_before_are_said_for_each_count() {
    let many = |n: usize| format!("{n} fields that a spreadsheet would run as a formula got a quote before them, so the file shows them as text.");
    assert_eq!(notes_of(0, 0), Vec::<String>::new());
    assert_eq!(notes_of(1, 0), ["1 field that a spreadsheet would run as a formula got a quote before it, so the file shows it as text."]);
    assert_eq!(notes_of(2, 0), [many(2)]);
    assert_eq!(notes_of(1_000, 0), [many(1_000)]);
}

#[test]
fn the_fields_that_were_cut_are_said_for_each_count() {
    let most = diacraft_data::MAX_FIELD_CHARS;
    let many =
        |n: usize| format!("{n} fields were longer than {most} characters, the most a spreadsheet's cell holds, and were cut with an ellipsis.");
    assert_eq!(
        notes_of(0, 1),
        [format!("1 field was longer than {most} characters, the most a spreadsheet's cell holds, and was cut with an ellipsis.")]
    );
    assert_eq!(notes_of(0, 2), [many(2)]);
    assert_eq!(notes_of(0, 1_000), [many(1_000)]);
}
