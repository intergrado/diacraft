//! Trim's straight pieces: a piece of one straight segment is a line with a begin and an end.
//! Its frame is a drawn line's. A piece that is one arc is such a shape too, as the
//! Arc tool makes it, with its bow kept. A piece of two segments or more, one with another curve and a closed path keep
//! their box.
//! Numbers are inches on a page of the default scale.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Owner, Resolver, Row, ShapeList, ShapeType, SheetRef, Value};
use diacraft_engine::Session;
use kurbo::{ParamCurve as _, Shape as _};
use serde_json::json;

use crate::draw::shapeops::shapeops::{
    Build, Pt, assert_near, at, built, doc, error_of, flag_of, ids, line, local, num, pose_map, put, rect, row_types, session_with, top,
};
use crate::draw::shapeops::shapeops_cases::{Dir, cells_of, id_of, instance, text_of};
use crate::draw::shapeops::shapeops_trim::ellipse;
use crate::{blank_session, run, snapshot};

const ENDS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// How near a number is that comes from a cut of a curve: the curve is drawn within 1E-7 of the arc.
const ON_A_CURVE: f64 = 1.0e-6;

fn value(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn inches(n: f64) -> Cell {
    Cell::constant(Value::from_text(&format!("{n}"))).with_unit("IN")
}

fn is_line(d: &Document, id: u32) -> bool {
    local(d, id, "BeginX").is_some()
}

/// The two ends of the line `id`, whose four end cells are plain numbers: values with no formula.
fn ends(d: &Document, id: u32) -> (Pt, Pt) {
    let mut at_end = [0.0; 4];
    for (slot, name) in at_end.iter_mut().zip(ENDS) {
        let (formula, value) = local(d, id, name).unwrap_or_else(|| panic!("shape {id} has no {name}: it is not a line"));
        assert_eq!(formula, None, "shape {id}: {name} is a plain number");
        *slot = value.and_then(|v| v.parse().ok()).unwrap_or_else(|| panic!("shape {id}: {name} holds no number"));
    }
    ((at_end[0], at_end[1]), (at_end[2], at_end[3]))
}

fn assert_end(what: &str, got: Pt, want: Pt) {
    assert!((got.0 - want.0).abs() < 1.0e-9 && (got.1 - want.1).abs() < 1.0e-9, "{what}: got {got:?}, want {want:?}");
}

/// Asserts that `id` is a line from `begin` to `end` with the frame of a drawn line, open, of a move and a straight segment.
fn assert_line(d: &Document, id: u32, begin: Pt, end: Pt) {
    let (got_begin, got_end) = ends(d, id);
    assert_end(&format!("shape {id} begins"), got_begin, begin);
    assert_end(&format!("shape {id} ends"), got_end, end);
    let (dx, dy) = (end.0 - begin.0, end.1 - begin.1);
    assert_near("Width, the length of the line", num(d, id, "Width"), dx.hypot(dy));
    assert_near("Height", num(d, id, "Height"), 0.0);
    assert_near("Angle", num(d, id, "Angle"), dy.atan2(dx));
    assert_near("PinX", num(d, id, "PinX"), (begin.0 + end.0) / 2.0);
    assert_near("PinY", num(d, id, "PinY"), (begin.1 + end.1) / 2.0);
    assert_near("LocPinX", num(d, id, "LocPinX"), dx.hypot(dy) / 2.0);
    assert_near("LocPinY", num(d, id, "LocPinY"), 0.0);
    assert_eq!(row_types(d, id, 0), ["MoveTo", "LineTo"]);
    assert_eq!(flag_of(d, id, 0, "NoFill"), 1.0, "a line is open: NoFill 1");
    assert_eq!(local(d, id, "TxtPinX"), None, "a line has no text block cells");
    assert_eq!(d.shape(&at(d, id)).unwrap().kind, ShapeType::Shape);
    assert_eq!(d.shape(&at(d, id)).unwrap().master, None);
}

fn trim(s: &mut Session, operands: &[u32]) -> Vec<u32> {
    ids(&run(s, "shape.trim", json!({"ids": operands})), "ids")
}

// ----: a rectangle and a line -------------------------------------------------------------------------------------------

#[test]
fn a_straight_piece_of_a_rectangle_and_of_a_line_is_a_line_and_the_bent_ones_keep_their_box() {
    let mut s = session_with(vec![rect(1, (0.0, 0.0, 4.0, 2.0)).build(), line(2, (2.0, -1.0), (2.0, 3.0)).build()]);
    let made = trim(&mut s, &[1, 2]);
    assert_eq!(made.len(), 6);
    let d = doc(&s);
    // R's piece along its lower edge, then its two pieces of three segments.
    assert_line(d, made[0], (0.0, 0.0), (2.0, 0.0));
    for (id, pin) in [(made[1], (3.0, 1.0)), (made[2], (1.0, 1.0))] {
        assert!(!is_line(d, id), "a piece of three segments keeps its box");
        for (cell, want) in [("Width", 2.0), ("Height", 2.0), ("PinX", pin.0), ("PinY", pin.1), ("Angle", 0.0)] {
            assert_near(cell, num(d, id, cell), want);
        }
    }
    // The line's three pieces run as the line was drawn, upwards.
    assert_line(d, made[3], (2.0, -1.0), (2.0, 0.0));
    assert_line(d, made[4], (2.0, 0.0), (2.0, 2.0));
    assert_line(d, made[5], (2.0, 2.0), (2.0, 3.0));
}

// ----: the table of lines that lie on one another -----------------------------------------------------------------------

/// Trim of the lines `drawn`, on a page of their own: each made shape is a line with the ends `want`, in order, and one Undo gives the drawn
/// shapes back.
fn assert_lines(what: &str, drawn: &[(Pt, Pt)], want: &[(Pt, Pt)]) {
    let shapes = drawn.iter().zip(1_u32..).map(|((from, to), id)| line(id, *from, *to).build()).collect();
    let mut s = session_with(shapes);
    let before = snapshot(&s);
    let made = trim(&mut s, &(1..=u32::try_from(drawn.len()).unwrap()).collect::<Vec<_>>());
    assert_eq!(made.len(), want.len(), "{what}: {made:?}");
    let d = doc(&s);
    for (id, (begin, end)) in made.iter().zip(want) {
        assert_line(d, *id, *begin, *end);
    }
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Trim"), "{what}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), before.document.as_ref().unwrap(), "{what}: one Undo gives the drawn shapes back");
}

