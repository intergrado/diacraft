use super::*;

#[test]
fn a_press_is_named_after_its_control() {
    assert_eq!(label_of(&json!({"bold": true})), "Bold");
    assert_eq!(label_of(&json!({"fill": "#ff0000", "page": 1})), "Fill Color");
    assert_eq!(label_of(&json!({"size": 18})), "Font Size");
    assert_eq!(label_of(&json!({"align": "left"})), "Align Left");
    assert_eq!(label_of(&json!({"valign": "bottom"})), "Align Bottom");
    assert_eq!(label_of(&json!({"indent": "decrease"})), "Decrease Indent");
    assert_eq!(label_of(&json!({"begin_arrow": 4, "begin_arrow_size": 2})), "Arrows");
    assert_eq!(label_of(&json!({"bold": true, "fill": "#ff0000"})), "Format");
    assert_eq!(label_of(&json!({})), "Format");
}

#[test]
fn every_key_of_the_doc_but_page_and_label_names_a_control() {
    let spec = specs().into_iter().find(|spec| spec.id == "document.next_format").map(|spec| spec.params).unwrap_or_default();
    let keys: Vec<&str> = spec.split(';').filter_map(|entry| entry.trim().split(':').next()).collect();
    assert_eq!(keys.first().copied(), Some("page"));
    assert_eq!(keys.get(1).copied(), Some("label"));
    assert_eq!(keys.len(), 36, "{keys:?}");
    for key in keys.iter().skip(2) {
        assert!(label_of_key(key, &json!("left")).is_some(), "{key} names no control");
    }
}
