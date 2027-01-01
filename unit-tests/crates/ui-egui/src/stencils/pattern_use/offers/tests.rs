use super::*;

fn row(name: &str, more: Value) -> Value {
    let mut row = json!({"id": "4", "name": name, "width": 1.0, "height": 1.0, "one_d": false, "hidden": false, "icon": null, "pattern": "line_end", "empty": false, "name_u": "Knob_u"});
    row.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    row
}

#[test]
fn a_pattern_of_the_drawing_is_named_by_its_stencil_and_known_by_its_universal_name() {
    let offer = PatternOffer::read(&row("Knob", json!({"unique_id": "{1}"}))).unwrap();
    assert_eq!(offer.params("end_arrow_master"), json!({"end_arrow_master": "4", "pattern_stencil": "document"}));
    assert_eq!((offer.element().as_str(), offer.version.as_str()), ("document.4", "{1}"));
    assert!(offer.is_worn(Some("Knob_u")) && !offer.is_worn(Some("Knob")) && !offer.is_worn(None));
}

#[test]
fn an_empty_pattern_and_one_that_says_nothing_of_it_are_not_offered() {
    assert_eq!(PatternOffer::read(&row("Knob", json!({"empty": true}))), None);
    assert_eq!(PatternOffer::read(&row("Knob", json!({"empty": null}))), None);
    assert_eq!(PatternOffer::read(&json!("Knob")), None);
}
