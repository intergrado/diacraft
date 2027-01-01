use super::*;
use crate::autocorrect::{Quotes, Typed};

const MARKS: Quotes = Quotes { open: '“', close: '”', open_inner: '‘', close_inner: '’', after_open: None, before_close: None };

/// What `rule` makes of `before`, and the letters it raises.
fn after(rule: fn(&mut Draft), before: &str) -> (String, String) {
    let typed = Typed { before, after: "", paragraph_start: true, language: "en-US", quotes: MARKS };
    let mut draft = Draft::of(&typed).expect("a character was typed");
    rule(&mut draft);
    let Some(fix) = draft.into_fix() else { return (before.to_owned(), String::new()) };
    let text = fix.applied_to(before);
    let raised = fix.superscript.map(|(from, to)| text.chars().take(to).skip(from).collect()).unwrap_or_default();
    (text, raised)
}

#[test]
fn a_fraction_is_one_character_only_when_it_stands_alone() {
    for (before, wanted) in [("1/4 ", "¼ "), ("a 1/2.", "a ½."), ("(3/4)", "(¾)"), ("5-1/2\"", "5-½\"")] {
        assert_eq!(after(make_fraction, before).0, wanted, "{before:?}");
    }
    for before in ["11/2 ", "1/1/2 ", "1/2x", "1/2/", "1/3 ", "x1/2 ", "0.1/2 ", "1/2", "/2 "] {
        assert_eq!(after(make_fraction, before).0, before);
    }
}

#[test]
fn the_right_letters_of_an_ordinal_are_raised() {
    for (before, raised) in [
        ("1st ", "st"),
        ("2nd.", "nd"),
        ("3rd,", "rd"),
        ("4th ", "th"),
        ("0th ", "th"),
        ("11th ", "th"),
        ("12th ", "th"),
        ("13th ", "th"),
        ("21st ", "st"),
        ("112th ", "th"),
        ("the 103rd ", "rd"),
    ] {
        assert_eq!(after(raise_ordinal, before), (before.to_owned(), raised.to_owned()));
    }
    for before in ["1th ", "11st ", "12nd ", "13rd ", "st ", "a1st ", "1.1st ", "1ST ", "1stx", "1s ", "th"] {
        assert_eq!(after(raise_ordinal, before), (before.to_owned(), String::new()));
    }
}

#[test]
fn two_hyphens_between_spaces_become_a_dash_when_the_word_after_them_ends() {
    for (before, wanted) in [("a -- b ", "a – b "), ("a -- b,", "a – b,"), ("a -- (b)", "a – (b)")] {
        assert_eq!(after(make_dash, before).0, wanted, "{before:?}");
    }
    for before in ["a -- ", "a -- b", "a--b ", "a -- ( ", "a --- b ", "-- b ", "a -- b c "] {
        assert_eq!(after(make_dash, before).0, before);
    }
}

#[test]
fn a_face_or_an_arrow_becomes_its_character_with_its_last_mark() {
    for (written, symbol) in SYMBOLS {
        assert_eq!(after(make_symbol, written).0, symbol.to_string(), "{written}");
        assert_eq!(after(make_symbol, &format!("ok{written}")).0, format!("ok{symbol}"), "{written}");
        assert!(is_symbol(symbol));
    }
    for before in ["->", "<-", "=>", "a--", ":-", ": )"] {
        assert_eq!(after(make_symbol, before).0, before);
    }
}

#[test]
fn no_symbol_hides_a_longer_one_that_ends_with_it() {
    for (at, (written, _)) in SYMBOLS.iter().enumerate() {
        let hidden = SYMBOLS.iter().skip(at + 1).find(|(longer, _)| longer.ends_with(written));
        assert_eq!(hidden, None, "{written}");
    }
}
