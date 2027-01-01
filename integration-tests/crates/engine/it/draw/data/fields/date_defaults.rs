//! The default picture of a date that comes from a Shape Data row is General: a date without a time of day shows the date alone. A row
//! that holds a picture of its own keeps it.

use diacraft_doc::{Owner, RowKey, SectionKey, Shape, TextPart};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, shown_words};
use crate::stencil::store::stencil_extras::shown_text;
use crate::{blank_session, check_session, run};

/// A rectangle with one Shape Data row, When, of the type Date, holding `value`.
fn dated(s: &mut Session, value: &str) -> u32 {
    let id = drop_shape(s, "rectangle", 3.0, 3.0);
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "When", "name": "When", "type": "date", "value": value}]}));
    id
}

fn insert(s: &mut Session, id: u32) -> Json {
    run(s, "text.insert_field", json!({"id": id, "category": "shape_data", "field": "When"}))
}

/// The `Format` cell of the first field of shape `id`.
fn format_of(s: &Session, id: u32) -> String {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let row = d.shape(&at).unwrap().sheet.section(&SectionKey::new("Field", None)).and_then(|f| f.row(&RowKey::Ix(0))).cloned().expect("a field row");
    row.cells.get("Format").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
}

#[test]
fn a_field_of_a_date_row_takes_general_which_shows_the_date_alone_without_a_time() {
    let mut s = blank_session();
    let id = dated(&mut s, "2026-12-30");
    let made = insert(&mut s, id);
    assert_eq!((made["format"].as_str(), made["shown"].as_str()), (Some("esc(0)"), Some("12/30/2026")));
    assert_eq!((format_of(&s, id), shown_words(&s, id)), ("esc(0)".to_owned(), "12/30/2026".to_owned()));
    // Update Fields and a move keep it.
    run(&mut s, "text.update_fields", json!({"id": id}));
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}));
    assert_eq!(shown_words(&s, id), "12/30/2026");
    // A time of day is shown once the date has one.
    run(&mut s, "shapedata.set", json!({"id": id, "row": "When", "value": "2026-12-30T15:45:00"}));
    let said = shown_words(&s, id);
    assert!(said.starts_with("12/30/2026 ") && said.contains("3:45"), "{said:?}");
    check_session(&s).unwrap();
}

#[test]
fn a_date_row_with_a_picture_of_its_own_keeps_it() {
    let mut s = blank_session();
    let id = dated(&mut s, "2026-12-30");
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Prop.When.Format", "formula": "\"{<211>}\""}));
    let made = insert(&mut s, id);
    assert_eq!((made["format"].as_str(), made["shown"].as_str()), (Some("{<211>}"), Some("12/30/2026 12:00 AM")));
    check_session(&s).unwrap();
}

#[test]
fn a_data_callout_shows_the_date_alone() {
    let mut s = blank_session();
    let id = dated(&mut s, "2026-12-30");
    let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
    let made = run(&mut s, "shape.drop", json!({"master": "callouts.custom-callout-1", "page": page, "x": 6.0, "y": 6.0}));
    let callout = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "callout.attach", json!({"id": callout, "target": id}));
    run(&mut s, "callout.fields", json!({"id": callout, "rows": ["When"]}));
    assert_eq!(shown_text(&s, callout), "When: 12/30/2026");
    check_session(&s).unwrap();
}

/// The words of every shape that stands in shape `id`, which its data graphic draws.
fn graphic_words(s: &Session, id: u32) -> String {
    fn gather(shape: &Shape, out: &mut String) {
        for part in shape.text.iter().flat_map(|t| t.parts.iter()) {
            match part {
                TextPart::Chars(c) => out.push_str(c),
                TextPart::Fld { text, .. } => out.push_str(text),
                _ => {}
            }
        }
        shape.children.iter().for_each(|c| gather(c, out));
    }
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap();
    let mut out = String::new();
    doc(s).shape(&at).unwrap().children.iter().for_each(|c| gather(c, &mut out));
    out
}

#[test]
fn a_text_item_of_a_data_graphic_shows_the_date_alone() {
    let mut s = blank_session();
    let id = dated(&mut s, "2026-12-30");
    run(&mut s, "data_graphic.define", json!({"name": "Said", "items": [{"type": "text", "field": "{When}"}]}));
    run(&mut s, "data_graphic.apply", json!({"graphic": "Said", "ids": [id]}));
    let said = graphic_words(&s, id);
    assert!(said.contains("12/30/2026") && !said.contains("12:00"), "{said:?}");
    check_session(&s).unwrap();
}