#[test]
fn each_piece_of_the_table_of_lines_on_one_another_is_a_line_with_plain_ends() {
    let at_y5 = |from: f64, to: f64| ((from, 5.0), (to, 5.0));
    assert_lines("a", &[at_y5(1.0, 5.0), at_y5(3.0, 7.0)], &[at_y5(1.0, 3.0), at_y5(3.0, 5.0), at_y5(3.0, 5.0), at_y5(5.0, 7.0)]);
    assert_lines("b", &[at_y5(1.0, 7.0), at_y5(3.0, 5.0)], &[at_y5(1.0, 3.0), at_y5(3.0, 5.0), at_y5(5.0, 7.0), at_y5(3.0, 5.0)]);
    assert_lines("c", &[at_y5(1.0, 5.0), at_y5(1.0, 5.0)], &[at_y5(1.0, 5.0), at_y5(1.0, 5.0)]);
    assert_lines("e", &[at_y5(1.0, 5.0)], &[at_y5(1.0, 5.0)]);
    // A line drawn from right to left gives pieces that run from right to left.
    assert_lines("e, right to left", &[at_y5(5.0, 1.0)], &[at_y5(5.0, 1.0)]);
}

#[test]
fn a_line_on_an_edge_of_a_rectangle_gives_the_shared_stretch_as_two_lines_one_of_each_direction() {
    let mut s = session_with(vec![rect(1, (2.0, 4.0, 6.0, 6.0)).build(), line(2, (3.0, 6.0), (5.0, 6.0)).build()]);
    let made = trim(&mut s, &[1, 2]);
    assert_eq!(made.len(), 4);
    let d = doc(&s);
    assert!(!is_line(d, made[0]) && !is_line(d, made[2]), "the two bent pieces of the rectangle keep their box");
    assert_line(d, made[1], (5.0, 6.0), (3.0, 6.0));
    assert_line(d, made[3], (3.0, 6.0), (5.0, 6.0));
}

#[test]
fn a_closed_path_keeps_its_box() {
    // A square nothing crosses keeps its closed box.
    let mut s = session_with(vec![rect(1, (0.0, 0.0, 1.0, 1.0)).build()]);
    let made = trim(&mut s, &[1]);
    assert!(!is_line(doc(&s), made[0]));
}

