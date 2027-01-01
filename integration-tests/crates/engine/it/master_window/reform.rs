//! An Update that takes a master from one shape to several loose shapes, or from several to one, and what it makes of the instances: the instance takes the other form about its
//! pin, which stays where it is on the page, with what the person gave it, and keeps its `ID`. Every place is read on the page.
//!
//! Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::{Cell, Document, FormulaSlot, Shape, ShapeType};
use diacraft_engine::Session;
use diacraft_engine::test_support::set_master_update_caps;
use serde_json::{Value, json};

use super::loose_places::{
    NEAR, NEAR_AFTER_A_FILE, assert_seen, close_window, drawing, drop_at, machine, near, number, open_window, parts_in_the_window, rectangle, seen,
    shape, turn,
};
use crate::draw::shapes::edit::{doc, id_of};
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// A drawing with the master "Machine" of one shape, a box of 2 by 1.
fn one_shape() -> Session {
    let mut s = blank_session();
    let body = rectangle(&mut s, 1.0, 1.0, 3.0, 2.0);
    machine(&mut s, &[body]);
    s
}

/// Draws the lamp in the window, outside the box on its right (the box takes (0, 0) to (2, 1) there), and updates.
fn add_a_lamp(s: &mut Session) -> Value {
    open_window(s);
    rectangle(s, 2.5, 0.0, 3.0, 0.5);
    close_window(s)
}

/// Deletes the shape number `part` of the master in its window.
fn delete_in_window(s: &mut Session, part: usize) {
    let ids = parts_in_the_window(s);
    run(s, "shape.delete", json!({"ids": [ids[part]]}));
}

/// Opens the window, deletes the lamp and updates.
fn take_the_lamp_away(s: &mut Session) -> Value {
    open_window(s);
    delete_in_window(s, 1);
    close_window(s)
}

/// `PinX` and `PinY` as the shape `id` holds them.
fn pin_cells(d: &Document, id: u32) -> [Option<Cell>; 2] {
    ["PinX", "PinY"].map(|name| shape(d, id).sheet.cells.get(name).cloned())
}

/// The formula the shape `id` holds in the cell `name`.
fn formula_of(d: &Document, id: u32, name: &str) -> Option<FormulaSlot> {
    shape(d, id).sheet.cells.get(name).map(|cell| cell.formula.clone())
}

/// The members of the group `group`, in order.
fn members(d: &Document, group: u32) -> Vec<Arc<Shape>> {
    shape(d, group).children.iter().cloned().collect()
}

/// What `text.copy` says the shape `id` reads.
fn words(s: &mut Session, id: u32) -> String {
    run(s, "text.copy", json!({"id": id}))["text"].as_str().unwrap_or_default().to_owned()
}

/// The `Connect` rows of page 1 from connector `id`: the shape and part each end is glued to, by the end.
fn glued(d: &Document, id: u32) -> Vec<(String, u32, u32)> {
    let page = d.page(1).expect("a page");
    page.connects
        .iter()
        .filter(|c| c.from_sheet == id)
        .map(|c| (c.from_cell.as_deref().unwrap_or("").to_owned(), c.to_sheet, c.to_part.unwrap_or(0)))
        .collect()
}

/// A shape is added to a master of one shape: each instance becomes a group of the two about its pin, keeps its `ID`, and the group is their box. A new drop gives the same picture. Catches a
/// group with no box, shapes read at the master's page places, and a pin that is written.
#[test]
fn a_second_shape_makes_each_instance_a_group_where_the_shape_stood() {
    let mut s = one_shape();
    let at = [drop_at(&mut s, 5.0, 5.0), drop_at(&mut s, 3.0, 2.0)];
    let closed = add_a_lamp(&mut s);
    assert_eq!(closed["updated_instances"], json!(2), "{closed}");
    let new = drop_at(&mut s, 9.0, 5.0);
    let d = doc(&s);
    for (group, (x, y)) in at.into_iter().zip([(5.0, 5.0), (3.0, 2.0)]) {
        let held = shape(d, group);
        assert_eq!((held.kind.clone(), held.children.len()), (ShapeType::Group, 2), "shape {group} is a group of two");
        let [body, lamp] = [members(d, group)[0].id, members(d, group)[1].id];
        assert_seen(d, body, (x - 0.5, y), (2.0, 1.0), "the box");
        assert_seen(d, lamp, (x + 1.25, y - 0.25), (0.5, 0.5), "the lamp");
        assert_seen(d, group, (x, y), (3.0, 1.0), "the group");
    }
    let body = members(d, new)[0].id;
    let lamp = members(d, new)[1].id;
    let (b, l) = (seen(d, body).middle, seen(d, lamp).middle);
    assert!(near(l.0 - b.0, 1.75, NEAR) && near(l.1 - b.1, -0.25, NEAR), "a new drop has the lamp there too: {b:?} {l:?}");
    assert_eq!(check_session(&s), Ok(()));
}

