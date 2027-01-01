//! **A master that groups of an `.odg` stand for is given another name, and the drawing is saved into its file.** The rename gives each instance the new name as its `Name` and leaves its `NameU`. An
//! element of a group says `NameU` alone, so the file has no place for the other: the check of the save tells how many shapes differ, and the file opened again gives the group its `NameU` for both. The
//! master has its new name there, and each instance names its master. A shape that is no group has its `Name` in its style, and keeps the new one.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeType, Value as CellValue};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{refused, save, save_loose};
use crate::support::native_common::pinned;
use crate::support::odg_build::{Dir, open_bytes_in};
use crate::{check_session, run};

const NEW: &str = "Boss";

/// Each with whether its instance is a group. (A container is one shape.)
const CASES: [(&str, Make, bool); 4] =
    [("a task", task, true), ("a position", position, true), ("a container", container, false), ("a swimlane", swimlane, true)];

/// Puts the first instance of master 1 in a drawing.
type Make = fn(&mut Session);

/// What a shape says of itself: its `ID`, its `Name` and `NameU`, its master, and whether it is a group.
type Said = (u32, Option<String>, Option<String>, Option<u32>, bool);

fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

fn dropped(s: &mut Session, master: &Value, (x, y): (f64, f64)) -> u64 {
    let page = page_of(s);
    let mut params = json!({ "master": master, "page": page, "x": x, "y": y });
    if master.is_number() {
        params["stencil"] = json!("document");
    }
    run(s, "shape.drop", params)["id"].as_u64().unwrap()
}

fn task(s: &mut Session) {
    dropped(s, &json!("bpmn.task"), (3.0, 8.0));
}

fn position(s: &mut Session) {
    dropped(s, &json!("orgchart.executive"), (3.0, 8.0));
}

/// The shape that `command` makes is made into a master of the drawing, and an instance of that takes its place. (The shape itself stands for no master.)
fn of_a_master(s: &mut Session, command: &str, answer: &str) {
    let page = page_of(s);
    let made = run(s, command, json!({ "page": page, "x": 4.0, "y": 6.0 }))[answer].clone();
    let master = run(s, "master.from_shapes", json!({ "page": page, "shapes": [made], "name": "Holder", "take": true }))["id"].clone();
    dropped(s, &master, (4.0, 6.0));
}

fn container(s: &mut Session) {
    of_a_master(s, "container.add", "id");
}

fn swimlane(s: &mut Session) {
    of_a_master(s, "swimlane.create", "frame");
}

/// The shapes of the first page at any depth, each before its members.
fn shapes(s: &Session) -> Vec<Said> {
    let mut stack: Vec<Arc<Shape>> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().rev().cloned().collect();
    let mut out = Vec::new();
    while let Some(shape) = stack.pop() {
        let name = |name: &Option<Arc<str>>| name.as_deref().map(str::to_owned);
        out.push((shape.id, name(&shape.name), name(&shape.name_u), shape.master, shape.kind == ShapeType::Group));
        stack.extend(shape.children.iter().rev().cloned());
    }
    out
}

/// The instances of master 1 among them.
fn instances(s: &Session) -> Vec<Said> {
    shapes(s).into_iter().filter(|said| said.3 == Some(1)).collect()
}

fn master_name(s: &Session) -> String {
    s.document().unwrap().masters.iter().find(|master| master.id == 1).and_then(|master| master.name.as_deref()).unwrap().to_owned()
}

fn rename(s: &mut Session, name: &str) {
    run(s, "master.rename", json!({ "master": 1, "name": name }));
}

/// The drawing `s` in the file `a.odg`, and that file opened when `opened` asks for it.
fn in_a_file(dir: &Dir, mut s: Session, opened: bool) -> Session {
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    if opened { open_bytes_in(dir, "a.odg", &dir.read("a.odg")) } else { s }
}

/// A new drawing with what `make` puts in it, in the file `a.odg`.
fn drawing(dir: &Dir, make: Make, opened: bool) -> Session {
    let mut s = pinned();
    make(&mut s);
    in_a_file(dir, s, opened)
}

