//! The masters a save puts beside a flowchart with lanes: they are in the file and never in the drawing, once, for the parts the
//! drawing holds, each part an instance of its own, and what they cost.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellName, Document, FormulaSlot, Lookup, Origin, RowKey, Shape};
use diacraft_engine::Session;
use serde_json::json;

use super::{drawing_parts, flowchart, picture, reopened, save_as};
use crate::draw::container::lanes::swimlane::structure;
use crate::draw::container::lanes::swimlane_cells::{opened, sample};
use crate::draw::shapes::edit::doc;
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

const ACROSS: [&str; 5] = ["CFF Container", "Phase List", "Separator", "Swimlane", "Swimlane List"];
const UPRIGHT: [&str; 5] = ["CFF Container", "Phase List", "Separator (vertical)", "Swimlane (vertical)", "Swimlane List"];

/// The document as the file holds it, read with no command of the program.
pub(crate) fn file(path: &str) -> Document {
    diacraft_vsdx::read(&std::fs::read(path).unwrap(), &diacraft_vsdx::Limits::default()).unwrap().0
}

/// The formula of the shape's own `User` row `name`, or its value when it holds none.
pub(crate) fn row(shape: &Shape, name: &str) -> String {
    let Lookup::Found(cell) = shape.sheet.lookup(&CellAddr::in_row("User", None, RowKey::name(name), "Value")) else { return String::new() };
    match &cell.formula {
        FormulaSlot::Local(formula) => formula.source.to_string(),
        _ => cell.value.as_ref().map(|value| value.text().to_owned()).unwrap_or_default(),
    }
}

/// The names of the document's masters, in order of the names.
fn names(d: &Document) -> Vec<String> {
    let mut names: Vec<String> = d.masters.iter().map(|master| master.name_u.as_deref().unwrap_or("").to_owned()).collect();
    names.sort_unstable();
    names
}

#[test]
fn the_file_holds_the_masters_its_flowchart_needs_and_the_drawing_none() {
    let dir = Dir::new();
    for (orientation, want) in [("horizontal", ACROSS), ("vertical", UPRIGHT)] {
        for ext in ["vsdx", "vsdm", "vstx", "vstm"] {
            let (mut s, _parts) = flowchart("us", orientation);
            let path = dir.path(&format!("{orientation}.{ext}"));
            save_as(&mut s, &path);
            let held = file(&path);
            assert_eq!(names(&held), want, "{orientation}, {ext}");
            let hidden: BTreeSet<&str> =
                held.masters.iter().filter(|m| m.raw.get("Hidden") == Some("1")).filter_map(|m| m.name_u.as_deref()).collect();
            assert_eq!(hidden, BTreeSet::from(["CFF Container", "Phase List", "Swimlane List"]), "{orientation}, {ext}");
            assert!(doc(&s).masters.is_empty(), "{ext}: the drawing that was saved");
            let back = reopened(&path);
            assert!(doc(&back).masters.is_empty(), "{ext}: the drawing that was opened");
            assert!(!back.is_dirty() && snapshot(&back).undo_steps == 0, "{ext}: an opened drawing is unchanged");
        }
    }
}

#[test]
fn a_drawing_with_no_flowchart_and_a_file_of_another_kind_get_no_master() {
    let dir = Dir::new();
    let mut plain = blank_session();
    run(&mut plain, "container.add", json!({"x": 6.0, "y": 4.0}));
    save_as(&mut plain, &dir.path("plain.vsdx"));
    assert!(file(&dir.path("plain.vsdx")).masters.is_empty());
    let (mut s, _parts) = flowchart("us", "horizontal");
    run(&mut s, "file.save_as", json!({"path": dir.path("lanes.diacraft")}));
    assert!(doc(&reopened(&dir.path("lanes.diacraft"))).masters.is_empty());
}

