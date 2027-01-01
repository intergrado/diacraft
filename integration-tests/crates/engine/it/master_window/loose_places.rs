//! An Update of a master of several loose shapes, and what it does to the instances: the place and the size that a drop gave each member follow the master, what a person changed inside the group
//! stays, and the box of the group follows. Every place is read on the page, from the corners of the shape.
//!
//! Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, Shape, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, check_session, run};

/// How near two places or sizes on the page are the same, inches.
pub(super) const NEAR: f64 = 1.0e-6;
/// How near two places are the same after a file was saved and opened again, inches.
pub(super) const NEAR_AFTER_A_FILE: f64 = 2.0e-3;

/// A shape on the page: the middle, the lengths of its two sides.
#[derive(Debug, Clone, Copy)]
pub(super) struct Seen {
    pub(super) middle: (f64, f64),
    pub(super) width: f64,
    pub(super) height: f64,
}

// ------------------------------------------------------------------------------------------------------------------------------- fixtures

/// Draws a rectangle from `(x0, y0)` to `(x1, y1)` on page 1.
pub(super) fn rectangle(s: &mut Session, x0: f64, y0: f64, x1: f64, y1: f64) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x0, y0], [x1, y1]]})))
}

/// Makes the master "Machine" of the shapes `ids` of page 1, which leave the page.
pub(super) fn machine(s: &mut Session, ids: &[u32]) {
    run(s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": ids, "name": "Machine", "take": true}));
}

/// A drawing with the master "Machine" of two loose shapes: a box of 2 by 1 and a lamp of 0.5 by 0.5 whose middle is at (0.5, 0.5) of the box.
pub(super) fn drawing() -> Session {
    let mut s = blank_session();
    let body = rectangle(&mut s, 1.0, 1.0, 3.0, 2.0);
    let lamp = rectangle(&mut s, 1.25, 1.25, 1.75, 1.75);
    machine(&mut s, &[body, lamp]);
    s
}

/// A drawing with the master "Machine" of a box of 2 by 1 and a circle of 0.25 across over its left part, whose middle is at 0.25 in the group.
fn body_and_circle() -> Session {
    let mut s = blank_session();
    let body = rectangle(&mut s, 1.0, 1.0, 3.0, 2.0);
    let circle = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[1.125, 1.375], [1.375, 1.625]]})));
    machine(&mut s, &[body, circle]);
    s
}

/// The `ID`s of the top shapes of the master "Machine", in the order of the master.
fn parts_of_the_master(d: &Document) -> Vec<u32> {
    let master = d.masters.iter().find(|m| [m.name.as_deref(), m.name_u.as_deref()].contains(&Some("Machine"))).expect("the master");
    master.shapes.iter().map(|shape| shape.id).collect()
}

/// The `ID`s of the shapes of the window of "Machine", in the order of the master, which its page holds: the window's document holds no master.
pub(super) fn parts_in_the_window(s: &Session) -> Vec<u32> {
    doc(s).page(1).expect("the page of the window").shapes.iter().map(|shape| shape.id).collect()
}

/// Drops "Machine" with its middle at (`x`, `y`) → the `ID` of the group.
pub(super) fn drop_at(s: &mut Session, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"stencil": "document", "master": "Machine", "page": 1, "x": x, "y": y})))
}

pub(super) fn shape(d: &Document, id: u32) -> Arc<Shape> {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    Arc::clone(d.shape(&at).expect("a shape"))
}

/// The member of the group `group` that stands for the master's shape number `part` (0 first).
fn member(d: &Document, group: u32, part: usize) -> u32 {
    let wanted = parts_of_the_master(d)[part];
    shape(d, group).children.iter().find(|c| c.master_shape == Some(wanted)).unwrap_or_else(|| panic!("no member for part {part}")).id
}

pub(super) fn seen(d: &Document, id: u32) -> Seen {
    let [a, b, c, e] = shape_corners(d, 1, id).unwrap_or_else(|| panic!("no corners for {id}"));
    let middle = ((a.0 + b.0 + c.0 + e.0) / 4.0, (a.1 + b.1 + c.1 + e.1) / 4.0);
    Seen { middle, width: (b.0 - a.0).hypot(b.1 - a.1), height: (c.0 - b.0).hypot(c.1 - b.1) }
}

pub(super) fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

/// Asserts the middle and the size of the shape `id`.
#[track_caller]
pub(super) fn assert_seen(d: &Document, id: u32, middle: (f64, f64), size: (f64, f64), what: &str) {
    let got = seen(d, id);
    assert!(
        near(got.middle.0, middle.0, NEAR) && near(got.middle.1, middle.1, NEAR) && near(got.width, size.0, NEAR) && near(got.height, size.1, NEAR),
        "{what}: got middle {:?} size {} by {}, want middle {middle:?} size {} by {}",
        got.middle,
        got.width,
        got.height,
        size.0,
        size.1
    );
}

/// The number a cell of the shape `id` of page 1 reads.
pub(super) fn number(d: &Document, id: u32, cell: &str) -> f64 {
    let at = d.find_shape(Owner::Page(1), id).expect("the shape");
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|f| f.value.cell?.value.as_ref()?.number())
        .unwrap_or_else(|| panic!("shape {id}: no {cell}"))
}

/// The turn of the shape `id` of page 1 in radians: none where the shape holds no angle.
pub(super) fn turn(d: &Document, id: u32) -> f64 {
    let at = d.find_shape(Owner::Page(1), id).expect("the shape");
    let read = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct("Angle"));
    read.and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

/// Opens "Machine" in its window.
pub(super) fn open_window(s: &mut Session) {
    run(s, "master.edit", json!({"master": "Machine"}));
}

/// Moves the part `part` of the master in its window by (`dx`, `dy`).
fn move_in_window(s: &mut Session, part: usize, dx: f64, dy: f64) {
    let ids = parts_in_the_window(s);
    run(s, "shape.move", json!({"page": 1, "ids": [ids[part]], "dx": dx, "dy": dy}));
}

pub(super) fn close_window(s: &mut Session) -> Value {
    run(s, "master.close", json!({"update": true}))
}

