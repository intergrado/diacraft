//! A container with `transparentBounds=1`: its box is that of its children, made larger by `groupPadding` on every side and, for the header of a lane, by `startSize` on the
//! side of its title, whatever size its own `mxGeometry` holds. The vectors `looks.drawio` and `containers.drawio` are drawings of our own, read by hand in draw.io's viewer.

use std::sync::Arc;

use diacraft_doc::Shape;

use crate::model::edge_vectors::edge;
use crate::model::mapping_vectors::shapes_model::{S, close, read_cells, read_xml, top, vtx};
use crate::model::text_vectors::text;

/// The box (x, y, width, height) in px that draw.io's viewer gives each container of `containers.drawio`, by the number its title begins with.
const CASES: [(&str, [f64; 4]); 22] = [
    ("1", [40.0, 40.0, 120.0, 80.0]),
    ("2", [240.0, 40.0, 120.0, 80.0]),
    ("3", [440.0, 40.0, 140.0, 70.0]),
    ("4", [640.0, 40.0, 40.0, 30.0]),
    ("5", [840.0, 40.0, 140.0, 100.0]),
    ("6", [40.0, 240.0, 140.0, 90.0]),
    ("7", [240.0, 240.0, 40.0, 30.0]),
    ("8", [440.0, 240.0, 80.0, 60.0]),
    ("9", [0.0, 0.0, 0.0, 0.0]),
    ("10", [0.0, 0.0, 0.0, 0.0]),
    ("11", [840.0, 240.0, 40.0, 30.0]),
    ("12", [40.0, 440.0, 140.0, 30.0]),
    ("13", [240.0, 440.0, 160.0, 110.0]),
    ("14", [460.0, 460.0, 80.0, 60.0]),
    ("15", [660.0, 460.0, 80.0, 60.0]),
    ("16", [840.0, 440.0, 100.0, 90.0]),
    ("17", [60.0, 660.0, 120.0, 70.0]),
    ("18", [230.0, 650.0, 160.0, 90.0]),
    ("19", [410.0, 650.0, 160.0, 90.0]),
    ("20", [630.0, 650.0, 140.0, 110.0]),
    ("21", [840.0, 660.0, 120.0, 70.0]),
    ("13b", [300.0, 480.0, 100.0, 70.0]),
];

/// Children of 80 by 40 px at (180, 180) and (300, 260), and the box (x, y, width, height) that a container with these keys has round them: `groupPadding` takes one to four
/// numbers as CSS padding does, only a lane has a header, and the side of the header turns with the outline.
const PADDED: [(&str, [f64; 4]); 11] = [
    ("", [180.0, 180.0, 200.0, 120.0]),
    ("groupPadding=10 30;", [150.0, 170.0, 260.0, 140.0]),
    ("groupPadding=10%2030;", [150.0, 170.0, 260.0, 140.0]),
    ("groupPadding=1 2 3 4;", [176.0, 179.0, 206.0, 124.0]),
    ("swimlane;startSize=20;groupPadding=20;", [160.0, 140.0, 240.0, 180.0]),
    ("swimlane;", [180.0, 157.0, 200.0, 143.0]),
    ("swimlane;startSize=20;horizontal=0;", [160.0, 180.0, 220.0, 120.0]),
    ("swimlane;startSize=20;direction=west;", [180.0, 180.0, 200.0, 140.0]),
    ("swimlane;startSize=20;flipV=1;", [180.0, 180.0, 200.0, 140.0]),
    ("container=1;startSize=20;", [180.0, 180.0, 200.0, 120.0]),
    ("shape=table;startSize=20;", [180.0, 180.0, 200.0, 120.0]),
];

/// The box (left, top, right, bottom) in px of `shape` on a page of `height_in` inches, from its pin and size.
fn boxed(shape: &Shape, height_in: f64) -> [f64; 4] {
    let s = S(shape);
    let (w, h) = (s.n("Width"), s.n("Height"));
    let (x, y) = (s.n("PinX") - w * 0.5, height_in - s.n("PinY") - h * 0.5);
    [x * 100.0, y * 100.0, (x + w) * 100.0, (y + h) * 100.0]
}

fn holds(got: [f64; 4], want: [f64; 4], what: &str) {
    for (got, want) in got.into_iter().zip(want) {
        close(got, want, what);
    }
}

/// A container `id` with no size of its own, in `parent`, with the style `keys` after `transparentBounds=1`.
fn container(id: &str, parent: &str, keys: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"transparentBounds=1;{keys}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry as=\"geometry\"/></mxCell>"
    )
}

fn one(cells: &str) -> Arc<Shape> {
    let shapes = top(&read_cells(cells));
    assert_eq!(shapes.len(), 1, "one shape on the page");
    shapes[0].clone()
}

