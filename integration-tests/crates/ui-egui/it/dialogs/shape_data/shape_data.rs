//! Shape Data in the window: the Shape Data pane (Data, Show/Hide, Shape Data Window), the Define Shape Data dialog and the question a drop asks. The pointer and the keyboard are given to egui
//! as a person's would be, and what is checked is the document the commands changed and what the window drew.

mod copy_asks;
mod define_controls;

use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use diacraft_engine::prefs::recent::TimeZone;
use diacraft_engine::prefs::{LocaleSource, RecentStore};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, work};

use crate::edit::text::editing::{at, drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, click, elements_named, fast_window, move_to, press, run_command};

// ---- the date picker -----------------------------------------------------------------------------------------------------------------------

/// 4 March 2026, 15:00 UTC, in seconds since 1970: the moment the clock of these windows stands at.
pub(crate) const NOW: i64 = 1_772_636_400;

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

pub(crate) fn click_on(w: &mut Window, name: &str) {
    let to = rect_of(w, name).center();
    click(w, to);
    w.rest();
}

fn panes(w: &Window) -> Value {
    w.state().window_state()["panes"].clone()
}

/// A rectangle dropped at (4, 5) and selected.
fn window_with_a_shape() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    (w, id)
}

fn define(w: &mut Window, id: u32, fields: Value) {
    run_command(w, "shapedata.define", json!({"id": id, "fields": fields}));
}

fn open_pane(w: &mut Window) {
    run_command(w, "window.pane", json!({"pane": "shape_data", "shown": true}));
}

/// The fields `shapedata.list` gives, hidden ones too.
fn fields(w: &mut Window, id: u32) -> Vec<Value> {
    w.state_mut().execute("shapedata.list", &json!({"id": id, "hidden": true})).unwrap()["fields"].as_array().unwrap().clone()
}

pub(crate) fn value_of(w: &mut Window, id: u32, row: &str) -> String {
    fields(w, id).iter().find(|f| f["row"] == row).unwrap()["value"].as_str().unwrap().to_owned()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// Types `text` in the field `name` and ends it with Enter: one value, as a person types it.
fn type_in(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
    key(w, Key::Enter, Modifiers::NONE);
}

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn typed() -> (Window, u32) {
    let (mut w, id) = window_with_a_shape();
    define(
        &mut w,
        id,
        json!([
            {"label": "Owner", "name": "Owner", "type": "string", "prompt": "Who owns it"},
            {"label": "Qty", "name": "Qty", "type": "number", "format": "0.00"},
            {"label": "Pick", "name": "Pick", "type": "fixed_list", "format": "Red;Green;Blue"},
            {"label": "Done", "name": "Done", "type": "boolean"},
            {"label": "Tag", "name": "Tag", "type": "variable_list", "format": "Red;Green"},
            {"label": "Secret", "name": "Secret", "type": "string", "invisible": true},
        ]),
    );
    (w, id)
}

// ---- the pane ----------------------------------------------------------------------------------------------------------------------------

/// Data, Show/Hide, Shape Data Window and View, Task Panes, Shape Data open the pane, titled with the name of the shape selected; a click on the check box again closes it.
#[test]
fn the_data_tab_and_the_view_menu_open_the_pane_titled_with_the_shapes_name() {
    let (mut w, _) = window_with_a_shape();
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    assert!(w.state().element("ribbon.Data.ShapeDataWindow").is_some_and(|e| e.enabled), "the check box works");
    press(&mut w, "ribbon.Data.ShapeDataWindow");
    assert_eq!(panes(&w), json!([["shape_data"]]));
    w.get_by_label("Shape Data - Rectangle");
    press(&mut w, "ribbon.Data.ShapeDataWindow");
    assert_eq!(panes(&w), json!([]), "the same box closes it");
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    press(&mut w, "ribbon.View.TaskPanesMenu");
    assert!(w.state().element("menu.ShapeDataWindowShowHide").is_some_and(|e| e.enabled), "View, Task Panes lists it");
    click_on(&mut w, "menu.ShapeDataWindowShowHide");
    assert_eq!(panes(&w), json!([["shape_data"]]));
    assert_eq!(w.state().ui_panics(), 0);
}

/// With no shape selected the title is "Shape Data - ThePage", and with several it says how many and the rows are those of the first selected that has any.
#[test]
fn with_no_shape_the_pane_lists_the_page_and_with_several_the_rows_of_the_first_that_has_any() {
    let (mut w, id) = typed();
    open_pane(&mut w);
    assert!(w.state().element("pane.data.Owner").is_some(), "one shape selected: its fields");
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.get_by_label("Shape Data - ThePage");
    assert!(w.state().element("pane.data.Owner").is_none());
    drag_tile_to(&mut w, "Ellipse", 7.0, 3.0);
    let other = *shape_ids(&w).last().unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [other, id]}));
    w.get_by_label("Shape Data - 2 shapes selected");
    assert!(w.state().element("pane.data.Owner").is_some(), "the shape with rows gives them");
    run_command(&mut w, "edit.select", json!({"ids": [other]}));
    assert!(w.state().element("pane.data.Owner").is_none(), "the other shape has no shape data");
    assert!(w.state().element("pane.shape_data.define").is_some_and(|e| e.enabled), "but its pane offers Define Shape Data");
}

