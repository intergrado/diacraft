use crate::app::DiacraftApp;
use diacraft_testkit::fixtures::blank_session;
use serde_json::json;

#[test]
fn the_state_lists_every_drawing_with_its_name_its_changes_and_its_views() {
    let mut app = DiacraftApp::new(blank_session(), None);
    app.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    app.execute("window.newView", &json!({})).unwrap();
    assert_eq!(
        app.window_state()["drawings"],
        json!({"active": 1, "list": [{"drawing": 1, "title": "Drawing1", "unsaved": true, "views": [1, 2]}]}),
        "one drawing"
    );
    app.add_drawing(blank_session()).unwrap();
    let state = app.window_state();
    assert_eq!(
        state["drawings"],
        json!({"active": 2, "list": [
            {"drawing": 1, "title": "Drawing1", "unsaved": true, "views": [1, 2]},
            {"drawing": 2, "title": "Drawing2", "unsaved": false, "views": [3]},
        ]})
    );
    assert_eq!(state["views"]["list"].as_array().map(Vec::len), Some(1), "`views` holds the windows of the drawing in front: {}", state["views"]);
    assert_eq!(state["views"]["list"][0]["drawing"], 2);
    assert_eq!(state["views"]["arrangement"], "tabs");
    assert_eq!(state["views"]["list"][0]["document"], "drawing");
}

/// While a parked drawing is worked on, the list says of each drawing what is its own, and the one in front stays named so.
#[test]
fn the_list_is_right_while_a_drawing_behind_is_worked_on() {
    let mut app = DiacraftApp::new(blank_session(), None);
    let first = app.drawings.front().unwrap();
    app.add_drawing(blank_session()).unwrap();
    app.add_drawing(blank_session()).unwrap();
    let before = app.drawings_state();
    let during = app.in_drawing(first, |app| (app.drawings_state(), app.window_state()["views"]["list"][0]["drawing"].clone())).unwrap();
    assert_eq!(during, (before.clone(), json!(1)));
    assert_eq!(app.drawings_state(), before);
}
