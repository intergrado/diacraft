//! The shape numbers of the masters in a saved `.vsdx` or `.vssx`, for each way a master is made: from page shapes, drawn in its own
//! window, taken from a shipped stencil. The program that opens the file leaves out, with no message, an instance of a master whose shapes are numbered from 1.

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use diacraft_engine::stencil::{Units, ensure_master_in, stencils};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_vsdx::{Limits, read};
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of, num};
use crate::sheetview::sheet_cross_pages::session_of;
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, run};

/// The drawing the bytes read as, every master shape of it numbered 5 or more and every `MasterShape` naming a shape of its master.
fn numbered_from_5(bytes: &[u8], what: &str) -> Document {
    let (saved, _) = read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("{what}: {e}"));
    for master in saved.masters.iter() {
        for (shape, _) in master.shapes.walk() {
            assert!(shape.id >= 5, "{what}: the master {:?} has a shape numbered {}", master.name, shape.id);
        }
    }
    for page in saved.pages.iter() {
        for top in page.shapes.iter() {
            let Some(master) = top.master.and_then(|id| saved.master(id)) else { continue };
            for (member, _) in top.children.walk() {
                let Some(stands_for) = member.master_shape.filter(|_| member.master.is_none()) else { continue };
                assert!(master.shapes.walk().any(|(s, _)| s.id == stands_for), "{what}: {stands_for} is no shape of the master {:?}", master.name);
            }
        }
    }
    saved
}

fn file(path: &str) -> Vec<u8> {
    std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Saves as `path` and holds the file to the numbers, and the save's own check to having found nothing lost.
fn save_as(s: &mut Session, path: &str) -> Document {
    let saved = run(s, "file.save_as", json!({"path": path}));
    assert_eq!((&saved["checked"]["done"], &saved["checked"]["classes"]), (&json!(true), &json!([])), "{path}: {saved}");
    numbered_from_5(&file(path), path)
}

/// The member of the group `top` of page 1 at place `at`.
fn member(d: &Document, top: u32, at: usize) -> u32 {
    let at_top = d.find_shape(Owner::Page(1), top).unwrap();
    d.shape(&at_top).unwrap().children.iter().nth(at).unwrap().id
}

fn set(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": cell, "formula": formula}));
}

/// A group of two members, the second twice as wide as the first by `Sheet.<id>!`, made into a master and dropped. The saved file numbers the master from 5, the
/// instance's members still stand for the master's, and after a new open the second member still follows the first, on that instance and on one dropped from the file's
/// master.
#[test]
fn a_master_made_of_a_group_is_saved_numbered_from_5_and_its_instances_keep_their_members() {
    let one = ShapeBuilder::new(2).cell("Width", "1").cell("Height", "1").cell("PinX", "0.5").cell("PinY", "0.5");
    let two = ShapeBuilder::new(3).formula("Width", "Sheet.2!Width*2", "2").cell("Height", "1").cell("PinX", "1").cell("PinY", "0.5");
    let group = ShapeBuilder::new(1).group().cell("Width", "2").cell("Height", "1").cell("PinX", "3").cell("PinY", "5");
    let mut s = session_of(DocBuilder::new().page(1, PageBuilder::new().shape(group.child(one).child(two))).build());
    run(&mut s, "master.from_shapes", json!({"page": 1, "shapes": [1], "name": "Pair"}));
    let dropped = id_of(&run(&mut s, "shape.drop", json!({"page": 1, "stencil": "document", "master": "Pair", "x": 7.0, "y": 5.0})));
    assert_eq!(num(doc(&s), member(doc(&s), dropped, 1), "Width"), 2.0, "before the save");

    let dir = Dir::new();
    let path = dir.path("group.vsdx");
    let saved = save_as(&mut s, &path);
    assert_eq!(saved.masters.len(), 1, "one master");
    let ids: Vec<u32> = saved.masters.iter().next().unwrap().shapes.walk().map(|(shape, _)| shape.id).collect();
    assert_eq!(ids, [5, 6, 7]);

    // A second save, then one after an edit: the drawing in the session still numbers its master as it made it.
    run(&mut s, "file.save", json!({}));
    numbered_from_5(&file(&path), "saved again");
    run(&mut s, "shape.drop", json!({"page": 1, "stencil": "document", "master": "Pair", "x": 3.0, "y": 2.0}));
    run(&mut s, "file.save", json!({}));
    numbered_from_5(&file(&path), "saved after a drop");

    let mut again = blank_session();
    run(&mut again, "file.open", json!({"path": path}));
    let fresh = id_of(&run(&mut again, "shape.drop", json!({"page": 1, "stencil": "document", "master": "Pair", "x": 7.0, "y": 2.0})));
    for top in [dropped, fresh] {
        let (first, second) = (member(doc(&again), top, 0), member(doc(&again), top, 1));
        assert_eq!(num(doc(&again), second, "Width"), 2.0, "instance {top}");
        set(&mut again, first, "Width", "3");
        assert_eq!(num(doc(&again), second, "Width"), 6.0, "instance {top}: the second member still reads the first");
    }
}

/// A new master drawn in its own window: the window numbers the shape 1, and the saved file numbers it from 5.
#[test]
fn a_shape_drawn_in_a_new_masters_window_is_saved_numbered_from_5() {
    let mut s = blank_session();
    run(&mut s, "master.new", json!({"name": "Drawn"}));
    run(&mut s, "master.edit", json!({"master": "Drawn"}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[0.1, 0.1], [0.9, 0.9]]}));
    run(&mut s, "master.close", json!({"update": true}));
    run(&mut s, "shape.drop", json!({"page": 1, "stencil": "document", "master": "Drawn", "x": 5.0, "y": 8.5}));
    let dir = Dir::new();
    let saved = save_as(&mut s, &dir.path("drawn.vsdx"));
    assert_eq!(saved.masters.iter().map(|m| m.shapes.len()).collect::<Vec<_>>(), [1]);
}

