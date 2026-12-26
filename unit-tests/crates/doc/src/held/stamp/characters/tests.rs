use std::sync::Arc;

use super::*;

fn chars(shown: &str) -> TextPart {
    TextPart::Chars(Arc::from(shown))
}

fn stamp(parts: Vec<TextPart>) -> Stamp {
    stamp_characters(&Text { parts, ..Text::default() })
}

/// The rows, the marks and where one part ends are no part of the stamp; every character, and its place, is.
#[test]
fn a_text_that_reads_alike_stamps_alike() {
    let whole = stamp(vec![chars("page 3 of 4\n")]);
    let field = TextPart::Fld { ix: 7, text: Arc::from("3") };
    assert_eq!(stamp(vec![TextPart::Cp(2), chars("page "), field, TextPart::Pp(1), chars(" of"), chars(" 4\n")]), whole);
    for other in ["page 3 of 4", "page 3 of 5\n", "page 3 of 4\n\n", "Page 3 of 4\n", ""] {
        assert_ne!(stamp(vec![chars(other)]), whole, "{other:?}");
    }
    assert_eq!(stamp(vec![chars("")]), stamp(Vec::new()));
}
