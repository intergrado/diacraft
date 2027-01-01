use super::*;
use crate::autocorrect::{Quotes, Typed};

const MARKS: Quotes = Quotes { open: '“', close: '”', open_inner: '‘', close_inner: '’', after_open: None, before_close: None };

fn draft(before: &str) -> Draft {
    Draft::of(&Typed { before, after: "", paragraph_start: true, language: "en-US", quotes: MARKS }).expect("a character was typed")
}

/// Whether the word that the last character of `before` ends begins a sentence.
fn begins(before: &str) -> bool {
    let draft = draft(before);
    starts_sentence(&draft, draft.word_start(), &Exceptions::default())
}

fn mended(word: &str, language: &str) -> Option<String> {
    let language = Language::of(language).expect("a language");
    with_right_capitals(&word.chars().collect::<Vec<_>>(), &Rules::ALL, &Exceptions::default(), &language)
}

#[test]
fn a_sentence_begins_after_a_stop_a_semicolon_a_question_and_a_line_end() {
    for before in
        ["word ", "  word ", "End. word ", "End; word ", "End! word ", "End? word ", "(End.) word ", "“End.” word ", "one\nword ", "e.g.\nword "]
    {
        assert!(begins(before), "{before:?}");
    }
}

#[test]
fn no_sentence_begins_after_a_comma_an_ellipsis_an_initial_or_an_abbreviation() {
    for before in
        ["and word ", "End, word ", "End: word ", "wait.. word ", "J. word ", "e.g. word ", "(e.g. word ", "Mr. word ", "End.word ", "“word "]
    {
        assert!(!begins(before), "{before:?}");
    }
}

#[test]
fn a_word_of_caps_lock_or_of_two_capitals_is_mended() {
    for (word, wanted) in [("hELLO", "Hello"), ("tHE", "The"), ("TWo", "Two"), ("THe", "The"), ("éTÉ", "Été")] {
        assert_eq!(mended(word, "en-US").as_deref(), Some(wanted), "{word}");
    }
    for word in ["Two", "TWO", "hello", "iOS", "IDs", "GHz", "iPhone", "eBay", "ID", "aB", "TWoO", "McD", ""] {
        assert_eq!(mended(word, "en-US"), None, "{word}");
    }
}

#[test]
fn the_letters_of_a_language_are_paired_in_its_own_way() {
    for (language, word, wanted) in
        [("tr-TR", "tITLE", "Tıtle"), ("tr-TR", "iZMİR", "İzmir"), ("en-US", "tITLE", "Title"), ("el-GR", "λΌΓΟΣ", "Λόγος")]
    {
        assert_eq!(mended(word, language).as_deref(), Some(wanted), "{word} in {language}");
    }
    assert_eq!(mended("IJsland", "nl-NL"), None, "Dutch writes both letters of IJ as capitals");
    assert_eq!(mended("IJsland", "en-US").as_deref(), Some("Ijsland"));
}

#[test]
fn an_address_a_label_and_a_name_with_capitals_take_no_capital() {
    for (before, takes) in [
        ("word ", true),
        ("x ", true),
        ("a.", false),
        ("a)", false),
        ("www.", false),
        ("https:", false),
        ("me@", false),
        ("iPhone ", false),
        ("Word ", false),
    ] {
        let draft = draft(before);
        assert_eq!(may_take_capital(&draft, 0), takes, "{before:?}");
    }
}
