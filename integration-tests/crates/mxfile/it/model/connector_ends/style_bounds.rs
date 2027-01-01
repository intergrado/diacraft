//! The largest numbers a style can give a connector's ends and route: every number of the connector stays finite, and a route that leaves the pixels is not drawn (S-R5 and S-R63 of

use std::sync::Arc;

use diacraft_doc::Shape;
use diacraft_mxfile::Read;

use crate::model::edge_vectors::{at_px, begin, edge, end, only_connector, route};
use crate::model::mapping_vectors::shapes_model::{S, read_cells, top, vtx};

const STYLES: [&str; 3] = ["", "edgeStyle=orthogonalEdgeStyle;", "edgeStyle=entityRelationEdgeStyle;"];

/// A connector of `keys` from `a`, 100 by 60 px at (100, 100), to `b`, as large at (300, 300), both with the style `own`.
fn drawn(own: &str, keys: &str) -> Read {
    let cells = format!(
        "{}{}{}",
        vtx("a", "1", own, 100.0, 100.0, 100.0, 60.0),
        vtx("b", "1", own, 300.0, 300.0, 100.0, 60.0),
        edge("e", keys, "a", "b", "")
    );
    read_cells(&cells)
}

/// Every point of the connector's route and its two ends, in page px.
fn points(connector: &Shape) -> Vec<(f64, f64)> {
    let mut points = route(connector);
    points.extend([begin(connector), end(connector)]);
    points
}

fn connector(own: &str, keys: &str) -> Arc<Shape> {
    only_connector(&drawn(own, keys))
}

fn report(failed: &[String]) {
    assert!(failed.is_empty(), "{} rows are off:\n{}", failed.len(), failed.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn a_spacing_past_the_largest_number_of_a_style_is_no_value() {
    let past = [
        ("", "perimeterSpacing=1e308;"),
        ("", "perimeterSpacing=-1e308;"),
        ("", "sourcePerimeterSpacing=1e308;targetPerimeterSpacing=-1e308;"),
        ("perimeterSpacing=1e308;", ""),
    ];
    let mut failed = Vec::new();
    for style in STYLES {
        let without = points(&connector("", style));
        for (own, spacing) in past {
            let with = points(&connector(own, &format!("{style}{spacing}")));
            if with != without {
                failed.push(format!("{own} {style}{spacing}: {with:?} is not {without:?}"));
            }
        }
    }
    report(&failed);
}

#[test]
fn the_largest_spacing_keeps_every_number_finite_and_puts_the_straight_ends_far_out() {
    let largest = [
        ("", "perimeterSpacing=10000000;"),
        ("", "perimeterSpacing=10000000;sourcePerimeterSpacing=10000000;targetPerimeterSpacing=10000000;"),
        ("perimeterSpacing=10000000;", "perimeterSpacing=10000000;"),
    ];
    let mut failed = Vec::new();
    for (own, spacing) in largest {
        for style in STYLES {
            let read = drawn(own, &format!("{style}{spacing}"));
            let found = only_connector(&read);
            // The page grows to hold what is far out, so each end is measured from the middle of its own shape and not from the page's corner.
            let middles: Vec<(f64, f64)> =
                top(&read).iter().filter(|s| !s.sheet.cells.contains_key("BeginX")).map(|s| at_px(S(s).n("PinX"), S(s).n("PinY"))).collect();
            let far = [begin(&found), end(&found)].iter().zip(&middles).all(|(end, middle)| (end.0 - middle.0).hypot(end.1 - middle.1) > 1.0e6);
            if !points(&found).iter().all(|p| p.0.is_finite() && p.1.is_finite()) || (style.is_empty() && !far) {
                failed.push(format!("{own} {style}{spacing}: {:?}", points(&found)));
            }
        }
    }
    report(&failed);
}

#[test]
fn the_largest_negative_spacing_puts_the_ends_at_the_middles_of_the_shapes() {
    let largest = [
        ("", "perimeterSpacing=-10000000;"),
        ("", "sourcePerimeterSpacing=-10000000;targetPerimeterSpacing=-10000000;"),
        ("perimeterSpacing=-10000000;", "perimeterSpacing=-10000000;"),
    ];
    let at = |p: (f64, f64), middle: (f64, f64)| (p.0 - middle.0).hypot(p.1 - middle.1) < 0.01;
    let mut failed = Vec::new();
    for (own, spacing) in largest {
        for style in STYLES {
            let found = connector(own, &format!("{style}{spacing}"));
            let (from, to) = (begin(&found), end(&found));
            if !at(from, (150.0, 130.0)) || !at(to, (350.0, 330.0)) {
                failed.push(format!("{own} {style}{spacing}: {from:?} {to:?}"));
            }
        }
    }
    report(&failed);
}

#[test]
fn a_route_that_would_run_past_the_pixels_is_left_to_the_router() {
    let rows = [
        "edgeStyle=orthogonalEdgeStyle;jettySize=1e300;",
        "edgeStyle=orthogonalEdgeStyle;jettySize=10000000;",
        "edgeStyle=entityRelationEdgeStyle;segment=10000000;",
    ];
    let failed: Vec<String> = rows
        .iter()
        .filter_map(|keys| {
            let read = drawn("", keys);
            let found = points(&only_connector(&read));
            let finite = found.iter().all(|p| p.0.is_finite() && p.1.is_finite());
            (read.report.to_route.len() != 1 || !finite).then(|| format!("{keys}: {} to route, {found:?}", read.report.to_route.len()))
        })
        .collect();
    report(&failed);
}
