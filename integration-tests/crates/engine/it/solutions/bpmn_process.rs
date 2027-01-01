//! `bpmn.process` and `bpmn.process_set`: the description, version and author of a page's process, rows of the page's own Shape Data that a text field, `shapedata.list` and
//! `shapedata.set` read as they read any row.

use diacraft_engine::draw::{shown_text_view, typing_target};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{Snapshot, blank_session, check_session, run, snapshot};

fn number(value: &Value) -> u32 {
    u32::try_from(value.as_u64().unwrap_or_else(|| panic!("not a number: {value}"))).unwrap()
}

/// The answer of `bpmn.process`, which changes nothing and makes no undo step.
fn process(s: &mut Session, params: Value) -> Value {
    let before = snapshot(s);
    let answer = run(s, "bpmn.process", params);
    assert_eq!(snapshot(s), before);
    answer
}

/// What the session holds, but for its journal: a command that changes nothing is in it as one that does.
fn held(s: &Session) -> Snapshot {
    Snapshot { journal: Vec::new(), ..snapshot(s) }
}

fn set(s: &mut Session, params: Value) -> Value {
    run(s, "bpmn.process_set", params)
}

/// The description, the version, the author and whether the page holds rows.
fn told(answer: &Value) -> (&str, &str, &str, bool) {
    let text = |key: &str| answer[key].as_str().unwrap_or_else(|| panic!("no {key} in {answer}"));
    (text("description"), text("version"), text("author"), answer["held"].as_bool().unwrap())
}

fn page_rows(s: &mut Session, page: u32) -> Vec<Value> {
    run(s, "shapedata.list", json!({"page": page}))["fields"].as_array().unwrap().clone()
}

