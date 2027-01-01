//! A folded container that opens expanded stays where its own geometry puts it, as when a person unfolds it in draw.io:
//! `alternateBounds` gives the size alone. Its children, its relative children and the ends of the connectors glued to it follow that box.

use diacraft_doc::Shape;

use crate::model::edge_vectors::edge;
use crate::model::mapping_vectors::shapes_model::{S, close, read_cells, top, vtx};

/// A folded `swimlane` `c7`, 100 by 30 px at 20,140, whose box unfolded is 200 by 120 px and whose `alternateBounds` has a corner of its own, far off.
const FOLDED: &str = "<mxCell id=\"c7\" value=\"G\" style=\"swimlane;startSize=20;\" vertex=\"1\" parent=\"1\" collapsed=\"1\"><mxGeometry x=\"20\" y=\"140\" width=\"100\" height=\"30\" as=\"geometry\"><mxRectangle x=\"300\" y=\"400\" width=\"200\" height=\"120\" as=\"alternateBounds\"/></mxGeometry></mxCell>";

/// The shape of `shapes` whose box is nearest to the pin `(x, y)` of the page of US Letter, in inches.
fn at(shapes: &[std::sync::Arc<Shape>], x: f64, y: f64) -> &Shape {
    shapes
        .iter()
        .find(|shape| (S(shape).n("PinX") - x).abs() < 1e-6 && (S(shape).n("PinY") - y).abs() < 1e-6)
        .unwrap_or_else(|| panic!("no shape at {x},{y}: {:?}", shapes.iter().map(|s| (S(s).n("PinX"), S(s).n("PinY"))).collect::<Vec<_>>()))
}

#[test]
fn a_folded_container_keeps_its_corner_and_takes_the_size_of_its_other_box() {
    let child = vtx("c8", "c7", "", 20.0, 40.0, 60.0, 30.0);
    let read = read_cells(&format!("{FOLDED}{child}"));
    let shapes = top(&read);
    let container = at(&shapes, 1.2, 9.0);
    close(S(container).n("Width"), 2.0, "the other box's width");
    close(S(container).n("Height"), 1.2, "the other box's height");
    let member = &S(container).members()[0];
    close(S(member).n("PinX"), 0.5, "the child keeps its place in the container");
    close(S(member).n("PinY"), 0.65, "the child keeps its place in the container");
}

/// A relative child is placed in the box as it is unfolded.
#[test]
fn a_port_of_a_folded_container_stands_on_the_side_of_its_unfolded_box() {
    let port = "<mxCell id=\"p\" vertex=\"1\" connectable=\"0\" parent=\"c7\"><mxGeometry x=\"1\" y=\"0.5\" width=\"10\" height=\"10\" relative=\"1\" as=\"geometry\"><mxPoint x=\"-5\" y=\"-5\" as=\"offset\"/></mxGeometry></mxCell>";
    let read = read_cells(&format!("{FOLDED}{port}"));
    let shapes = top(&read);
    let member = &S(at(&shapes, 1.2, 9.0)).members()[0];
    close(S(member).n("PinX"), 2.0, "the right side of a box 200 px wide");
    close(S(member).n("PinY"), 0.6, "half way down a box 120 px high");
}

/// A connector from a box beside the container ends on the side of the unfolded box.
#[test]
fn a_connector_to_a_folded_container_ends_on_its_unfolded_box() {
    let other = vtx("b", "1", "", 400.0, 180.0, 40.0, 40.0);
    let link = edge("e", "", "b", "c7", "");
    let read = read_cells(&format!("{FOLDED}{other}{link}"));
    let shapes = top(&read);
    let connector = shapes.iter().find(|shape| S(shape).has("BeginX")).expect("the connector");
    close(S(connector).n("EndX"), 2.2, "the right side of the unfolded box");
    close(S(connector).n("EndY"), 9.0, "level with the two centres");
}

/// A folded container inside a group keeps its place in the group, whatever its other box says.
#[test]
fn a_folded_container_inside_a_group_keeps_its_place_in_it() {
    let group = vtx("g", "1", "group", 100.0, 100.0, 400.0, 300.0);
    let inner = "<mxCell id=\"f\" value=\"\" style=\"container=1\" vertex=\"1\" parent=\"g\" collapsed=\"1\"><mxGeometry x=\"30\" y=\"40\" width=\"80\" height=\"30\" as=\"geometry\"><mxRectangle x=\"500\" y=\"600\" width=\"120\" height=\"100\" as=\"alternateBounds\"/></mxGeometry></mxCell>";
    let read = read_cells(&format!("{group}{inner}"));
    let shapes = top(&read);
    let member = &S(&shapes[0]).members()[0];
    close(S(member).n("Width"), 1.2, "the other box's width");
    close(S(member).n("PinX"), 0.9, "30 px from the group's left side and half of 120");
    close(S(member).n("PinY"), 3.0 - 0.9, "40 px from the group's top and half of 100");
}

/// With a `rotation` the corner that stays is the turned one, so the middle of the box moves by half the growth, turned.
#[test]
fn a_turned_folded_container_keeps_its_turned_corner() {
    let cell = |style: &str| {
        format!(
            "<mxCell id=\"r\" style=\"container=1;{style}\" vertex=\"1\" parent=\"1\" collapsed=\"1\"><mxGeometry x=\"200\" y=\"100\" width=\"120\" height=\"30\" as=\"geometry\"><mxRectangle x=\"40\" y=\"60\" width=\"200\" height=\"150\" as=\"alternateBounds\"/></mxGeometry></mxCell>"
        )
    };
    for (style, pin) in [("", (3.0, 9.25)), ("rotation=90;", (2.0, 9.45))] {
        let shapes = top(&read_cells(&cell(style)));
        let container = S(&shapes[0]);
        close(container.n("PinX"), pin.0, style);
        close(container.n("PinY"), pin.1, style);
        close(container.n("Width"), 2.0, style);
        close(container.n("Height"), 1.5, style);
    }
}