/// Opens the window, moves the lamp by (`dx`, 0) and updates.
fn move_the_lamp(s: &mut Session, dx: f64) -> Value {
    open_window(s);
    move_in_window(s, 1, dx, 0.0);
    close_window(s)
}

/// Moves the second member of the group on the page by hand.
fn move_member_by_hand(s: &mut Session, group: u32, dx: f64, dy: f64) {
    let part = member(doc(s), group, 1);
    run(s, "shape.move", json!({"ids": [part], "dx": dx, "dy": dy}));
}

/// Makes the box of the master 2.5 by 1 in about its middle in the open window, wherever it stands on the window's page.
fn widen_the_body(s: &mut Session) {
    let body = parts_in_the_window(s)[0];
    let (x, y) = seen(doc(s), body).middle;
    run(s, "shape.resize", json!({"page": 1, "id": body, "x": x - 1.25, "y": y - 0.5, "width": 2.5, "height": 1.0}));
    assert_seen(doc(s), body, (x, y), (2.5, 1.0), "the box in the window");
}

// ------------------------------------------------------------------------------------------------------------------------------- follows

/// The lamp moved 1 in to the right in the window: three instances show it there, the box and the group are as they were, and the Update is one step, Master Changes. A second drop gives the
/// same picture. Catches instances that keep the old place of the lamp (their members hold places of their own) and a box or a group that moved for nothing.
#[test]
fn a_shape_moved_in_the_master_moves_in_every_instance() {
    let mut s = drawing();
    let groups = [drop_at(&mut s, 3.0, 6.0), drop_at(&mut s, 7.0, 6.0), drop_at(&mut s, 3.0, 3.0)];
    let undo = s.history().expect("a history").undo_len();
    let closed = move_the_lamp(&mut s, 1.0);
    assert_eq!(closed["updated_instances"], json!(3), "{closed}");
    assert_eq!((s.history().expect("a history").undo_len(), s.history().expect("a history").next_undo_label()), (undo + 1, Some("Master Changes")));
    let d = doc(&s);
    for (group, (x, y)) in groups.into_iter().zip([(3.0, 6.0), (7.0, 6.0), (3.0, 3.0)]) {
        assert_seen(d, member(d, group, 0), (x, y), (2.0, 1.0), "the box stays");
        assert_seen(d, member(d, group, 1), (x + 0.5, y), (0.5, 0.5), "the lamp follows");
        assert_seen(d, group, (x, y), (2.0, 1.0), "the group is as it was");
    }
    let new = drop_at(&mut s, 7.0, 3.0);
    let d = doc(&s);
    assert_seen(d, member(d, new, 1), (7.5, 3.0), (0.5, 0.5), "a new drop has the lamp there too");
    assert_eq!(check_session(&s), Ok(()));
}

/// An instance made twice as wide keeps its share: the lamp follows at twice the distance. Catches places written without the group's scale.
#[test]
fn an_instance_made_twice_as_wide_keeps_its_share() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    run(&mut s, "shape.resize", json!({"id": group, "x": 3.0, "y": 4.5, "width": 4.0, "height": 1.0}));
    move_the_lamp(&mut s, 1.0);
    let d = doc(&s);
    assert_seen(d, group, (5.0, 5.0), (4.0, 1.0), "the group");
    assert_seen(d, member(d, group, 0), (5.0, 5.0), (4.0, 1.0), "the box");
    assert_seen(d, member(d, group, 1), (6.0, 5.0), (1.0, 0.5), "the lamp");
}

/// The lamp made 1.5 in wide in the master, so that it stands a quarter of an inch past the left edge of the box: in an instance twice as wide the group grows to twice the new width about its middle, and
/// the lamp is 3 in wide. Catches a width taken from the master without the factor, and a box that stays while the group grows to the left.
#[test]
fn a_part_made_wider_in_the_master_grows_by_the_factor_of_the_instance() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    run(&mut s, "shape.resize", json!({"id": group, "x": 3.0, "y": 4.5, "width": 4.0, "height": 1.0}));
    open_window(&mut s);
    let lamp = parts_in_the_window(&s)[1];
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": lamp, "cell": "Width", "formula": "1.5 in"}));
    close_window(&mut s);
    let d = doc(&s);
    assert_seen(d, group, (5.0, 5.0), (4.5, 1.0), "the group");
    assert_seen(d, member(d, group, 0), (5.25, 5.0), (4.0, 1.0), "the box");
    assert_seen(d, member(d, group, 1), (4.25, 5.0), (3.0, 0.5), "the lamp");
    assert_eq!(check_session(&s), Ok(()));
}

/// The lamp moved outside the old box: the group grows to 3 in about its pin, which stays on the page, so what was not moved in the window goes to the other side by half of what the group
/// gained, in a turned, a flipped and a wider instance too. Catches a group that does not grow, and a box kept where it was by a pin that is moved.
#[test]
fn the_box_of_the_group_follows_and_the_middle_of_the_group_stays_where_it_is() {
    let mut s = drawing();
    let upright = drop_at(&mut s, 2.0, 5.0);
    let turned = drop_at(&mut s, 5.0, 3.0);
    run(&mut s, "shape.rotate", json!({"ids": [turned], "angle": 90}));
    let flipped = drop_at(&mut s, 9.0, 5.0);
    run(&mut s, "shape.flip", json!({"ids": [flipped], "axis": "horizontal"}));
    let wider = drop_at(&mut s, 5.0, 1.5);
    run(&mut s, "shape.resize", json!({"id": wider, "x": 3.0, "y": 1.0, "width": 4.0, "height": 1.0}));
    move_the_lamp(&mut s, 2.25);
    let d = doc(&s);
    assert_seen(d, upright, (2.0, 5.0), (3.0, 1.0), "the upright group");
    assert_seen(d, member(d, upright, 0), (1.5, 5.0), (2.0, 1.0), "its box");
    assert_seen(d, member(d, upright, 1), (3.25, 5.0), (0.5, 0.5), "its lamp");
    assert_seen(d, turned, (5.0, 3.0), (3.0, 1.0), "the turned group");
    assert_seen(d, member(d, turned, 0), (5.0, 2.5), (2.0, 1.0), "its box");
    assert_seen(d, member(d, turned, 1), (5.0, 4.25), (0.5, 0.5), "its lamp");
    assert_seen(d, flipped, (9.0, 5.0), (3.0, 1.0), "the flipped group");
    assert_seen(d, member(d, flipped, 0), (9.5, 5.0), (2.0, 1.0), "its box");
    assert_seen(d, member(d, flipped, 1), (7.75, 5.0), (0.5, 0.5), "its lamp");
    assert_seen(d, wider, (5.0, 1.5), (6.0, 1.0), "the wider group");
    assert_seen(d, member(d, wider, 0), (4.0, 1.5), (4.0, 1.0), "its box");
    assert_seen(d, member(d, wider, 1), (7.5, 1.5), (1.0, 0.5), "its lamp");
    assert_eq!(check_session(&s), Ok(()));
}

