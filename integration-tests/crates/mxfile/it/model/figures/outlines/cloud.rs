//! The outline of a `cloud`: its curves as draw.io draws them, turned with the shape.

use crate::model::mapping_vectors::shapes_model::{G, S, only, read_cells, same_points, vtx, warning};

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

/// A cubic curve: its first control point, its second and its end, as shares of the box in draw.io's frame (y down).
type Curve = ((f64, f64), (f64, f64), (f64, f64));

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
