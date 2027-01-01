//! What the dialogs of data graphics offer and when they refuse (`docs/commands/data.md`): the columns of an imported table that
//! no shape holds yet, one name in any case, a percentage compared times 100, Edit Data Graphic from a member of a shape, and a refusal said in Edit Item.

use std::sync::Arc;

use diacraft_doc::data_sets::{Column, ColumnType, DataSet, DataSetParts, DataSets, Key, Row};
use diacraft_engine::draw::data_graphic::definition::{self, Assignment, Definition, Item, ItemType, Matches};
use egui::{Rect, pos2, vec2};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, edit_window_on};
use crate::support::{Rest, Window, click, run_command};

/// Tall enough for the whole dialog.
const SIZE: [f32; 2] = [1200.0, 1100.0];

fn run(w: &mut Window, id: &str, params: Value) -> Value {
    w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"))
}

fn click_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

fn item_dialog(w: &Window) -> Value {
    w.state().window_state()["dataGraphicItem"].clone()
}

fn edit_dialog(w: &Window) -> Value {
    w.state().window_state()["dataGraphicEdit"].clone()
}

fn choose(w: &mut Window, list: &str, entry: &str) {
    click_on(w, list);
    click_on(w, entry);
}

fn drop_with(w: &mut Window, x: f64, fields: Value) -> u32 {
    let id = run(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0}))["id"].as_u64().unwrap() as u32;
    run(w, "shapedata.define", json!({"id": id, "fields": fields}));
    id
}

