//! A shape whose style takes its fill or its line away (and vector) has a pattern of 0 for it, and only a path that draw.io
//! never paints is marked with `NoFill` or `NoLine`.

use diacraft_testkit::mxfile::encode;

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, top, vtx};

const NO_PAINT: &str = "fillColor=none;strokeColor=none;";

/// The `NoFill` and the `NoLine` of each section of the only shape of the page made of one vertex of `style`, and its `FillPattern` and `LinePattern`.
fn marks(style: &str) -> (Vec<(bool, bool)>, [Option<f64>; 2]) {
    let shape = only(&read_cells(&vtx("s", "1", style, 0.0, 0.0, 100.0, 60.0)));
    let flags = S(&shape).geo().iter().map(|g| (g.flag("NoFill"), g.flag("NoLine"))).collect();
    (flags, ["FillPattern", "LinePattern"].map(|cell| S(&shape).o(cell)))
}

#[test]
fn v129_a_box_a_triangle_and_a_lane_with_no_paint_have_the_patterns_and_no_mark() {
    for style in ["rounded=0;", "shape=triangle;", "shape=rhombus;", "ellipse;"] {
        assert_eq!(marks(&format!("{style}{NO_PAINT}")), (vec![(false, false)], [Some(0.0), Some(0.0)]), "{style}");
    }
    // A lane's whole box takes no fill in draw.io, so it alone keeps its mark.
    assert_eq!(marks(&format!("swimlane;{NO_PAINT}")), (vec![(false, false), (true, false)], [Some(0.0), Some(0.0)]));
}

#[test]
fn a_part_that_draw_io_never_paints_keeps_its_mark() {
    // The box of a partial rectangle has no line, and its sides no fill.
    assert_eq!(marks(&format!("shape=partialRectangle;{NO_PAINT}")), (vec![(false, true), (true, false)], [Some(0.0), Some(0.0)]));
    // A path of a stencil that is only stroked is never filled, and one that is only filled has no line.
    let stencil = "<shape w=\"10\" h=\"10\"><foreground><path><move x=\"0\" y=\"0\"/><line x=\"10\" y=\"10\"/></path><stroke/></foreground></shape>";
    let style = format!("shape=stencil({});{NO_PAINT}", encode(stencil));
    assert_eq!(marks(&style), (vec![(true, false)], [Some(0.0), Some(0.0)]));
}

#[test]
fn a_label_of_a_connector_with_no_border_or_no_background_has_the_patterns_and_no_mark() {
    let label = |id: &str, value: &str, keys: &str, x: f64| {
        format!(
            "<mxCell id=\"{id}\" value=\"{value}\" style=\"edgeLabel;html=1;{keys}\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry x=\"{x}\" y=\"-30\" width=\"80\" height=\"30\" relative=\"1\" as=\"geometry\"/></mxCell>"
        )
    };
    let edge = "<mxCell id=\"e\" value=\"main\" style=\"\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"100\" as=\"targetPoint\"/></mxGeometry></mxCell>";
    let cells = [
        edge.to_owned(),
        label("a", "plain", "", -0.5),
        label("b", "bordered", "labelBorderColor=#00FF00;labelBackgroundColor=none;", 0.0),
        label("c", "filled", "labelBorderColor=#00FF00;labelBackgroundColor=#FFFF00;", 0.5),
    ]
    .concat();
    let shapes = top(&read_cells(&cells));
    // The connector is first, its labels after it in the order of the file.
    let got: Vec<_> = shapes
        .iter()
        .skip(1)
        .map(|shape| {
            let flags: Vec<_> = S(shape).geo().iter().map(|g| (g.flag("NoFill"), g.flag("NoLine"))).collect();
            (flags, ["FillPattern", "LinePattern"].map(|cell| S(shape).o(cell)))
        })
        .collect();
    let want = |fill: f64, line: f64| (vec![(false, false)], [Some(fill), Some(line)]);
    assert_eq!(got, [want(0.0, 0.0), want(0.0, 1.0), want(1.0, 1.0)]);
}
