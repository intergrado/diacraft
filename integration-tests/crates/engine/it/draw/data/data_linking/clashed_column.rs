//! A column whose field takes another name because a shape holds one of that name from another data set, or another column of its set gives it in another case:
//! what the column says still reaches the shapes linked before, through `Session::execute` as the control channel, the CLI and MCP call it.

use std::sync::Arc;

use diacraft_doc::data_sets::{Column, ColumnType, Key, NewDataSet, Source, SourceKind};
use diacraft_doc::{Owner, RowKey, SectionKey};
use diacraft_engine::Session;
use serde_json::json;

use super::{costs, import, link_row, no_graphics, rect, value};
use crate::draw::data::shapedata::{cell, define, value_of};
use crate::draw::shapes::edit::doc;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// The formula of the `Value` cell of the row `row` of shape `id`'s `User` section.
fn user_formula(s: &Session, id: u32, row: &str) -> Option<String> {
    let drawing = doc(s);
    let at = drawing.find_shape(Owner::Page(1), id)?;
    let found = drawing.shape(&at)?.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(row))?;
    found.cells.get("Value")?.formula.text().map(str::to_owned)
}

/// The value of the field linking made for the column `Cost` on shape `id`, under the column's first field name or under the one it takes at a clash.
fn cost_field(s: &Session, id: u32) -> Option<String> {
    value(s, id, "_VisDM_Cost").or_else(|| value(s, id, "_VisDM_Cost_2"))
}

#[test]
fn hiding_a_column_takes_its_field_off_a_shape_linked_before_the_field_took_another_name() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let (before, both) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    let set = costs(&mut s);
    let other = import(&mut s, "prices", &[("Cost", ColumnType::Number)], &[&["50"]]);
    link_row(&mut s, set, 1, &[before]);
    link_row(&mut s, other, 1, &[both]);
    link_row(&mut s, set, 2, &[both]);
    assert_eq!(cost_field(&s, before).as_deref(), Some("12"));

    run(&mut s, "data.columns", json!({"set": set, "column": "Cost", "visible": false}));

    assert_eq!(value(&s, both, "_VisDM_Cost").as_deref(), Some("50"), "the field of the other data set stays");
    assert_eq!(cost_field(&s, before), None, "the field of the hidden column is gone");
}

#[test]
fn a_formula_naming_the_field_follows_the_new_name_on_a_shape_linked_before() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let (before, both, elsewhere) = (rect(&mut s, 2.0), rect(&mut s, 5.0), rect(&mut s, 8.0));
    let set = costs(&mut s);
    let other = import(&mut s, "prices", &[("Cost", ColumnType::Number)], &[&["50"]]);
    link_row(&mut s, set, 1, &[before]);
    let read = format!("Sheet.{before}!Prop._VisDM_Cost");
    run(&mut s, "sheet.add_section", json!({"id": elsewhere, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"id": elsewhere, "section": "User", "name": "Read"}));
    run(&mut s, "sheet.set_cell", json!({"id": elsewhere, "cell": "User.Read", "formula": read}));
    link_row(&mut s, other, 1, &[both]);
    link_row(&mut s, set, 2, &[both]);

    assert_eq!(user_formula(&s, elsewhere, "Read"), Some(format!("Sheet.{before}!Prop._VisDM_Cost_2")));
    assert_eq!(value(&s, before, "_VisDM_Cost_2").as_deref(), Some("12"), "the field takes the column's new name");
    assert_eq!(cell(&s, before, "_VisDM_Cost", "Value"), None, "and the old one is gone");
}

