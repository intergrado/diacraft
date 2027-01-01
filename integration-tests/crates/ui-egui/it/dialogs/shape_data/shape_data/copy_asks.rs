use diacraft_engine::draw::actions::Dialog;
use diacraft_engine::draw::actions::testing::declare;

use crate::edit::text::editing::{drag_with, frame_of};
use crate::support::{call, controlled_with};

use super::*;

static ASKS: Dialog = Dialog::ShapeData(&["Owner", "Status"]);

fn asked(w: &Window) -> Value {
    w.state().window_state()["shapeData"]["ask"].clone()
}

fn asking(w: &Window) -> Option<u32> {
    asked(w)["id"].as_u64().and_then(|id| u32::try_from(id).ok())
}

fn first_page(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn owner_on(w: &mut Window, page: u32, id: u32, row: &str) -> String {
    let answer = w.state_mut().execute("shapedata.list", &json!({"id": id, "page": page})).unwrap();
    answer["fields"].as_array().unwrap().iter().find(|f| f["row"] == row).and_then(|f| f["value"].as_str()).unwrap_or_default().to_owned()
}

fn define_owner_ask(w: &mut Window, id: u32) {
    define(w, id, json!([{"label": "Owner", "name": "Owner", "ask": true}]));
}

fn ask_rows(w: &Window) -> Vec<String> {
    asked(w)["fields"].as_array().map(|fields| fields.iter().filter_map(|f| f["row"].as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

fn answer_owner(w: &mut Window, value: &str) {
    type_in_box(w, "ask.Owner", value);
    click_on(w, "ask.ok");
}

fn centre_of(w: &Window, id: u32) -> (f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x + width / 2.0, y + height / 2.0)
}

#[test]
fn ctrl_d_asks_and_one_undo_takes_the_copy_and_its_values_away() {
    let (mut w, original) = window_with_a_shape();
    define_owner_ask(&mut w, original);
    run_command(&mut w, "edit.select", json!({"ids": [original]}));
    let page = first_page(&w);
    let steps = undo_steps(&w);
    key(&mut w, Key::D, ctrl());
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2, "the fixture: a duplicate");
    let copy = ids[1];
    assert_eq!((asking(&w), ask_rows(&w)), (Some(copy), vec!["Owner".to_owned()]), "a duplicate asks: {}", asked(&w));
    answer_owner(&mut w, "Ann");
    assert!(asked(&w).is_null());
    assert_eq!((owner_on(&mut w, page, copy, "Owner"), owner_on(&mut w, page, original, "Owner")), ("Ann".to_owned(), String::new()));
    assert_eq!(undo_steps(&w), steps + 1, "the copy and its values are one step");
    key(&mut w, Key::Z, ctrl());
    assert_eq!(shape_ids(&w), [original], "one Undo takes the copy and its values away");
    assert_eq!(owner_on(&mut w, page, original, "Owner"), "");
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn cancel_keeps_the_copy_as_it_is_and_adds_no_step() {
    let (mut w, original) = window_with_a_shape();
    define_owner_ask(&mut w, original);
    run_command(&mut w, "edit.select", json!({"ids": [original]}));
    let page = first_page(&w);
    key(&mut w, Key::D, ctrl());
    let copy = *shape_ids(&w).last().unwrap();
    assert_eq!(asking(&w), Some(copy));
    let steps = undo_steps(&w);
    click_on(&mut w, "ask.cancel");
    assert!(asked(&w).is_null());
    assert_eq!(shape_ids(&w).len(), 2, "the copy stays");
    assert_eq!(owner_on(&mut w, page, copy, "Owner"), "");
    assert_eq!(undo_steps(&w), steps, "Cancel makes no step");
    key(&mut w, Key::Z, ctrl());
    assert_eq!(shape_ids(&w), [original], "the copy itself is still one step");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn ctrl_v_on_the_same_page_asks_and_one_undo_returns_the_page_before_the_paste() {
    let (mut w, original) = window_with_a_shape();
    define_owner_ask(&mut w, original);
    run_command(&mut w, "edit.select", json!({"ids": [original]}));
    let page = first_page(&w);
    key(&mut w, Key::C, ctrl());
    let steps = undo_steps(&w);
    key(&mut w, Key::V, ctrl());
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2, "the fixture: a paste");
    let pasted = ids[1];
    assert_eq!((asking(&w), ask_rows(&w)), (Some(pasted), vec!["Owner".to_owned()]), "a paste asks: {}", asked(&w));
    answer_owner(&mut w, "Pat");
    assert!(asked(&w).is_null());
    assert_eq!((owner_on(&mut w, page, pasted, "Owner"), owner_on(&mut w, page, original, "Owner")), ("Pat".to_owned(), String::new()));
    assert_eq!(undo_steps(&w), steps + 1, "the paste and its values are one step");
    key(&mut w, Key::Z, ctrl());
    assert_eq!(shape_ids(&w), [original], "one Undo takes the pasted shape and its values away");
    assert_eq!(owner_on(&mut w, page, original, "Owner"), "");
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn ctrl_v_on_another_page_asks_for_that_page_and_its_one_undo_removes_the_copy() {
    let (mut w, original) = window_with_a_shape();
    define_owner_ask(&mut w, original);
    run_command(&mut w, "edit.select", json!({"ids": [original]}));
    let first = first_page(&w);
    key(&mut w, Key::C, ctrl());
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    let second = w.state().session().document().unwrap().pages.get(1).unwrap().id;
    run_command(&mut w, "page.select", json!({"id": second}));
    let steps = undo_steps(&w);
    key(&mut w, Key::V, ctrl());
    let card = asked(&w);
    let pasted = u32::try_from(card["id"].as_u64().unwrap()).unwrap();
    assert_eq!(card["page"].as_u64(), Some(u64::from(second)), "the card is for the page pasted on: {card}");
    assert_eq!(ask_rows(&w), vec!["Owner".to_owned()]);
    answer_owner(&mut w, "Two");
    assert!(asked(&w).is_null());
    assert_eq!(owner_on(&mut w, second, pasted, "Owner"), "Two");
    assert_eq!(undo_steps(&w), steps + 1, "the paste and its values are one step");
    key(&mut w, Key::Z, ctrl());
    let doc = w.state().session().document().unwrap();
    assert!(doc.page(second).unwrap().shapes.is_empty(), "one Undo takes the pasted shape away");
    assert_eq!(doc.page(first).unwrap().shapes.iter().map(|s| s.id).collect::<Vec<_>>(), vec![original]);
    assert_eq!(owner_on(&mut w, first, original, "Owner"), "");
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_ctrl_drag_asks_and_one_undo_takes_the_copy_and_its_values_away() {
    let (mut w, original) = window_with_a_shape();
    define_owner_ask(&mut w, original);
    run_command(&mut w, "edit.select", json!({"ids": [original]}));
    let page = first_page(&w);
    let start = centre_of(&w, original);
    let steps = undo_steps(&w);
    drag_with(&mut w, start, (start.0 + 2.0, start.1), Modifiers::COMMAND);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2, "the fixture: a copy by Ctrl drag");
    let copy = ids[1];
    assert_eq!((asking(&w), ask_rows(&w)), (Some(copy), vec!["Owner".to_owned()]), "a Ctrl drag asks: {}", asked(&w));
    answer_owner(&mut w, "Drag");
    assert!(asked(&w).is_null());
    assert_eq!(owner_on(&mut w, page, copy, "Owner"), "Drag");
    assert_eq!(undo_steps(&w), steps + 1, "the copy and its values are one step");
    key(&mut w, Key::Z, ctrl());
    assert_eq!(shape_ids(&w), [original], "one Undo takes the copy and its values away");
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn two_copies_in_one_duplicate_open_two_cards_that_fold_into_one_step() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    let a = shape_ids(&w)[0];
    drag_tile_to(&mut w, "Rectangle", 7.0, 5.0);
    let b = *shape_ids(&w).last().unwrap();
    define_owner_ask(&mut w, a);
    define_owner_ask(&mut w, b);
    run_command(&mut w, "edit.select", json!({"ids": [a, b]}));
    let page = first_page(&w);
    let steps = undo_steps(&w);
    key(&mut w, Key::D, ctrl());
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 4, "the fixture: two copies");
    let copies = [ids[2], ids[3]];
    let first_card = asking(&w).expect("the first copy asks");
    assert!(copies.contains(&first_card));
    answer_owner(&mut w, "One");
    let second_card = asking(&w).expect("the second copy asks after the first");
    assert!(copies.contains(&second_card) && second_card != first_card);
    answer_owner(&mut w, "Two");
    assert!(asked(&w).is_null());
    assert_eq!((owner_on(&mut w, page, first_card, "Owner"), owner_on(&mut w, page, second_card, "Owner")), ("One".to_owned(), "Two".to_owned()));
    assert_eq!(undo_steps(&w), steps + 1, "both cards fold into the copy step");
    key(&mut w, Key::Z, ctrl());
    assert_eq!(shape_ids(&w), [a, b], "one Undo takes both copies and their values away");
    assert_eq!((owner_on(&mut w, page, a, "Owner"), owner_on(&mut w, page, b, "Owner")), (String::new(), String::new()));
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_copy_without_a_field_that_asks_opens_nothing() {
    let (mut w, id) = window_with_a_shape();
    define(&mut w, id, json!([{"label": "Site", "name": "Site"}]));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    key(&mut w, Key::D, ctrl());
    assert_eq!(shape_ids(&w).len(), 2);
    assert!(asked(&w).is_null(), "no field asks, so no card: {}", asked(&w));
    assert!(!w.state().is_modal_open());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_programs_copy_opens_nothing() {
    let (mut w, tx) = controlled_with(|app| app);
    let run = |w: &mut Window, command: &str, params: Value| -> Value {
        call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap()
    };
    run(&mut w, "file.new", json!({}));
    let page = {
        let doc = w.state().session().document().unwrap();
        doc.pages.get(0).unwrap().id
    };
    let dropped = run(&mut w, "shape.drop", json!({"master": "rectangle", "page": page, "x": 4.0, "y": 5.0}));
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    run(&mut w, "shapedata.define", json!({"id": id, "page": page, "fields": [{"label": "Owner", "name": "Owner", "ask": true}]}));
    run(&mut w, "edit.select", json!({"ids": [id]}));
    run(&mut w, "clipboard.duplicate", json!({}));
    w.rest();
    assert!(asked(&w).is_null(), "a program's duplicate opens nothing: {}", asked(&w));
    run(&mut w, "clipboard.copy", json!({}));
    run(&mut w, "clipboard.paste", json!({}));
    w.rest();
    assert!(asked(&w).is_null(), "a program's paste opens nothing: {}", asked(&w));
    assert_eq!(w.state().session().document().unwrap().page(page).unwrap().shapes.len(), 3);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_copy_opens_no_dialog_a_master_declares_for_a_drop() {
    let _declared = declare("decision", &[], Some(ASKS));
    let mut w = edit_window([1280.0, 900.0]);
    assert!(w.state_mut().show_stencil("flowchart"));
    w.rest();
    let page = first_page(&w);
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "decision", "page": page, "x": 4.0, "y": 5.0})).unwrap();
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    w.rest();
    assert!(asked(&w).is_null(), "a program's drop opens nothing");
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    key(&mut w, Key::D, ctrl());
    assert_eq!(shape_ids(&w).len(), 2, "the fixture: a duplicate");
    assert!(asked(&w).is_null(), "a copy does not open the dialog its master declares for a drop: {}", asked(&w));
    assert!(!w.state().is_modal_open());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_repeat_of_a_copy_asks_and_folds_its_values_into_the_repeated_copy() {
    let (mut w, original) = window_with_a_shape();
    define_owner_ask(&mut w, original);
    run_command(&mut w, "edit.select", json!({"ids": [original]}));
    let page = first_page(&w);
    key(&mut w, Key::D, ctrl());
    click_on(&mut w, "ask.cancel");
    let steps = undo_steps(&w);
    key(&mut w, Key::F4, Modifiers::NONE);
    let copy = *shape_ids(&w).last().unwrap();
    assert_eq!(shape_ids(&w).len(), 3, "the fixture: a repeated duplicate");
    assert_eq!((asking(&w), ask_rows(&w)), (Some(copy), vec!["Owner".to_owned()]), "Repeat asks: {}", asked(&w));
    answer_owner(&mut w, "Again");
    assert!(asked(&w).is_null());
    assert_eq!(owner_on(&mut w, page, copy, "Owner"), "Again");
    assert_eq!(undo_steps(&w), steps + 1, "the repeat and its values are one step");
    key(&mut w, Key::Z, ctrl());
    assert_eq!(shape_ids(&w).len(), 2, "one Undo takes the repeated copy and its values away");
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(w.state().ui_panics(), 0);
}
