//! The route vectors: the pairs of sides, where the target lies, jetties and near ends, waypoints, the isometric axes, messages
//! and loops. A route is met when its ends and its bends are within half a px of draw.io's.

use super::drawn_routes::{file_route, miss};
use crate::model::edge_vectors::{edge, way};
use crate::model::mapping_vectors::shapes_model::{read_cells, vtx};

const ORTHOGONAL: &str = "edgeStyle=orthogonalEdgeStyle;";

/// What the drawing of one row has besides its shapes: the ends by id (empty for a free one), the style, the free points and the waypoints.
struct Line<'a> {
    ends: [&'a str; 2],
    style: &'a str,
    free: [Option<(f64, f64)>; 2],
    way: &'a [(f64, f64)],
}

/// A box of 100 by 60 px: its id, its style and its place.
type Shape<'a> = (&'a str, &'a str, f64, f64, f64, f64);

fn line<'a>(ends: [&'a str; 2], style: &'a str, way: &'a [(f64, f64)]) -> Line<'a> {
    Line { ends, style, free: [None, None], way }
}

fn boxed(id: &str, x: f64, y: f64) -> Shape<'_> {
    (id, "", x, y, 100.0, 60.0)
}

/// Why the connector of `shapes` and `line` is not where `want` is, or `None`.
fn off(shapes: &[Shape<'_>], line: &Line<'_>, want: &[(f64, f64)]) -> Option<String> {
    let mut cells = vtx("z", "1", "", 0.0, 0.0, 10.0, 10.0);
    for &(id, style, x, y, w, h) in shapes {
        cells.push_str(&vtx(id, "1", style, x, y, w, h));
    }
    let mut inside = String::new();
    if !line.way.is_empty() {
        inside = way(line.way);
    }
    for (point, name) in line.free.into_iter().zip(["sourcePoint", "targetPoint"]) {
        if let Some((x, y)) = point {
            inside.push_str(&format!("<mxPoint x=\"{x}\" y=\"{y}\" as=\"{name}\"/>"));
        }
    }
    let [source, target] = line.ends;
    cells.push_str(&edge("e", line.style, source, target, &inside));
    miss(&file_route(&read_cells(&cells)), want)
}

fn report(failed: &[String]) {
    assert!(failed.is_empty(), "{} rows are off:\n{}", failed.len(), failed.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn v41_each_pair_of_sides_has_its_route() {
    let fixed = |side: &str, end: &str| {
        let (x, y) = match side {
            "left" => ("0", "0.5"),
            "top" => ("0.5", "0"),
            "right" => ("1", "0.5"),
            _ => ("0.5", "1"),
        };
        format!("{end}X={x};{end}Y={y};")
    };
    type Row = (&'static str, &'static str, &'static [(f64, f64)]);
    let rows: [Row; 16] = [
        ("left", "left", &[(300.0, 330.0), (90.0, 330.0), (90.0, 130.0), (100.0, 130.0)]),
        ("left", "top", &[(300.0, 330.0), (250.0, 330.0), (250.0, 90.0), (150.0, 90.0), (150.0, 100.0)]),
        ("left", "right", &[(300.0, 330.0), (250.0, 330.0), (250.0, 130.0), (200.0, 130.0)]),
        ("left", "bottom", &[(300.0, 330.0), (150.0, 330.0), (150.0, 160.0)]),
        ("top", "left", &[(350.0, 300.0), (350.0, 230.0), (90.0, 230.0), (90.0, 130.0), (100.0, 130.0)]),
        ("top", "top", &[(350.0, 300.0), (350.0, 90.0), (150.0, 90.0), (150.0, 100.0)]),
        ("top", "right", &[(350.0, 300.0), (350.0, 130.0), (200.0, 130.0)]),
        ("top", "bottom", &[(350.0, 300.0), (350.0, 230.0), (150.0, 230.0), (150.0, 160.0)]),
        ("right", "left", &[(400.0, 330.0), (410.0, 330.0), (410.0, 230.0), (90.0, 230.0), (90.0, 130.0), (100.0, 130.0)]),
        ("right", "top", &[(400.0, 330.0), (410.0, 330.0), (410.0, 90.0), (150.0, 90.0), (150.0, 100.0)]),
        ("right", "right", &[(400.0, 330.0), (410.0, 330.0), (410.0, 130.0), (200.0, 130.0)]),
        ("right", "bottom", &[(400.0, 330.0), (410.0, 330.0), (410.0, 230.0), (150.0, 230.0), (150.0, 160.0)]),
        ("bottom", "left", &[(350.0, 360.0), (350.0, 370.0), (90.0, 370.0), (90.0, 130.0), (100.0, 130.0)]),
        ("bottom", "top", &[(350.0, 360.0), (350.0, 370.0), (250.0, 370.0), (250.0, 90.0), (150.0, 90.0), (150.0, 100.0)]),
        ("bottom", "right", &[(350.0, 360.0), (350.0, 370.0), (250.0, 370.0), (250.0, 130.0), (200.0, 130.0)]),
        ("bottom", "bottom", &[(350.0, 360.0), (350.0, 370.0), (150.0, 370.0), (150.0, 160.0)]),
    ];
    let shapes = [boxed("a", 300.0, 300.0), boxed("b", 100.0, 100.0)];
    let failed: Vec<String> = rows
        .iter()
        .filter_map(|(from, to, want)| {
            let style = format!("{ORTHOGONAL}{}{}", fixed(from, "exit"), fixed(to, "entry"));
            off(&shapes, &line(["a", "b"], &style, &[]), want).map(|why| format!("{from} {to}{why}"))
        })
        .collect();
    report(&failed);
}

#[test]
fn v42_the_route_turns_by_where_the_target_lies() {
    type Row = ((f64, f64), &'static [(f64, f64)]);
    let rows: [Row; 9] = [
        ((300.0, 300.0), &[(200.0, 130.0), (350.0, 130.0), (350.0, 300.0)]),
        ((100.0, 300.0), &[(150.0, 160.0), (150.0, 300.0)]),
        ((300.0, 100.0), &[(200.0, 130.0), (300.0, 130.0)]),
        ((-100.0, 300.0), &[(100.0, 130.0), (-50.0, 130.0), (-50.0, 300.0)]),
        ((-100.0, 100.0), &[(100.0, 130.0), (0.0, 130.0)]),
        ((300.0, -100.0), &[(200.0, 130.0), (350.0, 130.0), (350.0, -40.0)]),
        ((100.0, -100.0), &[(150.0, 100.0), (150.0, -40.0)]),
        ((150.0, 130.0), &[(150.0, 160.0), (150.0, 170.0), (200.0, 170.0), (200.0, 190.0)]),
        ((220.0, 170.0), &[(200.0, 130.0), (270.0, 130.0), (270.0, 170.0)]),
    ];
    let failed: Vec<String> = rows
        .iter()
        .filter_map(|&((x, y), want)| {
            let shapes = [boxed("a", 100.0, 100.0), boxed("b", x, y)];
            off(&shapes, &line(["a", "b"], ORTHOGONAL, &[]), want).map(|why| format!("b at {x},{y}{why}"))
        })
        .collect();
    report(&failed);
}

#[test]
fn v43_jetties_free_ends_and_near_ends() {
    let shapes = [boxed("a", 100.0, 100.0), boxed("b", 200.0, 300.0)];
    let sides = "exitX=1;exitY=0.5;entryX=1;entryY=0.5;";
    let out: &[(f64, f64)] = &[(200.0, 130.0), (310.0, 130.0), (310.0, 330.0), (300.0, 330.0)];
    let wide: &[(f64, f64)] = &[(200.0, 130.0), (320.0, 130.0), (320.0, 330.0), (300.0, 330.0)];
    let near: &[(f64, f64)] = &[(200.0, 130.0), (300.0, 130.0), (300.0, 330.0)];
    let keyed: [(&str, &[(f64, f64)]); 7] = [
        ("", out),
        ("jettySize=auto;", wide),
        ("jettySize=auto;endSize=12;", &[(200.0, 130.0), (330.0, 130.0), (330.0, 330.0), (300.0, 330.0)]),
        ("jettySize=auto;endArrow=none;", wide),
        ("sourceJettySize=30;targetJettySize=50;", &[(200.0, 130.0), (350.0, 130.0), (350.0, 330.0), (300.0, 330.0)]),
        ("jettySize=0;", near),
        ("jettySize=200;", near),
    ];
    let mut failed: Vec<String> = keyed
        .iter()
        .filter_map(|(keys, want)| {
            let style = format!("{ORTHOGONAL}{sides}{keys}");
            off(&shapes, &line(["a", "b"], &style, &[]), want).map(|why| format!("jetties {keys}{why}"))
        })
        .collect();
    let (a, b) = (boxed("a", 100.0, 100.0), boxed("b", 300.0, 300.0));
    let flat = ("b", "", 300.0, 300.0, 100.0, 0.0);
    let turned = ("a", "rotation=30;", 100.0, 100.0, 100.0, 60.0);
    let free = |ends, one, two| Line { ends, style: ORTHOGONAL, free: [one, two], way: &[] };
    let inside = "edgeStyle=orthogonalEdgeStyle;exitX=0.5;exitY=0.5;exitPerimeter=0;";
    let corner = "edgeStyle=orthogonalEdgeStyle;exitX=1;exitY=1;exitPerimeter=0;";
    type End<'a> = (&'a str, &'a [Shape<'a>], Line<'a>, &'a [(f64, f64)]);
    let ends: [End<'_>; 9] = [
        ("two free", &[], free(["", ""], Some((100.0, 100.0)), Some((300.0, 200.0))), &[(100.0, 100.0), (300.0, 100.0), (300.0, 200.0)]),
        ("two near", &[], free(["", ""], Some((100.0, 100.0)), Some((110.0, 108.0))), &[(100.0, 100.0), (110.0, 100.0), (110.0, 108.0)]),
        ("to a point", &[a], free(["a", ""], None, Some((300.0, 300.0))), &[(200.0, 130.0), (300.0, 130.0), (300.0, 300.0)]),
        ("level point", &[a], free(["a", ""], None, Some((300.0, 130.0))), &[(200.0, 130.0), (300.0, 130.0)]),
        ("from a point", &[a], free(["", "a"], Some((300.0, 300.0)), None), &[(300.0, 300.0), (150.0, 300.0), (150.0, 160.0)]),
        ("inside", &[a, b], line(["a", "b"], inside, &[]), &[(150.0, 130.0), (350.0, 130.0), (350.0, 300.0)]),
        ("corner", &[a, b], line(["a", "b"], corner, &[]), &[(200.0, 160.0), (200.0, 230.0), (350.0, 230.0), (350.0, 300.0)]),
        ("turned", &[turned, b], line(["a", "b"], ORTHOGONAL, &[]), &[(207.74, 130.0), (350.0, 130.0), (350.0, 300.0)]),
        ("flat", &[a, flat], line(["a", "b"], ORTHOGONAL, &[]), &[(200.0, 160.0), (300.0, 300.0)]),
    ];
    failed.extend(ends.iter().filter_map(|(name, shapes, drawn, want)| off(shapes, drawn, want).map(|why| format!("{name}{why}"))));
    report(&failed);
}

#[test]
fn v43_a_route_through_waypoints() {
    let shapes = [boxed("a", 100.0, 100.0), boxed("b", 300.0, 300.0)];
    let sides = "edgeStyle=orthogonalEdgeStyle;exitX=1;exitY=0.5;entryX=0;entryY=0.5;";
    let down = "edgeStyle=orthogonalEdgeStyle;exitX=0.5;exitY=1;entryX=0;entryY=0.5;";
    type Row<'a> = (&'a str, &'a [(f64, f64)], &'a [(f64, f64)]);
    let rows: [Row<'_>; 6] = [
        (sides, &[(250.0, 200.0)], &[(200.0, 130.0), (200.0, 200.0), (250.0, 200.0), (250.0, 330.0), (300.0, 330.0)]),
        (down, &[(250.0, 200.0)], &[(150.0, 160.0), (150.0, 200.0), (250.0, 200.0), (250.0, 330.0), (300.0, 330.0)]),
        (sides, &[(250.0, 130.6)], &[(200.0, 130.0), (250.0, 130.0), (250.0, 330.0), (300.0, 330.0)]),
        (ORTHOGONAL, &[(250.0, 200.0)], &[(150.0, 160.0), (150.0, 200.0), (250.0, 200.0), (250.0, 330.0), (300.0, 330.0)]),
        (ORTHOGONAL, &[(150.0, 200.0), (350.0, 240.0)], &[(150.0, 160.0), (150.0, 200.0), (350.0, 200.0), (350.0, 300.0)]),
        (sides, &[(200.0, 130.0), (250.0, 200.0)], &[(200.0, 130.0), (250.0, 130.0), (250.0, 330.0), (300.0, 330.0)]),
    ];
    let failed: Vec<String> = rows
        .iter()
        .enumerate()
        .filter_map(|(row, &(style, through, want))| off(&shapes, &line(["a", "b"], style, through), want).map(|why| format!("row {row}{why}")))
        .collect();
    report(&failed);
}

#[test]
fn v44_an_isometric_connector_runs_along_the_two_axes() {
    let shapes = [boxed("a", 100.0, 100.0), boxed("b", 300.0, 300.0)];
    let plain = "edgeStyle=isometricEdgeStyle;";
    let upright = "edgeStyle=isometricEdgeStyle;elbow=vertical;";
    let sides = "edgeStyle=isometricEdgeStyle;exitX=1;exitY=0.5;entryX=0;entryY=0.5;";
    let both = "edgeStyle=isometricEdgeStyle;elbow=vertical;exitX=1;exitY=0.5;entryX=0;entryY=0.5;";
    type Row<'a> = (&'a str, &'a [(f64, f64)], &'a [(f64, f64)]);
    let rows: [Row<'_>; 5] = [
        (plain, &[], &[(100.0, 158.87), (113.4, 151.13), (250.0, 230.0), (386.6, 308.87), (400.0, 301.13)]),
        (upright, &[], &[(200.0, 158.87), (286.6, 208.87), (250.0, 230.0), (213.4, 251.13), (300.0, 301.13)]),
        (plain, &[(250.0, 120.0)], &[(200.0, 101.13), (208.66, 96.13), (250.0, 120.0), (481.87, 253.87), (400.0, 301.13)]),
        (sides, &[], &[(200.0, 130.0), (138.4, 165.57), (250.0, 230.0), (361.6, 294.43), (300.0, 330.0)]),
        (both, &[(250.0, 120.0), (400.0, 10.0)], &[(200.0, 130.0), (216.34, 139.43), (250.0, 120.0), (93.13, 210.57), (300.0, 330.0)]),
    ];
    let failed: Vec<String> = rows
        .iter()
        .enumerate()
        .filter_map(|(row, &(style, through, want))| off(&shapes, &line(["a", "b"], style, through), want).map(|why| format!("row {row}{why}")))
        .collect();
    report(&failed);
}

#[test]
fn v44_a_message_is_level_and_a_shapes_message_to_itself_is_a_loop() {
    let bar = "perimeter=orthogonalPerimeter;";
    let life = "shape=umlLifeline;perimeter=lifelinePerimeter;size=40;";
    let bars = [("a", bar, 100.0, 100.0, 10.0, 80.0), ("b", bar, 300.0, 120.0, 10.0, 100.0)];
    let low = [("a", bar, 100.0, 100.0, 10.0, 80.0), ("b", bar, 300.0, 220.0, 10.0, 100.0)];
    let lives = [("a", life, 100.0, 100.0, 100.0, 300.0), ("b", life, 300.0, 100.0, 100.0, 300.0)];
    let message = "edgeStyle=sequenceEdgeStyle;";
    let into = "edgeStyle=sequenceEdgeStyle;entryX=0;entryY=0.5;";
    type Row<'a> = (&'a str, &'a [Shape<'a>], [&'a str; 2], &'a str, &'a [(f64, f64)], &'a [(f64, f64)]);
    let rows: [Row<'_>; 8] = [
        ("level", &bars, ["a", "b"], message, &[], &[(110.0, 155.0), (205.0, 155.0), (300.0, 155.0)]),
        ("waypoint", &bars, ["a", "b"], message, &[(200.0, 130.0)], &[(110.0, 130.0), (205.0, 130.0), (300.0, 130.0)]),
        ("below", &bars, ["a", "b"], message, &[(200.0, 400.0)], &[(110.0, 180.0), (205.0, 180.0), (300.0, 180.0)]),
        ("into", &bars, ["a", "b"], into, &[], &[(110.0, 170.0), (205.0, 170.0), (300.0, 170.0)]),
        ("no range", &low, ["a", "b"], message, &[], &[(110.0, 180.0), (300.0, 220.0)]),
        ("lifelines", &lives, ["a", "b"], message, &[(250.0, 180.0)], &[(149.5, 180.0), (250.0, 180.0), (349.5, 180.0)]),
        ("itself", &bars, ["a", "a"], message, &[], &[(110.0, 130.0), (130.0, 130.0), (130.0, 150.0), (110.0, 150.0)]),
        ("itself by a point", &bars, ["a", "a"], message, &[(160.0, 110.0)], &[(110.0, 110.0), (160.0, 110.0), (160.0, 170.0), (110.0, 170.0)]),
    ];
    let failed: Vec<String> = rows
        .iter()
        .filter_map(|&(name, shapes, ends, style, through, want)| off(shapes, &line(ends, style, through), want).map(|why| format!("{name}{why}")))
        .collect();
    report(&failed);
}

