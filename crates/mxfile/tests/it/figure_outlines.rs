//! The outlines of the shapes draw.io draws itself, as the reader writes them: their points at draw.io's own arithmetic, their measures in px as lengths, and what is kept of them.

use std::sync::Arc;

use diacraft_doc::{Section, ShapeType};

use crate::mapping_vectors::shapes_model::{EPS, G, R, S, close, only, read_cells, same_points, vtx, warning};

/// A cubic curve: its first control point, its second and its end, as shares of the box in draw.io's frame (y down).
type Curve = ((f64, f64), (f64, f64), (f64, f64));

/// The six curves of draw.io's cloud, from (0.25, 0.25). Adapted from draw.io's `mxCloud.redrawPath` (Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and
/// draw.io AG): see `NOTICE` and `docs/provenance.md`.
const CLOUD: [Curve; 6] = [
    ((0.05, 0.25), (0.0, 0.5), (0.16, 0.55)),
    ((0.0, 0.66), (0.18, 0.9), (0.31, 0.8)),
    ((0.4, 1.0), (0.7, 1.0), (0.8, 0.8)),
    ((1.0, 0.8), (1.0, 0.6), (0.875, 0.5)),
    ((1.0, 0.3), (0.8, 0.1), (0.625, 0.2)),
    ((0.5, 0.05), (0.3, 0.05), (0.25, 0.25)),
];

/// The curves of a cloud's rows, each its two control points and its end as shares of the box in draw.io's frame (y down): a `RelCubBezTo` holds them as shares, y up.
fn cubic_shares(g: &G) -> Vec<Curve> {
    let down = |x: f64, y: f64| (x, 1.0 - y);
    g.rows()
        .iter()
        .filter(|r| r.kind == "RelCubBezTo")
        .map(|r| (down(r.cells["A"], r.cells["B"]), down(r.cells["C"], r.cells["D"]), down(r.cells["X"], r.cells["Y"])))
        .collect()
}

#[test]
fn m_geo_r1_a_cloud_is_six_cubic_curves_in_shares_of_its_box_and_no_stand_in() {
    let read = read_cells(&vtx("2", "1", "ellipse;shape=cloud;whiteSpace=wrap;html=1;perimeter=cloudPerimeter;", 0.0, 0.0, 120.0, 80.0));
    let shape = only(&read);
    let s = S(&shape);
    let g = s.geo();
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].kinds(), ["MoveTo", "RelCubBezTo", "RelCubBezTo", "RelCubBezTo", "RelCubBezTo", "RelCubBezTo", "RelCubBezTo"]);
    assert!(!g[0].flag("NoFill") && !g[0].flag("NoLine"), "a cloud is filled and drawn");
    same_points(&g[0].draw(), &[(0.25, 0.25)], "the start");
    let start = &g[0].rows()[0];
    assert_eq!(
        [start.formulas.get("X").cloned(), start.formulas.get("Y").cloned()],
        [Some("Width*0.25".to_owned()), Some("Height*0.75".to_owned())],
        "the start follows the box"
    );
    let curves = cubic_shares(&g[0]);
    assert_eq!(curves.len(), CLOUD.len());
    for (k, (got, want)) in curves.iter().zip(CLOUD).enumerate() {
        same_points(&[got.0, got.1, got.2], &[want.0, want.1, want.2], &format!("curve {}", k + 1));
    }
    // It is drawn as itself: no stand-in and no rounding.
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0);
    assert!(!s.has("Rounding"));
    let read = read_cells(&vtx("2", "1", "shape=cloud;rounded=1", 0.0, 0.0, 120.0, 80.0));
    assert!(!S(&only(&read)).has("Rounding"), "draw.io rounds no corner of a cloud");
}

#[test]
fn m_geo_r1_a_cloud_turned_by_its_direction_turns_its_curves_in_its_box() {
    // South: a quarter turn clockwise about the centre, a point (u, v) of the shape going to (1 - v, u) of the box.
    let south = |(u, v): (f64, f64)| (1.0 - v, u);
    let read = read_cells(&vtx("2", "1", "shape=cloud;direction=south", 0.0, 0.0, 80.0, 120.0));
    let shape = only(&read);
    let g = S(&shape).geo();
    same_points(&g[0].draw(), &[south((0.25, 0.25))], "the start");
    for (k, (got, want)) in cubic_shares(&g[0]).iter().zip(CLOUD).enumerate() {
        same_points(&[got.0, got.1, got.2], &[south(want.0), south(want.1), south(want.2)], &format!("curve {} turned", k + 1));
    }
}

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

