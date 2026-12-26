use super::*;

/// Values that have a form, and values that have not.
#[track_caller]
fn check(form: Form, good: &[&str], bad: &[&str]) {
    for value in good {
        assert!(form.fits(value), "{form:?}: {value:?}");
    }
    for value in bad {
        assert!(!form.fits(value), "{form:?}: {value:?}");
    }
}

#[test]
fn a_value_has_the_form_that_the_schema_asks_for() {
    check(Form::Text, &["", " ", "any thing <at> all"], &[]);
    check(Form::Address, &["", "##WebService", "http://example.com/a b", "://"], &[]);
    check(Form::Yes, &["true", "false", "1", "0", " true\n"], &["", "maybe", "True", "yes", "2", "\u{a0}true"]);
    check(Form::Whole, &["0", "1", "-1", "+07", "99999999999999999999999", " 3 "], &["", "two", "1.0", "1e3", "-", "+-1", "1 2", "\u{661}"]);
    check(Form::Int, &["0", "-2147483648", "2147483647", "+5"], &["", "2147483648", "x", "1.5"]);
    let word = Form::Word(&["None", "One"]);
    check(word, &["None", "One"], &["", "Some", "none", " None"]);
    check(Form::Id, &["a", "_1", "a.b-c", "\u{e9}t\u{e9}", " a "], &["", "1a", "a b", "a:b", "-a"]);
    check(Form::Bare(Kind::Any), &["a", " a "], &["", "p:a", "a b"]);
    for form in [Form::Closed(Kind::Any), Form::Open(None), Form::Open(Some(Kind::Item))] {
        check(form, &["a", "p:a", "\ta "], &["", ":", "p:", ":a", "p:q:a", "a b", "1:a"]);
    }
}

#[test]
fn two_values_may_say_the_same_in_other_words() {
    assert!(Form::Yes.says_the_same("true", " 1 ") && !Form::Yes.says_the_same("true", "0"));
    assert!(!Form::Yes.says_the_same("maybe", "maybe"), "neither says anything");
    for (one, other) in [("1", "+1"), ("01", "1"), ("0", "-0"), ("-7", "-007"), ("00", "0")] {
        assert!(Form::Whole.says_the_same(one, other) && Form::Int.says_the_same(other, one), "{one} {other}");
    }
    for (one, other) in [("1", "-1"), ("10", "1"), ("", ""), ("x", "x")] {
        assert!(!Form::Whole.says_the_same(one, other), "{one} {other}");
    }
    assert!(Form::Address.says_the_same("##WebService", " ##WebService "));
    assert!(Form::Text.says_the_same("a", "a") && !Form::Text.says_the_same("a", "a "));
    assert!(!Form::Word(&["None"]).says_the_same("None", "none"));
}

#[test]
fn only_a_closed_reference_leads_somewhere() {
    assert_eq!(Form::Bare(Kind::Data).leads_to(), Some(Kind::Data));
    assert_eq!(Form::Closed(Kind::Message).leads_to(), Some(Kind::Message));
    for form in [Form::Open(Some(Kind::Item)), Form::Id, Form::Text, Form::Word(&["None"])] {
        assert_eq!(form.leads_to(), None, "{form:?}");
    }
}

/// Every text of up to three characters out of a blank, the signs, three digits and a letter, against every other: a whole number says the same as itself, and two say the same just when they are one number.
/// What is none says the same as nothing.
#[test]
fn every_short_whole_number_says_the_same_as_itself_and_as_each_that_is_one_with_it() {
    let characters = [' ', '+', '-', '0', '1', '9', 'x'];
    let mut texts = vec![String::new()];
    let mut begin = 0;
    for _ in 0..3 {
        let end = texts.len();
        for at in begin..end {
            texts.extend(characters.map(|character| format!("{}{character}", texts[at])));
        }
        begin = end;
    }
    let numbers: Vec<Option<i32>> = texts.iter().map(|text| text.trim_matches(BLANKS).parse().ok()).collect();
    for (one, first) in texts.iter().zip(&numbers) {
        assert_eq!((Form::Whole.fits(one), Form::Int.fits(one)), (first.is_some(), first.is_some()), "{one:?}");
        for (other, second) in texts.iter().zip(&numbers) {
            let is_one = first.is_some() && first == second;
            assert_eq!((Form::Whole.says_the_same(one, other), Form::Int.says_the_same(one, other)), (is_one, is_one), "{one:?} {other:?}");
        }
    }
    assert_eq!(texts.len(), 1 + 7 + 49 + 343);
}