fn labels(fields: &[Value]) -> Vec<&str> {
    fields.iter().map(|field| field["label"].as_str().unwrap()).collect()
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

/// The words of the refusal of a call, which changes nothing.
fn refused(s: &mut Session, command: &str, params: Value) -> String {
    let before = snapshot(s);
    let e = s.execute(command, &params).expect_err("the call is refused");
    assert_eq!(snapshot(s), before, "{command} {params}");
    match e {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg,
        other => panic!("{command} {params}: {other}"),
    }
}

/// The text that the first field of shape `id` on page `page` shows: where typing on a group sends the words.
fn shown(s: &Session, page: u32, id: u32) -> String {
    shown_text_view(doc(s), page, typing_target(doc(s), page, id)).unwrap().fields[0].text.clone()
}

/// Adds the row `name` to the Shape Data of page 1, of the type code `kind`, with `items` as the list of a list row.
fn add_page_row(s: &mut Session, name: &str, kind: u32, items: &str) {
    let offered = run(s, "sheet.sections", json!({"page": 1}));
    let without = offered["can_add"].as_array().unwrap().iter().any(|offer| offer["section"] == "Prop");
    if without {
        run(s, "sheet.add_section", json!({"page": 1, "section": "Prop"}));
    }
    run(s, "sheet.add_row", json!({"page": 1, "section": "Prop", "name": name}));
    if without {
        // A section is added with one row, which no test asked for.
        run(s, "sheet.delete_row", json!({"page": 1, "section": "Prop", "row": "Row_1"}));
    }
    run(s, "sheet.set_cell", json!({"page": 1, "cell": format!("Prop.{name}.Type"), "formula": kind.to_string()}));
    if !items.is_empty() {
        run(s, "sheet.set_cell", json!({"page": 1, "cell": format!("Prop.{name}.Format"), "formula": format!("\"{items}\"")}));
    }
}

/// What the Page Info of the Field dialog offers for page 1: the id, the label and the formula of each field.
fn page_info(s: &mut Session) -> Vec<(String, String, String)> {
    let answer = run(s, "text.field_choices", json!({"page": 1}));
    let category = answer["categories"].as_array().unwrap().iter().find(|category| category["id"] == "page").unwrap();
    let text = |field: &Value, key: &str| field[key].as_str().unwrap().to_owned();
    category["fields"].as_array().unwrap().iter().map(|field| (text(field, "id"), text(field, "label"), text(field, "formula"))).collect()
}

#[test]
fn bm_v35_one_value_makes_the_three_rows_in_one_step() {
    let mut s = blank_session();
    assert_eq!(told(&process(&mut s, json!({}))), ("", "", "", false));
    assert!(page_rows(&mut s, 1).is_empty());
    let before = steps(&s);
    let made = set(&mut s, json!({"version": "1.2"}));
    assert_eq!(told(&made), ("", "1.2", "", true));
    assert_eq!(made["page"], 1);
    assert_eq!(made["name"].as_str(), Some(&*doc(&s).page(1).unwrap().name));
    assert_eq!(labels(&page_rows(&mut s, 1)), ["Description", "Version", "Author"]);
    assert_eq!(steps(&s), before + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Process Properties"));
    let unchanged = held(&s);
    assert_eq!(set(&mut s, json!({"version": "1.2"})), made);
    assert_eq!(held(&s), unchanged, "the same call again makes no step");
    assert_eq!(s.journal().last().map(|(id, _)| id.as_str()), Some("bpmn.process_set"), "the journal has the call that changed nothing");
    // A call that names no value changes nothing either.
    assert_eq!(set(&mut s, json!({})), made);
    assert_eq!(held(&s), unchanged);
    run(&mut s, "edit.undo", json!({}));
    assert!(page_rows(&mut s, 1).is_empty());
    assert_eq!(told(&process(&mut s, json!({}))), ("", "", "", false));
    check_session(&s).unwrap();
}

#[test]
fn an_empty_value_given_first_makes_no_row_and_one_given_later_keeps_the_row() {
    let mut s = blank_session();
    let before = held(&s);
    assert_eq!(told(&set(&mut s, json!({"version": "", "author": ""}))), ("", "", "", false));
    assert_eq!(held(&s), before);
    set(&mut s, json!({"version": "1.2", "author": "Ana Ruiz"}));
    assert_eq!(told(&set(&mut s, json!({"version": ""}))), ("", "", "Ana Ruiz", true));
    assert_eq!(labels(&page_rows(&mut s, 1)), ["Description", "Version", "Author"]);
}

#[test]
fn bm_v36_the_three_values_are_in_every_type_of_drawing_that_is_saved_and_opened() {
    let mut s = blank_session();
    set(&mut s, json!({"description": "First line\r\nSecond line\n\nFourth", "version": "1.2", "author": "Ana Ruiz"}));
    let held = process(&mut s, json!({}));
    assert_eq!(told(&held), ("First line\nSecond line\n\nFourth", "1.2", "Ana Ruiz", true));
    let dir = Dir::new();
    for extension in ["vsdx", "odg", "diacraft"] {
        let path = dir.path(&format!("process.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut opened = Session::isolated();
        run(&mut opened, "file.open", json!({"path": path}));
        assert_eq!(process(&mut opened, json!({})), held, "as .{extension}");
    }
}

#[test]
fn bm_v37_a_field_reads_the_page_row_and_follows_it_in_the_same_step() {
    let mut s = blank_session();
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 6.0);
    set(&mut s, json!({"version": "1.2"}));
    let put = run(&mut s, "text.insert_field", json!({"id": task, "category": "page", "field": "prop.BpmnVersion"}));
    assert_eq!((put["formula"].as_str(), put["shown"].as_str()), (Some("ThePage!Prop.BpmnVersion"), Some("1.2")));
    let before = steps(&s);
    set(&mut s, json!({"version": "1.3"}));
    assert_eq!(steps(&s), before + 1);
    assert_eq!(shown(&s, 1, task), "1.3");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&s, 1, task), "1.2");
    assert_eq!(told(&process(&mut s, json!({}))).1, "1.2");
    check_session(&s).unwrap();
}

#[test]
fn a_field_of_one_of_the_three_makes_the_rows_in_the_step_that_puts_it() {
    let mut s = blank_session();
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 6.0);
    let before = snapshot(&s);
    let put = run(&mut s, "text.insert_field", json!({"id": task, "category": "page", "field": "prop.bpmnauthor"}));
    assert_eq!(put["formula"], "ThePage!Prop.BpmnAuthor");
    assert_eq!(labels(&page_rows(&mut s, 1)), ["Description", "Version", "Author"]);
    set(&mut s, json!({"author": "Ana Ruiz"}));
    assert_eq!(shown(&s, 1, task), "Ana Ruiz");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn bm_v38_a_version_past_its_limit_or_with_a_line_end_is_refused_in_words() {
    let mut s = blank_session();
    set(&mut s, json!({"version": "1.2"}));
    let long = "1".repeat(256);
    assert!(refused(&mut s, "bpmn.process_set", json!({"version": long})).contains("Version takes at most 255 characters"));
    assert!(refused(&mut s, "bpmn.process_set", json!({"version": "1\n2"})).contains("Version is one line"));
    // One value that is refused refuses the call: the author beside it is not written.
    assert!(refused(&mut s, "bpmn.process_set", json!({"version": long, "author": "Ana Ruiz"})).contains("at most 255"));
    assert!(refused(&mut s, "bpmn.process_set", json!({"author": 3})).contains("author"));
    assert!(refused(&mut s, "bpmn.process_set", json!({"page": 9, "version": "2"})).contains("there is no page 9"));
    assert_eq!(told(&set(&mut s, json!({"version": "1".repeat(255)}))).1.len(), 255);
}

#[test]
fn a_description_holds_32768_characters_and_no_more() {
    let mut s = blank_session();
    let most = "a".repeat(32_768);
    assert!(refused(&mut s, "bpmn.process_set", json!({"description": format!("{most}a")})).contains("Description takes at most 32768 characters"));
    assert_eq!(told(&set(&mut s, json!({"description": most}))).0.len(), 32_768);
    assert!(page_rows(&mut s, 1).iter().any(|field| field["value"] == most.as_str()));
}

#[test]
fn a_hidden_row_is_read() {
    let mut s = blank_session();
    set(&mut s, json!({"version": "1.2"}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "Prop.BpmnVersion.Invisible", "formula": "TRUE"}));
    assert_eq!(told(&process(&mut s, json!({}))), ("", "1.2", "", true));
}

