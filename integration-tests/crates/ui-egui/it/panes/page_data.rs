//! The Shape Data window with nothing selected: it lists the page's own data and takes new values.

use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::panes::panes::{click_on, is_enabled, open, shown_in, type_in, undo};
use crate::support::{Window, run_command};

/// A window on a new drawing with the Shape Data window open and nothing selected.
fn pane_window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    open(&mut w, "shape_data");
    w
}

/// [`pane_window`] whose page holds the three rows of its process.
fn process_window() -> Window {
    let mut w = pane_window();
    run_command(&mut w, "bpmn.process_set", json!({"version": "1.2"}));
    w
}

/// The value `shapedata.list` gives for the row of page `page`.
fn value_of(w: &mut Window, page: u32, row: &str) -> String {
    let listed = w.state_mut().execute("shapedata.list", &json!({"page": page, "hidden": true})).unwrap();
    let fields: &Vec<Value> = listed["fields"].as_array().unwrap();
    fields.iter().find(|field| field["row"] == row).unwrap()["value"].as_str().unwrap().to_owned()
}

fn steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// Adds the row `name` of the type `kind` (2 number, 3 boolean, 5 date) to page 1.
fn add_row(w: &mut Window, name: &str, kind: u32) {
    run_command(w, "sheet.add_row", json!({"page": 1, "section": "Prop", "name": name}));
    run_command(w, "sheet.set_cell", json!({"page": 1, "cell": format!("Prop.{name}.Type"), "formula": kind.to_string()}));
}

/// With nothing selected the window is titled for the page and lists the page's rows with their labels, each with a box that takes a value.
/// Define Shape Data needs a shape.
#[test]
fn nothing_selected_lists_the_rows_of_the_page() {
    let w = process_window();
    w.get_by_label("Shape Data - ThePage");
    for (row, label) in [("BpmnDocumentation", "Description"), ("BpmnVersion", "Version"), ("BpmnAuthor", "Author")] {
        let name = format!("pane.data.{row}");
        assert!(w.state().element(&name).is_some(), "{row} is listed");
        assert!(is_enabled(&w, &name), "{row} takes a value");
        assert!(w.query_all_by_label(label).next().is_some(), "the label {label}");
    }
    assert_eq!(shown_in(&w, "pane.data.BpmnVersion"), "1.2");
    assert!(w.query_by_label_contains("not shown yet").is_none());
    assert!(!is_enabled(&w, "pane.shape_data.define"), "a page's rows are not defined here");
}

/// A value typed and ended with Enter is one step on the page, and Undo takes it back.
#[test]
fn a_value_typed_in_a_page_row_is_one_step() {
    let mut w = process_window();
    let before = steps(&w);
    type_in(&mut w, "pane.data.BpmnAuthor", "Ana");
    assert_eq!(value_of(&mut w, 1, "BpmnAuthor"), "Ana");
    assert_eq!(steps(&w), before + 1);
    assert_eq!(shown_in(&w, "pane.data.BpmnAuthor"), "Ana");
    undo(&mut w);
    assert_eq!(value_of(&mut w, 1, "BpmnAuthor"), "");
    assert_eq!(shown_in(&w, "pane.data.BpmnAuthor"), "");
}

/// The rows of a page have the editors and the refusals of a shape's: words under the box for a value that is no number, a drop-down for
/// a yes or no, and the date picker for a date.
#[test]
fn a_page_row_has_the_editor_and_the_refusal_of_its_type() {
    let mut w = process_window();
    add_row(&mut w, "Qty", 2);
    add_row(&mut w, "Done", 3);
    add_row(&mut w, "Due", 5);
    let before = steps(&w);
    type_in(&mut w, "pane.data.Qty", "twelve");
    let why = w.state().pane_field_refusal("pane.data.Qty").unwrap_or_default().to_owned();
    assert!(why.contains("twelve") && why.contains("number"), "{why:?}");
    assert_eq!(steps(&w), before);
    click_on(&mut w, "pane.data.Done");
    click_on(&mut w, "pane.data.Done.item.0");
    assert_eq!(value_of(&mut w, 1, "Done"), "1");
    assert_eq!(steps(&w), before + 1);
    click_on(&mut w, "pane.data.Due");
    click_on(&mut w, "pane.data.Due.pick");
    click_on(&mut w, "datepicker.today");
    assert!(!value_of(&mut w, 1, "Due").is_empty());
    assert_eq!(steps(&w), before + 2);
}

/// A selected shape shows its own rows, and Escape shows the page's again.
#[test]
fn selecting_a_shape_shows_its_rows_and_escape_shows_the_pages() {
    let mut w = process_window();
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Owner", "type": "string"}]}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    assert!(w.state().element("pane.data.Owner").is_some(), "the shape's row");
    assert!(w.state().element("pane.data.BpmnVersion").is_none(), "not the page's");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("pane.data.Owner").is_none());
    assert!(w.state().element("pane.data.BpmnVersion").is_some(), "the page's rows again");
}

/// A description of several lines cannot be edited in its one-line box, which shows the first line and an ellipsis.
#[test]
fn a_description_of_several_lines_is_read_only_and_shows_its_first_line() {
    let mut w = process_window();
    run_command(&mut w, "bpmn.process_set", json!({"description": "First line\nSecond line"}));
    assert_eq!(shown_in(&w, "pane.data.BpmnDocumentation"), "First line\u{2026}");
    assert!(!is_enabled(&w, "pane.data.BpmnDocumentation"));
    let before = steps(&w);
    click_on(&mut w, "pane.data.BpmnDocumentation");
    type_text(&mut w, "x");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(steps(&w), before);
    assert_eq!(value_of(&mut w, 1, "BpmnDocumentation"), "First line\nSecond line");
}

/// Each page lists its own rows.
#[test]
fn another_page_lists_its_own_rows() {
    let mut w = process_window();
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    run_command(&mut w, "page.select", json!({"id": 2}));
    run_command(&mut w, "bpmn.process_set", json!({"page": 2, "author": "Bo"}));
    assert_eq!(shown_in(&w, "pane.data.BpmnAuthor"), "Bo");
    assert_eq!(shown_in(&w, "pane.data.BpmnVersion"), "");
    run_command(&mut w, "page.select", json!({"id": 1}));
    assert_eq!(shown_in(&w, "pane.data.BpmnAuthor"), "");
    assert_eq!(shown_in(&w, "pane.data.BpmnVersion"), "1.2");
}

/// A page with no rows says so.
#[test]
fn a_page_without_rows_says_so() {
    let w = pane_window();
    w.get_by_label("Shape Data - ThePage");
    w.get_by_label("The page has no shape data.");
}