/// An instance turned by 30 degrees: the places are read in its own frame, about its pin. Catches places read on the page's axes.
#[test]
fn an_instance_turned_by_thirty_degrees_grows_along_its_own_axis() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    run(&mut s, "shape.rotate", json!({"ids": [group], "angle": 30}));
    move_the_lamp(&mut s, 2.25);
    let d = doc(&s);
    let (cos, sin) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    assert_seen(d, group, (5.0, 5.0), (3.0, 1.0), "the group");
    assert_seen(d, member(d, group, 0), (5.0 - 0.5 * cos, 5.0 - 0.5 * sin), (2.0, 1.0), "the box");
    assert_seen(d, member(d, group, 1), (5.0 + 1.25 * cos, 5.0 + 1.25 * sin), (0.5, 0.5), "the lamp");
}

/// A shape that the master gained stands where a new drop has it, one it lost goes, and the box follows. The master's box does not begin at the corner of its page (both shapes were moved there
/// before the drop). Catches a new member left with the master's place on the master's page, and a box that keeps the size of the lost shape.
#[test]
fn a_shape_gained_and_one_lost_leave_each_instance_as_a_new_drop() {
    let mut s = drawing();
    open_window(&mut s);
    move_in_window(&mut s, 0, 1.0, 1.0);
    move_in_window(&mut s, 1, 1.0, 1.0);
    close_window(&mut s);
    let group = drop_at(&mut s, 5.0, 5.0);
    open_window(&mut s);
    let ids = parts_in_the_window(&s);
    rectangle(&mut s, 4.0, 1.0, 4.5, 1.5);
    run(&mut s, "shape.delete", json!({"ids": [ids[1]]}));
    close_window(&mut s);
    let d = doc(&s);
    assert_eq!(shape(d, group).children.len(), 2, "the lamp is gone and the new shape is here");
    assert_seen(d, member(d, group, 0), (4.25, 5.0), (2.0, 1.0), "the box");
    assert_seen(d, member(d, group, 1), (6.5, 4.75), (0.5, 0.5), "the new shape");
    assert_seen(d, group, (5.0, 5.0), (3.5, 1.0), "the group");
    assert_eq!(check_session(&s), Ok(()));
}

/// A line among the loose shapes follows its ends. Catches a line member that keeps its old ends, and one that loses its place when the box grows.
#[test]
fn a_line_among_the_loose_shapes_follows() {
    let mut s = blank_session();
    let body = rectangle(&mut s, 1.0, 1.0, 3.0, 2.0);
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 2.5], [2.0, 2.75]]})));
    machine(&mut s, &[body, line]);
    let group = drop_at(&mut s, 3.0, 5.0);
    open_window(&mut s);
    move_in_window(&mut s, 1, 1.5, 0.0);
    close_window(&mut s);
    let new = drop_at(&mut s, 8.0, 5.0);
    let d = doc(&s);
    let old = seen(d, group);
    let fresh = seen(d, new);
    let shift = (fresh.middle.0 - old.middle.0, fresh.middle.1 - old.middle.1);
    assert!(near(old.width, fresh.width, NEAR) && near(old.height, fresh.height, NEAR), "the group {old:?} is the box of a new drop {fresh:?}");
    for part in 0..2 {
        let (a, b) = (seen(d, member(d, group, part)), seen(d, member(d, new, part)));
        assert!(
            near(a.middle.0 + shift.0, b.middle.0, NEAR) && near(a.middle.1 + shift.1, b.middle.1, NEAR) && near(a.width, b.width, NEAR),
            "part {part}: {a:?} is not where a new drop has it, {b:?} less {shift:?}"
        );
    }
    let (first, second) = (seen(d, member(d, group, 0)), seen(d, member(d, group, 1)));
    assert!(
        near(first.middle.0, 2.75, NEAR) && near(second.middle.0, 3.75, NEAR),
        "the group grows about its pin, the line is 1.5 further in it: {first:?} {second:?}"
    );
    assert_eq!(check_session(&s), Ok(()));
}

/// A connector glued to the lamp follows it. Catches a connector left at the lamp's old place.
#[test]
fn a_connector_glued_to_the_lamp_follows_it() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    let lamp = member(doc(&s), group, 1);
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": lamp}, "to": {"x": 4.5, "y": 7.0}})));
    assert!((number(doc(&s), connector, "BeginX") - 4.5).abs() < 0.26, "the connector begins on the lamp");
    move_the_lamp(&mut s, 1.0);
    let d = doc(&s);
    let at = seen(d, lamp).middle;
    assert!(near(at.0, 5.5, NEAR), "the lamp moved: {at:?}");
    let (x, y) = (number(d, connector, "BeginX"), number(d, connector, "BeginY"));
    assert!((x - at.0).abs() <= 0.25 + NEAR && (y - at.1).abs() <= 0.25 + NEAR, "the begin ({x}, {y}) is on the lamp at {at:?}");
    assert_eq!(check_session(&s), Ok(()));
}