#[test]
fn a_flipped_operand_gives_a_line_that_begins_where_the_drawn_path_begins() {
    let mut s = session_with(vec![line(1, (0.0, 0.0), (4.0, 0.0)).flip(true, false).build()]);
    let made = trim(&mut s, &[1]);
    assert_line(doc(&s), made[0], (4.0, 0.0), (0.0, 0.0));
}

// ----: inside a turned group --------------------------------------------------------------------------------------------

#[test]
fn a_line_in_a_turned_group_gives_a_line_in_the_group_drawn_where_it_was() {
    // A group with its lower left corner at (3, 3), turned by 90 degrees about that corner, holding the line from (0, 0) to (2, 0).
    let group = Build::new(1, 2.0, 2.0).pin(3.0, 3.0).cell("LocPinX", inches(0.0)).cell("LocPinY", inches(0.0)).angle_degrees(90.0);
    let mut group = group.build();
    group.kind = ShapeType::Group;
    group.children = ShapeList::from_vec(vec![Arc::new(line(2, (0.0, 0.0), (2.0, 0.0)).build())]);
    let mut s = session_with(vec![group]);
    let made = trim(&mut s, &[2]);
    assert_eq!(made.len(), 1);
    let d = doc(&s);
    let members: Vec<u32> = d.shape(&at(d, 1)).unwrap().children.iter().map(|m| m.id).collect();
    assert_eq!(members, made, "the line is the group's member");
    assert_line(d, made[0], (0.0, 0.0), (2.0, 0.0));
    let on_page = |p: Pt| pose_map(d, 1) * kurbo::Point::new(p.0, p.1);
    let (begin, end) = ends(d, made[0]);
    let (begin, end) = (on_page(begin), on_page(end));
    assert_end("begin on the page", (begin.x, begin.y), (3.0, 3.0));
    assert_end("end on the page", (end.x, end.y), (3.0, 5.0));
}

// ----: the look ----------------------------------------------------------------------------------------------------------

#[test]
fn each_line_takes_the_first_shapes_line_format_with_its_arrowheads_and_layer_and_no_text() {
    let mut s = session_with(vec![
        line(1, (0.0, 0.0), (4.0, 0.0))
            .cell("LineColor", value("#FF0000"))
            .cell("BeginArrow", value("4"))
            .cell("EndArrow", value("5"))
            .cell("LayerMember", value("0"))
            .text("A")
            .build(),
        line(2, (2.0, -1.0), (2.0, 1.0)).cell("LineColor", value("#0000FF")).cell("BeginArrow", value("1")).text("B").build(),
    ]);
    let made = trim(&mut s, &[1, 2]);
    assert_eq!(made.len(), 4);
    let d = doc(&s);
    for id in &made {
        assert!(is_line(d, *id));
        for (name, want) in [("LineColor", "#FF0000"), ("BeginArrow", "4"), ("EndArrow", "5"), ("LayerMember", "0")] {
            assert_eq!(local(d, *id, name).and_then(|(_, v)| v).as_deref(), Some(want), "shape {id}: {name}");
        }
        assert_eq!(text_of(d, *id), None);
    }
}

// ---- glue -----------------------------------------------------------------------------------------------------------------------

#[test]
fn a_connector_glues_to_a_line_and_the_end_of_a_line_glues_to_a_box() {
    let mut s = blank_session();
    let target = instance(&mut s, (6.0, 1.0, 7.0, 2.0));
    put(&mut s, vec![line(10, (0.0, 0.0), (4.0, 0.0)).build(), line(11, (2.0, -1.0), (2.0, 1.0)).build()]);
    let made = trim(&mut s, &[10, 11]);
    assert_eq!(made.len(), 4);
    let glued_to = |d: &Document, from: u32, to: u32| d.page(1).unwrap().connects.iter().any(|c| c.from_sheet == from && c.to_sheet == to);
    let answer = run(&mut s, "connector.add", json!({"from": {"id": target, "point": 0}, "to": {"id": made[0]}}));
    let connector = id_of(&answer);
    assert!(glued_to(doc(&s), connector, made[0]), "a connector is glued to the line");
    run(&mut s, "connector.reconnect", json!({"id": made[1], "end": "end", "target": {"id": target, "point": 1}}));
    assert!(glued_to(doc(&s), made[1], target), "the line's end is glued to the box");
    assert!(is_line(doc(&s), made[1]));
}

// ---- operations used on the new lines -------------------------------------------------------------------------------------------

