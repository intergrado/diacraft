use std::sync::Arc;

use super::*;
use crate::sheet::raw::RawNode;

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

#[test]
fn a_marker_behind_the_first_characters_says_nothing_of_them() {
    let field = || TextPart::Fld { ix: 0, text: Arc::from("9") };
    for first in [chars("a"), chars(" "), chars("\n"), field()] {
        let text = [first.clone(), TextPart::Cp(1), TextPart::Pp(2), chars("b")];
        assert_eq!(first_rows(&text), (0, 0), "{first:?}");
        let text = [TextPart::Cp(3), first.clone(), TextPart::Cp(1), TextPart::Pp(2), chars("b")];
        assert_eq!(first_rows(&text), (3, 0), "{first:?}");
    }
}

#[test]
fn the_last_marker_before_the_first_character_that_shows_names_its_row() {
    let hidden = || TextPart::Hidden(Arc::from("not shown"));
    let kept = || TextPart::Raw(RawNode::Text(Arc::from("kept")));
    for unseen in [chars(""), hidden(), kept(), TextPart::Fld { ix: 0, text: Arc::from("") }] {
        let text = [TextPart::Cp(1), TextPart::Pp(2), unseen.clone(), TextPart::Cp(4), chars("b"), TextPart::Pp(5)];
        assert_eq!(first_rows(&text), (4, 2), "{unseen:?}");
    }
}

#[test]
fn a_line_break_and_blanks_in_a_run_of_their_own_show_and_give_the_text_its_rows() {
    for first in [chars("\n    "), chars(" \n")] {
        let text = [TextPart::Cp(1), TextPart::Pp(2), first.clone(), TextPart::Cp(4), chars("b"), TextPart::Pp(5)];
        assert_eq!(first_rows(&text), (1, 2), "{first:?}");
    }
}

#[test]
fn a_text_that_shows_nothing_has_the_rows_of_its_last_markers() {
    assert_eq!(first_rows(&[]), (0, 0));
    assert_eq!(first_rows(&[TextPart::Cp(1), TextPart::Pp(2), TextPart::Cp(3)]), (3, 2));
}
