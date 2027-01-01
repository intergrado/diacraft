//! Which part of a lane or a table with a title is filled: the title by `fillColor`, the body by `swimlaneFillColor` (vector).

use diacraft_mxfile::Read;

use crate::model::figures::lanes::rows_at;
use crate::model::mapping_vectors::shapes_model::{G, S, only, read_cells, vtx, warning};

const LOST: &str = "drawio_swimlane_fill_dropped";
const LANE: &str = "swimlane;";
const TABLE: &str = "shape=table;childLayout=tableLayout;";

/// The keys, then whether the title and the body are filled, the colour of the fill and the count of body colours lost.
const CASES: [(&str, bool, bool, Option<&str>, u64); 8] = [
    ("fillColor=#aaccff;", true, false, Some("#AACCFF"), 0),
    ("fillColor=#aaccff;swimlaneFillColor=#aaccff;", true, true, Some("#AACCFF"), 0),
    ("fillColor=none;swimlaneFillColor=#ffcc88;", false, true, Some("#FFCC88"), 0),
    ("fillColor=#aaccff;swimlaneFillColor=#ffcc88;", true, false, Some("#AACCFF"), 1),
    ("fillColor=none;", false, false, None, 0),
    ("", true, false, Some("#FFFFFF"), 0),
    ("fillColor=#aaccff;swimlaneFillColor=default;", true, false, Some("#AACCFF"), 1),
    ("swimlaneFillColor=default;", true, true, Some("#FFFFFF"), 0),
];

fn read(style: &str) -> Read {
    read_cells(&vtx("t", "1", style, 0.0, 0.0, 90.0, 80.0))
}

/// Whether the point (`x`, `y`), px from the top left, is in the box of the points of `section`.
fn inside(section: &G, x: f64, y: f64) -> bool {
    let points: Vec<(f64, f64)> = section.draw().iter().map(|(u, v)| (u * 90.0, v * 80.0)).collect();
    let low = |pick: fn(&(f64, f64)) -> f64| points.iter().map(pick).fold(f64::MAX, f64::min);
    let high = |pick: fn(&(f64, f64)) -> f64| points.iter().map(pick).fold(f64::MIN, f64::max);
    (low(|p| p.0)..=high(|p| p.0)).contains(&x) && (low(|p| p.1)..=high(|p| p.1)).contains(&y)
}

/// Whether the point is painted: the shape has a fill, and an odd number of the sections that fill hold it.
fn painted(shape: &S, (x, y): (f64, f64)) -> bool {
    shape.n("FillPattern") != 0.0 && shape.geo().iter().filter(|g| !g.flag("NoFill") && inside(g, x, y)).count() % 2 == 1
}

fn check(style: &str, at: [(f64, f64); 2], (title, body, fill, lost): (bool, bool, Option<&str>, u64)) {
    let read = read(style);
    let shape = only(&read);
    let s = S(&shape);
    assert_eq!((painted(&s, at[0]), painted(&s, at[1])), (title, body), "{style}: title and body");
    if let Some(fill) = fill {
        assert_eq!(s.t("FillForegnd").as_deref(), Some(fill), "{style}");
    }
    assert_eq!(warning(&read, LOST).0, lost, "{style}");
}

#[test]
fn v152_a_title_is_filled_by_fill_colour_and_the_body_below_by_the_body_colour() {
    for (kind, keys, at) in [
        (LANE, "", [(45.0, 10.0), (45.0, 60.0)]),
        (TABLE, "", [(45.0, 10.0), (45.0, 60.0)]),
        (LANE, "horizontal=0;", [(10.0, 40.0), (60.0, 40.0)]),
        (TABLE, "horizontal=0;", [(10.0, 40.0), (60.0, 40.0)]),
        (LANE, "swimlaneHead=0;", [(45.0, 10.0), (45.0, 60.0)]),
        (TABLE, "rounded=1;", [(45.0, 10.0), (45.0, 60.0)]),
        (LANE, "rounded=1;", [(45.0, 10.0), (45.0, 60.0)]),
    ] {
        for (colours, title, body, fill, lost) in CASES {
            check(&format!("{kind}startSize=30;{keys}{colours}"), at, (title, body, fill, lost));
        }
    }
}

