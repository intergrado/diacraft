use super::*;
use crate::app::DiacraftApp;
use diacraft_testkit::fixtures::blank_session;
use serde_json::json;

fn set() -> Drawings {
    Drawings::new(true)
}

#[test]
fn a_window_starts_with_one_drawing_in_front() {
    let set = set();
    assert_eq!(set.order().ids().len(), 1);
    assert_eq!((set.held(), set.held_number(), set.number()), (set.front(), Some(1), 1));
    assert_eq!(Drawings::new(false).number(), 0, "no document is no Drawing1");
}

/// Every cache of the window is kept for a generation, so two drawings of a run never have the same: not two that are open together, and not one that took the place of another.
#[test]
fn two_new_drawings_have_two_generations() {
    let mut app = DiacraftApp::new(blank_session(), None);
    let mut seen = vec![app.ui.generation];
    let first = app.drawings.front().unwrap();
    app.add_drawing(blank_session()).unwrap();
    seen.push(app.ui.generation);
    // A new drawing in the place of the second, then one in the place of the first: each adds one to what it had when the drawings count for themselves.
    app.execute("file.new", &json!({})).unwrap();
    seen.push(app.ui.generation);
    app.switch_drawing(first).unwrap();
    assert_eq!(app.ui.generation, seen[0], "the first drawing has its own again");
    app.execute("file.new", &json!({})).unwrap();
    seen.push(app.ui.generation);
    let mut different = seen.clone();
    different.sort_unstable();
    different.dedup();
    assert_eq!(different.len(), 4, "a generation was given twice: {seen:?}");
}

#[test]
fn the_ids_of_views_are_never_shared() {
    let mut app = DiacraftApp::new(blank_session(), None);
    let first = app.drawings.front().unwrap();
    app.execute("window.newView", &json!({})).unwrap();
    app.add_drawing(blank_session()).unwrap();
    app.execute("window.newView", &json!({})).unwrap();
    app.switch_drawing(first).unwrap();
    app.execute("window.newView", &json!({})).unwrap();
    let state = app.drawings_state();
    assert_eq!(state["list"][0]["views"], json!([1, 2, 5]), "{state}");
    assert_eq!(state["list"][1]["views"], json!([3, 4]), "{state}");
}

/// The number in a drawing's name goes on from the last one given, over all drawings of the run.
#[test]
fn an_unnamed_drawing_takes_the_next_number_of_the_window() {
    let mut app = DiacraftApp::new(blank_session(), None);
    let first = app.drawings.front().unwrap();
    app.add_drawing(blank_session()).unwrap();
    assert_eq!(app.drawing_name(), "Drawing2");
    app.switch_drawing(first).unwrap();
    assert_eq!(app.drawing_name(), "Drawing1");
    app.execute("file.new", &json!({})).unwrap();
    assert_eq!(app.drawing_name(), "Drawing3", "and not a second Drawing2");
}

#[test]
fn a_copy_that_cannot_be_taken_is_told_once() {
    let mut set = set();
    let first = set.front().unwrap();
    let second = set.next_id().unwrap();
    assert!(set.is_new_refusal(first, 4), "the person was not told");
    assert!(!set.is_new_refusal(first, 4), "and is not told again at the next switch");
    assert!(set.is_new_refusal(first, 5), "a newer copy is another");
    assert!(set.is_new_refusal(second, 5), "and so is one of another drawing");
}

#[test]
fn the_ids_of_views_end_and_do_not_begin_again() {
    let mut set = set();
    set.view = u32::MAX - 1;
    assert_eq!(set.next_view(), Some(u32::MAX));
    assert_eq!((set.next_view(), set.next_view()), (None, None));
}