/// A turn or a flip that a person gave the instance stays with the shape that stayed: the group is neither turned nor flipped, and its box holds a turned shape by the box round it. A size made
/// by hand is a factor for the whole. Catches a group turned with the shape, and added shapes that stand along the turned shape.
#[test]
fn a_turned_a_wider_and_a_flipped_instance_keep_their_shape_and_put_the_new_one_in_its_frame() {
    let mut s = one_shape();
    let turned = drop_at(&mut s, 5.0, 5.0);
    run(&mut s, "shape.rotate", json!({"ids": [turned], "angle": 90}));
    let wider = drop_at(&mut s, 5.0, 2.0);
    run(&mut s, "shape.resize", json!({"id": wider, "x": 3.0, "y": 1.5, "width": 4.0, "height": 1.0}));
    let flipped = drop_at(&mut s, 9.0, 5.0);
    run(&mut s, "shape.flip", json!({"ids": [flipped], "axis": "horizontal"}));
    add_a_lamp(&mut s);
    let d = doc(&s);
    let part = |group: u32, k: usize| members(d, group)[k].id;
    assert_seen(d, part(turned, 0), (4.25, 5.0), (2.0, 1.0), "the turned box");
    assert!(near(turn(d, part(turned, 0)), 90f64.to_radians(), NEAR), "and keeps its turn");
    assert_seen(d, part(turned, 1), (6.0, 4.75), (0.5, 0.5), "the lamp of the turned one, along the page");
    assert_seen(d, turned, (5.0, 5.0), (2.5, 2.0), "the group round the turned box and the lamp");
    assert!(near(turn(d, turned), 0.0, NEAR), "the group is not turned");
    assert_seen(d, part(wider, 0), (4.0, 2.0), (4.0, 1.0), "the wider box");
    assert_seen(d, part(wider, 1), (7.5, 1.75), (1.0, 0.5), "the lamp of the wider one");
    assert_seen(d, wider, (5.0, 2.0), (6.0, 1.0), "the wider group");
    assert_seen(d, part(flipped, 0), (8.5, 5.0), (2.0, 1.0), "the flipped box");
    assert_seen(d, part(flipped, 1), (10.25, 4.75), (0.5, 0.5), "the lamp of the flipped one, along the page");
    assert_seen(d, flipped, (9.0, 5.0), (3.0, 1.0), "the flipped group");
    assert_eq!(check_session(&s), Ok(()));
}

/// The pin of the instance stays on the page, and a local pin that a person gave it stays with it, when a shape becomes a group and when a group becomes a shape. Catches a pin written by the
/// Update and a person's local pin lost.
#[test]
fn the_pin_and_the_local_pin_a_person_gave_stay_when_the_form_changes() {
    for (place, angle) in [("bottom-right", 0), ("top-left", 90), ("middle-right", 30)] {
        let mut s = one_shape();
        let held = drop_at(&mut s, 5.0, 5.0);
        run(&mut s, "shape.rotate", json!({"ids": [held], "angle": angle}));
        run(&mut s, "shape.pin", json!({"ids": [held], "at": place, "shape_stays": true}));
        let before = pin_cells(doc(&s), held);
        let formula = formula_of(doc(&s), held, "LocPinX");
        add_a_lamp(&mut s);
        let d = doc(&s);
        assert!(pin_cells(d, held) == before, "{place}: {before:?} {:?}", pin_cells(d, held));
        assert_eq!(formula_of(d, held, "LocPinX"), formula, "{place}: the local pin");
        assert_eq!(check_session(&s), Ok(()));
    }
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    run(&mut s, "shape.pin", json!({"ids": [group], "at": "bottom-right", "shape_stays": true}));
    let before = pin_cells(doc(&s), group);
    let formula = formula_of(doc(&s), group, "LocPinX");
    take_the_lamp_away(&mut s);
    let d = doc(&s);
    assert!(pin_cells(d, group) == before, "{before:?} {:?}", pin_cells(d, group));
    assert_eq!(formula_of(d, group, "LocPinX"), formula, "the local pin of the group goes to the shape");
    assert_seen(d, group, (5.0, 5.0), (2.0, 1.0), "the shape of a group pinned at a corner");
}