#[test]
fn the_vector_boxes_are_those_of_their_children_with_the_padding_and_the_header() {
    let read = read_xml(include_str!("looks.drawio"));
    let shapes = top(&read);
    let labelled = |label: &str| shapes.iter().find(|shape| text(shape) == label).unwrap_or_else(|| panic!("no {label}"));
    for (label, want) in [
        ("H pad 20", [160.0, 140.0, 400.0, 320.0]),
        ("I horizontal 0", [420.0, 160.0, 680.0, 320.0]),
        ("J no pad", [740.0, 160.0, 940.0, 300.0]),
        ("L plain box", [450.0, 350.0, 670.0, 490.0]),
    ] {
        holds(boxed(labelled(label), 8.5), want, label);
    }
    // Without `transparentBounds=1` nothing changes: a point where its geometry puts it.
    let k = S(labelled("K not transparent"));
    close(k.n("Width"), 0.0, "no width");
    close(k.n("Height"), 0.0, "no height");
}

/// The shape whose title begins with `prefix`, among `shapes`.
fn titled<'a>(shapes: &'a [Arc<Shape>], prefix: &str) -> Option<&'a Arc<Shape>> {
    shapes.iter().find(|shape| text(shape).starts_with(prefix))
}

/// The box in px of the member titled `prefix` of the container `outer`: a member's pin is measured from its container's left and bottom.
fn member_box(outer: &Shape, prefix: &str, height_in: f64) -> [f64; 4] {
    let members = S(outer).members();
    let member = titled(&members, prefix).unwrap_or_else(|| panic!("no member {prefix}"));
    let [left, _, _, bottom] = boxed(outer, height_in);
    let [x0, y0, x1, y1] = boxed(member, 0.0);
    [left + x0, bottom + y0, left + x1, bottom + y1]
}

