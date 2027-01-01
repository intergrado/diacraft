//! The round corners of a `swimlane` and of a `table` with a title: rows of the outline, whose radius goes by the header.

use diacraft_mxfile::Read;

use crate::model::mapping_vectors::shapes_model::{G, S, close, only, read_cells, vtx, warning};

/// A row of an outline: its kind, its end, and the point it goes through where it has one.
pub(crate) type OutlineRow<'a> = (&'a str, (f64, f64), Option<(f64, f64)>);

/// A row before its places are put in the frame: its kind, its place along and across the header, and the point it goes through where it has one.
type PointRow = (&'static str, f64, f64, Option<(f64, f64)>);

fn near(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!((got.0 - want.0).abs() <= 0.01 + 1e-9 && (got.1 - want.1).abs() <= 0.01 + 1e-9, "{what}: {got:?} is not {want:?}");
}

pub(crate) fn rows_at(g: &G, h: f64, want: &[OutlineRow<'_>], what: &str) {
    let rows = g.rows();
    assert_eq!(rows.len(), want.len(), "{what}: {:?}", g.kinds());
    for (row, (kind, end, via)) in rows.iter().zip(want) {
        assert_eq!(row.kind, *kind, "{what}");
        near((row.cells["X"] * 100.0, h - row.cells["Y"] * 100.0), *end, what);
        if let Some(via) = via {
            near((row.cells["A"] * 100.0, h - row.cells["B"] * 100.0), *via, what);
        }
    }
}

fn lane(style: &str, w: f64, h: f64) -> Read {
    let read = read_cells(&vtx("l", "1", style, 0.0, 0.0, w, h));
    assert_eq!(warning(&read, "drawio_style_keys_ignored").0, 0, "{style}");
    read
}

#[test]
fn a_lane_with_no_words_has_the_text_cells_of_the_same_lane_with_words() {
    for horizontal in ["", "horizontal=0;"] {
        for start in ["", "startSize=0;", "startSize=30;"] {
            let style = format!("swimlane;{horizontal}{start}");
            let empty = only(&read_cells(&vtx("l", "1", &style, 0.0, 0.0, 200.0, 120.0)));
            let worded = only(&read_cells(&vtx("l", "1", &style, 0.0, 0.0, 200.0, 120.0).replace("value=\"\"", "value=\"T\"")));
            assert!(empty.text.is_none() && worded.text.is_some(), "{style}: only words give text");
            assert_eq!(empty.sheet.cells, worded.sheet.cells, "{style}: the cells of the text block and look");
            assert_eq!(empty.sheet.sections, worded.sheet.sections, "{style}: the rows of the text look");
        }
    }
}

#[test]
fn a_rounded_lane_rounds_only_the_four_corners_of_its_box_by_a_radius_from_its_header() {
    let style =
        "shape=swimlane;rounded=1;startSize=40;arcSize=20;fillColor=#1ba1e2;swimlaneFillColor=#d5e8d4;strokeColor=#000000;strokeWidth=2;html=1;";
    let read = lane(style, 220.0, 200.0);
    let shape = only(&read);
    let s = S(&shape);
    assert!(!s.has("Rounding"), "the corners are rows, not a Rounding");
    let g = s.geo();
    assert_eq!(g.len(), 2, "the header and the whole box: the body colour is lost");
    assert!(!g[0].flag("NoFill") && !g[0].flag("NoLine"));
    assert!(g[1].flag("NoFill") && !g[1].flag("NoLine"));
    assert_eq!(warning(&read, "drawio_swimlane_fill_dropped").0, 1);
    rows_at(
        &g[0],
        200.0,
        &[
            ("MoveTo", (0.0, 40.0), None),
            ("LineTo", (0.0, 24.0), None),
            ("EllipticalArcTo", (24.0, 0.0), Some((7.03, 7.03))),
            ("LineTo", (196.0, 0.0), None),
            ("EllipticalArcTo", (220.0, 24.0), Some((212.97, 7.03))),
            ("LineTo", (220.0, 40.0), None),
            ("LineTo", (0.0, 40.0), None),
        ],
        "the header",
    );
    rows_at(
        &g[1],
        200.0,
        &[
            ("MoveTo", (0.0, 24.0), None),
            ("EllipticalArcTo", (24.0, 0.0), Some((7.03, 7.03))),
            ("LineTo", (196.0, 0.0), None),
            ("EllipticalArcTo", (220.0, 24.0), Some((212.97, 7.03))),
            ("LineTo", (220.0, 176.0), None),
            ("EllipticalArcTo", (196.0, 200.0), Some((212.97, 192.97))),
            ("LineTo", (24.0, 200.0), None),
            ("EllipticalArcTo", (0.0, 176.0), Some((7.03, 192.97))),
            ("LineTo", (0.0, 24.0), None),
        ],
        "the whole box",
    );
}

#[test]
fn a_lanes_corner_and_header_keep_their_measures_when_the_box_changes() {
    let corner = |style: &str, w: f64, h: f64| {
        let read = lane(style, w, h);
        let shape = only(&read);
        let g = S(&shape).geo();
        let rows = g[0].rows();
        assert_eq!(rows[2].kind, "EllipticalArcTo", "{style} {w} by {h}");
        (h - rows[0].cells["Y"] * 100.0, rows[2].cells["X"] * 100.0, rows[2].cells["A"] * 100.0)
    };
    let base = "shape=swimlane;rounded=1;startSize=40;arcSize=20;";
    let (header, radius, via) = corner(base, 440.0, 400.0);
    assert!(
        (header - 40.0).abs() <= 0.01 && (radius - 24.0).abs() <= 0.01 && (via - 7.029437256).abs() <= 0.01,
        "larger box: {header}, {radius}, {via}"
    );
    let (header, radius, _) = corner(base, 220.0, 50.0);
    assert!((header - 40.0).abs() <= 0.01 && (radius - 10.0).abs() <= 0.01, "small height: {header}, {radius}");
    let (header, radius, _) = corner(base, 40.0, 200.0);
    assert!((header - 40.0).abs() <= 0.01 && (radius - 20.0).abs() <= 0.01, "narrow width: {header}, {radius}");
    let (_, radius, via) = corner("shape=swimlane;rounded=1;startSize=40;", 220.0, 200.0);
    assert!((radius - 18.0).abs() <= 0.01 && (via - 5.272077942).abs() <= 0.01, "no arcSize: corners of 18 px: {radius}, via {via}");
    let (_, radius, _) = corner("shape=swimlane;rounded=1;startSize=40;arcSize=50;", 220.0, 200.0);
    assert!((radius - 40.0).abs() <= 0.01, "a corner as large as the header: {radius}");
    let (header, radius, via) = corner("shape=swimlane;rounded=1", 200.0, 100.0);
    assert!(
        (header - 40.0).abs() <= 0.01 && (radius - 18.0).abs() <= 0.01 && (via - 5.272077942).abs() <= 0.01,
        "no startSize and no arcSize: {header}, {radius}, {via}"
    );
    for style in ["shape=swimlane;rounded=1;arcSize=0", "shape=swimlane;rounded=1;startSize=0"] {
        let read = lane(style, 220.0, 200.0);
        let shape = only(&read);
        let g = S(&shape).geo();
        assert!(g.iter().all(|g| g.kinds().iter().all(|kind| kind != "EllipticalArcTo")), "{style} has no arc row");
    }
}

#[test]
fn a_rounded_lane_at_the_left_has_its_header_on_the_left_and_its_corners_by_its_height() {
    let style = "shape=swimlane;rounded=1;startSize=40;horizontal=0;";
    let read = lane(style, 220.0, 200.0);
    let shape = only(&read);
    let s = S(&shape);
    assert!(!s.has("Rounding"));
    let g = s.geo();
    assert_eq!(g.len(), 2);
    rows_at(
        &g[0],
        200.0,
        &[
            ("MoveTo", (40.0, 0.0), None),
            ("LineTo", (18.0, 0.0), None),
            ("EllipticalArcTo", (0.0, 18.0), Some((5.27, 5.27))),
            ("LineTo", (0.0, 182.0), None),
            ("EllipticalArcTo", (18.0, 200.0), Some((5.27, 194.73))),
            ("LineTo", (40.0, 200.0), None),
            ("LineTo", (40.0, 0.0), None),
        ],
        "the header at the left",
    );
    assert_eq!(g[1].kinds().iter().filter(|kind| *kind == "EllipticalArcTo").count(), 4, "the whole box has four corners");
}

#[test]
fn a_lanes_corner_with_absolute_arc_size_is_half_the_arc_size_and_an_ordinary_box_has_ten_px_by_default() {
    let first = |style: &str| {
        let read = lane(&format!("shape=swimlane;rounded=1;startSize=40;{style}"), 220.0, 200.0);
        let shape = only(&read);
        let g = S(&shape).geo();
        let row = &g[0].rows()[2];
        assert_eq!(row.kind, "EllipticalArcTo");
        (row.cells["X"] * 100.0, row.cells["A"] * 100.0)
    };
    let (end, via) = first("absoluteArcSize=1;arcSize=10;");
    assert!((end - 5.0).abs() <= 0.01 && (via - 1.464466095).abs() <= 0.01, "5 px: {end}, {via}");
    let (end, _) = first("absoluteArcSize=1;");
    assert!((end - 10.0).abs() <= 0.01, "10 px by default: {end}");
    let (end, _) = first("absoluteArcSize=1;arcSize=200;");
    assert!((end - 40.0).abs() <= 0.01, "held to the header: {end}");
    let read = read_cells(&vtx("2", "1", "rounded=1;absoluteArcSize=1", 0.0, 0.0, 220.0, 200.0));
    let shape = only(&read);
    close(S(&shape).n("Rounding"), 0.1, "a box's default with absoluteArcSize is 10 px");
}

#[test]
fn a_rounded_lane_with_a_filled_body_has_three_sections_and_its_header_and_body_end_straight_at_the_divider() {
    let style = "shape=swimlane;rounded=1;startSize=30;arcSize=30;fillColor=#dae8fc;swimlaneFillColor=#dae8fc;";
    let read = lane(style, 200.0, 150.0);
    let shape = only(&read);
    let s = S(&shape);
    assert!(!s.has("Rounding"));
    assert_eq!(warning(&read, "drawio_swimlane_fill_dropped").0, 0);
    let g = s.geo();
    assert_eq!(g.len(), 3, "the header, the whole box and the body");
    assert!(!g[0].flag("NoFill") && !g[0].flag("NoLine"));
    assert!(g[1].flag("NoFill") && !g[1].flag("NoLine"));
    assert!(!g[2].flag("NoFill") && g[2].flag("NoLine"));
    rows_at(
        &g[0],
        150.0,
        &[
            ("MoveTo", (0.0, 30.0), None),
            ("LineTo", (0.0, 27.0), None),
            ("EllipticalArcTo", (27.0, 0.0), Some((7.91, 7.91))),
            ("LineTo", (173.0, 0.0), None),
            ("EllipticalArcTo", (200.0, 27.0), Some((192.09, 7.91))),
            ("LineTo", (200.0, 30.0), None),
            ("LineTo", (0.0, 30.0), None),
        ],
        "the header",
    );
    rows_at(
        &g[1],
        150.0,
        &[
            ("MoveTo", (0.0, 27.0), None),
            ("EllipticalArcTo", (27.0, 0.0), Some((7.91, 7.91))),
            ("LineTo", (173.0, 0.0), None),
            ("EllipticalArcTo", (200.0, 27.0), Some((192.09, 7.91))),
            ("LineTo", (200.0, 123.0), None),
            ("EllipticalArcTo", (173.0, 150.0), Some((192.09, 142.09))),
            ("LineTo", (27.0, 150.0), None),
            ("EllipticalArcTo", (0.0, 123.0), Some((7.91, 142.09))),
            ("LineTo", (0.0, 27.0), None),
        ],
        "the whole box",
    );
    rows_at(
        &g[2],
        150.0,
        &[
            ("MoveTo", (0.0, 30.0), None),
            ("LineTo", (200.0, 30.0), None),
            ("LineTo", (200.0, 123.0), None),
            ("EllipticalArcTo", (173.0, 150.0), Some((192.09, 142.09))),
            ("LineTo", (27.0, 150.0), None),
            ("EllipticalArcTo", (0.0, 123.0), Some((7.91, 142.09))),
            ("LineTo", (0.0, 30.0), None),
        ],
        "the body",
    );
}

fn share_at(r: f64, v: f64) -> f64 {
    let s = (v / r).clamp(0.0, 2.0);
    1.0 - (s * (2.0 - s)).max(0.0).sqrt()
}

#[test]
fn a_lane_with_corners_larger_than_its_header_cuts_its_rows_at_the_header() {
    let style = "shape=swimlane;rounded=1;swimlaneCorners=1;absoluteArcSize=1;arcSize=60;startSize=20;fillColor=#dae8fc;swimlaneFillColor=#dae8fc;";
    let read = lane(style, 200.0, 150.0);
    let shape = only(&read);
    let g = S(&shape).geo();
    assert_eq!(g.len(), 3, "the header, the whole box and the body");
    assert!(!g[0].flag("NoFill") && !g[0].flag("NoLine"));
    assert!(g[1].flag("NoFill") && !g[1].flag("NoLine"));
    assert!(!g[2].flag("NoFill") && g[2].flag("NoLine"));
    let (r, n, b, l) = (30.0_f64, 20.0_f64, 200.0_f64, 150.0_f64);
    let (k1, k2, k3) = (share_at(r, n), share_at(r, n / 2.0), share_at(r, (n + r) / 2.0));
    assert!((k1 - 0.05719).abs() < 0.00001 && (k2 - 0.25464).abs() < 0.00001 && (k3 - 0.01399).abs() < 0.00001, "{k1} {k2} {k3}");
    let q = r * (1.0 - 0.5_f64.sqrt());
    rows_at(
        &g[0],
        l,
        &[
            ("MoveTo", (k1 * r, n), None),
            ("EllipticalArcTo", (r, 0.0), Some((k2 * r, n / 2.0))),
            ("LineTo", (b - r, 0.0), None),
            ("EllipticalArcTo", (b - k1 * r, n), Some((b - k2 * r, n / 2.0))),
            ("LineTo", (k1 * r, n), None),
        ],
        "the header",
    );
    rows_at(
        &g[1],
        l,
        &[
            ("MoveTo", (0.0, r), None),
            ("EllipticalArcTo", (r, 0.0), Some((q, q))),
            ("LineTo", (b - r, 0.0), None),
            ("EllipticalArcTo", (b, r), Some((b - q, q))),
            ("LineTo", (b, l - r), None),
            ("EllipticalArcTo", (b - r, l), Some((b - q, l - q))),
            ("LineTo", (r, l), None),
            ("EllipticalArcTo", (0.0, l - r), Some((q, l - q))),
            ("LineTo", (0.0, r), None),
        ],
        "the whole box",
    );
    rows_at(
        &g[2],
        l,
        &[
            ("MoveTo", (k1 * r, n), None),
            ("LineTo", (b - k1 * r, n), None),
            ("EllipticalArcTo", (b, r), Some((b - k3 * r, (n + r) / 2.0))),
            ("LineTo", (b, l - r), None),
            ("EllipticalArcTo", (b - r, l), Some((b - q, l - q))),
            ("LineTo", (r, l), None),
            ("EllipticalArcTo", (0.0, l - r), Some((q, l - q))),
            ("LineTo", (0.0, r), None),
            ("EllipticalArcTo", (k1 * r, n), Some((k3 * r, (n + r) / 2.0))),
        ],
        "the body",
    );
}

#[test]
fn a_lane_with_no_title_and_round_corners_has_a_line_at_its_corners() {
    let zero = "shape=swimlane;rounded=1;swimlaneCorners=1;startSize=0;fillColor=#dae8fc;swimlaneFillColor=#dae8fc;";
    let read = lane(zero, 200.0, 200.0);
    let shape = only(&read);
    let g = S(&shape).geo();
    assert_eq!(g.len(), 3, "the header's line, the whole box and the body");
    let (r, b, l) = (9.0_f64, 200.0_f64, 200.0_f64);
    let k3 = share_at(r, r / 2.0);
    let q = r * (1.0 - 0.5_f64.sqrt());
    rows_at(&g[0], l, &[("MoveTo", (r, 0.0), None), ("LineTo", (b - r, 0.0), None)], "the header with no title");
    rows_at(
        &g[2],
        l,
        &[
            ("MoveTo", (r, 0.0), None),
            ("LineTo", (b - r, 0.0), None),
            ("EllipticalArcTo", (b, r), Some((b - k3 * r, r / 2.0))),
            ("LineTo", (b, l - r), None),
            ("EllipticalArcTo", (b - r, l), Some((b - q, l - q))),
            ("LineTo", (r, l), None),
            ("EllipticalArcTo", (0.0, l - r), Some((q, l - q))),
            ("LineTo", (0.0, r), None),
            ("EllipticalArcTo", (r, 0.0), Some((k3 * r, r / 2.0))),
        ],
        "the body with no title",
    );
}

#[test]
fn a_lane_with_a_title_of_24_px_and_arc_size_40_has_corners_of_28_8_px() {
    for horizontal in [false, true] {
        let style = format!(
            "shape=swimlane;rounded=1;swimlaneCorners=1;startSize=24;arcSize=40;{}fillColor=#dae8fc;swimlaneFillColor=#dae8fc;",
            if horizontal { "horizontal=0;" } else { "" }
        );
        let (w, h) = (200.0_f64, 150.0_f64);
        let read = lane(&style, w, h);
        let shape = only(&read);
        let g = S(&shape).geo();
        let n = 24.0_f64;
        let arc = 40.0_f64;
        let m = 20.0_f64.min(w / 3.0).min(h / 3.0);
        let (b, l) = if horizontal { (h, w) } else { (w, h) };
        let r = (0.03 * arc * n.max(m)).min(l - n).min(l / 2.0).min(b / 2.0);
        assert!((r - 28.8).abs() < 1e-9, "{style}: {r}");
        let (k1, k2, k3) = (share_at(r, n), share_at(r, n / 2.0), share_at(r, (n + r) / 2.0));
        let q = r * (1.0 - 0.5_f64.sqrt());
        let at = |u: f64, v: f64| if horizontal { (v, u) } else { (u, v) };
        let rows = |points: &[PointRow]| -> Vec<OutlineRow<'static>> {
            points.iter().map(|&(kind, u, v, via)| (kind, at(u, v), via.map(|(a, bb)| at(a, bb)))).collect()
        };
        let header = rows(&[
            ("MoveTo", k1 * r, n, None),
            ("EllipticalArcTo", r, 0.0, Some((k2 * r, n / 2.0))),
            ("LineTo", b - r, 0.0, None),
            ("EllipticalArcTo", b - k1 * r, n, Some((b - k2 * r, n / 2.0))),
            ("LineTo", k1 * r, n, None),
        ]);
        rows_at(&g[0], h, &header, "the header");
        let whole = rows(&[
            ("MoveTo", 0.0, r, None),
            ("EllipticalArcTo", r, 0.0, Some((q, q))),
            ("LineTo", b - r, 0.0, None),
            ("EllipticalArcTo", b, r, Some((b - q, q))),
            ("LineTo", b, l - r, None),
            ("EllipticalArcTo", b - r, l, Some((b - q, l - q))),
            ("LineTo", r, l, None),
            ("EllipticalArcTo", 0.0, l - r, Some((q, l - q))),
            ("LineTo", 0.0, r, None),
        ]);
        rows_at(&g[1], h, &whole, "the whole box");
        let body = rows(&[
            ("MoveTo", k1 * r, n, None),
            ("LineTo", b - k1 * r, n, None),
            ("EllipticalArcTo", b, r, Some((b - k3 * r, (n + r) / 2.0))),
            ("LineTo", b, l - r, None),
            ("EllipticalArcTo", b - r, l, Some((b - q, l - q))),
            ("LineTo", r, l, None),
            ("EllipticalArcTo", 0.0, l - r, Some((q, l - q))),
            ("LineTo", 0.0, r, None),
            ("EllipticalArcTo", k1 * r, n, Some((k3 * r, (n + r) / 2.0))),
        ]);
        rows_at(&g[2], h, &body, "the body");
    }
}

#[test]
fn a_lane_with_a_title_of_24_px_and_arc_size_40_has_corners_by_its_share_with_no_title() {
    let style = "shape=swimlane;rounded=1;swimlaneCorners=1;startSize=0;arcSize=40;fillColor=#dae8fc;swimlaneFillColor=#dae8fc;";
    let read = lane(style, 200.0, 200.0);
    let shape = only(&read);
    let g = S(&shape).geo();
    let (b, l, r) = (200.0_f64, 200.0_f64, 24.0_f64);
    let k3 = share_at(r, r / 2.0);
    let q = r * (1.0 - 0.5_f64.sqrt());
    rows_at(&g[0], l, &[("MoveTo", (r, 0.0), None), ("LineTo", (b - r, 0.0), None)], "the header with no title");
    rows_at(
        &g[2],
        l,
        &[
            ("MoveTo", (r, 0.0), None),
            ("LineTo", (b - r, 0.0), None),
            ("EllipticalArcTo", (b, r), Some((b - k3 * r, r / 2.0))),
            ("LineTo", (b, l - r), None),
            ("EllipticalArcTo", (b - r, l), Some((b - q, l - q))),
            ("LineTo", (r, l), None),
            ("EllipticalArcTo", (0.0, l - r), Some((q, l - q))),
            ("LineTo", (0.0, r), None),
            ("EllipticalArcTo", (r, 0.0), Some((k3 * r, r / 2.0))),
        ],
        "the body with no title",
    );
}

#[test]
fn a_table_ignores_swimlane_corners_and_counts_it() {
    let style = "shape=table;rounded=1;startSize=30;fillColor=none;swimlaneCorners=1;absoluteArcSize=1;arcSize=100;";
    let read = read_cells(&vtx("t", "1", style, 0.0, 0.0, 180.0, 150.0));
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (1, vec!["swimlaneCorners 1".to_owned()]));
    let shape = only(&read);
    close(S(&shape).n("Rounding"), 0.3, style);
}

