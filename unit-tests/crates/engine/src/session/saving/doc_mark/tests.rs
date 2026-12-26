use super::*;
use crate::memory::Budget;

/// The process counts the drawing once: the session's hold while the session has it, and the save's from the moment it goes.
#[test]
fn the_memory_of_a_drawing_goes_to_the_save_that_still_holds_it_when_the_last_state_goes() {
    let budget = Budget::private();
    let hold = Arc::new(budget.hold(0));
    let mark = Arc::new(DocMark::default());
    mark.leave_to(&hold, 700);
    let snapshot = Arc::clone(&mark);
    drop(mark);
    assert_eq!((hold.bytes(), budget.held()), (0, 0), "a state of the drawing is still held");
    drop(snapshot);
    assert_eq!((hold.bytes(), budget.held()), (700, 700));
    drop(hold);
    assert_eq!(budget.held(), 0, "the save is done with it");
}

#[test]
fn a_save_that_is_done_before_the_drawing_goes_leaves_nothing_behind() {
    let budget = Budget::private();
    let mark = DocMark::default();
    mark.leave_to(&Arc::new(budget.hold(0)), 700);
    drop(mark);
    assert_eq!(budget.held(), 0);
}