#[test]
fn the_new_lines_take_the_operations_as_drawn_lines_do() {
    let mut s = session_with(vec![line(1, (0.0, 0.0), (4.0, 0.0)).build(), line(2, (2.0, -1.0), (2.0, 1.0)).build()]);
    let made = trim(&mut s, &[1, 2]);
    assert_eq!(made.len(), 4);
    let again = trim(&mut s, &[made[0]]);
    assert_eq!(again.len(), 1);
    assert_line(doc(&s), again[0], (0.0, 0.0), (2.0, 0.0));
    let joined = ids(&run(&mut s, "shape.join", json!({"ids": [again[0], made[1]]})), "ids");
    assert_eq!(joined.len(), 1);
    assert!(!is_line(doc(&s), joined[0]), "Join is as it was: its shape has a box");
    let offset = ids(&run(&mut s, "shape.offset", json!({"ids": [made[2]], "distance": 0.25})), "ids");
    assert_eq!(offset.len(), 2);
    let why = error_of(&mut s, "shape.union", &json!({"ids": [made[2], made[3]]}));
    assert!(why.to_string().contains("needs a fill area"), "{why}");
}

// ---- files ----------------------------------------------------------------------------------------------------------------------

/// The ends of each line of the first page, in the order of its shapes.
fn lines_on_first_page(s: &Session) -> Vec<(Pt, Pt)> {
    let d = doc(s);
    let page = d.pages.get(0).unwrap();
    let resolver = Resolver::new(d);
    let mut found = Vec::new();
    for shape in page.shapes.iter() {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(page.id), shape.id).unwrap());
        let number = |name: &str| {
            resolver.resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        };
        if let [Some(bx), Some(by), Some(ex), Some(ey)] = ENDS.map(number) {
            found.push(((bx, by), (ex, ey)));
        }
    }
    found
}

