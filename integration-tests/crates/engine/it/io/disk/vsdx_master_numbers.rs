//! The shapes inside every master part a save writes are numbered from 5: the reference application leaves out, with no message, an instance of
//! a master whose shapes are numbered from 1, so nothing else tells of a master that is numbered too low.
//!
//! Each check reads the file a save wrote, by the format's reader alone. The masters are those a flowchart with lanes and a pool bring to the file, those of every built-in stencil, and those a
//! person makes. (The masters a data graphic makes are in `draw::data_graphic::data_graphic::packages::reader_rules`.)

use std::collections::BTreeSet;

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::stencil::{MASTER_SHAPE_ID, StencilSpec, ensure_master, stencils};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

/// The parts the sweep of the built-in stencils is cut into, each a test of its own: a part holds each stencil whose place in the catalogue leaves its number when divided by this count.
const STENCIL_PARTS: usize = 4;

/// The shapes inside the masters of the VSDX file `bytes`, by the master's name and the shape's `ID`.
fn numbers(bytes: &[u8]) -> Vec<(String, u32)> {
    let (file, _) = diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).expect("the file is read");
    let name = |master: &diacraft_doc::Master| master.name_u.as_deref().unwrap_or_default().to_owned();
    file.masters.iter().flat_map(|master| master.shapes.walk().map(|(shape, _)| (name(master), shape.id)).collect::<Vec<_>>()).collect()
}

/// Asks that the file holds masters with shapes and none numbered below 5. → how many masters it holds with a shape.
fn assert_numbered(bytes: &[u8], at: &str) -> usize {
    let all = numbers(bytes);
    let low: Vec<&(String, u32)> = all.iter().filter(|(_, id)| *id < MASTER_SHAPE_ID).collect();
    assert!(low.is_empty(), "{at}: the reference application leaves out the instances of these: {low:?}");
    all.iter().map(|(name, _)| name).collect::<BTreeSet<_>>().len()
}

/// Saves the drawing as `name`. → the bytes of the file.
fn saved(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    dir.read(name)
}

#[test]
fn the_masters_of_a_flowchart_with_lanes_and_of_a_pool_are_numbered_from_5() {
    let dir = Dir::new();
    for units in ["us", "metric"] {
        for orientation in ["horizontal", "vertical"] {
            let at = format!("{units}, {orientation}");
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({ "units": units }));
            run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 7.0, "length": 5.0, "lanes": 2, "phases": 2, "orientation": orientation}));
            assert_eq!(assert_numbered(&saved(&mut s, &dir, "lanes.vsdx"), &at), 5, "{at}");
        }
    }
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0}));
    assert_eq!(assert_numbered(&saved(&mut s, &dir, "pool.vsdx"), "a pool"), 3);
}

/// Every master of each stencil of the part `part`, hidden ones too and those they bring, in one drawing for each stencil.
fn the_masters_of_the_built_in_stencils_are_numbered_from_5(part: usize) {
    let held = |stencil: &&StencilSpec| !stencil.masters().is_empty();
    let mut written = 0_usize;
    for stencil in stencils().iter().skip(part).step_by(STENCIL_PARTS).filter(held) {
        let mut drawing = Document::new_blank();
        for spec in stencil.masters() {
            ensure_master(&mut drawing, spec).unwrap_or_else(|why| panic!("{}: {why}", spec.id));
        }
        written += assert_numbered(&diacraft_vsdx::write(&drawing, None).unwrap(), stencil.id);
    }
    assert!(written > 100, "the sweep looked at {written} masters");
}

#[test]
fn the_masters_of_the_built_in_stencils_are_numbered_from_5_part_1() {
    the_masters_of_the_built_in_stencils_are_numbered_from_5(0);
}

#[test]
fn the_masters_of_the_built_in_stencils_are_numbered_from_5_part_2() {
    the_masters_of_the_built_in_stencils_are_numbered_from_5(1);
}

#[test]
fn the_masters_of_the_built_in_stencils_are_numbered_from_5_part_3() {
    the_masters_of_the_built_in_stencils_are_numbered_from_5(2);
}

#[test]
fn the_masters_of_the_built_in_stencils_are_numbered_from_5_part_4() {
    the_masters_of_the_built_in_stencils_are_numbered_from_5(3);
}

/// Draws a rectangle on page 1 of the document that is active. → its `ID`.
fn rectangle(s: &mut Session, x: f64) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, 1.0], [x + 1.0, 2.0]]})))
}

/// The master the command `made` tells of is dropped, and the instance's members stand for shapes of the master.
fn assert_drops(s: &mut Session, made: &Json) {
    let dropped = id_of(&run(s, "shape.drop", json!({"stencil": "document", "master": made["name"], "page": 1, "x": 4.0, "y": 4.0})));
    let d = doc(s);
    let shape = d.page(1).unwrap().shapes.iter().find(|shape| shape.id == dropped).unwrap();
    let master = d.master(shape.master.expect("an instance")).unwrap();
    let held: BTreeSet<u32> = master.shapes.walk().map(|(shape, _)| shape.id).collect();
    let stands: Vec<Option<u32>> = shape.children.walk().map(|(member, _)| member.master_shape).collect();
    assert!(stands.iter().all(|id| id.is_some_and(|id| held.contains(&id))), "{made}: {stands:?} of {held:?}");
}

/// Add Master of two shapes and of a group, a Paste into the Document Stencil, and a new master drawn in its window.
#[test]
fn the_masters_a_person_makes_are_numbered_from_5() {
    let dir = Dir::new();
    let mut s = blank_session();
    let (a, b, c) = (rectangle(&mut s, 1.0), rectangle(&mut s, 3.0), rectangle(&mut s, 5.0));
    let two = run(&mut s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [a, b], "name": "Two"}));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [b, c]})));
    let grouped = run(&mut s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [group], "name": "Grouped"}));
    run(&mut s, "edit.copy", json!({"ids": [a], "page": 1}));
    run(&mut s, "master.paste", json!({"stencil": "document"}));
    let drawn = run(&mut s, "master.new", json!({"stencil": "document", "name": "Drawn"}));
    run(&mut s, "master.edit", json!({"master": "Drawn"}));
    rectangle(&mut s, 0.0);
    rectangle(&mut s, 2.0);
    run(&mut s, "master.close", json!({"update": true}));
    for made in [&two, &grouped, &drawn] {
        assert_drops(&mut s, made);
    }
    assert_eq!(assert_numbered(&saved(&mut s, &dir, "own.vsdx"), "the drawing"), 4);
    check_session(&s).unwrap();
}
