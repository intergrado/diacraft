//! The Shape Data window with several shapes selected: the rows of the first one selected that has any, the mark of a row that they do not agree on, and every value typed, chosen or picked
//! going to each of them in one undo step.

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use diacraft_ui_egui::work;

use crate::edit::text::editing::{at, edit_window, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::panes::panes::{click_on, shown_in, type_in};
use crate::support::{Rest, Window, click, elements_named, run_command};

const WORDS: &str = "Other selected shapes hold other values here.";

/// Drops `master` at a point of page 1. → its `ID`.
fn drop_on(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    run_command(w, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    *shape_ids(w).last().unwrap()
}

fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
}

fn open_pane(w: &mut Window) {
    run_command(w, "window.pane", json!({"pane": "shape_data", "shown": true}));
}

fn define(w: &mut Window, id: u32, fields: Value) {
    run_command(w, "shapedata.define", json!({"id": id, "fields": fields}));
}

fn value(w: &mut Window, id: u32, row: &str) -> String {
    let listed = w.state_mut().execute("shapedata.list", &json!({"id": id, "hidden": true})).unwrap();
    listed["fields"].as_array().unwrap().iter().find(|f| f["row"] == row).map(|f| f["value"].as_str().unwrap().to_owned()).unwrap_or_default()
}

fn values(w: &mut Window, ids: &[u32], row: &str) -> Vec<String> {
    ids.iter().map(|&id| value(w, id, row)).collect()
}

fn steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// The elements of the marks drawn, in the order of their rows.
fn marks(w: &Window) -> Vec<String> {
    elements_named(w, "pane.data.").into_iter().map(|(name, _, _)| name).filter(|name| name.ends_with(".differs")).collect()
}

/// Two Processes with a Cost of 5 and a Decision with a Cost of 7, all selected in that order, the pane open.
fn three() -> (Window, [u32; 3]) {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_on(&mut w, "process", 2.0, 5.0);
    let b = drop_on(&mut w, "process", 4.5, 5.0);
    let c = drop_on(&mut w, "decision", 7.0, 5.0);
    for (id, cost) in [(a, "5"), (b, "5"), (c, "7")] {
        run_command(&mut w, "shapedata.set", json!({"id": id, "row": "Cost", "value": cost}));
    }
    select(&mut w, &[a, b, c]);
    open_pane(&mut w);
    (w, [a, b, c])
}

#[test]
fn several_shapes_list_the_rows_of_the_first_and_mark_the_row_they_differ_in() {
    let (mut w, [a, b, c]) = three();
    w.get_by_label("Shape Data - 3 shapes selected");
    for row in ["Cost", "ProcessNumber", "Owner", "Function", "StartDate", "EndDate", "Status"] {
        assert!(w.state().element(&format!("pane.data.{row}")).is_some(), "{row}");
    }
    assert_eq!(shown_in(&w, "pane.data.Cost"), "$5.00", "the value of the first");
    assert_eq!(marks(&w), ["pane.data.Cost.differs"]);
    select(&mut w, &[a, b]);
    w.get_by_label("Shape Data - 2 shapes selected");
    assert!(marks(&w).is_empty(), "two Processes agree on every row");
    select(&mut w, &[c, a]);
    assert_eq!(shown_in(&w, "pane.data.Cost"), "$7.00", "the first selected gives the values");
    assert_eq!(w.state().ui_panics(), 0);
}

/// What a screen reader is told of the text box labelled `label`, besides its name.
fn said<'a>(w: &'a Window, label: &'a str) -> String {
    w.get_by_role_and_label(Role::TextInput, label).accesskit_node().description().unwrap_or_default()
}