/// Each part is an instance of the master of its name, the list of lanes names the lanes' master, and neither changes the picture; the drawing knows nothing of it.
#[test]
fn every_part_in_the_file_is_an_instance_of_its_master_and_looks_as_it_did() {
    let dir = Dir::new();
    for (orientation, lane) in [("horizontal", "Swimlane"), ("vertical", "Swimlane (vertical)")] {
        for style in ["no-fill-1", "fill-3", "side-fill-2"] {
            let at = format!("{orientation}, {style}");
            let (mut s, parts) = flowchart("us", orientation);
            run(&mut s, "swimlane.style", json!({"id": parts[0], "style": style}));
            // A label cleared shows nothing, and its master has no words to lend it.
            run(&mut s, "shape.set_text", json!({"id": parts[3], "text": ""}));
            let was = picture(&mut s, &dir);
            let path = dir.path("lanes.vsdx");
            save_as(&mut s, &path);
            let held = file(&path);
            let name = |shape: &Shape| shape.master.and_then(|id| held.master(id)).and_then(|m| m.name_u.as_deref()).unwrap_or("").to_owned();
            let of: Vec<String> = parts.iter().map(|id| name(held.page(1).unwrap().shapes.iter().find(|shape| shape.id == *id).unwrap())).collect();
            let phase = lane.replace("Swimlane", "Separator");
            assert_eq!(of, ["CFF Container", "Swimlane List", "Phase List", lane, lane, &phase, &phase], "{at}");
            let list = |d: &Document| row(d.page(1).unwrap().shapes.iter().find(|shape| shape.id == parts[1]).unwrap(), "msvSDListItemMaster");
            assert_eq!(list(&held), format!("USE(\"{lane}\")"), "{at}");
            assert_eq!(list(doc(&s)), "0", "{at}: the drawing that was saved");
            assert_eq!(list(doc(&reopened(&path))), "0", "{at}: the drawing that was opened");
            assert!(doc(&reopened(&path)).page(1).unwrap().shapes.iter().all(|shape| shape.master.is_none()), "{at}");
            // The file as it is, with its instances, drawn by the program.
            s.edit("Test edit", |d| {
                *d = held.clone();
                Ok(())
            })
            .unwrap();
            assert!(picture(&mut s, &dir) == was, "{at}: an instance shows what the part showed");
        }
    }
}

/// What a save gives a shape for other programs, it gives these masters only where their parts have it too: a part that lacks a cell of its master is no part of ours when the file is opened. In every look, with
/// a colour of a person's on each part, under a theme with gradients and with none, the drawing that is opened holds none of the masters, and a second save with no edit writes the same file.
#[test]
fn no_master_in_the_file_holds_a_cell_that_its_parts_lack() {
    let dir = Dir::new();
    let path = dir.path("lanes.vsdx");
    for (orientation, theme) in [("horizontal", None), ("horizontal", Some(1)), ("vertical", Some(1)), ("vertical", None)] {
        for style in ["no-fill-1", "fill-3", "side-fill-2"] {
            for paint in [false, true] {
                let at = format!("{orientation}, {style}, {theme:?}, {paint}");
                let (mut s, parts) = flowchart("metric", orientation);
                run(&mut s, "swimlane.style", json!({"id": parts[0], "style": style}));
                if let Some(variant) = theme {
                    run(&mut s, "theme.apply", json!({"theme": "tidepool", "variant": variant}));
                }
                for id in parts.iter().filter(|_| paint) {
                    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "FillForegnd", "formula": "RGB(255,0,0)"}));
                }
                save_as(&mut s, &path);
                let held = file(&path);
                for part in held.page(1).unwrap().shapes.iter() {
                    let master = held.master(part.master.expect("an instance")).unwrap();
                    let lacks = |name: &&CellName| part.sheet.cell(name.as_str()).is_none_or(|cell| cell.origin() != Origin::Local);
                    let lacked: Vec<&CellName> = master.shapes.get(0).unwrap().sheet.cells.keys().filter(lacks).collect();
                    assert_eq!(lacked, Vec::<&CellName>::new(), "{at}: {:?} of part {}", master.name_u, part.id);
                }
                let mut back = reopened(&path);
                assert!(doc(&back).masters.is_empty(), "{at}: {:?}", names(doc(&back)));
                let once = drawing_parts(&std::fs::read(&path).unwrap());
                run(&mut back, "file.save", json!({"force": true}));
                assert!(drawing_parts(&std::fs::read(&path).unwrap()) == once, "{at}: a save with no edit");
                assert_eq!(file(&path).masters, held.masters, "{at}: a save with no edit");
            }
        }
    }
}