/// One Undo gives back everything, and one Redo gives the Update again. Catches a place written outside the step.
#[test]
fn one_undo_gives_back_every_place_and_redo_gives_them_again() {
    let mut s = drawing();
    drop_at(&mut s, 5.0, 5.0);
    drop_at(&mut s, 8.0, 3.0);
    let first = doc(&s).page(1).expect("a page").shapes.iter().next().expect("the instance").id;
    let before = doc(&s).clone();
    move_the_lamp(&mut s, 2.25);
    let after = doc(&s).clone();
    assert!(before != after);
    assert_seen(&after, member(&after, first, 1), (6.25, 5.0), (0.5, 0.5), "the lamp of the first instance moved");
    run(&mut s, "edit.undo", json!({}));
    assert!(doc(&s) == &before, "undo gives back the drawing");
    run(&mut s, "edit.redo", json!({}));
    assert!(doc(&s) == &after, "redo gives the Update");
}

/// A drawing saved and opened again in each of the three formats follows an Update too, where the numbers come back rounded. Catches a place that is not recognized after a file rounded it.
#[test]
fn after_a_save_and_an_opening_in_each_format_the_places_still_follow() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let mut s = drawing();
        drop_at(&mut s, 5.0, 5.0);
        let dir = Dir::new();
        let path = dir.path(&format!("machines.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        let group = doc(&back).page(1).expect("a page").shapes.iter().next().expect("the instance").id;
        open_window(&mut back);
        move_in_window(&mut back, 1, 1.0, 0.0);
        close_window(&mut back);
        let d = doc(&back);
        let (lamp, body) = (seen(d, member(d, group, 1)), seen(d, member(d, group, 0)));
        assert!(near(lamp.middle.0, 5.5, NEAR_AFTER_A_FILE) && near(lamp.middle.1, 5.0, NEAR_AFTER_A_FILE), "{ext}: the lamp {lamp:?}");
        assert!(near(body.middle.0, 5.0, NEAR_AFTER_A_FILE) && near(body.width, 2.0, NEAR_AFTER_A_FILE), "{ext}: the box {body:?}");
        assert_eq!(check_session(&back), Ok(()));
    }
}

/// An Update that changes a color alone writes no place and no size, so a place that a person gave a member stays. Catches an Update that writes the cells of every member of every instance again.
#[test]
fn an_update_of_a_color_alone_writes_no_place_and_no_size() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    let lamp = member(doc(&s), group, 1);
    run(&mut s, "shape.move", json!({"ids": [lamp], "dx": 0.5, "dy": 0.0}));
    let held: Vec<Arc<Shape>> = [group, member(doc(&s), group, 0), member(doc(&s), group, 1)].into_iter().map(|id| shape(doc(&s), id)).collect();
    open_window(&mut s);
    let ids = parts_in_the_window(&s);
    run(&mut s, "sheet.set_cell", json!({"id": ids[0], "page": 1, "cell": "FillForegnd", "formula": "4"}));
    close_window(&mut s);
    for was in held {
        assert_eq!(*shape(doc(&s), was.id), *was, "shape {} is as it was", was.id);
    }
}

// ------------------------------------------------------------------------------------------------------------------------------- the hand's place

/// The circle moved by hand to 0.5625 in the group stays on its place on the page when the body alone grows: it stands at 0.8125 in the group, an
/// unmoved circle of another instance stands at 0.5, and neither circle moves on the page. Catches a hand's place lost when another part moves.
#[test]
fn a_part_moved_by_hand_keeps_its_place_when_another_part_moves() {
    let mut s = body_and_circle();
    let held = drop_at(&mut s, 5.0, 5.0);
    let plain = drop_at(&mut s, 9.0, 5.0);
    move_member_by_hand(&mut s, held, 0.3125, 0.0);
    let dot = member(doc(&s), held, 1);
    let before = seen(doc(&s), dot).middle;
    assert!(near(before.0, 4.5625, NEAR) && near(before.1, 5.0, NEAR), "the hand moved the circle to {before:?}");
    open_window(&mut s);
    widen_the_body(&mut s);
    close_window(&mut s);
    let d = doc(&s);
    let dot = member(d, held, 1);
    assert!(near(number(d, dot, "PinX"), 0.8125, NEAR), "the circle at {} and not 0.8125 in the group", number(d, dot, "PinX"));
    let after = seen(d, dot).middle;
    assert!(near(after.0, before.0, NEAR) && near(after.1, before.1, NEAR), "the circle stays on the page: {before:?} -> {after:?}");
    let plain_dot = member(d, plain, 1);
    assert!(near(number(d, plain_dot, "PinX"), 0.5, NEAR), "the unmoved circle at {} and not 0.5", number(d, plain_dot, "PinX"));
    assert_seen(d, plain_dot, (8.25, 5.0), (0.25, 0.25), "the unmoved circle of the other instance");
    assert_seen(d, held, (5.0, 5.0), (2.5, 1.0), "the group follows the new box");
    assert_eq!(check_session(&s), Ok(()));
}

/// The same hand's place in an instance made twice as wide: the circle at 0.5625 of the group stands at 1.0625, twice the drop's growth farther in,
/// and an unmoved circle stands at 1.0. Catches a hand's place taken without the group's factor.
#[test]
fn a_part_moved_by_hand_keeps_its_offset_in_an_instance_made_twice_as_wide() {
    let mut s = body_and_circle();
    let held = drop_at(&mut s, 5.0, 5.0);
    let plain = drop_at(&mut s, 9.0, 5.0);
    for (group, x) in [(held, 3.0), (plain, 7.0)] {
        run(&mut s, "shape.resize", json!({"id": group, "x": x, "y": 4.5, "width": 4.0, "height": 1.0}));
    }
    move_member_by_hand(&mut s, held, 0.0625, 0.0);
    open_window(&mut s);
    widen_the_body(&mut s);
    close_window(&mut s);
    let d = doc(&s);
    for (group, at) in [(held, 1.0625), (plain, 1.0)] {
        let dot = member(d, group, 1);
        let pin = number(d, dot, "PinX");
        assert!(near(pin, at, NEAR), "group {group}: the circle at {pin} and not {at}");
    }
    assert_seen(d, member(d, held, 1), (3.5625, 5.0), (0.5, 0.25), "the moved circle in the wider group");
    assert_seen(d, held, (5.0, 5.0), (5.0, 1.0), "the group is wider about its middle, which stays");
    assert_eq!(check_session(&s), Ok(()));
}