#[test]
fn the_lines_stay_lines_with_their_ends_through_each_format() {
    for (extension, tolerance) in [("diacraft", 1.0e-9), ("vsdx", 1.0e-9), ("odg", 1.0e-3), ("drawio", 1.0e-3)] {
        // All of it on the page: a `.drawio` file moves a drawing that reaches past the page's edge.
        let mut s = session_with(vec![rect(1, (1.0, 2.0, 5.0, 4.0)).build(), line(2, (3.0, 1.0), (3.0, 5.0)).build()]);
        let made = trim(&mut s, &[1, 2]);
        let want = lines_on_first_page(&s);
        assert_eq!(want.len(), 4, "{extension}: the lower edge of the rectangle and the three pieces of the line");
        let dir = Dir::new();
        let path = dir.path(&format!("out.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut reopened = Session::isolated();
        run(&mut reopened, "file.open", json!({"path": path}));
        let got = lines_on_first_page(&reopened);
        assert_eq!(got.len(), want.len(), "{extension}: {got:?}");
        for (begin, end) in &want {
            let near = |a: Pt, b: Pt| (a.0 - b.0).abs() <= tolerance && (a.1 - b.1).abs() <= tolerance;
            assert!(got.iter().any(|(b, e)| near(*b, *begin) && near(*e, *end)), "{extension}: no line from {begin:?} to {end:?} in {got:?}");
        }
        if extension == "diacraft" || extension == "vsdx" {
            for id in &made {
                assert_eq!(cells_of(doc(&s), *id), cells_of(doc(&reopened), *id), "{extension}: shape {id}");
            }
        }
        assert_eq!(top(doc(&s)), made);
    }
}

// ----: the pieces of an arc ------------------------------------------------------------------------------------------------

fn close(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() < ON_A_CURVE, "{what}: got {got}, want {want}");
}

/// The formula of the cell `name` in the second row of the shape's path.
fn second_row_formula(d: &Document, id: u32, name: &str) -> String {
    let wanted = format!("Geometry[Some(0)].1:EllipticalArcTo.{name}");
    cells_of(d, id).into_iter().find(|cell| cell.0 == wanted).and_then(|cell| cell.1).unwrap_or_default()
}

/// Asserts that `id` is a shape with a begin at `begin` and an end at `end` whose path is one arc of the ellipse about `centre` with the half-axes
/// `radii` along x and y, as far as `bow` from its chord, in the frame and the cells of an arc that the Arc tool draws.
fn assert_arc(d: &Document, id: u32, begin: Pt, end: Pt, bow: f64, (centre, radii): (Pt, Pt)) {
    let [bx, by, ex, ey] = ENDS.map(|name| {
        let (formula, _) = local(d, id, name).unwrap_or_else(|| panic!("shape {id} has no {name}: it has no two ends"));
        assert_eq!(formula, None, "shape {id}: {name} is a plain number");
        num(d, id, name)
    });
    for (what, got, want) in [("BeginX", bx, begin.0), ("BeginY", by, begin.1), ("EndX", ex, end.0), ("EndY", ey, end.1)] {
        close(&format!("shape {id} {what}"), got, want);
    }
    let (dx, dy) = (end.0 - begin.0, end.1 - begin.1);
    close("Width, the chord", num(d, id, "Width"), dx.hypot(dy));
    close("Height, the bow", num(d, id, "Height"), bow);
    // A chord along x toward the left is 180 degrees from either side.
    let off = (num(d, id, "Angle") - dy.atan2(dx)).rem_euclid(std::f64::consts::TAU);
    close("Angle, off the chord's direction", off.min(std::f64::consts::TAU - off), 0.0);
    close("PinX", num(d, id, "PinX"), (begin.0 + end.0) / 2.0);
    close("PinY", num(d, id, "PinY"), (begin.1 + end.1) / 2.0);
    close("LocPinX", num(d, id, "LocPinX"), dx.hypot(dy) / 2.0);
    assert_eq!(row_types(d, id, 0), ["MoveTo", "EllipticalArcTo"], "shape {id}");
    assert_eq!(flag_of(d, id, 0, "NoFill"), 1.0, "an arc is open: NoFill 1");
    assert_eq!(second_row_formula(d, id, "X"), "Width*1", "shape {id}: the path ends at the end");
    assert!(second_row_formula(d, id, "C").starts_with("_ELLIPSE_THETA("), "shape {id}: {}", second_row_formula(d, id, "C"));
    assert!(second_row_formula(d, id, "D").starts_with("_ELLIPSE_ECC("), "shape {id}: {}", second_row_formula(d, id, "D"));
    assert_eq!(local(d, id, "TxtPinX"), None, "it has no text block cells");
    assert_eq!(d.shape(&at(d, id)).unwrap().kind, ShapeType::Shape);
    assert_eq!(d.shape(&at(d, id)).unwrap().master, None);
    // What is drawn runs from the begin to the end along the ellipse.
    let mut path = built(d, id)[0].1.clone();
    path.apply_affine(pose_map(d, id));
    let segments: Vec<kurbo::PathSeg> = path.segments().collect();
    let (first, last) = (segments[0].start(), segments[segments.len() - 1].end());
    close("drawn from x", first.x, begin.0);
    close("drawn from y", first.y, begin.1);
    close("drawn to x", last.x, end.0);
    close("drawn to y", last.y, end.1);
    for segment in &segments {
        for k in 0..=8 {
            let p = segment.eval(f64::from(k) / 8.0);
            let out = ((p.x - centre.0) / radii.0).hypot((p.y - centre.1) / radii.1);
            close("a point of the arc on its ellipse", out, 1.0);
        }
    }
}

/// An arc drawn with the Arc tool from `from` to `to`: a quarter of the ellipse whose half-axes are the sides of the drag, to the left of the way.
fn arc_drawn(s: &mut Session, from: Pt, to: Pt) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "arc", "points": [[from.0, from.1], [to.0, to.1]]})))
}

fn row(ix: u32, kind: &str, cells: &[(&str, f64)]) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
    for (name, n) in cells {
        row.cells.insert(CellName::new(name), inches(*n));
    }
    Arc::new(row)
}

/// The circle of radius 1 about the origin as two `ArcTo` rows, from (1, 0) anticlockwise. Its local frame is the page's.
fn two_half_circles(id: u32) -> Build {
    let rows = vec![
        row(1, "MoveTo", &[("X", 1.0), ("Y", 0.0)]),
        row(2, "ArcTo", &[("X", -1.0), ("Y", 0.0), ("A", 1.0)]),
        row(3, "ArcTo", &[("X", 1.0), ("Y", 0.0), ("A", 1.0)]),
    ];
    Build::new(id, 1.0, 1.0).pin(0.5, 0.5).raw_section(rows, true)
}