/// Save, open and save again: one set, the same bytes of it, and the parts work as before.
#[test]
fn a_drawing_saved_opened_and_saved_again_has_one_set_and_its_lanes_work() {
    let dir = Dir::new();
    let path = dir.path("lanes.vsdx");
    let (mut s, _parts) = flowchart("metric", "horizontal");
    save_as(&mut s, &path);
    let first = file(&path);
    let mut back = reopened(&path);
    run(&mut back, "file.save", json!({}));
    assert_eq!(file(&path).masters, first.masters, "a save with no edit");
    let lanes = structure(&mut back)["lanes"].as_array().unwrap().len();
    let new = run(&mut back, "swimlane.insert", json!({}))["id"].clone();
    run(&mut back, "swimlane.move", json!({"lane": new, "to": 0}));
    assert_eq!(structure(&mut back)["lanes"][0]["id"], new);
    let saved = run(&mut back, "file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
    assert_eq!(file(&path).masters, first.masters, "a save after two edits");
    for _ in 0..2 {
        run(&mut back, "edit.undo", json!({}));
    }
    assert_eq!(structure(&mut back)["lanes"].as_array().unwrap().len(), lanes);
    check_session(&back).unwrap();
    // A master that a person's shape brings has a number of its own, and both are in the file.
    run(&mut back, "shape.drop", json!({"master": "process", "page": 1, "x": 3.0, "y": 6.5}));
    run(&mut back, "file.save", json!({}));
    let held = file(&path);
    assert_eq!(held.masters.len(), 6, "{:?}", names(&held));
    assert_eq!(held.masters.iter().map(|m| m.id).collect::<BTreeSet<_>>().len(), 6);
    assert_eq!(doc(&reopened(&path)).masters.len(), 1, "the person's master alone is shown");
}

#[test]
fn a_flowchart_pasted_or_on_a_copied_page_brings_no_second_set_and_one_deleted_leaves_none() {
    let dir = Dir::new();
    let path = dir.path("lanes.vsdx");
    let (mut s, parts) = flowchart("us", "horizontal");
    save_as(&mut s, &path);
    run(&mut s, "edit.copy", json!({"ids": [parts[0]], "page": 1}));
    run(&mut s, "edit.paste", json!({"page": 1}));
    run(&mut s, "page.duplicate", json!({"id": 1}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(names(&file(&path)), ACROSS, "a copy and a page copied");
    // The copy pasted into another drawing.
    let mut other = blank_session();
    run(&mut other, "swimlane.create", json!({"x": 1.0, "y": 7.0, "length": 5.0, "lanes": 2, "phases": 1}));
    save_as(&mut other, &dir.path("other.vsdx"));
    assert_eq!(names(&file(&dir.path("other.vsdx"))), ACROSS);
    // Turned upright: the names of the other way, and none of the first.
    let (mut turned, parts) = flowchart("us", "horizontal");
    save_as(&mut turned, &dir.path("turned.vsdx"));
    run(&mut turned, "swimlane.orientation", json!({"id": parts[0], "orientation": "vertical"}));
    run(&mut turned, "file.save", json!({}));
    assert_eq!(names(&file(&dir.path("turned.vsdx"))), UPRIGHT);
    run(&mut turned, "shape.delete", json!({"ids": parts}));
    run(&mut turned, "file.save", json!({}));
    assert!(file(&dir.path("turned.vsdx")).masters.is_empty(), "the last flowchart went");
}

#[test]
fn the_masters_of_another_programs_file_stay_and_so_does_one_that_a_shape_is_made_from() {
    let dir = Dir::new();
    let (mut s, _dir, _path) = opened(&sample(true));
    let before = names(doc(&s));
    assert_eq!(before.len(), 5, "the fixture");
    save_as(&mut s, &dir.path("theirs.vsdx"));
    assert_eq!((names(doc(&s)), names(&file(&dir.path("theirs.vsdx")))), (before.clone(), before));
    // A part that another program left with less than its master holds stays an instance, and a save adds no second master.
    let (mut s, parts) = flowchart("us", "horizontal");
    let path = dir.path("ours.vsdx");
    save_as(&mut s, &path);
    let mut d = file(&path);
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.id == parts[3]).unwrap();
    let lane = Arc::make_mut(page.shapes.get_mut(at).unwrap());
    Arc::make_mut(&mut lane.sheet).cells.remove("LineWeight");
    let (mut s, _dir, _path) = opened(&d);
    assert_eq!(names(doc(&s)), ["Swimlane"]);
    let instances = |d: &Document| d.page(1).unwrap().shapes.iter().filter(|shape| shape.master.is_some()).count();
    assert_eq!(instances(doc(&s)), 1);
    run(&mut s, "swimlane.insert", json!({"lane": parts[3]}));
    save_as(&mut s, &path);
    assert_eq!((names(&file(&path)), instances(&file(&path))), (ACROSS.map(str::to_owned).to_vec(), 8));
}

/// What the masters cost: a file with one flowchart grows by less than this many bytes.
#[test]
fn the_masters_of_one_flowchart_are_small() {
    let dir = Dir::new();
    let (mut s, _parts) = flowchart("us", "horizontal");
    let path = dir.path("lanes.vsdx");
    save_as(&mut s, &path);
    let with = std::fs::read(&path).unwrap().len();
    let without = diacraft_vsdx::write(doc(&s), None).unwrap().len();
    println!("MASTERS COST: {without} bytes without, {with} bytes with");
    assert!(with > without && with - without < 16_384, "{without} bytes without the masters, {with} with them");
}

/// The masters of the template's drawing, and of a pool.
#[test]
fn a_pool_has_the_frame_the_list_and_its_own_lane() {
    let dir = Dir::new();
    let mut s: Session = blank_session();
    run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0}));
    save_as(&mut s, &dir.path("pool.vsdx"));
    assert_eq!(names(&file(&dir.path("pool.vsdx"))), ["CFF Container", "Pool / Lane", "Swimlane List"]);
}