/// The curly bracket of draw.io's palette, as it writes it: rounded, its label on the left. The points the tests below hold are adapted from draw.io's
/// `CurlyBracketShape` (`Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): see `NOTICE` and `docs/provenance.md`.
const LEFT_BRACKET: &str =
    "shape=curlyBracket;whiteSpace=wrap;html=1;rounded=1;labelPosition=left;verticalLabelPosition=middle;align=right;verticalAlign=middle;";

#[test]
fn m_geo_r1_a_curly_bracket_is_an_open_line_with_its_point_at_the_middle_and_no_fill() {
    let read = read_cells(&vtx("2", "1", &format!("{LEFT_BRACKET}fillColor=#FF0000;"), 0.0, 0.0, 20.0, 120.0));
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "no stand-in");
    let shape = only(&read);
    let s = S(&shape);
    let g = s.geo();
    assert_eq!(g.len(), 1);
    // From the top right to the stem at `size` (half the width by default), down to the middle, out to the point on the left and back, down, and to the bottom
    // right: the line goes back over itself at the point, and does not end where it began.
    same_points(
        &g[0].draw(),
        &[(1.0, 0.0), (0.5, 0.0), (0.5, 0.5), (0.0, 0.5), (0.5, 0.5), (0.5, 1.0), (1.0, 1.0)],
        "the bracket opens to the right",
    );
    assert!(g[0].flag("NoFill") && !g[0].flag("NoLine"), "draw.io never fills a bracket, whatever its fill colour");
    close(s.n("Rounding"), 0.1, "rounded as a polygon: half the default arc size of 20 px");
    let read = read_cells(&vtx("2", "1", "shape=curlyBracket;size=0.25", 0.0, 0.0, 40.0, 100.0));
    let shape = only(&read);
    let s = S(&shape);
    same_points(
        &s.geo()[0].draw(),
        &[(1.0, 0.0), (0.25, 0.0), (0.25, 0.5), (0.0, 0.5), (0.25, 0.5), (0.25, 1.0), (1.0, 1.0)],
        "size is a share of the width",
    );
    assert!(!s.has("Rounding"), "not rounded unless it says so");
    // `size` is held to 0 to 1, and a value that is no finite number is the default; `fixedSize` does not make it px.
    for (style, stem) in [("size=2", 1.0), ("size=-1", 0.0), ("size=NaN", 0.5), ("size=1e999", 0.5), ("size=10;fixedSize=1", 1.0)] {
        let read = read_cells(&vtx("2", "1", &format!("shape=curlyBracket;{style}"), 0.0, 0.0, 40.0, 100.0));
        close(S(&only(&read)).geo()[0].draw()[1].0, stem, style);
    }
}

#[test]
fn m_geo_r1_a_right_curly_bracket_is_the_left_one_mirrored_and_a_direction_turns_it() {
    // The palette's right bracket is the left one with `flipH`: the flip is the shape's, the rows are the left bracket's.
    let read = read_cells(&vtx(
        "2",
        "1",
        "shape=curlyBracket;whiteSpace=wrap;html=1;rounded=1;flipH=1;labelPosition=right;verticalLabelPosition=middle;align=left;verticalAlign=middle;",
        0.0,
        0.0,
        20.0,
        120.0,
    ));
    let shape = only(&read);
    let s = S(&shape);
    assert_eq!(s.o("FlipX"), Some(1.0));
    same_points(&s.geo()[0].draw()[3..4], &[(0.0, 0.5)], "the point, before the flip");
    // Turned south, the bracket opens down: its point is at the top middle.
    let read = read_cells(&vtx("2", "1", "shape=curlyBracket;direction=south", 0.0, 0.0, 120.0, 20.0));
    let shape = only(&read);
    same_points(
        &S(&shape).geo()[0].draw(),
        &[(1.0, 1.0), (1.0, 0.5), (0.5, 0.5), (0.5, 0.0), (0.5, 0.5), (0.0, 0.5), (0.0, 1.0)],
        "a bracket turned south",
    );
}

/// The formulas of the `X` and the `Y` of each row of a section, `-` for a constant.
fn formulas(g: &G) -> Vec<(String, String)> {
    let text = |r: &R, name: &str| r.formulas.get(name).cloned().unwrap_or_else(|| "-".to_owned());
    g.rows().iter().map(|r| (text(r, "X"), text(r, "Y"))).collect()
}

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

