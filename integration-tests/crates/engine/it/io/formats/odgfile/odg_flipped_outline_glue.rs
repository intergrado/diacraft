//! **A shape of an opened `.odg` is flipped and a connector is glued to one of its sides, in one save**: the connector is on that side when the file is opened again. A polygon, a polyline, a path and
//! a regular polygon are written as custom shapes when they are flipped, whose left and right points have other numbers (the bullet on flips).

use diacraft_doc::Document;
use diacraft_engine::Session;
use serde_json::json;

use super::odg_shared_id_order::connections;
use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, save_loose};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, glued, id_of, open_drawing, rect};

/// Each plain element with an outline: its name, and what its start tag says beside the frame.
const PLAIN: [(&str, &str); 6] = [
    ("polygon", r#"svg:viewBox="0 0 100 100" draw:points="0,0 100,0 50,100""#),
    ("polyline", r#"svg:viewBox="0 0 100 100" draw:points="0,0 100,50 30,100""#),
    ("path", r#"svg:viewBox="0 0 100 100" svg:d="M0 0L100 0L50 100Z""#),
    ("regular-polygon", r#"draw:corners="5" draw:concave="false""#),
    ("rect", ""),
    ("ellipse", ""),
];

/// The shapes A (the id `a`), T (`t`, the plain element) and B (`b`), and the connector `c` from the right side of A to the left side of B.
fn drawing((name, says): (&str, &str)) -> Drawing {
    let named = |name: &str, id: &str, frame| {
        rect(name, frame, "").replacen("<draw:custom-shape ", &format!(r#"<draw:custom-shape xml:id="{id}" draw:id="{id}" "#), 1)
    };
    Drawing::new().page(&format!(
        r#"{}<draw:{name} draw:name="T" xml:id="t" draw:id="t" svg:x="12cm" svg:y="10cm" svg:width="4cm" svg:height="2cm" {says}/>{}{}"#,
        named("A", "a", (2.0, 3.0, 4.0, 2.0)),
        named("B", "b", (12.0, 3.0, 4.0, 2.0)),
        glued("c", "a", "b", (6.0, 4.0, 12.0, 4.0))
    ))
}

fn end_of_the_last_connector(doc: &Document) -> [f64; 2] {
    let page = doc.pages.get(0).unwrap();
    let last = page.shapes.iter().rfind(|shape| shape.sheet.cell("BeginX").is_some()).unwrap();
    ["EndX", "EndY"].map(|name| last.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap())
}

/// Saves the drawing and opens the file again: its glue and the place of the last connector's end are the drawing's, the save says nothing, and a second save is no edit.
#[track_caller]
fn keeps_its_glue(case: &str, dir: &Dir, s: &mut Session) {
    let saved = save_loose(s);
    let back = opened(&dir.path("a.odg"));
    let (doc, back) = (s.document().unwrap(), back.document().unwrap());
    assert_eq!(connections(back), connections(doc), "{case}: {saved}");
    let (at, want) = (end_of_the_last_connector(back), end_of_the_last_connector(doc));
    assert!((0..2).all(|axis| (at[axis] - want[axis]).abs() < 1e-3), "{case}: the end is at {at:?} and not at {want:?}");
    assert_eq!(saved["checked"]["classes"], json!([]), "{case}: {saved}");
    assert_saves_again_as_no_edit(dir, s, "a.odg");
}

#[test]
fn a_connector_added_in_the_save_that_flips_its_shape_is_on_the_side_it_was_glued_to() {
    for plain in PLAIN {
        for (axis, point) in [("horizontal", 1), ("horizontal", 3), ("vertical", 1), ("vertical", 2)] {
            for flip_first in [true, false] {
                let dir = Dir::new();
                let mut s = open_drawing(&dir, &drawing(plain));
                let [a, t] = ["A", "T"].map(|name| id_of(s.document().unwrap(), 0, name));
                let flip = |s: &mut Session| run(s, "shape.flip", json!({ "ids": [t], "axis": axis }));
                if flip_first {
                    flip(&mut s);
                }
                run(&mut s, "connector.add", json!({ "from": { "id": a, "point": 3 }, "to": { "id": t, "point": point } }));
                if !flip_first {
                    flip(&mut s);
                }
                keeps_its_glue(&format!("{} flipped {axis}, point {point}, flipped first {flip_first}", plain.0), &dir, &mut s);
            }
        }
    }
}

#[test]
fn a_connector_of_the_file_is_reconnected_to_a_shape_that_the_same_save_flips() {
    for plain in PLAIN {
        for point in [1, 3] {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawing(plain));
            let [t, c] = ["T", "c"].map(|name| id_of(s.document().unwrap(), 0, name));
            run(&mut s, "shape.flip", json!({ "ids": [t], "axis": "horizontal" }));
            run(&mut s, "connector.reconnect", json!({ "id": c, "end": "end", "target": { "id": t, "point": point } }));
            keeps_its_glue(&format!("{}, point {point}", plain.0), &dir, &mut s);
        }
    }
}