/// A new drawing from the BPMN template with its pool on the first page, saved, then a flowchart of two lanes added on a second page and saved again: the session, the file's path, and the `ID`s
/// of the flowchart's frame, list of lanes and lanes.
fn pool_and_flowchart(dir: &Dir) -> (Session, String, u32, u32, Vec<u32>) {
    let path = dir.path("pool-and-flowchart.vsdx");
    let mut s: Session = blank_session();
    run(&mut s, "file.new", json!({"template": "bpmn_diagram"}));
    save_as(&mut s, &path);
    run(&mut s, "page.add", json!({}));
    let made = run(&mut s, "swimlane.create", json!({"page": 2, "lanes": 2, "phases": 0}));
    run(&mut s, "file.save", json!({}));
    let id = |value: &serde_json::Value| u32::try_from(value.as_u64().unwrap()).unwrap();
    let lanes: Vec<u32> = made["lanes"].as_array().unwrap().iter().map(id).collect();
    (s, path, id(&made["frame"]), id(&made["lane_list"]), lanes)
}

/// A flowchart saved beside the pool of its template keeps the masters of both apart: no two of the file's masters share a name, the pool keeps the plain names, the flowchart's frame and
/// list take numbers, and every part is an instance of its own master.
#[test]
fn a_flowchart_beside_a_pool_takes_numbered_names_and_each_part_keeps_its_master() {
    let dir = Dir::new();
    let (_s, path, frame, list, lanes) = pool_and_flowchart(&dir);
    let held = file(&path);
    let mut said: Vec<String> = held.masters.iter().filter_map(|master| master.name_u.as_deref()).map(str::to_lowercase).collect();
    let count = said.len();
    said.sort_unstable();
    said.dedup();
    assert_eq!(said.len(), count, "two masters of one name: {:?}", names(&held));
    let of = |shape: &Arc<Shape>| shape.master.and_then(|id| held.master(id)).and_then(|master| master.name_u.as_deref()).unwrap_or("").to_owned();
    for (at, page) in held.pages.iter().enumerate() {
        for shape in page.shapes.iter() {
            assert!(shape.master.is_some_and(|id| held.master(id).is_some()), "page {}, shape {} is an instance of no master", at + 1, shape.id);
        }
    }
    let mut pool: Vec<String> = held.page(1).unwrap().shapes.iter().map(of).collect();
    pool.sort_unstable();
    assert_eq!(pool, ["CFF Container", "Pool / Lane", "Swimlane List"], "{:?}", names(&held));
    assert!(of(held.page(2).unwrap().shapes.iter().find(|shape| shape.id == frame).unwrap()).starts_with("CFF Container."), "{:?}", names(&held));
    assert!(of(held.page(2).unwrap().shapes.iter().find(|shape| shape.id == list).unwrap()).starts_with("Swimlane List."), "{:?}", names(&held));
    for lane in lanes {
        assert_eq!(of(held.page(2).unwrap().shapes.iter().find(|shape| shape.id == lane).unwrap()), "Swimlane", "{:?}", names(&held));
    }
}

/// The flowchart beside a pool saved once more, and opened and saved again, has the same names, each once.
#[test]
fn a_flowchart_beside_a_pool_saved_again_keeps_the_same_names() {
    let dir = Dir::new();
    let (mut s, path, _frame, _list, _lanes) = pool_and_flowchart(&dir);
    let first = names(&file(&path));
    assert_eq!(first.iter().collect::<BTreeSet<_>>().len(), first.len(), "{first:?}");
    run(&mut s, "file.save", json!({}));
    assert_eq!(names(&file(&path)), first, "saved once more");
    let mut back = reopened(&path);
    run(&mut back, "file.save", json!({}));
    assert_eq!(names(&file(&path)), first, "opened and saved again");
}

/// The list of lanes of a flowchart beside a pool still names its lanes' master by the name that master has.
#[test]
fn the_list_of_lanes_of_a_flowchart_beside_a_pool_names_the_master_of_its_lanes() {
    let dir = Dir::new();
    let (_s, path, _frame, list, lanes) = pool_and_flowchart(&dir);
    let held = file(&path);
    let page = held.page(2).unwrap();
    let list_shape = page.shapes.iter().find(|shape| shape.id == list).unwrap();
    let lane = page.shapes.iter().find(|shape| shape.id == lanes[0]).unwrap();
    let lane_master = lane.master.and_then(|id| held.master(id)).and_then(|master| master.name_u.as_deref()).unwrap();
    assert_eq!(row(list_shape, "msvSDListItemMaster"), format!("USE(\"{lane_master}\")"));
}
