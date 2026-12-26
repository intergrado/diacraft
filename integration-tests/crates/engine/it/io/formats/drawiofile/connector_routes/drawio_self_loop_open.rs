//! A connector from a shape to itself that draw.io routes by its style, opened: the engine's route leaves and arrives as draw.io shows.
//! Every page is built in code.

use diacraft_testkit::mxfile::{mxfile, plain_page};

use crate::io::formats::drawiofile::drawio_edge_glue::edge;
use crate::io::formats::drawiofile::drawio_open::route_of;
use crate::io::formats::drawiofile::drawio_save_shapes::reopen;

/// The route, in inches with y up, of the connector from a box of 100 by 50 px to itself with `style`.
fn opened(style: &str) -> Vec<(f64, f64)> {
    let shape = "<mxCell id=\"a\" value=\"\" style=\"\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"200\" y=\"200\" width=\"100\" height=\"50\" as=\"geometry\"/></mxCell>";
    let cells = format!("{shape}{}", edge("e", style, "a", "a", ""));
    let doc = reopen(&mxfile(&[plain_page("Page-1", &cells)]));
    let shapes = &doc.first_foreground_page().expect("a page").shapes;
    route_of(shapes.iter().find(|s| s.sheet.cells.contains_key("BeginX")).expect("a connector"))
}

/// The row of the exit alone at the right middle: out to the right, and back into the middle of the bottom side from below.
#[test]
fn a_loop_with_the_exit_alone_goes_out_and_comes_into_the_bottom_from_below() {
    let path = opened("edgeStyle=orthogonalEdgeStyle;orthogonalLoop=1;exitX=1;exitY=0.5;");
    let (first, last) = (path[0], path[path.len() - 1]);
    // The exit is 0.5 in right of the middle of the bottom and 0.25 in above it.
    assert!((first.0 - last.0 - 0.5).abs() < 0.005 && (first.1 - last.1 - 0.25).abs() < 0.005, "{path:?}");
    assert!(path.iter().any(|p| p.0 > first.0 + 0.01), "it goes out past the right side: {path:?}");
    let before = path[path.len() - 2];
    assert!((before.0 - last.0).abs() < 0.005 && before.1 < last.1 - 0.01, "it comes into the bottom from below: {path:?}");
}
