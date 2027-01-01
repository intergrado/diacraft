//! An end on another connector is routed by the box of that connector's points (S-R65 point 6).

use super::drawn_routes::{miss, route_from_corner};
use crate::model::edge_vectors::edge;
use crate::model::mapping_vectors::shapes_model::{read_cells, top, vtx};

/// The keys of the second connector, and its route.
type Row<'a> = (&'a str, &'a [(f64, f64)]);

#[test]
fn v46_an_end_on_another_connector_is_routed_by_the_box_of_its_points() {
    const END: (f64, f64) = (200.18, 150.09);
    let rows: [Row<'_>; 6] = [
        ("", &[(500.0, 400.0), END]),
        ("edgeStyle=orthogonalEdgeStyle", &[(500.0, 400.0), (200.0, 400.0), END]),
        ("edgeStyle=elbowEdgeStyle", &[(500.0, 400.0), (400.0, 400.0), (400.0, 150.0), END]),
        ("edgeStyle=entityRelationEdgeStyle", &[(500.0, 400.0), (530.0, 400.0), (530.0, 275.0), (70.0, 275.0), (70.0, 150.0), END]),
        ("edgeStyle=orthogonalEdgeStyle;entryX=0.25;entryY=0.5", &[(500.0, 400.0), (200.2, 400.0), END]),
        ("edgeStyle=orthogonalEdgeStyle;entryX=0.25;entryY=0.5;entryPerimeter=0", &[(500.0, 400.0), (150.0, 400.0), (150.0, 150.0)]),
    ];
    let first = "<mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"300\" y=\"200\" as=\"targetPoint\"/>";
    let mut failed = Vec::new();
    for (style, want) in rows {
        let cells = format!(
            "{}{}{}",
            vtx("z", "1", "", 0.0, 0.0, 10.0, 10.0),
            edge("a", "", "", "", first),
            edge("b", style, "", "a", "<mxPoint x=\"500\" y=\"400\" as=\"sourcePoint\"/>")
        );
        let read = read_cells(&cells);
        let connectors: Vec<_> = top(&read).into_iter().filter(|s| s.sheet.cells.contains_key("BeginX")).collect();
        let second = connectors.last().expect("the second connector");
        if let Some(why) = miss(&route_from_corner(&read, second), want) {
            failed.push(format!("{style}: {why}"));
        }
    }
    assert!(failed.is_empty(), "{} rows are off:\n{}", failed.len(), failed.join("\n"));
}