#[test]
fn the_pieces_of_an_arc_are_shapes_with_a_begin_and_an_end_that_keep_the_bow() {
    let mut s = blank_session();
    // A quarter of the circle of radius 2 about (3, 1), from (1, 1) to (3, 3), and a line from its centre across it.
    let arc = arc_drawn(&mut s, (1.0, 1.0), (3.0, 3.0));
    put(&mut s, vec![line(20, (3.0, 1.0), (1.0, 3.0)).build()]);
    let before = snapshot(&s);
    let made = trim(&mut s, &[arc, 20]);
    assert_eq!(made.len(), 4);
    let d = doc(&s);
    let root = std::f64::consts::SQRT_2;
    let cut = (3.0 - root, 1.0 + root);
    let half = (std::f64::consts::PI / 8.0).sin_cos();
    let bow = 2.0 * (1.0 - half.1);
    assert_arc(d, made[0], (1.0, 1.0), cut, bow, ((3.0, 1.0), (2.0, 2.0)));
    assert_arc(d, made[1], cut, (3.0, 3.0), bow, ((3.0, 1.0), (2.0, 2.0)));
    assert!(is_line(d, made[2]) && is_line(d, made[3]));
    assert_eq!(row_types(d, made[2], 0), ["MoveTo", "LineTo"]);
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Trim"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), before.document.as_ref().unwrap(), "one Undo gives the drawn shapes back");
}

#[test]
fn the_pieces_of_a_circle_that_are_one_arc_are_such_shapes_the_longer_way_round_too() {
    // A circle of radius 1 about the origin and a chord across it: arcs of 30, 120 and 210 degrees, then the chord's three pieces.
    let mut s = session_with(vec![ellipse(1, (-1.0, -1.0, 1.0, 1.0)).build(), line(2, (-2.0, 0.5), (2.0, 0.5)).build()]);
    let made = trim(&mut s, &[1, 2]);
    assert_eq!(made.len(), 6);
    let d = doc(&s);
    let x = 0.75_f64.sqrt();
    let sag = |degrees: f64| 1.0 - (degrees.to_radians() / 2.0).cos();
    let unit = ((0.0, 0.0), (1.0, 1.0));
    assert_arc(d, made[0], (1.0, 0.0), (x, 0.5), sag(30.0), unit);
    assert_arc(d, made[1], (x, 0.5), (-x, 0.5), sag(120.0), unit);
    assert_arc(d, made[2], (-x, 0.5), (1.0, 0.0), sag(210.0), unit);
    assert!(made[3..].iter().all(|id| is_line(d, *id) && row_types(d, *id, 0) == ["MoveTo", "LineTo"]), "the chord's pieces are lines");
}

#[test]
fn the_halves_of_an_oval_are_arcs_of_it() {
    // The rectangle's top cuts the oval in the box (2, 2) to (3, 6) at (3, 4), where it starts, and at (2, 4).
    let mut s = session_with(vec![rect(1, (1.0, 1.0, 4.0, 4.0)).build(), ellipse(2, (2.0, 2.0, 3.0, 6.0)).build()]);
    let made = trim(&mut s, &[1, 2]);
    assert_eq!(made.len(), 5);
    let d = doc(&s);
    let oval = ((2.5, 4.0), (0.5, 2.0));
    assert_arc(d, made[3], (3.0, 4.0), (2.0, 4.0), 2.0, oval);
    assert_arc(d, made[4], (2.0, 4.0), (3.0, 4.0), 2.0, oval);
}

#[test]
fn an_arc_of_a_flipped_shape_keeps_the_side_it_bows_to_on_the_page() {
    // In the shape, half a circle from (0, 0) to (2, 0) that bows down; flipped, it runs from right to left on the page and still bows down.
    let rows = vec![row(1, "MoveTo", &[("X", 0.0), ("Y", 0.0)]), row(2, "ArcTo", &[("X", 2.0), ("Y", 0.0), ("A", 1.0)])];
    let mut s = session_with(vec![Build::new(1, 2.0, 2.0).pin(5.0, 5.0).flip(true, false).raw_section(rows, true).build()]);
    let made = trim(&mut s, &[1]);
    assert_eq!(made.len(), 1);
    let d = doc(&s);
    assert_arc(d, made[0], (6.0, 4.0), (4.0, 4.0), 1.0, ((5.0, 4.0), (1.0, 1.0)));
    let mut path = built(d, made[0])[0].1.clone();
    path.apply_affine(pose_map(d, made[0]));
    close("its lowest point", path.bounding_box().y0, 3.0);
}

