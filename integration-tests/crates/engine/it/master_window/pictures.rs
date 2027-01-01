//! Another picture for a master's shape, saved into the `.vsdx` or `.vssx` that the master stands in: every shape that shows the master's picture shows the new one, and the old picture
//! stays in the file exactly as long as a shape shows it.

use diacraft_doc::Document;
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::relayout::orgchart_files::{media_of, saved_clean, sorted};
use crate::draw::shapes::edit::{doc, id_of};
use crate::io::across::across::png as shade;
use crate::stencil::store::stencil_open::{Dir, open};
use crate::{blank_session, run};

/// A picture file of one grey, `grey`, in `dir` → its path and its bytes.
fn picture_file(dir: &Dir, grey: u8) -> (String, Vec<u8>) {
    let bytes = shade(grey);
    (dir.write(&format!("grey-{grey}.png"), &bytes), bytes)
}

/// Inserts the picture at `path` at (`x`, 8) → its `ID`.
fn inserted(s: &mut Session, path: &str, x: f64) -> u32 {
    id_of(&run(s, "insert.picture", json!({"path": path, "x": x, "y": 8.0, "width": 1.0, "height": 1.0})))
}

fn opened(path: &str) -> Session {
    let mut s = blank_session();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The `ID`s of the top shapes of the first page of the active document, which in a master window is the master's page.
fn shapes_of_window(s: &Session) -> Vec<u32> {
    doc(s).pages.get(0).expect("a page").shapes.iter().map(|shape| shape.id).collect()
}

/// Opens the master `params` name, takes every shape of its window out, puts in the picture at `path` and closes the window with an update.
fn another_picture_in_the_window(s: &mut Session, params: Value, path: &str) {
    run(s, "master.edit", params);
    let held = shapes_of_window(s);
    if !held.is_empty() {
        run(s, "shape.delete", json!({ "ids": held }));
    }
    inserted(s, path, 1.0);
    run(s, "master.close", json!({ "update": true }));
}

/// The bytes of the picture that the shape `id` of `page` shows: its own, or its master's when it holds none.
fn shown(d: &Document, page: u32, id: u32) -> Option<Vec<u8>> {
    let shape = d.page(page)?.shapes.iter().find(|shape| shape.id == id)?;
    let foreign = match &shape.foreign {
        Some(own) => own.clone(),
        None => d.master(shape.master?)?.shapes.iter().next()?.foreign.clone()?,
    };
    Some(foreign.picture.as_ref()?.bytes.to_vec())
}

#[test]
fn another_picture_for_a_drawings_master_is_shown_by_every_instance_and_the_old_one_leaves_with_the_last_shape_that_shows_it() {
    let dir = Dir::new();
    let (first, second) = (picture_file(&dir, 40), picture_file(&dir, 90));
    let path = dir.path("masters.vsdx");
    let mut s = blank_session();
    let original = inserted(&mut s, &first.0, 2.0);
    run(&mut s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [original], "name": "Disc"}));
    let behind = id_of(&run(&mut s, "page.add", json!({"background": true, "name": "Behind"})));
    let dropped = |s: &mut Session, page: u32, x: f64| {
        id_of(&run(s, "shape.drop", json!({"master": "Disc", "stencil": "document", "page": page, "x": x, "y": 6.0})))
    };
    let near = [dropped(&mut s, 1, 3.0), dropped(&mut s, 1, 5.0)];
    let far = dropped(&mut s, behind, 3.0);
    run(&mut s, "file.save_as", json!({ "path": path }));

    let mut back = opened(&path);
    another_picture_in_the_window(&mut back, json!({"master": "Disc"}), &second.0);
    saved_clean(&mut back);
    let again = opened(&path);
    for (page, id) in [(1, near[0]), (1, near[1]), (behind, far)] {
        assert_eq!(shown(doc(&again), page, id), Some(second.1.clone()), "shape {id} of page {page} shows the master's new picture");
    }
    assert_eq!(shown(doc(&again), 1, original), Some(first.1.clone()), "the shape with a picture of its own keeps it");
    let mut held = media_of(&path);
    held.dedup();
    assert_eq!(held, sorted(vec![first.1.clone(), second.1.clone()]));

    // With that shape deleted no master and no page shows the first picture.
    let mut last = opened(&path);
    run(&mut last, "shape.delete", json!({ "ids": [original] }));
    saved_clean(&mut last);
    let mut held = media_of(&path);
    held.dedup();
    assert_eq!(held, [second.1]);
}

