use diacraft_doc::stamp_text_row;

use super::*;

/// `count` paragraphs of a file, each with a stamp of its letters but for the one at `unstamped`.
fn held(count: usize, unstamped: Option<usize>) -> Vec<OdfParagraph> {
    let stamp = stamp_text_row(&diacraft_doc::Row::default());
    (0..count).map(|at| OdfParagraph { characters: (Some(at) != unstamped).then_some(stamp), ..OdfParagraph::default() }).collect()
}

#[test]
fn a_changed_paragraph_is_told_by_its_place_between_those_that_are_as_they_were_read() {
    assert_eq!(with_changed(&[Some(0), None, Some(2)], &held(3, None)), [Some(0), Some(1), Some(2)]);
    assert_eq!(with_changed(&[None, None], &held(2, None)), [Some(0), Some(1)]);
    assert_eq!(with_changed(&[None, Some(1), None], &held(3, None)), [Some(0), Some(1), Some(2)], "at the two ends");
}

#[test]
fn a_line_put_in_is_no_paragraph_of_the_file_and_one_taken_out_is_no_line() {
    assert_eq!(with_changed(&[Some(0), None, Some(1)], &held(2, None)), [Some(0), None, Some(1)], "put in between two");
    assert_eq!(with_changed(&[None, None, Some(1)], &held(2, None)), [Some(0), None, Some(1)], "the first changed, and one put in after it");
    assert_eq!(with_changed(&[Some(0), Some(2)], &held(3, None)), [Some(0), Some(2)], "one taken out");
    assert_eq!(with_changed(&[None], &held(0, None)), [None], "a text that no file had");
    assert_eq!(with_changed(&[], &held(2, None)), [] as [Option<usize>; 0]);
}

#[test]
fn a_paragraph_with_no_stamp_of_its_letters_is_told_by_nothing() {
    assert_eq!(with_changed(&[Some(0), None, None], &held(3, Some(1))), [Some(0), None, Some(2)]);
}
