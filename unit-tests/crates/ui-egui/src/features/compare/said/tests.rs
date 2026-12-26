//! A line of Compare Drawings in the window's language.

use diacraft_engine::diff::ALL;

use super::{HEADS, line};

#[test]
fn an_english_line_reads_as_the_engine_wrote_it() {
    for (item, was, now, words) in [
        (Some("Cost"), Some("5"), Some("7"), "Rectangle 3 \u{b7} Cost: was 5, now 7"),
        (Some("Cost"), Some("5"), None, "Rectangle 3 \u{b7} Cost: removed, was 5"),
        (None, None, Some("A"), "Page 1 \u{b7} page renamed: added, now A"),
        (None, None, None, "Rectangle 3 \u{b7} shape added"),
    ] {
        assert_eq!(line(words, item, was, now), words);
    }
}

#[test]
fn a_line_with_no_subject_stays_as_it_is() {
    assert_eq!(line("nothing to split", None, None, None), "nothing to split");
}

#[test]
fn the_heads_hold_the_words_of_every_kind_of_change() {
    for kind in ALL {
        let head = kind.words().to_lowercase();
        assert!(HEADS.contains(&head.as_str()), "{head}");
    }
}
