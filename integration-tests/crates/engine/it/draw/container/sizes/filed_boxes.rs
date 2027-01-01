//! Containers of a file that says nothing of how they follow their members, as another program's `.vsdx` has them: one that a member stands out of keeps its box whatever is done to its members, until a
//! person sizes it or asks for a fit, and one that holds its members grows as needed (`docs/commands/containers.md`). Lengths are inches.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Owner, Resolver, RowKey, Shape, SheetRef, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::drawings::{all, frame, is_same, opened, same_sizes, sizes, told};
use crate::draw::container::container::members;
use crate::draw::protect::protect::put_ties;
use crate::draw::shapeops::shapeops::{rect, session_with};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::{Dir, status};
use crate::{blank_session, check_session, run, snapshot};

/// The container that a member stands half out of, with a member inside.
const HALF: u32 = 1;
const INSIDE: u32 = 2;
const HALF_OUT: u32 = 3;
/// The container whose member stands wholly outside.
const FAR: u32 = 4;
const OUTSIDE: u32 = 5;
/// An ordinary one.
const ROOMY: u32 = 6;
const HELD: u32 = 7;
/// The plain container of the Automatic Resize tests, with a member inside, and, in the standing-out drawing, a member that stands half out.
const RESIZE_BOX: u32 = 11;
const RESIZE_MEMBER: u32 = 12;
const RESIZE_OUT: u32 = 13;

const FORMATS: [&str; 3] = ["vsdx", "odg", "diacraft"];
const NATIVE: [&str; 2] = ["vsdx", "diacraft"];

/// A rectangle typed a container, with no row of DiaCraft's.
fn container(id: u32, at: (f64, f64, f64, f64)) -> Shape {
    let mut shape = rect(id, at).build();
    Arc::make_mut(&mut shape.sheet)
        .set_cell(&CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value"), Cell::constant(Value::from_text("Container")))
        .unwrap();
    shape
}

/// The drawing, saved as a file of the format `ext` and opened.
fn filed(ext: &str) -> (Session, Dir) {
    let mut made = session_with(vec![
        container(HALF, (1.0, 1.0, 4.0, 3.0)),
        rect(INSIDE, (1.1, 1.5, 2.0, 2.0)).build(),
        rect(HALF_OUT, (3.4, 1.5, 4.4, 2.0)).build(),
        container(FAR, (1.0, 5.0, 3.0, 6.0)),
        rect(OUTSIDE, (4.0, 6.5, 5.0, 7.5)).build(),
        container(ROOMY, (6.0, 1.0, 9.0, 3.0)),
        rect(HELD, (6.5, 1.5, 7.5, 2.0)).build(),
    ]);
    for (holder, held) in [(HALF, vec![INSIDE, HALF_OUT]), (FAR, vec![OUTSIDE]), (ROOMY, vec![HELD])] {
        for member in &held {
            put_ties(&mut made, *member, &BTreeMap::from([(4, vec![holder])]));
        }
        put_ties(&mut made, holder, &BTreeMap::from([(1, held)]));
    }
    let dir = Dir::new();
    let path = dir.path(&format!("filed.{ext}"));
    run(&mut made, "file.save_as", json!({ "path": path }));
    let mut s = opened(&path);
    assert_eq!(members(&mut s, HALF), [INSIDE, HALF_OUT], "{ext}");
    (s, dir)
}

/// The names of the rows DiaCraft writes on a container that the shape `id` holds of its own.
fn own_rows(s: &Session, id: u32) -> Vec<String> {
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap();
    let shape = doc(s).shape(&at).unwrap();
    let rows = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "User").flat_map(|section| section.rows.iter());
    rows.filter_map(|row| row.name.as_deref()).filter(|name| name.starts_with("DiaCraft")).map(str::to_owned).collect()
}

/// The names of every `User` row the shape `id` holds of its own, sorted.
fn own_user_names(s: &Session, id: u32) -> Vec<String> {
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let shape = doc(s).shape(&at).unwrap_or_else(|| panic!("no shape {id}"));
    let mut names: Vec<String> = shape
        .sheet
        .sections
        .iter()
        .filter(|section| section.name.as_str() == "User")
        .flat_map(|section| section.rows.iter())
        .filter_map(|row| row.name.as_deref().map(str::to_owned))
        .collect();
    names.sort();
    names
}