/// The values the reference application was read to give: a circle added 1 in to the right of a rectangle's right side. Each group stands about the middle where the rectangle's was: as dropped,
/// twice as wide, where the circle is twice as wide and twice as far, and turned by 30 degrees, where only the rectangle is turned. Catches a shape left where it stood, and a group turned with
/// the rectangle.
#[test]
fn an_added_circle_leaves_each_group_about_the_rectangles_middle() {
    let mut s = one_shape();
    let plain = drop_at(&mut s, 4.5625, 7.125);
    let wider = drop_at(&mut s, 3.875, 5.0);
    run(&mut s, "shape.resize", json!({"id": wider, "x": 1.875, "y": 4.5, "width": 4.0, "height": 1.0}));
    let turned = drop_at(&mut s, 6.5, 3.5625);
    run(&mut s, "shape.rotate", json!({"ids": [turned], "angle": 30}));
    open_window(&mut s);
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[2.875, 0.375], [3.125, 0.625]]}));
    close_window(&mut s);
    let d = doc(&s);
    let rows = [
        (plain, (4.0, 7.125), (6.0, 7.125), (2.0, 1.0), (0.25, 0.25)),
        (wider, (2.75, 5.0), (6.75, 5.0), (4.0, 1.0), (0.5, 0.25)),
        (turned, (5.995_512_7, 3.5625), (7.995_512_7, 3.5625), (2.0, 1.0), (0.25, 0.25)),
    ];
    for (group, rectangle_at, circle_at, rectangle_size, circle_size) in rows {
        let [body, dot] = [members(d, group)[0].id, members(d, group)[1].id];
        for (id, at, size, what) in [(body, rectangle_at, rectangle_size, "rectangle"), (dot, circle_at, circle_size, "circle")] {
            let got = seen(d, id);
            assert!(
                near(got.middle.0, at.0, 1.0e-4)
                    && near(got.middle.1, at.1, 1.0e-4)
                    && near(got.width, size.0, NEAR)
                    && near(got.height, size.1, NEAR),
                "the {what} of group {group}: {got:?}, not at {at:?} with {size:?}"
            );
        }
        assert!(near(turn(d, group), 0.0, NEAR), "group {group} is not turned");
    }
    assert!(near(turn(d, members(d, turned)[0].id), 30f64.to_radians(), NEAR), "the rectangle keeps its turn");
    assert_eq!(check_session(&s), Ok(()));
}

