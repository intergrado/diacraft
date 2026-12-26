use diacraft_testkit::fixtures::blank_session;

use super::*;

/// A window with two drawings, the second in front, and a second window of the first one. The windows are 1, 2 and 3: the first drawing has 1 and 3.
fn app() -> (DiacraftApp, DrawingId, DrawingId) {
    let mut app = DiacraftApp::new(blank_session(), None);
    let first = app.drawings.front().unwrap();
    let second = app.add_drawing(blank_session()).unwrap();
    app.switch_drawing(first).unwrap();
    app.execute("window.newView", &json!({})).unwrap();
    app.switch_drawing(second).unwrap();
    (app, first, second)
}

fn change(app: &mut DiacraftApp) {
    app.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
}

/// The windows of each drawing, in the order of the row.
fn windows(app: &DiacraftApp) -> Vec<Vec<u64>> {
    let list = app.drawings_state()["list"].clone();
    let ids = |drawing: &serde_json::Value| drawing["views"].as_array().unwrap().iter().map(|view| view.as_u64().unwrap()).collect();
    list.as_array().unwrap().iter().map(ids).collect()
}

/// The cross of a tab of a drawing behind: one of its windows closes, whichever of them is the drawing's own front, and the drawing in front stays there.
#[test]
fn a_window_of_a_drawing_behind_closes_and_the_front_stays() {
    for (closed, left) in [(1, 3), (3, 1)] {
        let (mut app, _, second) = app();
        app.close_window_of_person(&Context::default(), closed);
        assert_eq!((windows(&app), app.drawings.front()), (vec![vec![left], vec![2]], Some(second)));
        assert!(!app.prompt_open());
    }
}

#[test]
fn the_last_window_of_a_saved_drawing_behind_closes_it_out_of_sight() {
    let (mut app, _, second) = app();
    let ctx = Context::default();
    app.close_window_of_person(&ctx, 3);
    app.close_window_of_person(&ctx, 1);
    assert_eq!((windows(&app), app.drawings.front()), (vec![vec![2]], Some(second)));
}

#[test]
fn the_last_window_of_a_changed_drawing_behind_brings_it_to_the_front_and_asks() {
    let (mut app, first, second) = app();
    let ctx = Context::default();
    app.close_window_of_person(&ctx, 3);
    app.switch_drawing(first).unwrap();
    change(&mut app);
    app.switch_drawing(second).unwrap();
    app.close_window_of_person(&ctx, 1);
    assert_eq!((app.drawings.front(), app.saving.asking.clone()), (Some(first), Some(Then::CloseDrawing(first))));
    app.saving.asking = None;
    // Answered: it goes, and the one that was in front comes back.
    app.close_drawing_of_person(first);
    assert_eq!((windows(&app), app.drawings.front()), (vec![vec![2]], Some(second)));
}

#[test]
fn a_window_that_is_not_there_closes_nothing() {
    let (mut app, ..) = app();
    app.close_window_of_person(&Context::default(), 9);
    assert_eq!(windows(&app), [vec![1, 3], vec![2]]);
}

/// With no drawing open there is no window to close, and nothing is asked.
#[test]
fn close_does_nothing_with_no_drawing() {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    let ctx = Context::default();
    app.close_front_window(&ctx);
    app.close_front_drawing(&ctx);
    assert_eq!((app.close_drawing_verdict(), app.prompt_open(), app.notice()), (Err("no document open".to_owned()), false, None));
    assert_eq!(app.ui.backstage, None);
}

/// A close that comes late, for a drawing that is gone by then, says so and closes no other.
#[test]
fn a_close_of_a_drawing_that_is_gone_closes_no_other() {
    let (mut app, first, _) = app();
    app.close_drawing(first).unwrap();
    change(&mut app);
    app.ask_then(&Context::default(), Then::CloseDrawing(first));
    assert_eq!((app.prompt_open(), app.notice()), (false, Some("That drawing is not open.")));
    assert_eq!(windows(&app), [[2]]);
}