/// The circle itself moved in the window: the hand's move is lost and the circle stands where the new drop has it. Catches a hand's move kept when the
/// master moved that very part.
#[test]
fn a_part_moved_in_the_master_overrules_the_hand_place_of_that_part() {
    let mut s = body_and_circle();
    let group = drop_at(&mut s, 5.0, 5.0);
    move_member_by_hand(&mut s, group, 0.3125, 0.0);
    open_window(&mut s);
    move_in_window(&mut s, 1, 0.5, 0.0);
    close_window(&mut s);
    let d = doc(&s);
    let dot = member(d, group, 1);
    assert!(near(number(d, dot, "PinX"), 0.75, NEAR), "the circle at {} and not 0.75 in the group", number(d, dot, "PinX"));
    assert_seen(d, dot, (4.75, 5.0), (0.25, 0.25), "the circle goes where the new drop has it");
    assert_eq!(check_session(&s), Ok(()));
}

/// A circle sized by hand to 0.5 by 0.25 in keeps its size while the body grows and follows the box's side as a circle that was not moved. Catches a
/// size made by hand replaced by the drop's size when another part moves.
#[test]
fn a_part_sized_by_hand_keeps_its_size_when_another_part_moves() {
    let mut s = body_and_circle();
    let group = drop_at(&mut s, 5.0, 5.0);
    let dot = member(doc(&s), group, 1);
    run(&mut s, "shape.resize", json!({"id": dot, "x": 4.0, "y": 4.875, "width": 0.5, "height": 0.25}));
    open_window(&mut s);
    widen_the_body(&mut s);
    close_window(&mut s);
    let d = doc(&s);
    let dot = member(d, group, 1);
    assert!(near(number(d, dot, "Width"), 0.5, NEAR), "the size made by hand stays: {}", number(d, dot, "Width"));
    assert!(near(number(d, dot, "PinX"), 0.5, NEAR), "the place follows the box: {}", number(d, dot, "PinX"));
    assert_seen(d, dot, (4.25, 5.0), (0.5, 0.25), "the sized circle");
    assert_eq!(check_session(&s), Ok(()));
}

/// A lamp moved by hand 1 in to the left, outside the box, while the box of the master grows: both the box and the lamp keep their places on the page, and the group is fitted to the two. Catches a lamp
/// that goes back into the box.
#[test]
fn a_part_moved_by_hand_outside_the_box_keeps_its_room_and_place() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    move_member_by_hand(&mut s, group, -1.0, 0.0);
    assert_seen(doc(&s), group, (4.625, 5.0), (2.75, 1.0), "the group is fitted to its members");
    open_window(&mut s);
    widen_the_body(&mut s);
    close_window(&mut s);
    let d = doc(&s);
    assert_seen(d, group, (4.75, 5.0), (3.0, 1.0), "the group is fitted to the wider box and the lamp");
    assert_seen(d, member(d, group, 0), (5.0, 5.0), (2.5, 1.0), "the box keeps its place and grows");
    assert_seen(d, member(d, group, 1), (3.5, 5.0), (0.5, 0.5), "the lamp keeps its place on the page");
    assert_eq!(check_session(&s), Ok(()));
}

/// A lamp moved 1 in to the left by hand, beyond the box, and the master moves the lamp 1 in to the right: the box stays at 5 and the lamp goes to 5.5, inside of it, so the group is fitted to the box
/// again. Catches a lamp placed from the drop without the group's shift.
#[test]
fn a_fitted_group_keeps_its_shift_when_the_master_moves_the_lamp() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    move_member_by_hand(&mut s, group, -1.0, 0.0);
    assert_seen(doc(&s), group, (4.625, 5.0), (2.75, 1.0), "the group is fitted to its members");
    open_window(&mut s);
    move_in_window(&mut s, 1, 1.0, 0.0);
    close_window(&mut s);
    let d = doc(&s);
    assert_seen(d, group, (5.0, 5.0), (2.0, 1.0), "the group is fitted to the box");
    assert_seen(d, member(d, group, 0), (5.0, 5.0), (2.0, 1.0), "the box stays at 5");
    assert_seen(d, member(d, group, 1), (5.5, 5.0), (0.5, 0.5), "the lamp goes to 5.5");
    assert_eq!(check_session(&s), Ok(()));
}

/// The same fitted group with the lamp 2.5 in to the right in the master, 1.25 in past the box: the box goes half of that to the left, as in a group that was not fitted anew, and the lamp stands 2 in to the
/// right of it. The group is fitted to the two, its middle where the drop had it. Catches a box that stays, and a lamp at the bare place of the new drop.
#[test]
fn a_fitted_group_gives_the_places_of_an_unfitted_one_when_the_master_moves_the_lamp_farther() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    move_member_by_hand(&mut s, group, -1.0, 0.0);
    open_window(&mut s);
    move_in_window(&mut s, 1, 2.5, 0.0);
    close_window(&mut s);
    let d = doc(&s);
    assert_seen(d, group, (5.0, 5.0), (3.25, 1.0), "the group is as wide as the new box of the drop");
    assert_seen(d, member(d, group, 0), (4.375, 5.0), (2.0, 1.0), "the box goes half of the gain to the left");
    assert_seen(d, member(d, group, 1), (6.375, 5.0), (0.5, 0.5), "the lamp follows the drop and the shift");
    assert_eq!(check_session(&s), Ok(()));
}

