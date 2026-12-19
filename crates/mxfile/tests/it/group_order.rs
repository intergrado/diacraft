//! A cell that holds others is a group that says it is drawn behind them, as draw.io draws it. The cell read here is the shape's own: every shape reads 2, its figure over its
//! members, from the root style.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeType};

use crate::mapping_vectors::shapes_model::{S, only, read_cells, vtx};

/// A picture of one pixel, as draw.io holds one in a style.
const PICTURE: &str = "image=data:image/png,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

/// Holds `shape` and all it holds to the rule, and gives how many groups and how many other shapes there are.
fn counted(shape: &Arc<Shape>, what: &str) -> (usize, usize) {
    let group = shape.kind == ShapeType::Group;
    assert_eq!(S(shape).o("DisplayMode"), group.then_some(1.0), "{what}: shape {}", shape.id);
    assert_eq!(S(shape).has("DisplayMode"), group, "{what}: a shape that holds nothing has no order to say");
    shape
        .children
        .iter()
        .map(|member| counted(member, what))
        .fold((usize::from(group), usize::from(!group)), |sum, more| (sum.0 + more.0, sum.1 + more.1))
}

#[test]
fn every_cell_that_holds_others_says_it_is_drawn_behind_them() {
    let holding = |style: &str| [vtx("g", "1", style, 0.0, 0.0, 100.0, 100.0), vtx("m", "g", "", 10.0, 40.0, 10.0, 10.0)].concat();
    let table = [
        vtx("t", "1", "shape=table;startSize=0;container=1;childLayout=tableLayout;fillColor=#dae8fc", 0.0, 0.0, 100.0, 40.0),
        vtx("r1", "t", "shape=tableRow;horizontal=0;startSize=0", 0.0, 0.0, 100.0, 20.0),
        vtx("a", "r1", "shape=partialRectangle;connectable=0", 0.0, 0.0, 50.0, 20.0),
        vtx("b", "r1", "shape=partialRectangle;connectable=0", 50.0, 0.0, 50.0, 20.0),
        vtx("r2", "t", "shape=tableRow;horizontal=0;startSize=0", 0.0, 20.0, 100.0, 20.0),
        vtx("c", "r2", "shape=partialRectangle;connectable=0", 0.0, 0.0, 100.0, 20.0),
    ];
    let port = "<mxCell id=\"p\" value=\"\" vertex=\"1\" parent=\"g\"><mxGeometry x=\"1\" y=\"0.5\" width=\"10\" height=\"10\" relative=\"1\" as=\"geometry\"/></mxCell>";
    let line = "<mxCell id=\"e\" edge=\"1\" parent=\"g\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"10\" y=\"10\" as=\"sourcePoint\"/><mxPoint x=\"50\" y=\"50\" as=\"targetPoint\"/></mxGeometry></mxCell>";
    let nested = [vtx("a", "1", "", 0.0, 0.0, 100.0, 100.0), vtx("b", "a", "", 10.0, 10.0, 50.0, 50.0), vtx("c", "b", "", 10.0, 10.0, 10.0, 10.0)];
    let filled = vtx("g", "1", "fillColor=#dae8fc", 0.0, 0.0, 100.0, 100.0);
    let label = vtx("g", "1", &format!("shape=label;{PICTURE}"), 0.0, 0.0, 100.0, 100.0);
    for (what, cells, groups, others) in [
        ("a container", holding("container=1;fillColor=#dae8fc"), 1, 1),
        ("a filled shape that is no container", holding("fillColor=#dae8fc"), 1, 1),
        ("a shape with no fill", holding("fillColor=none"), 1, 1),
        ("a plain group", holding("group"), 1, 1),
        ("a swimlane", holding("shape=swimlane;startSize=30"), 1, 1),
        ("a shape of a library", holding("shape=some.library.frame"), 1, 1),
        ("a table, its rows and its cells", table.concat(), 3, 3),
        ("a shape with a port", format!("{filled}{port}"), 1, 1),
        ("a shape with a connector", format!("{filled}{line}"), 1, 1),
        ("nested groups", nested.concat(), 2, 1),
        ("a shape with a picture", label.clone(), 1, 1),
        ("a shape with a picture and a member", format!("{label}{}", vtx("m", "g", "", 60.0, 10.0, 10.0, 10.0)), 1, 2),
        ("a shape alone", filled.clone(), 0, 1),
        ("a picture alone", vtx("g", "1", &format!("shape=image;{PICTURE}"), 0.0, 0.0, 100.0, 100.0), 0, 1),
    ] {
        assert_eq!(counted(&only(&read_cells(&cells)), what), (groups, others), "{what}");
    }
}
