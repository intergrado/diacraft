//! Remove from Group, Group and Convert to Group on one part of a grouped shape of a stencil. Remove from Group breaks the link of the whole
//! shape, since its parts share it, and only with `break_master`. Group and Convert to Group leave the whole its master and ask nothing: a part that Group takes out takes its own cells, and a
//! part that Convert to Group makes a group stays a part.

use diacraft_doc::{CellAddr, Document, Resolver, ShapeType, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, ShapeBuilder};
use serde_json::json;

use super::of_master::{assert_no_links, assert_numbers, block, cube, letter, next_undo, outline, refused, wide};
use super::{members, shape_of, top};
use crate::draw::group::group::{assert_same_picture, at, render};
use crate::draw::shapes::edit::{doc, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::sheetview::sheet_cross_pages::session_of;
use crate::{check_session, run};

/// The most that a byte of the picture is off where two faces share a line: the edge of the line is drawn once or twice as the one face or the other comes last, which is a quarter of the scale at most. It
/// was 54 for this cube in an exported picture.
const SHARED_LINE: u8 = 64;

/// The part goes one level up, just in front of the group it left. The rest stays a group, and neither names a master. One step, Remove from Group.
#[test]
fn a_part_is_taken_out_and_the_rest_stays_a_group_with_no_master() {
    let mut s = block();
    let (before, picture) = (doc(&s).clone(), render(&s));
    let says = refused(&mut s, "shape.remove_from_group", &json!({"ids": [8]}));
    assert!(says.contains("Block was made from a master, and Remove from Group breaks its link to the master"), "{says}");

    let answer = run(&mut s, "shape.remove_from_group", json!({"ids": [8], "break_master": true}));
    assert_eq!(answer, json!({"page": 1, "removed": 1, "ids": [8]}));
    let d = doc(&s);
    assert_eq!((top(d), members(d, 7)), (vec![7, 8], vec![9]));
    assert_eq!(shape_of(d, 7).kind, ShapeType::Group);
    assert_no_links(d, "the block");
    assert_eq!(wide(d), ["Sheet.8!Width"], "the group still reads the part, which stands beside it");
    assert_numbers(d, 7, &[("Width", 1.5), ("Height", 1.0), ("PinX", 4.0), ("PinY", 5.0)]);
    assert_same_picture(&s, &picture, "the part and the rest draw where they did");
    assert_eq!(next_undo(&s).as_deref(), Some("Remove from Group"));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo gives back the instance");
}

/// The top of a cube: the front and the side stay as they were drawn. The top stands in front of the front then, just above the group it left, and before it stood behind it: only
/// the line that the two share is drawn in another order.
#[test]
fn the_top_of_a_cube_is_taken_out_and_the_front_keeps_its_shape() {
    let (mut s, cube, [top_face, side]) = cube();
    let picture = render(&s);
    assert!(refused(&mut s, "shape.remove_from_group", &json!({"ids": [top_face]})).contains("break_master"));
    run(&mut s, "shape.remove_from_group", json!({"ids": [top_face], "break_master": true}));
    let d = doc(&s);
    assert_eq!((top(d), members(d, cube)), (vec![cube, top_face], vec![side]));
    assert_no_links(d, "the cube");
    let now = render(&s);
    let off: Vec<u8> = now.rgba_premul.iter().zip(&picture.rgba_premul).map(|(a, b)| a.abs_diff(*b)).filter(|off| *off > 0).collect();
    assert!(off.len() <= 200 && off.iter().all(|off| *off <= SHARED_LINE), "{} bytes are off, by {:?} at most", off.len(), off.iter().max());
    assert_eq!(check_session(&s), Ok(()));
}

/// A lock against ungrouping keeps the parts, whatever the call says of the link.
#[test]
fn a_locked_shape_gives_up_no_part() {
    let (mut s, cube, [top_face, _]) = cube();
    run(&mut s, "sheet.set_cell", json!({"id": cube, "page": 1, "cell": "LockGroup", "formula": "1"}));
    let words: Vec<String> =
        [false, true].iter().map(|breaks| refused(&mut s, "shape.remove_from_group", &json!({"ids": [top_face], "break_master": breaks}))).collect();
    assert!(!words[0].contains("master"), "{}", words[0]);
    assert_eq!(words[0], words[1]);
}

/// The members of shape `id` that are shapes and no markers of deleted ones.
fn live(d: &Document, id: u32) -> Vec<u32> {
    shape_of(d, id).children.iter().filter(|member| !member.del).map(|member| member.id).collect()
}

/// The master and the master shape that shape `id` names.
fn link(d: &Document, id: u32) -> (Option<u32>, Option<u32>) {
    let shape = shape_of(d, id);
    (shape.master, shape.master_shape)
}

/// What the cell `name` of shape `id` reads, its own or the one its master gives.
fn value(d: &Document, id: u32, name: &str) -> String {
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at(d, id)), &CellAddr::direct(name));
    found.and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned())).unwrap_or_default()
}