/// The points the tests of the lifeline hold are adapted from draw.io's `UmlLifeline` and `UmlActorShape` (`Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph
/// Holdings Ltd): see `NOTICE` and `docs/provenance.md`.
#[test]
fn m_geo_r1_a_lifeline_is_a_head_whose_px_are_lengths_over_a_stem_to_the_foot_of_its_box() {
    let lifeline = |style: &str| read_cells(&vtx("2", "1", &format!("shape=umlLifeline;{style}"), 0.0, 0.0, 100.0, 300.0));
    // draw.io's palette: a head 40 px high.
    let read = lifeline("perimeter=lifelinePerimeter;whiteSpace=wrap;html=1;");
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "no stand-in");
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()));
    let shape = only(&read);
    let g = S(&shape).geo();
    assert_eq!(g.len(), 2);
    let head = 40.0 / 300.0;
    same_points(&g[0].draw(), &[(0.0, 0.0), (1.0, 0.0), (1.0, head), (0.0, head), (0.0, 0.0)], "the head");
    same_points(&g[1].draw(), &[(0.5, head), (0.5, 1.0)], "the stem");
    assert!(!g[0].flag("NoFill") && !g[0].flag("NoLine") && g[1].flag("NoFill") && !g[1].flag("NoLine"), "the stem is a line");
    assert_eq!(formulas(&g[0])[2], ("Width".to_owned(), "MAX(Height-0.4,0)".to_owned()), "a length, held to the box");
    // The head's height is the style's, held to the box; a value that is no finite number is the default.
    for (style, want) in [("size=60.5", 60.5), ("size=900", 300.0), ("size=-5", 0.0), ("size=NaN", 40.0), ("size=x", 40.0)] {
        let read = lifeline(style);
        let g = S(&only(&read)).geo();
        let at = want / 300.0;
        same_points(&g[0].draw()[1..3], &[(1.0, 0.0), (1.0, at)], style);
        same_points(&g[1].draw(), &[(0.5, at), (0.5, 1.0)], style);
    }
}

#[test]
fn m_geo_r1_a_mirrored_lifeline_has_its_head_at_its_foot_too() {
    let drawn = |style: &str| {
        let read = read_cells(&vtx("2", "1", &format!("shape=umlLifeline;lifelineMirror=1;{style}"), 0.0, 0.0, 100.0, 300.0));
        let g = S(&only(&read)).geo();
        assert_eq!(g.len(), 3, "{style}");
        assert!(!g[0].flag("NoFill") && !g[1].flag("NoFill") && g[2].flag("NoFill"), "{style}");
        (g[0].draw(), g[1].draw(), g[2].draw())
    };
    let (top, foot) = (30.0 / 300.0, 270.0 / 300.0);
    let (head, again, stem) = drawn("size=30");
    same_points(&head, &[(0.0, 0.0), (1.0, 0.0), (1.0, top), (0.0, top), (0.0, 0.0)], "the head");
    same_points(&again, &[(0.0, foot), (1.0, foot), (1.0, 1.0), (0.0, 1.0), (0.0, foot)], "the foot");
    same_points(&stem, &[(0.5, top), (0.5, foot)], "the stem between them");
    // The two are held to half the box each, so that they never lie over each other.
    let (head, again, stem) = drawn("size=200");
    same_points(&head[2..3], &[(1.0, 0.5)], "half the box");
    same_points(&again[..1], &[(0.0, 0.5)], "and the other half");
    same_points(&stem, &[(0.5, 0.5), (0.5, 0.5)], "no stem is left, and its rows are the same");
}

