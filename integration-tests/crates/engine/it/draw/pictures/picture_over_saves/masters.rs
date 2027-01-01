//! **A picture in a group and on a master**, over the saves into one `.vsdx` (`docs/commands/clipboard.md`): a member of a group, a master of the drawing that shapes of its page
//! are made from, a master of a stencil file, a master changed in its window between the saves, and the `.vssx` saved again itself.

use serde_json::{Value, json};

use super::{Change, Desk, FILE, Kind, SAVES, a_box_on_the_page, first_id, for_both_kinds, nothing, own_picture, pictures, words};
use crate::draw::shapes::edit::id_of;
use crate::support::native_common::vsdx_drawing;

/// The file of the stencil.
const STENCIL: &str = "shapes.vssx";

fn a_box_in_the_masters_window(desk: &mut Desk, _: usize) {
    in_the_window(desk, |desk| {
        let page = page_of_the_window(desk);
        desk.drop_box(page, 1.0);
    });
}

fn page_of_the_window(desk: &Desk) -> u32 {
    desk.doc().pages.get(0).unwrap().id
}

/// Moves the picture in the master's window.
fn the_picture_moved_in_the_masters_window(desk: &mut Desk, _: usize) {
    in_the_window(desk, |desk| {
        let list = &desk.doc().pages.get(0).unwrap().shapes;
        let picture = list.iter().find(|shape| own_picture(shape).is_some()).expect("the picture in the window").id;
        desk.run("shape.move", json!({"ids": [picture], "dx": 0.125, "dy": 0.0}));
    });
}

/// Opens the window of the drawing's master `Photo`, does `change` in it and closes it with the update of the master.
fn in_the_window(desk: &mut Desk, change: impl FnOnce(&mut Desk)) {
    desk.run("master.edit", json!({ "master": "Photo" }));
    change(desk);
    desk.run("master.close", json!({ "update": true }));
}

/// A drawing whose master `Photo` holds the picture and stands twice on the page, saved as [`FILE`]. The picture shows three times.
fn with_a_master(case: String, kind: Kind) -> Desk {
    let mut desk = Desk::new(case);
    let picture = desk.put(kind, 1, 3.0);
    desk.run("master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [picture], "name": "Photo"}));
    desk.run("shape.delete", json!({ "ids": [picture] }));
    for x in [2.0, 6.0] {
        desk.run("shape.drop", json!({"master": "Photo", "stencil": "document", "page": 1, "x": x, "y": 6.0}));
    }
    desk.save_as(FILE, &[kind.picture(), kind.picture(), kind.picture()], 1);
    desk
}

/// A `.vssx` in the desk's folder whose one master, `Photo`, holds the picture → the stencil's id in the session, which is open for editing.
fn with_a_stencil(case: String, kind: Kind) -> (Desk, String) {
    let mut desk = Desk::new(case);
    let picture = desk.put(kind, 1, 3.0);
    let stencil = desk.run("stencil.new", json!({ "units": "us" }))["id"].as_str().expect("an id").to_owned();
    desk.run("master.from_shapes", json!({"stencil": stencil, "page": 1, "shapes": [picture], "name": "Photo"}));
    let path = desk.dir.path(STENCIL);
    desk.run("stencil.save_as", json!({"stencil": stencil, "path": path}));
    (desk, stencil)
}

#[test]
fn a_picture_in_a_group_stays_over_four_saves() {
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for (name, moves) in [("no change", false), ("the group moved", true)] {
            let mut desk = Desk::new(format!("{kind:?}, {name}"));
            let (picture, beside) = (desk.put(kind, 1, 3.0), desk.drop_box(1, 3.0));
            let group = id_of(&desk.run("shape.group", json!({"ids": [picture, beside]})));
            desk.save_as(FILE, &[kind.picture()], 1);
            desk.four_saves(&[kind.picture()], 1, |desk, _| {
                if moves {
                    desk.run("shape.move", json!({"ids": [group], "dx": 0.25, "dy": 0.0}));
                }
            });
            found.extend(desk.ended());
        }
        found
    });
}

/// A group with the picture, copied after a save.
#[test]
fn a_picture_in_a_duplicated_group_stays_in_both_groups() {
    for_both_kinds(|kind| {
        let mut desk = Desk::new(format!("{kind:?}"));
        let (picture, beside) = (desk.put(kind, 1, 3.0), desk.drop_box(1, 3.0));
        let group = id_of(&desk.run("shape.group", json!({"ids": [picture, beside]})));
        desk.save_as(FILE, &[kind.picture()], 1);
        let copy = first_id(&desk.run("shape.duplicate", json!({"ids": [group], "dx": 4.0, "dy": 0.0})));
        assert_ne!(copy, group);
        desk.four_saves(&[kind.picture(), kind.picture()], 2, a_box_on_the_page);
        desk.ended()
    });
}

