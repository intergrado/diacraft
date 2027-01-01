//! The label of a curved connector DiaCraft made stays where a person puts it (`docs/commands/connectors.md` "The label"): a drag, a turn and a
//! resize of it survive a reroute, a change of the style, Swap Ends, undo and a save, and one that no hand moved stands halfway along the curve.
//!
//! The route of the tests has one bend, its legs 1.5 and 5.25 long, so that the points halfway along the curve, halfway along its corners and at the middle of a leg are apart.

use diacraft_doc::{CellAddr, Document, Lookup, Owner, RowKey};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::controls::edit_handle_text::along;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::draw::shapes::edit_foreign::Dir;
use crate::io::formats::drawiofile::drawio_save_shapes::{reopen, save};
use crate::{blank_session, check_session, run};

/// The share of the route and the distance left of it that a drag of the label to (4, 6.5) records: a point half an inch above the second leg, 1 along it.
const SHARE: f64 = 2.5 / 6.75;
const LEFT: f64 = 0.5;

/// Halfway along the curve of [`bent`], by its length, as it is made and once B has moved up by 1.
const HALF_WAY: P = (5.242_26, 5.912_08);
const HALF_WAY_MOVED: P = (4.89285, 6.79733);

type P = (f64, f64);

/// Boxes A at (3, 4) and B at (9, 6), joined from A's top point to B's left point by a connector that says "Label". `curved` gives it the curved style; the
/// right-angle one is the same drawing with the same corners. → (session, B, connector)
fn bent(curved: bool) -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 9.0, 6.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 0}, "to": {"id": b, "point": 1}})));
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Label"}));
    if curved {
        style(&mut s, c, "curved");
    }
    (s, b, c)
}

/// The corners of the route of [`bent`] once B has moved up by `dy`.
fn corners(dy: f64) -> [P; 3] {
    [(3.0, 4.5), (3.0, 6.0 + dy), (8.25, 6.0 + dy)]
}

/// The label is halfway along its curve, which is measured to a ten-thousandth of an inch.
#[track_caller]
fn assert_half_way(s: &mut Session, id: u32, want: P, what: &str) {
    let got = pin(s, id);
    assert!(near(got, want, 1.0e-4), "{what}: the label is at {got:?}, half of the curve's length at {want:?}");
}

fn style(s: &mut Session, c: u32, style: &str) {
    run(s, "connector.style", json!({"ids": [c], "style": style}));
}

fn pin(s: &mut Session, id: u32) -> P {
    let r = run(s, "text.block", json!({"id": id}));
    (r["pin"][0].as_f64().unwrap(), r["pin"][1].as_f64().unwrap())
}

fn heading(s: &mut Session, id: u32) -> f64 {
    run(s, "text.block", json!({"id": id}))["direction"].as_f64().unwrap()
}

fn drag_to(s: &mut Session, id: u32, to: P) {
    let from = pin(s, id);
    run(s, "text.block_move", json!({"id": id, "dx": to.0 - from.0, "dy": to.1 - from.1}));
}

fn move_up(s: &mut Session, id: u32, dy: f64) {
    run(s, "shape.move", json!({"ids": [id], "dx": 0.0, "dy": dy}));
}

fn near(a: P, b: P, within: f64) -> bool {
    (a.0 - b.0).abs() < within && (a.1 - b.1).abs() < within
}

/// Whether two lines pass through the same points: a route read back from its rows differs from the exact one in its last digits.
fn same_points(a: &[P], b: &[P]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| near(*a, *b, 1.0e-8))
}

#[track_caller]
fn assert_at(s: &mut Session, id: u32, want: P, what: &str) {
    let got = pin(s, id);
    assert!(near(got, want, 1.0e-8), "{what}: the label is at {got:?}, want {want:?}; the route is {:?}", route(doc(s), id));
}

fn same_direction(a: f64, b: f64) -> bool {
    let d = (a - b).rem_euclid(360.0);
    d < 1.0e-6 || 360.0 - d < 1.0e-6
}

/// What the `User` row `name` of shape `id` holds, if it holds a number.
fn user_row(d: &Document, id: u32, name: &str) -> Option<f64> {
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    match shape.sheet.lookup(&CellAddr::in_row("User", None, RowKey::name(name), "Value")) {
        Lookup::Found(cell) => cell.value.as_ref().and_then(diacraft_doc::Value::number),
        _ => None,
    }
}

