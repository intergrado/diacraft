//! The text fields of a new shape start empty: no string row of a master holds `0.0000` or a lone `0`. The rows are read
//! from each master as the store builds it, and the ones that held a zero are also read through a drop, a report and a data graphic.

use diacraft_doc::{Document, Owner, RowKey, SectionKey, Shape, TextPart, Value as DocValue};
use diacraft_engine::Session;
use diacraft_engine::stencil::{all_masters, ensure_master};
use serde_json::{Value, json};

use crate::{blank_session, run};

macro_rules! parts {
    ($($name:ident: $part:expr,)*) => {
        $(
            #[test]
            fn $name() {
                sweep($part);
            }
        )*
    };
}

/// The string rows that keep a zero, as (master, row, why). None today: every such row was a value that no one had filled.
const KEPT: [(&str, &str, &str); 0] = [];

/// The number of parts the sweep over the catalogue is split in, so that each test is short.
const PARTS: usize = 8;

fn zeros(shape: &Shape, found: &mut Vec<(String, String)>, read: &mut usize) {
    if let Some(section) = shape.sheet.section(&SectionKey::new("Property", None)) {
        for row in section.rows.iter() {
            let held = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref());
            if held("Type").and_then(DocValue::number).unwrap_or(0.0) != 0.0 {
                continue;
            }
            *read += 1;
            let value = held("Value").map_or("", DocValue::text);
            if value == "0.0000" || value == "0" {
                found.push((row.name.as_deref().unwrap_or_default().to_owned(), value.to_owned()));
            }
        }
    }
    for child in shape.children.iter() {
        zeros(child, found, read);
    }
}

fn sweep(part: usize) {
    let mut wrong = Vec::new();
    let mut read = 0_usize;
    for spec in all_masters().filter(|m| !m.is_hidden()).skip(part).step_by(PARTS) {
        let mut doc = Document::empty();
        let id = match ensure_master(&mut doc, spec) {
            Ok(id) => id,
            Err(e) => {
                wrong.push(format!("{}: {e:?}", spec.id));
                continue;
            }
        };
        let mut found = Vec::new();
        for shape in doc.master(id).unwrap().shapes.iter() {
            zeros(shape, &mut found, &mut read);
        }
        found.retain(|(row, _)| !KEPT.iter().any(|(master, kept, _)| *master == spec.id && *kept == row.as_str()));
        wrong.extend(found.into_iter().map(|(row, value)| format!("{} {row} {value:?}", spec.id)));
    }
    assert!(read > 100, "the sweep read the text rows of the masters: {read}");
    assert!(wrong.is_empty(), "{} text rows hold a zero, the first: {:?}", wrong.len(), &wrong[..wrong.len().min(40)]);
}

parts! {
    no_master_holds_a_zero_in_a_text_row_part_1: 0,
    no_master_holds_a_zero_in_a_text_row_part_2: 1,
    no_master_holds_a_zero_in_a_text_row_part_3: 2,
    no_master_holds_a_zero_in_a_text_row_part_4: 3,
    no_master_holds_a_zero_in_a_text_row_part_5: 4,
    no_master_holds_a_zero_in_a_text_row_part_6: 5,
    no_master_holds_a_zero_in_a_text_row_part_7: 6,
    no_master_holds_a_zero_in_a_text_row_part_8: 7,
}

fn dropped(s: &mut Session, master: &str) -> u32 {
    let made = run(s, "shape.drop", json!({"master": master, "page": 1, "x": 5.0, "y": 4.0}));
    u32::try_from(made["id"].as_u64().unwrap_or_else(|| panic!("{master}: no shape in {made}"))).unwrap()
}

fn shape_of(s: &Session, id: u32) -> Shape {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    (**doc.shape(&at).unwrap()).clone()
}

/// What the shape and each shape inside it show: the characters and what the fields show.
fn words(shape: &Shape, out: &mut Vec<String>) {
    if let Some(text) = &shape.text {
        let shown: String = text
            .parts
            .iter()
            .filter_map(|p| match p {
                TextPart::Chars(c) => Some(c.to_string()),
                TextPart::Fld { text, .. } => Some(text.to_string()),
                _ => None,
            })
            .collect();
        out.push(shown);
    }
    for child in shape.children.iter() {
        words(child, out);
    }
}