/// Group on one part takes it out of its shape into a group of its own, in front of everything, in one step Group. The shape keeps its master, the part takes its own cells, and no `break_master` is needed.
#[test]
fn group_on_one_part_leaves_the_shape_its_master() {
    let mut s = block();
    let (before, picture) = (doc(&s).clone(), render(&s));
    let made = id_of(&run(&mut s, "shape.group", json!({"ids": [8]})));
    let d = doc(&s);
    assert_eq!((top(d), members(d, made), live(d, 7)), (vec![7, made], vec![8], vec![9]));
    assert_eq!(members(d, 7).len(), 2, "a marker holds the place of the part that left");
    assert_eq!((link(d, 7), link(d, 9)), ((Some(1), None), (None, Some(7))));
    assert_eq!((link(d, made), link(d, 8)), ((None, None), (None, None)));
    assert_eq!(wide(d), ["Sheet.8!Width"], "the shape still reads the part");
    // The shape keeps its master, which gives it its size: its cells are read through it.
    for (name, want) in [("Width", 1.5), ("Height", 1.0), ("PinX", 4.0), ("PinY", 5.0)] {
        let now: f64 = value(d, 7, name).parse().unwrap_or_else(|_| panic!("shape 7 reads no {name}"));
        assert!((now - want).abs() < 1.0e-7, "{name} of shape 7 is {now}, want {want}");
    }
    assert_same_picture(&s, &picture, "the part and the rest draw where they did");
    assert_eq!(next_undo(&s).as_deref(), Some("Group"));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo gives back the instance");
}

/// Convert to Group on one part makes it a group at its place in the shape, and both keep their link. Ungroup makes it a plain member again.
#[test]
fn convert_to_group_on_one_part_leaves_the_shape_and_the_part_their_master() {
    let mut s = block();
    let (before, picture) = (doc(&s).clone(), render(&s));
    let answer = run(&mut s, "shape.convert_to_group", json!({"ids": [8]}));
    assert_eq!(answer["converted"], json!([{"picture": 8, "group": 8, "shapes": 0}]), "{answer}");
    let d = doc(&s);
    assert_eq!((top(d), members(d, 7)), (vec![7], vec![8, 9]), "at its place in the shape");
    assert_eq!((shape_of(d, 8).kind.clone(), shape_of(d, 9).kind.clone()), (ShapeType::Group, ShapeType::Shape));
    assert_eq!((link(d, 7), link(d, 8)), ((Some(1), None), (None, Some(6))));
    assert_same_picture(&s, &picture, "the block with a part that is a group");
    assert_eq!(next_undo(&s).as_deref(), Some("Convert to Group"));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "shape.ungroup", json!({"ids": [8]}));
    assert_eq!((shape_of(doc(&s), 8).kind.clone(), members(doc(&s), 7), link(doc(&s), 8)), (ShapeType::Shape, vec![8, 9], (None, Some(6))));
    for _ in 0..2 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(doc(&s), &before, "one Undo each");
}

/// A change of the master afterwards reaches the shape and the parts that stay, not the part that left, and does not give that part back.
#[test]
fn a_change_of_the_master_reaches_the_shape_and_does_not_give_the_part_back() {
    let mut s = block();
    run(&mut s, "shape.group", json!({"ids": [8]}));
    let (freed, stayed) = (value(doc(&s), 8, "FillForegnd"), value(doc(&s), 9, "FillForegnd"));
    for member in [6, 7] {
        run(&mut s, "sheet.set_cell", json!({"master": 1, "id": member, "cell": "FillForegnd", "formula": "RGB(1,2,3)"}));
    }
    let d = doc(&s);
    assert_eq!(value(d, 8, "FillForegnd"), freed, "the part that left has its own cells");
    assert_ne!(value(d, 9, "FillForegnd"), stayed, "the part that stays follows its master");
    let parts = Resolver::new(d).effective_members(&at(d, 7)).unwrap();
    assert_eq!(parts.len(), 1, "the part that left does not come back: {parts:?}");
    assert_eq!(check_session(&s), Ok(()));
}