/// The number the `User` row `row` of shape `id` holds, its own or its master's, or `None` where it holds none.
fn user_value(s: &Session, id: u32, row: &str) -> Option<f64> {
    let at = doc(s).find_shape(Owner::Page(1), id)?;
    let res = Resolver::new(doc(s));
    let found = res.resolve(&SheetRef::Shape(at), &CellAddr::in_row("User", None, RowKey::name(row), "Value"))?;
    found.value.cell?.value.as_ref()?.number()
}

fn user_number(s: &Session, id: u32, row: &str) -> f64 {
    user_value(s, id, row).unwrap_or_else(|| panic!("shape {id}: User.{row} holds no number"))
}

/// Puts an Automatic Resize number in the `User` row `row` of the container `shape` when one is given.
fn with_resize(mut shape: Shape, row: &str, value: Option<f64>) -> Shape {
    if let Some(value) = value {
        Arc::make_mut(&mut shape.sheet)
            .set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), Cell::constant(Value::from_text(&format!("{value}"))))
            .unwrap();
    }
    shape
}

/// A plain container and one member inside it, the container holding the Automatic Resize rows given, saved as `ext` and opened.
fn filed_with_resize(ext: &str, reference: Option<f64>, own: Option<f64>) -> (Session, Dir) {
    let holder =
        with_resize(with_resize(container(RESIZE_BOX, (1.0, 1.0, 4.0, 3.0)), "msvSDContainerResize", reference), "DiaCraftContainerResize", own);
    let mut made = session_with(vec![holder, rect(RESIZE_MEMBER, (1.5, 1.5, 2.5, 2.0)).build()]);
    put_ties(&mut made, RESIZE_MEMBER, &BTreeMap::from([(4, vec![RESIZE_BOX])]));
    put_ties(&mut made, RESIZE_BOX, &BTreeMap::from([(1, vec![RESIZE_MEMBER])]));
    let dir = Dir::new();
    let path = dir.path(&format!("resize.{ext}"));
    run(&mut made, "file.save_as", json!({ "path": path }));
    let mut s = opened(&path);
    assert_eq!(members(&mut s, RESIZE_BOX), [RESIZE_MEMBER], "{ext}");
    (s, dir)
}

/// A plain container whose reference row says Always Fit, with a member inside and one that stands half out, saved as `ext` and opened.
fn filed_with_resize_standing_out(ext: &str) -> (Session, Dir) {
    let holder = with_resize(container(RESIZE_BOX, (1.0, 1.0, 4.0, 3.0)), "msvSDContainerResize", Some(2.0));
    let mut made = session_with(vec![holder, rect(RESIZE_MEMBER, (1.1, 1.5, 2.0, 2.0)).build(), rect(RESIZE_OUT, (3.4, 1.5, 4.4, 2.0)).build()]);
    for member in [RESIZE_MEMBER, RESIZE_OUT] {
        put_ties(&mut made, member, &BTreeMap::from([(4, vec![RESIZE_BOX])]));
    }
    put_ties(&mut made, RESIZE_BOX, &BTreeMap::from([(1, vec![RESIZE_MEMBER, RESIZE_OUT])]));
    let dir = Dir::new();
    let path = dir.path(&format!("resize-standing-out.{ext}"));
    run(&mut made, "file.save_as", json!({ "path": path }));
    let mut s = opened(&path);
    assert_eq!(members(&mut s, RESIZE_BOX), [RESIZE_MEMBER, RESIZE_OUT], "{ext}");
    (s, dir)
}

fn size_of(s: &Session, id: u32) -> [f64; 2] {
    frame(doc(s), 1, id).0
}

fn assert_size(what: &str, s: &Session, id: u32, want: [f64; 2]) {
    let got = size_of(s, id);
    assert!(is_same(got, want), "{what}: the container {id} is {got:?}, want {want:?}");
}