#[test]
fn another_picture_on_a_position_of_a_drawings_master_is_written_and_the_old_one_leaves() {
    let dir = Dir::new();
    let (first, second) = (picture_file(&dir, 40), picture_file(&dir, 90));
    let path = dir.path("positions.vsdx");
    let mut s = blank_session();
    let card = id_of(&run(&mut s, "shape.drop", json!({"master": "orgchart.manager", "page": 1, "x": 2.0, "y": 8.0})));
    run(&mut s, "orgchart.picture_set", json!({"id": card, "path": first.0}));
    run(&mut s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [card], "name": "Boss"}));
    run(&mut s, "shape.drop", json!({"master": "Boss", "stencil": "document", "page": 1, "x": 5.0, "y": 4.0}));
    run(&mut s, "shape.delete", json!({ "ids": [card] }));
    run(&mut s, "file.save_as", json!({ "path": path }));

    let mut back = opened(&path);
    run(&mut back, "master.edit", json!({"master": "Boss"}));
    let in_window = shapes_of_window(&back);
    assert_eq!(in_window.len(), 1, "the master is one position");
    run(&mut back, "orgchart.picture_set", json!({"id": in_window[0], "path": second.0}));
    run(&mut back, "master.close", json!({ "update": true }));
    saved_clean(&mut back);
    assert_eq!(media_of(&path), [second.1]);
}

#[test]
fn a_master_of_a_stencil_file_gets_another_picture_and_a_master_without_one_gets_one_and_a_save_writes_both() {
    let dir = Dir::new();
    let (first, second, third) = (picture_file(&dir, 40), picture_file(&dir, 90), picture_file(&dir, 160));
    let path = dir.path("shapes.vssx");
    let mut s = blank_session();
    let plain = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})));
    let picture = inserted(&mut s, &first.0, 4.0);
    let made = run(&mut s, "stencil.new", json!({"units": "us"}))["id"].as_str().expect("an id").to_owned();
    run(&mut s, "master.from_shapes", json!({"stencil": made, "page": 1, "shapes": [plain], "name": "Box"}));
    run(&mut s, "master.from_shapes", json!({"stencil": made, "page": 1, "shapes": [picture], "name": "Photo"}));
    run(&mut s, "stencil.save_as", json!({"stencil": made, "path": path}));
    assert_eq!(media_of(&path), std::slice::from_ref(&first.1));

    // The file, opened for editing: another picture for the master that has one.
    let mut editing = blank_session();
    let id = open(&mut editing, &path)["id"].as_str().expect("an id").to_owned();
    run(&mut editing, "stencil.edit", json!({ "stencil": id }));
    another_picture_in_the_window(&mut editing, json!({"stencil": id, "master": "Photo"}), &second.0);
    run(&mut editing, "stencil.save", json!({ "stencil": id }));
    assert_eq!(media_of(&path), std::slice::from_ref(&second.1));

    // And a picture for the master that had none, with no reopening.
    run(&mut editing, "master.edit", json!({"stencil": id, "master": "Box"}));
    inserted(&mut editing, &third.0, 1.0);
    run(&mut editing, "master.close", json!({ "update": true }));
    run(&mut editing, "stencil.save", json!({ "stencil": id }));
    assert_eq!(media_of(&path), sorted(vec![second.1.clone(), third.1.clone()]));

    // What a person gets from the saved file: the dropped master shows the new picture.
    let mut drawing = blank_session();
    let id = open(&mut drawing, &path)["id"].as_str().expect("an id").to_owned();
    let dropped = id_of(&run(&mut drawing, "shape.drop", json!({"master": "Photo", "stencil": id, "page": 1, "x": 3.0, "y": 3.0})));
    assert_eq!(shown(doc(&drawing), 1, dropped), Some(second.1));
}