/// What the person gave the instance goes to the member that stayed, and a connector glued to a point of the shape goes to that point of the member; one glued to the whole shape stays on the
/// `ID`, which is the group. Catches text, a fill and a layer left on the group, and glue that comes loose or moves.
#[test]
fn what_the_person_gave_the_instance_goes_with_the_shape_that_stayed_and_its_glue_too() {
    let mut s = one_shape();
    let held = drop_at(&mut s, 5.0, 5.0);
    run(&mut s, "text.insert", json!({"id": held, "text": "Pump"}));
    run(&mut s, "sheet.set_cell", json!({"id": held, "cell": "FillForegnd", "formula": "4"}));
    run(&mut s, "hyperlink.set", json!({"id": held, "links": [{"address": "https://example.com"}]}));
    run(&mut s, "layer.add", json!({"name": "Left", "page": 1}));
    run(&mut s, "layer.assign", json!({"ids": [held], "layers": ["Left"]}));
    let on_point = id_of(&run(&mut s, "connector.add", json!({"from": {"id": held, "x": 4.0, "y": 5.0}, "to": {"x": 2.0, "y": 5.0}})));
    let whole = id_of(&run(&mut s, "connector.add", json!({"from": {"id": held}, "to": {"x": 5.0, "y": 8.0}})));
    let at = (number(doc(&s), on_point, "BeginX"), number(doc(&s), on_point, "BeginY"));
    add_a_lamp(&mut s);
    let body = members(doc(&s), held)[0].id;
    assert_eq!(words(&mut s, body), "Pump", "the words are the member's");
    let d = doc(&s);
    let member = shape(d, body);
    assert!(member.sheet.cells.get("FillForegnd").is_some(), "the fill");
    assert!(member.sheet.cells.get("LayerMember").is_some(), "the layer");
    assert!(member.sheet.sections.iter().any(|section| section.name.as_str() == "Hyperlink"), "the link");
    assert!(shape(d, held).text.is_none(), "the group holds no words");
    assert!(glued(d, on_point).iter().any(|(_, to, part)| *to == body && *part >= 100), "the point glue: {:?}", glued(d, on_point));
    let now = (number(d, on_point, "BeginX"), number(d, on_point, "BeginY"));
    assert!(
        near(now.0, at.0 - 0.5, NEAR) && near(now.1, at.1, NEAR),
        "the end goes with the point of the box, half what the group gained: {now:?} was {at:?}"
    );
    assert!(glued(d, whole).iter().any(|(_, to, _)| *to == held), "the glue to the whole shape is the group's: {:?}", glued(d, whole));
    assert_eq!(check_session(&s), Ok(()));
}

/// A second shape of the master that is deleted makes each group one shape again, where its member stood, with its size and words, and not stretched to the group's box. The `ID` is kept, and
/// a connector glued to a point of the member is glued to the shape. Catches a shape left as wide as the group was, lost words and loose glue.
#[test]
fn taking_the_second_shape_away_makes_each_group_the_shape_again() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    let body = members(doc(&s), group)[0].id;
    run(&mut s, "text.insert", json!({"id": body, "text": "Pump"}));
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": body, "x": 4.0, "y": 5.0}, "to": {"x": 2.0, "y": 5.0}})));
    take_the_lamp_away(&mut s);
    assert_eq!(words(&mut s, group), "Pump");
    let d = doc(&s);
    let held = shape(d, group);
    assert_eq!((held.kind.clone(), held.children.len(), held.master.is_some()), (ShapeType::Shape, 0, true));
    assert_seen(d, group, (5.0, 5.0), (2.0, 1.0), "the shape");
    assert!(glued(d, connector).iter().any(|(_, to, part)| *to == group && *part >= 100), "{:?}", glued(d, connector));
    assert!(near(number(d, connector, "BeginX"), 4.0, NEAR) && near(number(d, connector, "BeginY"), 5.0, NEAR), "the end has not moved");
    assert_eq!(check_session(&s), Ok(()));
}

/// A group that a person made twice as wide gives the shape twice the width that it has in the new master; one that was left as dropped takes the size of the shape in the new master. Catches the
/// person's sizing lost, and a size held for nothing.
#[test]
fn a_group_made_twice_as_wide_gives_twice_the_masters_new_width_and_an_unsized_one_takes_it() {
    let mut s = drawing();
    let sized = drop_at(&mut s, 5.0, 5.0);
    run(&mut s, "shape.resize", json!({"id": sized, "x": 3.0, "y": 4.5, "width": 4.0, "height": 1.0}));
    let plain = drop_at(&mut s, 5.0, 2.0);
    open_window(&mut s);
    let ids = parts_in_the_window(&s);
    run(&mut s, "sheet.set_cell", json!({"id": ids[0], "page": 1, "cell": "Width", "formula": "3 in"}));
    delete_in_window(&mut s, 1);
    close_window(&mut s);
    let d = doc(&s);
    assert_seen(d, sized, (5.0, 5.0), (6.0, 1.0), "the sized one");
    assert_seen(d, plain, (5.0, 2.0), (3.0, 1.0), "the plain one");
    assert_eq!(check_session(&s), Ok(()));
}

