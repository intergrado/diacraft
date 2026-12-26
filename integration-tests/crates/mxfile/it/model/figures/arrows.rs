//! The outlines of a `singleArrow` and a `doubleArrow`: their shafts, their heads and their corners.

use crate::model::mapping_vectors::shapes_model::{S, close, only, read_cells, same_points, vtx, warning};

/// The outline of an arrow of `style` in a box of `w` by `h` px: its points as shares of the box, y down, and whether it is filled. The corners the tests below hold are
/// adapted from draw.io's `SingleArrowShape` and `DoubleArrowShape` (`Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): see `NOTICE` and
/// `docs/provenance.md`.
fn arrow(style: &str, w: f64, h: f64) -> (Vec<(f64, f64)>, bool) {
    let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, w, h));
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "{style} is no stand-in");
    let shape = only(&read);
    let g = S(&shape).geo();
    assert_eq!(g.len(), 1, "{style}");
    (g[0].draw(), !g[0].flag("NoFill"))
}

#[test]
fn m_geo_r1_a_single_arrow_is_a_shaft_of_arrow_width_and_a_head_of_arrow_size() {
    // The defaults: a shaft 0.3 of the height, centred, and a head 0.2 of the width.
    let (points, filled) = arrow("shape=singleArrow;whiteSpace=wrap;html=1;", 100.0, 60.0);
    assert!(filled);
    same_points(
        &points,
        &[(0.0, 0.35), (0.8, 0.35), (0.8, 0.0), (1.0, 0.5), (0.8, 1.0), (0.8, 0.65), (0.0, 0.65), (0.0, 0.35)],
        "the default arrow points east",
    );
    // The two keys are read: the card does not count them among the settings DiaCraft does not use.
    let read = read_cells(&vtx("2", "1", "shape=singleArrow;arrowWidth=0.4;arrowSize=0.4;whiteSpace=wrap;html=1;", 0.0, 0.0, 100.0, 60.0));
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()));
    let (points, _) = arrow("shape=singleArrow;arrowWidth=0.4;arrowSize=0.4", 100.0, 60.0);
    same_points(&points, &[(0.0, 0.3), (0.6, 0.3), (0.6, 0.0), (1.0, 0.5), (0.6, 1.0), (0.6, 0.7), (0.0, 0.7), (0.0, 0.3)], "0.4 and 0.4");
    // Each is held to 0 to 1, as draw.io holds it.
    let (points, _) = arrow("shape=singleArrow;arrowWidth=3;arrowSize=-1", 100.0, 60.0);
    same_points(&points, &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.0), (1.0, 0.5), (1.0, 1.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)], "held to the box");
    // A value that is no finite number is no value: the default.
    for bad in ["arrowWidth=NaN;arrowSize=1e999", "arrowWidth=abc;arrowSize=", "arrowWidth=Infinity;arrowSize=0x10"] {
        let (points, _) = arrow(&format!("shape=singleArrow;{bad}"), 100.0, 60.0);
        same_points(&points[..3], &[(0.0, 0.35), (0.8, 0.35), (0.8, 0.0)], bad);
    }
    // The palette's arrow up: the arrow built in a box of swapped sides, turned a quarter back, so its head is at the top and its shaft 0.3 of the width.
    let (points, _) = arrow("shape=singleArrow;direction=north;whiteSpace=wrap;html=1;", 60.0, 100.0);
    same_points(
        &points,
        &[(0.35, 1.0), (0.35, 0.2), (0.0, 0.2), (0.5, 0.0), (1.0, 0.2), (0.65, 0.2), (0.65, 1.0), (0.35, 1.0)],
        "the arrow points north",
    );
    let (points, _) = arrow("shape=singleArrow;direction=west", 100.0, 60.0);
    assert!(points.iter().any(|p| p.0.abs() < 1e-6 && (p.1 - 0.5).abs() < 1e-6), "the arrow points west: {points:?}");
}

#[test]
fn m_geo_r1_a_double_arrow_has_a_head_of_arrow_size_at_each_end() {
    let (points, filled) = arrow("shape=doubleArrow;whiteSpace=wrap;html=1;", 100.0, 60.0);
    assert!(filled);
    same_points(
        &points,
        &[(0.0, 0.5), (0.2, 0.0), (0.2, 0.35), (0.8, 0.35), (0.8, 0.0), (1.0, 0.5), (0.8, 1.0), (0.8, 0.65), (0.2, 0.65), (0.2, 1.0), (0.0, 0.5)],
        "the default double arrow",
    );
    // The palette's vertical double arrow: south, heads at the top and the bottom.
    let (points, _) = arrow("shape=doubleArrow;direction=south;arrowWidth=0.5;arrowSize=0.25", 60.0, 100.0);
    same_points(
        &points,
        &[
            (0.5, 0.0),
            (1.0, 0.25),
            (0.75, 0.25),
            (0.75, 0.75),
            (1.0, 0.75),
            (0.5, 1.0),
            (0.0, 0.75),
            (0.25, 0.75),
            (0.25, 0.25),
            (0.0, 0.25),
            (0.5, 0.0),
        ],
        "the double arrow turned south",
    );
}

#[test]
fn m_geo_r1_an_arrow_rounds_its_corners_as_draw_io_rounds_a_polygon() {
    let rounding = |style: &str| {
        let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, 100.0, 60.0));
        S(&only(&read)).o("Rounding")
    };
    for name in ["singleArrow", "doubleArrow"] {
        close(rounding(&format!("shape={name};rounded=1")).unwrap(), 0.1, "half the default arc size of 20 px");
        close(rounding(&format!("shape={name};rounded=1;arcSize=30")).unwrap(), 0.15, "half the arc size, in px");
        assert_eq!(rounding(&format!("shape={name}")), None, "{name} is not rounded unless it says so");
    }
}