#[test]
fn bm_v39_a_copy_of_a_page_has_its_values_and_a_new_page_has_none() {
    let mut s = blank_session();
    set(&mut s, json!({"version": "1.3"}));
    let copy = number(&run(&mut s, "page.duplicate", json!({"id": 1}))["id"]);
    assert_eq!(told(&process(&mut s, json!({"page": copy}))).1, "1.3");
    set(&mut s, json!({"page": copy, "version": "2.0"}));
    assert_eq!(told(&process(&mut s, json!({"page": 1}))).1, "1.3");
    let new = number(&run(&mut s, "page.add", json!({}))["id"]);
    assert_eq!(told(&process(&mut s, json!({"page": new}))), ("", "", "", false));
}

#[test]
fn bm_v57_the_rows_of_a_page_are_listed_and_entered_without_a_shape() {
    let mut s = blank_session();
    set(&mut s, json!({"version": "1.2"}));
    let listed = run(&mut s, "shapedata.list", json!({"page": 1}));
    assert_eq!((&listed["id"], &listed["page"]), (&Value::Null, &json!(1)));
    assert_eq!(listed["name"].as_str(), Some(&*doc(&s).page(1).unwrap().name));
    assert_eq!(labels(listed["fields"].as_array().unwrap()), ["Description", "Version", "Author"]);
    let entered = run(&mut s, "shapedata.set", json!({"page": 1, "row": "BpmnAuthor", "value": "Ana Ruiz"}));
    assert_eq!((&entered["id"], &entered["changed"]), (&Value::Null, &json!(true)));
    assert_eq!(told(&process(&mut s, json!({}))).2, "Ana Ruiz");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(told(&process(&mut s, json!({}))).2, "");
    assert!(refused(&mut s, "shapedata.list", json!({"page": 9})).contains("there is no page 9"));
    assert!(refused(&mut s, "shapedata.list", json!({})).contains("id"));
    assert!(refused(&mut s, "shapedata.set", json!({"row": "BpmnAuthor", "value": "x"})).contains("id"));
    assert!(refused(&mut s, "shapedata.set", json!({"page": 1, "row": "Missing", "value": "x"})).contains("the page has no shape data row named"));
    assert!(refused(&mut s, "shapedata.define", json!({"page": 1, "fields": []})).contains("cannot be defined"));
}

