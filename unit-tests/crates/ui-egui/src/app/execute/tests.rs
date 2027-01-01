use diacraft_engine::Session;
use serde_json::{Value, json};

use super::*;

/// The notice a batch of `steps` with the answers `results` leaves.
fn notice_of(steps: Value, results: Value) -> Option<String> {
    let mut app = DiacraftApp::new(Session::new(), None);
    app.notes_of("command.batch", &json!({"commands": steps}), &json!({"results": results}));
    app.notice().map(str::to_owned)
}

fn step(command: &str) -> Value {
    json!({"command": command})
}

#[test]
fn a_warning_of_an_odg_drawing_from_a_step_of_a_batch_is_the_notice() {
    let said = notice_of(
        json!([step("shape.drop"), step("shape.move")]),
        json!([{"warnings": ["A connector of this kind is not written to an .odg file."]}, {}]),
    );
    assert_eq!(said.as_deref(), Some("A connector of this kind is not written to an .odg file."));
}

#[test]
fn a_step_of_a_batch_in_a_batch_is_read_like_any_other() {
    let inner = json!({"commands": [step("shape.drop")]});
    let said =
        notice_of(json!([{"command": "command.batch", "params": inner}]), json!([{"results": [{"warnings": ["Not written to an .odg file."]}]}]));
    assert_eq!(said.as_deref(), Some("Not written to an .odg file."));
}

#[test]
fn the_first_words_of_a_batch_are_shown_with_how_many_more_there_were() {
    let locked = json!({"locked": [1], "says": "A lock kept a shape where it was."});
    let said = notice_of(
        json!([step("shape.move_by"), step("shape.drop"), step("shape.move_by")]),
        json!([locked, {"warnings": ["Not written to an .odg file."]}, {}]),
    );
    assert_eq!(said.as_deref(), Some("A lock kept a shape where it was. (and 1 more)"));
}

#[test]
fn long_words_of_a_batch_are_cut_and_the_count_stays() {
    let long = "x".repeat(2000);
    let locked = json!({"locked": [1], "says": long});
    let said = notice_of(json!([step("shape.move_by"), step("shape.move_by")]), json!([locked.clone(), locked])).unwrap();
    assert!(said.ends_with("\u{2026} (and 1 more)"), "{said}");
}

#[test]
fn a_batch_whose_steps_say_nothing_leaves_no_notice() {
    assert_eq!(notice_of(json!([step("shape.move_by")]), json!([{}])), None);
    // Answers that do not fit the steps are passed over.
    assert_eq!(notice_of(json!(null), json!([{"says": "x"}])), None);
    assert_eq!(notice_of(json!([{"params": {}}]), json!([{}])), None);
}

/// The Shape Data window enters a value with `shapedata.set`, whose answer says why a change of an event's type took its trigger.
#[test]
fn the_notes_of_a_value_entered_into_shape_data_are_the_notice() {
    let mut app = DiacraftApp::new(Session::new(), None);
    let words = "This type of event has no Timer trigger. The trigger is now None.";
    app.notes_of("shapedata.set", &json!({}), &json!({"notes": [words]}));
    assert_eq!(app.notice(), Some(words));
}

/// What a drain part says as it joins another is the notice, and the notes of any other drop are not.
#[test]
fn the_notes_of_a_part_that_joined_another_are_the_notice() {
    let words = "Vent Tee has no 6 in size. It joined at 2 in: put a Reducer between the two.";
    let fitted = json!({"end": 0, "to": 1, "to_end": 1, "size": "2 in", "swapped": false});
    for (command, answer) in [
        ("shape.drop", json!({"fitted": fitted, "notes": [words]})),
        ("shape.move", json!({"fitted": [fitted], "notes": [words]})),
        ("connector.reconnect", json!({"notes": [words]})),
    ] {
        let mut app = DiacraftApp::new(Session::new(), None);
        app.notes_of(command, &json!({}), &answer);
        assert_eq!(app.notice(), Some(words), "{command}");
    }
    let mut app = DiacraftApp::new(Session::new(), None);
    app.notes_of("shape.drop", &json!({}), &json!({"notes": [words]}));
    assert_eq!(app.notice(), None, "a drop that joined nothing");
}

