//! Every cell that the ShapeSheet shows can be written back: the direct cells of each kind of sheet, and a date.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, SheetRef, Value as Held};
use diacraft_engine::Session;
use diacraft_testkit::build::ShapeBuilder;
use serde_json::{Value, json};

use super::sheet_write::{cell, one_shape, undo_len};
use crate::draw::shapes::edit::doc;
use crate::{blank_session, check_session, run, snapshot};

/// The cells `sheet.read` lists directly under a sheet, in the order it lists them.
fn direct_cells(s: &mut Session, target: &Value) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut from = 0_u64;
    loop {
        let mut params = target.as_object().unwrap().clone();
        params.insert("from".into(), json!(from));
        params.insert("count".into(), json!(2000));
        let answer = run(s, "sheet.read", Value::Object(params));
        let direct: Vec<&str> = answer["sections"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|section| section["kind"] == "cells")
            .filter_map(|section| section["section"].as_str())
            .collect();
        let lines = answer["lines"].as_array().unwrap();
        for line in lines {
            if line["kind"] != "cell" || !line["section"].as_str().is_some_and(|name| direct.contains(&name)) {
                continue;
            }
            for cell in line["cells"].as_array().into_iter().flatten() {
                let name = cell["ref"].as_str().unwrap();
                let formula = cell["formula"].as_str().unwrap().to_owned();
                if !out.iter().any(|(known, _)| known == name) {
                    out.push((name.to_owned(), formula));
                }
            }
        }
        from += lines.len() as u64;
        if answer["more"] != true || lines.is_empty() {
            break;
        }
    }
    out
}

/// Every cell `sheet.read` lists directly under a rectangle, a line, a group, a style, the document and a page is written back as shown, with no refusal, and
/// one undo takes each write back to what was there before (a cell the sheet did not hold is not held after it).
#[test]
fn every_direct_cell_the_sheet_lists_is_written_back_and_undone() {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2, 2], [4, 3]]}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2, 5], [4, 6]]}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[5, 2], [6, 3]]}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[5, 5], [6, 6]]}));
    let group = run(&mut s, "shape.group", json!({"ids": [3, 4], "page": 1}))["id"].as_u64().unwrap();
    let targets = [
        ("rectangle", json!({"id": 1, "page": 1})),
        ("line", json!({"id": 2, "page": 1})),
        ("group", json!({"id": group, "page": 1})),
        ("style", json!({"style": 0})),
        ("document", json!({"document": true})),
        ("page", json!({"page": 1})),
    ];
    for (kind, target) in targets {
        let cells = direct_cells(&mut s, &target);
        assert!(!cells.is_empty(), "{kind}: no direct cell was listed");
        for (name, formula) in cells {
            let mut key = target.as_object().unwrap().clone();
            key.insert("cell".into(), json!(name));
            let before_cell = run(&mut s, "sheet.cell", Value::Object(key.clone()));
            let before_doc = snapshot(&s).document;
            let before_undo = undo_len(&s);
            key.insert("formula".into(), json!(formula));
            key.insert("force".into(), json!(true));
            let answer = s.execute("sheet.set_cell", &Value::Object(key)).unwrap_or_else(|e| panic!("{kind} {name}: {e}"));
            if answer["changed"] == true {
                assert_eq!(undo_len(&s), before_undo + 1, "{kind} {name}: one undo step");
                run(&mut s, "edit.undo", json!({}));
                assert_eq!(snapshot(&s).document, before_doc, "{kind} {name}: undo restores the drawing");
                let after = run(&mut s, "sheet.cell", target_cell(&target, &name));
                assert_eq!(
                    (after["origin"].clone(), after["formula"].clone(), after["value"].clone(), after["shown"].clone()),
                    (before_cell["origin"].clone(), before_cell["formula"].clone(), before_cell["value"].clone(), before_cell["shown"].clone()),
                    "{kind} {name}: undo takes the write back and the sheet holds what it held before"
                );
            } else {
                assert_eq!(undo_len(&s), before_undo, "{kind} {name}: a write that changes nothing is no step");
            }
        }
    }
    // A cell no batch lists reads as a plain number with no unit, and its class says so.
    let mut plain = target_cell(&json!({"id": 1, "page": 1}), "ConFixedCode");
    if let Some(map) = plain.as_object_mut() {
        map.insert("formula".into(), json!("1"));
    }
    run(&mut s, "sheet.set_cell", plain);
    let read = run(&mut s, "sheet.cell", target_cell(&json!({"id": 1, "page": 1}), "ConFixedCode"));
    assert_eq!(
        (read["value"].clone(), read["unit"].clone(), read["kind"].clone(), read["class"].clone()),
        (json!(1.0), Value::Null, json!("scalar"), json!("unlisted"))
    );
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(check_session(&s), Ok(()));
}