/// The value a `shapedata.set` leaves in its row, or the words of its refusal.
fn entered(s: &mut Session, params: Value) -> Result<Value, String> {
    let row = params["row"].clone();
    match s.execute("shapedata.set", &params) {
        Ok(answer) => Ok(answer["fields"].as_array().unwrap().iter().find(|field| field["row"] == row).unwrap()["value"].clone()),
        Err(EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. }) => Err(msg),
        Err(other) => panic!("{params}: {other}"),
    }
}

#[test]
fn a_page_row_takes_and_refuses_what_a_shape_row_of_its_type_does() {
    let mut s = blank_session();
    add_page_row(&mut s, "When", 5, "");
    add_page_row(&mut s, "Size", 1, "S;M");
    let shape = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(
        &mut s,
        "shapedata.define",
        json!({"id": shape, "fields": [{"name": "When", "type": "date"}, {"name": "Size", "type": "fixed_list", "format": "S;M"}]}),
    );
    for (row, value) in [("When", "not a date"), ("Size", "XL"), ("Size", "M"), ("When", "2026-12-24")] {
        let on_shape = entered(&mut s, json!({"id": shape, "row": row, "value": value}));
        let on_page = entered(&mut s, json!({"page": 1, "row": row, "value": value}));
        assert_eq!(on_page, on_shape, "{row} = {value}");
        assert_eq!(on_page.is_err(), matches!(value, "not a date" | "XL"), "{row} = {value}: {on_page:?}");
    }
}

