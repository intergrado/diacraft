use std::sync::Arc;

use diacraft_doc::{Owner, RowKey, SectionKey};
use serde_json::json;

use super::*;
use crate::Session;
use crate::draw::shapedata::Kind;

fn field(row: &str, kind: Kind, value: &str) -> Field {
    Field {
        row: row.to_owned(),
        label: row.to_owned(),
        kind,
        known: true,
        type_code: Some(i64::from(kind.code())),
        format: String::new(),
        value: value.to_owned(),
        unit: None,
        formula: None,
        shown: String::new(),
        prompt: String::new(),
        sort_key: String::new(),
        invisible: false,
        ask: false,
        lang_id: None,
        calendar: None,
        items: Vec::new(),
    }
}

#[test]
fn the_notes_of_a_change_are_the_same_in_each_run() {
    const FIELDS: usize = 30;
    let rows: Vec<String> = (1..=FIELDS).map(|n| format!("Property{n}")).collect();
    let current: Vec<Field> = rows.iter().map(|row| field(row, Kind::String, "")).collect();
    let change = Change {
        pairs: Vec::new(),
        gained: rows
            .iter()
            .map(|row| Given {
                set: "Set".to_owned(),
                row: row.clone(),
                name: row.clone(),
                label: row.clone(),
                field: field(row, Kind::Number, "not a number"),
            })
            .collect(),
    };
    let mut first: Option<Vec<String>> = None;
    for run in 0..10 {
        let mut over = HashMap::new();
        for (place, row) in rows.iter().enumerate() {
            over.insert(row.clone(), place);
        }
        let added = Places { of: vec![None; FIELDS], over };
        let mut notes = Vec::new();
        let specs = specs_for(&change, &current, &[], &added, Vec::new(), &mut notes);
        assert_eq!(specs.len(), FIELDS, "run {run}");
        assert_eq!(notes.len(), 20, "run {run}");
        match &first {
            Some(first) => assert_eq!(&notes, first, "run {run}"),
            None => first = Some(notes),
        }
    }
}

/// Define cannot take a calendar from a set (no calendar in its call leaves the field's), so the change is given as the two sets it compares: the set as it was and without it.
#[test]
fn a_calendar_a_set_no_longer_has_is_taken_from_a_date_of_a_shape() {
    let mut s = Session::isolated();
    let run = |s: &mut Session, id: &str, params: serde_json::Value| s.execute(id, &params).unwrap();
    run(&mut s, "file.new", json!({}));
    let dropped = |s: &mut Session| run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 4.0}))["id"].as_u64().unwrap();
    let (a, b) = (dropped(&mut s), dropped(&mut s));
    run(&mut s, "shapedata.define", json!({"id": a, "fields": [{"label": "Day", "name": "Day", "type": "date"}]}));
    run(&mut s, "shapedata.set_add", json!({"name": "Dates", "source": "shape", "shape": a}));
    run(&mut s, "shapedata.set_apply", json!({"sets": ["Dates"], "ids": [b]}));
    run(&mut s, "shapedata.set_define", json!({"name": "Dates", "fields": [{"row": "Day", "calendar": 4}]}));
    let mut doc = s.document().unwrap().clone();
    let at = doc.find_shape(Owner::Page(1), u32::try_from(b).unwrap()).unwrap();
    let old = Arc::clone(&doc.shape_data_sets.sets[0]);
    let mut now = (*old).clone();
    now.fields[0].put("Calendar", "");
    let mut notes = Vec::new();
    through(&mut doc, &old, &now, std::slice::from_ref(&at), &mut notes).unwrap();
    let calendar = doc.shape(&at).and_then(|shape| shape.sheet.section(&SectionKey::new("Property", None))).and_then(|p| p.row(&RowKey::name("Day")));
    let calendar = calendar.and_then(|row| row.cells.get("Calendar")).and_then(|cell| cell.value.as_ref()).map(|v| v.text().to_owned());
    assert_eq!(calendar.as_deref(), Some("0"), "a date of the shape holds the calendar of a date that names none");
}