fn formula(d: &Document, id: u32, name: &str) -> Option<String> {
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    match shape.sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(cell) => cell.formula.text().map(str::to_owned),
        _ => None,
    }
}

fn saved(d: &Document, id: u32) -> (f64, f64) {
    (user_row(d, id, "DiaCraftTextFraction").expect("a share of the route"), user_row(d, id, "DiaCraftTextLeft").expect("a distance left"))
}

fn open(s: &mut Session, path: &str) {
    run(s, "file.open", json!({"path": path}));
}

/// A at (3, 4) and B at (9, 4), joined from A's right point to B's left one past a box in the way, with the label "Label". → (session, B, connector, box)
fn walled(curved: bool) -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 9.0, 4.0);
    let wall = drop_shape(&mut s, "legacy.rectangle", 6.0, 4.0);
    run(&mut s, "shape.set_behavior", json!({"ids": [wall], "placement": "route_around"}));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Label"}));
    if curved {
        style(&mut s, c, "curved");
    }
    (s, b, c, wall)
}

/// The corners a right-angle connector of [`walled`] takes once B has moved right by `dx`, which a curved one is drawn through.
fn walled_corners(dx: f64) -> Vec<P> {
    let (mut s, b, c, _) = walled(false);
    run(&mut s, "shape.move", json!({"ids": [b], "dx": dx, "dy": 0.0}));
    route(doc(&s), c)
}

// ---- a drag ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_dragged_label_keeps_its_share_and_offset_when_a_glued_shape_moves() {
    let (mut s, b, c) = bent(true);
    let (mut right, rb, rc) = bent(false);
    assert!(same_points(&route(doc(&right), rc), &corners(0.0)), "the control: the corners the two styles share: {:?}", route(doc(&right), rc));
    drag_to(&mut s, c, (4.0, 6.5));
    drag_to(&mut right, rc, (4.0, 6.5));
    assert!(near(saved(doc(&s), c), (SHARE, LEFT), 1.0e-8), "{:?}", saved(doc(&s), c));
    assert!(near(saved(doc(&s), c), saved(doc(&right), rc), 1.0e-8), "measured as for a right-angle connector");
    move_up(&mut s, b, 1.0);
    move_up(&mut right, rb, 1.0);
    let want = along(&corners(1.0), SHARE, LEFT);
    assert_at(&mut s, c, want, "after the move");
    assert_at(&mut right, rc, want, "the right-angle twin");
    run(&mut s, "edit.undo", json!({}));
    assert_at(&mut s, c, (4.0, 6.5), "after undo");
    run(&mut s, "edit.redo", json!({}));
    assert_at(&mut s, c, want, "after redo");
    move_up(&mut s, b, -1.0);
    assert_at(&mut s, c, (4.0, 6.5), "and back");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_label_that_no_hand_moved_stands_halfway_along_the_curve() {
    let (mut s, b, c) = bent(true);
    // The numbers of the connector before a person touches it, and nothing of its own recorded.
    assert_half_way(&mut s, c, HALF_WAY, "as made");
    move_up(&mut s, b, 1.0);
    assert_half_way(&mut s, c, HALF_WAY_MOVED, "after the move");
    assert_eq!(user_row(doc(&s), c, "DiaCraftTextFraction"), None);
    assert_eq!(user_row(doc(&s), c, "DiaCraftTextLeft"), None);
    assert!(same_direction(heading(&mut s, c), 0.0));
    assert_eq!(check_session(&s), Ok(()));
    // A Z of three legs, the middle one near the begin.
    let (mut z, _, target, zc) = crate::draw::connect::connectors::connect_style::z_pair();
    run(&mut z, "shape.set_text", json!({"id": zc, "text": "Label"}));
    style(&mut z, zc, "curved");
    // The example.
    assert_half_way(&mut z, zc, (5.4108, 5.8282), "a Z as made");
    let mut l = blank_session();
    let (a, b) = (drop_shape(&mut l, "legacy.rectangle", 0.25, 1.0), drop_shape(&mut l, "legacy.rectangle", 4.0, 2.5));
    let lc = id_of(&run(&mut l, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 2}})));
    run(&mut l, "shape.set_text", json!({"id": lc, "text": "Label"}));
    assert_at(&mut l, lc, (3.0, 1.0), "one bend at right angles, from (1, 1) by (4, 1) to (4, 2)");
    style(&mut l, lc, "curved");
    assert_half_way(&mut l, lc, (2.7669, 1.0635), "one bend as a curve");
    move_up(&mut z, target, -2.0);
    assert_at(&mut z, zc, (6.0, 4.0), "a Z that became one leg");
    assert_eq!(check_session(&z), Ok(()));
}