#[test]
fn a_picture_on_a_master_of_the_drawing_stays_over_four_saves() {
    let changes = [
        ("no change", nothing as Change),
        ("a box on the page", a_box_on_the_page),
        ("a box in the master's window", a_box_in_the_masters_window),
        ("the picture moved in the master's window", the_picture_moved_in_the_masters_window),
    ];
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for (name, change) in changes {
            let mut desk = with_a_master(format!("{kind:?}, {name}"), kind);
            desk.four_saves(&[kind.picture(), kind.picture(), kind.picture()], 1, change);
            found.extend(desk.ended());
        }
        found
    });
}

/// A master of a plain box gets the picture in its window after a save.
#[test]
fn a_picture_put_on_a_master_after_a_save_stays_over_four_saves() {
    for_both_kinds(|kind| {
        let mut desk = Desk::new(format!("{kind:?}"));
        let plain = desk.drop_box(1, 3.0);
        desk.run("master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [plain], "name": "Photo"}));
        desk.save_as(FILE, &[], 0);
        in_the_window(&mut desk, |desk| {
            let page = page_of_the_window(desk);
            desk.put(kind, page, 1.0);
        });
        desk.save("with the picture on the master", &[kind.picture()], 1);
        desk.four_saves(&[kind.picture()], 1, a_box_on_the_page);
        desk.ended()
    });
}

/// A shape of a stencil file, dropped on a new drawing and on an opened one.
#[test]
fn a_picture_dropped_from_a_stencil_file_stays_over_four_saves() {
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for of_a_file in [false, true] {
            let (makes, _) = with_a_stencil(String::new(), kind);
            let case = format!("{kind:?}, {}", if of_a_file { "an opened file" } else { "a new drawing" });
            let mut desk = if of_a_file { Desk::of_file(case, &vsdx_drawing()) } else { Desk::new(case) };
            let opened = desk.run("stencil.open", json!({ "path": makes.dir.path(STENCIL) }));
            desk.run("shape.drop", json!({"master": "Photo", "stencil": opened["id"], "page": 1, "x": 3.0, "y": 6.0}));
            // The shape on the page and the master that came with it.
            let want = [kind.picture(), kind.picture()];
            desk.save_as(FILE, &want, 1);
            desk.four_saves(&want, 1, a_box_on_the_page);
            found.extend(desk.ended());
        }
        found
    });
}

/// The stencil file itself, saved again with no change and with one master more each time.
#[test]
fn a_picture_of_a_stencil_file_stays_over_four_saves_of_the_stencil() {
    for_both_kinds(|kind| {
        let mut found = Vec::new();
        for grows in [false, true] {
            let case = format!("{kind:?}, {}", if grows { "a master more" } else { "no change" });
            let (mut desk, stencil) = with_a_stencil(case, kind);
            let plain = desk.drop_box(1, 5.0);
            for number in 1..=SAVES {
                if grows {
                    desk.run("master.from_shapes", json!({"stencil": stencil, "page": 1, "shapes": [plain], "name": format!("Box {number}")}));
                }
                let answer = desk.run("stencil.save", json!({ "stencil": stencil }));
                look_at_the_stencil(&mut desk, &format!("save {number}"), &answer, kind);
            }
            found.extend(desk.ended());
        }
        found
    });
}

/// Notes what is wrong with the stencil file that `answer` tells of: a drawing that gets its master `Photo` is to show the picture, and the file is to hold one picture part and one original.
fn look_at_the_stencil(desk: &mut Desk, said: &str, answer: &Value, kind: Kind) {
    desk.look_at_the_answer(said, answer);
    STENCIL.clone_into(&mut desk.file);
    let (media, originals) = (desk.media().len(), desk.originals().len());
    if (media, originals) != (1, 1) {
        desk.note(said, &format!("the stencil holds {media} picture parts and {originals} originals for one picture"));
    }
    let mut other = Desk::new("a drawing that takes the master");
    let opened = other.run("stencil.open", json!({ "path": desk.dir.path(STENCIL) }));
    other.run("shape.drop", json!({"master": "Photo", "stencil": opened["id"], "page": 1, "x": 3.0, "y": 6.0}));
    let shown = pictures(other.doc());
    if shown != [kind.picture(), kind.picture()] {
        desk.note(said, &format!("the master dropped shows {}", words(&shown)));
    }
}
