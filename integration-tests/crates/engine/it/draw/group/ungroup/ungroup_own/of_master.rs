//! Ungroup of a grouped shape of a stencil: the link of the whole shape to its master goes first, and only with `break_master`, and the shape is then taken apart as any group is. The
//! figure of the group stays, in a box that fits it.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Lookup, Owner, RowKey, Shape, ShapeRef, ShapeType};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use super::{draw, group, local, members, resize_group, set_cell, set_text, shape_of, top, words};
use crate::draw::container::lanes::swimlane_cells::{sample, shape_at};
use crate::draw::group::group::{assert_same_picture, end_on_page, render};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::sheetview::sheet_cross_pages::session_of;
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

/// How near two numbers of cells are the same one.
const NEAR: f64 = 1.0e-7;

/// The words of a shape that its own lock keeps whole.
pub(super) const LOCKED: &str = "is locked against changes to its members, so it was not ungrouped";

/// The words of a list, a lane, a phase, a frame or a pool that no lock keeps whole.
pub(super) const IN_ORDER: &str = "keeps the shapes in it in order, so it was not ungrouped";

pub(super) fn number(d: &Document, id: u32, name: &str) -> f64 {
    let (_, value) = local(d, id, name).unwrap_or_else(|| panic!("shape {id} holds no {name}"));
    value.and_then(|v| v.parse().ok()).unwrap_or_else(|| panic!("{name} of shape {id} is no number"))
}

pub(super) fn assert_numbers(d: &Document, id: u32, want: &[(&str, f64)]) {
    for (name, value) in want {
        let now = number(d, id, name);
        assert!((now - value).abs() < NEAR, "{name} of shape {id} is {now}, want {value}");
    }
}

/// Every shape of the page, at every depth, that is no marker.
pub(super) fn every(d: &Document) -> Vec<&Shape> {
    let mut found = Vec::new();
    let mut stack: Vec<&Shape> = d.page(1).unwrap().shapes.iter().map(AsRef::as_ref).collect();
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter().map(AsRef::as_ref));
        found.push(shape);
    }
    found
}

/// No shape of the page names a master, stands for a shape of one or is the marker of one.
pub(super) fn assert_no_links(d: &Document, what: &str) {
    for shape in every(d) {
        assert_eq!((shape.master, shape.master_shape, shape.del), (None, None, false), "{what}: shape {}", shape.id);
    }
}

/// The formulas that the shape holds itself, each with its place.
pub(super) fn formulas(shape: &Shape) -> Vec<(String, String)> {
    let text = |cell: &diacraft_doc::Cell| if let FormulaSlot::Local(f) = &cell.formula { Some(f.source.to_string()) } else { None };
    let mut out: Vec<(String, String)> = shape.sheet.cells.iter().filter_map(|(name, cell)| Some((name.as_str().to_owned(), text(cell)?))).collect();
    for section in &shape.sheet.sections {
        let of = section.name.as_str();
        out.extend(section.cells.iter().filter_map(|(name, cell)| Some((format!("{of}.{}", name.as_str()), text(cell)?))));
        for row in &section.rows {
            out.extend(row.cells.iter().filter_map(|(name, cell)| Some((format!("{of}.{:?}.{}", row.key(of), name.as_str()), text(cell)?))));
        }
    }
    out
}

/// The command is refused in words, which are given back, and nothing changes.
pub(super) fn refused(s: &mut Session, command: &str, params: &Json) -> String {
    let before = snapshot(s);
    let error = s.execute(command, params).expect_err("the call is refused");
    assert_eq!(snapshot(s), before, "a refusal changes nothing: {error}");
    error.to_string()
}

pub(super) fn ungroup(s: &mut Session, ids: &[u32]) -> Json {
    run(s, "shape.ungroup", json!({"ids": ids, "break_master": true}))
}

pub(super) fn next_undo(s: &Session) -> Option<String> {
    s.history().and_then(|history| history.next_undo_label()).map(str::to_owned)
}

/// Gives the shape a `User` row of its own, `Mine`, with the number 7.
pub(super) fn own_row(s: &mut Session, id: u32) {
    run(s, "sheet.add_row", json!({"id": id, "page": 1, "section": "User", "name": "Mine"}));
    set_cell(s, id, "User.Mine", "7");
}

fn ids(answer: &Json) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect()
}

