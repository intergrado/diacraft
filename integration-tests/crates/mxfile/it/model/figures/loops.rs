//! Where the ends of a loop lie: on the right side, as the page has it, of the outline of the shape as it is turned. Every place is
//! the file's own, in px with y down.

use crate::model::edge_vectors::{begin, edge, end, glue_of, only_connector};
use crate::model::mapping_vectors::shapes_model::{read_cells, vtx};

/// The two ends of a loop with no waypoint on a shape of `style`, `w` by `h` px at (200, 200), and the `ToPart` of its glue.
fn loop_on(style: &str, w: f64, h: f64) -> ([(f64, f64); 2], Vec<u32>) {
    let read = read_cells(&format!("{}{}", vtx("a", "1", style, 200.0, 200.0, w, h), edge("e", "", "a", "a", "")));
    let c = only_connector(&read);
    ([begin(&c), end(&c)], glue_of(&read, c.id).iter().map(|g| g.4).collect())
}

#[track_caller]
fn at(style: &str, (w, h): (f64, f64), upper: (f64, f64), lower: (f64, f64)) {
    let (ends, _) = loop_on(style, w, h);
    for (got, want) in ends.iter().zip([upper, lower]) {
        assert!((got.0 - want.0).abs() <= 0.5 && (got.1 - want.1).abs() <= 0.5, "{style}: {ends:?}, not {upper:?} and {lower:?}");
    }
}

#[test]
fn v115_a_loop_on_a_box_lies_on_its_right_side_as_it_is_turned() {
    at("", (80.0, 40.0), (280.0, 210.0), (280.0, 230.0));
    at("rotation=90", (80.0, 40.0), (260.0, 200.0), (260.0, 240.0));
    at("rotation=30", (80.0, 40.0), (247.68, 201.34), (275.41, 238.66));
    // A half turn is the box again, and a turn the other way is the picture mirrored from top to bottom.
    at("rotation=180", (80.0, 40.0), (280.0, 210.0), (280.0, 230.0));
    at("rotation=-30", (80.0, 40.0), (275.41, 201.34), (247.68, 238.66));
}

#[test]
fn v115_a_loop_on_a_callout_lies_on_its_body() {
    let callout = |more: &str| format!("shape=callout;perimeter=calloutPerimeter;{more}");
    at(&callout(""), (80.0, 80.0), (280.0, 212.5), (280.0, 237.5));
    at(&callout("rotation=90"), (80.0, 80.0), (280.0, 220.0), (280.0, 260.0));
    at(&callout("rotation=30"), (80.0, 80.0), (261.43, 206.18), (281.66, 247.83));
    // The body of a mirrored callout is at the foot of its box.
    at(&callout("flipV=1"), (80.0, 80.0), (280.0, 242.5), (280.0, 267.5));
}

#[test]
fn v115_a_loop_on_a_lifeline_lies_on_its_stem_and_is_glued_to_two_points_of_it() {
    let lifeline = "shape=umlLifeline;perimeter=lifelinePerimeter";
    at(lifeline, (100.0, 300.0), (250.0, 275.0), (250.0, 425.0));
    let (_, glue) = loop_on(lifeline, 100.0, 300.0);
    assert!(glue.len() == 2 && glue.iter().all(|part| *part >= 100) && glue[0] != glue[1], "two points: {glue:?}");
    // On a stem that lies level both would be one point: the ends are the two places of the box, glued to the whole shape.
    at(&format!("{lifeline};rotation=90"), (100.0, 300.0), (400.0, 325.0), (400.0, 375.0));
    assert_eq!(loop_on(&format!("{lifeline};rotation=90"), 100.0, 300.0).1, [3, 3]);
}

/// A shape of no size, and one so far out that its numbers are held, have a loop with finite ends.
#[test]
fn a_loop_on_a_shape_of_no_size_or_of_a_huge_one_has_finite_ends() {
    for (style, w, h) in
        [("", 0.0, 0.0), ("rotation=45", 0.0, 40.0), ("rotation=1e7", 80.0, 0.0), ("rotation=33", 1.0e7, 1.0e7), ("rotation=nan", 80.0, 40.0)]
    {
        let (ends, _) = loop_on(style, w, h);
        assert!(ends.iter().all(|p| p.0.is_finite() && p.1.is_finite()), "{style} {w} by {h}: {ends:?}");
    }
}