#[test]
fn v152_the_body_of_a_title_with_no_fill_has_no_gradient() {
    let read = read("swimlane;startSize=30;fillColor=none;swimlaneFillColor=#ffcc88;gradientColor=#ff0000;");
    let shape = only(&read);
    assert_eq!(S(&shape).t("FillForegnd").as_deref(), Some("#FFCC88"), "the body has its colour");
    assert_ne!(S(&shape).o("FillGradientEnabled"), Some(1.0));
}

#[test]
fn v152_a_lane_with_no_title_is_all_body_and_a_table_with_none_is_filled_whole() {
    let middle = [(45.0, 40.0), (45.0, 40.0)];
    let lane: [(bool, Option<&str>); 8] = [
        (false, None),
        (true, Some("#AACCFF")),
        (true, Some("#FFCC88")),
        (true, Some("#FFCC88")),
        (false, None),
        (false, None),
        (true, Some("#FFFFFF")),
        (true, Some("#FFFFFF")),
    ];
    for ((colours, ..), (filled, fill)) in CASES.iter().zip(lane) {
        check(&format!("{LANE}startSize=0;{colours}"), middle, (filled, filled, fill, 0));
    }
    let table: [(bool, Option<&str>); 4] = [(true, Some("#AACCFF")), (true, Some("#AACCFF")), (false, None), (true, Some("#AACCFF"))];
    for ((colours, ..), (filled, fill)) in CASES.iter().zip(table) {
        check(&format!("{TABLE}startSize=0;{colours}"), middle, (filled, filled, fill, 0));
    }
}

#[test]
fn v152_a_title_as_tall_as_the_box_leaves_no_body_and_loses_no_colour() {
    let middle = [(45.0, 40.0), (45.0, 40.0)];
    for kind in [LANE, TABLE] {
        for (colours, ..) in [CASES[0], CASES[3]] {
            check(&format!("{kind}startSize=90;{colours}"), middle, (true, true, Some("#AACCFF"), 0));
        }
    }
}

#[test]
fn v149_a_rounded_table_with_one_part_filled_has_the_title_and_the_box_with_their_arcs() {
    let read = read_cells(&vtx("t", "1", "shape=table;rounded=1;startSize=30;fillColor=#dae8fc;", 0.0, 0.0, 180.0, 150.0));
    let shape = only(&read);
    let s = S(&shape);
    assert!(!s.has("Rounding"));
    let g = s.geo();
    assert_eq!(g.len(), 3, "the title, the box and the line of the title");
    assert!(!g[0].flag("NoFill") && g[0].flag("NoLine"), "the title is filled with no line");
    assert!(g[1].flag("NoFill") && !g[1].flag("NoLine"), "the box is a line with no fill");
    assert!(g[2].flag("NoFill") && !g[2].flag("NoLine"));
    rows_at(
        &g[0],
        150.0,
        &[
            ("MoveTo", (0.0, 30.0), None),
            ("LineTo", (0.0, 13.5), None),
            ("EllipticalArcTo", (13.5, 0.0), Some((3.95, 3.95))),
            ("LineTo", (166.5, 0.0), None),
            ("EllipticalArcTo", (180.0, 13.5), Some((176.05, 3.95))),
            ("LineTo", (180.0, 30.0), None),
            ("LineTo", (0.0, 30.0), None),
        ],
        "the title",
    );
    assert_eq!(g[1].rows().len(), 9, "four corners: {:?}", g[1].kinds());
    let filled_both =
        read_cells(&vtx("t", "1", "shape=table;rounded=1;startSize=30;fillColor=#dae8fc;swimlaneFillColor=#dae8fc;", 0.0, 0.0, 180.0, 150.0));
    let both = only(&filled_both);
    assert_eq!(S(&both).f("Rounding").as_deref(), Some("MIN(0.135,MAX(Height-0.3,0),Width*0.5)"));
}
