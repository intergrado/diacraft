//! The outline of a `folder`: its tab, its body and its corners, whose measures are lengths.

use crate::model::figures::rows::formulas;
use crate::model::mapping_vectors::shapes_model::{EPS, S, close, only, read_cells, same_points, vtx, warning};

#[test]
fn m_geo_r1_a_folder_is_a_tab_over_a_body_whose_px_are_lengths() {
    // draw.io's palette: a tab of 40 by 14 px at the left of a box of 70 by 50.
    let style = "shape=folder;fontStyle=1;spacingTop=10;tabWidth=40;tabHeight=14;tabPosition=left;html=1;whiteSpace=wrap;";
    let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, 70.0, 50.0));
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "no stand-in");
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()));
    let shape = only(&read);
    let g = S(&shape).geo();
    assert_eq!(g.len(), 1);
    let (tab, base) = (40.0 / 70.0, 14.0 / 50.0);
    same_points(
        &g[0].draw(),
        &[(0.0, base), (0.0, 0.0), (tab, 0.0), (tab, base), (0.0, base), (0.0, base), (1.0, base), (1.0, 1.0), (0.0, 1.0), (0.0, base)],
        "the tab, closed along the body's top so that it takes the fill, and the body",
    );
    assert_eq!(g[0].kinds(), ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo", "MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
    assert!(!g[0].flag("NoFill") && !g[0].flag("NoLine"));
    assert_eq!(formulas(&g[0])[6], ("Width".to_owned(), "MAX(Height-0.14,0)".to_owned()), "a length, held to the height");
    // The defaults: 60 by 20 px, at the right.
    let read = read_cells(&vtx("2", "1", "shape=folder", 0.0, 0.0, 100.0, 50.0));
    let points = S(&only(&read)).geo()[0].draw();
    same_points(&points[..5], &[(0.4, 0.4), (0.4, 0.0), (1.0, 0.0), (1.0, 0.4), (0.4, 0.4)], "the default tab");
}

#[test]
fn m_geo_r1_a_folders_tab_is_held_in_its_box_as_draw_io_holds_it() {
    let tab = |style: &str, w: f64, h: f64| {
        let read = read_cells(&vtx("2", "1", &format!("shape=folder;tabPosition=left;{style}"), 0.0, 0.0, w, h));
        let points = S(&only(&read)).geo()[0].draw();
        (points[2].0, points[3].1)
    };
    let near =
        |got: (f64, f64), want: (f64, f64), what: &str| assert!((got.0 - want.0).abs() < EPS && (got.1 - want.1).abs() < EPS, "{what}: {got:?}");
    // The tab leaves room for a corner of 0.1 of the shorter side (5 px here) at each end, whether or not the corners are rounded.
    near(tab("tabWidth=500;tabHeight=20", 100.0, 50.0), (0.95, 0.4), "a tab wider than the box");
    near(tab("tabWidth=-3;tabHeight=-3", 100.0, 50.0), (0.05, 0.0), "less than nothing");
    near(tab("tabWidth=500;tabHeight=90", 100.0, 50.0), (1.0, 1.0), "a tab as tall as the box leaves no body, and no corner");
    near(tab("tabWidth=NaN;tabHeight=1e999", 100.0, 50.0), (0.6, 0.4), "no finite number: the default");
}

