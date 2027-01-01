//! The size of the line ends of an opened arrow: the class of the drawing's size list whose mark is nearest to the source editor's head in length.
use super::super::support::*;
use diacraft_doc::Sheet;
use diacraft_scenejson::{Limits, Read, read};
use serde_json::{Value, json};

/// Each of the fourteen line ends, at a `strokeWidth` of 1, 2 and 4: its `BeginArrow` and `EndArrow` number, and the size class at each width.
const HEADS: [(&str, u8, [u8; 3]); 14] = [
    ("arrow", 1, [6, 6, 6]),
    ("triangle", 4, [4, 4, 2]),
    ("triangle_outline", 16, [4, 4, 2]),
    ("circle", 10, [5, 5, 5]),
    ("circle_outline", 20, [5, 5, 5]),
    ("bar", 24, [6, 6, 5]),
    ("diamond", 22, [3, 2, 0]),
    ("diamond_outline", 22, [3, 2, 0]),
    ("cardinality_one", 24, [5, 5, 4]),
    ("cardinality_exactly_one", 25, [5, 5, 4]),
    ("cardinality_many", 27, [5, 4, 4]),
    ("cardinality_zero_or_many", 29, [5, 4, 4]),
    ("cardinality_one_or_many", 28, [5, 5, 4]),
    ("cardinality_zero_or_one", 30, [5, 5, 4]),
];

/// An arrow through `points` with a `strokeWidth` of `width` px and the two heads.
fn arrow(points: Value, width: f64, start: Value, end: Value) -> Value {
    let mut e = rect("a", 0., 0., 200., 0.);
    e["type"] = json!("arrow");
    e["points"] = points;
    e["strokeWidth"] = json!(width);
    e["startArrowhead"] = start;
    e["endArrowhead"] = end;
    e
}

fn straight() -> Value {
    json!([[0, 0], [200, 0]])
}

fn opened(e: Value) -> Read {
    read(&encoded(&[e]), &Limits::default()).unwrap()
}

fn sheet(r: &Read) -> &Sheet {
    &r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet
}

#[test]
fn every_head_takes_the_size_nearest_to_its_length_at_both_ends() {
    for (name, end, classes) in HEADS {
        for (width, class) in [1., 2., 4.].into_iter().zip(classes) {
            let r = opened(arrow(straight(), width, json!(name), json!(name)));
            let s = sheet(&r);
            for prefix in ["Begin", "End"] {
                assert_eq!(cell(s, &format!("{prefix}Arrow")), f64::from(end), "{prefix}Arrow of {name} at {width} px");
                assert_eq!(cell(s, &format!("{prefix}ArrowSize")), f64::from(class), "{prefix}ArrowSize of {name} at {width} px");
            }
        }
    }
}

/// A head is at most half as long as the last piece of its line, a quarter for the diamonds, and the size follows the shorter length. The start takes the first piece.
#[test]
fn a_head_on_a_short_piece_takes_a_smaller_size() {
    // A last piece of 10 px leaves 5 px of the 25 px of an arrow's head: class 1 for 6.
    let bent = json!([[0, 0], [200, 0], [200, 10]]);
    let r = opened(arrow(bent, 2., json!("arrow"), json!("arrow")));
    assert_eq!(cell(sheet(&r), "BeginArrowSize"), 6., "the first piece is long");
    assert_eq!(cell(sheet(&r), "EndArrowSize"), 1.);
    // A quarter of a piece of 40 px leaves 10 px of the 12 px of a diamond: class 1 for 2.
    let r = opened(arrow(json!([[0, 0], [40, 0]]), 2., Value::Null, json!("diamond")));
    assert_eq!(cell(sheet(&r), "EndArrowSize"), 1.);
}

/// The weight of the size rule is the width the line is drawn at, which a dashed line has half a pixel more of.
#[test]
fn a_dashed_line_counts_its_wider_stroke() {
    let mut e = arrow(straight(), 4., Value::Null, json!("triangle"));
    e["strokeStyle"] = json!("dashed");
    assert_eq!(cell(sheet(&opened(e)), "EndArrowSize"), 1.);
}

#[test]
fn an_arrow_that_names_no_head_takes_the_size_of_an_arrow_head() {
    let mut e = arrow(straight(), 2., Value::Null, Value::Null);
    e.as_object_mut().unwrap().remove("endArrowhead");
    let r = opened(e);
    assert_eq!(cell(sheet(&r), "EndArrow"), 1.);
    assert_eq!(cell(sheet(&r), "EndArrowSize"), 6.);
}

#[test]
fn a_line_with_no_head_has_no_size() {
    let mut line = arrow(straight(), 2., Value::Null, Value::Null);
    line["type"] = json!("line");
    for e in [line, arrow(straight(), 2., Value::Null, Value::Null)] {
        let r = opened(e);
        for name in ["BeginArrowSize", "EndArrowSize"] {
            assert!(sheet(&r).cells.get(name).is_none(), "{name}");
        }
    }
}