/// An open is no edit and writes no row, and a save without one leaves what the file holds: an `.odg` says so itself, and of a VSDX file no part is written again.
#[test]
fn a_file_opened_and_saved_without_an_edit_is_not_edited() {
    for ext in FORMATS {
        let (mut s, dir) = filed(ext);
        assert_eq!(status(&mut s)["dirty"], false, "{ext}");
        assert_eq!(snapshot(&s).undo_steps, 0, "{ext}");
        let said = run(&mut s, "file.save", json!({}));
        match ext {
            "odg" => assert_eq!(said["edited"], false, "{said}"),
            "vsdx" => assert_eq!([&said["parts"]["rewritten"], &said["parts"]["added"], &said["parts"]["removed"]], [0, 0, 0], "{said}"),
            _ => {}
        }
        let mut again = opened(&dir.path(&format!("filed.{ext}")));
        for s in [&mut s, &mut again] {
            for id in [HALF, FAR, ROOMY] {
                assert_eq!(told(s, id)["resize"], "expand", "{ext}: what the menu marks");
                assert_eq!(own_rows(s, id), Vec::<String>::new(), "{ext}: no row is written");
            }
        }
    }
}

/// What may be done to the members of a container that one of them stands out of.
#[test]
fn an_edit_of_a_member_leaves_a_container_that_a_member_stands_out_of() {
    let edits: [(&str, Json); 9] = [
        ("shape.move", json!({"ids": [INSIDE], "dx": 0.01, "dy": 0.0})),
        ("shape.move", json!({"ids": [HALF_OUT], "dx": 0.01, "dy": 0.0})),
        ("shape.move", json!({"ids": [OUTSIDE], "dx": 0.01, "dy": 0.0})),
        ("shape.resize", json!({"id": HALF_OUT, "x": 3.1, "y": 0.45, "width": 1.6, "height": 2.6})),
        ("shape.resize", json!({"id": OUTSIDE, "x": 3.7, "y": 6.5, "width": 1.6, "height": 1.0})),
        ("shape.set_text", json!({"id": INSIDE, "text": "words"})),
        ("shape.delete", json!({"ids": [INSIDE]})),
        ("shape.duplicate", json!({"ids": [INSIDE], "dx": 0.5, "dy": 0.0})),
        ("container.margin", json!({"ids": [HALF], "margin": "wide"})),
    ];
    for ext in FORMATS {
        for (command, params) in &edits {
            let what = format!("{ext}, {command} {params}");
            let (mut s, _dir) = filed(ext);
            let before = snapshot(&s);
            run(&mut s, command, params.clone());
            assert_size(&what, &s, HALF, [3.0, 2.0]);
            assert_size(&what, &s, FAR, [2.0, 1.0]);
            assert_eq!(check_session(&s), Ok(()), "{what}");
            run(&mut s, "edit.undo", json!({}));
            assert!(s.document().cloned() == before.document, "{what}: Undo");
            run(&mut s, "edit.redo", json!({}));
            assert_size(&what, &s, HALF, [3.0, 2.0]);
        }
        let (mut s, _dir) = filed(ext);
        let dropped = drop_shape(&mut s, "rectangle", 2.5, 1.4);
        assert!(members(&mut s, HALF).contains(&dropped), "{ext}: a shape dropped in it joins it");
        assert_size("a drop", &s, HALF, [3.0, 2.0]);
        let other = drop_shape(&mut s, "rectangle", 6.0, 7.0);
        run(&mut s, "container.add_member", json!({"ids": [other], "container": HALF}));
        assert_size("a member added", &s, HALF, [3.0, 2.0]);
        run(&mut s, "container.remove_member", json!({"ids": [other]}));
        assert_size("a member taken out", &s, HALF, [3.0, 2.0]);
    }
}

/// The container beside them holds its member, so it grows for it, and from then on as before.
#[test]
fn an_ordinary_container_beside_them_grows() {
    for ext in FORMATS {
        let (mut s, _dir) = filed(ext);
        // The member's right side goes to 9.3, and the margin is 0.25.
        run(&mut s, "shape.move", json!({"ids": [HELD], "dx": 1.8, "dy": 0.0}));
        assert_size(ext, &s, ROOMY, [3.55, 2.0]);
        // Its right side goes to 9.4.
        run(&mut s, "shape.resize", json!({"id": HELD, "x": 8.2, "y": 1.5, "width": 1.2, "height": 0.5}));
        assert_size(ext, &s, ROOMY, [3.65, 2.0]);
    }
}