#[test]
fn an_arc_that_nothing_cuts_comes_back_as_the_arc_tool_made_it() {
    let mut s = blank_session();
    // Sides of 2 and 1: a quarter of an ellipse.
    let drawn = arc_drawn(&mut s, (1.0, 1.0), (3.0, 2.0));
    let old: Vec<_> = cells_of(doc(&s), drawn);
    let made = trim(&mut s, &[drawn]);
    assert_eq!(made.len(), 1);
    let new = cells_of(doc(&s), made[0]);
    let frame = ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"];
    let of_the_arc = |name: &str| frame.contains(&name) || name.starts_with("Geometry");
    // The kind of a formula: what it multiplies or calls.
    let kind = |f: &Option<String>| f.as_ref().map(|f| f.split(['*', '(']).next().unwrap_or_default().to_owned());
    for (name, formula, value, unit) in old.iter().filter(|cell| of_the_arc(&cell.0)) {
        let (_, f, v, u) = new.iter().find(|cell| cell.0 == *name).unwrap_or_else(|| panic!("the new arc has no {name}"));
        assert_eq!((kind(f), u), (kind(formula), unit), "{name}");
        match (value.as_ref().and_then(|v| v.parse::<f64>().ok()), v.as_ref().and_then(|v| v.parse::<f64>().ok())) {
            (Some(want), Some(got)) => close(name, got, want),
            _ => assert_eq!(v, value, "{name}"),
        }
    }
    assert_eq!(new.iter().filter(|c| of_the_arc(&c.0)).count(), old.iter().filter(|c| of_the_arc(&c.0)).count());
}

#[test]
fn a_piece_of_two_arcs_and_a_curve_that_is_no_arc_keep_their_box() {
    // The line x = 0.5 cuts the circle of two halves at 60 degrees above and below, and it is cut at its start: the middle piece crosses from one
    // row to the other.
    let mut s = session_with(vec![two_half_circles(1).build(), line(2, (0.5, -2.0), (0.5, 2.0)).build()]);
    let made = trim(&mut s, &[1, 2]);
    assert_eq!(made.len(), 6);
    let d = doc(&s);
    let y = 0.75_f64.sqrt();
    let unit = ((0.0, 0.0), (1.0, 1.0));
    let bow = 1.0 - (std::f64::consts::PI / 6.0).cos();
    assert_arc(d, made[0], (1.0, 0.0), (0.5, y), bow, unit);
    assert!(!is_line(d, made[1]), "a piece of two arcs keeps its box");
    assert_arc(d, made[2], (0.5, -y), (1.0, 0.0), bow, unit);
    // A cubic that is no arc, cut in two.
    let rows = vec![
        row(1, "MoveTo", &[("X", 0.0), ("Y", 0.0)]),
        row(2, "RelCubBezTo", &[("X", 2.0), ("Y", 0.0), ("A", 0.0), ("B", 2.0), ("C", 2.0), ("D", 2.0)]),
    ];
    let curve = Build::new(1, 1.0, 1.0).pin(0.5, 0.5).raw_section(rows, true).build();
    let mut s = session_with(vec![curve, line(2, (1.0, -1.0), (1.0, 3.0)).build()]);
    let made = trim(&mut s, &[1, 2]);
    assert_eq!(made.len(), 4);
    assert!(made[..2].iter().all(|id| !is_line(doc(&s), *id)), "a curve that is no arc keeps its box");
}

