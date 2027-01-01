//! The line pattern of an opened dashed or dotted line: the list of the drawing's table whose marks and gaps are nearest to the source editor's, which have a
//! fixed length in pixels.
use super::super::support::*;
use diacraft_scenejson::{Dash, Limits, read};
use serde_json::{Value, json};

/// A line, a rectangle, an ellipse and a diamond with a `strokeStyle` of `style` and a `strokeWidth` of `width` px.
fn outlines(style: &str, width: f64) -> [Value; 4] {
    ["line", "rectangle", "ellipse", "diamond"].map(|kind| {
        let mut e = rect("a", 0., 0., 200., 80.);
        e["type"] = json!(kind);
        if kind == "line" {
            e["points"] = json!([[0, 0], [200, 0]]);
        }
        e["strokeStyle"] = json!(style);
        e["strokeWidth"] = json!(width);
        e
    })
}

fn pattern(e: Value) -> f64 {
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    number(&r.doc, 1, "LinePattern")
}

#[test]
fn a_dashed_line_takes_close_dashes_from_a_width_of_1_55_px() {
    for (width, wanted) in [(1., 2.), (1.5, 2.), (1.54, 2.), (1.56, 9.), (2., 9.), (4., 9.), (10., 9.)] {
        for e in outlines("dashed", width) {
            let kind = e["type"].clone();
            assert_eq!(pattern(e), wanted, "{kind} at {width} px");
        }
    }
}

#[test]
fn a_dotted_line_takes_close_dots_from_a_width_of_1_40_px() {
    for (width, wanted) in [(1., 3.), (1.39, 3.), (1.41, 10.), (2., 10.), (4., 10.), (10., 10.)] {
        for e in outlines("dotted", width) {
            let kind = e["type"].clone();
            assert_eq!(pattern(e), wanted, "{kind} at {width} px");
        }
    }
}

/// An element that leaves `strokeWidth` out, or writes 0, is 2 px wide.
#[test]
fn the_default_width_is_2_px() {
    for (style, wanted) in [("dashed", 9.), ("dotted", 10.)] {
        let [mut e, ..] = outlines(style, 0.);
        assert_eq!(pattern(e.clone()), wanted, "{style} with a width of 0");
        e.as_object_mut().unwrap().remove("strokeWidth");
        assert_eq!(pattern(e), wanted, "{style} with no width");
    }
}

/// A save writes the same `strokeStyle` back: each pattern that is taken is one of its style, exactly.
#[test]
fn each_pattern_reads_back_as_the_style_it_came_from() {
    for (style, dash) in [("dashed", Dash::Dashed), ("dotted", Dash::Dotted)] {
        for width in [1., 2., 4.] {
            let [e, ..] = outlines(style, width);
            assert_eq!(Dash::of_pattern(pattern(e)), (dash, false), "{style} at {width} px");
        }
    }
}