#[test]
fn a_drag_to_exactly_halfway_is_a_move_too() {
    for made_curved in [true, false] {
        let (mut s, b, c) = bent(made_curved);
        // Away first: a right-angle label stands halfway before any drag.
        drag_to(&mut s, c, (4.0, 6.5));
        drag_to(&mut s, c, (4.875, 6.0));
        assert!(near(saved(doc(&s), c), (0.5, 0.0), 1.0e-8), "the control: halfway on the line: {:?}", saved(doc(&s), c));
        style(&mut s, c, "curved");
        move_up(&mut s, b, 1.0);
        assert_at(&mut s, c, along(&corners(1.0), 0.5, 0.0), "halfway along the new route, as the drag was measured, and not along its curve");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_drag_back_to_exactly_halfway_is_marked_as_put_by_hand() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 9.0, 4.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Label"}));
    style(&mut s, c, "curved");
    drag_to(&mut s, c, (5.0, 4.0));
    drag_to(&mut s, c, (6.0, 4.0));
    assert_eq!(saved(doc(&s), c), (0.5, 0.0), "the control: a level line gives the exact place");
    assert_eq!(user_row(doc(&s), c, "DiaCraftTextHand"), Some(1.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_drag_past_the_end_of_the_route_is_held_at_its_end() {
    let (mut s, b, c) = bent(true);
    drag_to(&mut s, c, (9.0, 6.5));
    assert_at(&mut s, c, (9.0, 6.5), "where it was dragged, until the route is made again");
    move_up(&mut s, b, 1.0);
    assert_at(&mut s, c, along(&corners(1.0), 1.0, LEFT), "at the end of the new route, the same distance to its left");
}

#[test]
fn a_label_on_a_leg_that_goes_keeps_its_share_of_the_route() {
    let (mut s, _, target, c) = crate::draw::connect::connectors::connect_style::z_pair();
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Label"}));
    style(&mut s, c, "curved");
    // The middle leg of the Z, from (3.9375, 4) to (3.9375, 6): 1 along it, which is 1.1875 of 6.5 in all, and 0.4 to its left.
    drag_to(&mut s, c, (3.5375, 5.0));
    move_up(&mut s, target, -2.0);
    assert_eq!(route(doc(&s), c).len(), 2, "the control: the middle leg has no length, and the route is one leg");
    assert_at(&mut s, c, (3.75 + 1.1875 * 4.5 / 6.5, 4.4), "the same share of the one leg");
    move_up(&mut s, target, 2.0);
    assert_at(&mut s, c, (3.5375, 5.0), "and back on the Z");
}

#[test]
fn a_resize_of_the_label_by_its_handle_keeps_its_place() {
    let (mut s, b, c) = bent(true);
    run(&mut s, "text.block_resize", json!({"id": c, "x": 4.0, "y": 6.2, "width": 1.0, "height": 0.4}));
    assert_at(&mut s, c, (4.5, 6.4), "the control: the block is where the resize put it");
    move_up(&mut s, b, 1.0);
    assert_at(&mut s, c, along(&corners(1.0), 3.0 / 6.75, 0.4), "after the move");
    move_up(&mut s, b, -1.0);
    assert_at(&mut s, c, (4.5, 6.4), "and back");
}

#[test]
fn a_resize_after_a_reroute_is_kept_on_both_styles() {
    for curved in [false, true] {
        let (mut s, b, c) = bent(curved);
        move_up(&mut s, b, 1.0);
        move_up(&mut s, b, -1.0);
        run(&mut s, "text.block_resize", json!({"id": c, "x": 4.0, "y": 6.2, "width": 1.0, "height": 0.4}));
        move_up(&mut s, b, 1.0);
        assert_at(&mut s, c, along(&corners(1.0), 3.0 / 6.75, 0.4), "after the move");
        assert_eq!(check_session(&s), Ok(()));
    }
}

// ---- a turn ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_turn_by_the_handle_keeps_the_heading_when_the_connector_reroutes() {
    let (mut s, b, c) = bent(true);
    run(&mut s, "text.block_rotate", json!({"id": c, "by": 30}));
    assert!(same_direction(heading(&mut s, c), 30.0), "the control: {}", heading(&mut s, c));
    move_up(&mut s, b, 1.0);
    assert!(same_direction(heading(&mut s, c), 30.0), "after the move: {}", heading(&mut s, c));
    assert_half_way(&mut s, c, HALF_WAY_MOVED, "a turn moves nothing: the label is where an untouched one stands");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.redo", json!({}));
    assert!(same_direction(heading(&mut s, c), 30.0), "after undo and redo");
}

#[test]
fn an_angle_set_in_the_shape_stays_in_the_rerouted_frame() {
    let (mut s, b, c) = bent(true);
    run(&mut s, "text.block_rotate", json!({"id": c, "angle": 40}));
    move_up(&mut s, b, 1.0);
    let frame = crate::draw::shapes::edit::num(doc(&s), c, "Angle").to_degrees();
    assert!(same_direction(heading(&mut s, c), frame + 40.0), "{} for {frame}", heading(&mut s, c));
}

// ---- the style and Swap Ends ----------------------------------------------------------------------------------------------------------

#[test]
fn a_change_of_style_keeps_a_moved_label() {
    for made_curved in [false, true] {
        let (mut s, b, c) = bent(made_curved);
        drag_to(&mut s, c, (4.0, 6.5));
        let others = if made_curved { ["right_angle", "curved"] } else { ["curved", "right_angle"] };
        for other in others {
            style(&mut s, c, other);
            assert_at(&mut s, c, (4.0, 6.5), other);
        }
        move_up(&mut s, b, 1.0);
        let want = along(&corners(1.0), SHARE, LEFT);
        for other in others {
            style(&mut s, c, other);
            assert_at(&mut s, c, want, other);
        }
        // A straight route is one leg from end to end, and the share and the offset are taken along it.
        style(&mut s, c, "straight");
        let straight = along(&route(doc(&s), c), SHARE, LEFT);
        assert_at(&mut s, c, straight, "straight");
        style(&mut s, c, "curved");
        assert_at(&mut s, c, want, "curved again");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_change_of_style_leaves_an_untouched_label_halfway_along_the_line() {
    for before in ["right_angle", "straight"] {
        let (mut s, b, c) = bent(false);
        style(&mut s, c, before);
        move_up(&mut s, b, 1.0);
        style(&mut s, c, "curved");
        assert_half_way(&mut s, c, HALF_WAY_MOVED, before);
        move_up(&mut s, b, -1.0);
        assert_half_way(&mut s, c, HALF_WAY, before);
    }
}

#[test]
fn swap_ends_turns_the_share_and_the_offset_over() {
    let (mut s, b, c) = bent(true);
    drag_to(&mut s, c, (4.0, 6.5));
    run(&mut s, "connector.reverse_ends", json!({"ids": [c]}));
    assert_at(&mut s, c, (4.0, 6.5), "the label stays where it was");
    assert!(near(saved(doc(&s), c), (1.0 - SHARE, -LEFT), 1.0e-8), "{:?}", saved(doc(&s), c));
    move_up(&mut s, b, 1.0);
    assert_at(&mut s, c, along(&corners(1.0), SHARE, LEFT), "the same place of the line, which now runs the other way");
    assert_eq!(check_session(&s), Ok(()));
}

// ---- formulas, protection, groups -----------------------------------------------------------------------------------------------------

#[test]
fn a_pin_with_a_formula_keeps_it_and_text_protection_does_not_hold_the_place_back() {
    let (mut s, b, c) = bent(true);
    run(&mut s, "sheet.set_cell", json!({"id": c, "cell": "TxtPinX", "formula": "Width*0.25"}));
    move_up(&mut s, b, 1.0);
    assert_eq!(formula(doc(&s), c, "TxtPinX").as_deref(), Some("Width*0.25"));
    let (mut s, b, c) = bent(true);
    run(&mut s, "sheet.set_cell", json!({"id": c, "cell": "LockTextEdit", "formula": "1"}));
    drag_to(&mut s, c, (4.0, 6.5));
    move_up(&mut s, b, 1.0);
    assert_at(&mut s, c, along(&corners(1.0), SHARE, LEFT), "after the move");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_connector_in_a_flipped_group_keeps_its_label_as_a_right_angle_one_does() {
    let flipped = |curved: bool| {
        let (mut s, b, c) = bent(curved);
        let shapes: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
        let group = id_of(&run(&mut s, "shape.group", json!({"ids": shapes})));
        run(&mut s, "shape.flip", json!({"ids": [group], "axis": "horizontal"}));
        // One point of the page for both styles, whose labels do not start at one place.
        drag_to(&mut s, c, (8.0, 6.5));
        assert_at(&mut s, c, (8.0, 6.5), "the control: the drag is on the page");
        move_up(&mut s, b, 1.0);
        (pin(&mut s, c), saved(doc(&s), c))
    };
    let (curved, rows) = flipped(true);
    let (right, right_rows) = flipped(false);
    assert!(near(curved, right, 1.0e-8), "curved {curved:?}, right angle {right:?}");
    assert!(near(rows, right_rows, 1.0e-8), "{rows:?} {right_rows:?}");
}

// ---- shapes in the way ----------------------------------------------------------------------------------------------------------------

#[test]
fn a_dragged_label_of_a_curve_that_goes_round_a_shape_keeps_its_share_and_offset() {
    let (mut s, b, c, _) = walled(true);
    drag_to(&mut s, c, (6.0, 5.5));
    let (share, left) = saved(doc(&s), c);
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.5, "dy": 0.0}));
    assert_at(&mut s, c, along(&walled_corners(0.5), share, left), "after the move");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_label_a_person_put_on_a_shape_is_not_moved_off_it() {
    let (mut s, b, c, wall) = walled(true);
    drag_to(&mut s, c, (6.0, 4.0));
    let (share, left) = saved(doc(&s), c);
    run(&mut s, "shape.move", json!({"ids": [b], "dx": 0.5, "dy": 0.0}));
    let want = along(&walled_corners(0.5), share, left);
    let bounds = crate::draw::route::route_around::box_of(doc(&s), wall);
    assert!(bounds[0] < want.0 && want.0 < bounds[2] && bounds[1] < want.1 && want.1 < bounds[3], "the control: {want:?} is on the box {bounds:?}");
    assert_at(&mut s, c, want, "where the person put it");
}

// ---- save and reopen ------------------------------------------------------------------------------------------------------------------

#[test]
fn a_moved_label_is_kept_through_a_save_and_a_reopen_and_a_later_reroute() {
    for extension in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let path = dir.path(&format!("label.{extension}"));
        let (mut s, b, c) = bent(true);
        drag_to(&mut s, c, (4.0, 6.5));
        run(&mut s, "text.block_rotate", json!({"id": c, "by": 30}));
        run(&mut s, "file.save_as", json!({"path": path}));
        open(&mut s, &path);
        assert_at(&mut s, c, (4.0, 6.5), extension);
        assert!(same_direction(heading(&mut s, c), 30.0), "{extension}: {}", heading(&mut s, c));
        move_up(&mut s, b, 1.0);
        assert_at(&mut s, c, along(&corners(1.0), SHARE, LEFT), extension);
        assert!(same_direction(heading(&mut s, c), 30.0), "{extension} after the move: {}", heading(&mut s, c));
    }
}

/// A connector read from `.odg` is still DiaCraft's own where it holds the rows of a label's place: a drag after the reopen is recorded over them.
#[test]
fn a_label_dragged_again_after_an_odg_drawing_is_reopened_is_kept() {
    for curved in [true, false] {
        let dir = Dir::new();
        let path = dir.path("label.odg");
        let (mut s, b, c) = bent(curved);
        drag_to(&mut s, c, (4.0, 6.5));
        run(&mut s, "file.save_as", json!({"path": path}));
        open(&mut s, &path);
        // Right of the first leg, 0.75 along it: the route goes up there, so the offset is negative.
        drag_to(&mut s, c, (3.5, 5.25));
        move_up(&mut s, b, 1.0);
        assert_at(&mut s, c, along(&corners(1.0), 0.75 / 6.75, -0.5), "after the second drag and the move");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_moved_label_is_written_to_a_drawio_file_where_it_stands() {
    let (mut s, b, c) = bent(true);
    drag_to(&mut s, c, (4.0, 6.5));
    move_up(&mut s, b, 1.0);
    let want = along(&corners(1.0), SHARE, LEFT);
    assert_at(&mut s, c, want, "the control: the move keeps the place");
    let (xml, _) = save(doc(&s));
    let again = reopen(&xml);
    let edge = again
        .page(1)
        .unwrap()
        .shapes
        .iter()
        .find(|shape| shape.text.is_some() && shape.sheet.cell("BeginX").is_some())
        .map(|shape| shape.id)
        .unwrap_or_else(|| panic!("no connector with text in {xml}"));
    let got = diacraft_engine::draw::text_block_place(&again, 1, edge).unwrap().pin;
    assert!(near(got, want, 0.05), "{got:?}, want {want:?}, in {xml}");
}