/// Two faces of a cube leave one after the other. The cube keeps its master and shows none of them again, and Ungroup of it asks as before.
#[test]
fn two_faces_leave_a_cube_and_ungroup_of_it_asks_as_before() {
    let (mut s, cube, [top_face, side]) = cube();
    run(&mut s, "shape.group", json!({"ids": [top_face]}));
    run(&mut s, "shape.group", json!({"ids": [side]}));
    let d = doc(&s);
    assert_eq!((live(d, cube), link(d, cube).0.is_some()), (vec![], true));
    assert!(Resolver::new(d).effective_members(&at(d, cube)).unwrap().is_empty());
    assert_eq!(check_session(&s), Ok(()));
    assert!(refused(&mut s, "shape.ungroup", &json!({"ids": [cube]})).contains("break_master"));
    run(&mut s, "shape.ungroup", json!({"ids": [cube], "break_master": true}));
    assert_no_links(doc(&s), "the cube");
    assert_eq!(check_session(&s), Ok(()));
}

/// The master "Nest": the group 5 holds the group 6, which holds 7 and 8, and 9 beside it. One instance of it stands on the page: the group 10, its members 11 (a group of 12 and 13) and 14.
fn nest() -> Session {
    let part = |id: u32, x: &str| {
        let shape = ShapeBuilder::new(id).cell("PinX", x).cell("PinY", "0.25").cell("Width", "0.2").cell("Height", "0.2");
        outline(shape.cell("LocPinX", "0.1").cell("LocPinY", "0.1").cell("FillPattern", "1").cell("LinePattern", "1"), "Width=0.2", "Height=0.2")
    };
    let framed = |id: u32, pin: &str, width: &str| {
        ShapeBuilder::new(id).group().cell("PinX", pin).cell("PinY", "0.5").cell("Width", width).cell("Height", "0.5")
    };
    let inner = framed(6, "0.5", "0.6").cell("LocPinX", "0.3").cell("LocPinY", "0.25").child(part(7, "0.15")).child(part(8, "0.45"));
    let outer = framed(5, "0.75", "1.5").cell("LocPinX", "0.75").cell("LocPinY", "0.25").child(inner).child(part(9, "1.2"));
    let outer = outline(outer.cell("FillPattern", "1").cell("LinePattern", "1"), "Width=1.5", "Height=0.5");
    let master = MasterBuilder::new().name("Nest").shape(outer);
    let member = |id: u32, of: u32| ShapeBuilder::new(id).master_shape(of).kind(ShapeType::Shape);
    let frame = ShapeBuilder::new(11).master_shape(6).group().child(member(12, 7)).child(member(13, 8));
    let instance =
        ShapeBuilder::new(10).named("Nest", "Nest").master(1).group().cell("PinX", "4").cell("PinY", "5").child(frame).child(member(14, 9));
    session_of(DocBuilder::new().master(1, master).page(1, letter().shape(instance)).build())
}

/// A part of a group inside the instance leaves it the same way and goes beside the whole shape: the marker stands in that group, and the whole shape keeps its master.
#[test]
fn a_part_of_a_group_inside_the_shape_leaves_it_the_same_way() {
    let mut s = nest();
    let made = id_of(&run(&mut s, "shape.group", json!({"ids": [12]})));
    let d = doc(&s);
    assert_eq!((top(d), members(d, made), live(d, 11), live(d, 10)), (vec![10, made], vec![12], vec![13], vec![11, 14]));
    assert_eq!((link(d, 10), link(d, 11), link(d, 12)), ((Some(1), None), (None, Some(6)), (None, None)));
    assert_eq!(Resolver::new(d).effective_members(&at(d, 11)).unwrap().len(), 1);
    assert_eq!(check_session(&s), Ok(()));
    assert!(refused(&mut s, "shape.ungroup", &json!({"ids": [10]})).contains("break_master"));
}

/// Saved in each format and opened again, the links are as they were and the part that left does not come back.
#[test]
fn the_links_that_stay_and_the_part_that_left_are_saved_in_each_format() {
    for name in ["parts.vsdx", "parts.odg", "parts.diacraft"] {
        let (mut s, cube, [top_face, side]) = cube();
        run(&mut s, "shape.group", json!({"ids": [top_face]}));
        run(&mut s, "shape.convert_to_group", json!({"ids": [side]}));
        let dir = Dir::new();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let shapes = &doc(&t).pages.get(0).unwrap().shapes;
        let whole = shapes.iter().find(|shape| shape.master.is_some()).unwrap_or_else(|| panic!("{name}: no shape names the master"));
        let parts: Vec<_> = whole.children.iter().filter(|part| !part.del).collect();
        assert_eq!(parts.len(), 1, "{name}: cube {cube} has the side alone");
        assert!(parts[0].master_shape.is_some(), "{name}: the side keeps its link");
        let other = shapes.iter().find(|shape| shape.master.is_none()).unwrap_or_else(|| panic!("{name}: no new group"));
        assert!(other.children.iter().all(|part| part.master.is_none() && part.master_shape.is_none()), "{name}: the face that left has none");
        assert_eq!(shapes.len(), 2, "{name}");
        assert_eq!(check_session(&t), Ok(()), "{name}");
    }
}
