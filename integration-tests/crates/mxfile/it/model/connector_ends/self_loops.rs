//! A connector from a shape to itself, read from draw.io files: a loop out of the shape's right side, but no line where draw.io shows none.
//! Every place is the file's own, in px with y down.

use diacraft_mxfile::Read;

use crate::model::edge_vectors::{edge, glue_of, only_connector, route, way};
use crate::model::mapping_vectors::shapes_model::{read_cells, vtx};

/// One shape, 100 by 50 at (200, 200), and a connector from it to itself with `style` and `inside`.
fn loop_of(style: &str, inside: &str) -> Read {
    let cells = format!("{}{}", vtx("a", "1", "", 200.0, 200.0, 100.0, 50.0), edge("e", style, "a", "a", inside));
    read_cells(&cells)
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() <= 0.5 && (a.1 - b.1).abs() <= 0.5
}

#[test]
fn a_loop_with_one_fixed_exit_point_and_orthogonal_loop_draws_no_line() {
    for (style, at) in [
        ("edgeStyle=orthogonalEdgeStyle;orthogonalLoop=1;exitX=0.5;exitY=1;", (250.0, 250.0)),
        ("edgeStyle=none;orthogonalLoop=1;exitX=0;exitY=1;exitDx=0;exitDy=-15;exitPerimeter=0;", (200.0, 235.0)),
    ] {
        let read = loop_of(style, "");
        let c = only_connector(&read);
        let path = route(&c);
        assert!(path.len() >= 2 && path.iter().all(|&p| near(p, at)), "{style}: {path:?} is not all at {at:?}");
        assert!(read.report.to_route.is_empty(), "{style}");
        let glue = glue_of(&read, c.id);
        assert_eq!(glue.len(), 2, "{style}: both ends glued");
        assert_eq!((glue[0].2, &glue[0].3, glue[0].4), (glue[1].2, &glue[1].3, glue[1].4), "{style}: both ends at one point");
    }
}

#[test]
fn a_loop_with_both_ends_fixed_at_one_place_draws_no_line() {
    let one_place = "exitX=1;exitY=0.5;exitDx=0;exitDy=0;exitPerimeter=0;entryX=1;entryY=0.5;entryDx=0;entryDy=0;entryPerimeter=0;";
    for keys in [
        "edgeStyle=none;orthogonalLoop=1;",
        "edgeStyle=orthogonalEdgeStyle;orthogonalLoop=1;",
        "edgeStyle=none;",
        "edgeStyle=orthogonalEdgeStyle;",
        "",
    ] {
        let style = format!("{keys}{one_place}");
        let read = loop_of(&style, "");
        let c = only_connector(&read);
        let path = route(&c);
        assert!(path.len() >= 2 && path.iter().all(|&p| near(p, (300.0, 225.0))), "{style}: {path:?} is not all at the point");
        assert!(read.report.to_route.is_empty(), "{style}");
        let glue = glue_of(&read, c.id);
        assert_eq!(glue.len(), 2, "{style}: both ends glued");
    }
}

#[test]
fn a_loop_with_both_ends_fixed_at_two_places_is_a_straight_line() {
    for (style, from, to) in [
        ("exitX=0;exitY=0.5;entryX=1;entryY=0.5;", (200.0, 225.0), (300.0, 225.0)),
        ("edgeStyle=none;orthogonalLoop=1;exitX=0.5;exitY=1;entryX=0;entryY=0.5;", (250.0, 250.0), (200.0, 225.0)),
        ("edgeStyle=orthogonalEdgeStyle;exitX=0.5;exitY=0;entryX=1;entryY=0.5;", (250.0, 200.0), (300.0, 225.0)),
        ("exitX=0.5;exitY=1;exitPerimeter=0;entryX=0.5;entryY=1;entryDy=8;entryPerimeter=0;", (250.0, 250.0), (250.0, 258.0)),
    ] {
        let read = loop_of(style, "");
        let path = route(&only_connector(&read));
        assert!(path.len() == 2 && near(path[0], from) && near(path[1], to), "{style}: {path:?}");
        assert!(read.report.to_route.is_empty(), "{style}");
    }
}

