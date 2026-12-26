//! More Fields... of a rule's Value list: it opens the Field dialog, whose choice is the operand.

use super::*;

/// Opens the Field dialog from the Value list `list` and gives it the Shape Data field `label` of the shape selected.
pub(super) fn choose_value_field(w: &mut Window, list: &str, label: &str) {
    choose(w, list, &format!("{list}.more_fields"));
    click_on(w, "field.category.shape_data");
    click_on(w, &format!("field.field.{label}"));
    click_on(w, "field.ok");
}

/// The fields of [`window_with_numbers`], a new Icon Set item on Progress open: the dialog's window.
fn icon_set_item() -> Window {
    let mut w = window_with_numbers();
    open_new(&mut w);
    choose(&mut w, "dgitem.type", "dgitem.type.icon_set");
    w
}

/// More Fields..., the last entry of the Value list `value` (1 or 2) of rule `rule`.
fn open_value_fields(w: &mut Window, rule: usize, value: usize) {
    let list = format!("dgitem.rule.{rule}.value{value}");
    choose(w, &list, &format!("{list}.more_fields"));
    assert!(!field_card(w).is_null(), "More Fields... opens the Field dialog");
}

/// The operand `which` (0 the first) of rule `rule` of the item the dialog holds, or null.
fn operand(w: &Window, rule: usize, which: usize) -> Value {
    dialog(w)["item"]["rules"][rule]["operands"][which].clone()
}

#[test]
fn the_field_entry_of_a_value_list_opens_the_field_dialog_with_nothing_chosen() {
    let mut w = icon_set_item();
    open_value_fields(&mut w, 0, 1);
    assert_eq!(field_card(&w)["for"], json!("dataGraphicItem"));
    assert_eq!(field_card(&w)["category"], Value::Null);
    assert!(!is_enabled(&w, "field.ok"), "OK is greyed until a field is chosen");
    assert!(!dialog(&w).is_null(), "the item's dialog stays under it");
}

#[test]
fn a_shape_data_field_comes_back_in_braces_as_another_field() {
    let mut w = icon_set_item();
    let steps = undo_steps(&w);
    open_value_fields(&mut w, 0, 1);
    click_on(&mut w, "field.category.shape_data");
    click_on(&mut w, "field.field.Cost");
    click_on(&mut w, "field.ok");
    assert!(field_card(&w).is_null(), "OK goes back to the item");
    assert_eq!(operand(&w, 0, 0), json!({"kind": "field", "value": "{Cost}"}));
    assert_eq!(dialog(&w)["item"]["field"], json!("{Progress}"), "the Data field is as it was");
    assert_eq!(undo_steps(&w), steps, "the Field dialog sends nothing");
}

#[test]
fn a_custom_formula_comes_back_as_an_expression_for_the_second_value_of_between() {
    let mut w = icon_set_item();
    choose(&mut w, "dgitem.rule.0.operator", "dgitem.rule.0.operator.between");
    open_value_fields(&mut w, 0, 2);
    click_on(&mut w, "field.category.custom");
    click_on(&mut w, "field.formula");
    type_text(&mut w, "Width*100");
    click_on(&mut w, "field.ok");
    assert_eq!(operand(&w, 0, 1), json!({"kind": "expression", "value": "Width*100"}));
    assert_eq!(operand(&w, 0, 0), Value::Null, "the first value is as it was");
    // A field of another category is its formula too.
    open_value_fields(&mut w, 0, 1);
    click_on(&mut w, "field.category.geometry");
    click_on(&mut w, "field.field.width");
    click_on(&mut w, "field.ok");
    assert_eq!(operand(&w, 0, 0), json!({"kind": "expression", "value": "Width"}));
}

#[test]
fn cancel_and_escape_of_the_field_dialog_keep_the_value() {
    let mut w = icon_set_item();
    rule_value(&mut w, 0, "21");
    let before = dialog(&w)["item"].clone();
    open_value_fields(&mut w, 0, 1);
    click_on(&mut w, "field.category.geometry");
    click_on(&mut w, "field.cancel");
    assert!(field_card(&w).is_null());
    assert_eq!(dialog(&w)["item"], before);
    open_value_fields(&mut w, 0, 1);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(field_card(&w).is_null(), "Escape closes the Field dialog");
    assert_eq!(dialog(&w)["item"], before, "and the item's dialog stays");
}

#[test]
fn ok_after_a_field_is_chosen_for_a_value_is_one_undo_step() {
    let mut w = icon_set_item();
    let steps = undo_steps(&w);
    open_value_fields(&mut w, 0, 1);
    click_on(&mut w, "field.category.shape_data");
    click_on(&mut w, "field.field.Cost");
    click_on(&mut w, "field.ok");
    click_on(&mut w, "dgitem.ok");
    assert!(dialog(&w).is_null(), "OK closes the dialog");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(items(&mut w)[0]["rules"][0], json!({"operator": "equals", "operands": [{"kind": "field", "value": "{Cost}"}]}));
}