/// A stencil of one's own, saved: a master made of a page shape and a master made of a group. The program that opens the stencil calls a master numbered from 1 empty.
#[test]
fn a_saved_stencil_numbers_its_masters_from_5() {
    let one = ShapeBuilder::new(2).cell("Width", "1").cell("Height", "1").cell("PinX", "0.5").cell("PinY", "0.5");
    let group = ShapeBuilder::new(1).group().cell("Width", "1").cell("Height", "1").cell("PinX", "3").cell("PinY", "5");
    let plain = ShapeBuilder::new(4).cell("Width", "2").cell("Height", "1").cell("PinX", "6").cell("PinY", "5");
    let mut s = session_of(DocBuilder::new().page(1, PageBuilder::new().shape(group.child(one)).shape(plain)).build());
    let stencil = run(&mut s, "stencil.new", json!({"units": "us"}))["id"].as_str().unwrap().to_owned();
    run(&mut s, "master.from_shapes", json!({"page": 1, "shapes": [4], "name": "Plain", "stencil": stencil}));
    run(&mut s, "master.from_shapes", json!({"page": 1, "shapes": [1], "name": "Group", "stencil": stencil}));
    let dir = Dir::new();
    let path = dir.path("own.vssx");
    run(&mut s, "stencil.save_as", json!({"stencil": stencil, "path": path}));
    let saved = numbered_from_5(&file(&path), "the stencil");
    assert_eq!(saved.masters.len(), 2);
    run(&mut s, "stencil.save", json!({"stencil": stencil}));
    numbered_from_5(&file(&path), "the stencil saved again");
}

/// Every master of one quarter of the built-in stencils, a drawing for each stencil. (A quarter, so that no test runs long.)
fn built_in_stencils_from(first: usize) {
    for stencil in stencils().iter().skip(first).step_by(4) {
        let mut made = Document::new_blank();
        for spec in stencil.masters() {
            // A master that code draws on the page where it is dropped has none of its own to put in a drawing.
            let _ = ensure_master_in(&mut made, spec, Units::Us);
        }
        let bytes = diacraft_vsdx::write(&made, None).unwrap_or_else(|e| panic!("{}: {e}", stencil.id));
        numbered_from_5(&bytes, stencil.id);
    }
}

#[test]
fn the_first_quarter_of_the_built_in_stencils_is_saved_numbered_from_5() {
    built_in_stencils_from(0);
}

#[test]
fn the_second_quarter_of_the_built_in_stencils_is_saved_numbered_from_5() {
    built_in_stencils_from(1);
}

#[test]
fn the_third_quarter_of_the_built_in_stencils_is_saved_numbered_from_5() {
    built_in_stencils_from(2);
}

#[test]
fn the_fourth_quarter_of_the_built_in_stencils_is_saved_numbered_from_5() {
    built_in_stencils_from(3);
}

/// Every master of the stencils that are files, copied to the drawing and saved. The clip art numbers its shapes from 1, so an instance of each of its masters is dropped too.
#[test]
fn every_bundled_stencils_masters_are_saved_numbered_from_5() {
    const CLIPART: &str = "residential-electrical-clipart";
    const BUNDLED: [&str; 6] = ["crops-flowers", "crops-field-fibre", "crops-kitchen-garden", "crops-vegetables", "crops-fruit", CLIPART];
    for stencil in BUNDLED {
        let mut s = blank_session();
        run(&mut s, "stencil.open", json!({"id": stencil}));
        let listed = run(&mut s, "stencil.list", json!({}));
        let entry = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is listed"));
        let masters: Vec<serde_json::Value> = entry["masters"].as_array().unwrap().iter().map(|m| m["id"].clone()).collect();
        assert!(!masters.is_empty(), "{stencil}");
        run(&mut s, "master.copy_to", json!({"from": stencil, "masters": masters}));
        if stencil == CLIPART {
            for master in &masters {
                run(&mut s, "shape.drop", json!({"page": 1, "stencil": stencil, "master": master, "x": 5.0, "y": 4.0}));
            }
        }
        let saved = numbered_from_5(&diacraft_vsdx::write(doc(&s), None).unwrap(), stencil);
        assert!(saved.masters.len() >= masters.len(), "{stencil}: {} of {}", saved.masters.len(), masters.len());
    }
}
