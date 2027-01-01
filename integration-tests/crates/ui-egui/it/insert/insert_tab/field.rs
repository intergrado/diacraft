//! The Field dialog of the Insert tab: its categories and sample, where the field goes in the text, and the text locked or selected.

use super::*;

#[test]
fn the_field_dialog_lists_the_categories_shows_a_sample_and_puts_the_field_in_the_text() {
    let (mut w, id) = with_shape("Page ");
    press(&mut w, "ribbon.Insert.FieldInsert");
    w.rest();
    assert!(state(&w)["field"].is_object());
    for category in ["custom", "date_time", "document", "geometry", "object", "page", "shape_data", "user_cell"] {
        assert!(w.state().element(&format!("field.category.{category}")).is_some(), "{category}");
    }
    press(&mut w, "field.category.page");
    press(&mut w, "field.field.page_number");
    assert_eq!(
        (state(&w)["field"]["category"].as_str(), state(&w)["field"]["field"].as_str(), state(&w)["field"]["sample"].as_str()),
        (Some("page"), Some("page_number"), Some("1"))
    );
    let steps = w.state().session().history().unwrap().undo_len();
    press(&mut w, "field.ok");
    assert!(state(&w)["field"].is_null());
    assert_eq!(shown_text(&w, id), ("Page ".to_owned(), vec!["1".to_owned()]));
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps + 1, "one step");
    // A custom formula shows its sample, and one that gives an error cannot be inserted.
    run_command(&mut w, "window.field", json!({}));
    press(&mut w, "field.category.custom");
    press(&mut w, "field.formula");
    type_text(&mut w, "2+3");
    assert_eq!(state(&w)["field"]["sample"], "5");
    type_text(&mut w, "/0");
    assert_eq!(state(&w)["field"]["sample"], "", "the sample of 2+3/0 is an error");
    assert!(state(&w)["field"]["sampleError"].as_str().unwrap().contains("#DIV/0!"), "{}", state(&w)["field"]);
    assert!(!enabled(&w, "field.ok"), "OK is greyed out while the sample is an error");
    press(&mut w, "field.cancel");
    assert!(state(&w)["field"].is_null());
    assert_eq!(shown_text(&w, id).1.len(), 1, "Cancel put nothing in");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The text is locked while the Field dialog is open: OK is refused in the lock's words, and the dialog can still be closed by the command that opened it.
#[test]
fn the_field_dialog_of_a_text_locked_meanwhile_says_why_and_closes() {
    let (mut w, id) = with_shape("Page ");
    run_command(&mut w, "window.field", json!({}));
    press(&mut w, "field.category.page");
    press(&mut w, "field.field.page_number");
    w.state_mut().execute("shape.protect", &json!({"ids": [id], "locks": {"text_edit": true}})).unwrap();
    press(&mut w, "field.ok");
    w.rest();
    assert!(state(&w)["field"]["error"].as_str().is_some_and(|words| words.contains("locked")), "{}", state(&w)["field"]);
    assert_eq!(shown_text(&w, id), ("Page ".to_owned(), vec![]));
    run_command(&mut w, "window.field", json!({"close": true}));
    assert!(state(&w)["field"].is_null());
    let refused = w.state_mut().execute("window.field", &json!({})).unwrap_err().to_string();
    assert!(refused.contains("locked"), "it opens no more for the locked text: {refused}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Escape closes the innermost open thing first: an open Data Format list closes and the dialog stays, and a second Escape closes the dialog.
#[test]
fn escape_closes_the_open_format_list_before_the_field_dialog() {
    let (mut w, _) = with_shape("Page ");
    press(&mut w, "ribbon.Insert.FieldInsert");
    w.rest();
    assert!(state(&w)["field"].is_object());
    press(&mut w, "field.format");
    assert!(egui::Popup::is_any_open(&w.ctx), "the Data Format list is open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!egui::Popup::is_any_open(&w.ctx), "the list is closed");
    assert!(state(&w)["field"].is_object(), "the dialog stays");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(state(&w)["field"].is_null(), "the second Escape closes the dialog");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_field_goes_where_the_caret_of_the_open_text_box_is_and_the_box_opens_again() {
    let (mut w, id) = with_shape("ab");
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(state(&w)["editingText"], true);
    // The box holds the text selected: Home puts the caret before the first letter, Right one after it.
    key(&mut w, Key::Home, Modifiers::NONE);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    run_command(&mut w, "window.field", json!({}));
    assert_eq!(state(&w)["field"]["at"], 1, "the field goes where the caret was");
    press(&mut w, "field.category.page");
    press(&mut w, "field.field.page_number");
    press(&mut w, "field.ok");
    assert_eq!(shown_text(&w, id), ("ab".to_owned(), vec!["1".to_owned()]));
    let at = diacraft_engine::draw::text_view(w.state().session().document().unwrap(), 1, id).unwrap().fields[0].at;
    assert_eq!(at, 1, "between the two letters");
    assert_eq!(state(&w)["editingText"], true, "the box is open again");
}

#[test]
fn a_field_with_a_selection_takes_the_place_of_the_letters_and_the_box_opens_with_the_caret_behind_it() {
    let (mut w, id) = with_shape("Page 1 of the plan");
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(state(&w)["editingText"], true);
    key(&mut w, Key::Home, Modifiers::NONE);
    for _ in 0..5 {
        key(&mut w, Key::ArrowRight, Modifiers::NONE);
    }
    key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    assert_eq!(w.state().edited_text_selection(), Some((5, 6)));
    let steps = w.state().session().history().unwrap().undo_len();
    press(&mut w, "ribbon.Insert.FieldInsert");
    w.rest();
    press(&mut w, "field.category.page");
    press(&mut w, "field.field.page_number");
    press(&mut w, "field.ok");
    w.rest();
    assert!(state(&w)["field"].is_null(), "OK closes the dialog");
    assert_eq!(shown_text(&w, id), ("Page  of the plan".to_owned(), vec!["1".to_owned()]));
    let view = diacraft_engine::draw::text_view(w.state().session().document().unwrap(), 1, id).unwrap();
    assert_eq!((view.fields.len(), view.fields.first().map(|f| f.at)), (1, Some(5)), "between the space and ` of the plan`");
    assert_eq!(state(&w)["editingText"], true, "the box is open again");
    assert_eq!(w.state().edited_text(), Some("Page  of the plan"));
    assert_eq!(w.state().edited_text_selection(), Some((5, 5)), "the caret is behind the field");
    assert_eq!(w.state().session().history().unwrap().undo_len(), steps + 1, "one undo step");
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!(shown_text(&w, id), ("Page 1 of the plan".to_owned(), vec![]), "one Undo gives the old text back");
}
