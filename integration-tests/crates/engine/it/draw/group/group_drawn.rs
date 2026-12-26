//! The members of a group that are drawn, with no master, hold their size and place as shares of it, as instances do, so that they follow the group wherever the
//! file is opened. The cells the rule leaves alone are the same ones: a line's, the size of a turned member, a formula of the member's own, the size of one set to Reposition only.
//! A drawing that holds numbers keeps them until an edit makes a group of its shapes or adds to one.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, SheetRef, Value, WriteOrigin};
use diacraft_engine::draw::shape_corners;
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::package::shape_with;
use serde_json::json;

use crate::draw::connect::connectors::connect_walkglue::page_xml;
use crate::draw::group::group_geometry::{assert_names_no_group, assert_same_picture, at, cells_dump, group, render, shape_of, tied_to};
use crate::draw::group::group_size::{FOLLOWS, drawn, factor, four_numbers, number, opened, own};
use crate::draw::group::metafile_convert::{convert, group_id, inserted, v30_emf};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, check_session, run};

/// A shape drawn with the tool `tool` from one corner (or end) to the other.
pub(crate) fn draw(s: &mut Session, tool: &str, from: (f64, f64), to: (f64, f64)) -> u32 {
    let id = id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": [[from.0, from.1], [to.0, to.1]]})));
    assert!(shape_of(doc(s), id).master.is_none(), "a drawn shape has no master");
    id
}

/// A drawn rectangle 2 by 1 inches and a drawn ellipse 1.5 by 1.25, whose joint box is 4.5 by 3.25 with its lower left corner at (1, 1).
pub(crate) fn rectangle_and_ellipse(s: &mut Session) -> [u32; 2] {
    [draw(s, "rectangle", (1.0, 1.0), (3.0, 2.0)), draw(s, "ellipse", (4.0, 3.0), (5.5, 4.25))]
}

/// The formula a shape holds itself in the cell `name`.
pub(crate) fn formula(d: &Document, id: u32, name: &str) -> Option<String> {
    own(d, id, name)?.formula.text().map(str::to_owned)
}

/// The formulas of the four cells of a shape.
pub(crate) fn formulas(d: &Document, id: u32) -> [Option<String>; 4] {
    FOLLOWS.map(|(name, _)| formula(d, id, name))
}

/// Whether each of the four cells of a shape is a share of the group `group`, in the order of `FOLLOWS`: `Width`, `Height`, `PinX`, `PinY`.
pub(crate) fn shares(d: &Document, id: u32, group: u32) -> [bool; 4] {
    FOLLOWS.map(|(name, side)| formula(d, id, name).is_some_and(|text| factor(&text, group, side).is_some()))
}

pub(crate) fn set_cell(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": cell, "formula": formula}));
}

/// Doubles the width of a group: its cell, as in the ShapeSheet, or its box, as a drag of a handle.
pub(crate) fn double_width(s: &mut Session, g: u32, by_cell: bool) {
    let d = doc(s);
    let [w, h, px, py] = four_numbers(d, g);
    let (x, y) = (px - number(d, g, "LocPinX"), py - number(d, g, "LocPinY"));
    if by_cell {
        set_cell(s, g, "Width", &format!("{} in", w * 2.0));
    } else {
        run(s, "shape.resize", json!({"page": 1, "id": g, "x": x, "y": y, "width": w * 2.0, "height": h}));
    }
}

#[track_caller]
pub(crate) fn near(got: [f64; 4], want: [f64; 4], what: &str) {
    for (((name, _), a), b) in FOLLOWS.iter().zip(got).zip(want) {
        assert!((a - b).abs() < 1.0e-9, "{what}, {name}: {a} is not {b}");
    }
}

// ---- what is written ---------------------------------------------------------------------------------------------------------------

