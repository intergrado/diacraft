//! The outline of a `cube`: its front and its depth, whose measure is a length.

use crate::model::figures::rows::formulas;
use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, same_points, vtx, warning};

/// The points the tests of the cube hold are adapted from draw.io's `CubeShape` (`Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): see `NOTICE` and
/// `docs/provenance.md`.
#[test]
fn m_geo_r1_a_cube_is_its_outline_and_the_three_lines_of_its_front_whose_px_are_lengths() {
    // draw.io's palette, in a box of 100 by 50 px: the depth is 20 px, to the top left.
    let style = "shape=cube;whiteSpace=wrap;html=1;boundedLbl=1;backgroundOutline=1;darkOpacity=0.05;darkOpacity2=0.1;";
    let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, 100.0, 50.0));
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "no stand-in");
    // The shades of the top and the left side are not drawn: the summary says so.
    let (_, ignored) = warning(&read, "drawio_style_keys_ignored");
    for key in ["darkOpacity", "darkOpacity2"] {
        assert!(ignored.iter().any(|case| case.split(' ').next() == Some(key)), "{key}: {ignored:?}");
    }
    assert!(!ignored.iter().any(|case| case.starts_with("boundedLbl") || case.starts_with("size")), "{ignored:?}");
    let shape = only(&read);
    let g = S(&shape).geo();
    assert_eq!(g.len(), 2);
    same_points(&g[0].draw(), &[(0.0, 0.0), (0.8, 0.0), (1.0, 0.4), (1.0, 1.0), (0.2, 1.0), (0.0, 0.6), (0.0, 0.0)], "the outline");
    same_points(&g[1].draw(), &[(0.2, 1.0), (0.2, 0.4), (0.0, 0.0), (0.2, 0.4), (1.0, 0.4)], "the edges that meet at the front's corner");
    assert_eq!(g[1].kinds(), ["MoveTo", "LineTo", "LineTo", "MoveTo", "LineTo"]);
    assert!(!g[0].flag("NoFill") && !g[0].flag("NoLine") && g[1].flag("NoFill") && !g[1].flag("NoLine"));
    assert_eq!(formulas(&g[0])[1], ("MAX(Width-0.2,0,Width-Height)".to_owned(), "Height".to_owned()), "a length, held to both sides of the box");
    // `rounded` rounds nothing of it.
    assert!(!S(&only(&read_cells(&vtx("2", "1", "shape=cube;rounded=1", 0.0, 0.0, 100.0, 50.0)))).has("Rounding"));
}

#[test]
fn m_geo_r1_a_cubes_depth_is_held_in_its_box_and_a_direction_turns_it() {
    let depth = |style: &str, w: f64, h: f64| {
        let read = read_cells(&vtx("2", "1", &format!("shape=cube;{style}"), 0.0, 0.0, w, h));
        let corner = S(&only(&read)).geo()[1].draw()[1];
        (corner.0 * w, corner.1 * h)
    };
    let near = |got: (f64, f64), want: f64, what: &str| {
        assert!((got.0 - want).abs() < 1e-4 && (got.1 - want).abs() < 1e-4, "{what}: {got:?}");
    };
    near(depth("", 120.0, 80.0), 20.0, "the default");
    near(depth("size=12.5", 120.0, 80.0), 12.5, "its own");
    near(depth("size=300", 120.0, 80.0), 80.0, "held to the height");
    near(depth("size=300", 60.0, 80.0), 60.0, "held to the width");
    near(depth("size=-4", 120.0, 80.0), 0.0, "less than nothing");
    near(depth("size=NaN", 120.0, 80.0), 20.0, "no number: the default");
    // UML's node in draw.io's palette is turned south: its depth goes to the top right.
    let read = read_cells(&vtx("2", "1", "shape=cube;size=10;direction=south", 0.0, 0.0, 100.0, 50.0));
    let g = S(&only(&read)).geo();
    same_points(&g[1].draw(), &[(0.0, 0.2), (0.9, 0.2), (1.0, 0.0), (0.9, 0.2), (0.9, 1.0)], "the front's corner, turned south");
}