/// A page with one Cube, 1.5 by 1 in with its middle at (4, 5): the group and its members, the top and the side.
pub(super) fn cube() -> (Session, u32, [u32; 2]) {
    let mut s = blank_session();
    let cube = drop_shape(&mut s, "cube", 4.0, 5.0);
    run(&mut s, "sheet.set_cell", json!({"id": cube, "page": 1, "cell": "FillForegnd", "formula": "RGB(60,120,216)"}));
    let parts = members(doc(&s), cube);
    (s, cube, [parts[0], parts[1]])
}

/// Gives the shape one path, a rectangle from its lower left corner to (`right`, `top`), each a formula with its number, as `Width=0.3`.
pub(super) fn outline(mut shape: ShapeBuilder, right: &str, top: &str) -> ShapeBuilder {
    let rows = [("MoveTo", "0", "0"), ("LineTo", right, "0"), ("LineTo", right, top), ("LineTo", "0", top), ("LineTo", "0", "0")];
    for (ix, (kind, x, y)) in (1_u32..).zip(rows) {
        shape = shape.row_type("Geometry", Some(0), RowKey::Ix(ix), kind);
        for (name, at) in [("X", x), ("Y", y)] {
            shape = match at.split_once('=') {
                Some((formula, value)) => shape.row_formula("Geometry", Some(0), RowKey::Ix(ix), name, formula, value),
                None => shape.row_cell("Geometry", Some(0), RowKey::Ix(ix), name, at),
            };
        }
    }
    shape
}

/// A page of letter paper on its side, which keeps its size: a page with no size is not drawn.
pub(super) fn letter() -> PageBuilder {
    PageBuilder::new().cell("PageWidth", "11").cell("PageHeight", "8.5").cell("DrawingResizeType", "2")
}

/// The master "Block": the group 5, 1.5 by 1 in, whose own figure is a filled rectangle of 1.3 by 0.8 in at its lower left corner, and two members beside it. The first is 6, whose `Width` is a fifth
/// of the group's, with a connection point, and the second 7, as wide as 6. The row `User.Wide` of the group reads the width of 6. One instance of it stands on the page with its pin at (4, 5): the group 7 and its members 8 and 9.
pub(super) fn block() -> Session {
    let lengths = |shape: ShapeBuilder, cells: &[(&str, &str)]| cells.iter().fold(shape, |shape, (name, value)| shape.cell(name, value));
    let painted = |shape: ShapeBuilder, fill: &str| {
        shape.cell("FillPattern", "1").cell("FillForegnd", fill).cell("LinePattern", "1").cell("LineWeight", "0.01")
    };
    let framed = [("PinX", "0.75"), ("PinY", "0.5"), ("Width", "1.5"), ("Height", "1")];
    let host = lengths(ShapeBuilder::new(5).group(), &framed).formula("LocPinX", "Width*0.5", "0.75").formula("LocPinY", "Height*0.5", "0.5");
    let host = outline(painted(host, "#3c78d8"), "Width-0.2=1.3", "Height-0.2=0.8");
    let host = host.row_formula("Connection", None, RowKey::Ix(0), "X", "Width", "1.5").row_formula(
        "Connection",
        None,
        RowKey::Ix(0),
        "Y",
        "Height*0.5",
        "0.5",
    );
    let host = host.row_formula("User", None, RowKey::name("Wide"), "Value", "Sheet.6!Width", "0.3");
    let first = ShapeBuilder::new(6).formula("Width", "Sheet.5!Width*0.2", "0.3").cell("Height", "0.1").cell("PinX", "0.2").cell("PinY", "0.93");
    let first = first.cell("LocPinX", "0.15").cell("LocPinY", "0.05");
    let first = first.row_cell("Connection", None, RowKey::Ix(0), "X", "0.3").row_cell("Connection", None, RowKey::Ix(0), "Y", "0.05");
    let first = outline(painted(first, "#cc0000"), "Width=0.3", "Height=0.1");
    let second = ShapeBuilder::new(7).formula("Width", "Sheet.6!Width", "0.3").cell("Height", "0.1").cell("PinX", "1").cell("PinY", "0.93");
    let second = outline(painted(second.cell("LocPinX", "0.15").cell("LocPinY", "0.05"), "#38761d"), "Width=0.3", "Height=0.1");
    let master = MasterBuilder::new().name("Block").shape(host.child(first).child(second));
    let instance = ShapeBuilder::new(7).named("Block", "Block").master(1).group().cell("PinX", "4").cell("PinY", "5");
    let instance = instance
        .child(ShapeBuilder::new(8).master_shape(6).kind(ShapeType::Shape))
        .child(ShapeBuilder::new(9).master_shape(7).kind(ShapeType::Shape));
    session_of(DocBuilder::new().master(1, master).page(1, letter().shape(instance)).build())
}