/// An instance made twice as wide and then fitted anew round a lamp moved by hand 2 in to the left. The master moves the lamp 1 in to the right: the box
/// stands at 5 and the lamp at 6, inside of it, so the group is fitted to the box again. Catches a shift taken with the old scale.
#[test]
fn a_twice_as_wide_fitted_group_follows_the_master_from_its_shift() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    run(&mut s, "shape.resize", json!({"id": group, "x": 3.0, "y": 4.5, "width": 4.0, "height": 1.0}));
    move_member_by_hand(&mut s, group, -2.0, 0.0);
    assert_seen(doc(&s), group, (4.25, 5.0), (5.5, 1.0), "the group is fitted to its members");
    open_window(&mut s);
    move_in_window(&mut s, 1, 1.0, 0.0);
    close_window(&mut s);
    let d = doc(&s);
    assert_seen(d, group, (5.0, 5.0), (4.0, 1.0), "the group is fitted to the box");
    assert_seen(d, member(d, group, 0), (5.0, 5.0), (4.0, 1.0), "the doubled box stays at 5");
    assert_seen(d, member(d, group, 1), (6.0, 5.0), (1.0, 0.5), "the lamp follows the doubled shift");
    assert_eq!(check_session(&s), Ok(()));
}

/// Three members, one moved by hand outside the box and one moved by the master past the other side: the moved part follows, the group keeps its fitted shift and room and grows by 0.75 about its
/// middle, so the body and the hand's lamp go half of that to the left together. Catches a shift that counts only a hand's outlier and a fitted box that loses its left room.
#[test]
fn three_members_keep_a_hand_move_and_follow_a_master_move() {
    let mut s = blank_session();
    let body = rectangle(&mut s, 1.0, 1.0, 3.0, 2.0);
    let left = rectangle(&mut s, 1.25, 1.25, 1.75, 1.75);
    let right = rectangle(&mut s, 2.25, 1.25, 2.75, 1.75);
    machine(&mut s, &[body, left, right]);
    let group = drop_at(&mut s, 5.0, 5.0);
    move_member_by_hand(&mut s, group, -1.0, 0.0);
    assert_seen(doc(&s), group, (4.625, 5.0), (2.75, 1.0), "the group is fitted to its members");
    open_window(&mut s);
    move_in_window(&mut s, 2, 1.0, 0.0);
    close_window(&mut s);
    let d = doc(&s);
    assert_seen(d, group, (4.625, 5.0), (3.5, 1.0), "the group grows to the new box's room about its middle");
    assert_seen(d, member(d, group, 0), (4.625, 5.0), (2.0, 1.0), "the body");
    assert_seen(d, member(d, group, 1), (3.125, 5.0), (0.5, 0.5), "the hand's lamp stands as far from the body as the hand put it");
    assert_seen(d, member(d, group, 2), (6.125, 5.0), (0.5, 0.5), "the moved lamp follows");
    assert_eq!(check_session(&s), Ok(()));
}

/// Two members whose shifts are as frequent: the longer member counts as not moved, so its shift is the group's. The body, moved by hand, gives the shift,
/// and the lamp moved by the master goes to 6.5. Catches a shift taken from the shorter member or from the first of the two.
#[test]
fn the_longer_of_two_members_counts_as_not_moved() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    let body = member(doc(&s), group, 0);
    run(&mut s, "shape.move", json!({"ids": [body], "dx": 1.0, "dy": 0.0}));
    assert_seen(doc(&s), group, (5.625, 5.0), (2.75, 1.0), "the group is fitted to its members");
    open_window(&mut s);
    move_in_window(&mut s, 1, 1.0, 0.0);
    close_window(&mut s);
    let d = doc(&s);
    assert_seen(d, group, (6.0, 5.0), (2.0, 1.0), "the group is fitted to the body, which holds the lamp");
    assert_seen(d, member(d, group, 0), (6.0, 5.0), (2.0, 1.0), "the longer body keeps its shift");
    assert_seen(d, member(d, group, 1), (6.5, 5.0), (0.5, 0.5), "the lamp goes by the body's shift");
    assert_eq!(check_session(&s), Ok(()));
}

/// The same hand's place in an instance turned by 30 degrees: the circle stands at 0.8125 in the group and stays at its place on the page. Catches a hand's
/// place added in the page's axes instead of the group's.
#[test]
fn a_hand_place_in_an_instance_turned_by_thirty_degrees_stays_on_the_page() {
    let mut s = body_and_circle();
    let group = drop_at(&mut s, 5.0, 5.0);
    run(&mut s, "shape.rotate", json!({"ids": [group], "angle": 30}));
    let (cos, sin) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    move_member_by_hand(&mut s, group, 0.3125 * cos, 0.3125 * sin);
    let dot = member(doc(&s), group, 1);
    let before = seen(doc(&s), dot).middle;
    open_window(&mut s);
    widen_the_body(&mut s);
    close_window(&mut s);
    let d = doc(&s);
    let dot = member(d, group, 1);
    assert!(near(number(d, dot, "PinX"), 0.8125, NEAR), "the circle at {} and not 0.8125 in the group", number(d, dot, "PinX"));
    let after = seen(d, dot).middle;
    assert!(near(after.0, before.0, NEAR) && near(after.1, before.1, NEAR), "the circle stays on the page: {before:?} -> {after:?}");
    assert_seen(d, group, (5.0, 5.0), (2.5, 1.0), "the turned group");
    assert_eq!(check_session(&s), Ok(()));
}

/// A line moved by hand inside the group keeps its ends' place on the page while the body alone grows. Catches a line's ends taken without the hand's offset.
#[test]
fn a_line_moved_by_hand_keeps_its_place_when_another_part_moves() {
    let mut s = blank_session();
    let body = rectangle(&mut s, 1.0, 1.0, 3.0, 2.0);
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 1.5], [2.0, 1.5]]})));
    machine(&mut s, &[body, line]);
    let group = drop_at(&mut s, 5.0, 5.0);
    move_member_by_hand(&mut s, group, 0.5, 0.0);
    open_window(&mut s);
    widen_the_body(&mut s);
    close_window(&mut s);
    let d = doc(&s);
    let line = member(d, group, 1);
    for (name, want) in [("BeginX", 0.75), ("BeginY", 0.5), ("EndX", 1.75), ("EndY", 0.5)] {
        let got = number(d, line, name);
        assert!(near(got, want, NEAR), "the line's {name} at {got} and not {want}");
    }
    let got = seen(d, line).middle;
    assert!(near(got.0, 5.0, NEAR) && near(got.1, 5.0, NEAR), "the line stays on the page: {got:?}");
    assert_seen(d, group, (5.0, 5.0), (2.5, 1.0), "the group");
    assert_eq!(check_session(&s), Ok(()));
}