fn field(s: &mut Session, id: u32, row: &str) -> Value {
    let listed = run(s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
    listed["fields"].as_array().unwrap().iter().find(|f| f["row"] == row).unwrap_or_else(|| panic!("no row {row} in {listed}")).clone()
}

fn assert_empty_text_field(s: &mut Session, id: u32, row: &str) {
    let found = field(s, id, row);
    assert_eq!((found["type"].as_str(), found["value"].as_str(), found["shown"].as_str()), (Some("string"), Some(""), Some("")), "{found}");
}

/// The value each callout of the data graphic on shape `id` shows.
fn callout_values(s: &Session, id: u32) -> Vec<String> {
    let user = |shape: &Shape, row: &str| shape.sheet.section(&SectionKey::new("User", None)).and_then(|x| x.row(&RowKey::name(row))).is_some();
    let value = |shape: &Shape| {
        let row = shape.sheet.section(&SectionKey::new("Property", None)).and_then(|x| x.row(&RowKey::name("msvCalloutField")))?;
        row.cells.get("Value").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
    };
    shape_of(s, id).children.iter().filter(|c| user(c, "visDGCalloutItem")).map(|c| value(c).unwrap_or_default()).collect()
}

#[test]
fn a_dropped_process_holds_an_empty_resources_row() {
    let mut s = blank_session();
    let id = dropped(&mut s, "audit.tagged-process");
    assert_empty_text_field(&mut s, id, "Resources");
    // A number row that a spec reads as 0 still holds 0.
    let duration = field(&mut s, id, "Duration");
    let value = &duration["value"];
    assert_eq!(value.as_f64().or_else(|| value.as_str().and_then(|v| v.parse().ok())), Some(0.0), "{duration}");
}

#[test]
fn a_data_graphic_on_a_dropped_process_shows_nothing_for_its_resources() {
    let mut s = blank_session();
    run(&mut s, "data_graphic.define", json!({"name": "Resources", "items": [{"type": "text", "field": "{Resources}"}]}));
    let empty = dropped(&mut s, "audit.tagged-process");
    run(&mut s, "data_graphic.apply", json!({"graphic": "Resources", "ids": [empty]}));
    assert!(callout_values(&s, empty).iter().all(String::is_empty), "{:?}", callout_values(&s, empty));
    let mut shown = Vec::new();
    words(&shape_of(&s, empty), &mut shown);
    assert!(shown.iter().all(|w| !w.contains("0.0000")), "{shown:?}");

    // The graphic does read the row: with words in it, it shows them.
    let filled = dropped(&mut s, "audit.tagged-process");
    run(&mut s, "shapedata.set", json!({"id": filled, "row": "Resources", "value": "Ann"}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Resources", "ids": [filled]}));
    assert_eq!(callout_values(&s, filled), ["Ann"]);
}

#[test]
fn every_value_stream_data_row_that_is_text_starts_empty() {
    let mut s = blank_session();
    let id = dropped(&mut s, "value-stream.process");
    for row in ["CycleTime", "ChgTime", "Uptime", "BatchSize", "Cap", "ScrapRate", "Variations"] {
        assert_empty_text_field(&mut s, id, row);
    }
}

/// The valve list's Description column is the one report column that reads a row the specs once gave as a zero: the gateway of the conceptual web site stencil,
/// counted as a valve so that the list reads it, gives an empty field.
#[test]
fn a_report_over_a_dropped_shape_gives_an_empty_field() {
    let mut s = blank_session();
    let id = dropped(&mut s, "conceptual-web-site.gateway");
    // A shape that already has a `User` section refuses a second one; either way it has the section afterwards.
    let _ = s.execute("sheet.add_section", &json!({"id": id, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"id": id, "section": "User", "name": "ShapeClass"}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "User.ShapeClass.Value", "formula": "\"Valve\""}));
    let answer = run(&mut s, "report.run", json!({"report": "valve-list"}));
    let at = answer["columns"].as_array().unwrap().iter().position(|c| c["key"] == "description").unwrap();
    let cells: Vec<&str> = answer["rows"].as_array().unwrap().iter().map(|r| r[at].as_str().unwrap()).collect();
    assert_eq!(cells, [""], "{answer}");
}

/// The masters whose tables held a zero in a text row. None of their shapes shows one on drop.
#[test]
fn the_shapes_that_held_a_zero_show_none_on_drop() {
    let mut wrong = Vec::new();
    for master in [
        "calendar.month",
        "calendar.week",
        "calendar.multiple-week",
        "calendar.day",
        "calendar.multi-day-event",
        "gantt.task-bar",
        "gantt.milestone",
        "banners.date-block-1",
        "title-blocks.si-symbol",
        "title-blocks.title-block-large",
        "ee-telecom.frequency-band",
        "brainstorming.main-topic",
        "wireframe-web-text-and-annotations.font-size-selector",
    ] {
        let mut s = blank_session();
        let id = dropped(&mut s, master);
        let mut shown = Vec::new();
        words(&shape_of(&s, id), &mut shown);
        if shown.iter().any(|w| w.trim() == "0" || w.contains("0.0000")) {
            wrong.push(format!("{master}: {shown:?}"));
        }
    }
    assert!(wrong.is_empty(), "these show a zero: {wrong:#?}");
}
