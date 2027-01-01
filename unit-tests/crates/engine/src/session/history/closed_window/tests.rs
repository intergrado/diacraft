use std::sync::Arc;

use diacraft_doc::Document;

use super::*;
use crate::memory::Budget;

fn window(budget: &Budget, bytes: u64) -> Arc<ClosedWindow> {
    let state = State::fresh(Arc::new(Document::new_blank()));
    Arc::new(ClosedWindow {
        owner: DocId::Drawing,
        master: 1,
        mark: Default::default(),
        title: "Box".to_owned(),
        state,
        bytes,
        _memory: budget.hold(bytes),
    })
}

/// A step is charged for the window it keeps, in the direction it is in, and the window goes with it: from the history's bytes and from what the process holds. Catches a window that is held
/// for nothing after its step went, and one that a limit of bytes does not see.
#[test]
fn a_step_is_charged_for_its_window_and_lets_go_of_it() {
    let budget = Budget::private();
    let now = Arc::new(Document::new_blank());
    let mut history = History::with_limits(8, 1_000);
    history.record(Arc::from("Master Changes"), Arc::new(Document::new_blank()), 10);
    history.keep_window(history.made(), window(&budget, 600));
    assert_eq!((history.undo_bytes(), budget.held()), (610, 600));
    history.undo(Arc::clone(&now), 20).unwrap();
    assert_eq!((history.undo_bytes(), history.redo_bytes()), (0, 620));
    assert!(history.window_undone().is_some() && history.window_redone().is_none());
    history.redo(Arc::clone(&now), 10).unwrap();
    assert!(history.window_undone().is_none() && history.window_redone().is_some());
    // The next step is past the bytes allowed, so the oldest goes, and its window with it.
    history.record(Arc::from("Drawn"), now, 500);
    assert_eq!((history.undo_len(), history.undo_bytes(), budget.held()), (1, 500, 0));
}

/// A step that stands for one of a stencil's keeps the window of the stencil's master, and its charge in both directions. Catches bytes that an Undo loses.
#[test]
fn a_mark_with_a_window_keeps_its_charge_in_both_directions() {
    let budget = Budget::private();
    let now = Arc::new(Document::new_blank());
    let mut history = History::with_limits(8, 1_000);
    history.record_mark(Arc::from("Master Changes"), &now, &Arc::from("file-1"));
    history.keep_window(history.made(), window(&budget, 300));
    for _ in 0..2 {
        history.undo(Arc::clone(&now), 0).unwrap();
        assert_eq!((history.undo_bytes(), history.redo_bytes()), (0, 300));
        history.redo(Arc::clone(&now), 0).unwrap();
        assert_eq!((history.undo_bytes(), history.redo_bytes()), (300, 0));
    }
    history.let_go_of_marks("file-1", 1, 0);
    drop(history.take_cut());
    assert_eq!((history.total_bytes(), budget.held()), (0, 0));
}

#[test]
fn a_window_for_a_step_that_is_gone_is_not_kept() {
    let budget = Budget::private();
    let mut history = History::with_limits(8, 1_000);
    history.keep_window(1, window(&budget, 300));
    assert_eq!((history.total_bytes(), budget.held()), (0, 0));
}