/// Saves the drawing, which is an edit, and once more, which is none and leaves the bytes of the file. The check of the save tells of the groups with another `Name` than `NameU`, and of nothing else, as
/// its words for a person do. The file opened again has every shape of the window with its master and its `NameU`, and a group
/// has its `NameU` as its `Name` too. Opening is no edit: a save after it writes the bytes of the file. → The file, opened.
#[track_caller]
fn saved_once(dir: &Dir, s: &mut Session, what: &str) -> Session {
    let saved = save_loose(s);
    assert_eq!(saved["edited"], true, "{what}: {saved}");
    let told = match shapes(s).iter().filter(|(_, name, name_u, _, group)| *group && name != name_u).count() {
        0 => json!([]),
        1 => json!([{ "class": "shape-attributes", "count": 1, "words": "1 shape differs" }]),
        more => json!([{ "class": "shape-attributes", "count": more, "words": format!("{more} shapes differ") }]),
    };
    assert_eq!((&saved["checked"]["done"], &saved["checked"]["classes"]), (&json!(true), &told), "{what}");
    let bytes = dir.read("a.odg");
    let again = save_loose(s);
    assert_eq!(again["edited"], false, "{what}: a save with nothing changed is no edit: {again}");
    assert!(dir.read("a.odg") == bytes, "{what}: the bytes of the file stay");
    let mut back = open_bytes_in(dir, "b.odg", &bytes);
    assert_eq!(check_session(&back), Ok(()), "{what}");
    // (The `ID` of a shape that nothing names is the number of its place in the file.)
    // A group with no name of its own, as a member of an org chart position is, is drawn as `Group_<ID>`, which is its name from then on.
    let in_the_file = |(id, name, name_u, master, group): Said| {
        let drawn = name_u.clone().or_else(|| group.then(|| format!("Group_{id}")));
        (if group { drawn.clone() } else { name }, drawn, master, group)
    };
    let read: Vec<_> = shapes(&back).into_iter().map(|(_, name, name_u, master, group)| (name, name_u, master, group)).collect();
    assert_eq!(read, shapes(s).into_iter().map(in_the_file).collect::<Vec<_>>(), "{what}: the shapes, opened again");
    assert_eq!(master_name(&back), master_name(s), "{what}: the master, opened again");
    assert_eq!(save(&mut back)["edited"], false, "{what}: opening is no edit");
    assert!(dir.read("b.odg") == bytes, "{what}: a save of the file as it was opened writes its own bytes");
    back
}

/// The fault: the save after the rename was refused for each instance that is a group, in the session that made the drawing and in one that opened it.
#[test]
fn a_renamed_master_of_a_group_is_saved() {
    for (what, make, group) in CASES {
        for opened in [false, true] {
            let what = format!("{what}, opened again: {opened}");
            let dir = Dir::new();
            let mut s = drawing(&dir, make, opened);
            let (was, old) = (instances(&s), master_name(&s));
            assert!(was.len() == 1 && was[0].4 == group && was[0].1.as_ref() == Some(&old), "{what}: {was:?}");
            rename(&mut s, NEW);
            assert_eq!(instances(&s)[0].1.as_deref(), Some(NEW), "{what}: the instance follows");
            let back = saved_once(&dir, &mut s, &what);
            assert_eq!(master_name(&back), NEW, "{what}");
            let read = instances(&back);
            assert_eq!(read.len(), 1, "{what}: the instance names its master");
            // A group has no place for the new name in the file: it is read back with its `NameU` for both.
            let name = if group { old.as_str() } else { NEW };
            assert_eq!((read[0].1.as_deref(), read[0].2.as_deref()), (Some(name), Some(old.as_str())), "{what}");
        }
    }
}

/// Two instances, one of them in a group with a rectangle: each names its master afterwards, and so after another rename.
#[test]
fn a_master_of_an_instance_in_another_group_is_renamed() {
    for (what, make, _) in CASES {
        for opened in [false, true] {
            let what = format!("{what}, opened again: {opened}");
            let dir = Dir::new();
            let mut s = pinned();
            make(&mut s);
            let second = dropped(&mut s, &json!(1), (4.0, 2.0));
            let page = page_of(&s);
            let beside = run(&mut s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[6.0, 1.0], [7.0, 2.0]] }))["id"].clone();
            run(&mut s, "shape.group", json!({ "page": page, "ids": [second, beside] }));
            let mut s = in_a_file(&dir, s, opened);
            assert_eq!(instances(&s).len(), 2, "{what}");
            for name in [NEW, "Chief"] {
                rename(&mut s, name);
                let back = saved_once(&dir, &mut s, &what);
                assert_eq!((master_name(&back).as_str(), instances(&back).len()), (name, 2), "{what}");
            }
        }
    }
}

/// The undo of the rename is saved as the rename is. An undo before any save leaves nothing to save.
#[test]
fn the_undo_of_a_masters_rename_is_saved() {
    for (what, make, _) in CASES {
        for opened in [false, true] {
            let what = format!("{what}, opened again: {opened}");
            let dir = Dir::new();
            let mut s = drawing(&dir, make, opened);
            let (was, old, bytes) = (shapes(&s), master_name(&s), dir.read("a.odg"));
            rename(&mut s, NEW);
            run(&mut s, "edit.undo", json!({}));
            assert_eq!(save(&mut s)["edited"], false, "{what}: the rename is undone before a save");
            assert!(dir.read("a.odg") == bytes, "{what}: the bytes of the file stay");
            run(&mut s, "edit.redo", json!({}));
            saved_once(&dir, &mut s, &what);
            run(&mut s, "edit.undo", json!({}));
            assert_eq!((shapes(&s), master_name(&s)), (was, old.clone()), "{what}");
            let back = saved_once(&dir, &mut s, &what);
            assert_eq!(master_name(&back), old, "{what}: the undo of the rename is saved");
        }
    }
}