#[test]
fn each_piece_finds_the_arc_of_its_own_row_in_a_section_of_many_rows_and_two_paths() {
    // A first path of a line, a shallow arc and a cubic; a second of half a circle; and an oval in a second section.
    let path = vec![
        row(1, "MoveTo", &[("X", 0.0), ("Y", 0.0)]),
        row(2, "LineTo", &[("X", 1.0), ("Y", 0.0)]),
        row(3, "ArcTo", &[("X", 3.0), ("Y", 0.0), ("A", 0.5)]),
        row(4, "RelCubBezTo", &[("X", 5.0), ("Y", 0.0), ("A", 3.0), ("B", 1.0), ("C", 5.0), ("D", 1.0)]),
        row(5, "MoveTo", &[("X", 6.0), ("Y", 0.0)]),
        row(6, "EllipticalArcTo", &[("X", 8.0), ("Y", 0.0), ("A", 7.0), ("B", -1.0), ("C", 0.0), ("D", 1.0)]),
    ];
    let oval = vec![row(1, "Ellipse", &[("X", 10.0), ("Y", 0.0), ("A", 11.0), ("B", 0.0), ("C", 10.0), ("D", 0.5)])];
    let shape = Build::new(1, 1.0, 1.0).pin(0.5, 0.5).raw_section(path, true).raw_section(oval, true).build();
    // Upright lines that cross inside rows, none at a joint.
    let mut shapes = vec![shape];
    shapes.extend([1.5, 2.5, 4.0, 6.5, 7.5, 10.0].into_iter().zip(2_u32..).map(|(x, id)| line(id, (x, -2.0), (x, 2.0)).build()));
    let mut s = session_with(shapes);
    let made = trim(&mut s, &[1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(made.len(), 23);
    let d = doc(&s);
    assert!([0, 2, 3].into_iter().all(|k| !is_line(d, made[k])), "a piece of two rows, or of a cubic, keeps its box");
    let dip = (1.25_f64 * 1.25 - 0.25).sqrt();
    assert_arc(d, made[1], (1.5, 0.75 - dip), (2.5, 0.75 - dip), 1.25 - dip, ((2.0, 0.75), (1.25, 1.25)));
    let y = -0.75_f64.sqrt();
    let sixth = 1.0 - (std::f64::consts::PI / 6.0).cos();
    let half_circle = ((7.0, 0.0), (1.0, 1.0));
    assert_arc(d, made[4], (6.0, 0.0), (6.5, y), sixth, half_circle);
    assert_arc(d, made[5], (6.5, y), (7.5, y), sixth, half_circle);
    assert_arc(d, made[6], (7.5, y), (8.0, 0.0), sixth, half_circle);
    let quarter = (std::f64::consts::SQRT_2 - 1.0) / 5.0_f64.sqrt();
    let in_oval = ((10.0, 0.0), (1.0, 0.5));
    assert_arc(d, made[7], (11.0, 0.0), (10.0, 0.5), quarter, in_oval);
    assert_arc(d, made[8], (10.0, 0.5), (10.0, -0.5), 1.0, in_oval);
    assert_arc(d, made[9], (10.0, -0.5), (11.0, 0.0), quarter, in_oval);
}

#[test]
fn a_connector_glues_to_an_arc_piece_and_the_end_of_one_glues_to_a_box() {
    let mut s = blank_session();
    let target = instance(&mut s, (6.0, 1.0, 7.0, 2.0));
    let arc = arc_drawn(&mut s, (1.0, 1.0), (3.0, 3.0));
    put(&mut s, vec![line(20, (3.0, 1.0), (1.0, 3.0)).build()]);
    let made = trim(&mut s, &[arc, 20]);
    let glued_to = |d: &Document, from: u32, to: u32| d.page(1).unwrap().connects.iter().any(|c| c.from_sheet == from && c.to_sheet == to);
    let answer = run(&mut s, "connector.add", json!({"from": {"id": target, "point": 0}, "to": {"id": made[0]}}));
    assert!(glued_to(doc(&s), id_of(&answer), made[0]), "a connector is glued to the arc");
    run(&mut s, "connector.reconnect", json!({"id": made[1], "end": "end", "target": {"id": target, "point": 1}}));
    let d = doc(&s);
    assert!(glued_to(d, made[1], target), "the arc's end is glued to the box");
    assert_eq!(row_types(d, made[1], 0), ["MoveTo", "EllipticalArcTo"], "it stays one arc");
    let mut path = built(d, made[1])[0].1.clone();
    path.apply_affine(pose_map(d, made[1]));
    let last = path.segments().last().unwrap().end();
    close("it is drawn to its end, x", last.x, num(d, made[1], "EndX"));
    close("it is drawn to its end, y", last.y, num(d, made[1], "EndY"));
}

#[test]
fn the_arc_pieces_keep_their_ends_and_their_rows_through_the_formats_that_hold_cells() {
    for extension in ["diacraft", "vsdx"] {
        let mut s = blank_session();
        let arc = arc_drawn(&mut s, (1.0, 1.0), (3.0, 3.0));
        put(&mut s, vec![line(20, (3.0, 1.0), (1.0, 3.0)).build()]);
        let made = trim(&mut s, &[arc, 20]);
        let dir = Dir::new();
        let path = dir.path(&format!("out.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut reopened = Session::isolated();
        run(&mut reopened, "file.open", json!({"path": path}));
        for id in &made {
            assert_eq!(cells_of(doc(&s), *id), cells_of(doc(&reopened), *id), "{extension}: shape {id}");
        }
    }
}