/// `sheet.cell` parameters for `name` on the same sheet as `target`.
fn target_cell(target: &Value, name: &str) -> Value {
    let mut key = target.as_object().unwrap().clone();
    key.insert("cell".into(), json!(name));
    Value::Object(key)
}

/// A direct text cell takes unquoted text and gives it back; an event cell keeps its formula, does not work it out or run it, and undo takes both back.
#[test]
fn a_direct_text_cell_takes_text_and_an_event_cell_keeps_its_formula() {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2, 2], [4, 3]]}));
    let target = json!({"page": 1, "id": 1});
    for (name, text) in [("Comment", "first note"), ("HelpTopic", "qz-1177"), ("Copyright", "harrowmere works"), ("ShapeKeywords", "vellicor")] {
        let mut key = target.as_object().unwrap().clone();
        key.insert("cell".into(), json!(name));
        key.insert("formula".into(), json!(text));
        let answer = run(&mut s, "sheet.set_cell", Value::Object(key));
        assert_eq!((answer["value"].clone(), answer["unit"].clone()), (json!(text), Value::Null), "{name}");
        assert_eq!(answer["formula"], json!(format!("\"{text}\"")), "{name}");
        let read = run(&mut s, "sheet.cell", target_cell(&target, name));
        assert_eq!((read["kind"].clone(), read["class"].clone()), (json!("text"), json!("style-any")), "{name}");
        run(&mut s, "edit.undo", json!({}));
        let after = run(&mut s, "sheet.cell", target_cell(&target, name));
        assert_eq!(after["origin"], "default", "{name}: undo takes the cell back");
    }
    let width_before = run(&mut s, "sheet.cell", target_cell(&target, "Width"))["value"].clone();
    let mut key = target.as_object().unwrap().clone();
    key.insert("cell".into(), json!("EventDblClick"));
    key.insert("formula".into(), json!("OPENTEXTWIN()"));
    let event = run(&mut s, "sheet.set_cell", Value::Object(key));
    assert_eq!(event["formula"], "OPENTEXTWIN()");
    assert_eq!((event["value"].clone(), event["worked_out"].clone()), (json!(0.0), json!(false)));
    let width_after = run(&mut s, "sheet.cell", target_cell(&target, "Width"))["value"].clone();
    assert_eq!(width_after, width_before, "writing an event cell runs nothing");
    run(&mut s, "edit.undo", json!({}));
    let after = run(&mut s, "sheet.cell", target_cell(&target, "EventDblClick"));
    assert_eq!(after["origin"], "default", "undo takes the event cell back");
    assert_eq!(check_session(&s), Ok(()));
}

/// A direct cell the ShapeSheet showed and a write made is kept, with its value and its formula, in a `.vsdx` and a `.diacraft` file.
#[test]
fn a_direct_cell_written_is_kept_in_a_vsdx_and_a_diacraft_file() {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2, 2], [4, 3]]}));
    for (name, formula) in [("Comment", "kept words"), ("EventDblClick", "OPENTEXTWIN()")] {
        let mut key = target_cell(&json!({"page": 1, "id": 1}), name);
        if let Some(map) = key.as_object_mut() {
            map.insert("formula".into(), json!(formula));
        }
        run(&mut s, "sheet.set_cell", key);
    }
    let read_back = |d: &Document, format: &str| {
        let resolver = Resolver::new(d);
        let at = d.find_shape(Owner::Page(1), 1).unwrap_or_else(|| panic!("{format}: no shape 1"));
        let sheet = SheetRef::Shape(at);
        for (name, formula, value) in [("Comment", "\"kept words\"", "kept words"), ("EventDblClick", "OPENTEXTWIN()", "0")] {
            let found = resolver.resolve(&sheet, &CellAddr::direct(name)).unwrap_or_else(|| panic!("{format}: no {name}"));
            assert_eq!(found.formula.cell.and_then(|c| c.formula.text()), Some(formula), "{format}: {name} formula");
            assert_eq!(found.value.cell.and_then(|c| c.value.as_ref()).map(Held::text), Some(value), "{format}: {name} value");
        }
    };
    let bytes = diacraft_vsdx::write_with(doc(&s), None, &diacraft_vsdx::WriteOptions::default()).unwrap().bytes;
    let (file, _) = diacraft_vsdx::read(&bytes, &diacraft_vsdx::Limits::default()).unwrap();
    read_back(&file, "vsdx");
    let bytes = diacraft_native::write(doc(&s), &diacraft_native::State::default(), None, &diacraft_native::WriteOptions::default()).unwrap().bytes;
    let (file, _) = diacraft_native::read(&bytes, &diacraft_native::Limits::default()).unwrap();
    read_back(&file, "diacraft");
}