#[test]
fn v45_loops() {
    let plain = [boxed("a", 100.0, 100.0)];
    let round = [("a", "ellipse;", 100.0, 100.0, 100.0, 60.0)];
    let fixed = "orthogonalLoop=1;edgeStyle=orthogonalEdgeStyle;";
    let exit = format!("{fixed}exitX=1;exitY=0.5;");
    let entry = format!("{fixed}entryX=0;entryY=0.5;");
    let both = format!("{fixed}exitX=0.5;exitY=0;entryX=1;entryY=0.5;");
    type Row<'a> = (&'a str, &'a [Shape<'a>], &'a str, &'a [(f64, f64)], &'a [(f64, f64)]);
    let rows: [Row<'_>; 12] = [
        ("none", &plain, "", &[], &[(200.0, 122.86), (220.0, 120.0), (220.0, 140.0), (200.0, 137.14)]),
        ("orthogonal", &plain, ORTHOGONAL, &[], &[(200.0, 120.0), (220.0, 120.0), (220.0, 140.0), (200.0, 140.0)]),
        ("segment", &plain, "edgeStyle=orthogonalEdgeStyle;segment=20;", &[], &[(200.0, 110.0), (240.0, 110.0), (240.0, 150.0), (200.0, 150.0)]),
        ("ellipse", &round, ORTHOGONAL, &[], &[(197.14, 120.0), (220.0, 120.0), (220.0, 140.0), (197.14, 140.0)]),
        ("right of it", &plain, ORTHOGONAL, &[(260.0, 100.0)], &[(200.0, 100.0), (260.0, 100.0), (260.0, 160.0), (200.0, 160.0)]),
        ("above it", &plain, ORTHOGONAL, &[(150.0, 40.0)], &[(140.0, 100.0), (140.0, 40.0), (160.0, 40.0), (160.0, 100.0)]),
        ("in it", &plain, ORTHOGONAL, &[(150.0, 130.0)], &[(200.0, 120.0), (220.0, 120.0), (220.0, 140.0), (200.0, 140.0)]),
        (
            "one fixed",
            &plain,
            "edgeStyle=orthogonalEdgeStyle;exitX=0;exitY=0.5;",
            &[],
            &[(100.0, 130.0), (220.0, 120.0), (220.0, 140.0), (200.0, 140.0)],
        ),
        ("north", &plain, "edgeStyle=orthogonalEdgeStyle;direction=north;", &[], &[(140.0, 100.0), (140.0, 80.0), (160.0, 80.0), (160.0, 100.0)]),
        ("own exit", &plain, &exit, &[], &[(200.0, 130.0), (210.0, 130.0), (210.0, 170.0), (150.0, 170.0), (150.0, 160.0)]),
        (
            "own entry",
            &plain,
            &entry,
            &[],
            &[(150.0, 100.0), (150.0, 90.0), (210.0, 90.0), (210.0, 170.0), (90.0, 170.0), (90.0, 130.0), (100.0, 130.0)],
        ),
        ("own both", &plain, &both, &[], &[(150.0, 100.0), (150.0, 90.0), (210.0, 90.0), (210.0, 130.0), (200.0, 130.0)]),
    ];
    let failed: Vec<String> = rows
        .iter()
        .filter_map(|&(name, shapes, style, through, want)| off(shapes, &line(["a", "a"], style, through), want).map(|why| format!("{name}{why}")))
        .collect();
    report(&failed);
}