/// A move of everything leaves every container as large as it is, and the file saved after it too.
#[test]
fn a_move_of_all_keeps_every_size() {
    for ext in FORMATS {
        let (mut s, dir) = filed(ext);
        let (ids, was) = (all(doc(&s), 1), sizes(&s, 1));
        run(&mut s, "shape.move", json!({"ids": ids, "dx": 0.01, "dy": 0.0}));
        same_sizes(ext, &sizes(&s, 1), &was);
        for to in ["vsdx", "odg", "diacraft", "drawio"] {
            let path = dir.path(&format!("moved.{to}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let again = opened(&path);
            if to != "drawio" {
                same_sizes(&format!("{ext} as {to}"), &sizes(&again, 1), &was);
            }
            for id in [HALF, FAR, ROOMY] {
                assert_eq!(own_rows(&s, id), Vec::<String>::new(), "{ext} as {to}: a move writes no setting");
            }
        }
    }
}

/// A person's own size, Fit to Contents and a choice in the Automatic Resize menu change the box.
#[test]
fn a_person_sizes_the_container_or_asks_for_a_fit() {
    for ext in FORMATS {
        let (mut s, _dir) = filed(ext);
        run(&mut s, "container.fit", json!({"ids": [HALF]}));
        assert_size("Fit to Contents", &s, HALF, [3.8, 1.0]);
        run(&mut s, "shape.move", json!({"ids": [HALF_OUT], "dx": 0.1, "dy": 0.0}));
        assert_size("it holds its members, and grows for one", &s, HALF, [3.9, 1.0]);

        let (mut s, _dir) = filed(ext);
        run(&mut s, "container.auto_resize", json!({"ids": [HALF], "mode": "expand"}));
        // From 0.85, a margin left of the member inside, to 4.65.
        assert_size("Expand as Needed chosen", &s, HALF, [3.8, 2.0]);
        assert_eq!(own_rows(&s, HALF), ["DiaCraftContainerResize"], "{ext}");

        let (mut s, _dir) = filed(ext);
        run(&mut s, "shape.resize", json!({"id": HALF, "x": 0.5, "y": 1.0, "width": 4.5, "height": 2.0}));
        assert_size("sized round its members", &s, HALF, [4.5, 2.0]);
        run(&mut s, "shape.move", json!({"ids": [HALF_OUT], "dx": 0.5, "dy": 0.0}));
        assert_size("it holds them, and grows for one", &s, HALF, [4.65, 2.0]);

        let (mut s, _dir) = filed(ext);
        run(&mut s, "shape.resize", json!({"id": HALF, "x": 1.0, "y": 1.0, "width": 3.2, "height": 2.0}));
        run(&mut s, "shape.move", json!({"ids": [INSIDE], "dx": 0.01, "dy": 0.0}));
        assert_size("a member stands out of the size a person gave it", &s, HALF, [3.2, 2.0]);
    }
}

/// A member that stood outside and is moved into the box is a member as any other from then on.
#[test]
fn a_member_moved_into_the_box_is_an_ordinary_one() {
    for ext in FORMATS {
        let (mut s, _dir) = filed(ext);
        run(&mut s, "shape.move", json!({"ids": [HALF_OUT], "dx": -1.0, "dy": 0.0}));
        assert_size("moved in", &s, HALF, [3.0, 2.0]);
        assert_eq!(members(&mut s, HALF), [INSIDE, HALF_OUT], "{ext}");
        // The one inside is nearer to the left side than the margin, and the one moved is to end at 3.9.
        run(&mut s, "shape.move", json!({"ids": [HALF_OUT], "dx": 0.5, "dy": 0.0}));
        assert_size("moved on", &s, HALF, [3.3, 2.0]);
    }
}

/// A plain container of a file whose only Automatic Resize row is the reference's `User.msvSDContainerResize` 0 leaves its box as a member moves past its side.
#[test]
fn a_reference_resize_zero_leaves_the_box_as_a_member_moves_past_its_side() {
    for ext in NATIVE {
        let (mut s, _dir) = filed_with_resize(ext, Some(0.0), None);
        assert_eq!(told(&mut s, RESIZE_BOX)["resize"], "none", "{ext}: the menu word");
        run(&mut s, "shape.move", json!({"ids": [RESIZE_MEMBER], "dx": 1.9, "dy": 0.0}));
        assert_eq!(members(&mut s, RESIZE_BOX), [RESIZE_MEMBER], "{ext}: it is still a member");
        assert_size("none leaves the box as a member moves past its side", &s, RESIZE_BOX, [3.0, 2.0]);
    }
}

/// A plain container of a file whose only Automatic Resize row is the reference's `User.msvSDContainerResize` 2 fits its box smaller as a member moves inward.
#[test]
fn a_reference_resize_two_fits_the_box_smaller_as_a_member_moves_inward() {
    for ext in NATIVE {
        let (mut s, _dir) = filed_with_resize(ext, Some(2.0), None);
        assert_eq!(told(&mut s, RESIZE_BOX)["resize"], "fit", "{ext}: the menu word");
        run(&mut s, "shape.move", json!({"ids": [RESIZE_MEMBER], "dx": 0.2, "dy": 0.0}));
        assert_size("fit sizes the box round its member as it moves inward", &s, RESIZE_BOX, [1.5, 1.0]);
    }
}

/// A plain container of a file whose only Automatic Resize row is the reference's `User.msvSDContainerResize` 1 grows for a member past its side and does not shrink.
#[test]
fn a_reference_resize_one_grows_for_a_member_past_its_side_and_does_not_shrink() {
    for ext in NATIVE {
        let (mut s, _dir) = filed_with_resize(ext, Some(1.0), None);
        assert_eq!(told(&mut s, RESIZE_BOX)["resize"], "expand", "{ext}: the menu word");
        run(&mut s, "shape.move", json!({"ids": [RESIZE_MEMBER], "dx": 1.9, "dy": 0.0}));
        assert_size("expand grows for a member past its side", &s, RESIZE_BOX, [3.65, 2.0]);
        run(&mut s, "shape.move", json!({"ids": [RESIZE_MEMBER], "dx": -1.9, "dy": 0.0}));
        assert_size("expand does not shrink", &s, RESIZE_BOX, [3.65, 2.0]);
    }
}

/// A plain container of a file that holds both Automatic Resize rows, and they differ, follows the reference's row.
#[test]
fn a_plain_container_prefers_the_reference_row_to_diacrafts() {
    for ext in NATIVE {
        let (mut s, _dir) = filed_with_resize(ext, Some(0.0), Some(2.0));
        assert_eq!(told(&mut s, RESIZE_BOX)["resize"], "none", "{ext}: the reference's none wins over DiaCraft's fit");
        run(&mut s, "shape.move", json!({"ids": [RESIZE_MEMBER], "dx": 0.2, "dy": 0.0}));
        assert_size("the reference's none leaves the box", &s, RESIZE_BOX, [3.0, 2.0]);

        let (mut s, _dir) = filed_with_resize(ext, Some(2.0), Some(1.0));
        assert_eq!(told(&mut s, RESIZE_BOX)["resize"], "fit", "{ext}: the reference's fit wins over DiaCraft's expand");
        run(&mut s, "shape.move", json!({"ids": [RESIZE_MEMBER], "dx": 0.2, "dy": 0.0}));
        assert_size("the reference's fit shrinks the box", &s, RESIZE_BOX, [1.5, 1.0]);
    }
}

/// Automatic Resize writes DiaCraft's row and the reference's in step, in one undo step, and a saved file keeps the word.
#[test]
fn automatic_resize_writes_both_rows_in_one_step_and_keeps_its_word_in_a_saved_file() {
    for ext in NATIVE {
        for (mode, word, number) in [("none", "none", 0.0), ("expand", "expand", 1.0), ("fit", "fit", 2.0)] {
            let what = format!("{ext} {mode}");
            let (mut s, dir) = filed_with_resize(ext, None, None);
            let before = snapshot(&s);
            run(&mut s, "container.auto_resize", json!({"ids": [RESIZE_BOX], "mode": mode}));
            for row in ["DiaCraftContainerResize", "msvSDContainerResize"] {
                assert_eq!(user_number(&s, RESIZE_BOX, row), number, "{what}: User.{row}");
            }
            assert_eq!(
                own_user_names(&s, RESIZE_BOX),
                ["DiaCraftContainerResize", "msvSDContainerResize", "msvStructureType"],
                "{what}: both rows are written"
            );
            assert_eq!(told(&mut s, RESIZE_BOX)["resize"], word, "{what}: the menu word");
            assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "{what}: one undo step writes both rows");
            run(&mut s, "edit.undo", json!({}));
            assert!(s.document().cloned() == before.document, "{what}: Undo takes both rows back");
            assert_eq!(user_value(&s, RESIZE_BOX, "DiaCraftContainerResize"), None, "{what}: DiaCraft's row is undone");
            assert_eq!(user_value(&s, RESIZE_BOX, "msvSDContainerResize"), None, "{what}: the reference's row is undone");
            run(&mut s, "edit.redo", json!({}));
            let path = dir.path(&format!("auto-{mode}.{ext}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut again = opened(&path);
            assert_eq!(told(&mut again, RESIZE_BOX)["resize"], word, "{what}: saved and opened again");
        }
    }
}

/// Setting the reference's `User.msvSDContainerResize` row to 2 changes the Automatic Resize word of the menu.
#[test]
fn setting_the_reference_resize_row_changes_the_menu_word() {
    for ext in NATIVE {
        let (mut s, _dir) = filed_with_resize(ext, Some(1.0), None);
        assert_eq!(told(&mut s, RESIZE_BOX)["resize"], "expand", "{ext}: before");
        run(&mut s, "sheet.set_cell", json!({"id": RESIZE_BOX, "page": 1, "cell": "User.msvSDContainerResize.Value", "formula": "2"}));
        assert_eq!(told(&mut s, RESIZE_BOX)["resize"], "fit", "{ext}: the word follows the reference row");
    }
}

/// A container whose reference row says Always Fit, with a member standing out of its box, keeps its box on an edit of another member until Fit to Contents sizes it.
#[test]
fn a_container_whose_reference_row_says_fit_keeps_its_box_while_a_member_stands_out_until_a_fit() {
    for ext in NATIVE {
        let (mut s, _dir) = filed_with_resize_standing_out(ext);
        assert_eq!(told(&mut s, RESIZE_BOX)["resize"], "fit", "{ext}: the menu word");
        run(&mut s, "shape.move", json!({"ids": [RESIZE_MEMBER], "dx": 0.05, "dy": 0.0}));
        assert_size("an edit of another member leaves the box", &s, RESIZE_BOX, [3.0, 2.0]);
        run(&mut s, "container.fit", json!({"ids": [RESIZE_BOX]}));
        // The moved member begins at 1.15, the one that stands out ends at 4.4, and the margin is 0.25 on each side.
        assert_size("Fit to Contents sizes it", &s, RESIZE_BOX, [3.75, 1.0]);
    }
}

/// Opening and saving a file whose container holds only the reference's Automatic Resize row adds no row.
#[test]
fn a_file_with_only_the_reference_resize_row_saves_without_adding_a_row() {
    for ext in NATIVE {
        let (mut s, dir) = filed_with_resize(ext, Some(2.0), None);
        let before = own_user_names(&s, RESIZE_BOX);
        assert_eq!(before, ["msvSDContainerResize", "msvStructureType"], "{ext}: the open adds no row");
        assert_eq!(status(&mut s)["dirty"], false, "{ext}");
        assert_eq!(snapshot(&s).undo_steps, 0, "{ext}: opening is no edit");
        let said = run(&mut s, "file.save", json!({}));
        if ext == "vsdx" {
            assert_eq!([&said["parts"]["rewritten"], &said["parts"]["added"], &said["parts"]["removed"]], [0, 0, 0], "{said}");
        }
        let mut again = opened(&dir.path(&format!("resize.{ext}")));
        for s in [&mut s, &mut again] {
            assert_eq!(own_user_names(s, RESIZE_BOX), before, "{ext}: a save adds no row");
            assert_eq!(user_value(s, RESIZE_BOX, "msvSDContainerResize"), Some(2.0), "{ext}: the reference row stays");
        }
    }
}

/// A pool of a file is a frame, not a plain container: its reference `User.msvSDContainerResize` row, which says Always Fit, is not read, and it keeps its No
/// Automatic Resize.
#[test]
fn a_pool_of_a_file_does_not_read_the_reference_resize_row() {
    for ext in NATIVE {
        let mut made = blank_session();
        run(&mut made, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0}));
        let frame = u32::try_from(run(&mut made, "swimlane.info", json!({}))["structures"][0]["frame"].as_u64().unwrap()).unwrap();
        let dir = Dir::new();
        let path = dir.path(&format!("pool.{ext}"));
        run(&mut made, "file.save_as", json!({"path": path}));
        let mut s = opened(&path);
        assert_eq!(told(&mut s, frame)["resize"], "none", "{ext}: a pool is a frame and reads no reference row");
        assert_eq!(user_value(&s, frame, "msvSDContainerResize"), Some(2.0), "{ext}: the master holds the row, which is not read");
    }
}