#[test]
fn a_screen_reader_hears_that_the_other_shapes_hold_other_values() {
    let (w, _) = three();
    w.get_by_label(WORDS);
    assert!(said(&w, "Cost").ends_with(WORDS), "{}", said(&w, "Cost"));
    assert!(!said(&w, "Owner").contains(WORDS), "the three agree: {}", said(&w, "Owner"));
    // A field with a prompt says it still, before the words of the mark.
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_on(&mut w, "rectangle", 3.0, 5.0);
    let b = drop_on(&mut w, "rectangle", 6.0, 5.0);
    for (id, payer) in [(a, "Ann"), (b, "Bo")] {
        define(&mut w, id, json!([{"label": "Payer", "name": "Payer", "prompt": "Who pays", "value": payer}]));
    }
    select(&mut w, &[a, b]);
    open_pane(&mut w);
    assert_eq!(said(&w, "Payer"), format!("Payer: Who pays\n{WORDS}"));
}

#[test]
fn a_value_typed_goes_to_every_shape_in_one_step() {
    let (mut w, ids) = three();
    let before = steps(&w);
    type_in(&mut w, "pane.data.Cost", "9");
    assert_eq!(values(&mut w, &ids, "Cost"), ["9.0000"; 3]);
    assert_eq!(steps(&w), before + 1, "one undo step");
    assert!(marks(&w).is_empty(), "they agree now");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(values(&mut w, &ids, "Cost"), ["5.0000", "5.0000", "7.0000"]);
    assert_eq!(marks(&w), ["pane.data.Cost.differs"]);
}

#[test]
fn the_value_shown_typed_again_reaches_the_shapes_that_hold_another_and_is_no_step_where_all_agree() {
    let (mut w, ids) = three();
    let before = steps(&w);
    type_in(&mut w, "pane.data.Cost", "$5.00");
    assert_eq!(values(&mut w, &ids, "Cost"), ["5.0000USD"; 3]);
    assert_eq!(steps(&w), before + 1);
    type_in(&mut w, "pane.data.Cost", "$5.00");
    assert_eq!(steps(&w), before + 1, "every shape holds it: nothing is sent");
}

#[test]
fn tab_goes_to_the_next_field_and_each_value_typed_reaches_all() {
    let (mut w, ids) = three();
    let before = steps(&w);
    click_on(&mut w, "pane.data.Owner");
    type_text(&mut w, "Ann");
    key(&mut w, Key::Tab, Modifiers::NONE);
    type_text(&mut w, "Sales");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(values(&mut w, &ids, "Owner"), ["Ann", "Ann", "Ann"]);
    assert_eq!(values(&mut w, &ids, "Function"), ["Sales", "Sales", "Sales"]);
    assert_eq!(steps(&w), before + 2);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_field_typed_in_as_the_selection_changes_is_sent_to_the_shapes_it_was_typed_for() {
    let (mut w, [a, b, c]) = three();
    let other = drop_on(&mut w, "process", 4.5, 2.5);
    select(&mut w, &[a, b, c]);
    click_on(&mut w, "pane.data.Owner");
    type_text(&mut w, "Ann");
    let onto = at(&w, 4.5, 2.5);
    click(&mut w, onto);
    w.rest();
    assert_eq!(w.state().selection(), [other], "the fixture: the click moves the selection");
    assert_eq!(values(&mut w, &[a, b, c, other], "Owner"), ["Ann", "Ann", "Ann", ""]);
}

#[test]
fn a_list_item_that_a_shape_lacks_leaves_it_its_own_and_the_status_bar_says_so() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_on(&mut w, "rectangle", 3.0, 5.0);
    let b = drop_on(&mut w, "rectangle", 6.0, 5.0);
    for (id, items) in [(a, "Red;Green;Blue"), (b, "Red;Blue")] {
        define(
            &mut w,
            id,
            json!([{"label": "Pick", "name": "Pick", "type": "fixed_list", "format": items}, {"label": "Done", "name": "Done", "type": "boolean"}]),
        );
    }
    select(&mut w, &[a, b]);
    open_pane(&mut w);
    click_on(&mut w, "pane.data.Pick");
    click_on(&mut w, "pane.data.Pick.item.1");
    assert_eq!(values(&mut w, &[a, b], "Pick"), ["Green", ""]);
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.contains("1 shape kept its own value"), "{said}");
    assert_eq!(marks(&w), ["pane.data.Pick.differs"]);
    click_on(&mut w, "pane.data.Done");
    click_on(&mut w, "pane.data.Done.item.0");
    let done = values(&mut w, &[a, b], "Done");
    assert!(!done[0].is_empty() && done[0] == done[1], "{done:?}");
}

