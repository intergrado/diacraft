use crate::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::json;

const OPEN: [[i32; 2]; 3] = [[0, 0], [40, 10], [80, 0]];
const LOOP: [[i32; 2]; 4] = [[0, 0], [50, 0], [50, 40], [4, 5]];

#[test]
fn opacity_and_strokes_map_to_cells() {
    let mut e = rect("a", 0., 0., 96., 48.);
    e["opacity"] = json!(40);
    e["strokeWidth"] = json!(3);
    e["strokeStyle"] = json!("dashed");
    e["backgroundColor"] = json!("#abcdef");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(number(&r.doc, 1, "FillPattern"), 1.);
    // Dashes of a fixed length: the close list from a `strokeWidth` of 1.55 px on.
    assert_eq!(number(&r.doc, 1, "LinePattern"), 9.);
    assert_eq!(number(&r.doc, 1, "LineColorTrans"), 0.6);
    // A dashed line is half a pixel wider than its stroke width of 3.
    assert!((number(&r.doc, 1, "LineWeight") - 3.5 / 96.).abs() < 1e-8);
}
#[test]
fn rough_and_patterned_fills_are_counted() {
    let mut e = rect("a", 0., 0., 96., 48.);
    e["roughness"] = json!(1);
    e["fillStyle"] = json!("hachure");
    // A sketch is the shape's own cells, and a rectangle with no background colour has nothing to hatch: neither is counted.
    let r = read(&encoded(&[e.clone()]), &Limits::default()).unwrap();
    assert!(r.report.notes.is_empty(), "{:?}", r.report.notes);
    e["fillStyle"] = json!("zigzag");
    e["backgroundColor"] = json!("#a5d8ff");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_fill_approximated"].count, 1);
    assert_eq!(r.report.notes.len(), 1, "{:?}", r.report.notes);
}
#[test]
fn unsafe_link_scheme_is_reported() {
    let mut e = rect("a", 0., 0., 96., 48.);
    e["link"] = json!("javascript:bad()");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_link_dropped"].count, 1);
    assert!(!r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.sections.iter().any(|s| s.name.as_str() == "Hyperlink"));
}

#[test]
fn rounded_boxes_report_the_circular_corner_approximation() {
    for kind in ["rectangle", "diamond"] {
        let mut e = rect("a", 0., 0., 96., 96.);
        e["type"] = serde_json::json!(kind);
        e["roughness"] = serde_json::json!(0);
        e["roundness"] = serde_json::json!({"type":3});
        let r = diacraft_scenejson::read(&encoded(&[e]), &diacraft_scenejson::Limits::default()).unwrap();
        assert_eq!(r.report.notes.get("scenejson_corner_approximated").map(|n| n.count), Some(1));
    }
}

/// An element of `kind` with a hand-drawn roughness, a patterned fill style and a background colour.
fn rough(id: &str, kind: &str, points: &[[i32; 2]]) -> serde_json::Value {
    let mut e = rect(id, 0., 0., 96., 48.);
    for (key, value) in [
        ("type", json!(kind)),
        ("points", json!(points)),
        ("roughness", json!(2)),
        ("fillStyle", json!("zigzag")),
        ("backgroundColor", json!("#a5d8ff")),
    ] {
        e[key] = value;
    }
    if kind == "text" {
        e["text"] = json!("Words");
    }
    e
}

/// The count of the class `scenejson_{class}` when `elements` are read.
fn noted(elements: &[serde_json::Value], class: &str) -> u64 {
    let r = read(&encoded(elements), &Limits::default()).unwrap();
    r.report.notes.get(&format!("scenejson_{class}")).map_or(0, |n| n.count)
}

/// Whether the shape `element` opens as is sketched.
fn sketched(element: serde_json::Value) -> bool {
    let r = read(&encoded(&[element]), &Limits::default()).unwrap();
    r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cells.get("SketchEnabled").is_some()
}

#[test]
fn only_an_element_the_editor_draws_by_hand_counts_a_sketch_look() {
    for (kind, points) in [("text", &[][..]), ("image", &[]), ("freedraw", &OPEN), ("freedraw", &LOOP)] {
        assert!(!sketched(rough("a", kind, points)), "{kind}");
    }
    for kind in ["rectangle", "ellipse", "diamond", "line", "arrow", "iframe", "embeddable", "stickynote"] {
        assert!(sketched(rough("a", kind, &OPEN)), "{kind}");
    }
}

#[test]
fn only_an_element_that_is_drawn_filled_counts_a_patterned_fill() {
    for (kind, points) in [("text", &[][..]), ("image", &[]), ("freedraw", &OPEN), ("line", &OPEN), ("arrow", &OPEN), ("arrow", &LOOP)] {
        assert_eq!(noted(&[rough("a", kind, points)], "fill_approximated"), 0, "{kind} {points:?}");
    }
    for (kind, points) in [("rectangle", &[][..]), ("ellipse", &[]), ("diamond", &[]), ("freedraw", &LOOP), ("line", &LOOP), ("iframe", &[])] {
        assert_eq!(noted(&[rough("a", kind, points)], "fill_approximated"), 1, "{kind} {points:?}");
    }
}
