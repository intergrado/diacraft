//! The numbers of the rows of a path: 1, 2, 3, as in every path of a drawing.

use diacraft_doc::{Document, Shape};
use diacraft_scenejson::{Limits, Read, read};
use serde_json::{Value, json};

use crate::images::png;
use crate::support::rect;

/// An element of the kind `kind` in a box of 96 by 48 px at `x`, with `fields` beside the box.
fn element(id: &str, kind: &str, x: f64, fields: Value) -> Value {
    let mut made = rect(id, x, 0., 96., 48.);
    made["type"] = json!(kind);
    for (name, value) in fields.as_object().unwrap() {
        made[name] = value.clone();
    }
    made
}

/// One element of each kind that draws a path, on a coloured page.
fn every_kind() -> Vec<(&'static str, Value)> {
    let points = json!([[0., 0.], [40., 30.], [96., 48.]]);
    let round = json!([[0., 0.], [96., 0.], [96., 48.], [0., 0.]]);
    vec![
        ("rectangle", json!({})),
        ("ellipse", json!({})),
        ("ellipse", json!({"arc": {"start": 0, "sweep": 4}})),
        ("diamond", json!({})),
        ("text", json!({"text": "Words", "fontSize": 20})),
        ("image", json!({"fileId": "pic"})),
        ("image", json!({"fileId": "gone"})),
        ("line", json!({"points": points})),
        ("line", json!({"points": round, "backgroundColor": "#a5d8ff"})),
        ("arrow", json!({"points": points})),
        ("freedraw", json!({"points": points})),
        ("freedraw", json!({"points": [[0., 0.], [96., 0.], [96., 48.], [1., 1.]], "backgroundColor": "#a5d8ff"})),
        ("freedraw", json!({"points": [[0., 0.]]})),
        ("frame", json!({"name": "Frame"})),
        ("stickynote", json!({})),
        ("embeddable", json!({})),
    ]
}

fn opened() -> Read {
    let elements: Vec<Value> =
        every_kind().into_iter().zip(0u32..).map(|((kind, fields), at)| element(&format!("e{at}"), kind, f64::from(at) * 120., fields)).collect();
    let picture = format!("data:image/png;base64,{}", diacraft_testkit_base::base64::base64(&png()));
    let scene = json!({
        "type": "excalidraw", "version": 2, "elements": elements,
        "appState": {"viewBackgroundColor": "#123456"},
        "files": {"pic": {"id": "pic", "mimeType": "image/png", "dataURL": picture}},
    });
    read(&serde_json::to_vec(&scene).unwrap(), &Limits::default()).unwrap()
}

/// The shapes of every page, the one of the background page too, with their paths' row numbers.
fn numbers(doc: &Document) -> Vec<(&Shape, Vec<u32>)> {
    let mut found = Vec::new();
    for page in doc.pages.iter() {
        for (shape, _) in page.shapes.walk() {
            for section in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry") {
                found.push((&**shape, section.rows.iter().map(|row| row.ix.unwrap()).collect()));
            }
        }
    }
    found
}

#[test]
fn the_rows_of_every_path_count_from_one() {
    let r = opened();
    let found = numbers(&r.doc);
    assert_eq!(found.len(), every_kind().len() + 1, "one path for each element, and one for the colour of the page");
    for (shape, rows) in found {
        let wanted: Vec<u32> = (1..).take(rows.len()).collect();
        assert_eq!(rows, wanted, "shape {}", shape.id);
        assert!(!rows.is_empty(), "shape {}", shape.id);
    }
}