#[test]
fn a_table_with_a_title_takes_the_lanes_radius_as_its_rounding_and_no_arc_row() {
    let check = |style: &str, value: f64, formula: &str| {
        let read = read_cells(&vtx("t", "1", style, 0.0, 0.0, 180.0, 150.0));
        let shape = only(&read);
        let s = S(&shape);
        close(s.n("Rounding"), value, style);
        assert_eq!(s.f("Rounding").as_deref(), Some(formula), "{style}");
        assert!(s.geo().iter().all(|g| g.kinds().iter().all(|kind| kind != "EllipticalArcTo")), "{style} has no arc row");
    };
    check("shape=table;rounded=1;startSize=30;fillColor=none;", 0.135, "MIN(0.135,MAX(Height-0.3,0),Width*0.5)");
    check("shape=table;rounded=1;startSize=0;", 0.225, "MIN(Width,Height)*0.15");
    check("shape=table;rounded=1;startSize=30;fillColor=none;arcSize=50;", 0.3, "MIN(0.3,MAX(Height-0.3,0),Width*0.5)");
    check(
        "shape=table;rounded=1;startSize=30;fillColor=none;swimlaneCorners=1;absoluteArcSize=1;arcSize=100;",
        0.3,
        "MIN(0.3,MAX(Height-0.3,0),Width*0.5)",
    );
}