/// A value typed in a text box is one `shapedata.set` (one undo step) when Enter is pressed; a field shows the value through its format; a value that is no value of the type is refused in words under the
/// field and changes nothing.
#[test]
fn a_value_typed_in_a_field_is_one_undo_step_and_a_refusal_is_said_under_the_field() {
    let (mut w, id) = typed();
    open_pane(&mut w);
    let steps = undo_steps(&w);
    type_in(&mut w, "pane.data.Owner", "Ann Lee");
    assert_eq!(value_of(&mut w, id, "Owner"), "Ann Lee");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    type_in(&mut w, "pane.data.Qty", "12.5");
    assert_eq!(value_of(&mut w, id, "Qty"), "12.5");
    assert_eq!(w.state().pane_field_text("pane.data.Qty"), Some("12.50"), "shown through the format 0.00");
    assert_eq!(w.state().pane_field_text("pane.data.Owner"), Some("Ann Lee"));
    // Refused: the words are under the field, and the drawing is as it was.
    let steps = undo_steps(&w);
    type_in(&mut w, "pane.data.Qty", "twelve");
    let words = w.state().pane_field_refusal("pane.data.Qty").unwrap_or_default().to_owned();
    assert!(words.contains("twelve") && words.contains("number"), "{words}");
    assert_eq!(value_of(&mut w, id, "Qty"), "12.5");
    assert_eq!(undo_steps(&w), steps);
    // Undo takes the value typed before it back, and the pane follows.
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(value_of(&mut w, id, "Qty"), "");
    assert_eq!(w.state().pane_field_text("pane.data.Qty"), Some(""));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A value past the limit typed in the Shape Data window is cut and the status bar says so.
#[test]
fn a_value_pasted_past_the_limit_is_cut_and_the_status_bar_says_so() {
    let (mut w, id) = typed();
    open_pane(&mut w);
    let past = "x".repeat(32_769);
    type_in(&mut w, "pane.data.Owner", &past);
    assert_eq!(value_of(&mut w, id, "Owner").chars().count(), 32_768);
    let words = w.state().notice().unwrap_or_default().to_owned();
    assert!(words.contains("32,768 characters and was cut"), "{words}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A field that is not changed by typing in it sends nothing: a box passed through, or one left with the same text.
#[test]
fn a_box_passed_through_or_left_as_it_was_sends_nothing() {
    let (mut w, id) = typed();
    open_pane(&mut w);
    type_in(&mut w, "pane.data.Owner", "Ann");
    let steps = undo_steps(&w);
    click_on(&mut w, "pane.data.Owner");
    key(&mut w, Key::Tab, Modifiers::NONE);
    type_in(&mut w, "pane.data.Owner", "Ann");
    assert_eq!(undo_steps(&w), steps, "the same value is no step");
    assert_eq!(value_of(&mut w, id, "Owner"), "Ann");
}

/// A fixed list and a boolean are drop-downs; a variable list's drop-down has New value..., which turns the row into a text box that takes the keys at once.
#[test]
fn lists_and_booleans_are_drop_downs_and_a_variable_list_takes_a_new_value() {
    let (mut w, id) = typed();
    open_pane(&mut w);
    click_on(&mut w, "pane.data.Pick");
    for n in 0..4 {
        assert!(w.state().element(&format!("pane.data.Pick.item.{n}")).is_some(), "item {n}: the three items and (blank)");
    }
    click_on(&mut w, "pane.data.Pick.item.1");
    assert_eq!(value_of(&mut w, id, "Pick"), "Green");
    click_on(&mut w, "pane.data.Done");
    click_on(&mut w, "pane.data.Done.item.0");
    assert_eq!(value_of(&mut w, id, "Done"), "1");
    click_on(&mut w, "pane.data.Done");
    click_on(&mut w, "pane.data.Done.item.1");
    assert_eq!(value_of(&mut w, id, "Done"), "0");
    // A variable list: an item, and then a value it does not have.
    click_on(&mut w, "pane.data.Tag");
    click_on(&mut w, "pane.data.Tag.item.0");
    assert_eq!(value_of(&mut w, id, "Tag"), "Red");
    click_on(&mut w, "pane.data.Tag");
    click_on(&mut w, "pane.data.Tag.new");
    assert!(w.state().pane_field_text("pane.data.Tag").is_some(), "the row is a text box now");
    type_text(&mut w, "Violet");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(value_of(&mut w, id, "Tag"), "Violet");
    let tag = fields(&mut w, id).into_iter().find(|f| f["row"] == "Tag").unwrap();
    assert_eq!(tag["format"], "Red;Green;Violet", "the new value joined the list");
    assert!(w.state().pane_field_text("pane.data.Tag").is_none(), "and the row is a drop-down again");
}

/// A field with the Hidden box is left out of the window; the list is read once for a revision, not on every frame, and again when the drawing changes.
#[test]
fn hidden_fields_are_left_out_and_the_list_is_read_once_for_a_revision() {
    let (mut w, id) = typed();
    work::reset();
    open_pane(&mut w);
    assert!(w.state().element("pane.data.Secret").is_none(), "hidden");
    let rows: Vec<String> = ["Owner", "Qty", "Pick", "Done", "Tag"].iter().map(|r| format!("pane.data.{r}")).collect();
    for row in &rows {
        assert!(w.state().element(row).is_some(), "{row}");
    }
    let asked = work::work().data_queries;
    assert!(asked >= 1);
    for _ in 0..5 {
        w.step();
    }
    assert_eq!(work::work().data_queries, asked, "the same drawing: no new question");
    run_command(&mut w, "shapedata.set", json!({"id": id, "row": "Owner", "value": "x"}));
    assert!(work::work().data_queries > asked, "the drawing changed: asked again");
}

/// The pane follows the selection and a new drawing replaces what it kept.
#[test]
fn the_pane_follows_the_selection() {
    let (mut w, id) = typed();
    drag_tile_to(&mut w, "Ellipse", 7.0, 3.0);
    let other = *shape_ids(&w).last().unwrap();
    define(&mut w, other, json!([{"label": "Site", "name": "Site"}]));
    open_pane(&mut w);
    assert!(w.state().element("pane.data.Site").is_some() && w.state().element("pane.data.Owner").is_none());
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    assert!(w.state().element("pane.data.Owner").is_some() && w.state().element("pane.data.Site").is_none());
    run_command(&mut w, "file.new", json!({}));
    assert!(w.state().element("pane.data.Owner").is_none(), "a new drawing: nothing of the old one");
}

/// A shape with a string field `Cost` and a fixed-list field `Kind` whose labels are empty, and a field labelled `Part Number`.
fn shape_with_unlabelled_fields() -> (Window, u32) {
    let (mut w, id) = window_with_a_shape();
    define(
        &mut w,
        id,
        json!([
            {"label": "Cost", "name": "Cost"},
            {"label": "Kind", "name": "Kind", "type": "fixed_list", "format": "Alpha;Beta"},
            {"label": "Part Number", "name": "Part_Number"},
        ]),
    );
    define(
        &mut w,
        id,
        json!([
            {"row": "Cost", "label": ""},
            {"row": "Kind", "label": ""},
            {"row": "Part_Number", "label": "Part Number"},
        ]),
    );
    open_pane(&mut w);
    (w, id)
}

/// The words of the labels the pane drew (a label holds its words in the node's value).
fn label_column(w: &Window) -> Vec<String> {
    w.query_all(By::new().role(egui::accesskit::Role::Label)).filter_map(|n| n.accesskit_node().value().map(|v| v.to_string())).collect()
}

/// A field with no label shows the row's name in its label column and as the name of its text box; `shapedata.list` still answers the raw label.
#[test]
fn a_field_with_no_label_shows_the_rows_name_in_its_text_box() {
    let (mut w, id) = shape_with_unlabelled_fields();
    let labels = label_column(&w);
    assert!(labels.iter().any(|text| text == "Cost"), "the label column shows the row's name: {labels:?}");
    w.get_by_role_and_label(egui::accesskit::Role::TextInput, "Cost");
    let cost = fields(&mut w, id).into_iter().find(|f| f["row"] == "Cost").unwrap();
    assert_eq!(cost["label"], "", "the query still answers the raw label");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The same for a fixed list, whose editor is a drop-down.
#[test]
fn a_field_with_no_label_shows_the_rows_name_for_its_drop_down() {
    let (w, _) = shape_with_unlabelled_fields();
    let labels = label_column(&w);
    assert!(labels.iter().any(|text| text == "Kind"), "the label column shows the row's name: {labels:?}");
    w.get_by_role_and_label(egui::accesskit::Role::ComboBox, "Kind");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A field with a label shows the label, not the row's name.
#[test]
fn a_field_with_a_label_shows_the_label() {
    let (mut w, id) = window_with_a_shape();
    define(&mut w, id, json!([{"label": "Part Number", "name": "Part_Number"}]));
    open_pane(&mut w);
    let labels = label_column(&w);
    assert!(labels.iter().any(|text| text == "Part Number"), "{labels:?}");
    assert!(!labels.iter().any(|text| text == "Part_Number"), "the row's name is not shown");
    w.get_by_role_and_label(egui::accesskit::Role::TextInput, "Part Number");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The text laid out for the label `words` of the last frame.
fn laid_out(w: &Window, words: &str) -> std::sync::Arc<egui::Galley> {
    fn find(shape: &egui::Shape, words: &str) -> Option<std::sync::Arc<egui::Galley>> {
        match shape {
            egui::Shape::Text(t) if t.galley.job.text == words => Some(t.galley.clone()),
            egui::Shape::Vec(inner) => inner.iter().find_map(|s| find(s, words)),
            _ => None,
        }
    }
    w.output().shapes.iter().find_map(|clipped| find(&clipped.shape, words)).unwrap_or_else(|| panic!("{words} is not drawn"))
}

/// A long label breaks onto lines in its column, and a drop-down's accessible name is the whole label.
#[test]
fn a_long_label_breaks_onto_lines_and_the_drop_down_keeps_the_whole_name() {
    let (mut w, id) = window_with_a_shape();
    define(
        &mut w,
        id,
        json!([{"label": "Replacement Part Number", "name": "Replacement_Part_Number", "type": "fixed_list", "format": "Alpha;Beta"}]),
    );
    open_pane(&mut w);
    let labels = label_column(&w);
    assert!(labels.iter().any(|text| text == "Replacement Part Number"), "the column holds the whole label: {labels:?}");
    let drawn = laid_out(&w, "Replacement Part Number");
    assert!(!drawn.elided && drawn.rows.len() >= 2, "{} rows, cut {}", drawn.rows.len(), drawn.elided);
    w.get_by_role_and_label(egui::accesskit::Role::ComboBox, "Replacement Part Number");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A label too long for three lines ends in an ellipsis, whichever editor the field has, and the fields below stay clear of it.
#[test]
fn a_label_past_three_lines_ends_in_an_ellipsis() {
    let long = "The number that the supplier gives to the part that replaces the one that was fitted to this shape";
    let (mut w, id) = window_with_a_shape();
    define(&mut w, id, json!([{"label": long, "name": "Replacement"}, {"label": "Cost", "name": "Cost"}]));
    open_pane(&mut w);
    let drawn = laid_out(&w, long);
    assert!(drawn.elided && drawn.rows.len() == 3, "{} rows, cut {}", drawn.rows.len(), drawn.elided);
    let (first, second) = (rect_of(&w, "pane.data.Replacement"), rect_of(&w, "pane.data.Cost"));
    assert!(second.top() >= first.bottom(), "the boxes do not overlap: {first:?} {second:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the Define Shape Data dialog -----------------------------------------------------------------------------------------------------------

#[test]
fn define_shape_data_needs_one_shape_selected_and_opens_from_the_pane_and_the_menu() {
    let (mut w, id) = typed();
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert!(w.state().command_enabled("window.defineShapeData").is_err(), "nothing is selected");
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    assert_eq!(w.state().command_enabled("window.defineShapeData"), Ok(()));
    // From the pane's button.
    open_pane(&mut w);
    click_on(&mut w, "pane.shape_data.define");
    let state = w.state().window_state()["shapeData"]["define"].clone();
    assert_eq!(state["id"], id);
    let rows: Vec<&str> = state["fields"].as_array().unwrap().iter().map(|f| f["row"].as_str().unwrap()).collect();
    assert_eq!(rows, ["Owner", "Qty", "Pick", "Done", "Tag", "Secret"], "every field, the hidden one too");
    click_on(&mut w, "data.cancel");
    assert!(w.state().window_state()["shapeData"]["define"].is_null());
    // From the shape's right-click menu: Data, then Define Shape Data...
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": false}));
    let on_shape = at(&w, 4.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(w.state().element("menu.CanvasData").is_some(), "Data is a row of the shape's menu");
    click_on(&mut w, "menu.CanvasData");
    assert!(w.state().element("menu.CanvasShapeData").is_some() && w.state().element("menu.CanvasDefineShapeData").is_some());
    click_on(&mut w, "menu.CanvasShapeData");
    assert_eq!(panes(&w), json!([["shape_data"]]), "Shape Data... opens the pane");
}

/// Escape closes the innermost open thing first: an open Type list closes and the dialog stays, and a second Escape closes the dialog.
#[test]
fn escape_closes_the_open_type_list_before_the_define_dialog() {
    let (mut w, _) = typed();
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.field.0");
    click_on(&mut w, "data.type");
    assert!(egui::Popup::is_any_open(&w.ctx), "the Type list is open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!egui::Popup::is_any_open(&w.ctx), "the list is closed");
    assert!(!w.state().window_state()["shapeData"]["define"].is_null(), "the dialog stays");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().window_state()["shapeData"]["define"].is_null(), "the second Escape closes the dialog");
}

/// New adds a field: its Label, Name and Type are typed and chosen, OK sends one `shapedata.define` (one undo step), and the field is there with the name made of the label.
#[test]
fn new_adds_a_field_and_ok_sends_one_define_in_one_undo_step() {
    let (mut w, id) = window_with_a_shape();
    run_command(&mut w, "window.defineShapeData", json!({}));
    assert_eq!(w.state().window_state()["shapeData"]["define"]["fields"], json!([]), "a shape with no shape data starts with an empty list");
    click_on(&mut w, "data.new");
    type_in_box(&mut w, "data.label", "Unit cost");
    click_on(&mut w, "data.type");
    click_on(&mut w, "data.type.currency");
    type_in_box(&mut w, "data.value", "$12.5");
    type_in_box(&mut w, "data.prompt", "Cost of one");
    click_on(&mut w, "data.ask");
    let steps = undo_steps(&w);
    click_on(&mut w, "data.ok");
    assert!(w.state().window_state()["shapeData"]["define"].is_null(), "the dialog closed");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let listed = fields(&mut w, id);
    assert_eq!(listed.len(), 1);
    let f = &listed[0];
    assert_eq!(
        (f["row"].as_str(), f["label"].as_str(), f["type"].as_str(), f["shown"].as_str()),
        (Some("Unit_cost"), Some("Unit cost"), Some("currency"), Some("$12.50"))
    );
    assert_eq!((f["prompt"].as_str(), f["ask"].as_bool()), (Some("Cost of one"), Some(true)));
    run_command(&mut w, "edit.undo", json!({}));
    assert!(fields(&mut w, id).is_empty());
}

/// New fills the new field's Label with the name the engine gives it, Property1 on a shape with no field of that name, and OK keeps it.
#[test]
fn new_fills_the_label_with_the_name_the_engine_would_give() {
    let (mut w, id) = window_with_a_shape();
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.new");
    let label = w.get_by_role_and_label(egui::accesskit::Role::TextInput, "Label").value();
    assert_eq!(label.as_deref(), Some("Property1"), "the Label box shows the name before OK");
    let state = define_state(&w);
    assert_eq!(state["fields"][0]["label"], "Property1", "{state}");
    click_on(&mut w, "data.ok");
    let listed = fields(&mut w, id);
    assert_eq!(listed.len(), 1);
    assert_eq!((listed[0]["row"].as_str(), listed[0]["label"].as_str()), (Some("Property1"), Some("Property1")), "{:?}", listed[0]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The number is the lowest that no field of the shape and no other new row of the draft uses: a shape that holds Property1 gives Property2, then Property3.
#[test]
fn new_numbers_the_label_past_the_fields_the_shape_and_the_draft_hold() {
    let (mut w, id) = window_with_a_shape();
    define(&mut w, id, json!([{"label": "Property1"}]));
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.new");
    let first = w.get_by_role_and_label(egui::accesskit::Role::TextInput, "Label").value();
    assert_eq!(first.as_deref(), Some("Property2"), "Property1 is the shape's");
    click_on(&mut w, "data.new");
    let second = w.get_by_role_and_label(egui::accesskit::Role::TextInput, "Label").value();
    assert_eq!(second.as_deref(), Some("Property3"), "Property2 is the first new field's");
    let state = define_state(&w);
    let labels: Vec<&str> = state["fields"].as_array().unwrap().iter().map(|f| f["label"].as_str().unwrap()).collect();
    assert_eq!(labels, ["Property1", "Property2", "Property3"]);
    click_on(&mut w, "data.ok");
    let rows: Vec<String> = fields(&mut w, id).iter().map(|f| f["row"].as_str().unwrap().to_owned()).collect();
    assert_eq!(rows, ["Property1", "Property2", "Property3"]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Types in a box of the dialog.
fn type_in_box(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

/// Delete takes a field out of the list; Move Up and Move Down (developer mode's) change the order by renumbering the sort keys; Cancel sends nothing.
#[test]
fn delete_and_move_change_the_list_and_cancel_sends_nothing() {
    let (mut w, id) = typed();
    developer_mode(&mut w, true);
    run_command(&mut w, "window.defineShapeData", json!({}));
    let steps = undo_steps(&w);
    click_on(&mut w, "data.field.1");
    click_on(&mut w, "data.up");
    let state = w.state().window_state()["shapeData"]["define"].clone();
    let order: Vec<&str> = state["fields"].as_array().unwrap().iter().map(|f| f["row"].as_str().unwrap()).collect();
    assert_eq!(order[..2], ["Qty", "Owner"], "{state}");
    assert_eq!(state["selected"], 0);
    let keys: Vec<&str> = state["fields"].as_array().unwrap().iter().map(|f| f["sort_key"].as_str().unwrap()).collect();
    assert_eq!(keys, ["0001", "0002", "0003", "0004", "0005", "0006"], "every field's key is its place");
    click_on(&mut w, "data.field.4");
    click_on(&mut w, "data.delete");
    assert_eq!(w.state().window_state()["shapeData"]["define"]["fields"].as_array().unwrap().len(), 5);
    click_on(&mut w, "data.cancel");
    assert_eq!(undo_steps(&w), steps, "Cancel sends nothing");
    assert_eq!(fields(&mut w, id).len(), 6);
    // OK sends the order and the deletion in one step.
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.field.1");
    click_on(&mut w, "data.up");
    click_on(&mut w, "data.field.4");
    click_on(&mut w, "data.delete");
    click_on(&mut w, "data.ok");
    assert_eq!(undo_steps(&w), steps + 1);
    let rows: Vec<String> = fields(&mut w, id).iter().map(|f| f["row"].as_str().unwrap().to_owned()).collect();
    assert_eq!(rows, ["Qty", "Owner", "Pick", "Done", "Secret"], "Tag is gone and Qty is first");
}

/// A refusal of the engine is said in the dialog, which stays open and sends nothing.
#[test]
fn a_refusal_is_said_in_the_dialog_which_stays_open() {
    let (mut w, id) = typed();
    developer_mode(&mut w, true);
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.new");
    type_in_box(&mut w, "data.name", "Owner");
    let steps = undo_steps(&w);
    click_on(&mut w, "data.ok");
    let state = define_state(&w);
    assert!(!state.is_null(), "the dialog stays");
    assert!(state["error"].as_str().unwrap().contains("already used"), "{state}");
    assert!(w.state().element("data.error").is_some());
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(fields(&mut w, id).len(), 6);
    // A value that is none of the type's is the engine's refusal too.
    type_in_box(&mut w, "data.name", "Fresh");
    choose_type(&mut w, "number");
    type_in_box(&mut w, "data.value", "twelve");
    click_on(&mut w, "data.ok");
    let state = define_state(&w);
    assert!(state["error"].as_str().is_some_and(|e| e.contains("twelve")), "{state}");
    assert_eq!(undo_steps(&w), steps);
}

/// Hidden and Ask on drop are boxes of the dialog; a hidden field leaves the pane at once.
#[test]
fn the_hidden_box_takes_a_field_out_of_the_pane() {
    let (mut w, id) = typed();
    open_pane(&mut w);
    assert!(w.state().element("pane.data.Owner").is_some());
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.field.0");
    click_on(&mut w, "data.hidden");
    click_on(&mut w, "data.ok");
    assert!(w.state().element("pane.data.Owner").is_none(), "hidden now");
    assert_eq!(fields(&mut w, id).iter().filter(|f| f["invisible"] == true).count(), 2);
}

// ---- Ask on drop ----------------------------------------------------------------------------------------------------------------------------

/// Escape closes the innermost open thing first: an open list of a field with choices closes and the card stays, and a second Escape closes the card.
#[test]
fn escape_closes_the_open_list_before_the_ask_card() {
    let (mut w, id) = window_with_a_shape();
    define(&mut w, id, json!([{"label": "Pick", "name": "Pick", "type": "fixed_list", "format": "Red;Green;Blue", "ask": true}]));
    run_command(&mut w, "window.askShapeData", json!({"id": id}));
    assert!(!w.state().window_state()["shapeData"]["ask"].is_null());
    click_on(&mut w, "ask.Pick");
    assert!(w.state().element("ask.Pick.item.0").is_some(), "the list is open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("ask.Pick.item.0").is_none(), "the list is closed");
    assert!(!w.state().window_state()["shapeData"]["ask"].is_null(), "the card stays");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().window_state()["shapeData"]["ask"].is_null(), "the second Escape closes the card");
}

/// A shape dropped from a master that holds a field with Ask on drop has the card asked: its editor is that of the type, OK sends one `shapedata.set` of the values typed and Cancel leaves the shape as it was dropped.
#[test]
fn a_drop_of_a_shape_with_a_field_that_asks_opens_the_card() {
    let (mut w, id) = window_with_a_shape();
    define(&mut w, id, json!([{"label": "Owner", "name": "Owner", "ask": true}, {"label": "Site", "name": "Site"}]));
    // The window asks about a shape it has just dropped: here the shape that has the field is the one asked about.
    run_command(&mut w, "window.askShapeData", json!({"id": id}));
    let state = w.state().window_state()["shapeData"]["ask"].clone();
    let rows: Vec<&str> = state["fields"].as_array().unwrap().iter().map(|f| f["row"].as_str().unwrap()).collect();
    assert_eq!(rows, ["Owner"], "only the field that asks");
    let steps = undo_steps(&w);
    click_on(&mut w, "ask.cancel");
    assert!(w.state().window_state()["shapeData"]["ask"].is_null());
    assert_eq!(undo_steps(&w), steps);
    // The window command closes the card too, with no shape named.
    run_command(&mut w, "window.askShapeData", json!({"id": id}));
    assert!(!w.state().window_state()["shapeData"]["ask"].is_null());
    run_command(&mut w, "window.askShapeData", json!({"close": true}));
    assert!(w.state().window_state()["shapeData"]["ask"].is_null());
    run_command(&mut w, "window.askShapeData", json!({"id": id}));
    type_in_box(&mut w, "ask.Owner", "Ann");
    click_on(&mut w, "ask.ok");
    assert!(w.state().window_state()["shapeData"]["ask"].is_null());
    assert_eq!(value_of(&mut w, id, "Owner"), "Ann");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    // A shape none of whose fields asks is not asked.
    define(&mut w, id, json!([{"row": "Owner", "ask": false}, {"row": "Site"}]));
    run_command(&mut w, "window.askShapeData", json!({"id": id}));
    assert!(w.state().window_state()["shapeData"]["ask"].is_null());
}

/// The draft holds at most the 512 fields the engine holds: New is greyed out at that many, and a press on it does nothing.
#[test]
fn the_dialog_holds_no_more_fields_than_the_engine_does() {
    let (mut w, id) = window_with_a_shape();
    let many: Vec<Value> = (0..512).map(|n| json!({"label": format!("F{n}")})).collect();
    define(&mut w, id, Value::Array(many));
    run_command(&mut w, "window.defineShapeData", json!({}));
    assert_eq!(w.state().window_state()["shapeData"]["define"]["fields"].as_array().unwrap().len(), 512);
    assert!(w.state().element("data.new").is_some_and(|e| !e.enabled), "New is greyed out at 512 fields");
    click_on(&mut w, "data.new");
    assert_eq!(w.state().window_state()["shapeData"]["define"]["fields"].as_array().unwrap().len(), 512);
    click_on(&mut w, "data.field.0");
    click_on(&mut w, "data.delete");
    assert!(w.state().element("data.new").is_some_and(|e| e.enabled), "one gone: New works again");
}

// ---- the forms files hold -------------------------------------------------------------------------------------------------------------------

/// A new drawing with a rectangle on its first page, and the rectangle's id.
fn session_with_a_shape() -> (diacraft_engine::Session, u32) {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let id = session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0})).unwrap()["id"].as_u64().unwrap() as u32;
    (session, id)
}

/// A window over `session`, with the shape `id` selected.
fn window_over(session: diacraft_engine::Session, id: u32) -> Window {
    let mut w = crate::support::fast_window(
        diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer()),
        [1280.0, 900.0],
    );
    w.rest();
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    w
}

/// A window on a shape whose `Property` rows hold forms a file holds and the dialog must keep: `Odd` a `Type` of 8, `Lang` a `LangID` of 1033
/// and `Due` a date never set, a plain 0 with no unit, with the calendar 0. The shape is selected.
fn window_with_file_forms() -> (Window, u32) {
    let (mut session, id) = session_with_a_shape();
    let rows: [(&str, &[(&str, &str)]); 3] = [
        ("Odd", &[("Label", "Odd"), ("Type", "8"), ("Value", "a")]),
        ("Lang", &[("Label", "Lang"), ("Type", "0"), ("Value", "b"), ("LangID", "1033")]),
        ("Due", &[("Label", "Due"), ("Type", "5"), ("Value", "0"), ("Calendar", "0")]),
    ];
    session
        .edit("rows as a file holds them", |d| {
            let at = d.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
            let page = std::sync::Arc::make_mut(d.pages.get_mut(0).unwrap());
            let shape = std::sync::Arc::make_mut(page.shapes.get_mut(at.path[0] as usize).unwrap());
            let mut section = diacraft_doc::Section::new("Property", None);
            for (name, cells) in rows {
                let mut row = diacraft_doc::Row { name: Some(std::sync::Arc::from(name)), ..diacraft_doc::Row::default() };
                for (cell, text) in cells {
                    row.cells.insert((*cell).into(), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(text)));
                }
                section.rows.push(std::sync::Arc::new(row));
            }
            std::sync::Arc::make_mut(&mut shape.sheet).sections.push(std::sync::Arc::new(section));
            Ok(())
        })
        .unwrap();
    (window_over(session, id), id)
}

/// What the drop-down labelled `label` shows.
fn combo_text(w: &Window, label: &str) -> Option<String> {
    w.query_by_role_and_label(egui::accesskit::Role::ComboBox, label).and_then(|n| n.value())
}

fn listed_field(w: &mut Window, id: u32, row: &str) -> Value {
    fields(w, id).into_iter().find(|f| f["row"] == row).unwrap()
}

/// The dialog lists a `Type` it does not know as Unknown and **keeps it as written** when OK sends the list, unless a type is chosen.
#[test]
fn the_dialog_keeps_a_type_it_does_not_know() {
    let (mut w, id) = window_with_file_forms();
    run_command(&mut w, "window.defineShapeData", json!({}));
    let state = w.state().window_state()["shapeData"]["define"].clone();
    assert_eq!(state["fields"][0]["type"], "unknown", "{state}");
    click_on(&mut w, "data.field.0");
    assert_eq!(combo_text(&w, "Type").as_deref(), Some("Unknown (8)"), "the Type box says the type is unknown, and its number");
    type_in_box(&mut w, "data.label", "Odd one");
    click_on(&mut w, "data.ok");
    assert!(w.state().window_state()["shapeData"]["define"].is_null(), "the dialog closed");
    let odd = listed_field(&mut w, id, "Odd");
    assert_eq!((odd["label"].as_str(), odd["type"].as_str(), odd["type_code"].as_i64()), (Some("Odd one"), Some("unknown"), Some(8)), "{odd}");
    let due = listed_field(&mut w, id, "Due");
    assert_eq!((due["value"].as_str(), due["unit"].is_null()), (Some("0"), true), "a date never set stays the plain 0: {due}");
}

// ---- the Define dialog's controls -----------------------------------------------------------------------------------------------------------

fn developer_mode(w: &mut Window, on: bool) {
    run_command(w, "window.developerMode", json!({"on": on}));
}

/// The Define dialog's state, `null` when it is closed.
fn define_state(w: &Window) -> Value {
    w.state().window_state()["shapeData"]["define"].clone()
}

fn choose_type(w: &mut Window, kind: &str) {
    click_on(w, "data.type");
    click_on(w, &format!("data.type.{kind}"));
}

/// A window on a new drawing with one rectangle selected, whose system says `locale` for its dates, whose clock stands at [`NOW`] and whose time zone is `zone`.
fn date_window_in(locale: &str, zone: TimeZone) -> (Window, u32) {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.pin_clock(Some(NOW));
    let app = DiacraftApp::new(session, None)
        .with_inline_pictures(bundled_drawer())
        .with_date_locale(LocaleSource::Fixed(Some(locale.to_owned())))
        .with_recent(RecentStore::in_memory().with_zone(zone));
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    (w, id)
}

fn date_window(locale: &str) -> (Window, u32) {
    date_window_in(locale, TimeZone::UTC)
}

/// One date field `When` with `value` (no text is a date never set), and the pane open on it.
pub(crate) fn a_date_field(w: &mut Window, id: u32, value: &str) {
    define(w, id, json!([{"label": "When", "type": "date", "value": value}]));
    open_pane(w);
}

/// A click in the date's box and then on the button that appears beside it.
pub(crate) fn open_picker(w: &mut Window) {
    click_on(w, "pane.data.When");
    click_on(w, "pane.data.When.pick");
}

/// The month and year the calendar shows.
fn month_shown(w: &Window) -> String {
    w.state().pane_field_text("datepicker.month").unwrap_or_default().to_owned()
}

/// The day cells the calendar drew, in the order they are drawn: name, where, and whether each can be picked.
fn cells(w: &Window) -> Vec<(String, egui::Rect, bool)> {
    elements_named(w, "datepicker.day.")
}

fn live_cells(w: &Window) -> usize {
    cells(w).iter().filter(|cell| cell.2).count()
}

/// A focused date value shows the button `...`, which opens the calendar at the value's month with 42 days to pick and Today; Next Month and Previous Month turn the page, and
/// Escape closes the calendar, writes nothing and leaves the shape selected.
#[test]
fn a_focused_date_value_shows_a_button_that_opens_the_calendar_of_its_month() {
    let (mut w, id) = date_window("en_US.UTF-8");
    a_date_field(&mut w, id, "2026-11-29");
    assert!(w.state().element("pane.data.When.pick").is_none(), "no button before the value has the keyboard");
    click_on(&mut w, "pane.data.When");
    assert!(w.state().element("pane.data.When.pick").is_some_and(|e| e.enabled), "the focused value shows it");
    w.get_by_label("Pick a date");
    click_on(&mut w, "pane.data.When.pick");
    assert_eq!(month_shown(&w), "November 2026");
    w.get_by_label("November 2026");
    assert_eq!(cells(&w).len(), 42, "six weeks");
    assert_eq!(live_cells(&w), 42);
    w.get_by_label("Previous Month");
    w.get_by_label("Next Month");
    assert!(w.state().element("datepicker.today").is_some_and(|e| e.enabled));
    click_on(&mut w, "datepicker.next");
    assert_eq!(month_shown(&w), "December 2026");
    assert_eq!(cells(&w).len(), 42, "the grid is filled again");
    click_on(&mut w, "datepicker.prev");
    click_on(&mut w, "datepicker.prev");
    assert_eq!(month_shown(&w), "October 2026");
    let steps = undo_steps(&w);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(cells(&w).is_empty(), "Escape closes the calendar");
    assert_eq!(value_of(&mut w, id, "When"), "2026-11-29T00:00:00");
    assert_eq!(undo_steps(&w), steps, "nothing was written");
    assert!(w.state().element("pane.data.When").is_some(), "the Escape was the calendar's: the shape stays selected");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A value that holds a time of day only is day 0, 30 December 1899, so the calendar opens at December 1899, and the days before the 30th are greyed. The weeks begin on
/// the day of the system's region, which moves how many of the grid's days can be picked.
#[test]
fn a_time_alone_opens_december_1899_whose_days_before_the_30th_are_greyed() {
    for (locale, first, last, live, new_years_eve) in [
        ("en_US.UTF-8", "Sunday, November 26, 1899", "Saturday, January 6, 1900", 8, 35),
        ("en_GB.UTF-8", "Monday, November 27, 1899", "Sunday, January 7, 1900", 9, 34),
    ] {
        let (mut w, id) = date_window(locale);
        a_date_field(&mut w, id, "1899-12-30 8:00 am");
        open_picker(&mut w);
        assert_eq!(month_shown(&w), "December 1899", "{locale}");
        assert_eq!(cells(&w).len(), 42, "{locale}");
        assert_eq!(live_cells(&w), live, "{locale}");
        w.get_by_label(first);
        w.get_by_label(last);
        w.get_by_label("Saturday, December 30, 1899");
        assert!(!cells(&w)[0].2, "{locale}: the first day of the grid is before the first day the date can hold");
        assert!(w.state().element("datepicker.prev").is_some_and(|e| !e.enabled), "{locale}: no earlier month has a day to pick");
        // A greyed day does nothing.
        let steps = undo_steps(&w);
        click_on(&mut w, "datepicker.day.0");
        assert_eq!(undo_steps(&w), steps, "{locale}");
        assert_eq!(value_of(&mut w, id, "When"), "1899-12-30T08:00:00", "{locale}");
        assert_eq!(cells(&w).len(), 42, "{locale}: the calendar stays open");
        // A day that can be picked keeps the time.
        click_on(&mut w, &format!("datepicker.day.{new_years_eve}"));
        assert_eq!(value_of(&mut w, id, "When"), "1899-12-31T08:00:00", "{locale}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// A day picked is written with the time of day the value held, in one undo step, and the calendar closes. A day of the month before or after is picked the same way.
#[test]
fn a_pick_writes_the_day_with_the_time_of_day_in_one_undo_step() {
    let (mut w, id) = date_window("en_US.UTF-8");
    a_date_field(&mut w, id, "2026-03-10 2:30 pm");
    open_picker(&mut w);
    assert_eq!(month_shown(&w), "March 2026");
    w.get_by_label("Thursday, March 12, 2026");
    let steps = undo_steps(&w);
    // Weeks from Sunday: the 1st of March 2026 is a Sunday, so the 12th is the twelfth cell.
    click_on(&mut w, "datepicker.day.11");
    assert_eq!(value_of(&mut w, id, "When"), "2026-03-12T14:30:00");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    assert!(cells(&w).is_empty(), "the pick closes the calendar");
    assert_eq!(w.state().pane_field_text("pane.data.When"), Some("3/12/2026 2:30 PM"));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(value_of(&mut w, id, "When"), "2026-03-10T14:30:00");
    // The last cells of March's grid are April's.
    open_picker(&mut w);
    w.get_by_label("Wednesday, April 1, 2026");
    click_on(&mut w, "datepicker.day.31");
    assert_eq!(value_of(&mut w, id, "When"), "2026-04-01T14:30:00");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The window's half: on a system of the United Kingdom the weeks run Monday to Sunday, the month and the cells are named in words, and a pick writes the day itself, which the
/// pane shows month first as DiaCraft shows every date.
#[test]
fn a_day_first_system_gets_weeks_from_monday_and_every_date_in_words() {
    let (mut w, id) = date_window("en_GB.UTF-8");
    a_date_field(&mut w, id, "2026-03-10");
    open_picker(&mut w);
    assert_eq!(month_shown(&w), "March 2026");
    let heads: Vec<_> = (0..7).map(|n| w.state().pane_field_text(&format!("datepicker.weekday.{n}")).unwrap_or_default().to_owned()).collect();
    assert_eq!(heads, ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]);
    w.get_by_label("Monday, February 23, 2026");
    w.get_by_label("Thursday, March 12, 2026");
    // February 2026 has 28 days, so six of them come before the 1st of March, and the 12th is the eighteenth cell.
    click_on(&mut w, "datepicker.day.17");
    assert_eq!(value_of(&mut w, id, "When"), "2026-03-12T00:00:00");
    assert_eq!(w.state().pane_field_text("pane.data.When"), Some("3/12/2026"));

    let (mut w, id) = date_window("en_US.UTF-8");
    a_date_field(&mut w, id, "2026-03-10");
    open_picker(&mut w);
    let heads: Vec<_> = (0..7).map(|n| w.state().pane_field_text(&format!("datepicker.weekday.{n}")).unwrap_or_default().to_owned()).collect();
    assert_eq!(heads, ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]);
}

/// Today is today's date in the machine's own time zone, written with the time of day the value held; a date never set is written at midnight, and opens at December 1899.
#[test]
fn today_writes_the_machines_date_and_a_date_never_set_gets_midnight() {
    let (mut w, id) = date_window("en_US.UTF-8");
    a_date_field(&mut w, id, "2026-01-15 9:15 am");
    open_picker(&mut w);
    assert_eq!(month_shown(&w), "January 2026");
    let steps = undo_steps(&w);
    click_on(&mut w, "datepicker.today");
    assert_eq!(value_of(&mut w, id, "When"), "2026-03-04T09:15:00");
    assert_eq!(undo_steps(&w), steps + 1);
    assert!(cells(&w).is_empty(), "Today closes the calendar");

    // Thirteen hours ahead of UTC the clock's moment is on the next day.
    let (mut w, id) = date_window_in("en_US.UTF-8", TimeZone::posix("<+13>-13").unwrap());
    a_date_field(&mut w, id, "");
    open_picker(&mut w);
    assert_eq!(month_shown(&w), "December 1899", "a date never set");
    click_on(&mut w, "datepicker.today");
    assert_eq!(value_of(&mut w, id, "When"), "2026-03-05T00:00:00");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A value typed in the box and not yet sent is sent by the click on the button, and the calendar opens at it.
#[test]
fn a_date_typed_in_the_box_is_sent_before_the_calendar_opens() {
    let (mut w, id) = date_window("en_US.UTF-8");
    a_date_field(&mut w, id, "2026-03-10");
    click_on(&mut w, "pane.data.When");
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "2026-07-04");
    click_on(&mut w, "pane.data.When.pick");
    assert_eq!(value_of(&mut w, id, "When"), "2026-07-04T00:00:00");
    assert_eq!(month_shown(&w), "July 2026");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The button is the focused date value's: it goes when another field takes the keyboard, no field of another type has one, and a click outside the calendar closes it and writes nothing.
#[test]
fn the_button_follows_the_focused_date_value_and_a_click_outside_closes_the_calendar() {
    let (mut w, id) = date_window("en_US.UTF-8");
    define(&mut w, id, json!([{"label": "Owner", "type": "string", "value": "Ann"}, {"label": "When", "type": "date", "value": "2026-03-10"}]));
    open_pane(&mut w);
    click_on(&mut w, "pane.data.Owner");
    assert!(elements_named(&w, "pane.data.").iter().all(|e| !e.0.ends_with(".pick")), "text has no calendar");
    click_on(&mut w, "pane.data.When");
    assert!(w.state().element("pane.data.When.pick").is_some());
    click_on(&mut w, "pane.data.Owner");
    assert!(w.state().element("pane.data.When.pick").is_none(), "the button goes with the keyboard");
    open_picker(&mut w);
    assert_eq!(cells(&w).len(), 42);
    let steps = undo_steps(&w);
    click_on(&mut w, "pane.data.Owner");
    assert!(cells(&w).is_empty(), "a click outside closes the calendar");
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(value_of(&mut w, id, "When"), "2026-03-10T00:00:00");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the calendar in each theme, written to the folder `DATE_PICKER_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the date picker to DATE_PICKER_DUMP, for a person to look at"]
fn a_look_at_the_date_picker() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("DATE_PICKER_DUMP").expect("DATE_PICKER_DUMP names the folder to write to"));
    for (theme, locale, value, width) in [
        ("light", "en_US.UTF-8", "2026-03-10 2:30 pm", 1280.0_f32),
        ("dark", "en_GB.UTF-8", "2026-03-10", 1280.0),
        ("light", "en_US.UTF-8", "1899-12-30 8:00 am", 800.0),
    ] {
        let textures = Textures::default();
        let mut session = diacraft_testkit::fixtures::landscape_session();
        session.pin_clock(Some(NOW));
        let app = DiacraftApp::new(session, None)
            .with_inline_pictures(bundled_drawer())
            .with_date_locale(LocaleSource::Fixed(Some(locale.to_owned())))
            .with_recent(RecentStore::in_memory().with_zone(TimeZone::UTC));
        let mut w: Window = egui_kittest::Harness::builder()
            .with_size([width, 800.0])
            .with_pixels_per_point(1.0)
            .with_step_dt(1.0 / 60.0)
            .renderer(textures.clone())
            .build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        // The middle of the page: the 800 point window shows no more than that.
        drag_tile_to(&mut w, "Rectangle", 5.0, 5.0);
        let id = shape_ids(&w)[0];
        define(
            &mut w,
            id,
            json!([{"label": "Owner", "type": "string", "value": "Ann"}, {"label": "When", "type": "date", "value": value}, {"label": "Cost", "type": "currency", "value": "12.5"}]),
        );
        open_pane(&mut w);
        click_on(&mut w, "pane.data.When");
        save_png(&dir.join(format!("{theme}-{width}-focused.png")), paint(&w, &textures));
        click_on(&mut w, "pane.data.When.pick");
        w.rest();
        save_png(&dir.join(format!("{theme}-{width}-open.png")), paint(&w, &textures));
    }
}
