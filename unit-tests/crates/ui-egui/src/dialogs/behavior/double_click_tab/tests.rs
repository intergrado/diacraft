use super::*;

fn dialog(shapes: Vec<Value>) -> BehaviorDialog {
    BehaviorDialog { page: 1, shapes, pages: vec!["First".to_owned(), "Second".to_owned()], ..BehaviorDialog::default() }
}

fn page_of(d: &BehaviorDialog, shape: &Value) -> Value {
    d.click_words(shape).and_then(|words| words.get("goto_page").cloned()).unwrap_or(Value::Null)
}

#[test]
fn a_shape_with_no_page_takes_the_page_the_list_shows_and_the_first_page_when_none_holds() {
    let to_second = json!({"id": 1, "double_click": "page", "goto_page": "Second", "new_window": false, "help_text": null});
    let nothing = json!({"id": 2, "double_click": "nothing", "goto_page": null, "new_window": null, "help_text": null});
    let shapes = vec![to_second, nothing];
    let mut d = dialog(shapes.clone());
    *d.draft_slot("double_click").unwrap() = json!("page");
    assert_eq!(d.page_shown().as_deref(), Some("Second"));
    for shape in &shapes {
        assert_eq!(page_of(&d, shape), json!("Second"));
    }
    let plain_one = json!({"id": 3, "double_click": "default", "goto_page": null, "new_window": null, "help_text": null});
    let plain_two = json!({"id": 4, "double_click": "nothing", "goto_page": null, "new_window": null, "help_text": null});
    let plain = vec![plain_one, plain_two];
    let mut d = dialog(plain.clone());
    *d.draft_slot("double_click").unwrap() = json!("page");
    assert_eq!(d.page_shown().as_deref(), Some("First"));
    for shape in &plain {
        assert_eq!(page_of(&d, shape), json!("First"));
    }
}