/// One Undo gives back the drawing with the hand's place, and one Redo gives the Update that kept it. Catches a place written outside the step.
#[test]
fn one_undo_gives_back_a_hand_place_and_redo_gives_it_again() {
    let mut s = body_and_circle();
    let group = drop_at(&mut s, 5.0, 5.0);
    move_member_by_hand(&mut s, group, 0.3125, 0.0);
    let before = doc(&s).clone();
    open_window(&mut s);
    widen_the_body(&mut s);
    close_window(&mut s);
    let after = doc(&s).clone();
    assert!(before != after);
    assert!(near(number(&after, member(&after, group, 1), "PinX"), 0.8125, NEAR));
    run(&mut s, "edit.undo", json!({}));
    assert!(doc(&s) == &before, "undo gives back the drawing with the hand's place");
    run(&mut s, "edit.redo", json!({}));
    assert!(doc(&s) == &after, "redo gives the Update again");
}

// ------------------------------------------------------------------------------------------------------------------------------- what a person changed

/// A lamp that a person moved inside its group goes to the place a new drop gives it once the master moves it: the hand's move is overruled. Catches a member left where the hand put it.
#[test]
fn a_member_that_a_person_moved_goes_where_the_new_drop_has_it() {
    let mut s = drawing();
    let moved = drop_at(&mut s, 5.0, 5.0);
    let other = drop_at(&mut s, 5.0, 2.0);
    let lamp = member(doc(&s), moved, 1);
    run(&mut s, "shape.move", json!({"ids": [lamp], "dx": 0.5, "dy": 0.0}));
    move_the_lamp(&mut s, 2.25);
    let d = doc(&s);
    assert_seen(d, lamp, (6.25, 5.0), (0.5, 0.5), "the moved lamp");
    assert_seen(d, member(d, moved, 0), (4.5, 5.0), (2.0, 1.0), "the box");
    assert_seen(d, moved, (5.0, 5.0), (3.0, 1.0), "the group is the box of a new drop");
    assert_seen(d, member(d, other, 1), (6.25, 2.0), (0.5, 0.5), "the lamp of the other instance");
}

/// A member that a person dragged out of the group made the group fit its members anew. It was not made larger by that, so the factor is its largest member's, one. When the window moves
/// that part itself, its hand's place is lost, while the other member keeps its place on the page, and the group is fitted to them again. Catches a body moved back with the part.
#[test]
fn an_instance_whose_group_was_fitted_anew_takes_the_new_drop_about_its_middle() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    let lamp = member(doc(&s), group, 1);
    run(&mut s, "shape.move", json!({"ids": [lamp], "dx": -1.0, "dy": 0.0}));
    assert_seen(doc(&s), group, (4.625, 5.0), (2.75, 1.0), "the group is fitted to its members");
    let body = member(doc(&s), group, 0);
    open_window(&mut s);
    let ids = parts_in_the_window(&s);
    run(&mut s, "sheet.set_cell", json!({"id": ids[1], "page": 1, "cell": "Width", "formula": "0.75 in"}));
    run(&mut s, "sheet.set_cell", json!({"id": ids[1], "page": 1, "cell": "Height", "formula": "0.75 in"}));
    run(&mut s, "shape.move", json!({"page": 1, "ids": [ids[1]], "dx": 1.0, "dy": 0.0}));
    close_window(&mut s);
    let d = doc(&s);
    assert_seen(d, group, (5.0, 5.0), (2.0, 1.0), "the group is fitted to the box, which holds the lamp");
    assert_seen(d, body, (5.0, 5.0), (2.0, 1.0), "the box keeps its place");
    assert_seen(d, lamp, (5.5, 5.0), (0.75, 0.75), "the lamp");
    assert_eq!(check_session(&s), Ok(()));
}

/// A member that was only turned keeps its turn, and its place and size follow. Catches a turned member taken for a moved one.
#[test]
fn a_member_that_was_only_turned_keeps_its_turn_and_follows() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    let lamp = member(doc(&s), group, 1);
    run(&mut s, "shape.rotate", json!({"ids": [lamp], "angle": 45}));
    move_the_lamp(&mut s, 1.0);
    let d = doc(&s);
    let got = seen(d, lamp);
    assert!(near(got.middle.0, 5.5, NEAR) && near(got.middle.1, 5.0, NEAR) && near(got.width, 0.5, NEAR), "the lamp follows: {got:?}");
    assert!(near(turn(d, lamp), 45f64.to_radians(), NEAR), "and keeps its turn");
}

/// An instance whose width is guarded keeps it, and its members follow inside it as the shares of a new drop. Catches a guarded box that is written over, and members that are left where the old
/// master had them.
#[test]
fn an_instance_with_a_guarded_width_keeps_it_and_the_members_follow_inside() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    run(&mut s, "sheet.set_cell", json!({"id": group, "cell": "Width", "formula": "GUARD(2 in)"}));
    move_the_lamp(&mut s, 2.25);
    let d = doc(&s);
    assert_seen(d, group, (5.0, 5.0), (2.0, 1.0), "the group keeps its box");
    assert_seen(d, member(d, group, 0), (4.0 + 2.0 / 3.0, 5.0), (4.0 / 3.0, 1.0), "the box by its share of the new drop");
    assert_seen(d, member(d, group, 1), (4.0 + 2.75 * 2.0 / 3.0, 5.0), (1.0 / 3.0, 0.5), "the lamp by its share");
}

