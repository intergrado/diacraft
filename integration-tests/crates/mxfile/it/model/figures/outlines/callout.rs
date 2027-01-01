//! The outline of a `callout`: its body and the tail inside its box.

use crate::model::figures::rows::formulas;
use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, same_points, vtx, warning};

/// The points the tests of the callout hold are adapted from draw.io's `CalloutShape` (`Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): see `NOTICE`
/// and `docs/provenance.md`.
#[test]
fn m_geo_r1_a_callout_is_a_body_with_a_tail_inside_its_box_whose_px_are_lengths() {
    // draw.io's palette, 120 by 80 px: a tail 30 px high and 20 wide, from the middle to the middle of the bottom.
    let read = read_cells(&vtx("2", "1", "shape=callout;whiteSpace=wrap;html=1;perimeter=calloutPerimeter;", 0.0, 0.0, 120.0, 80.0));
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "no stand-in");
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()));
    let shape = only(&read);
    let g = S(&shape).geo();
    assert_eq!(g.len(), 1);
    let (body, root) = (50.0 / 80.0, 80.0 / 120.0);
    same_points(
        &g[0].draw(),
        &[(0.0, 0.0), (1.0, 0.0), (1.0, body), (root, body), (0.5, 1.0), (0.5, body), (0.0, body), (0.0, 0.0)],
        "the body and its tail",
    );
    assert!(!g[0].flag("NoFill") && !g[0].flag("NoLine"));
    assert_eq!(formulas(&g[0])[3], ("MIN(Width*0.5+0.2,Width)".to_owned(), "MIN(0.3,Height)".to_owned()), "lengths, held to the box");
    // The measures of the style: px held to the box, and shares of the width held to 0 to 1. The root's two ends, and the tip.
    let tail = |style: &str| {
        let read = read_cells(&vtx("2", "1", &format!("shape=callout;{style}"), 0.0, 0.0, 120.0, 80.0));
        let points = S(&only(&read)).geo()[0].draw();
        (points[5].0 * 120.0, points[3].0 * 120.0, points[4].0 * 120.0, points[3].1 * 80.0)
    };
    for (style, want) in [
        ("size=10.5;base=40;position=0.25;position2=0.75", (30.0, 70.0, 90.0, 69.5)),
        ("position=0.9;base=50", (108.0, 120.0, 60.0, 50.0)),
        ("position=7;position2=-7", (120.0, 120.0, 0.0, 50.0)),
        ("size=900;base=-4", (60.0, 60.0, 60.0, 0.0)),
        ("size=NaN;base=x;position=1e999;position2=NaN", (60.0, 80.0, 60.0, 50.0)),
    ] {
        let got = tail(style);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-3;
        assert!(near(got.0, want.0) && near(got.1, want.1) && near(got.2, want.2) && near(got.3, want.3), "{style}: {got:?} is not {want:?}");
    }
}

#[test]
fn m_geo_r1_a_rounded_callout_rounds_its_body_and_keeps_the_tip_of_its_tail() {
    // `arcSize` is twice the corner's px, as a polygon's is. A `Rounding` would blunt the tip, which draw.io leaves sharp, so the corners are rows.
    let read = read_cells(&vtx("2", "1", "shape=callout;rounded=1;arcSize=16;position=0.5;base=20", 0.0, 0.0, 100.0, 100.0));
    let shape = only(&read);
    assert!(!S(&shape).has("Rounding"));
    let g = S(&shape).geo();
    same_points(
        &g[0].draw(),
        &[
            (0.0, 0.08),
            (0.08, 0.0),
            (0.92, 0.0),
            (1.0, 0.08),
            (1.0, 0.62),
            (0.92, 0.7),
            (0.7, 0.7),
            (0.5, 1.0),
            (0.5, 0.7),
            (0.08, 0.7),
            (0.0, 0.62),
            (0.0, 0.08),
        ],
        "corners of 8 px",
    );
    let (arc, line) = ("EllipticalArcTo", "LineTo");
    assert_eq!(g[0].kinds(), ["MoveTo", arc, line, arc, line, arc, line, line, line, line, arc, line]);
    // With the tail at the very left there is no room for the corner beside it: the arc has no size, and the rows are the same.
    let read = read_cells(&vtx("2", "1", "shape=callout;rounded=1;position=0", 0.0, 0.0, 100.0, 100.0));
    let g = S(&only(&read)).geo();
    same_points(&g[0].draw()[8..], &[(0.0, 0.7), (0.0, 0.7), (0.0, 0.7), (0.0, 0.1)], "no corner at the tail's root");
    assert_eq!(g[0].kinds().len(), 12);
    // Corners of no size are no arcs.
    let read = read_cells(&vtx("2", "1", "shape=callout;rounded=1;arcSize=0", 0.0, 0.0, 100.0, 100.0));
    assert_eq!(S(&only(&read)).geo()[0].kinds().len(), 8);
}