#[test]
fn a_new_item_of_a_variable_list_goes_to_every_shape() {
    let (mut w, ids) = three();
    click_on(&mut w, "pane.data.Status");
    click_on(&mut w, "pane.data.Status.new");
    type_text(&mut w, "Archived");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(values(&mut w, &ids, "Status"), ["Archived", "Archived", "Archived"]);
}

#[test]
fn a_day_picked_goes_to_every_shape() {
    let (mut w, ids) = three();
    let before = steps(&w);
    click_on(&mut w, "pane.data.StartDate");
    click_on(&mut w, "pane.data.StartDate.pick");
    click_on(&mut w, "datepicker.today");
    let dates = values(&mut w, &ids, "StartDate");
    assert!(!dates[0].is_empty() && dates.iter().all(|date| *date == dates[0]), "{dates:?}");
    assert_eq!(steps(&w), before + 1);
}

#[test]
fn the_ticks_of_a_role_row_are_written_to_every_activity() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_on(&mut w, "bpmn.task", 3.0, 6.0);
    let b = drop_on(&mut w, "bpmn.task", 6.0, 6.0);
    for name in ["Clerk", "Finance"] {
        run_command(&mut w, "bpmn.resource_add", json!({"name": name}));
    }
    run_command(&mut w, "bpmn.raci_set", json!({"ids": [a], "informed": ["Finance"]}));
    run_command(&mut w, "bpmn.raci_set", json!({"ids": [b], "consulted": ["Clerk"]}));
    select(&mut w, &[a, b]);
    open_pane(&mut w);
    assert!(marks(&w).contains(&"pane.data.BpmnInformed.differs".to_owned()), "{:?}", marks(&w));
    let told = w.state_mut().execute("bpmn.resources", &json!({})).unwrap();
    let clerk = told["resources"].as_array().unwrap().iter().find(|one| one["name"] == "Clerk").unwrap()["resource"].as_u64().unwrap();
    let before = steps(&w);
    click_on(&mut w, "pane.data.BpmnInformed");
    click_on(&mut w, &format!("pane.data.BpmnInformed.item.{clerk}"));
    key(&mut w, Key::Enter, Modifiers::NONE);
    let informed = |w: &mut Window, id: u32| w.state_mut().execute("bpmn.raci", &json!({"ids": [id]})).unwrap()["activities"][0]["informed"].clone();
    assert_eq!(informed(&mut w, a), json!(["Finance", "Clerk"]));
    assert_eq!(informed(&mut w, b), json!(["Finance", "Clerk"]));
    assert_eq!(steps(&w), before + 1);
}

#[test]
fn a_tick_that_would_write_a_name_the_list_lacks_to_several_is_refused() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_on(&mut w, "bpmn.task", 3.0, 6.0);
    let b = drop_on(&mut w, "bpmn.task", 6.0, 6.0);
    run_command(&mut w, "bpmn.resource_add", json!({"name": "Clerk"}));
    run_command(&mut w, "bpmn.raci_set", json!({"ids": [a, b], "informed": ["Clerk"]}));
    run_command(&mut w, "sheet.set_cell", json!({"page": 1, "id": a, "cell": "Prop.BpmnInformed", "formula": "\"Ghost\""}));
    run_command(&mut w, "bpmn.resource_add", json!({"name": "Finance"}));
    select(&mut w, &[a, b]);
    open_pane(&mut w);
    let told = w.state_mut().execute("bpmn.resources", &json!({})).unwrap();
    let finance = told["resources"].as_array().unwrap().iter().find(|one| one["name"] == "Finance").unwrap()["resource"].as_u64().unwrap();
    let before = steps(&w);
    click_on(&mut w, "pane.data.BpmnInformed");
    click_on(&mut w, &format!("pane.data.BpmnInformed.item.{finance}"));
    key(&mut w, Key::Enter, Modifiers::NONE);
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.contains("Ghost"), "{said}");
    assert_eq!(values(&mut w, &[a, b], "BpmnInformed"), ["Ghost", "Clerk"]);
    assert_eq!(steps(&w), before);
}