/// A shape that a person put into the group by hand stays where it was when the group becomes one shape. Catches the person's shape thrown away with the members.
#[test]
fn a_shape_put_in_by_hand_stays_on_the_page_when_the_group_becomes_a_shape() {
    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    let own = rectangle(&mut s, 4.0, 3.0, 4.5, 3.5);
    run(&mut s, "shape.add_to_group", json!({"group": group, "ids": [own]}));
    let before = seen(doc(&s), own);
    take_the_lamp_away(&mut s);
    let d = doc(&s);
    let after = seen(d, own);
    assert!(near(after.middle.0, before.middle.0, NEAR) && near(after.middle.1, before.middle.1, NEAR), "{before:?} {after:?}");
    assert!(near(after.width, before.width, NEAR) && near(after.height, before.height, NEAR), "{before:?} {after:?}");
    assert_eq!(check_session(&s), Ok(()));
}

/// Where no shape of the master stays (all drawn anew), the instance is a new drop with its middle where the old one's was: from one shape to several, and from several to one. Catches an
/// instance placed by the old shape's corner, and one left with cells of a shape that is gone.
#[test]
fn an_instance_none_of_whose_shapes_stay_is_a_new_drop_at_its_middle() {
    let mut s = one_shape();
    let held = drop_at(&mut s, 5.0, 5.0);
    open_window(&mut s);
    rectangle(&mut s, 0.0, 0.0, 1.0, 1.0);
    rectangle(&mut s, 2.0, 0.0, 3.0, 1.0);
    delete_in_window(&mut s, 0);
    close_window(&mut s);
    let d = doc(&s);
    assert_seen(d, held, (5.0, 5.0), (3.0, 1.0), "the group of the two new shapes");

    let mut s = drawing();
    let group = drop_at(&mut s, 5.0, 5.0);
    open_window(&mut s);
    rectangle(&mut s, 3.0, 0.0, 4.0, 1.0);
    let ids = parts_in_the_window(&s);
    run(&mut s, "shape.delete", json!({"ids": [ids[0], ids[1]]}));
    close_window(&mut s);
    let d = doc(&s);
    assert_seen(d, group, (5.0, 5.0), (1.0, 1.0), "the one new shape");
    assert_eq!(check_session(&s), Ok(()));
}

/// A master that goes to one group none of whose shapes stayed gives each instance the group's members: they count against the cap of member changes like any other. Catches members made past
/// the cap.
#[test]
fn the_members_of_a_new_drop_count_against_the_caps() {
    let mut s = drawing();
    drop_at(&mut s, 5.0, 5.0);
    open_window(&mut s);
    let ids = parts_in_the_window(&s);
    let a = rectangle(&mut s, 3.0, 0.0, 4.0, 1.0);
    let b = rectangle(&mut s, 4.5, 0.0, 5.5, 1.0);
    run(&mut s, "shape.group", json!({"ids": [a, b]}));
    run(&mut s, "shape.delete", json!({"ids": [ids[0], ids[1]]}));
    set_master_update_caps(&mut s, 10, 3);
    let before = snapshot(&s);
    let refused = s.execute("master.close", &json!({"update": true})).expect_err("past the cap of member changes");
    assert!(refused.to_string().contains("too many shapes at once"), "{refused}");
    assert!(snapshot(&s).document == before.document, "nothing changed");
    set_master_update_caps(&mut s, 10, 4);
    close_window(&mut s);
}

