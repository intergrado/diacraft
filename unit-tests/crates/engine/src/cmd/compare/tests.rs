//! The words a count makes, for 0, 1, 2 and 1,000: what they were before the two sentences of a count stood in one mark.

use super::*;

#[test]
fn the_notes_of_a_results_file_are_the_words_of_their_counts() {
    assert_eq!(written_notes(0, 0, 0, "r.csv"), ["Saved 0 changes as r.csv."]);
    let expected = [(1, "1 change", "1 value"), (2, "2 changes", "2 values"), (1000, "1000 changes", "1000 values")];
    for (n, changes, values) in expected {
        assert_eq!(
            written_notes(n, n, n, "r.csv"),
            [
                format!("Saved {changes} as r.csv."),
                format!("{values} began with a character a spreadsheet would run as a formula, so the file has a quote before it."),
                format!("{values} had to be cut at 32,767 characters, the most a spreadsheet cell holds."),
            ]
        );
    }
}
