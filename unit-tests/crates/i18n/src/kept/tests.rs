//! The reasons looked up last: how many are kept, which one is let go, and when all are.

use super::*;

fn catalogs(text: &str) -> &'static Catalogs {
    Box::leak(Box::new(Catalogs::from_owned("de", text)))
}

#[test]
fn the_answer_not_asked_for_the_longest_is_let_go_when_there_is_no_room() {
    let mut kept = Kept::new();
    for at in 0..MAX_KEPT_REASONS {
        assert_eq!(kept.get(&at.to_string()), None);
        kept.put(&at.to_string(), "x");
    }
    assert_eq!(kept.get("0").as_deref(), Some("x"), "asked for again");
    assert_eq!(kept.get("one more"), None);
    kept.put("one more", "y");
    assert_eq!(kept.answers.len(), MAX_KEPT_REASONS);
    assert!(kept.answers.contains_key("0") && kept.answers.contains_key("one more"));
    assert!(!kept.answers.contains_key("1"));
}

#[test]
fn the_answers_of_another_language_and_of_other_catalogs_are_let_go() {
    let (first, second) = (catalogs("\tPage\tSeite\n"), catalogs("\tPage\tBlatt\n"));
    let german = first.lang("de").unwrap_or(Lang::EN);
    let mut kept = Kept::new();
    let mut held_after = |catalogs: &'static Catalogs, language: Lang| {
        kept.hold_for(catalogs, language);
        let held = kept.answers.len();
        kept.put("the page is gone", "x");
        held
    };
    assert_eq!(held_after(first, german), 0);
    assert_eq!(held_after(first, german), 1);
    assert_eq!(held_after(first, Lang::EN), 0);
    assert_eq!(held_after(second, Lang::EN), 0);
}

#[test]
fn a_text_past_the_bytes_of_a_reason_is_not_kept() {
    let catalogs = catalogs("\tPage\tSeite\n");
    let long = "x".repeat(MAX_REASON_BYTES + 1);
    assert_eq!(answer(catalogs, Lang::EN, &long), long);
    assert!(KEPT.lock().unwrap_or_else(PoisonError::into_inner).answers.is_empty());
}
