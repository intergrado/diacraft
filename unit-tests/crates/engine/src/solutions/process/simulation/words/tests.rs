use super::*;

/// A name with a line end, an escape and a mark that turns the writing direction, as a file or a program may send one.
const HOSTILE: &str = "a\nb\u{1b}[31m\u{202e}";

#[test]
fn each_name_that_a_refusal_repeats_is_fit_for_a_message() {
    let name = || HOSTILE.to_owned();
    for problem in [
        Problem::NoScenario(name()),
        Problem::Output(name()),
        Problem::NameTaken(name()),
        Problem::Inherited { name: name(), by: "Today".to_owned() },
        Problem::Inherited { name: "Today".to_owned(), by: name() },
    ] {
        let words = refusal(problem.clone());
        assert!(!words.chars().any(|c| c.is_control() || c == '\u{202e}'), "{problem:?}: {words:?}");
        assert!(words.contains(&shown(HOSTILE)), "{problem:?}: {words}");
    }
}

#[test]
fn a_refusal_of_plain_names_or_of_none_says_what_it_says() {
    for problem in [Problem::NoScenario("S9".to_owned()), Problem::Output("Results of Today".to_owned()), Problem::Twice(3), Problem::WarmUp] {
        assert_eq!(refusal(problem.clone()), problem.to_string());
    }
}

#[test]
fn a_very_long_name_is_cut_short() {
    let words = refusal(Problem::NoScenario("x".repeat(5000)));
    assert!(words.chars().count() < 200, "{words}");
}