/// The formula of the row `User.Wide` that the shape 7 of [`block`] holds itself.
pub(super) fn wide(d: &Document) -> Vec<String> {
    formulas(shape_of(d, 7)).into_iter().filter(|(place, _)| place.contains("Wide")).map(|(_, formula)| formula).collect()
}

/// The Cube of Basic Shapes: refused until the call says `break_master`, then its top, its side and its front are three plain shapes that name no master, where they were. The front has the group's name
/// and number, and a box of 1.3 by 0.8 in. One step, Ungroup.
#[test]
fn a_cube_is_taken_apart_into_its_three_faces_when_the_call_breaks_its_link() {
    let (mut s, cube, [top_face, side]) = cube();
    let (before, picture) = (doc(&s).clone(), render(&s));
    let says = refused(&mut s, "shape.ungroup", &json!({"ids": [cube]}));
    assert!(says.contains("Cube was made from a master, and Ungroup breaks its link to the master") && says.contains("break_master"), "{says}");

    let answer = ungroup(&mut s, &[cube]);
    let d = doc(&s);
    assert_eq!(answer, json!({"page": 1, "ungrouped": 1, "ids": [top_face, side, cube]}));
    assert_eq!(top(d), [top_face, side, cube], "the front stands in front of the others, as the cube drew it");
    assert_no_links(d, "the cube");
    assert!(every(d).iter().all(|shape| shape.kind == ShapeType::Shape && shape.children.is_empty()));
    assert_eq!(shape_of(d, cube).name.as_deref(), Some("Cube"), "the front has the name of the cube");
    assert_numbers(d, cube, &[("Width", 1.3), ("Height", 0.8), ("PinX", 3.9), ("PinY", 4.9)]);
    assert_same_picture(&s, &picture, "the three faces draw where they did");
    assert_eq!(next_undo(&s).as_deref(), Some("Ungroup"));
    assert_eq!(check_session(&s), Ok(()));

    let after = doc(&s).clone();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo gives back the cube with its master");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &after);
}

/// A formula of a part that names the group is the number it held. One that names another part names the shape on the page. A connector glued to the whole of the group is glued to the shape that stays.
#[test]
fn the_parts_of_a_made_master_keep_the_formulas_that_name_each_other_and_no_other() {
    let mut s = block();
    let far = draw(&mut s, "rectangle", (8.0, 4.5), (9.0, 5.5));
    let connector = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 7}, "to": {"id": far}})));
    let on_point = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 7, "point": 0}, "to": {"id": far}})));
    let picture = render(&s);
    let begin = end_on_page(doc(&s), connector, "Begin");
    let says = refused(&mut s, "shape.ungroup", &json!({"ids": [7]}));
    assert!(says.contains("break_master"), "{says}");

    assert_eq!(ids(&ungroup(&mut s, &[7])), [8, 9, 7]);
    let d = doc(&s);
    assert_no_links(d, "the block");
    assert_eq!(shape_of(d, 7).name.as_deref(), Some("Block"));
    assert_eq!(shape_of(d, 7).kind, ShapeType::Shape);
    assert_numbers(d, 7, &[("Width", 1.3), ("Height", 0.8), ("PinX", 3.9), ("PinY", 4.9)]);
    assert_eq!(local(d, 8, "Width"), Some((None, Some("0.3".to_owned()))), "a number, as the group is no group any more");
    assert_eq!(local(d, 9, "Width").and_then(|(formula, _)| formula).as_deref(), Some("Sheet.8!Width"), "the other part, by its number on the page");
    assert_eq!(wide(d), ["Sheet.8!Width"], "what the group read of a part, by the number of the part on the page");
    assert!(d.page(1).unwrap().connects.iter().any(|row| row.from_sheet == connector && row.to_sheet == 7), "the connector is glued to what stays");
    let now = end_on_page(d, connector, "Begin");
    assert!((now.0 - begin.0).abs() < NEAR && (now.1 - begin.1).abs() < NEAR, "its end stays: {begin:?} to {now:?}");
    let to_point = d.page(1).unwrap().connects.iter().find(|row| row.from_sheet == on_point && row.to_sheet == 7).expect("glued to a point still");
    assert_eq!(to_point.to_cell.as_deref(), Some("Connections.X1"), "the same point");
    let at_point = end_on_page(d, on_point, "Begin");
    assert!((at_point.0 - 4.75).abs() < NEAR && (at_point.1 - 5.0).abs() < NEAR, "the point stands where it stood: {at_point:?}");
    assert_same_picture(&s, &picture, "the block");
    assert_eq!(check_session(&s), Ok(()));
}