#[test]
fn a_drawn_rectangle_and_ellipse_hold_shares_of_their_group_in_the_session_and_in_the_file() {
    let dir = Dir::new();
    let mut s = blank_session();
    let ids = rectangle_and_ellipse(&mut s);
    let before = render(&s);
    let was = ids.map(|id| four_numbers(doc(&s), id));
    let g = group(&mut s, &ids);
    assert_same_picture(&s, &before, "two drawn shapes grouped");
    assert_eq!(check_session(&s), Ok(()));
    let d = doc(&s);
    let (w, h) = (number(d, g, "Width"), number(d, g, "Height"));
    for (id, was) in ids.into_iter().zip(was) {
        // The size is the shape's own, and the pin is in the group's frame.
        let want = [was[0], was[1], was[2] - 1.0, was[3] - 1.0];
        near(four_numbers(d, id), want, "the numbers held");
        for ((name, side), want) in FOLLOWS.iter().zip(want) {
            let text = formula(d, id, name).unwrap_or_else(|| panic!("shape {id}: {name} is no formula"));
            let share = factor(&text, g, side).unwrap_or_else(|| panic!("shape {id}: {name} is `{text}`"));
            let extent = if *side == "Width" { w } else { h };
            assert!((share * extent - want).abs() < 1.0e-9, "shape {id}: {name} is `{text}`, of {extent}");
            assert_eq!(own(d, id, name).unwrap().unit.as_deref(), Some("IN"), "shape {id}: {name}");
        }
    }
    assert!(formulas(d, g).iter().all(Option::is_none), "the group's own size and place are numbers");
    // The file holds the same formulas, and reads back with them.
    let path = dir.path("drawn.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let xml = page_xml(&path);
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    for id in ids {
        for text in formulas(doc(&s), id).into_iter().flatten() {
            assert!(xml.contains(&format!(r#"F="{text}""#)), "the page part holds `{text}`");
        }
        assert_eq!(cells_dump(doc(&t), id), cells_dump(doc(&s), id), "shape {id} as saved");
    }
}

#[test]
fn a_group_of_drawn_shapes_made_twice_as_wide_takes_them_with_it_by_its_cell_and_by_its_box() {
    for by_cell in [true, false] {
        let mut s = blank_session();
        let ids = rectangle_and_ellipse(&mut s);
        let g = group(&mut s, &ids);
        let was = ids.map(|id| four_numbers(doc(&s), id));
        let cells = ids.map(|id| cells_dump(doc(&s), id));
        double_width(&mut s, g, by_cell);
        let d = doc(&s);
        assert!((number(d, g, "Width") - 9.0).abs() < 1.0e-9, "the group is 9 inches wide");
        for (id, was) in ids.into_iter().zip(was) {
            near(four_numbers(d, id), [was[0] * 2.0, was[1], was[2] * 2.0, was[3]], if by_cell { "by the cell" } else { "by the box" });
            assert!(tied_to(d, id, g), "shape {id} still holds shares");
        }
        assert_eq!(check_session(&s), Ok(()));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(ids.map(|id| cells_dump(doc(&s), id)), cells, "one undo step takes it back");
    }
}

// ---- a group in a group ------------------------------------------------------------------------------------------------------------

#[test]
fn a_group_in_a_group_follows_the_one_round_it_and_goes_on_following_after_its_own_members_move() {
    let mut s = blank_session();
    let [a, b] = rectangle_and_ellipse(&mut s);
    let c = draw(&mut s, "rectangle", (7.0, 1.0), (8.0, 2.0));
    let inner = group(&mut s, &[a, b]);
    let outer = group(&mut s, &[inner, c]);
    let d = doc(&s);
    assert!(tied_to(d, inner, outer) && tied_to(d, c, outer), "both members of the outer group");
    assert!(tied_to(d, a, inner) && tied_to(d, b, inner), "a member of the inner group is tied to the group it is directly in");
    // The outer group is 7 inches wide. Doubled, everything in it is.
    let was = [inner, c, a, b].map(|id| four_numbers(d, id));
    double_width(&mut s, outer, true);
    for (id, was) in [inner, c, a, b].into_iter().zip(was) {
        near(four_numbers(doc(&s), id), [was[0] * 2.0, was[1], was[2] * 2.0, was[3]], &format!("shape {id}"));
    }
    // A member moved out of the inner group's box: both groups fit their members again, and the inner one is a share of the outer one's new size.
    let corners = |s: &Session, id: u32| shape_corners(doc(s), 1, id).unwrap();
    let (of_b, of_c) = (corners(&s, b), corners(&s, c));
    run(&mut s, "shape.move", json!({"page": 1, "ids": [a], "dx": 0.0, "dy": -0.5}));
    let d = doc(&s);
    assert!((number(d, inner, "Height") - 3.75).abs() < 1.0e-9, "the inner group is higher by the move: {}", number(d, inner, "Height"));
    assert!((number(d, outer, "Height") - 3.75).abs() < 1.0e-9, "and so is the outer one: {}", number(d, outer, "Height"));
    assert_eq!(shares(d, inner, outer), [true; 4], "the inner group: {:?}", formulas(d, inner));
    assert_eq!(shares(d, c, outer), [true; 4], "the member beside it");
    assert_eq!(shares(d, b, inner), [true; 4], "the member that was not moved");
    for (id, was) in [(b, of_b), (c, of_c)] {
        for (now, was) in corners(&s, id).into_iter().zip(was) {
            assert!((now.0 - was.0).abs() < 1.0e-9 && (now.1 - was.1).abs() < 1.0e-9, "shape {id} stays where it was on the page");
        }
    }
    assert_eq!(check_session(&s), Ok(()));
    let was = [inner, c, b].map(|id| four_numbers(d, id));
    double_width(&mut s, outer, true);
    for (id, was) in [inner, c, b].into_iter().zip(was) {
        near(four_numbers(doc(&s), id), [was[0] * 2.0, was[1], was[2] * 2.0, was[3]], &format!("shape {id}, after the move"));
    }
}

#[test]
fn a_group_in_a_group_keeps_the_size_its_group_gives_it_when_a_member_of_it_does_not_follow() {
    // The turned member keeps its size, so the box of the inner group's members is not the inner group's frame once the outer group is wider.
    let mut s = blank_session();
    let [a, b] = rectangle_and_ellipse(&mut s);
    run(&mut s, "shape.rotate", json!({"ids": [b], "by": 90.0}));
    let c = draw(&mut s, "rectangle", (7.0, 1.0), (8.0, 2.0));
    let inner = group(&mut s, &[a, b]);
    let outer = group(&mut s, &[inner, c]);
    let was = four_numbers(doc(&s), inner);
    double_width(&mut s, outer, true);
    let d = doc(&s);
    near(four_numbers(d, inner), [was[0] * 2.0, was[1], was[2] * 2.0, was[3]], "the inner group");
    assert_eq!(shares(d, inner, outer), [true; 4]);
    assert_eq!(check_session(&s), Ok(()));
}

// ---- what is left alone ------------------------------------------------------------------------------------------------------------

#[test]
fn a_drawn_line_in_a_group_keeps_the_formulas_it_has_and_the_shape_beside_it_is_tied() {
    let mut s = blank_session();
    let boxed = draw(&mut s, "rectangle", (1.0, 1.0), (3.0, 2.0));
    let line = draw(&mut s, "line", (4.0, 1.0), (6.0, 3.0));
    let (before, was) = (render(&s), formulas(doc(&s), line));
    let g = group(&mut s, &[boxed, line]);
    let d = doc(&s);
    assert!(tied_to(d, boxed, g));
    assert_eq!(formulas(d, line), was, "the line's size and place are worked out from its ends");
    assert!(cells_dump(d, line).iter().all(|cell| !cell.contains("Sheet.")), "{:?}", cells_dump(d, line));
    assert_same_picture(&s, &before, "a rectangle and a line grouped");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_drawn_member_turned_by_thirty_degrees_is_tied_by_its_pin_and_keeps_its_size() {
    let mut s = blank_session();
    let [a, b] = rectangle_and_ellipse(&mut s);
    run(&mut s, "shape.rotate", json!({"ids": [a], "by": 30.0}));
    let (before, was) = (render(&s), four_numbers(doc(&s), a));
    let g = group(&mut s, &[a, b]);
    let d = doc(&s);
    assert_eq!(shares(d, a, g), [false, false, true, true], "the turned member: {:?}", formulas(d, a));
    assert!(formulas(d, a).iter().take(2).all(Option::is_none), "its size is two numbers");
    assert_eq!(four_numbers(d, a)[..2], was[..2], "and the ones it had");
    assert_eq!(shares(d, b, g), [true; 4], "the member that is not turned");
    assert_same_picture(&s, &before, "a turned member");
}

#[test]
fn a_guarded_size_and_the_size_of_a_member_set_to_reposition_only_stay_as_they_are() {
    let mut s = blank_session();
    let [a, b] = rectangle_and_ellipse(&mut s);
    let c = draw(&mut s, "rectangle", (7.0, 1.0), (8.0, 2.0));
    set_cell(&mut s, a, "Width", "GUARD(2 in)");
    run(&mut s, "shape.set_behavior", json!({"ids": [b], "in_group": "reposition"}));
    let was = [a, b].map(|id| cells_dump(doc(&s), id));
    let guard = formula(doc(&s), a, "Width");
    let g = group(&mut s, &[a, b, c]);
    let d = doc(&s);
    assert_eq!(formula(d, a, "Width"), guard, "the guard is the member's own formula");
    assert_eq!(shares(d, a, g), [false, true, true, true], "the guarded member: {:?}", formulas(d, a));
    assert_eq!(shares(d, b, g), [false, false, true, true], "the member set to Reposition only: {:?}", formulas(d, b));
    assert_eq!(shares(d, c, g), [true; 4], "the plain one");
    // The cells that are not tied are the ones each held.
    for (id, was, names) in [(a, &was[0], &["Width"][..]), (b, &was[1], &["Width", "Height"][..])] {
        let now = cells_dump(d, id);
        for name in names {
            let of = |cells: &[String]| cells.iter().find(|cell| cell.starts_with(&format!("{name} "))).cloned();
            assert_eq!(of(&now), of(was), "shape {id}: {name}");
        }
    }
}

// ---- taken apart -------------------------------------------------------------------------------------------------------------------

/// Three drawn rectangles whose numbers a share of the group's size does not give back to the last place: the first is a 29th of the width of the group of all three.
fn thin_ones(s: &mut Session) -> [u32; 3] {
    [draw(s, "rectangle", (1.0, 1.0), (1.1, 1.7)), draw(s, "rectangle", (2.0, 2.0), (2.7, 2.3)), draw(s, "rectangle", (3.3, 1.3), (3.9, 4.1))]
}

/// The size of a shape as its cells hold it: value and formula, to the last digit.
fn sizes(d: &Document, id: u32) -> Vec<String> {
    cells_dump(d, id).into_iter().filter(|cell| cell.starts_with("Width ") || cell.starts_with("Height ")).collect()
}

#[test]
fn an_ungroup_gives_the_members_the_numbers_they_had_to_the_last_digit() {
    let mut s = blank_session();
    let ids = thin_ones(&mut s);
    let was = ids.map(|id| sizes(doc(&s), id));
    let pins = ids.map(|id| four_numbers(doc(&s), id));
    let g = group(&mut s, &ids);
    assert!(ids.iter().all(|id| tied_to(doc(&s), *id, g)));
    run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    let d = doc(&s);
    for ((id, was), pins) in ids.into_iter().zip(was).zip(pins) {
        assert_eq!(sizes(d, id), was, "shape {id}: its size");
        assert!(formulas(d, id).iter().all(Option::is_none), "shape {id}: {:?}", formulas(d, id));
        near(four_numbers(d, id), pins, &format!("shape {id}"));
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_member_taken_out_of_its_group_has_its_numbers_again_and_the_others_follow_the_smaller_group() {
    let mut s = blank_session();
    let [a, b, c] = thin_ones(&mut s);
    let (was, pins) = (sizes(doc(&s), a), four_numbers(doc(&s), a));
    let g = group(&mut s, &[a, b, c]);
    run(&mut s, "shape.remove_from_group", json!({"ids": [a]}));
    let d = doc(&s);
    assert_eq!(sizes(d, a), was, "its size");
    assert!(formulas(d, a).iter().all(Option::is_none), "{:?}", formulas(d, a));
    near(four_numbers(d, a), pins, "the member taken out");
    assert!(tied_to(d, b, g) && tied_to(d, c, g), "the two that stay");
    assert!((number(d, g, "Width") - 1.9).abs() < 1.0e-9, "the group is the box of the two");
    let was = four_numbers(d, b);
    double_width(&mut s, g, true);
    near(four_numbers(doc(&s), b), [was[0] * 2.0, was[1], was[2] * 2.0, was[3]], "a member of the smaller group");
}

// ---- a drawing that holds numbers --------------------------------------------------------------------------------------------------

/// A page with a group (20) of two drawn boxes (21 and 22) held as numbers, and a drawn box (30) beside it.
pub(crate) fn older_group() -> String {
    let frame = r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="3"/><Cell N="Width" V="4"/><Cell N="Height" V="2"/><Cell N="LocPinX" V="2" F="Width*0.5"/><Cell N="LocPinY" V="1" F="Height*0.5"/>"#;
    let members = format!("{}{}", drawn(21, 0.5, 0.5), drawn(22, 3.5, 1.5));
    format!("{}{}", shape_with(20, r#" Type="Group""#, &format!("{frame}<Shapes>{members}</Shapes>")), drawn(30, 8.0, 6.0))
}

#[test]
fn a_group_of_a_file_that_holds_numbers_is_saved_as_it_was_and_tied_when_a_shape_is_added_to_it() {
    let dir = Dir::new();
    let mut s = opened(&dir, &older_group());
    let was = [21, 22].map(|id| cells_dump(doc(&s), id));
    let path = dir.path("saved.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    assert!(!page_xml(&path).contains("Sheet.20!"), "neither the open nor the save ties a member");
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    assert_eq!([21, 22].map(|id| cells_dump(doc(&t), id)), was, "the members as they were");
    // One more shape is added: every member of the group is tied, with the numbers it had.
    let (before, numbers) = (render(&t), [21, 22].map(|id| four_numbers(doc(&t), id)));
    run(&mut t, "shape.add_to_group", json!({"group": 20, "ids": [30]}));
    let d = doc(&t);
    for id in [21, 22, 30] {
        assert!(tied_to(d, id, 20), "shape {id}: {:?}", formulas(d, id));
    }
    for (id, was) in [21, 22].into_iter().zip(numbers) {
        near(four_numbers(d, id), was, &format!("shape {id}"));
    }
    assert_same_picture(&t, &before, "a shape added to the group");
    double_width(&mut t, 20, true);
    near(four_numbers(doc(&t), 21), [2.0, 1.0, 1.0, 0.5], "a member that was in the group all along");
    assert_eq!(check_session(&t), Ok(()));
}

#[test]
fn an_edit_of_a_member_of_a_group_that_holds_numbers_ties_nothing() {
    let dir = Dir::new();
    let mut s = opened(&dir, &older_group());
    run(&mut s, "shape.move", json!({"page": 1, "ids": [22], "dx": 0.5, "dy": 0.0}));
    let d = doc(&s);
    assert!((number(d, 20, "Width") - 4.5).abs() < 1.0e-9, "the group fits its members again");
    for id in [21, 22] {
        assert!(formulas(d, id).iter().all(Option::is_none), "shape {id}: {:?}", formulas(d, id));
    }
}

// ---- copies, and a picture made a group -------------------------------------------------------------------------------------------

#[test]
fn a_copy_of_a_group_of_drawn_shapes_ties_its_members_to_the_copy_and_a_member_copied_alone_holds_numbers() {
    let mut s = blank_session();
    let ids = rectangle_and_ellipse(&mut s);
    let g = group(&mut s, &ids);
    run(&mut s, "edit.copy", json!({"ids": [g]}));
    let pasted = run(&mut s, "edit.paste", json!({}))["ids"][0].clone();
    let doubled = run(&mut s, "shape.duplicate", json!({"ids": [g]}))["ids"][0].clone();
    let grid = json!({"ids": [g], "rows": 1, "row_spacing": 1, "columns": 2, "column_spacing": 1, "between": "edges", "match_rotation": false});
    let repeated = run(&mut s, "shape.array", grid)["ids"][0].clone();
    for (what, copy) in [("pasted", pasted), ("duplicated", doubled), ("repeated", repeated)] {
        let copy = u32::try_from(copy.as_u64().unwrap()).unwrap();
        let d = doc(&s);
        let members: Vec<u32> = shape_of(d, copy).children.iter().map(|member| member.id).collect();
        assert_eq!(members.len(), 2, "{what}");
        assert!(copy != g && members.iter().all(|id| tied_to(d, *id, copy)), "{what}: the members are tied to the copy");
    }
    run(&mut s, "edit.copy", json!({"ids": [ids[0]]}));
    let alone = u32::try_from(run(&mut s, "edit.paste", json!({}))["ids"][0].as_u64().unwrap()).unwrap();
    assert_names_no_group(doc(&s), alone, &[g], "a member pasted alone");
    assert!(formulas(doc(&s), alone).iter().all(Option::is_none), "{:?}", formulas(doc(&s), alone));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_shapes_a_picture_is_made_into_are_tied_to_their_group() {
    let (mut s, _dir, picture) = inserted(&v30_emf());
    let answer = convert(&mut s, &[picture]);
    let g = group_id(&answer, 0);
    let d = doc(&s);
    let members: Vec<u32> = shape_of(d, g).children.iter().map(|member| member.id).collect();
    let (lines, areas): (Vec<u32>, Vec<u32>) = members.into_iter().partition(|id| own(d, *id, "BeginX").is_some());
    assert!(!areas.is_empty() && areas.iter().all(|id| tied_to(d, *id, g)), "{areas:?} of group {g}");
    assert!(lines.iter().all(|id| shares(d, *id, g) == [false; 4]), "a line keeps its own formulas");
    assert_eq!(check_session(&s), Ok(()));
}

// ---- other files -------------------------------------------------------------------------------------------------------------------

/// Makes the shares of the shapes `ids` the numbers they hold, as an older drawing has them.
fn as_numbers(s: &mut Session, ids: &[u32]) {
    let failed = |e: String| EngineError::Failed { cmd: "test".into(), msg: e };
    s.edit("numbers", |d| {
        for id in ids {
            let sheet = SheetRef::Shape(at(d, *id));
            for (name, _) in FOLLOWS {
                let value = own(d, *id, name).and_then(|cell| cell.value).unwrap_or_else(|| Value::from_text("0"));
                let cell = CellEdit::Cell(Cell::constant(value).with_unit("IN"));
                d.write_cell(&sheet, &CellAddr::direct(name), cell, WriteOrigin::Drawing).map_err(|e| failed(e.to_string()))?;
            }
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_picture_and_a_diagram_file_of_the_group_are_the_same_with_shares_as_with_numbers() {
    let dir = Dir::new();
    let mut s = blank_session();
    s.pin_clock(Some(crate::support::native_common::PINNED));
    let ids = rectangle_and_ellipse(&mut s);
    let g = group(&mut s, &ids);
    let export = |s: &mut Session, name: &str| {
        let path = dir.path(name);
        run(s, "file.export", json!({"path": path}));
        std::fs::read(&path).unwrap()
    };
    let names = ["group.svg", "group.pdf", "group.drawio"];
    let shares = names.map(|name| export(&mut s, name));
    as_numbers(&mut s, &ids);
    assert!(ids.iter().all(|id| !tied_to(doc(&s), *id, g)));
    for (name, shares) in names.into_iter().zip(shares) {
        assert!(export(&mut s, name) == shares, "{name}: the bytes are the same");
    }
}

#[test]
fn an_opendocument_drawing_gives_a_drawn_member_back_as_it_gives_an_instance() {
    let dir = Dir::new();
    let mut s = blank_session();
    let plain = draw(&mut s, "rectangle", (1.0, 1.0), (3.0, 2.0));
    let instance = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let g = group(&mut s, &[plain, instance]);
    let was = [plain, instance].map(|id| four_numbers(doc(&s), id));
    assert!(tied_to(doc(&s), plain, g) && tied_to(doc(&s), instance, g));
    let path = dir.path("group.odg");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    let d = doc(&t);
    let read = d.pages.get(0).unwrap().shapes.iter().find(|shape| !shape.children.is_empty()).expect("the group");
    let members: Vec<&diacraft_doc::Shape> = read.children.iter().map(|member| &**member).collect();
    assert_eq!(members.len(), 2);
    let formulas = |shape: &diacraft_doc::Shape| FOLLOWS.map(|(name, _)| shape.sheet.cell(name).and_then(|cell| cell.formula.text()).is_some());
    assert_eq!(formulas(members[0]), formulas(members[1]), "the drawn member and the instance: which cells are formulas");
    for (member, was) in members.iter().zip(was) {
        for ((name, _), was) in FOLLOWS.iter().zip(was) {
            let now = member.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number).unwrap_or_else(|| panic!("no {name}"));
            assert!((now - was).abs() < 1.0e-4, "{name}: {now} is not {was}");
        }
    }
}
