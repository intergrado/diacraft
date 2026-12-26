//! A shape draw.io draws itself as the front cell of a group and on a connector: its outline, its name, its values and the part its label
//! is in are kept there too.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeType, Value};
use diacraft_mxfile::Read;

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, top, vtx, warning};

const FOLDER: &str = "shape=folder;tabWidth=70;tabHeight=30;tabPosition=left;boundedLbl=1;html=1;whiteSpace=wrap;";

/// The three cells of V118: a group, its member, and the front cell with the keys `front`.
fn fronted(front: &str) -> Read {
    let front = format!(
        "<mxCell id=\"g_front\" value=\"Pack\" style=\"{front}\" vertex=\"1\" connectable=\"0\" parent=\"g\"><mxGeometry width=\"200\" height=\"100\" as=\"geometry\"/></mxCell>"
    );
    read_cells(&format!(
        "{}{}{front}",
        vtx("g", "1", "group;", 100.0, 100.0, 200.0, 100.0),
        vtx("k", "g", "fillColor=#ffffff;", 0.0, 0.0, 120.0, 60.0)
    ))
}

#[test]
fn v118_a_front_cell_gives_its_group_the_figure_with_its_name_and_values() {
    let read = fronted(FOLDER);
    let shape = only(&read);
    let s = S(&shape);
    assert_eq!((shape.kind.clone(), s.members().len(), s.o("DisplayMode")), (ShapeType::Group, 1, Some(2.0)));
    let geometry = s.geo();
    assert_eq!(geometry.len(), 1);
    let first = geometry[0].draw()[2];
    assert!((first.0 * 200.0 - 70.0).abs() < 1e-6 && first.1.abs() < 1e-9, "the tab is 70 px wide: {first:?}");
    let user = s.user();
    assert_eq!(user.get("drawio_shape").map(String::as_str), Some("folder"));
    assert_eq!(user.get("drawio_library_values").map(String::as_str), Some("tabWidth=70;tabHeight=30;tabPosition=left;boundedLbl=1"));
    assert_eq!(user.get("drawio_direction"), None);
    // The text is in the body, from 30 px below the top.
    assert_eq!(s.f("TxtHeight").as_deref(), Some("MAX(Height-0.3,0)"));
    assert!((s.n("TxtPinY") - 0.35).abs() < 1e-9, "the middle of the body: {}", s.n("TxtPinY"));
    let turned = only(&fronted(&format!("{FOLDER}direction=west;")));
    assert_eq!(S(&turned).user().get("drawio_direction").map(String::as_str), Some("west"));
    let corner = S(&turned).geo()[0].draw()[2];
    assert!((corner.0 * 200.0 - 130.0).abs() < 1e-6 && (corner.1 - 1.0).abs() < 1e-9, "the tab is at the foot: {corner:?}");
}

/// A straight connector from (100, 100) to (500, 100) px, and its child at the middle of it, 60 by 30 px.
fn on_connector(style: &str) -> Read {
    read_cells(&format!(
        concat!(
            "<mxCell id=\"e\" style=\"\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/>",
            "<mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>",
            "<mxCell id=\"f\" value=\"!\" style=\"{}\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry width=\"60\" height=\"30\" relative=\"1\" as=\"geometry\">",
            "<mxPoint x=\"-30\" y=\"-15\" as=\"offset\"/></mxGeometry></mxCell>"
        ),
        style
    ))
}

/// The shape of the page that is no connector.
fn figure_of(read: &Read) -> Arc<Shape> {
    top(read).into_iter().find(|s| !s.sheet.cells.contains_key("BeginX")).expect("the figure")
}

#[test]
fn v119_a_figure_on_a_connector_has_its_own_outline_name_and_label_place() {
    let read = on_connector("shape=callout;perimeter=calloutPerimeter;size=10;fillColor=#ffff00;html=1;whiteSpace=wrap;");
    let shape = figure_of(&read);
    let s = S(&shape);
    assert!((s.n("PinX") * 100.0 - 300.0).abs() < 0.5 && ((11.0 - s.n("PinY")) * 100.0 - 100.0).abs() < 0.5, "its middle is on the route");
    let points = s.geo()[0].draw();
    assert_eq!(points.len(), 8);
    assert!((points[2].1 * 30.0 - 20.0).abs() < 1e-6 && (points[4].1 - 1.0).abs() < 1e-9, "a tail of 10 px: {points:?}");
    assert!((s.n("TxtHeight") - 0.2).abs() < 1e-9, "the text is in the body");
    let user = s.user();
    for (row, value) in [("drawio_edge_figure", "1"), ("drawio_shape", "callout"), ("drawio_library_values", "size=10;perimeter=calloutPerimeter")] {
        assert_eq!(user.get(row).map(String::as_str), Some(value), "{row}");
    }
    assert_eq!(warning(&read, "drawio_shape_approximated").0, 0);
    // The actor needs a master, which takes no figure's place: a stand-in.
    let actor = on_connector("shape=umlActor;html=1;");
    assert_eq!(warning(&actor, "drawio_shape_approximated"), (1, vec!["umlActor 1".to_owned()]));
}

/// A line of `Value` that a test compares by.
fn text_of(shape: &Shape) -> String {
    shape.sheet.cells.get("FillForegnd").and_then(|c| c.value.as_ref()).map(Value::text).unwrap_or_default().to_owned()
}

#[test]
fn a_figure_on_a_connector_keeps_its_own_fill_beside_its_outline() {
    let read = on_connector("shape=cube;size=5;fillColor=#ffff00;");
    let shape = figure_of(&read);
    assert_eq!((S(&shape).geo().len(), text_of(&shape).as_str()), (2, "#FFFF00"));
}