/// A turn and a flip stay as they are, and the box is fitted in the shape's own frame.
#[test]
fn a_turned_and_a_flipped_shape_of_a_stencil_is_taken_apart_where_it_stands() {
    let mut s = block();
    run(&mut s, "shape.rotate", json!({"ids": [7], "by": 90}));
    let picture = render(&s);
    ungroup(&mut s, &[7]);
    assert_numbers(doc(&s), 7, &[("Width", 1.3), ("Height", 0.8), ("PinX", 4.1), ("PinY", 4.9), ("Angle", std::f64::consts::FRAC_PI_2)]);
    assert_same_picture(&s, &picture, "turned by 90 degrees");
    assert_eq!(check_session(&s), Ok(()));

    for axis in ["horizontal", "vertical"] {
        let (mut s, cube, _) = cube();
        run(&mut s, "shape.flip", json!({"ids": [cube], "axis": axis}));
        let picture = render(&s);
        ungroup(&mut s, &[cube]);
        assert_no_links(doc(&s), axis);
        assert_numbers(doc(&s), cube, &[("Width", 1.3), ("Height", 0.8)]);
        assert_same_picture(&s, &picture, axis);
        assert_eq!(check_session(&s), Ok(()), "{axis}");
    }
}

/// `LockGroup` refuses as it did, whether the call breaks the link or not, and nothing changes.
#[test]
fn a_lock_against_ungrouping_refuses_whatever_the_call_says() {
    let (mut s, cube, _) = cube();
    set_cell(&mut s, cube, "LockGroup", "1");
    let words: Vec<String> =
        [false, true].iter().map(|breaks| refused(&mut s, "shape.ungroup", &json!({"ids": [cube], "break_master": breaks}))).collect();
    assert!(!words[0].contains("master"), "{}", words[0]);
    assert_eq!(words[0], words[1], "the lock comes before the link");
}

/// The words of the group stay with its figure, where they stood.
#[test]
fn the_words_of_a_cube_stay_on_its_front() {
    let (mut s, cube, _) = cube();
    set_text(&mut s, cube, "On the front");
    let picture = render(&s);
    ungroup(&mut s, &[cube]);
    assert_eq!(words(doc(&s), cube), "On the front");
    assert_numbers(doc(&s), cube, &[("Width", 1.3), ("Height", 0.8)]);
    assert_same_picture(&s, &picture, "the words are where they were");
    assert_eq!(check_session(&s), Ok(()));
}

/// A cube whose depth a person changed with its handle keeps it: the faces have the numbers that they had, and no formula of one names the shape that stays. The handle stays with the front.
#[test]
fn the_faces_keep_the_depth_that_a_handle_gave_them() {
    let (mut s, cube, faces) = cube();
    run(&mut s, "sheet.set_cell", json!({"id": cube, "page": 1, "cell": "Controls.Row_1.Y", "formula": "Height*0.55"}));
    let picture = render(&s);
    ungroup(&mut s, &[cube]);
    let d = doc(&s);
    assert_numbers(d, cube, &[("Width", 1.05), ("Height", 0.55)]);
    let named = format!("Sheet.{cube}!");
    for face in faces {
        let held: Vec<_> = formulas(shape_of(d, face)).into_iter().filter(|(_, source)| source.contains(&named)).collect();
        assert!(held.is_empty(), "face {face} reads the group: {held:?}");
    }
    assert!(shape_of(d, cube).sheet.sections.iter().any(|section| section.name.as_str() == "Control"), "the handle stays with the figure");
    assert_same_picture(&s, &picture, "the depth stays");
    assert_eq!(check_session(&s), Ok(()));
}

/// The handle of a cube still works on the front that stays: let down, it makes the front smaller, and the box stays.
#[test]
fn the_handle_of_a_cube_still_works_on_the_front_that_stays() {
    let (mut s, cube, _) = cube();
    ungroup(&mut s, &[cube]);
    let fits = formulas(shape_of(doc(&s), cube)).into_iter().any(|(place, source)| place.starts_with("Geometry") && source.contains("User."));
    assert!(fits, "the figure still reads the row that the handle gives");
    let picture = render(&s);
    set_cell(&mut s, cube, "Controls.Row_1.Y", "Height*0.75");
    assert_ne!(render(&s).rgba_premul, picture.rgba_premul, "the front follows the handle");
    assert_numbers(doc(&s), cube, &[("Width", 1.3), ("Height", 0.8)]);
    assert_eq!(check_session(&s), Ok(()));
}

