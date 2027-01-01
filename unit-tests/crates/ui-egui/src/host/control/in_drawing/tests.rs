use diacraft_testkit::fixtures::blank_session;
use serde_json::json;

use super::*;

/// A window with two drawings, and the one behind.
fn behind() -> (DiacraftApp, DrawingId) {
    let mut app = DiacraftApp::new(blank_session(), None);
    app.open_behind(blank_session()).unwrap();
    let id = app.drawings.open_with(2).unwrap();
    (app, id)
}

#[test]
fn a_request_names_a_drawing_behind_by_its_number_and_the_one_in_front_by_none() {
    let (app, id) = behind();
    for front in [None, Some(json!(null)), Some(json!(1))] {
        assert_eq!(app.drawing_behind(front.as_ref()), Ok(None), "{front:?}");
    }
    assert_eq!(app.drawing_behind(Some(&json!(2))), Ok(Some(id)));
    assert!(app.drawing_behind(Some(&json!(3))).unwrap_err().starts_with("No drawing 3 is open"));
    assert!(app.drawing_behind(Some(&json!("2"))).unwrap_err().contains("must be a whole number"));
}

/// The command that closes a drawing is the window's and takes the number in its own parameters: it is given it there, and is never told to show the drawing first.
#[test]
fn a_close_is_given_the_number_among_its_own_parameters() {
    let (_, id) = behind();
    assert_eq!(naming(id, &json!({"discard": true})), Ok(json!({"discard": true, "drawing": 2})));
    assert_eq!(naming(id, &json!({"drawing": null})), Ok(json!({"drawing": 2})));
    assert_eq!(naming(id, &json!({"drawing": 2})), Ok(json!({"drawing": 2})));
    let refused = naming(id, &json!({"drawing": 1, "discard": true})).unwrap_err();
    assert_eq!(refused, "`drawing` names drawing 2, and the parameters of `window.closeDrawing` name another one: name the drawing once.");
}

#[test]
fn a_paste_is_found_in_a_batch_and_in_a_run_of_another_document() {
    let pastes = |command: &str, params: Value| holds(command, &params, MOST_LEVELS, |id| PASTES.contains(&id));
    let batch = |command: &str| json!({"commands": [{"command": "page.add"}, {"command": command, "params": {}}]});
    assert!(pastes("edit.paste", json!({})) && pastes("master.paste", json!({})));
    assert!(pastes("command.batch", batch("edit.paste")) && !pastes("command.batch", batch("edit.copy")));
    assert!(pastes("document.run", json!({"document": "master:1", "command": "edit.paste"})));
    assert!(pastes("document.run", json!({"document": "drawing", "command": "command.batch", "params": batch("edit.paste")})));
    for odd in
        [json!(null), json!([]), json!({"commands": 5}), json!({"commands": [5, {"command": 5}]}), json!({"command": {"command": "edit.paste"}})]
    {
        assert!(!pastes("command.batch", odd.clone()) && !pastes("document.run", odd));
    }
    // However deep a request nests its commands, the look ends.
    let deep = (0..200).fold(json!({"command": "edit.paste"}), |inner, _| json!({"command": "document.run", "params": inner}));
    assert!(!pastes("document.run", deep));
}

#[test]
fn the_key_left_beside_the_drawing_is_kept_without_its_value() {
    let left = |params: Value| first_other_key(params.as_object().unwrap());
    assert_eq!(left(json!({"drawing": 2})), json!({}));
    assert_eq!(left(json!({"drawing": 2, "x": "a long text"})), json!({"x": null}));
}