/// An instance from which a person deleted the member that stays is a new drop of the one shape: the members it is given count against the cap too. Catches members that the plan did not count
/// because the master kept the shape.
#[test]
fn the_members_of_an_instance_that_lost_its_member_count_against_the_caps_too() {
    let mut s = blank_session();
    let a = rectangle(&mut s, 1.0, 1.0, 2.0, 2.0);
    let b = rectangle(&mut s, 2.5, 1.0, 3.5, 2.0);
    run(&mut s, "shape.group", json!({"ids": [a, b]}));
    let group = doc(&s).page(1).expect("a page").shapes.iter().next().expect("the group").id;
    let lamp = rectangle(&mut s, 4.0, 1.0, 4.5, 1.5);
    machine(&mut s, &[group, lamp]);
    let held = drop_at(&mut s, 5.0, 5.0);
    let own = members(doc(&s), held)[0].id;
    run(&mut s, "shape.delete", json!({"ids": [own]}));
    open_window(&mut s);
    delete_in_window(&mut s, 1);
    set_master_update_caps(&mut s, 10, 2);
    let before = snapshot(&s);
    let refused = s.execute("master.close", &json!({"update": true})).expect_err("past the cap of member changes");
    assert!(refused.to_string().contains("too many shapes at once"), "{refused}");
    assert!(snapshot(&s).document == before.document, "nothing changed");
    set_master_update_caps(&mut s, 10, 3);
    close_window(&mut s);
    assert_eq!(check_session(&s), Ok(()));
}

