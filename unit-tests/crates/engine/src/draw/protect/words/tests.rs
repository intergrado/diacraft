use super::super::CLEAR_LOCK;
use super::super::Lock;
use super::*;

fn passed(id: u32, why: Why) -> Passed {
    Passed { id, name: format!("Sheet.{id}"), why }
}

/// The phases a flowchart keeps are told in one sentence, however many, with no word of a lock; beside shapes that a lock keeps it stands after theirs.
#[test]
fn the_last_phase_has_words_of_its_own_and_no_lock_to_clear() {
    let last = |id| passed(id, Why::LastPhase);
    assert_eq!(passed_words(&[last(4)], "deleted").unwrap(), LAST_PHASE);
    assert_eq!(passed_words(&[last(4), last(5)], "removed").unwrap(), LAST_PHASE);
    assert_eq!(refusal(&[last(4)], "deleted").message, LAST_PHASE);
    let both = [last(4), passed(7, Why::Own(Lock::Delete))];
    assert_eq!(passed_words(&both, "deleted").unwrap(), format!("Sheet.7 is locked against deletion, so it was not deleted. {LAST_PHASE}"));
    assert_eq!(refusal(&both, "deleted").message, format!("Sheet.7 is locked against deletion, so it was not deleted{CLEAR_LOCK}. {LAST_PHASE}"));
    assert_eq!(passed_words(&[], "deleted"), None);
}

/// Several shapes passed over are counted, the first five by name and the rest as a number.
#[test]
fn the_shapes_passed_over_are_said_for_two_and_a_thousand() {
    let many = |n: u32| (1..=n).map(|id| passed(id, Why::Own(Lock::Delete))).collect::<Vec<_>>();
    let start = |n: u32| {
        format!("{n} shapes were not deleted, as their locks say: Sheet.1 (is locked against deletion), Sheet.2 (is locked against deletion)")
    };
    assert_eq!(passed_words(&many(2), "deleted").unwrap(), start(2));
    let words = passed_words(&many(1_000), "deleted").unwrap();
    assert!(words.starts_with(&start(1_000)) && words.ends_with("Sheet.5 (is locked against deletion), and 995 more"), "{words}");
}