#[test]
fn a_loop_of_any_other_kind_is_still_drawn_out_of_the_right_side() {
    let free = loop_of("edgeStyle=none;curved=1;orthogonalLoop=1;", "");
    // The bends stand 10 px above and below the middle, and the ends on the lines from them to the middle (S-R65 point 5).
    let want = [(300.0, 217.86), (320.0, 215.0), (320.0, 235.0), (300.0, 232.14)];
    let path = route(&only_connector(&free));
    assert!(path.len() == want.len() && path.iter().zip(want).all(|(&p, w)| near(p, w)), "both ends free: {path:?}");
    let waypoints = way(&[(250.0, 300.0), (350.0, 300.0)]);
    for (style, inside) in [
        ("orthogonalLoop=1;exitX=0.5;exitY=1;", waypoints.as_str()),
        ("exitX=0.5;exitY=1;", ""),
        ("exitX=0.5;exitY=1;entryX=0.5;entryY=1;", waypoints.as_str()),
    ] {
        let read = loop_of(style, inside);
        let path = route(&only_connector(&read));
        assert!(path.iter().any(|&p| !near(p, path[0])), "{style}: {path:?} draws a line");
    }
}

/// Whether every leg of `path` is level or upright.
fn right_angled(path: &[(f64, f64)]) -> bool {
    path.windows(2).all(|leg| (leg[0].0 - leg[1].0).abs() <= 0.5 || (leg[0].1 - leg[1].1).abs() <= 0.5)
}

#[test]
fn a_loop_fixed_at_two_places_with_orthogonal_loop_takes_the_route_of_its_style() {
    for keys in ["edgeStyle=orthogonalEdgeStyle;orthogonalLoop=1;", "edgeStyle=orthogonalEdgeStyle;curved=1;orthogonalLoop=1;"] {
        let read = loop_of(&format!("{keys}exitX=0.5;exitY=0;entryX=1;entryY=0.5;"), "");
        let c = only_connector(&read);
        let path = route(&c);
        assert!(near(path[0], (250.0, 200.0)) && near(path[path.len() - 1], (300.0, 225.0)), "{keys}: {path:?}");
        assert!(path.iter().all(|p| p.0 <= 310.5), "{keys}: no loop 20 px past the right side, but the jetty of 10 px: {path:?}");
        assert!(keys.contains("curved") || right_angled(&path), "{keys}: {path:?}");
        assert!(read.report.to_route.is_empty(), "{keys}: the reader draws the route");
        let glue = glue_of(&read, c.id);
        assert!(glue.len() == 2 && glue[0].3 != glue[1].3, "{keys}: two points: {glue:?}");
    }
}

#[test]
fn a_loop_with_the_exit_alone_and_orthogonal_edge_style_routes_to_the_middle_of_the_bottom() {
    for (exit, at) in [("exitX=1;exitY=0.5;", (300.0, 225.0)), ("exitX=0;exitY=0.5;", (200.0, 225.0)), ("exitX=0.5;exitY=0;", (250.0, 200.0))] {
        let read = loop_of(&format!("edgeStyle=orthogonalEdgeStyle;orthogonalLoop=1;{exit}"), "");
        let c = only_connector(&read);
        let path = route(&c);
        assert!(near(path[0], at) && near(path[path.len() - 1], (250.0, 250.0)), "{exit}: {path:?}");
        assert!(
            right_angled(&path) && path.iter().all(|p| p.0 <= 310.5),
            "{exit}: no loop 20 px past the right side, but the jetty of 10 px: {path:?}"
        );
        assert!(read.report.to_route.is_empty(), "{exit}: the reader draws the route");
        let glue = glue_of(&read, c.id);
        assert!(glue.len() == 2 && glue[0].3 != glue[1].3, "{exit}: two points: {glue:?}");
    }
}