/// The Shape Data, the menu rows and the connection points that the group carried stay with the shape that stays, each point where it stood. Of the handles the one that changes the figure stays,
/// and the two of the master, which moved only its parts, go.
#[test]
fn what_the_group_carried_stays_with_its_figure() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "parking-roads.intersection", 4.0, 5.0);
    let rows = |s: &Session, section: &str| -> usize {
        shape_of(doc(s), id).sheet.sections.iter().filter(|held| held.name.as_str() == section).map(|held| held.rows.len()).sum()
    };
    let points =
        |s: &Session| -> Vec<(f64, f64)> { diacraft_engine::draw::connection_points(doc(s), 1, id).iter().map(|point| (point.x, point.y)).collect() };
    own_row(&mut s, id);
    // A handle of our own, which the place of the words reads.
    run(&mut s, "sheet.add_row", json!({"id": id, "page": 1, "section": "Controls", "name": "Words"}));
    set_cell(&mut s, id, "Controls.Words.X", "Width*0.25");
    set_cell(&mut s, id, "TxtPinX", "Controls.Words");
    let (stood, picture) = (points(&s), render(&s));
    ungroup(&mut s, &[id]);
    assert_eq!(shape_of(doc(&s), id).kind, ShapeType::Shape);
    for section in ["Property", "Actions", "Connection"] {
        assert!(rows(&s, section) > 0, "the rows of {section} stay");
    }
    assert!(rows(&s, "User") > 1, "its own row and those of the master");
    let listed = run(&mut s, "shape.controls", json!({"id": id}));
    let handles: Vec<&str> = listed["handles"].as_array().unwrap().iter().filter_map(|handle| handle["row"].as_str()).collect();
    assert_eq!(handles, ["Words"], "the handle that changes the figure");
    let now = points(&s);
    assert!(now.len() == stood.len() && !now.is_empty(), "{stood:?} to {now:?}");
    assert!(now.iter().zip(&stood).all(|(a, b)| (a.0 - b.0).abs() < NEAR && (a.1 - b.1).abs() < NEAR), "{stood:?} to {now:?}");
    assert_same_picture(&s, &picture, "the shape with its data");
    let words_at = number(doc(&s), id, "TxtPinX");
    run(&mut s, "shape.move_control", json!({"id": id, "row": "Words", "dx": 0.1, "dy": 0.0}));
    let words_now = number(doc(&s), id, "TxtPinX");
    assert!((words_now - words_at - 0.1).abs() < 1.0e-6, "the words follow the handle: {words_at} to {words_now}");
    assert_eq!(check_session(&s), Ok(()));
}

/// A group whose figure is not seen and that has no words goes, and all that it carried with it.
#[test]
fn what_a_group_with_no_figure_that_is_seen_carried_goes_with_it() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "it-service.configuration-management-database", 4.0, 5.0);
    let parts = members(doc(&s), id);
    let picture = render(&s);
    assert_eq!(ids(&ungroup(&mut s, &[id])), parts, "the parts alone");
    assert_eq!(top(doc(&s)), parts);
    assert_same_picture(&s, &picture, "nothing that was seen is gone");
    assert_eq!(check_session(&s), Ok(()));
}

/// A connector glued to a point of a part stays glued to it, and follows it when it is moved.
#[test]
fn a_connector_glued_to_a_point_of_a_part_goes_on_following_the_part() {
    let mut s = block();
    let far = draw(&mut s, "rectangle", (8.0, 4.5), (9.0, 5.5));
    let connector = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": 8, "point": 0}, "to": {"id": far}})));
    let begin = end_on_page(doc(&s), connector, "Begin");
    ungroup(&mut s, &[7]);
    assert!(doc(&s).page(1).unwrap().connects.iter().any(|row| row.from_sheet == connector && row.to_sheet == 8));
    let now = end_on_page(doc(&s), connector, "Begin");
    assert!((now.0 - begin.0).abs() < NEAR && (now.1 - begin.1).abs() < NEAR, "{begin:?} to {now:?}");
    run(&mut s, "shape.move", json!({"page": 1, "ids": [8], "dx": 0.0, "dy": 1.0}));
    let moved = end_on_page(doc(&s), connector, "Begin");
    assert!((moved.0 - begin.0).abs() < NEAR && (moved.1 - begin.1 - 1.0).abs() < NEAR, "it follows: {moved:?}");
    assert_eq!(check_session(&s), Ok(()));
}