/// A shape whose date cell holds `iso` with `U` `DATE` and no formula, and a field that shows it.
fn date_shape(iso: &str) -> ShapeBuilder {
    let start = RowKey::name("Start");
    let field = RowKey::Ix(0);
    ShapeBuilder::new(10)
        .row_cell("Property", None, start.clone(), "Type", "5")
        .set(CellAddr::in_row("Property", None, start, "Value"), Cell::constant(Held::from_text(iso)).with_unit("DATE"))
        .set(
            CellAddr::in_row("Field", None, field.clone(), "Value"),
            Cell::with_formula("Prop.Start.Value", Some(Held::from_text(iso))).with_unit("DATE"),
        )
        .row_cell("Field", None, field.clone(), "Format", "d MMM yyyy")
        .row_cell("Field", None, field, "Type", "5")
        .text_parts(vec![diacraft_doc::TextPart::Fld { ix: 0, text: Arc::from("stale") }])
}

/// The text the field of shape 10 on page 1 shows after `text.update_fields`.
fn drawn_date(s: &mut Session) -> String {
    run(s, "text.update_fields", json!({"id": 10}));
    diacraft_engine::draw::text_view(doc(s), 1, 10).unwrap().fields[0].text.clone()
}

/// A date value with no formula shows as `DATETIME(<serial>)`; writing that back leaves the value and what is drawn as they were, and the values view does not change.
#[test]
fn a_date_with_no_formula_shows_datetime_serial_and_writes_back_unchanged() {
    for (iso, serial) in [("2026-12-28T00:00:00", "DATETIME(46384)"), ("2026-12-28T12:00:00", "DATETIME(46384.5)")] {
        let mut s = one_shape(date_shape(iso));
        let before = cell(&mut s, "Prop.Start.Value");
        assert_eq!(before["formula"], serial, "{iso}: the formula view shows the date's serial");
        assert_eq!((before["value"].clone(), before["shown"].clone()), (json!(iso), json!(iso)), "{iso}: the values view is unchanged");
        let read = run(&mut s, "sheet.read", json!({"id": 10, "page": 1, "count": 2000}));
        let row = read["lines"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|line| line["cells"].as_array().into_iter().flatten())
            .find(|c| c["ref"] == "Prop.Start.Value")
            .unwrap_or_else(|| panic!("{iso}: no line for Prop.Start.Value"));
        assert_eq!(row["formula"], serial, "{iso}: sheet.read shows the same formula");
        let drawn = drawn_date(&mut s);
        assert_eq!(drawn, "28 Dec 2026", "{iso}: the field draws the date");
        let answer = run(&mut s, "sheet.set_cell", json!({"id": 10, "cell": "Prop.Start.Value", "formula": serial}));
        assert_eq!(answer["formula"], serial, "{iso}: the date's formula is written");
        let after = cell(&mut s, "Prop.Start.Value");
        assert_eq!(
            (after["value"].clone(), after["unit"].clone(), after["shown"].clone()),
            (before["value"].clone(), before["unit"].clone(), before["shown"].clone()),
            "{iso}: writing the formula leaves the value as it was"
        );
        assert_eq!(drawn_date(&mut s), drawn, "{iso}: writing the formula leaves what is drawn as it was");
        assert_eq!(check_session(&s), Ok(()));
    }
}
