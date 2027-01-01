//! **A master of a drawing opened from an `.odg` is changed, and the save says nothing of it.** The save writes the outline of each shape that stands for the changed shape again from the cells, so the
//! element that the drawing held before is not asked of the file.
//!
//! Each drawing is composed from the format's own specification and saved as an `.odg`. That file is opened, a master of it is changed, and it is saved into itself or as a new one: the check of the
//! save finds nothing, and the file read again is the drawing. Then another shape is moved and the same session saves once more.

use std::sync::Arc;

use diacraft_doc::{Document, Passthrough};
use serde_json::{Value, json};

use super::odg_from_vsdx::Trip;
use super::odg_master_zero::{drawing, frame, instance, made, outline, square};
use crate::run;
use crate::support::odg_build::{Dir, open_bytes_in, read_back};

/// Two sides of a box, which is an outline that is not closed.
fn left_open() -> String {
    outline(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)])
}

/// Two shapes that stand for the shape of master `master`, whose outline is `outline`.
fn pair(master: u32, outline: &str) -> Trip {
    let shapes = [instance(1, "Shape", master, 2.0, ""), instance(2, "Shape", master, 5.0, "")].concat();
    Trip::of(&drawing(&[(master, made(5, "Shape", &frame(1.0, 1.0), outline))], &shapes))
}

/// A group that stands for the group of master `master`, whose member 6 is a box, and a box beside it.
fn group(master: u32) -> Trip {
    let member = made(6, "Shape", &frame(1.0, 1.0), &square());
    let held = made(5, "Group", &frame(2.0, 2.0), &format!("<Shapes>{member}</Shapes>"));
    let other = made(8, "Shape", &frame(1.0, 1.0), &square());
    let shapes = [
        instance(9, "Group", master, 3.0, r#"<Shapes><Shape ID="1" Type="Shape" MasterShape="6"/></Shapes>"#),
        instance(2, "Shape", master + 1, 6.0, ""),
    ]
    .concat();
    Trip::of(&drawing(&[(master, held), (master + 1, other)], &shapes))
}

/// The file of `trip` opened, `command` run, and saved into itself or as a new file. The check finds nothing and the file read again is the drawing, and so after a move of shape 2 and another save.
#[track_caller]
fn saved_with_nothing_to_say(trip: &Trip, command: &str, params: &Value, new_file: bool) {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "c.odg", &trip.bytes());
    run(&mut s, command, params.clone());
    let to = if new_file { "d.odg" } else { "c.odg" };
    let said = if new_file { run(&mut s, "file.save_as", json!({ "path": dir.path(to) })) } else { run(&mut s, "file.save", json!({})) };
    let of = format!("{command} {params}, a new file: {new_file}");
    assert_eq!(said["checked"]["classes"], json!([]), "{of}");
    assert_the_same(s.document().unwrap(), &read_back(&dir.read(to)).0, &of);
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(&mut s, "shape.move", json!({ "page": page, "ids": [2], "dx": 0.5, "dy": 0.25 }));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{of}, then a move");
    assert_the_same(s.document().unwrap(), &read_back(&dir.read(to)).0, &of);
}

/// The file holds the drawing `drawing`, as the comparison of an `.odg` made from it says.
#[track_caller]
fn assert_the_same(drawing: &Document, file: &Document, of: &str) {
    assert_eq!(diacraft_engine::check::explain_odg(drawing, file), Vec::<String>::new(), "{of}");
}

/// A cell of the outline of a master's shape, the size of the shape and the name of the master, each in master 0 and in master 1, of a box and of an outline that is not closed.
#[test]
fn a_change_of_a_master_is_saved_with_nothing_to_say() {
    let open = left_open();
    for (master, shape) in [(0, &square()), (1, &square()), (0, &open), (1, &open)] {
        let trip = pair(master, shape);
        for new_file in [false, true] {
            let cell = |cell: &str, formula: &str| json!({ "master": master, "id": 5, "cell": cell, "formula": formula });
            saved_with_nothing_to_say(&trip, "sheet.set_cell", &cell("Geometry1.X2", "Width*0.75"), new_file);
            saved_with_nothing_to_say(&trip, "sheet.set_cell", &cell("Width", "2 in"), new_file);
            saved_with_nothing_to_say(&trip, "master.rename", &json!({ "master": master, "name": "Renamed" }), new_file);
        }
    }
}

/// The outline of a member of a master's group is changed: the member of the group that stands for it has the new one.
#[test]
fn a_change_of_a_member_of_a_masters_group_is_saved_with_nothing_to_say() {
    for master in [0, 1] {
        let trip = group(master);
        let change = json!({ "master": master, "id": 6, "cell": "Geometry1.X2", "formula": "Width*0.75" });
        for new_file in [false, true] {
            saved_with_nothing_to_say(&trip, "sheet.set_cell", &change, new_file);
        }
    }
}

/// Only the path of the outline is not asked of the file: the element of a shape whose master changed, lost beside it, is still told.
#[test]
fn a_loss_beside_the_path_of_such_a_shape_is_still_told() {
    let trip = pair(1, &square());
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "c.odg", &trip.bytes());
    run(&mut s, "sheet.set_cell", json!({ "master": 1, "id": 5, "cell": "Geometry1.X2", "formula": "Width*0.75" }));
    let plant = |file: &mut Document| {
        let page = Arc::make_mut(file.pages.get_mut(0).unwrap());
        Arc::make_mut(page.shapes.get_mut(0).unwrap()).ext.make_mut().odf.kept.kept = Passthrough::new();
    };
    let said = diacraft_engine::check::seams::with_tamper(plant, || run(&mut s, "file.save", json!({})));
    assert_eq!(said["checked"]["classes"], json!([{ "class": "geometry", "count": 1, "words": "1 shape differs in position, size or outline" }]));
}
