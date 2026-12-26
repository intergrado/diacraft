use diacraft_testkit::fixtures::blank_session;
use serde_json::json;

use super::*;

/// A window with three drawings, each changed where `changed` says so, and the middle one in front.
fn app(changed: [bool; 3]) -> (DiacraftApp, [DrawingId; 3]) {
    let mut app = DiacraftApp::new(blank_session(), None);
    let first = app.drawings.front().unwrap();
    let (second, third) = (app.add_drawing(blank_session()).unwrap(), app.add_drawing(blank_session()).unwrap());
    let ids = [first, second, third];
    for (id, _) in ids.into_iter().zip(changed).filter(|(_, changed)| *changed) {
        app.switch_drawing(id).unwrap();
        change(&mut app);
    }
    app.switch_drawing(second).unwrap();
    (app, ids)
}

fn change(app: &mut DiacraftApp) {
    app.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
}

#[test]
fn the_front_is_asked_about_before_any_drawing_behind() {
    let (app, _) = app([true, true, true]);
    assert_eq!(app.asked_behind(&Then::Close), None, "the one in front has something to ask about");
    let (app, [first, ..]) = self::app([true, false, true]);
    assert_eq!(app.asked_behind(&Then::Close), Some(first), "then the first of the row");
    let (app, [.., third]) = self::app([false, false, true]);
    assert_eq!(app.asked_behind(&Then::Close), Some(third));
    let (app, _) = self::app([false, false, false]);
    assert_eq!(app.asked_behind(&Then::Close), None);
}

/// What closes or replaces one drawing asks about no other.
#[test]
fn a_close_of_one_drawing_asks_about_that_one_alone() {
    let (mut app, [first, second, third]) = app([true, false, false]);
    assert_eq!(app.asked_behind(&Then::CloseDrawing(second)), None);
    assert_eq!(app.asked_behind(&Then::CloseDrawing(third)), None);
    assert_eq!(app.asked_behind(&Then::New), None);
    assert_eq!(app.asked_behind(&Then::CloseDrawing(first)), Some(first));
    app.bring_the_drawing_asked_about(&Then::CloseDrawing(first)).unwrap();
    assert_eq!((app.drawings.front(), app.asked_behind(&Then::CloseDrawing(first))), (Some(first), None), "it is on view now");
}

/// A close that waits for a file asks again when any of the drawings was edited meanwhile, and not when one only came to the front.
#[test]
fn the_revisions_tell_of_an_edit_in_any_drawing() {
    let (mut app, [first, second, third]) = app([true, false, false]);
    let before = app.drawing_revisions();
    assert_eq!(before.iter().map(|(id, _)| *id).collect::<Vec<_>>(), [first, second, third]);
    app.switch_drawing(third).unwrap();
    assert_eq!(app.drawing_revisions(), before, "a switch is no edit");
    change(&mut app);
    app.switch_drawing(second).unwrap();
    assert_ne!(app.drawing_revisions(), before);
}