#[test]
fn each_box_of_the_vector_is_the_one_draw_io_gives() {
    let read = read_xml(include_str!("containers.drawio"));
    let shapes = top(&read);
    let mut wrong = Vec::new();
    for (case, [x, y, w, h]) in CASES {
        // The inner container of case 13 is a member of the outer one.
        let got = match titled(&shapes, &format!("{case} ")) {
            Some(shape) => boxed(shape, 8.5),
            None => member_box(titled(&shapes, "13 ").expect("case 13"), &format!("{case} "), 8.5),
        };
        let want = [x, y, x + w, y + h];
        if got.into_iter().zip(want).any(|(got, want)| (got - want).abs() > 0.01) {
            wrong.push(format!("case {case}: {got:?} for {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_children_stay_where_they_were_on_the_page() {
    let read = read_xml(include_str!("looks.drawio"));
    let shapes = top(&read);
    let lane = shapes.iter().find(|shape| text(shape) == "H pad 20").expect("the lane");
    let member = &S(lane).members()[0];
    close(S(member).n("PinX"), 0.6, "(220 - 160) px from the lane's left side");
    close(S(member).n("PinY"), 1.2, "(320 - 200) px above its bottom");
}

#[test]
fn a_container_in_a_container_is_measured_after_the_inner_one() {
    let cells =
        [container("o", "1", "groupPadding=10;"), container("i", "o", "groupPadding=5;"), vtx("c", "i", "", 100.0, 100.0, 40.0, 40.0)].concat();
    let outer = one(&cells);
    holds(boxed(&outer, 11.0), [85.0, 85.0, 155.0, 155.0], "outer");
    let inner = &S(&outer).members()[0];
    close(S(inner).n("Width"), 0.5, "the inner box");
}

#[test]
fn a_container_with_no_child_that_counts_stays_a_point() {
    let port =
        "<mxCell id=\"p\" vertex=\"1\" parent=\"c\"><mxGeometry x=\"1\" y=\"1\" width=\"40\" height=\"40\" relative=\"1\" as=\"geometry\"/></mxCell>";
    for cells in [container("c", "1", "groupPadding=20;"), [container("c", "1", "groupPadding=20;"), port.to_owned()].concat()] {
        let shape = one(&cells);
        close(S(&shape).n("Width"), 0.0, "no width");
        close(S(&shape).n("Height"), 0.0, "no height");
    }
    // At its place, whatever size its geometry holds.
    let sized = "<mxCell id=\"c\" style=\"transparentBounds=1;groupPadding=20;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"50\" y=\"70\" width=\"30\" height=\"30\" as=\"geometry\"/></mxCell>";
    holds(boxed(&one(sized), 11.0), [50.0, 70.0, 50.0, 70.0], "a point");
}

#[test]
fn a_hidden_child_counts_and_a_turned_child_counts_as_if_it_were_not_turned() {
    let shown = vtx("s", "c", "", 100.0, 100.0, 40.0, 40.0);
    let hidden = "<mxCell id=\"h\" vertex=\"1\" visible=\"0\" parent=\"c\"><mxGeometry x=\"500\" y=\"500\" width=\"40\" height=\"40\" as=\"geometry\"/></mxCell>";
    let cells = [container("c", "1", ""), shown, hidden.to_owned()].concat();
    holds(boxed(&one(&cells), 11.0), [100.0, 100.0, 540.0, 540.0], "both children");
    let turned = vtx("t", "c", "rotation=90;", 100.0, 100.0, 40.0, 20.0);
    let cells = [container("c", "1", ""), turned].concat();
    holds(boxed(&one(&cells), 11.0), [100.0, 100.0, 140.0, 120.0], "the box of 40 by 20 before the turn");
}

#[test]
fn a_connector_child_counts_with_its_free_ends_and_waypoints_and_a_port_does_not() {
    let link = "<mxCell id=\"e\" edge=\"1\" parent=\"c\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"300\" y=\"100\" as=\"targetPoint\"/><Array as=\"points\"><mxPoint x=\"200\" y=\"180\"/></Array></mxGeometry></mxCell>";
    let port =
        "<mxCell id=\"p\" vertex=\"1\" parent=\"c\"><mxGeometry x=\"1\" y=\"1\" width=\"40\" height=\"40\" relative=\"1\" as=\"geometry\"/></mxCell>";
    let cells = format!("{}{link}{port}", container("c", "1", ""));
    holds(boxed(&one(&cells), 11.0), [100.0, 100.0, 300.0, 180.0], "the ends and the waypoint");
}

#[test]
fn a_relative_child_is_placed_on_the_box_the_others_give() {
    let port = "<mxCell id=\"p\" vertex=\"1\" parent=\"c\"><mxGeometry x=\"1\" y=\"0.5\" width=\"10\" height=\"10\" relative=\"1\" as=\"geometry\"/></mxCell>";
    let cells = [container("c", "1", ""), vtx("k", "c", "", 100.0, 100.0, 40.0, 40.0), port.to_owned()].concat();
    let outer = one(&cells);
    let members = S(&outer).members();
    let placed = S(&members[1]);
    close(placed.n("PinX"), 0.45, "5 px past the right side of the box");
    close(placed.n("PinY"), 0.15, "15 px above its bottom");
}

#[test]
fn a_connector_to_the_container_ends_on_the_box_its_children_give() {
    let other = vtx("b", "1", "", 400.0, 100.0, 40.0, 40.0);
    let cells = [container("c", "1", ""), vtx("k", "c", "", 100.0, 100.0, 40.0, 40.0), other, edge("e", "", "b", "c", "")].concat();
    let shapes = top(&read_cells(&cells));
    let connector = shapes.iter().find(|shape| S(shape).has("BeginX")).expect("the connector");
    close(S(connector).n("EndX"), 1.4, "the right side of the children's box");
}

#[test]
fn a_chain_of_containers_is_measured_from_the_leaf_up() {
    const DEPTH: usize = 20;
    let mut cells = String::new();
    for level in 0..DEPTH {
        let parent = if level == 0 { "1".to_owned() } else { format!("c{}", level - 1) };
        cells.push_str(&container(&format!("c{level}"), &parent, "groupPadding=1;"));
    }
    cells.push_str(&vtx("leaf", &format!("c{}", DEPTH - 1), "", 100.0, 100.0, 40.0, 40.0));
    let outer = one(&cells);
    holds(boxed(&outer, 11.0), [80.0, 80.0, 160.0, 160.0], "20 paddings of 1 px");
}

/// A cell that is its own parent is cut from the cycle, and its children still make its box.
#[test]
fn a_container_that_is_its_own_parent_is_measured_once() {
    let cells = [container("c", "c", ""), vtx("k", "c", "", 100.0, 100.0, 40.0, 40.0)].concat();
    let outer = one(&cells);
    holds(boxed(&outer, 11.0), [100.0, 100.0, 140.0, 140.0], "its child");
}

/// The place of the container's own geometry moves its children, as for any parent; the size it holds is not used. Without `transparentBounds=1` the box stays.
#[test]
fn the_size_of_its_own_geometry_is_not_used_and_its_place_moves_the_children() {
    let of_its_own = |keys: &str| {
        let cell = format!(
            "<mxCell id=\"c\" style=\"{keys}groupPadding=20;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"10\" y=\"20\" width=\"300\" height=\"200\" as=\"geometry\"/></mxCell>"
        );
        one(&[cell, vtx("k", "c", "", 100.0, 100.0, 40.0, 40.0)].concat())
    };
    holds(boxed(&of_its_own("transparentBounds=1;"), 11.0), [90.0, 100.0, 170.0, 180.0], "the child's box and the padding");
    holds(boxed(&of_its_own(""), 11.0), [10.0, 20.0, 310.0, 220.0], "its own box");
}

/// The point where the empty geometry stands is not part of the drawing: the page stays one tile when its content is far from it.
#[test]
fn the_empty_geometry_adds_nothing_to_the_extent_of_the_page() {
    let cells = [container("c", "1", ""), vtx("k", "c", "", 3000.0, 100.0, 40.0, 40.0)].concat();
    let read = read_cells(&cells);
    let page = read.doc.pages.get(0).expect("a page");
    close(S(&Shape { sheet: page.sheet.clone(), ..Shape::default() }).n("PageWidth"), 8.5, "one tile across");
}

#[test]
fn the_padding_is_css_padding_and_only_a_lane_has_a_header() {
    for (keys, [x, y, w, h]) in PADDED {
        let cells = [container("c", "1", keys), vtx("a", "c", "", 180.0, 180.0, 80.0, 40.0), vtx("b", "c", "", 300.0, 260.0, 80.0, 40.0)].concat();
        holds(boxed(&one(&cells), 11.0), [x, y, x + w, y + h], keys);
    }
}
