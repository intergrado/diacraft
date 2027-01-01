//! A shape whose `ShapeFixedCode` says that its connection points do not count (flag 32, vector), or that a line takes them alone (flag 64),
//! for an end glued to the whole of it. `side_points.rs` has the shapes with neither.

use diacraft_doc::{CellAddr, CellEdit, Owner, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, dragged_paths};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_whole::reopened;
use crate::draw::route::route_around::{box_of, enters};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num, route};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, check_session, run};

/// How far a place may stand from the one meant, in inches.
const NEAR: f64 = 1.0e-6;

/// A task as another program's drawing holds one: its size, and where the first stands.
const TASK: P = (1.0, 0.75);
const FIRST: P = (3.0, 5.0);

type P = (f64, f64);

/// The master of a task that holds `flags` in its `ShapeFixedCode`: a box of 1 by 0.75 in with three points on each side, a quarter of the side apart, that face no way.
fn task_master(flags: u8) -> String {
    let row = |ix: usize, (across, up): P| {
        let (x, y) = (across * TASK.0, up * TASK.1);
        format!(
            r#"<Row IX="{ix}"><Cell N="X" V="{x}" F="Width*{across}"/><Cell N="Y" V="{y}" F="Height*{up}"/><Cell N="DirX" V="0"/><Cell N="DirY" V="0"/></Row>"#
        )
    };
    let quarters = [0.25, 0.5, 0.75];
    // The left side and the top from their low ends, the right side and the bottom from their high ones.
    let sides = quarters.map(|up| (0.0, up)).into_iter().chain(quarters.map(|across| (across, 1.0)));
    let sides = sides.chain(quarters.map(|down| (1.0, 1.0 - down))).chain(quarters.map(|back| (1.0 - back, 0.0)));
    let points: String = sides.enumerate().map(|(ix, at)| row(ix, at)).collect();
    let corner = |ix: usize, kind: &str, (x, y): P| format!(r#"<Row T="{kind}" IX="{ix}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row>"#);
    let outline: String = [("MoveTo", (0.0, 0.0)), ("LineTo", (1.0, 0.0)), ("LineTo", (1.0, 0.75)), ("LineTo", (0.0, 0.75)), ("LineTo", (0.0, 0.0))]
        .into_iter()
        .enumerate()
        .map(|(ix, (kind, at))| corner(ix + 1, kind, at))
        .collect();
    format!(
        r#"<Shape ID="5" Type="Shape"><Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.375"/><Cell N="Width" V="1"/><Cell N="Height" V="0.75"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.375" F="Height*0.5"/><Cell N="ShapeFixedCode" V="{flags}"/><Section N="Connection">{points}</Section><Section N="Geometry" IX="0"><Cell N="NoFill" V="0"/>{outline}</Section></Shape>"#
    )
}

/// A drawing of another program with two tasks of a master that holds `flags`, shapes 1 and 2, at [`FIRST`] and at `second`, the first with the cells `own` of its own.
fn tasks(flags: u8, second: P, own: &str) -> (Session, Dir) {
    let task =
        |id: u32, at: P, own: &str| shape_with(id, r#" Master="7""#, &format!(r#"<Cell N="PinX" V="{}"/><Cell N="PinY" V="{}"/>{own}"#, at.0, at.1));
    let page = PageSpec::new(1, "Page-1")
        .sheet(r#"<Cell N="PageWidth" V="12"/><Cell N="PageHeight" V="12"/><Cell N="DrawingResizeType" V="2"/>"#)
        .shapes(&format!("{}{}", task(1, FIRST, own), task(2, second, "")));
    let dir = Dir::new();
    let path = dir.path("tasks.vsdx");
    std::fs::write(&path, VsdxBuilder::new().master(MasterSpec::new(7, "Activity").shapes(&task_master(flags))).page(page).build()).unwrap();
    (reopened(&path), dir)
}

/// A connector from `from` to `to` of page 1.
fn joined(s: &mut Session, from: Value, to: Value) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": 1, "from": from, "to": to})))
}

/// The begin and the end of connector `line`.
fn ends(s: &Session, line: u32) -> [P; 2] {
    let d = doc(s);
    [(num(d, line, "BeginX"), num(d, line, "BeginY")), (num(d, line, "EndX"), num(d, line, "EndY"))]
}

#[track_caller]
fn assert_ends(s: &Session, line: u32, want: [P; 2], what: &str) {
    let (got, path) = (ends(s, line), route(doc(s), line));
    let near = |a: P, b: P| (a.0 - b.0).abs() < NEAR && (a.1 - b.1).abs() < NEAR;
    assert!(near(got[0], want[0]) && near(got[1], want[1]), "{what}: the ends are {got:?}, want {want:?}");
    assert!(near(path[0], want[0]) && near(path[path.len() - 1], want[1]), "{what}: the line is {path:?}, want {want:?}");
    assert_eq!(check_session(s), Ok(()), "{what}");
}

/// The place of the second task beside the first, `by` higher.
fn beside(by: f64) -> P {
    (FIRST.0 + 3.0, FIRST.1 + by)
}

/// The two ends in the middle of the stretch that the tasks at [`FIRST`] and [`beside`] it share.
fn in_the_stretch(by: f64) -> [P; 2] {
    [(FIRST.0 + 0.5, FIRST.1 + by / 2.0), (FIRST.0 + 2.5, FIRST.1 + by / 2.0)]
}

#[test]
fn the_ends_slide_to_the_middle_of_the_shared_stretch_as_between_shapes_with_no_point() {
    for step in -6..=6 {
        let by = f64::from(step) / 10.0;
        let below = (FIRST.0 + by, FIRST.1 - 2.0);
        let upright = [(FIRST.0 + by / 2.0, FIRST.1 - 0.375), (FIRST.0 + by / 2.0, FIRST.1 - 1.625)];
        for (second, want) in [(beside(by), in_the_stretch(by)), (below, upright)] {
            let what = format!("the second task at {second:?}");
            let (mut s, _dir) = tasks(32, second, "");
            let line = joined(&mut s, json!({"id": 1}), json!({"id": 2}));
            assert_ends(&s, line, want, &what);
            // Two drawn rectangles of a task's size have the same line.
            let mut plain = blank_session();
            let [a, b] = [FIRST, second].map(|(x, y)| {
                let corners = [[x - 0.5, y - 0.375], [x + 0.5, y + 0.375]];
                id_of(&run(&mut plain, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": corners})))
            });
            assert!(connection_points(doc(&plain), 1, a).is_empty(), "a drawn rectangle has no point");
            let drawn = joined(&mut plain, json!({"id": a}), json!({"id": b}));
            assert_ends(&plain, drawn, want, &format!("{what}, drawn"));
        }
    }
}

#[test]
fn two_tasks_that_share_nothing_are_joined_by_one_bend_between_side_middles() {
    let (mut s, _dir) = tasks(32, (5.0, 5.75), "");
    let line = joined(&mut s, json!({"id": 1}), json!({"id": 2}));
    assert_ends(&s, line, [(3.5, 5.0), (5.0, 5.375)], "0.75 in higher");
    assert_eq!(route(doc(&s), line).len(), 3, "one bend");
}

#[test]
fn the_flag_counts_beside_the_others_and_a_shape_takes_it_away_with_a_cell_of_its_own() {
    // With the second task 0.25 in higher, the shortest way between the points is level, from three quarters up the first to the middle of the second.
    let second = beside(0.25);
    let on_points = [(FIRST.0 + 0.5, FIRST.1 + 0.1875), (FIRST.0 + 2.5, FIRST.1 + 0.25)];
    let level_with_the_first = [(FIRST.0 + 0.5, FIRST.1), (FIRST.0 + 2.5, FIRST.1)];
    for (flags, own, want) in [
        (0, "", on_points),
        (1, "", on_points),
        (128, "", on_points),
        (129, "", on_points),
        (32, "", in_the_stretch(0.25)),
        (33, "", in_the_stretch(0.25)),
        (160, "", in_the_stretch(0.25)),
        (161, "", in_the_stretch(0.25)),
        // The shape's own cell goes before its master's, both ways. The other task keeps the master's, and the end on the one whose points do not count slides to the point of the other.
        (0, r#"<Cell N="ShapeFixedCode" V="32"/>"#, [(FIRST.0 + 0.5, FIRST.1 + 0.25), (FIRST.0 + 2.5, FIRST.1 + 0.25)]),
        (32, r#"<Cell N="ShapeFixedCode" V="0"/>"#, level_with_the_first),
    ] {
        let (mut s, _dir) = tasks(flags, second, own);
        let line = joined(&mut s, json!({"id": 1}), json!({"id": 2}));
        assert_ends(&s, line, want, &format!("the master's {flags} and the shape's own {own:?}"));
    }
}

#[test]
fn every_way_that_a_line_is_placed_goes_by_the_flag() {
    let (mut s, _dir) = tasks(32, beside(0.0), "");
    let line = joined(&mut s, json!({"id": 1}), json!({"id": 2}));
    assert_ends(&s, line, in_the_stretch(0.0), "made");
    // A drag shows the line that the release gives.
    let shown = dragged_paths(doc(&s), 1, &[2], (0.0, 0.3), &[line]);
    let points = &shown[0].1.points;
    let want = in_the_stretch(0.3);
    assert!((points[0].1 - want[0].1).abs() < NEAR && (points[points.len() - 1].1 - want[1].1).abs() < NEAR, "dragged: {points:?}");
    run(&mut s, "shape.move", json!({"page": 1, "ids": [2], "dx": 0.0, "dy": 0.3}));
    assert_ends(&s, line, want, "moved");
    run(&mut s, "connector.reset", json!({"page": 1, "ids": [line]}));
    assert_ends(&s, line, want, "reset");
    // The end taken to a place on the page and glued to the whole of the shape again.
    run(&mut s, "connector.reconnect", json!({"page": 1, "id": line, "end": "end", "target": {"x": 9.0, "y": 9.0}}));
    run(&mut s, "connector.reconnect", json!({"page": 1, "id": line, "end": "end", "target": {"id": 2}}));
    assert_ends(&s, line, want, "glued again");
    // The other end free: the side toward it is taken, and its middle, as on a shape with no point.
    let to_free = joined(&mut s, json!({"id": 1}), json!({"x": 3.3, "y": 9.0}));
    let [begin, _] = ends(&s, to_free);
    assert!((begin.0 - FIRST.0).abs() < NEAR && (begin.1 - 5.375).abs() < NEAR, "from the middle of the top side to a free end: {begin:?}");
}

#[test]
fn an_end_on_one_point_stays_on_it_whatever_the_flag_says() {
    for flags in [32, 64] {
        let (mut s, _dir) = tasks(flags, beside(0.0), "");
        // Point 6 of the first task is three quarters up its right side.
        let line = joined(&mut s, json!({"id": 1, "point": 6}), json!({"id": 2}));
        for by in [0.0, 0.2, -0.5] {
            run(&mut s, "shape.move", json!({"page": 1, "ids": [1], "dx": 0.0, "dy": by}));
            let [begin, _] = ends(&s, line);
            let up = num(doc(&s), 1, "PinY") + 0.1875;
            assert!((begin.0 - 3.5).abs() < NEAR && (begin.1 - up).abs() < NEAR, "flag {flags}, moved by {by}: {begin:?}");
        }
        assert_eq!(check_session(&s), Ok(()), "flag {flags}");
    }
}

#[test]
fn an_opened_drawing_keeps_its_lines_until_a_shape_moves() {
    let dir = Dir::new();
    let path = dir.path("held.vsdx");
    let (mut s, _dir) = tasks(0, beside(0.25), "");
    let line = joined(&mut s, json!({"id": 1}), json!({"id": 2}));
    let on_points = ends(&s, line);
    // The flag put in without a word to the engine, as a file of another program holds it.
    s.edit("Flag", |d| {
        for id in [1, 2] {
            let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
            d.write_cell(&sheet, &CellAddr::direct("ShapeFixedCode"), CellEdit::Value(CellValue::from_text("32")), WriteOrigin::Drawing).unwrap();
        }
        Ok(())
    })
    .unwrap();
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut again = reopened(&path);
    assert_ends(&again, line, on_points, "opened");
    run(&mut again, "shape.move", json!({"page": 1, "ids": [2], "dx": 0.0, "dy": 0.05}));
    assert_ends(&again, line, in_the_stretch(0.3), "moved");
}

#[test]
fn the_flag_typed_in_the_shapesheet_counts_at_once_as_any_change_to_a_shape_does() {
    let (mut s, _dir) = tasks(0, beside(0.25), "");
    let line = joined(&mut s, json!({"id": 1}), json!({"id": 2}));
    for id in [1, 2] {
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "ShapeFixedCode", "formula": "32"}));
    }
    assert_ends(&s, line, in_the_stretch(0.25), "typed");
}

#[test]
fn a_shape_that_a_line_takes_at_its_points_only_has_its_end_on_one_from_every_way() {
    // Points at the middles of the left and the right side, and none above or below.
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 5.0, 4.0);
    let [left, bottom, right, top] = box_of(doc(&s), shape);
    let on_sides = |at: P| ((at.0 - left).abs() < NEAR || (at.0 - right).abs() < NEAR) && (at.1 - (bottom + top) / 2.0).abs() < NEAR;
    let others: Vec<u32> = connection_points(doc(&s), 1, shape).iter().filter(|p| !on_sides((p.x, p.y))).map(|p| p.index).collect();
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": shape, "cell": "ShapeFixedCode", "formula": "64"}));
    for index in others.into_iter().rev() {
        run(&mut s, "sheet.delete_row", json!({"page": 1, "id": shape, "section": "Connections", "row": index + 1}));
    }
    assert_eq!(connection_points(doc(&s), 1, shape).len(), 2);
    let other = drop_shape(&mut s, "rectangle", 5.5, 8.0);
    for (from, what) in [
        (json!({"x": 5.0, "y": 8.0}), "a free end above"),
        (json!({"id": other}), "a shape above"),
        (json!({"x": 5.2, "y": 1.0}), "a free end below"),
    ] {
        let line = joined(&mut s, from, json!({"id": shape}));
        let [_, end] = ends(&s, line);
        assert!(on_sides(end), "{what}: the end is at {end:?}");
        run(&mut s, "shape.delete", json!({"page": 1, "ids": [line]}));
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_way_past_another_shape_comes_to_a_point_of_a_shape_that_is_taken_at_its_points_only() {
    // The top of a hexagon has two points and none at its middle. The way round the wall comes to that middle, and to one of the two where the shape takes a line at its points only.
    let mut s = blank_session();
    let hexagon = drop_shape(&mut s, "hexagon", 6.0, 4.0);
    let wall = drop_shape(&mut s, "legacy.rectangle", 3.5, 4.0);
    run(&mut s, "shape.size", json!({"ids": [wall], "height": 3.0}));
    run(&mut s, "shape.set_behavior", json!({"ids": [wall], "placement": "route_around"}));
    for (flags, on_a_point) in [("0", false), ("64", true)] {
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": hexagon, "cell": "ShapeFixedCode", "formula": flags}));
        let line = joined(&mut s, json!({"x": 1.0, "y": 4.0}), json!({"id": hexagon}));
        let ([_, end], way) = (ends(&s, line), route(doc(&s), line));
        let is_on_a_point = connection_points(doc(&s), 1, hexagon).iter().any(|p| (p.x - end.0).hypot(p.y - end.1) < NEAR);
        assert_eq!(is_on_a_point, on_a_point, "flags {flags}: the end is at {end:?}");
        assert!(enters(&way, box_of(doc(&s), wall)).is_none() && enters(&way, box_of(doc(&s), hexagon)).is_none(), "flags {flags}: {way:?}");
        run(&mut s, "shape.delete", json!({"page": 1, "ids": [line]}));
    }
    assert_eq!(check_session(&s), Ok(()));
}