/// A group among the parts stays a group, with no master. Named itself, it goes one level into the shape round it, whose link is broken too.
#[test]
fn a_group_among_the_parts_goes_one_level_at_a_time() {
    let mut s = crate::draw::group::deleted_part::nest_drawing();
    assert_eq!(ids(&ungroup(&mut s, &[10])), [11, 12]);
    let d = doc(&s);
    assert_eq!((top(d), members(d, 12)), (vec![11, 12], vec![13, 14]), "the inner group stays a group");
    assert_no_links(d, "the outer group");
    assert_eq!(check_session(&s), Ok(()));

    let mut s = crate::draw::group::deleted_part::nest_drawing();
    assert!(refused(&mut s, "shape.ungroup", &json!({"ids": [12]})).contains("break_master"));
    assert_eq!(ids(&ungroup(&mut s, &[12])), [13, 14]);
    let d = doc(&s);
    assert_eq!((top(d), members(d, 10)), (vec![10], vec![11, 13, 14]));
    assert_no_links(d, "the inner group");
    assert_eq!(check_session(&s), Ok(()));
}

/// A part that was deleted does not come back, and no marker is left on the page.
#[test]
fn a_part_that_was_deleted_does_not_come_back() {
    let (mut s, cube, [top_face, side]) = cube();
    run(&mut s, "shape.delete", json!({"ids": [top_face]}));
    let picture = render(&s);
    assert_eq!(ids(&ungroup(&mut s, &[cube])), [side, cube]);
    assert_no_links(doc(&s), "a cube with no top");
    assert_same_picture(&s, &picture, "a cube with no top");
    assert_eq!(check_session(&s), Ok(()));
}

/// Several shapes, some of a stencil and some made on the page, are taken apart in one step. Without `break_master` none is.
#[test]
fn shapes_of_a_stencil_and_groups_of_a_person_go_in_one_step() {
    let (mut s, cube, faces) = cube();
    let boxes = [drop_shape(&mut s, "rectangle", 7.0, 2.0), drop_shape(&mut s, "rectangle", 9.0, 2.0)];
    let mine = group(&mut s, &boxes);
    let before = doc(&s).clone();
    assert!(refused(&mut s, "shape.ungroup", &json!({"ids": [mine, cube]})).contains("break_master"));
    let answer = ungroup(&mut s, &[mine, cube]);
    assert_eq!((answer["ungrouped"].clone(), ids(&answer)), (json!(2), vec![faces[0], faces[1], cube, boxes[0], boxes[1]]));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one step");
}

/// A shape of a stencil inside a group that a person made is taken apart in that group, and a resize of that group sizes the shape that stays with the others.
#[test]
fn a_shape_of_a_stencil_inside_a_group_goes_into_that_group() {
    let (mut s, cube, faces) = cube();
    let other = drop_shape(&mut s, "rectangle", 8.0, 5.0);
    let mine = group(&mut s, &[cube, other]);
    let picture = render(&s);
    ungroup(&mut s, &[cube]);
    let d = doc(&s);
    assert_eq!((top(d), members(d, mine)), (vec![mine], vec![faces[0], faces[1], cube, other]));
    assert_numbers(d, cube, &[("Width", 1.3), ("Height", 0.8)]);
    assert!(
        local(d, cube, "Width").and_then(|(f, _)| f).is_some_and(|f| f.starts_with(&format!("Sheet.{mine}!Width*"))),
        "tied to the group round it"
    );
    assert_same_picture(&s, &picture, "inside a group");
    assert_eq!(check_session(&s), Ok(()));
    let (width, height) = (number(d, mine, "Width"), number(d, mine, "Height"));
    resize_group(&mut s, mine, width * 2.0, height);
    assert_numbers(doc(&s), cube, &[("Width", 2.6), ("Height", 0.8)]);
}

