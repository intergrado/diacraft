//! The words a count makes, for 0, 1, 2 and 1,000: what they were before the two sentences of a count stood in one mark.

use super::*;

/// The words of a change that left `locked` words on locked layers.
fn says(locked: usize) -> Option<String> {
    replaced_json(Replaced { occurrences: 0, shapes: 0, locked }).get("says").and_then(|says| says.as_str()).map(str::to_owned)
}

#[test]
fn the_words_left_on_locked_layers_are_the_words_of_the_count() {
    assert_eq!(says(0), None);
    assert_eq!(says(1).unwrap(), "1 word on a locked layer was left as it is");
    assert_eq!(says(2).unwrap(), "2 words on locked layers were left as they are");
    assert_eq!(says(1000).unwrap(), "1000 words on locked layers were left as they are");
}