fn open_new_item(w: &mut Window) {
    run(w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
    w.rest();
    run_command(w, "window.dataGraphicItem", json!({"name": "Graphic"}));
    assert!(!item_dialog(w).is_null(), "the dialog opens");
}

/// Picks the field at place `n` of the list and Color by Value, and answers the values or the ranges of its rows.
fn colour_rows_of(w: &mut Window, n: usize) -> Vec<String> {
    choose(w, "dgitem.field", &format!("dgitem.field.{n}"));
    choose(w, "dgitem.type", "dgitem.type.color_by_value");
    rows_shown(w)
}

/// The rows of the item as "value", or for ranges "bottom to top".
fn rows_shown(w: &Window) -> Vec<String> {
    item_dialog(w)["item"]["assignments"].as_array().unwrap().iter().map(row_text).collect()
}

fn row_text(row: &Value) -> String {
    match row["value"].as_str() {
        Some(value) => value.to_owned(),
        None => format!("{} to {}", row["from"].as_str().unwrap(), row["to"].as_str().unwrap()),
    }
}

// ------------------------------------------------------------------------------------------------------------------ the list of fields

/// A drawing with a data set of four columns, the third hidden, and no shape linked to it.
fn window_with_a_table() -> Window {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let mut columns = vec![
        Column::new("Part", "_VisDM_Part"),
        Column::new("Price", "_VisDM_Price").of_type(ColumnType::Number),
        Column::new("Stock", "_VisDM_Stock").of_type(ColumnType::Number),
        Column::new("Keeper", "_VisDM_Keeper"),
    ];
    columns[1].display_name = Arc::from("Unit price");
    columns[2].visible = false;
    let rows = [("Bolt", "12", "5", "Ann"), ("Nut", "3", "9", "Bo"), ("Pin", "12", "1", "Ann")]
        .iter()
        .zip(1_u32..)
        .map(|((part, price, stock, keeper), id)| Row { id, values: [part, price, stock, keeper].map(|v| Some(Box::from(*v))).into() })
        .collect();
    session
        .edit("test: a table", |doc| {
            let parts = DataSetParts {
                id: 1,
                name: Arc::from("Parts"),
                columns,
                rows,
                key: Key::Columns(vec![Arc::from("Part")]),
                ..DataSetParts::default()
            };
            let set = DataSet::new(parts).unwrap();
            doc.data_sets = Arc::new(DataSets::from_parts(vec![set], 2, Default::default()).unwrap());
            Ok(())
        })
        .unwrap();
    edit_window_on(session, SIZE)
}

#[test]
fn the_data_field_list_holds_the_columns_of_a_table_no_shape_holds_yet_by_their_shown_names() {
    let mut w = window_with_a_table();
    open_new_item(&mut w);
    assert_eq!(item_dialog(&w)["fields"], json!(["Part", "Unit price", "Keeper"]), "the hidden column is left out");
}

#[test]
fn a_column_no_shape_holds_offers_its_rows_values_each_once() {
    let mut w = window_with_a_table();
    open_new_item(&mut w);
    assert_eq!(colour_rows_of(&mut w, 1), ["3", "12"], "the distinct values of the rows, ascending");
    choose(&mut w, "dgitem.method", "dgitem.method.range");
    assert_eq!(rows_shown(&w), ["15 to 20", "10 to 15", "5 to 10", "0 to 5"], "from the largest value, 12, to 20");
}

#[test]
fn a_name_in_two_cases_is_one_entry() {
    let mut w = edit_window(SIZE);
    drop_with(&mut w, 2.0, json!([{"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"}]));
    drop_with(&mut w, 5.0, json!([{"label": "owner", "name": "Owner2", "type": "string", "value": "Bo"}]));
    open_new_item(&mut w);
    assert_eq!(item_dialog(&w)["fields"], json!(["Owner"]));
    assert_eq!(colour_rows_of(&mut w, 0), ["Ann", "Bo"]);
}

// ------------------------------------------------------------------------------------------------------------------ a percentage

fn window_with_percentages() -> Window {
    let mut w = edit_window(SIZE);
    for (n, value) in [(1.0, "21%"), (4.0, "42%"), (7.0, "63%")] {
        drop_with(&mut w, n, json!([{"label": "Progress", "name": "Progress", "type": "number", "value": value}]));
    }
    w
}

#[test]
fn a_percentage_field_offers_percent_values_in_the_dialog_and_the_rows_of_the_gallery_are_the_same() {
    let mut w = window_with_percentages();
    open_new_item(&mut w);
    let unique = colour_rows_of(&mut w, 0);
    assert_eq!(unique, ["21", "42", "63"]);
    choose(&mut w, "dgitem.method", "dgitem.method.range");
    let ranges = rows_shown(&w);
    assert_eq!(ranges, ["52.5 to 70", "35 to 52.5", "17.5 to 35", "0 to 17.5"]);

    run(&mut w, "window.dataGraphicItem", json!({"close": true}));
    for (method, want) in [("unique", &unique), ("range", &ranges)] {
        run(&mut w, "data_graphic.field", json!({"field": "Progress", "on": true, "type": "color_by_value", "coloring_method": method}));
        let listed = run(&mut w, "data_graphic.list", json!({"page": 1}));
        let name = listed["shapes"][0]["definition"].as_str().unwrap().to_owned();
        let found = listed["definitions"].as_array().unwrap().iter().find(|d| d["name"] == json!(name)).unwrap().clone();
        let rows: Vec<String> = found["items"][0]["assignments"].as_array().unwrap().iter().map(row_text).collect();
        assert_eq!(&rows, want, "the gallery and the dialog, letter for letter ({method})");
        run(&mut w, "edit.undo", json!({}));
    }
}

// ------------------------------------------------------------------------------------------------------------------ the target of Edit Data Graphic

/// The `ID` of the first member of the shape `id`.
fn member_of(w: &Window, id: u32) -> u32 {
    let doc = w.state().session().document().unwrap();
    let shape = doc.page(1).unwrap().shapes.iter().find(|s| s.id == id).unwrap();
    shape.children.iter().next().expect("the shape has a member").id
}

#[test]
fn edit_data_graphic_opens_from_a_member_of_a_shape_that_has_a_data_graphic() {
    let mut w = edit_window(SIZE);
    let host = drop_with(&mut w, 3.0, json!([{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]));
    run(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
    run(&mut w, "data_graphic.apply", json!({"graphic": "Graphic", "ids": [host]}));
    w.rest();
    let member = member_of(&w, host);
    w.state_mut().select(&[member]);
    w.rest();
    run_command(&mut w, "window.editDataGraphic", json!({}));
    assert_eq!(edit_dialog(&w)["name"], json!("Graphic"));
    assert_eq!(edit_dialog(&w)["shapes"], json!([host]), "the shape that has it is the one selected");
}

#[test]
fn a_member_of_a_plain_group_is_refused_as_before() {
    let mut w = edit_window(SIZE);
    let ids = [2.0, 5.0].map(|x| drop_with(&mut w, x, json!([{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}])));
    let group = run(&mut w, "shape.group", json!({"ids": ids}))["id"].as_u64().unwrap() as u32;
    run(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
    w.rest();
    let member = member_of(&w, group);
    w.state_mut().select(&[member]);
    w.rest();
    let refused = w.state_mut().execute("window.editDataGraphic", &json!({})).expect_err("no data graphic");
    assert!(refused.to_string().contains("no shape selected has a data graphic"), "{refused}");
}

// ------------------------------------------------------------------------------------------------------------------ the refusal at Edit Item's OK

/// A window of `size` whose drawing holds the data graphic Plan with one Color by Value item whose colour is `fill`, which no command takes: a file can hold it.
fn window_with_a_colour(size: [f32; 2], fill: &str) -> Window {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let mut item = Item::new(ItemType::ColorByValue, "{Status}");
    item.assignments = vec![Assignment { matches: Matches::Value("On".to_owned()), fill: fill.to_owned(), text_color: None }];
    let mut plan = Definition::new("Plan");
    plan.items = vec![item];
    session
        .edit("test: a data graphic a file held", |doc| {
            assert!(definition::put(doc, plan).is_ok(), "the drawing takes it");
            Ok(())
        })
        .unwrap();
    let mut w = edit_window_on(session, size);
    drop_with(&mut w, 3.0, json!([{"label": "Status", "name": "Status", "type": "string", "value": "On"}]));
    w
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn open_item_of_plan(w: &mut Window) {
    run_command(w, "window.editDataGraphic", json!({"name": "Plan"}));
    click_on(w, "dgedit.row.0");
    click_on(w, "dgedit.edit_item");
    assert!(!item_dialog(w).is_null(), "Edit Item opens");
}

#[test]
fn a_colour_that_is_no_colour_is_refused_in_edit_item_and_the_draft_stays_as_it_was() {
    let mut w = window_with_a_colour(SIZE, "no colour");
    open_item_of_plan(&mut w);
    let (held, steps) = (edit_dialog(&w)["items"].clone(), undo_steps(&w));
    click_on(&mut w, "dgitem.ok");
    assert!(!item_dialog(&w).is_null(), "the item's dialog stays");
    let said = item_dialog(&w)["error"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains("`fill`") && said.contains("must be a color"), "the engine's words: {said}");
    assert_eq!(edit_dialog(&w)["items"], held, "the draft is as it was");
    assert_eq!(undo_steps(&w), steps, "no undo step");
}

#[test]
fn the_refusal_wraps_and_the_buttons_stay_in_view_in_a_small_window() {
    let mut w = window_with_a_colour([800.0, 600.0], "no colour");
    open_item_of_plan(&mut w);
    click_on(&mut w, "dgitem.ok");
    let view = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0));
    for name in ["dgitem.error", "dgitem.ok", "dgitem.cancel"] {
        let rect = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
        assert!(view.contains_rect(rect), "{name} at {rect:?}");
    }
}