/// A new flow that is no sequence flow says its kind, whether the Connector tool or AutoConnect drew it. A sequence flow, a plain connector and any other command say nothing.
#[test]
fn a_new_flow_that_is_no_sequence_flow_says_its_kind() {
    let message = "Drawn as a message flow, since the two shapes are in different pools.";
    for (command, flow, words) in [
        ("connector.add", json!("message"), Some(message)),
        ("connector.autoconnect", json!("message"), Some(message)),
        ("connector.add", json!("association"), Some("Drawn as an association.")),
        ("connector.autoconnect", json!("association"), Some("Drawn as an association.")),
        ("connector.add", json!("sequence"), None),
        ("connector.autoconnect", json!(null), None),
        ("shape.move", json!("message"), None),
    ] {
        let mut app = DiacraftApp::new(Session::new(), None);
        app.notes_of(command, &json!({}), &json!({"flow": flow}));
        assert_eq!(app.notice(), words, "{command} {flow}");
    }
}

/// What the file would lose is worth more to a person than the kind of the flow.
#[test]
fn a_warning_of_an_odg_drawing_stays_over_the_kind_of_a_new_flow() {
    let mut app = DiacraftApp::new(Session::new(), None);
    let warning = "A connector of this kind is not written to an .odg file.";
    app.notes_of("connector.add", &json!({}), &json!({"flow": "message", "warnings": [warning]}));
    assert_eq!(app.notice(), Some(warning));
}

/// Reverse Ends says which flow it left because BPMN does not allow it the other way round, and is quiet when it turned them all.
#[test]
fn a_flow_that_reverse_ends_left_as_it_was_is_the_notice() {
    let says = "Reversed shape 4. The BPMN flow 5 was not reversed. No sequence flow leads into a start event.";
    let forbidden = json!([{"id": 5, "reason": "into_start"}]);
    for (answer, words) in [(json!({"says": says, "forbidden": forbidden}), Some(says)), (json!({"says": says}), None)] {
        let mut app = DiacraftApp::new(Session::new(), None);
        app.notes_of("connector.reverse_ends", &json!({}), &answer);
        assert_eq!(app.notice(), words, "{answer}");
    }
}

/// A paste and a copy to a page's tab that left shapes out say how many and why, each kind in a sentence, and the notes about layers are not said.
#[test]
fn the_shapes_that_a_paste_left_out_are_the_notice() {
    let object = "1 shape was left out of the paste: the drawing lacks the document of its object of another program";
    let unknown = "2 shapes were left out of the paste: they hold data of another program that DiaCraft does not know, which stays on its page";
    for command in ["edit.paste", "shape.transfer_page"] {
        let mut app = DiacraftApp::new(Session::new(), None);
        app.notes_of(command, &json!({}), &json!({"ids": [4], "notes": [object, unknown, "the layer Notes is hidden"]}));
        assert_eq!(app.notice(), Some(format!("{object}. {unknown}.").as_str()), "{command}");
        let mut app = DiacraftApp::new(Session::new(), None);
        app.notes_of(command, &json!({}), &json!({"ids": [4], "notes": ["the layer Notes is hidden"]}));
        assert_eq!(app.notice(), None, "{command}");
    }
}

/// A paste from another drawing that brought the document of an object says so.
#[test]
fn a_paste_that_brought_whole_documents_says_so() {
    for words in diacraft_engine::draw::BROUGHT_WHOLE_DOCUMENTS {
        let mut app = DiacraftApp::new(Session::new(), None);
        app.notes_of("edit.paste", &json!({}), &json!({"ids": [4], "notes": [words]}));
        let said = app.notice().unwrap();
        assert!(said.starts_with("The copied object") && said.ends_with('.'), "{said}");
    }
}