/// The pin of an instance's group is never written: it keeps its place on the page, and its local pin keeps its number or its formula, wherever a person put it (Pin Pos), with the instance
/// turned or flipped too. The shapes stand at the master's places in the new frame. Catches a pin written by the Update, and places that do not stand in the frame of the group.
#[test]
fn an_update_writes_no_pin_and_the_shapes_stand_in_the_new_frame() {
    for case in ["center", "bottom-right", "top-left", "turned", "flipped", "number", "formula", "guard"] {
        let mut s = drawing();
        let group = drop_at(&mut s, 5.0, 5.0);
        match case {
            "center" | "bottom-right" | "top-left" => {
                run(&mut s, "shape.pin", json!({"ids": [group], "at": case, "shape_stays": true}));
            }
            "turned" => {
                run(&mut s, "shape.rotate", json!({"ids": [group], "angle": 90}));
                run(&mut s, "shape.pin", json!({"ids": [group], "at": "bottom-right", "shape_stays": true}));
            }
            "flipped" => {
                run(&mut s, "shape.flip", json!({"ids": [group], "axis": "horizontal"}));
                run(&mut s, "shape.pin", json!({"ids": [group], "at": "top-right", "shape_stays": true}));
            }
            "number" => {
                run(&mut s, "shape.pin", json!({"ids": [group], "at": {"x": 0.6, "y": 0.5}}));
            }
            "formula" => {
                run(&mut s, "sheet.set_cell", json!({"id": group, "cell": "LocPinX", "formula": "Width*0.3"}));
            }
            _ => {
                run(&mut s, "sheet.set_cell", json!({"id": group, "cell": "LocPinX", "formula": "GUARD(1.5 in)"}));
            }
        }
        let cells = |d: &Document| ["PinX", "PinY"].map(|name| shape(d, group).sheet.cells.get(name).cloned());
        let before = cells(doc(&s));
        let formula = shape(doc(&s), group).sheet.cells.get("LocPinX").map(|cell| cell.formula.clone());
        move_the_lamp(&mut s, 2.25);
        let d = doc(&s);
        assert!(cells(d) == before, "{case}: the pin was written: {before:?} {:?}", cells(d));
        if case != "center" {
            assert_eq!(shape(d, group).sheet.cells.get("LocPinX").map(|cell| cell.formula.clone()), formula, "{case}: the local pin");
        }
        let (body, lamp) = (member(d, group, 0), member(d, group, 1));
        assert!(near(number(d, group, "Width"), 3.0, NEAR), "{case}: the width {}", number(d, group, "Width"));
        assert!(near(number(d, body, "PinX"), 1.0, NEAR) && near(number(d, lamp, "PinX"), 2.75, NEAR), "{case}: the places in the frame");
    }
}

/// The values the reference application was read to give: a circle moved in the master goes to its new place in every instance, also in one where a person moved it, and twice as far in an
/// instance made twice as wide; a group that grows to the right grows about its pin. Catches an instance that keeps a hand's move, one that loses its factor and a pin that is written.
#[test]
fn a_circle_moved_in_the_master_goes_to_its_new_place_in_each_instance_times_its_factor() {
    let mut s = blank_session();
    let body = rectangle(&mut s, 1.0, 1.0, 3.0, 2.0);
    let dot = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[1.125, 1.375], [1.375, 1.625]]})));
    machine(&mut s, &[body, dot]);
    let plain = drop_at(&mut s, 3.0, 6.0);
    let by_hand = drop_at(&mut s, 7.0, 6.0);
    let wider = drop_at(&mut s, 5.0, 3.0);
    let held = member(doc(&s), by_hand, 1);
    run(&mut s, "shape.move", json!({"ids": [held], "dx": 0.3125, "dy": 0.0}));
    run(&mut s, "shape.resize", json!({"id": wider, "x": 3.0, "y": 2.5, "width": 4.0, "height": 1.0}));
    open_window(&mut s);
    move_in_window(&mut s, 1, 1.5, 0.0);
    close_window(&mut s);
    let local = |d: &Document, group: u32| number(d, member(d, group, 1), "PinX");
    let d = doc(&s);
    for (group, at) in [(plain, 1.75), (by_hand, 1.75), (wider, 3.5)] {
        assert!(near(local(d, group), at, NEAR), "group {group}: the circle at {} and not {at}", local(d, group));
    }
    let left: Vec<f64> = [plain, by_hand, wider].into_iter().map(|g| seen(doc(&s), member(doc(&s), g, 0)).middle.0).collect();
    open_window(&mut s);
    move_in_window(&mut s, 1, 1.25, 0.0);
    close_window(&mut s);
    let d = doc(&s);
    for ((group, width, at), was) in [(plain, 3.125, 3.0), (by_hand, 3.125, 3.0), (wider, 6.25, 6.0)].into_iter().zip(left) {
        assert!(near(number(d, group, "Width"), width, NEAR), "group {group}: {} wide and not {width}", number(d, group, "Width"));
        assert!(near(local(d, group), at, NEAR), "group {group}: the circle at {} and not {at}", local(d, group));
        let now = seen(d, member(d, group, 0)).middle.0;
        let gained = if group == wider { 1.125 } else { 0.5625 };
        assert!(near(was - now, gained, NEAR), "group {group}: the box went {} to the left and not {gained}", was - now);
    }
}

/// A master whose box has no height to speak of (two level lines a hair apart) is not made larger by the quotient of two such heights: after an `.odg` save the height may come back as 0, as it
/// does at 0.0001 in, and an Update that moves one line 1 in up leaves them 1 in apart. Catches a factor of 0 that puts every shape of the instance on one line.
#[test]
fn a_box_without_a_height_to_speak_of_takes_no_factor_from_it() {
    for hair in [0.0001, 0.0004] {
        let mut s = blank_session();
        let line = |s: &mut Session, y: f64| id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, y], [3.0, y]]})));
        let (low, high) = (line(&mut s, 1.0), line(&mut s, 1.0 + hair));
        machine(&mut s, &[low, high]);
        drop_at(&mut s, 5.0, 5.0);
        let dir = Dir::new();
        let path = dir.path("lines.odg");
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        let group = doc(&back).page(1).expect("a page").shapes.iter().next().expect("the instance").id;
        open_window(&mut back);
        move_in_window(&mut back, 1, 0.0, 1.0);
        close_window(&mut back);
        let d = doc(&back);
        let apart = seen(d, member(d, group, 1)).middle.1 - seen(d, member(d, group, 0)).middle.1;
        assert!(near(apart, 1.0 + hair, NEAR_AFTER_A_FILE), "{hair}: the lines are {apart} in apart");
        assert_eq!(check_session(&back), Ok(()));
    }
}