/// A shape that a person put into a shape of a stencil has a link of its own, which stays.
#[test]
fn a_shape_with_a_master_of_its_own_keeps_it() {
    let (mut s, cube, _) = cube();
    let mine = drop_shape(&mut s, "rectangle", 7.0, 5.0);
    run(&mut s, "shape.add_to_group", json!({"group": cube, "ids": [mine]}));
    ungroup(&mut s, &[cube]);
    assert!(shape_of(doc(&s), mine).master.is_some(), "the rectangle is still an instance of its master");
    assert!(shape_of(doc(&s), cube).master.is_none());
    assert_eq!(check_session(&s), Ok(()));
}

/// The groups `ids` of the page are refused as any protected shape is with their lock on, and in words of their own with it off. Beside a shape that can be taken apart each is passed over and named.
fn assert_kept_whole(s: &mut Session, ids: &[u32], what: &str) {
    for &id in ids {
        for (lock, want) in [("1", LOCKED), ("0", IN_ORDER)] {
            set_cell(s, id, "LockGroup", lock);
            for breaks in [false, true] {
                let says = refused(s, "shape.ungroup", &json!({"ids": [id], "break_master": breaks}));
                assert!(says.contains(want), "{what}, shape {id}, lock {lock}: {says}");
                assert_eq!(says.contains("a lock is cleared in"), lock == "1", "{what}, shape {id}: only a lock that is on is named: {says}");
            }
        }
        let cube = drop_shape(s, "cube", 9.0, 9.5);
        let answer = ungroup(s, &[id, cube]);
        assert_eq!((answer["ungrouped"].clone(), answer["locked"].clone()), (json!(1), json!([id])), "{what}: {answer}");
        assert!(answer["says"].as_str().unwrap().contains(IN_ORDER), "{what}: {answer}");
        run(s, "edit.undo", json!({}));
        run(s, "edit.undo", json!({}));
    }
}

/// A list stays whole, since what it holds would be left with no holder and no order.
#[test]
fn a_list_is_refused_with_its_lock_on_and_off() {
    let mut s = blank_session();
    let class = drop_shape(&mut s, "uml-class.class", 5.0, 4.0);
    assert!(shape_of(doc(&s), class).has_members(), "a class is drawn by a group");
    assert_kept_whole(&mut s, &[class], "a class");
}

/// The frame, the lists, the lanes and the phases of a cross-functional flowchart stay whole too. DiaCraft draws each with one shape, and a file of another program with a group, as here.
#[test]
fn the_parts_of_a_files_flowchart_are_refused_with_their_lock_on_and_off() {
    let mut flowchart = sample(true);
    let page = Arc::make_mut(flowchart.pages.get_mut(0).unwrap());
    let parts: Vec<u32> = page.shapes.iter().map(|part| part.id).collect();
    assert_eq!(parts.len(), 8, "a frame, two lists, three lanes and two phases");
    for place in 0..page.shapes.len() {
        let part = Arc::make_mut(page.shapes.get_mut(place).unwrap());
        let heading = shape_at(part.id + 100, (0.0, 0.0, 0.5, 0.5));
        part.kind = ShapeType::Group;
        part.edit_members(|members| members.push(Arc::new(heading)));
    }
    let mut s = session_of(flowchart);
    assert_kept_whole(&mut s, &parts, "a flowchart of a file");
}

/// A position of an org chart is refused as a protected shape, in every family, dropped and after its chart took another family: a chart is a chart of whole positions.
#[test]
fn a_position_of_an_org_chart_is_refused_as_a_protected_shape_in_every_family() {
    let kinds = ["executive", "manager", "position", "consultant", "vacancy", "assistant", "staff"];
    let is_position = |id: &str| id.starts_with("orgchart") && id.rsplit('.').next().is_some_and(|kind| kinds.contains(&kind));
    let positions: Vec<&str> = diacraft_engine::stencil::all_masters().filter(|spec| is_position(spec.id)).map(|spec| spec.id).collect();
    assert!(positions.len() >= 60, "the positions of the families: {}", positions.len());
    let refuses = |s: &mut Session, id: u32, what: &str| {
        for breaks in [false, true] {
            let says = refused(s, "shape.ungroup", &json!({"ids": [id], "break_master": breaks}));
            assert!(says.contains(LOCKED), "{what}: {says}");
        }
    };
    let mut s = blank_session();
    for master in positions {
        let id = drop_shape(&mut s, master, 4.0, 4.0);
        assert!(shape_of(doc(&s), id).has_members(), "{master} is drawn by a group");
        refuses(&mut s, id, master);
        run(&mut s, "shape.delete", json!({"ids": [id]}));
    }
    drop_shape(&mut s, "orgchart.manager", 4.0, 4.0);
    for family in ["split", "stack", "tab"] {
        run(&mut s, "orgchart.change_family", json!({"family": family}));
        let id = doc(&s).page(1).unwrap().shapes.iter().find(|shape| shape.has_members()).map(|shape| shape.id).unwrap();
        refuses(&mut s, id, family);
    }
}

