//! The outline of a `umlFrame`: its tab, the line of the rest and the body it may fill.

use crate::model::figures::rows::formulas;
use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, same_points, vtx, warning};

/// The points the tests of the frame hold are adapted from draw.io's `UmlFrame` (`Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): see `NOTICE` and
/// `docs/provenance.md`.
#[test]
fn m_geo_r1_a_uml_frame_is_a_filled_tab_and_the_line_of_the_rest_whose_px_are_lengths() {
    // draw.io's palette, 300 by 200 px: a tab of 60 by 30 px with its corner cut by 10 px across and 15 up.
    let read = read_cells(&vtx("2", "1", "shape=umlFrame;whiteSpace=wrap;html=1;pointerEvents=0;", 0.0, 0.0, 300.0, 200.0));
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "no stand-in");
    let shape = only(&read);
    let g = S(&shape).geo();
    assert_eq!(g.len(), 2);
    same_points(&g[0].draw(), &[(0.0, 0.0), (0.2, 0.0), (0.2, 0.075), (1.0 / 6.0, 0.15), (0.0, 0.15), (0.0, 0.0)], "the tab");
    same_points(&g[1].draw(), &[(0.2, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.15)], "the rest of the frame, open where the tab is");
    assert!(!g[0].flag("NoFill") && !g[0].flag("NoLine") && g[1].flag("NoFill") && !g[1].flag("NoLine"), "what the frame holds shows through it");
    assert_eq!(formulas(&g[0])[2], ("MIN(0.6,Width)".to_owned(), "MIN(MAX(Height-0.15,0.15),Height)".to_owned()), "lengths, held to the box");
    // The tab's own measures, at least 10 by 15 px and at most the box.
    let tab = |style: &str, w: f64, h: f64| {
        let read = read_cells(&vtx("2", "1", &format!("shape=umlFrame;{style}"), 0.0, 0.0, w, h));
        assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()), "{style}");
        let points = S(&only(&read)).geo()[0].draw();
        (points[1].0 * w, points[4].1 * h)
    };
    for (style, w, h, want) in [
        ("width=110;height=40", 300.0, 200.0, (110.0, 40.0)),
        ("width=2;height=2", 300.0, 200.0, (10.0, 15.0)),
        ("width=-5;height=-5", 300.0, 200.0, (10.0, 15.0)),
        ("width=900;height=900", 300.0, 200.0, (300.0, 200.0)),
        ("width=NaN;height=x", 300.0, 200.0, (60.0, 30.0)),
        ("", 6.0, 8.0, (6.0, 8.0)),
    ] {
        let got = tab(style, w, h);
        assert!((got.0 - want.0).abs() < 1e-3 && (got.1 - want.1).abs() < 1e-3, "{style} in {w} by {h}: {got:?}");
    }
}

#[test]
fn m_geo_r1_a_uml_frame_fills_its_body_when_its_colour_is_the_tabs_and_says_so_when_it_is_not() {
    let read_frame = |style: &str| read_cells(&vtx("2", "1", &format!("shape=umlFrame;{style}"), 0.0, 0.0, 300.0, 200.0));
    let same = read_frame("fillColor=#FF0000;swimlaneFillColor=#FF0000");
    let g = S(&only(&same)).geo();
    assert_eq!(g.len(), 3);
    same_points(
        &g[0].draw(),
        &[(0.2, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.15), (1.0 / 6.0, 0.15), (0.2, 0.075), (0.2, 0.0)],
        "the body, round the tab: two fills of a shape that lie over each other leave a hole",
    );
    assert!(!g[0].flag("NoFill") && g[0].flag("NoLine"));
    assert_eq!(warning(&same, "drawio_swimlane_fill_dropped").0, 0);
    let other = read_frame("fillColor=#FF0000;swimlaneFillColor=#00FF00");
    assert_eq!(S(&only(&other)).geo().len(), 2);
    assert_eq!(warning(&other, "drawio_swimlane_fill_dropped").0, 1);
    assert_eq!(warning(&read_frame("fillColor=#FF0000"), "drawio_swimlane_fill_dropped").0, 0);
}
