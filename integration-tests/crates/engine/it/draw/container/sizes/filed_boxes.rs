//! Containers of a file that says nothing of how they follow their members, as another program's `.vsdx` has them: one that a member stands out of keeps its box whatever is done to its members, until a
//! person sizes it or asks for a fit, and one that holds its members grows as needed (`docs/commands/containers.md`). Lengths are inches.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Owner, RowKey, Shape, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::drawings::{all, frame, is_same, opened, same_sizes, sizes, told};
use crate::draw::container::container::members;
use crate::draw::protect::protect::put_ties;
use crate::draw::shapeops::shapeops::{rect, session_with};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::{Dir, status};
use crate::{check_session, run, snapshot};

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

const FORMATS: [&str; 3] = ["vsdx", "odg", "diacraft"];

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
