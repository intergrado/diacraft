use diacraft_doc::Document;

use super::*;

/// A history of 8 steps with these, the oldest first: an edit of the drawing, a mark of `one`, an edit with a mark of `one`, a mark of `two`, a mark of `one`.
fn history(now: &Arc<Document>) -> History {
    let (one, two) = (Arc::from("one"), Arc::from("two"));
    let mut history = History::with_limits(8, u64::MAX);
    history.record(Arc::from("Drawn"), Arc::new(Document::new_blank()), 0);
    history.record_mark(Arc::from("First"), now, &one);
    history.record(Arc::from("Both"), Arc::new(Document::new_blank()), 0);
    assert!(history.mark_step(history.made(), &one));
    history.record_mark(Arc::from("Other"), now, &two);
    history.record_mark(Arc::from("Last"), now, &one);
    history
}

fn names(history: &History) -> (Vec<&str>, Vec<&str>) {
    (history.undo_labels().collect(), history.redo_labels().collect())
}

#[test]
fn a_mark_holds_no_change_of_the_drawing_and_says_which_stencil_steps_with_it() {
    let now = Arc::new(Document::new_blank());
    let mut history = history(&now);
    assert_eq!(history.marks().into_iter().collect::<Vec<_>>(), [(Arc::<str>::from("one"), (3, 0)), (Arc::<str>::from("two"), (1, 0))]);
    for (stencil, changes) in [(Some("one"), false), (Some("two"), false), (Some("one"), true), (Some("one"), false), (None, true)] {
        assert_eq!((history.next_mark(true).map(|id| &**id), history.next_changes_drawing(true)), (stencil, changes));
        let (_, doc) = history.undo(Arc::clone(&now), 0).unwrap();
        assert_eq!(Arc::ptr_eq(&doc, &now), !changes, "an undo of a mark gives the very document back");
        assert_eq!((history.next_mark(false).map(|id| &**id), history.next_changes_drawing(false)), (stencil, changes), "and the redo step has it");
    }
    assert_eq!((history.next_mark(true), history.next_changes_drawing(true)), (None, false), "no step");
    assert_eq!(history.marks().into_values().collect::<Vec<_>>(), [(0, 3), (0, 1)]);
}

#[test]
fn the_oldest_marks_go_first_and_a_step_that_changed_the_drawing_stays_without_its_mark() {
    let now = Arc::new(Document::new_blank());
    let mut undone = history(&now);
    undone.let_go_of_marks("one", 2, 9);
    assert_eq!(names(&undone).0, ["Last", "Other", "Both", "Drawn"]);
    assert_eq!(undone.marks().into_values().collect::<Vec<_>>(), [(1, 0), (1, 0)], "the edit has lost its mark");
    assert_eq!(undone.take_cut().len(), 1, "one step went");

    let mut redone = history(&now);
    while redone.undo(Arc::clone(&now), 0).is_some() {}
    redone.let_go_of_marks("one", 0, 1);
    assert_eq!(names(&redone).1, ["Drawn", "First", "Both", "Other"], "the farthest of the redo steps goes");
}

#[test]
fn letting_go_of_the_oldest_steps_takes_no_more_than_there_are_and_their_bytes_with_them() {
    let mut history = History::with_limits(8, u64::MAX);
    for bytes in [1, 10, 100] {
        history.record(Arc::from("Edit"), Arc::new(Document::new_blank()), bytes);
    }
    history.undo(Arc::new(Document::new_blank()), 1_000).unwrap();
    history.let_go_of_oldest(1, 0);
    assert_eq!((history.undo_len(), history.undo_bytes(), history.redo_bytes()), (1, 10, 1_000));
    history.let_go_of_oldest(5, 5);
    assert_eq!((history.undo_len(), history.redo_len(), history.total_bytes()), (0, 0, 0));
    assert_eq!(history.take_cut().len(), 3);
}

#[test]
fn a_step_that_is_marked_takes_no_second_mark_and_one_that_is_gone_none() {
    let now = Arc::new(Document::new_blank());
    let mut history = history(&now);
    let two = Arc::from("two");
    assert!(!history.mark_step(3, &two), "it stands for a step of `one`");
    assert!(!history.mark_step(99, &two));
    assert!(history.mark_step(1, &two));
}

/// The names of the steps made since a count, of those still held. Catches a count by the number of steps held, which does not move at the limit.
#[test]
fn the_steps_made_since_a_count_are_told_at_the_limit_too() {
    let mut history = History::with_limits(8, u64::MAX);
    for _ in 0..8 {
        history.record(Arc::from("Old"), Arc::new(Document::new_blank()), 0);
    }
    let made = history.made();
    assert!(history.labels_since(made).is_empty());
    history.record(Arc::from("New"), Arc::new(Document::new_blank()), 0);
    assert_eq!((history.undo_len(), history.labels_since(made)), (8, vec![Arc::from("New")]));
    for _ in 0..10 {
        history.record(Arc::from("Newer"), Arc::new(Document::new_blank()), 0);
    }
    assert_eq!(history.labels_since(made).len(), 8);
}

#[test]
fn a_step_of_a_stencil_is_folded_into_no_other() {
    let now = Arc::new(Document::new_blank());
    let mut history = history(&now);
    let newest = Arc::clone(history.next_undo_document().unwrap());
    assert!(!history.join_newest(&newest));
    history.record(Arc::from("Dialog"), Arc::clone(&now), 0);
    assert!(!history.join_newest(&now), "nor is another folded into it");
    history.record(Arc::from("More"), Arc::clone(&now), 0);
    assert!(history.join_newest(&now));
}

#[test]
fn one_of_the_two_lists_lets_go_of_what_it_has_more() {
    assert_eq!(
        (surplus(3, 3), surplus(5, 3), surplus(3, 5), surplus(0, usize::MAX), surplus(usize::MAX, 0)),
        ((0, 0), (2, 0), (0, 2), (0, usize::MAX), (usize::MAX, 0))
    );
}
