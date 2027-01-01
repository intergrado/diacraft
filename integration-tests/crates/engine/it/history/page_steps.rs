//! A change of the page on view as a step of the history, Go To Page: the step holds no change of the drawing, and its Undo answers the page that was
//! on view, with nothing selected.

use diacraft_engine::history::Selected;
use diacraft_engine::{History, Session};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{drop_shape, id_of};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// A drawing of two pages, the second one new, and the two pages' `ID`s.
fn two_pages() -> (Session, u32, u32) {
    let mut s = blank_session();
    let first = s.document().unwrap().pages.get(0).unwrap().id;
    let second = id_of(&run(&mut s, "page.add", json!({})));
    (s, first, second)
}

fn label(s: &Session) -> Option<String> {
    s.history().and_then(History::next_undo_label).map(str::to_owned)
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

fn answer(s: &mut Session, cmd: &str) -> Value {
    run(s, cmd, json!({}))
}

#[test]
fn a_change_of_page_is_a_step_that_changes_nothing_in_the_drawing() {
    let (mut s, first, second) = two_pages();
    let (before, revision, dirty, version) = (steps(&s), s.revision(), s.is_dirty(), s.document_version());
    s.note_page_shown(first, second);
    assert_eq!((steps(&s), label(&s).as_deref()), (before + 1, Some("Go To Page")));
    assert_eq!((s.revision(), s.is_dirty()), (revision, dirty), "no change of the drawing");
    assert!(s.document_version().ptr_eq(&version), "the very document");
    assert_eq!(answer(&mut s, "edit.undo"), json!({"label": "Go To Page", "selected": [], "page": first}));
    assert!(s.document_version().ptr_eq(&version), "after the Undo");
    assert_eq!(answer(&mut s, "edit.redo"), json!({"label": "Go To Page", "selected": [], "page": second}));
    assert!(s.document_version().ptr_eq(&version), "after the Redo");
    assert_eq!(steps(&s), before + 1);
}

#[test]
fn a_page_that_is_not_there_or_no_change_of_page_is_no_step() {
    let (mut s, first, second) = two_pages();
    let before = steps(&s);
    for (from, to) in [(first, 99), (99, first), (second, second), (99, 98)] {
        s.note_page_shown(from, to);
        assert_eq!(steps(&s), before, "from {from} to {to}");
    }
    s.execute("page.delete", &json!({"id": second})).unwrap();
    let before = steps(&s);
    s.note_page_shown(first, second);
    assert_eq!(steps(&s), before, "a page that is gone");
}

#[test]
fn a_change_of_page_ends_the_redo_steps() {
    let (mut s, first, second) = two_pages();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    s.execute("shape.move", &json!({"ids": [shape], "dx": 1.0, "dy": 0.0, "page": first})).unwrap();
    answer(&mut s, "edit.undo");
    assert_eq!(s.history().unwrap().redo_len(), 1, "the fixture: a step to redo");
    s.note_page_shown(first, second);
    assert_eq!(s.history().unwrap().redo_len(), 0);
}

/// What the step was recorded with stays: the window tells a step what was selected once it is made, and says it of none of these.
#[test]
fn what_a_change_of_page_was_recorded_with_is_not_told_over() {
    let (mut s, first, second) = two_pages();
    let earlier = s.step_mark().unwrap();
    s.note_page_shown(first, second);
    for step in s.step_mark().unwrap().since(&earlier) {
        s.note_selection(step, Some(Selected::of(second, &[7])), Some(Selected::of(first, &[8])));
    }
    assert_eq!(answer(&mut s, "edit.undo"), json!({"label": "Go To Page", "selected": [], "page": first}));
    assert_eq!(answer(&mut s, "edit.redo"), json!({"label": "Go To Page", "selected": [], "page": second}));
}

#[test]
fn twelve_hundred_changes_of_page_keep_the_history_at_its_limit_and_the_count_right() {
    let (mut s, first, second) = two_pages();
    // A new page shares its sheet with the page it was made from, and the kept count takes it for new until the count is made whole again, as a save makes it.
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path": dir.path("two.diacraft")}));
    assert_eq!(s.model_held(), s.model_held_exact(), "the fixture: the counts agree before the changes of page");
    for turn in 0..1_200u32 {
        let (from, to) = if turn % 2 == 0 { (first, second) } else { (second, first) };
        s.note_page_shown(from, to);
    }
    let history = s.history().unwrap();
    assert_eq!((history.undo_len(), history.next_undo_label()), (History::DEFAULT_LIMIT, Some("Go To Page")));
    assert_eq!(s.model_held(), s.model_held_exact(), "the kept count and the count made whole agree");
}