/// A rename of the master and a move of its instance in one save: the place and the name are both in the file.
#[test]
fn a_masters_rename_and_a_move_are_one_save() {
    let pin = |s: &Session| -> f64 {
        let id = instances(s)[0].0;
        let shapes = &s.document().unwrap().pages.get(0).unwrap().shapes;
        shapes.iter().find(|shape| shape.id == id).and_then(|shape| shape.sheet.cell("PinX")?.value.as_ref()?.number()).unwrap()
    };
    for (what, make, _) in CASES {
        for opened in [false, true] {
            let what = format!("{what}, opened again: {opened}");
            let dir = Dir::new();
            let mut s = drawing(&dir, make, opened);
            let was = pin(&s);
            rename(&mut s, NEW);
            let (page, id) = (page_of(&s), instances(&s)[0].0);
            run(&mut s, "shape.move", json!({ "page": page, "ids": [id], "dx": 1.0, "dy": 0.0 }));
            let back = saved_once(&dir, &mut s, &what);
            assert!((pin(&back) - was - 1.0).abs() < 1e-6, "{what}: {} was {was}", pin(&back));
            assert_eq!(master_name(&back), NEW, "{what}");
        }
    }
}

/// A rename of the master and another place of the pin in the box of its instance, a group: the file holds the pin as it was set.
#[test]
fn a_masters_rename_and_another_pin_of_the_group_are_one_save() {
    for (what, make, _) in CASES.into_iter().filter(|(_, _, group)| *group) {
        for opened in [false, true] {
            let what = format!("{what}, opened again: {opened}");
            let dir = Dir::new();
            let mut s = drawing(&dir, make, opened);
            rename(&mut s, NEW);
            let (page, id) = (page_of(&s), instances(&s)[0].0);
            run(&mut s, "sheet.set_cell", json!({ "page": page, "id": id, "cell": "LocPinX", "formula": "Width*0.25" }));
            let mut back = saved_once(&dir, &mut s, &what);
            let pin = |s: &mut Session| {
                let (page, id) = (page_of(s), instances(s)[0].0);
                let cell = run(s, "sheet.cell", json!({ "page": page, "id": id, "cell": "LocPinX" }));
                (cell["formula"].clone(), (cell["value"].as_f64().unwrap() * 1.0e6).round())
            };
            let set = pin(&mut s);
            assert_eq!(set.0, "Width*0.25", "{what}");
            assert_eq!(pin(&mut back), set, "{what}");
        }
    }
}

/// **What is refused of a group is refused beside a rename of its master too**: a group that stands for another master, and a swimlane with other words and no size (the words of a task and of a
/// position without a size are in the file). The refused save leaves the bytes of the file, and once that change is undone the rename is saved.
#[test]
fn other_changes_of_a_group_are_refused_beside_a_rename() {
    let change = |s: &mut Session, id: u32, change: &dyn Fn(&mut Shape)| {
        s.edit("test: a change of the group", |doc| {
            let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
            let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
            change(Arc::make_mut(page.shapes.get_mut(at).unwrap()));
            Ok(())
        })
        .unwrap();
    };
    let another_master = |shape: &mut Shape| shape.master = Some(2);
    let words_and_no_size = |shape: &mut Shape| {
        shape.text =
            Some(Arc::new(diacraft_doc::Text { parts: vec![diacraft_doc::TextPart::Chars(Arc::from("Other words"))], ..Default::default() }));
        let none = diacraft_doc::Cell::constant(CellValue::from_text("none"));
        Arc::make_mut(&mut shape.sheet).cells.insert(diacraft_doc::CellName::new("Width"), none);
    };
    for (what, make, _) in CASES.into_iter().filter(|(_, _, group)| *group) {
        let refusals: &[&str] = if what == "a swimlane" { &["master", "words"] } else { &["master"] };
        for refusal in refusals.iter().copied() {
            let what = format!("{what}, another {refusal}");
            let dir = Dir::new();
            let mut s = pinned();
            make(&mut s);
            dropped(&mut s, &json!("rectangle"), (7.0, 9.0));
            let mut s = in_a_file(&dir, s, false);
            let bytes = dir.read("a.odg");
            let id = instances(&s)[0].0;
            rename(&mut s, NEW);
            match refusal {
                "master" => change(&mut s, id, &another_master),
                _ => change(&mut s, id, &words_and_no_size),
            }
            let said = refused(&mut s);
            assert!(said.contains("a group was changed in a way this file cannot follow"), "{what}: {said}");
            assert!(dir.read("a.odg") == bytes, "{what}: a refused save writes nothing");
            run(&mut s, "edit.undo", json!({}));
            assert_eq!(master_name(&saved_once(&dir, &mut s, &what)), NEW, "{what}");
        }
    }
}
