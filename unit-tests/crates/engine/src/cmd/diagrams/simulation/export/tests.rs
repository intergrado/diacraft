//! The words a count makes, for 0, 1, 2 and 1,000: what they were before the two sentences of a count stood in one mark.

use super::*;

/// The words of the notes of a file with `n` texts quoted and `n` cut.
fn words(n: usize) -> Vec<String> {
    let made = Made { bytes: Vec::new(), cut_texts: n, guarded_texts: n };
    file_notes(&made).iter().filter_map(|note| note["words"].as_str().map(str::to_owned)).collect()
}

#[test]
fn the_notes_of_a_table_file_are_the_words_of_their_counts() {
    assert_eq!(words(0), Vec::<String>::new());
    let most = diacraft_data::MAX_FIELD_CHARS;
    assert_eq!(
        words(1),
        [
            "1 text that a spreadsheet would run as a formula got a quote before it, so the file shows it as text.".to_owned(),
            format!("1 text was longer than {most} characters, the most a spreadsheet's cell holds, and was cut."),
        ]
    );
    for n in [2, 1000] {
        assert_eq!(
            words(n),
            [
                format!("{n} texts that a spreadsheet would run as a formula got a quote before them, so the file shows them as text."),
                format!("{n} texts were longer than {most} characters, the most a spreadsheet's cell holds, and were cut."),
            ]
        );
    }
}
