//! What the card's choices send: the report gets every one, the drawing keeps those that differ from the defaults.

use serde_json::{Value, json};

use super::Choices;

fn answer(options: Value) -> Value {
    let defaults = json!({
        "title": "Orders", "subtitle": "", "pages": [1, 2], "kinds": ["activities", "gateways", "events", "data"], "order": "flow", "landscape": true,
        "annotations": true, "black_and_white": false, "unused_resources": true, "contents": true, "shape_data": true, "paper": "a4",
    });
    let mut used = defaults.clone();
    for (key, value) in options.as_object().into_iter().flatten() {
        used[key.as_str()] = value.clone();
    }
    json!({"options": used, "defaults": defaults})
}

#[test]
fn the_choices_are_read_from_what_the_engine_answered() {
    let choices =
        Choices::read(&answer(json!({"kinds": ["gateways"], "order": "name", "paper": "letter", "black_and_white": true, "subtitle": "Draft"})));
    assert_eq!(choices.order_word(), "name");
    assert_eq!(choices.paper_word(), "letter");
    assert!(choices.black_and_white && choices.landscape);
    assert!(choices.kinds.gateways && !choices.kinds.activities && !choices.kinds.events && !choices.kinds.data);
    assert_eq!(choices.subtitle, "Draft");
}

#[test]
fn an_order_and_a_paper_the_card_does_not_know_are_the_first() {
    let choices = Choices::read(&answer(json!({"order": "sideways", "paper": "a0"})));
    assert_eq!((choices.order_word(), choices.paper_word()), ("flow", "a4"));
}

#[test]
fn the_report_is_told_every_choice_and_a_blank_title_is_the_default() {
    let mut choices = Choices::read(&answer(json!({})));
    choices.title = "  ".to_owned();
    choices.kinds.events = false;
    let sent = choices.report(&[2]);
    assert_eq!(sent["title"], "Orders");
    assert_eq!(sent["pages"], json!([2]));
    assert_eq!(sent["kinds"], json!(["activities", "gateways", "data"]));
    assert_eq!(sent["order"], "flow");
    assert_eq!(sent["paper"], "a4");
    for flag in ["landscape", "annotations", "unused_resources", "contents", "shape_data"] {
        assert_eq!(sent[flag], true, "{flag}");
    }
    assert_eq!(sent["black_and_white"], false);
}

#[test]
fn the_drawing_keeps_only_what_differs_from_the_defaults() {
    let mut choices = Choices::read(&answer(json!({})));
    let kept = choices.kept(&[2, 1]);
    assert!(kept.values().all(Value::is_null), "the defaults, in any order of the pages: {kept:?}");
    choices.title = "Intake".to_owned();
    choices.contents = false;
    let kept = choices.kept(&[1]);
    assert_eq!(kept["title"], "Intake");
    assert_eq!(kept["pages"], json!([1]));
    assert_eq!(kept["contents"], false);
    assert!(kept["subtitle"].is_null() && kept["order"].is_null() && kept["kinds"].is_null());
}

#[test]
fn a_title_left_blank_is_not_kept() {
    let mut choices = Choices::read(&answer(json!({"title": "Intake"})));
    choices.title = " ".to_owned();
    assert!(choices.kept(&[1, 2])["title"].is_null());
}

#[test]
fn an_unnamed_drawing_is_titled_by_the_name_the_window_gives_it() {
    let mut choices = Choices::read(&answer(json!({})));
    choices.name_an_unnamed_drawing("Drawing1");
    assert_eq!(choices.report(&[1])["title"], "Drawing1");
    assert!(choices.kept(&[1, 2])["title"].is_null(), "it goes on following the drawing");
    choices.title = String::new();
    assert_eq!(choices.report(&[1])["title"], "Drawing1", "a blank title too");
}

#[test]
fn a_title_the_drawing_keeps_is_not_the_windows() {
    let mut choices = Choices::read(&answer(json!({"title": "Intake"})));
    choices.name_an_unnamed_drawing("Drawing1");
    assert_eq!(choices.report(&[1])["title"], "Intake");
    assert_eq!(choices.kept(&[1, 2])["title"], "Intake");
}
