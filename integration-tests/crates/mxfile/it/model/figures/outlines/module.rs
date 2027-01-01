//! The outline of a `module`: a box with two jetties whose measures are lengths.

use crate::model::figures::rows::formulas;
use crate::model::mapping_vectors::shapes_model::{EPS, S, only, read_cells, same_points, vtx, warning};

/// The points the tests of the module and the folder hold are adapted from draw.io's `ModuleShape` and `FolderShape` (`Shapes.js`, Apache License 2.0, Copyright (c)
/// 2006-2015, JGraph Holdings Ltd): see `NOTICE` and `docs/provenance.md`.
#[test]
fn m_geo_r1_a_module_is_a_box_with_two_jetties_whose_px_are_lengths() {
    // The defaults in a box of 100 by 50 px: jetties 20 px wide, half of them outside the body, and 10 px high, the first 10 px down and the second 20 px below it.
    let style = "shape=module;align=left;spacingLeft=20;align=center;verticalAlign=top;whiteSpace=wrap;html=1;";
    let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, 100.0, 50.0));
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "no stand-in");
    let shape = only(&read);
    let g = S(&shape).geo();
    assert_eq!(g.len(), 2);
    same_points(
        &g[0].draw(),
        &[
            (0.1, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.1, 1.0),
            (0.1, 0.8),
            (0.0, 0.8),
            (0.0, 0.6),
            (0.1, 0.6),
            (0.1, 0.4),
            (0.0, 0.4),
            (0.0, 0.2),
            (0.1, 0.2),
            (0.1, 0.0),
        ],
        "the body and the outer halves of the jetties",
    );
    same_points(
        &g[1].draw(),
        &[(0.1, 0.2), (0.2, 0.2), (0.2, 0.4), (0.1, 0.4), (0.1, 0.6), (0.2, 0.6), (0.2, 0.8), (0.1, 0.8)],
        "the inner halves of the jetties",
    );
    assert_eq!(g[1].kinds(), ["MoveTo", "LineTo", "LineTo", "LineTo", "MoveTo", "LineTo", "LineTo", "LineTo"]);
    assert!(!g[0].flag("NoFill") && g[1].flag("NoFill") && !g[1].flag("NoLine"), "the inner halves are lines only");
    // Lengths in inches, 100 px to the inch, held in the box as draw.io holds them: y0 = min(dy, h - dy), up from the bottom.
    let rows = formulas(&g[0]);
    assert_eq!(rows[0], ("-".to_owned(), "Height".to_owned()), "0.1 in is a constant");
    assert_eq!(rows[11].1, "MAX(Height-0.1,0.1)", "the top of the first jetty");
    assert_eq!(rows[9].1, "MAX(Height-0.2,0)", "its bottom");
    assert_eq!(rows[7].1, "MAX(Height-0.3,0.1)", "the top of the second");
    assert_eq!(rows[5].1, "MAX(Height-0.4,0)", "its bottom");
    assert!(!S(&shape).has("Rounding"));
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()));
}

#[test]
fn m_geo_r1_a_module_reads_its_px_and_keeps_its_jetties_in_a_low_box() {
    let body = |style: &str, w: f64, h: f64| {
        let read = read_cells(&vtx("2", "1", &format!("shape=module;{style}"), 0.0, 0.0, w, h));
        assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()), "{style}");
        S(&only(&read)).geo()[0].draw()
    };
    // draw.io's own component symbol: 8 by 4 px jetties in a box of 20 by 20.
    let points = body("jettyWidth=8;jettyHeight=4", 20.0, 20.0);
    same_points(&points[4..12], &[(0.2, 0.8), (0.0, 0.8), (0.0, 0.6), (0.2, 0.6), (0.2, 0.4), (0.0, 0.4), (0.0, 0.2), (0.2, 0.2)], "8 by 4");
    // A box 15 px high holds one jetty of 10: both are drawn 5 px down.
    let low = body("", 100.0, 15.0);
    same_points(
        &low[4..12],
        &[(0.1, 1.0), (0.0, 1.0), (0.0, 1.0 / 3.0), (0.1, 1.0 / 3.0), (0.1, 1.0), (0.0, 1.0), (0.0, 1.0 / 3.0), (0.1, 1.0 / 3.0)],
        "a low box",
    );
    // draw.io does not hold the width of a jetty to the box, and a value that is no finite number is the default.
    assert!((body("jettyWidth=300", 100.0, 50.0)[0].0 - 1.5).abs() < EPS);
    for bad in ["jettyWidth=NaN;jettyHeight=1e999", "jettyWidth=abc;jettyHeight="] {
        let points = {
            let read = read_cells(&vtx("2", "1", &format!("shape=module;{bad}"), 0.0, 0.0, 100.0, 50.0));
            S(&only(&read)).geo()[0].draw()
        };
        same_points(&points[10..12], &[(0.0, 0.2), (0.1, 0.2)], bad);
    }
}