#[test]
fn the_new_name_is_free_on_every_shape_linked_to_the_set() {
    let mut s = blank_session();
    no_graphics(&mut s);
    let (before, both) = (rect(&mut s, 2.0), rect(&mut s, 5.0));
    let set = costs(&mut s);
    let other = import(&mut s, "prices", &[("Cost", ColumnType::Number)], &[&["50"]]);
    link_row(&mut s, set, 1, &[before]);
    let fields = json!([{"row": "_VisDM_ID"}, {"row": "_VisDM_Name"}, {"row": "_VisDM_Cost"}, {"name": "_VisDM_Cost_2", "label": "Mine"}]);
    define(&mut s, before, fields);
    link_row(&mut s, other, 1, &[both]);
    link_row(&mut s, set, 2, &[both]);

    assert_eq!(value(&s, both, "_VisDM_Cost_3").as_deref(), Some("20"));
    assert_eq!(value(&s, before, "_VisDM_Cost_3").as_deref(), Some("12"));
}

/// The data set of a drawing of another program may hold two columns whose field names differ by case only, which a formula reads as one name: the second takes a number as soon as a shape
/// gets the rows.
#[test]
fn two_columns_whose_field_names_differ_by_case_only_give_a_shape_two_fields() {
    let dir = Dir::new();
    let path = dir.write("twice.csv", b"Cost,Old cost\n12,20\n");
    let mut s = blank_session();
    no_graphics(&mut s);
    let id = rect(&mut s, 2.0);
    let set = twice(&mut s, &path);
    link_row(&mut s, set, 1, &[id]);
    assert_eq!(field_names(&mut s, set), ["_VisDM_Cost", "_VisDM_cost_2"]);
    assert_two_fields(&mut s, id, ["12", "20"]);
    dir.write("twice.csv", b"Cost,Old cost\n13,21\n");
    run(&mut s, "data.refresh", json!({"trust": true}));
    assert_two_fields(&mut s, id, ["13", "21"]);
    for name in ["a.diacraft", "b.odg", "c.vsdx"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut opened = Session::isolated();
        run(&mut opened, "file.open", json!({"path": dir.path(name)}));
        assert_eq!(field_names(&mut opened, set), ["_VisDM_Cost", "_VisDM_cost_2"], "{name}");
        assert_two_fields(&mut opened, id, ["13", "21"]);
    }
}

/// A data set read from the file `path`, whose two columns' field names differ by case only; its id.
fn twice(s: &mut Session, path: &str) -> u32 {
    let new = NewDataSet {
        name: "twice".to_owned(),
        source: Some(Source {
            kind: SourceKind::Csv,
            path: Arc::from(path),
            selection: None,
            named_range: false,
            headers: true,
            delimiter: Some(','),
            encoding: Some(Arc::from("utf-8")),
            columns_kept: None,
            rows_left_out: Vec::new(),
        }),
        columns: vec![
            Column::new("Cost", "_VisDM_Cost").of_type(ColumnType::Number),
            Column::new("Old cost", "_VisDM_cost").of_type(ColumnType::Number),
        ],
        rows: vec![vec![Some("12".into()), Some("20".into())]],
        key: Key::RowOrder,
        time_refreshed: None,
    };
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap()
}

fn field_names(s: &mut Session, set: u32) -> Vec<String> {
    let answer = run(s, "data.sets", json!({}));
    let found = answer["sets"].as_array().unwrap().iter().find(|x| x["id"] == json!(set)).unwrap();
    found["columns"].as_array().unwrap().iter().map(|c| c["field_name"].as_str().unwrap().to_owned()).collect()
}

/// The shape has one linked field for each column, with `values`, and no two fields are one name for a formula.
fn assert_two_fields(s: &mut Session, id: u32, values: [&str; 2]) {
    let answer = run(s, "shapedata.list", json!({"id": id}));
    let rows: Vec<String> = answer["fields"].as_array().unwrap().iter().map(|f| f["row"].as_str().unwrap().to_owned()).collect();
    assert_eq!(rows, ["_VisDM_Cost", "_VisDM_cost_2"]);
    for (row, want) in rows.iter().zip(values) {
        assert_eq!(value_of(s, id, row, "Value").as_deref(), Some(want), "{row}");
        assert_eq!(value_of(s, id, row, "DataLinked").as_deref(), Some("1"), "{row}");
    }
}
