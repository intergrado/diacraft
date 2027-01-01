use std::sync::Arc;

use super::*;
use crate::sheet::raw::RawNode;

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

fn field() -> TextPart {
    TextPart::Fld { ix: 0, text: Arc::from("9") }
}

fn mark() -> TextPart {
    TextPart::OdfRaw(Box::new(RawNode::Text(Arc::from("a mark"))))
}

fn comment() -> TextPart {
    TextPart::Raw(RawNode::Comment(Arc::from("a comment")))
}

fn kept(parts: &[TextPart]) -> Vec<TextPart> {
    breaks_kept(parts.to_vec(), |_| false)
}

fn after(parts: &[TextPart], before: &[TextPart]) -> Vec<TextPart> {
    breaks_kept_after(parts.to_vec(), || Cow::Borrowed(before))
}

/// Each character shown and the rows of the three markers in force there.
fn looks(parts: &[TextPart]) -> Vec<(char, [u32; 3])> {
    let mut rows = [0; 3];
    let mut out = Vec::new();
    for part in parts {
        match part {
            TextPart::Cp(ix) => rows[0] = *ix,
            TextPart::Pp(ix) => rows[1] = *ix,
            TextPart::Tp(ix) => rows[2] = *ix,
            TextPart::Chars(chars) => out.extend(chars.chars().map(|c| (c, rows))),
            TextPart::Fld { .. } => out.push(('\u{1e}', rows)),
            _ => {}
        }
    }
    out
}

#[test]
fn a_blank_that_ends_a_paragraph_in_a_format_of_its_own_has_a_marker_between_it_and_the_line_break() {
    let text = [TextPart::Cp(0), chars("one"), TextPart::Cp(1), chars(" \n"), TextPart::Cp(0), chars("two")];
    let want = [TextPart::Cp(0), chars("one"), TextPart::Cp(1), chars(" "), TextPart::Cp(1), chars("\n"), TextPart::Cp(0), chars("two")];
    assert_eq!(kept(&text), want);
}

#[test]
fn a_blank_before_the_first_words_of_a_paragraph_and_a_line_of_blanks_are_kept_the_same_way() {
    let text = [TextPart::Cp(0), chars("one"), TextPart::Cp(2), chars("\n "), TextPart::Cp(0), chars("two")];
    assert_eq!(kept(&text)[2..6], [TextPart::Cp(2), chars("\n"), TextPart::Cp(2), chars(" ")]);
    let text = [chars("one\n"), TextPart::Pp(1), chars(" \t \n"), TextPart::Pp(0), chars("two")];
    assert_eq!(kept(&text), [chars("one\n"), TextPart::Pp(1), chars(" \t "), TextPart::Cp(0), chars("\n"), TextPart::Pp(0), chars("two")]);
    let text = [chars(" \n\n  \n"), TextPart::Cp(1), chars("one")];
    let want =
        [chars(" "), TextPart::Cp(0), chars("\n\n"), TextPart::Cp(0), chars("  "), TextPart::Cp(0), chars("\n"), TextPart::Cp(1), chars("one")];
    assert_eq!(kept(&text), want, "the characters before the first marker are on row 0");
}

#[test]
fn a_field_ends_a_stretch_as_a_marker_does() {
    let text = [chars("page "), field(), chars(" \n"), field(), chars("two")];
    assert_eq!(kept(&text), [chars("page "), field(), chars(" "), TextPart::Cp(0), chars("\n"), field(), chars("two")]);
}

#[test]
fn what_draws_nothing_ends_no_stretch() {
    // A save that leaves the mark out has the blank and the line break as one stretch.
    let text = [chars("one"), TextPart::Cp(1), chars(" "), mark(), chars("\n"), TextPart::Cp(0), chars("two")];
    assert_eq!(kept(&text)[2..6], [chars(" "), mark(), TextPart::Cp(1), chars("\n")]);
    // The parts are drawn one by one: blanks behind a mark are a stretch of their own, though words stand before it.
    let text = [chars("one"), mark(), chars(" \n"), mark(), chars(" "), TextPart::Cp(1), chars("two")];
    let want = [chars("one"), mark(), chars(" "), TextPart::Cp(0), chars("\n"), mark(), TextPart::Cp(0), chars(" "), TextPart::Cp(1), chars("two")];
    assert_eq!(kept(&text), want);
}

#[test]
fn a_text_with_no_such_stretch_is_as_it_was() {
    let texts: [&[TextPart]; 7] = [
        &[],
        &[chars("one \n two")],
        &[TextPart::Cp(1), chars("\n"), TextPart::Cp(0), chars(" ")],
        &[TextPart::Cp(1), chars("\t\n"), TextPart::Cp(0), chars("two")],
        &[TextPart::Cp(1), chars(" \u{2028}"), TextPart::Cp(0), chars("two")],
        &[TextPart::Cp(1), chars("\u{a0}\n"), TextPart::Cp(0), chars("two")],
        &[chars("one "), field(), chars("\n"), TextPart::Cp(1), chars(" ")],
    ];
    for text in texts {
        assert_eq!(kept(text), text);
    }
}

#[test]
fn the_indentation_a_text_held_before_an_edit_stays_and_a_new_blank_line_end_does_not_become_one() {
    let indented = [TextPart::Cp(0), chars("one"), TextPart::Cp(1), chars("\n    "), TextPart::Cp(0), chars("two")];
    assert_eq!(after(&indented, &indented), indented);
    // Another edit of the same text: the indentation stays as it is, and the blank before the new line break gets a marker of its own.
    let edited = [TextPart::Cp(0), chars("o"), TextPart::Cp(2), chars(" \n"), TextPart::Cp(1), chars("\n    "), TextPart::Cp(0), chars("two")];
    let want = [
        TextPart::Cp(0),
        chars("o"),
        TextPart::Cp(2),
        chars(" "),
        TextPart::Cp(2),
        chars("\n"),
        TextPart::Cp(1),
        chars("\n    "),
        TextPart::Cp(0),
        chars("two"),
    ];
    assert_eq!(after(&edited, &indented), want);
    // A comment of the file divides its indentation, and does not make it words.
    let apart = [TextPart::Cp(1), chars(" "), comment(), chars("\n "), TextPart::Cp(0), chars("two")];
    assert_eq!(after(&apart, &apart), apart);
    let behind_words = [chars("one"), comment(), chars("\n "), TextPart::Cp(0), chars("two")];
    assert_eq!(after(&behind_words, &behind_words), behind_words);
}

/// Every text of four parts from a small set keeps its characters and their rows, holds no stretch that reads as indentation, and is left as it is the second time.
#[test]
fn no_text_loses_a_character_or_a_format_and_none_keeps_an_indentation() {
    let set = [chars("a"), chars(" "), chars("\n"), chars(" \n"), chars("\n \n"), chars("b \n"), TextPart::Cp(1), TextPart::Pp(2), field(), mark()];
    for n in 0..set.len().pow(4) {
        let text: Vec<TextPart> = (0..4).map(|k| set[n / set.len().pow(k) % set.len()].clone()).collect();
        let made = kept(&text);
        assert_eq!(looks(&made), looks(&text), "{text:?}");
        assert!(indentation_of(&made).is_empty(), "{text:?} gives {made:?}");
        assert_eq!(kept(&made), made, "{text:?}");
    }
}