/// An instance that is a member of a group of the person's, and one on a background page, change their form where they are. Catches a place read in the page's frame for a shape in a group,
/// and a background page left out.
#[test]
fn an_instance_in_a_group_and_one_on_a_background_page_change_form_too() {
    let mut s = one_shape();
    let held = drop_at(&mut s, 5.0, 5.0);
    let other = rectangle(&mut s, 7.0, 6.0, 8.0, 7.0);
    run(&mut s, "shape.group", json!({"ids": [held, other]}));
    let behind = id_of(&run(&mut s, "page.add", json!({"background": true, "name": "Behind"})));
    let far = id_of(&run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Machine", "page": behind, "x": 5.0, "y": 5.0})));
    add_a_lamp(&mut s);
    let d = doc(&s);
    let at = d.find_shape(diacraft_doc::Owner::Page(1), held).expect("the instance");
    let held = d.shape(&at).expect("the instance");
    let [body, lamp] = [0, 1].map(|k| held.children.get(k).expect("a member").id);
    assert_seen(d, body, (4.5, 5.0), (2.0, 1.0), "the box in the group");
    assert_seen(d, lamp, (6.25, 4.75), (0.5, 0.5), "the lamp in the group");
    let on_back = d.find_shape(diacraft_doc::Owner::Page(behind), far).expect("the far instance");
    assert_eq!(d.shape(&on_back).expect("the far instance").children.len(), 2, "the background page's instance is a group");
    assert_eq!(check_session(&s), Ok(()));
}

/// One Undo gives back every byte, both ways, and Redo gives the Update again. Catches a change outside the step.
#[test]
fn one_undo_gives_back_every_byte_both_ways() {
    for several_first in [false, true] {
        let mut s = if several_first { drawing() } else { one_shape() };
        let held = drop_at(&mut s, 5.0, 5.0);
        run(&mut s, "text.insert", json!({"id": held, "text": "Pump"}));
        let before = doc(&s).clone();
        let undo = snapshot(&s).undo_steps;
        if several_first {
            take_the_lamp_away(&mut s);
        } else {
            add_a_lamp(&mut s);
        }
        let after = doc(&s).clone();
        assert_eq!(snapshot(&s).undo_steps, undo + 1, "one step");
        assert_eq!(shape(&after, held).kind == ShapeType::Group, !several_first, "the instance changed its form");
        run(&mut s, "edit.undo", json!({}));
        assert!(doc(&s) == &before, "undo gives back the drawing ({several_first})");
        run(&mut s, "edit.redo", json!({}));
        assert!(doc(&s) == &after, "redo gives the Update ({several_first})");
    }
}

/// Saved in each format and opened again after either way, nothing moves. Catches places that a file cannot hold.
#[test]
fn nothing_moves_after_a_save_and_an_opening_either_way() {
    for (ext, several_first) in [("diacraft", false), ("vsdx", false), ("odg", false), ("diacraft", true), ("vsdx", true), ("odg", true)] {
        let mut s = if several_first { drawing() } else { one_shape() };
        let held = drop_at(&mut s, 5.0, 5.0);
        if several_first {
            take_the_lamp_away(&mut s);
        } else {
            add_a_lamp(&mut s);
        }
        let ids: Vec<u32> = std::iter::once(held).chain(members(doc(&s), held).iter().map(|c| c.id)).collect();
        let was: Vec<_> = ids.iter().map(|id| seen(doc(&s), *id)).collect();
        let dir = Dir::new();
        let path = dir.path(&format!("machines.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        for (id, was) in ids.iter().zip(was) {
            let now = seen(doc(&back), *id);
            assert!(
                near(now.middle.0, was.middle.0, NEAR_AFTER_A_FILE)
                    && near(now.middle.1, was.middle.1, NEAR_AFTER_A_FILE)
                    && near(now.width, was.width, NEAR_AFTER_A_FILE),
                "{ext} {several_first}: shape {id} was {was:?}, is {now:?}"
            );
        }
    }
}

/// What a person moved inside an instance that is a group stays where it is beside the others when the master gains a loose shape and when it loses it again, and stays tied to the group it is in.
/// Catches a place that goes on being a share of the shape with the old `ID`, which is the new group round them all.
#[test]
fn a_shape_moved_inside_an_instance_stays_in_its_group_when_the_form_changes() {
    let mut s = blank_session();
    let parts = [rectangle(&mut s, 1.0, 1.0, 2.0, 2.0), rectangle(&mut s, 2.5, 1.0, 3.0, 2.0)];
    let body = id_of(&run(&mut s, "shape.group", json!({"ids": parts})));
    machine(&mut s, &[body]);
    let at = drop_at(&mut s, 5.0, 5.0);
    let [moved, other] = [members(doc(&s), at)[0].id, members(doc(&s), at)[1].id];
    run(&mut s, "shape.move", json!({"ids": [moved], "dx": 0.25, "dy": 0.0}));
    let apart = |s: &Session| seen(doc(s), other).middle.0 - seen(doc(s), moved).middle.0;
    let tied_to = |s: &Session, group: u32| match formula_of(doc(s), moved, "PinX") {
        Some(FormulaSlot::Local(formula)) => formula.source.starts_with(&format!("Sheet.{group}!")),
        _ => false,
    };
    let before = apart(&s);
    assert!(tied_to(&s, at), "a move inside a group ties the place to it");
    add_a_lamp(&mut s);
    let inner = members(doc(&s), at)[0].id;
    assert!(near(apart(&s), before, NEAR), "with the lamp: {} and {before}", apart(&s));
    assert!(tied_to(&s, inner), "{:?}", formula_of(doc(&s), moved, "PinX"));
    take_the_lamp_away(&mut s);
    assert!(near(apart(&s), before, NEAR), "without it: {} and {before}", apart(&s));
    assert!(tied_to(&s, at), "{:?}", formula_of(doc(&s), moved, "PinX"));
    assert_eq!(check_session(&s), Ok(()));
}

/// A shape that is turned in the master holds no size of its own in a drop. One that a person made wider stays so when the group becomes one shape, as one that is not turned does. Catches the
/// size of the master given back.
#[test]
fn a_turned_member_made_wider_stays_so_when_the_group_becomes_a_shape() {
    let mut s = blank_session();
    let body = rectangle(&mut s, 1.0, 1.0, 3.0, 2.0);
    run(&mut s, "shape.rotate", json!({"ids": [body], "angle": 30}));
    let lamp = rectangle(&mut s, 6.0, 1.0, 7.0, 2.0);
    machine(&mut s, &[body, lamp]);
    let [wider, plain] = [drop_at(&mut s, 5.0, 5.0), drop_at(&mut s, 5.0, 9.0)];
    let part = members(doc(&s), wider)[0].id;
    run(&mut s, "sheet.set_cell", json!({"id": part, "page": 1, "cell": "Width", "formula": "4 in"}));
    take_the_lamp_away(&mut s);
    let d = doc(&s);
    let [wider, plain] = [wider, plain].map(|id| (seen(d, id).width, turn(d, id)));
    assert!(near(wider.0, 4.0, NEAR) && near(plain.0, 2.0, NEAR), "{wider:?} and {plain:?}");
    assert!(near(wider.1, plain.1, NEAR), "and both are turned as the master is");
    assert_eq!(check_session(&s), Ok(()));
}