#[test]
fn m_geo_r1_a_rounded_folder_rounds_the_corners_of_its_body_alone() {
    // 0.2 of the shorter side, 50 px: corners of 10 px, as arcs of circles; `arcSize` is a share here, not a percentage, and no `Rounding` would leave the tab square.
    let read = read_cells(&vtx("2", "1", "shape=folder;rounded=1;arcSize=0.2;tabWidth=40;tabHeight=10;tabPosition=left", 0.0, 0.0, 100.0, 50.0));
    let shape = only(&read);
    let s = S(&shape);
    assert!(!s.has("Rounding"));
    let g = s.geo();
    same_points(
        &g[0].draw(),
        &[
            (0.1, 0.2),
            (0.1, 0.0),
            (0.4, 0.0),
            (0.4, 0.2),
            (0.1, 0.2),
            (0.0, 0.4),
            (0.1, 0.2),
            (0.9, 0.2),
            (1.0, 0.4),
            (1.0, 0.8),
            (0.9, 1.0),
            (0.1, 1.0),
            (0.0, 0.8),
            (0.0, 0.4),
        ],
        "the tab begins after the corner",
    );
    let arc = "EllipticalArcTo";
    assert_eq!(g[0].kinds()[5..], ["MoveTo", arc, "LineTo", arc, "LineTo", arc, "LineTo", arc, "LineTo"]);
    // The first arc passes the point of the corner's circle at 45 degrees, 10 px less 7.07 in from each side, and is a circle's at any size.
    let first = &g[0].rows()[6];
    let off = 0.1 * (1.0 - std::f64::consts::FRAC_1_SQRT_2);
    close(first.cells["A"], off, "A");
    close(first.cells["B"], 0.4 - off, "B");
    close(first.cells["C"], 0.0, "C");
    close(first.cells["D"], 1.0, "D");
    // With `absoluteArcSize` it is px; a corner is held to half the width and half the body.
    let corner = |style: &str| {
        let read = read_cells(&vtx("2", "1", &format!("shape=folder;rounded=1;tabHeight=10;{style}"), 0.0, 0.0, 100.0, 50.0));
        S(&only(&read)).geo()[0].draw()[6].0
    };
    close(corner("arcSize=8;absoluteArcSize=1"), 0.08, "8 px");
    close(corner(""), 0.05, "0.1 of the shorter side");
    close(corner("arcSize=12"), 0.2, "half the body of 40 px");
    // Corners of no size are no arcs.
    let read = read_cells(&vtx("2", "1", "shape=folder;rounded=1;arcSize=0", 0.0, 0.0, 100.0, 50.0));
    assert!(!S(&only(&read)).geo()[0].kinds().iter().any(|kind| kind == arc));
}

#[test]
fn m_geo_r1_a_folder_draws_its_triangle_as_a_line_and_a_direction_turns_the_whole() {
    let read = read_cells(&vtx("2", "1", "shape=folder;folderSymbol=triangle;tabHeight=10", 0.0, 0.0, 100.0, 50.0));
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()));
    let g = S(&only(&read)).geo();
    assert_eq!(g.len(), 2);
    assert!(g[1].flag("NoFill") && !g[1].flag("NoLine"));
    same_points(&g[1].draw(), &[(0.7, 0.6), (0.8, 0.4), (0.9, 0.6), (0.7, 0.6)], "the triangle, in px from the top right of the body");
    assert_eq!(formulas(&g[1])[1], ("Width-0.2".to_owned(), "MAX(Height-0.2,-0.1)".to_owned()));
    // Turned south, the frame's width runs down the box: the tab of 20 px is at the right, 40 px long from the top.
    let read = read_cells(&vtx("2", "1", "shape=folder;tabWidth=40;tabPosition=left;direction=south", 0.0, 0.0, 50.0, 100.0));
    let g = S(&only(&read)).geo();
    same_points(&g[0].draw()[..5], &[(0.6, 0.0), (1.0, 0.0), (1.0, 0.4), (0.6, 0.4), (0.6, 0.0)], "the tab of a folder turned south");
    assert_eq!(formulas(&g[0])[0].0, "MAX(Width-0.2,0)");
    // A group's flips are in its outline.
    let cells = format!(
        "{}{}",
        vtx("2", "1", "shape=folder;tabWidth=40;tabPosition=left;flipH=1", 0.0, 0.0, 100.0, 50.0),
        vtx("3", "2", "", 10.0, 30.0, 10.0, 10.0)
    );
    let read = read_cells(&cells);
    same_points(&S(&only(&read)).geo()[0].draw()[..4], &[(1.0, 0.4), (1.0, 0.0), (0.6, 0.0), (0.6, 0.4)], "a group's tab, mirrored");
}