#[test]
fn bm_v58_a_field_on_a_background_page_reads_the_background_pages_row() {
    let mut s = blank_session();
    let back = number(&run(&mut s, "page.add", json!({"background": true}))["id"]);
    set(&mut s, json!({"page": back, "version": "9"}));
    set(&mut s, json!({"page": 1, "version": "1.3"}));
    run(&mut s, "page.background", json!({"background": back, "page": 1}));
    let stamp = number(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": back, "x": 2, "y": 2}))["id"]);
    let put = run(&mut s, "text.insert_field", json!({"id": stamp, "page": back, "category": "page", "field": "prop.BpmnVersion"}));
    assert_eq!((put["formula"].as_str(), put["shown"].as_str()), (Some("ThePage!Prop.BpmnVersion"), Some("9")));
    set(&mut s, json!({"page": 1, "version": "1.4"}));
    assert_eq!(shown(&s, back, stamp), "9", "the page in front does not change what the background's field reads");
}

#[test]
fn a_field_keeps_its_last_value_when_its_page_row_is_gone() {
    let mut s = blank_session();
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 6.0);
    set(&mut s, json!({"version": "1.2"}));
    let put = run(&mut s, "text.insert_field", json!({"id": task, "category": "page", "field": "prop.BpmnVersion"}));
    assert_eq!((put["formula"].as_str(), put["shown"].as_str()), (Some("ThePage!Prop.BpmnVersion"), Some("1.2")));
    run(&mut s, "sheet.delete_row", json!({"page": 1, "section": "Prop", "row": "BpmnVersion"}));
    assert_eq!(shown(&s, 1, task), "1.2");
    let refreshed = run(&mut s, "text.update_fields", json!({"id": task}));
    assert_eq!((&refreshed["updated"], &refreshed["examined"]), (&json!(0), &json!(1)), "{refreshed}");
    assert_eq!(shown(&s, 1, task), "1.2");

    let back = number(&run(&mut s, "page.add", json!({"background": true}))["id"]);
    set(&mut s, json!({"page": back, "version": "1.2"}));
    run(&mut s, "page.background", json!({"background": back, "page": 1}));
    let stamp = number(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": back, "x": 2, "y": 2}))["id"]);
    let put = run(&mut s, "text.insert_field", json!({"id": stamp, "page": back, "category": "page", "field": "prop.BpmnVersion"}));
    assert_eq!((put["formula"].as_str(), put["shown"].as_str()), (Some("ThePage!Prop.BpmnVersion"), Some("1.2")));
    run(&mut s, "sheet.delete_row", json!({"page": back, "section": "Prop", "row": "BpmnVersion"}));
    assert_eq!(shown(&s, back, stamp), "1.2");
    let refreshed = run(&mut s, "text.update_fields", json!({"id": stamp, "page": back}));
    assert_eq!((&refreshed["updated"], &refreshed["examined"]), (&json!(0), &json!(1)), "{refreshed}");
    assert_eq!(shown(&s, back, stamp), "1.2");
    check_session(&s).unwrap();
}

#[test]
fn bm_v62_a_page_with_no_element_and_no_rule_set_is_no_bpmn_page() {
    let mut s = blank_session();
    let new = process(&mut s, json!({}));
    assert_eq!((&new["bpmn"], &new["held"]), (&json!(false), &json!(false)));
    drop_shape(&mut s, "bpmn.task", 3.0, 6.0);
    let dropped = process(&mut s, json!({}));
    assert_eq!((&dropped["bpmn"], &dropped["held"]), (&json!(true), &json!(false)));
}

#[test]
fn e1_one_element_on_page_two_makes_page_two_a_bpmn_page_until_it_goes() {
    let mut s = blank_session();
    let two = number(&run(&mut s, "page.add", json!({}))["id"]);
    let task = number(&run(&mut s, "shape.drop", json!({"master": "bpmn.task", "page": two, "x": 3, "y": 6}))["id"]);
    assert_eq!(process(&mut s, json!({"page": two}))["bpmn"], true);
    assert_eq!(process(&mut s, json!({"page": 1}))["bpmn"], false);
    run(&mut s, "shape.delete", json!({"page": two, "ids": [task]}));
    assert_eq!(process(&mut s, json!({"page": two}))["bpmn"], false);
}

#[test]
fn page_info_lists_the_pages_rows_after_its_own_fields_and_on_a_bpmn_page_the_three_always() {
    let mut s = blank_session();
    let own = page_info(&mut s);
    assert!(!own.iter().any(|(id, ..)| id.starts_with("prop.")), "a page with no row and no element lists its own fields: {own:?}");
    add_page_row(&mut s, "Cost", 2, "");
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "Prop.Cost.Label", "formula": "\"Total cost\""}));
    let with_row = page_info(&mut s);
    assert_eq!(with_row[..own.len()], own[..]);
    let cost = ("prop.Cost".to_owned(), "Total cost".to_owned(), "ThePage!Prop.Cost".to_owned());
    assert_eq!(with_row[own.len()..], *std::slice::from_ref(&cost));
    drop_shape(&mut s, "bpmn.task", 3.0, 6.0);
    let three = [("BpmnDocumentation", "Description"), ("BpmnVersion", "Version"), ("BpmnAuthor", "Author")]
        .map(|(row, label)| (format!("prop.{row}"), label.to_owned(), format!("ThePage!Prop.{row}")));
    let on_bpmn = page_info(&mut s);
    assert_eq!(on_bpmn[own.len()..][0], cost);
    assert_eq!(on_bpmn[own.len() + 1..], three);
    // Once the rows are made they are listed once.
    set(&mut s, json!({"version": "1"}));
    assert_eq!(page_info(&mut s).len(), on_bpmn.len());
}

#[test]
fn a_field_of_a_row_that_the_page_lacks_is_refused() {
    let mut s = blank_session();
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 6.0);
    let words = refused(&mut s, "text.insert_field", json!({"id": task, "category": "page", "field": "prop.Nothing"}));
    assert!(words.contains("the page has no shape data row named"), "{words}");
    let words = refused(&mut s, "text.insert_field", json!({"id": task, "category": "page", "field": "prop.1x"}));
    assert!(words.contains("no formula can write"), "{words}");
}