#[test]
fn m_geo_r1_the_head_of_a_lifeline_is_an_actor_or_a_rounded_box_as_its_style_says() {
    // draw.io's actor lifeline, 20 by 300 px: the stick figure in the head, with no box about it.
    let actor = read_cells(&vtx("2", "1", "shape=umlLifeline;participant=umlActor;size=40;", 0.0, 0.0, 20.0, 300.0));
    assert_eq!(warning(&actor, "drawio_shape_approximated").0, 0);
    assert_eq!(warning(&actor, "drawio_style_keys_ignored"), (0, Vec::new()));
    let shape = only(&actor);
    let g = S(&shape).geo();
    assert_eq!(g.iter().map(|g| g.kinds().len()).collect::<Vec<_>>(), [1, 10, 2], "the face, the body and the stem");
    assert_eq!(g[0].kinds(), ["Ellipse"]);
    let face = &g[0].rows()[0].cells;
    for (cell, want) in [("X", 0.1), ("Y", 2.95), ("A", 0.15), ("B", 2.95), ("C", 0.1), ("D", 3.0)] {
        close(face[cell], want, cell);
    }
    let y = |share: f64| share * 40.0 / 300.0;
    let (neck, arms, hip) = (y(0.25), y(1.0 / 3.0), y(2.0 / 3.0));
    same_points(
        &g[1].draw(),
        &[(0.5, neck), (0.5, hip), (0.5, arms), (0.0, arms), (0.5, arms), (1.0, arms), (0.5, hip), (0.0, y(1.0)), (0.5, hip), (1.0, y(1.0))],
        "the body, the arms and the legs",
    );
    assert!(!g[0].flag("NoFill") && g[1].flag("NoFill") && g[2].flag("NoFill"));
    same_points(&g[2].draw(), &[(0.5, y(1.0)), (0.5, 1.0)], "the stem");
    // Another participant of draw.io's is not drawn: the head is the box, and the shape is counted as approximated.
    let other = read_cells(&vtx("2", "1", "shape=umlLifeline;participant=umlBoundary;", 0.0, 0.0, 50.0, 300.0));
    assert_eq!(warning(&other, "drawio_shape_approximated").0, 1);
    assert_eq!(warning(&other, "drawio_library_shape_drawn").0, 0);
    let shape = only(&other);
    assert_eq!(S(&shape).geo().len(), 2, "a head and its stem");
    assert_eq!(S(&shape).user().get("drawio_library_values").map(String::as_str), Some("participant=umlBoundary"), "kept for the save");
    // `rounded=1` rounds the head alone, by its own sides: 15 % of 40 px, and half the `arcSize` in px when it is absolute.
    for (style, radius) in [("", 6.0), ("arcSize=50;", 20.0), ("arcSize=24;absoluteArcSize=1;", 12.0), ("arcSize=900;absoluteArcSize=1;", 20.0)] {
        let read = read_cells(&vtx("2", "1", &format!("shape=umlLifeline;rounded=1;{style}"), 0.0, 0.0, 100.0, 300.0));
        let shape = only(&read);
        assert!(!S(&shape).has("Rounding"), "{style}");
        let g = S(&shape).geo();
        let (arc, line) = ("EllipticalArcTo", "LineTo");
        assert_eq!(g[0].kinds(), ["MoveTo", arc, line, arc, line, arc, line, arc, line], "{style}");
        let (x, r) = (radius / 100.0, radius / 300.0);
        let head = 40.0 / 300.0;
        let want = [(0.0, r), (x, 0.0), (1.0 - x, 0.0), (1.0, r), (1.0, head - r), (1.0 - x, head), (x, head), (0.0, head - r), (0.0, r)];
        same_points(&g[0].draw(), &want, style);
    }
}

#[test]
fn m_keep_an_outline_of_lengths_is_built_again_at_another_size_with_the_same_lengths() {
    use diacraft_mxfile::library::figure_sections;
    let ys = |sections: &[Arc<Section>], row: usize| sections[0].rows[row].cells["Y"].value.as_ref().and_then(diacraft_doc::Value::number).unwrap();
    // The tab stays 0.14 in high in a box of any height, where a share would grow with it.
    for h in [0.5, 1.0, 3.0] {
        let built = figure_sections("folder", Some("tabWidth=40;tabHeight=14;tabPosition=left"), 2.0, h).unwrap();
        close(ys(&built, 1) - ys(&built, 0), 0.14, "the tab");
    }
    // The rows are those of the style at every size: a box too low for a corner still has its arcs.
    let kinds = |h: f64| -> Vec<String> {
        let built = figure_sections("folder", Some("rounded=1;arcSize=0.2"), 1.0, h).unwrap();
        built[0].rows.iter().map(|r| r.row_type.as_deref().unwrap_or_default().to_owned()).collect()
    };
    assert_eq!(kinds(0.1), kinds(2.0));
}

