use super::*;

fn text(parts: &[&str]) -> Text {
    Text { parts: parts.iter().map(|part| TextPart::Chars((*part).into())).collect(), ..Text::default() }
}

#[test]
fn a_tab_or_four_blanks_at_the_begin_or_the_end_of_a_line_pad_it_and_so_does_an_empty_first_or_last_line() {
    for words in ["\tYes", "Yes\t", "    Yes", "Yes    ", "\u{a0}\u{a0}  Yes", "A\n    B", "A    \nB", "A\u{2028}\tB", "\nA", "A\n", "  \nA", "    "]
    {
        assert!(padded(&text(&[words])), "{words:?}");
    }
    for words in ["Yes", "   Yes", "Yes   ", "A      B", "A\tB", "A\n\nB", "A\n      \nB", "A\nB", "\u{2003}\u{2003}\u{2003}\u{2003}A"] {
        assert!(!padded(&text(&[words])), "{words:?}");
    }
}

#[test]
fn the_parts_of_a_text_are_read_as_one_and_hidden_characters_are_no_words() {
    assert!(padded(&text(&["  ", "  Yes"])), "the blanks of two runs add up");
    assert!(!padded(&text(&["Ye", "s"])));
    let hidden = |before: &str| Text { parts: vec![TextPart::Hidden(before.into()), TextPart::Chars("Yes".into())], ..Text::default() };
    assert!(!padded(&hidden("\t")));
    let field = Text { parts: vec![TextPart::Chars("    ".into()), TextPart::Fld { ix: 0, text: "3".into() }], ..Text::default() };
    assert!(padded(&field), "a field shows a word");
    assert!(!padded(&Text::default()), "no characters");
}
