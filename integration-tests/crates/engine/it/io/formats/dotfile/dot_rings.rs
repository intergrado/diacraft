//! The second outline of a DOT node: `shape=doublecircle` and `peripheries`.

use diacraft_doc::Section;
use serde_json::json;

use crate::run;
use crate::support::opened::{Opened, assert_near};

/// How far inside the first outline the second one stands, in inches: 4 points.
const INSET: f64 = 4.0 / 72.0;

fn open(text: &str) -> Opened {
    Opened::file("t.dot", text.as_bytes())
}

fn outlines(o: &Opened, name: &str) -> Vec<Section> {
    let sections = &o.shape(o.node(name)).sheet.sections;
    sections.iter().filter(|section| section.name.as_str() == "Geometry").map(|section| (**section).clone()).collect()
}

/// The number the cell `cell` of row `row` of `section` comes to.
fn cell(section: &Section, row: usize, cell: &str) -> f64 {
    section.rows[row].cells.get(cell).unwrap().value.as_ref().unwrap().number().unwrap()
}

/// What the second outline of the node called `name` comes to, as it is now: it has no fill.
fn second(o: &Opened, name: &str) -> Section {
    let found = outlines(o, name);
    assert_eq!(found.len(), 2, "{name}");
    let second = found[1].clone();
    assert_eq!(second.cells.get("NoFill").unwrap().value.as_ref().unwrap().number(), Some(1.0), "{name}");
    second
}

#[test]
fn a_node_with_two_outlines_has_a_second_inside_the_first() {
    let o = open(
        "digraph { a [shape=doublecircle, width=1, label=a]; b [shape=box, peripheries=2, label=b]; b0 [shape=box, label=b]; c [peripheries=3, label=c]; d [shape=circle, peripheries=1]; e [shape=diamond, peripheries=2]; f [shape=doublecircle, peripheries=1]; g [shape=point, peripheries=2]; h [shape=box, peripheries=0]; i [shape=hexagon, peripheries=2]; j [peripheries=2]; k [shape=box, peripheries=2, width=0.12, height=0.1, fixedsize=true, label=\"\"] }",
    );
    let a = o.node("a");
    assert_near("the outer circle keeps the file's size", o.num(a, "Width"), 1.0);
    assert_near("a circle", o.num(a, "Height"), 1.0);
    let ring = second(&o, "a");
    assert_near("x", cell(&ring, 0, "X"), 0.5);
    assert_near("right", cell(&ring, 0, "A"), 1.0 - INSET);
    assert_near("top", cell(&ring, 0, "D"), 1.0 - INSET);

    let b = o.node("b");
    assert_eq!((o.num(b, "Width"), o.num(b, "Height")), (o.num(o.node("b0"), "Width"), o.num(o.node("b0"), "Height")));
    let (width, height) = (o.num(b, "Width"), o.num(b, "Height"));
    let ring = second(&o, "b");
    let corners = [(INSET, INSET), (width - INSET, INSET), (width - INSET, height - INSET), (INSET, height - INSET), (INSET, INSET)];
    for (row, (x, y)) in corners.into_iter().enumerate() {
        assert_near("corner x", cell(&ring, row, "X"), x);
        assert_near("corner y", cell(&ring, row, "Y"), y);
    }
    second(&o, "c");
    second(&o, "j");
    for name in ["d", "e", "f", "g", "h", "i", "k"] {
        assert_eq!(outlines(&o, name).len(), 1, "{name}");
    }
    assert_eq!(o.num(o.node("h"), "LinePattern"), 0.0);
    let cases = o.cases("dot_shape_approximated");
    assert_eq!(cases, ["ellipse", "diamond", "hexagon"]);
}

/// The second outline keeps its distance from the first at any size of the shape.
#[test]
fn the_second_outline_follows_the_size_of_the_shape() {
    let mut o = open("digraph { a [shape=doublecircle]; b [shape=box, peripheries=2] }");
    for name in ["a", "b"] {
        let id = o.node(name);
        for (cell, formula) in [("Width", "3"), ("Height", "2")] {
            run(&mut o.s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
        }
    }
    assert_near("right", cell(&second(&o, "a"), 0, "A"), 3.0 - INSET);
    assert_near("top", cell(&second(&o, "a"), 0, "D"), 2.0 - INSET);
    assert_near("corner x", cell(&second(&o, "b"), 1, "X"), 3.0 - INSET);
    assert_near("corner y", cell(&second(&o, "b"), 2, "Y"), 2.0 - INSET);
    // Made too small for two outlines, the shape shows one.
    let id = o.node("b");
    run(&mut o.s, "sheet.set_cell", json!({"id": id, "cell": "Width", "formula": "0.12"}));
    assert_eq!(second(&o, "b").cells.get("NoShow").unwrap().value.as_ref().unwrap().number(), Some(1.0));
}