#[test]
fn the_documentation_typed_or_written_in_the_card_goes_to_every_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_on(&mut w, "bpmn.task", 3.0, 6.0);
    let b = drop_on(&mut w, "bpmn.task", 6.0, 6.0);
    select(&mut w, &[a, b]);
    open_pane(&mut w);
    type_in(&mut w, "pane.data.BpmnDocumentation", "Checks stock.");
    assert_eq!(values(&mut w, &[a, b], "BpmnDocumentation"), ["Checks stock.", "Checks stock."]);
    click_on(&mut w, "pane.data.BpmnDocumentation.edit");
    click_on(&mut w, "documentation.box");
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "Counts the boxes.");
    click_on(&mut w, "documentation.ok");
    assert_eq!(values(&mut w, &[a, b], "BpmnDocumentation"), ["Counts the boxes.", "Counts the boxes."]);
}

#[test]
fn define_shape_data_works_on_the_shape_whose_rows_are_listed() {
    let mut w = edit_window([1280.0, 900.0]);
    let plain = drop_on(&mut w, "rectangle", 2.0, 2.0);
    let with_rows = drop_on(&mut w, "process", 5.0, 5.0);
    select(&mut w, &[plain, with_rows]);
    open_pane(&mut w);
    assert!(w.state().element("pane.data.Cost").is_some(), "the shape with rows gives them");
    click_on(&mut w, "pane.shape_data.define");
    assert_eq!(w.state().window_state()["shapeData"]["define"]["id"], with_rows);
}

#[test]
fn shapes_without_data_are_told_so_and_define_shape_data_stays_offered() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_on(&mut w, "rectangle", 2.0, 2.0);
    let b = drop_on(&mut w, "rectangle", 5.0, 5.0);
    select(&mut w, &[a, b]);
    open_pane(&mut w);
    w.get_by_label("2 selected shapes have no shape data. Define Shape Data adds fields to the first one.");
    assert!(w.state().element("pane.shape_data.define").is_some_and(|e| e.enabled));
    click_on(&mut w, "pane.shape_data.define");
    assert_eq!(w.state().window_state()["shapeData"]["define"]["id"], a, "the first selected");
}

#[test]
fn guides_selected_beside_the_shapes_are_passed_over() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drop_on(&mut w, "process", 3.0, 5.0);
    let b = drop_on(&mut w, "process", 6.0, 5.0);
    run_command(&mut w, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 1.0}));
    run_command(&mut w, "edit.selectByType", json!({"types": ["shape", "guide"]}));
    assert_eq!(w.state().selection(), [a, b]);
    assert!(!w.state().selected_guide_ids().is_empty(), "the fixture: a guide is selected too");
    open_pane(&mut w);
    w.get_by_label("Shape Data - 2 shapes selected");
    w.get_by_label("2 shapes and 1 guide are selected.");
    type_in(&mut w, "pane.data.Owner", "Ann");
    assert_eq!(values(&mut w, &[a, b], "Owner"), ["Ann", "Ann"]);
}

/// What the pane shows is asked of the engine once when the selection or the drawing changes, and not again while neither does.
#[test]
fn several_shapes_are_asked_about_once_for_each_change() {
    let (mut w, [a, b, _]) = three();
    let asked = |w: &mut Window, change: &dyn Fn(&mut Window)| {
        let before = work::work().data_queries;
        change(w);
        for _ in 0..5 {
            w.step();
        }
        work::work().data_queries - before
    };
    assert_eq!(asked(&mut w, &|_| {}), 0, "nothing changed");
    assert_eq!(asked(&mut w, &|w| select(w, &[a, b])), 1);
    assert_eq!(asked(&mut w, &|w| run_command(w, "edit.selectAll", json!({}))), 1);
    assert_eq!(asked(&mut w, &|w| select(w, &[a])), 1, "a click on one shape");
}