/// The outlines draw.io draws itself that a `figure` row names: the name, a style with values of its own, and what the shape keeps of them.
const OWN_OUTLINES: [(&str, &str, Option<&str>); 17] = [
    ("cloud", "shape=cloud;whiteSpace=wrap;html=1;", None),
    // The palette's cloud names its perimeter; an older one has that of the `ellipse` its style begins with.
    ("cloud", "ellipse;shape=cloud;whiteSpace=wrap;html=1;perimeter=cloudPerimeter;", Some("perimeter=cloudPerimeter")),
    ("cloud", "ellipse;shape=cloud;whiteSpace=wrap;html=1;", Some("perimeter=ellipsePerimeter")),
    ("singleArrow", "shape=singleArrow;arrowWidth=0.4;arrowSize=0.25;whiteSpace=wrap;html=1;", Some("arrowWidth=0.4;arrowSize=0.25")),
    ("doubleArrow", "shape=doubleArrow;arrowSize=0.3;whiteSpace=wrap;html=1;", Some("arrowSize=0.3")),
    ("curlyBracket", "shape=curlyBracket;size=0.25;rounded=1;whiteSpace=wrap;html=1;", Some("size=0.25")),
    ("module", "shape=module;jettyWidth=8;jettyHeight=4.5;whiteSpace=wrap;html=1;", Some("jettyWidth=8;jettyHeight=4.5")),
    (
        "folder",
        "shape=folder;fontStyle=1;spacingTop=10;tabWidth=40;tabHeight=14;tabPosition=left;html=1;whiteSpace=wrap;",
        Some("tabWidth=40;tabHeight=14;tabPosition=left"),
    ),
    (
        "folder",
        "shape=folder;rounded=1;arcSize=6;absoluteArcSize=1;folderSymbol=triangle;html=1;",
        Some("folderSymbol=triangle;rounded=1;arcSize=6;absoluteArcSize=1"),
    ),
    (
        "folder",
        "shape=folder;tabWidth=70;tabHeight=30;tabPosition=left;html=1;boundedLbl=1;labelInHeader=1;container=1;collapsible=0;whiteSpace=wrap;",
        Some("tabWidth=70;tabHeight=30;tabPosition=left;boundedLbl=1;labelInHeader=1"),
    ),
    (
        "cube",
        "shape=cube;size=12.5;whiteSpace=wrap;html=1;boundedLbl=1;backgroundOutline=1;darkOpacity=0.05;darkOpacity2=-0.1;",
        Some("size=12.5;boundedLbl=1;darkOpacity=0.05;darkOpacity2=-0.1"),
    ),
    ("umlFrame", "shape=umlFrame;whiteSpace=wrap;html=1;pointerEvents=0;width=90;height=35.5;", Some("width=90;height=35.5;pointerEvents=0")),
    (
        "callout",
        "shape=callout;whiteSpace=wrap;html=1;perimeter=calloutPerimeter;size=20;position=0.2;position2=0.9;base=14.5;",
        Some("size=20;position=0.2;position2=0.9;base=14.5;perimeter=calloutPerimeter"),
    ),
    ("callout", "shape=callout;rounded=1;arcSize=12;whiteSpace=wrap;html=1;", Some("rounded=1;arcSize=12")),
    (
        "umlLifeline",
        "shape=umlLifeline;perimeter=lifelinePerimeter;whiteSpace=wrap;html=1;container=1;dropTarget=0;collapsible=0;portConstraint=eastwest;size=30;",
        Some("size=30;perimeter=lifelinePerimeter"),
    ),
    (
        "umlLifeline",
        "shape=umlLifeline;participant=umlActor;lifelineMirror=1;lifelineDashed=0;lifelineColor=#FF0000;html=1;",
        Some("participant=umlActor;lifelineMirror=1;lifelineDashed=0;lifelineColor=#FF0000"),
    ),
    ("umlLifeline", "shape=umlLifeline;rounded=1;arcSize=20;html=1;", Some("rounded=1;arcSize=20")),
];

#[test]
fn m_keep_an_outline_draw_io_draws_itself_keeps_its_name_and_values_and_can_be_built_again() {
    for (name, style, kept) in OWN_OUTLINES {
        let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, 120.0, 80.0));
        let shape = only(&read);
        let s = S(&shape);
        let user = s.user();
        assert_eq!(user.get("drawio_shape").map(String::as_str), Some(name), "{style}");
        assert_eq!(user.get("drawio_library_values").map(String::as_str), kept, "{style}");
        assert_eq!(user.get(diacraft_mxfile::library::FIGURE_ROW).map(String::as_str), Some("1"), "{style}: drawn as the figure, not kept as a box");
        assert_eq!(warning(&read, "drawio_library_shape_drawn"), (1, vec![format!("{name} 1")]), "{style}");
        assert_eq!(warning(&read, "drawio_shape_approximated").0, 0, "{style}");
        // What a save compares the outline with: the sections the open wrote, built again from the name, the kept values and the box in inches.
        let own: Vec<Arc<Section>> = s.geo().into_iter().map(|g| g.section).collect();
        let built = diacraft_mxfile::library::figure_sections(name, kept, 1.2, 0.8).unwrap_or_else(|| panic!("{name} is built"));
        assert_eq!(built, own, "{name}");
    }
}