/// A text annotation, a group of positions, a team's frame and an event of BPMN are taken apart as any shape is. A position inside such a group stays one.
#[test]
fn a_note_and_the_groups_of_an_org_chart_are_taken_apart_as_any_shape() {
    for master in ["bpmn.text-annotation", "orgchart-split.three-positions", "orgchart.team-frame", "bpmn.start-event"] {
        let mut s = blank_session();
        let id = drop_shape(&mut s, master, 5.0, 4.0);
        let picture = render(&s);
        let answer = ungroup(&mut s, &[id]);
        assert!(answer["ungrouped"] == json!(1) && !ids(&answer).is_empty(), "{master}: {answer}");
        assert_no_links(doc(&s), master);
        assert_same_picture(&s, &picture, master);
        assert_eq!(check_session(&s), Ok(()), "{master}");
        // What reads the rows of such a shape goes on with the page.
        run(&mut s, "orgchart.info", json!({}));
    }
}

/// The file is read again with the shapes that were on the page: no group, no master of one, the front in its fitted box.
#[test]
fn a_cube_taken_apart_is_saved_and_opened_again_in_each_format() {
    for name in ["faces.vsdx", "faces.odg", "faces.diacraft"] {
        let (mut s, cube, _) = cube();
        ungroup(&mut s, &[cube]);
        let dir = Dir::new();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let d = doc(&t);
        let shapes = &d.pages.get(0).unwrap().shapes;
        assert_eq!(shapes.len(), 3, "{name}");
        assert!(shapes.iter().all(|shape| shape.children.is_empty() && shape.master.is_none() && shape.master_shape.is_none()), "{name}");
        let front = shapes.iter().next_back().unwrap();
        let size = |cell: &str| match front.sheet.lookup(&CellAddr::direct(cell)) {
            Lookup::Found(cell) => cell.value.as_ref().and_then(diacraft_doc::Value::number).unwrap(),
            _ => panic!("{name}: the front holds no {cell}"),
        };
        assert!((size("Width") - 1.3).abs() < 1.0e-3 && (size("Height") - 0.8).abs() < 1.0e-3, "{name}: {} by {}", size("Width"), size("Height"));
        assert_eq!(check_session(&t), Ok(()), "{name}");
    }
}

/// A group that a person made, whose box holds more than its own figure, leaves the figure in a box that fits it too.
#[test]
fn a_group_of_a_person_leaves_its_figure_in_a_box_that_fits_it() {
    let mut s = blank_session();
    let outer = draw(&mut s, "rectangle", (1.0, 1.0), (3.0, 2.0));
    run(&mut s, "shape.format", json!({"ids": [outer], "fill": "#FFD966"}));
    run(&mut s, "shape.convert_to_group", json!({"ids": [outer]}));
    let small = draw(&mut s, "rectangle", (4.0, 1.0), (4.5, 1.5));
    run(&mut s, "shape.add_to_group", json!({"group": outer, "ids": [small]}));
    run(&mut s, "shape.update_alignment_box", json!({"ids": [outer]}));
    assert_numbers(doc(&s), outer, &[("Width", 3.5), ("Height", 1.0)]);
    let picture = render(&s);
    run(&mut s, "shape.ungroup", json!({"ids": [outer]}));
    assert_numbers(doc(&s), outer, &[("Width", 2.0), ("Height", 1.0), ("PinX", 2.0), ("PinY", 1.5)]);
    assert_same_picture(&s, &picture, "the yellow box");
    assert_eq!(check_session(&s), Ok(()));
}

/// The words of the refusal are those of a bad parameter, as Convert to Group has them.
#[test]
fn the_refusal_is_one_of_the_call_and_not_of_the_shape() {
    let (mut s, cube, _) = cube();
    let error = s.execute("shape.ungroup", &json!({"ids": [cube]})).unwrap_err();
    assert!(bad_params_msg(&error).contains("pass break_master true to do that"), "{error}");
    assert!(doc(&s).find_shape(Owner::Page(1), cube).is_some_and(|at: ShapeRef| doc(&s).shape(&at).unwrap().master.is_some()));
}