#[test]
fn m_keep_an_outline_draw_io_draws_itself_that_holds_members_keeps_its_name_and_values_too() {
    for (name, style, kept) in OWN_OUTLINES {
        let holder = vtx("2", "1", &format!("{style};container=1"), 0.0, 0.0, 120.0, 80.0);
        let read = read_cells(&format!("{holder}{}", vtx("3", "2", "", 10.0, 40.0, 20.0, 20.0)));
        let shape = only(&read);
        assert!(shape.kind == ShapeType::Group && shape.children.iter().count() == 1, "{style}: a group of one");
        let s = S(&shape);
        let user = s.user();
        assert_eq!(user.get("drawio_shape").map(String::as_str), Some(name), "{style}");
        assert_eq!(user.get("drawio_library_values").map(String::as_str), kept, "{style}");
        assert_eq!(warning(&read, "drawio_library_shape_drawn"), (1, vec![format!("{name} 1")]), "{style}");
        let own: Vec<Arc<Section>> = s.geo().into_iter().map(|g| g.section).collect();
        assert_eq!(diacraft_mxfile::library::figure_sections(name, kept, 1.2, 0.8).unwrap(), own, "{name}");
    }
}

#[test]
fn m_keep_a_value_is_kept_as_draw_io_may_write_it() {
    for (style, kept) in [
        ("shape=umlLifeline;participant=mxgraph.aws4.user", "participant=mxgraph.aws4.user"),
        ("shape=umlLifeline;lifelineColor=light-dark(#000000,#ffffff)", "lifelineColor=light-dark(#000000,#ffffff)"),
        ("shape=umlLifeline;lifelineColor=rgb(255, 0, 0)", "lifelineColor=rgb(255, 0, 0)"),
        ("shape=cube;size= 10 ", "size=10"),
    ] {
        let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, 120.0, 80.0));
        assert_eq!(S(&only(&read)).user().get("drawio_library_values").map(String::as_str), Some(kept), "{style}");
    }
}

#[test]
fn m_keep_an_outline_turned_inside_its_box_keeps_no_name() {
    for style in ["shape=singleArrow;direction=north", "shape=cloud;direction=south"] {
        let read = read_cells(&vtx("2", "1", style, 0.0, 0.0, 120.0, 80.0));
        let user = S(&only(&read)).user();
        assert_eq!(user.get("drawio_shape"), None, "{style}");
        assert_eq!(warning(&read, "drawio_library_shape_drawn").0, 0, "{style}");
    }
}

#[test]
fn m_keep_an_outline_is_built_again_only_for_a_figure_row_and_a_finite_box() {
    use diacraft_mxfile::library::figure_sections;
    assert!(figure_sections("hexagon", None, 1.0, 1.0).is_none(), "no figure row");
    assert!(figure_sections("singleArrowhead", None, 1.0, 1.0).is_none());
    assert!(figure_sections("mxgraph.flowchart.process", None, 1.0, 1.0).is_none(), "a master row");
    for (w, h) in [(f64::NAN, 1.0), (1.0, f64::INFINITY)] {
        assert!(figure_sections("cloud", None, w, h).is_none(), "{w} by {h}");
    }
    // Kept text a file holds is checked again: a value that is no number is left out, and the outline is the default one.
    let plain = figure_sections("singleArrow", None, 1.0, 0.5).unwrap();
    assert_eq!(figure_sections("singleArrow", Some("arrowWidth=abc;arrowSize=;shape=cloud"), 1.0, 0.5).unwrap(), plain);
    assert_ne!(figure_sections("singleArrow", Some("arrowWidth=0.5"), 1.0, 0.5).unwrap(), plain);
    // The figure row of a library shape is built too: the flowchart's start is an ellipse.
    assert_eq!(figure_sections("mxgraph.flowchart.start_1", None, 1.0, 1.0).unwrap().len(), 1);
}
