//! What a reader makes of the members DiaCraft gives the parts of a flowchart in a file: nothing of them is in the drawing, and the next save writes the same ones.

use std::sync::Arc;

use diacraft_doc::{Document, ShapeList, ShapeType};
use diacraft_engine::Session;
use serde_json::json;

use super::{KINDS, assert_heading, assert_law, titled};
use crate::draw::container::document_marks::masters::file;
use crate::draw::container::document_marks::parts::{flowchart, shape};
use crate::draw::container::document_marks::{picture, reopened, save_as};
use crate::draw::container::lanes::swimlane::structure;
use crate::draw::container::lanes::swimlane_cells::opened;
use crate::draw::shapes::edit::doc;
use crate::support::odg_build::Dir;
use crate::{check_session, run, snapshot};

/// Every part of the package that holds the drawing or its masters, by its name.
fn parts_of(path: &str) -> Vec<(String, Vec<u8>)> {
    let package = diacraft_opc::Package::read(&std::fs::read(path).unwrap(), &diacraft_opc::Limits::default()).unwrap();
    let held = |name: &&str| !name.contains("docProps");
    package.parts().filter(held).map(|name| (name.to_owned(), package.part(name).unwrap().to_vec())).collect()
}

/// No shape of the page is a group or holds a member.
pub(crate) fn assert_single(d: &Document, at: &str) {
    for shape in d.page(1).unwrap().shapes.iter() {
        assert_eq!((shape.kind.clone(), shape.children.len()), (ShapeType::Shape, 0), "{at}: shape {}", shape.id);
    }
}

/// The file as an earlier build wrote it: the parts and their masters are single shapes.
fn before_the_members(d: &Document) -> Document {
    let mut out = d.clone();
    let single = |list: &mut ShapeList| {
        for at in 0..list.len() {
            let shape = Arc::make_mut(list.get_mut(at).unwrap());
            shape.children = ShapeList::new();
            shape.kind = ShapeType::Shape;
        }
    };
    single(&mut Arc::make_mut(out.pages.get_mut(0).unwrap()).shapes);
    for at in 0..out.masters.len() {
        single(&mut Arc::make_mut(out.masters.get_mut(at).unwrap()).shapes);
    }
    out
}

#[test]
fn the_drawing_that_is_saved_and_the_one_that_is_opened_know_nothing_of_the_members() {
    let dir = Dir::new();
    for (units, orientation) in KINDS {
        let at = format!("{units}, {orientation}");
        let (mut s, parts) = flowchart(units, orientation);
        let (want, was) = (structure(&mut s), picture(&mut s, &dir));
        let path = dir.path("lanes.vsdx");
        save_as(&mut s, &path);
        assert_single(doc(&s), &format!("{at}: the drawing that was saved"));
        let mut back = reopened(&path);
        assert_single(doc(&back), &format!("{at}: the drawing that was opened"));
        assert!(!back.is_dirty() && snapshot(&back).undo_steps == 0, "{at}: an opened drawing is unchanged");
        assert_eq!(structure(&mut back), want, "{at}");
        assert!(picture(&mut back, &dir) == was, "{at}: the picture is as it was");
        // A part is no group to a person: to ungroup it is refused in the words that a flowchart never saved is refused in.
        let (mut fresh, _parts) = flowchart(units, orientation);
        for id in titled(&parts) {
            let refusal = |s: &mut Session| s.execute("shape.ungroup", &json!({"ids": [id]})).map_err(|e| e.to_string());
            assert_eq!(refusal(&mut back), refusal(&mut fresh), "{at}: shape {id}");
        }
        check_session(&back).unwrap();
    }
}

/// The bytes of a second save, by the session that saved the file and by one that opened it, edited in between and undone, and into another file.
#[test]
fn a_second_save_writes_the_same_members() {
    let dir = Dir::new();
    for (units, orientation) in KINDS {
        let at = format!("{units}, {orientation}");
        let (mut s, parts) = flowchart(units, orientation);
        let path = dir.path("lanes.vsdx");
        save_as(&mut s, &path);
        let (once, shapes) = (parts_of(&path), file(&path).page(1).unwrap().shapes.clone());
        let mut back = reopened(&path);
        for session in [&mut s, &mut back] {
            run(session, "file.save", json!({"force": true}));
            assert!(parts_of(&path) == once, "{at}: a second save changed a part of the file");
        }
        run(&mut back, "shape.set_text", json!({"id": parts.lanes[0], "text": "Sales"}));
        run(&mut back, "edit.undo", json!({}));
        run(&mut back, "file.save", json!({"force": true}));
        assert_eq!(file(&path).page(1).unwrap().shapes, shapes, "{at}: an edit undone");
        save_as(&mut back, &dir.path("copy.vsdx"));
        assert_eq!(file(&dir.path("copy.vsdx")).page(1).unwrap().shapes, shapes, "{at}: a copy of the file");
    }
}

/// A drawing of an earlier build is unchanged when it opens, and the next save gives its parts and their masters the member, once, under the masters' numbers.
#[test]
fn a_drawing_of_an_earlier_build_gets_the_members_with_its_next_save() {
    let dir = Dir::new();
    for (units, orientation) in KINDS {
        let at = format!("{units}, {orientation}");
        let (mut s, parts) = flowchart(units, orientation);
        let path = dir.path("lanes.vsdx");
        save_as(&mut s, &path);
        let new = file(&path);
        let old = before_the_members(&new);
        for (what, d) in [("a file with masters", &old), ("one with none", doc(&s))] {
            let at = format!("{at}, {what}");
            let (mut s, _dir, theirs) = opened(d);
            assert!(!s.is_dirty() && snapshot(&s).undo_steps == 0, "{at}");
            assert_single(doc(&s), &at);
            run(&mut s, "file.save", json!({}));
            assert_law(&file(&theirs), &at);
            save_as(&mut s, &path);
            let d = file(&path);
            titled(&parts).into_iter().for_each(|id| _ = assert_heading(&d, id, &at));
            assert_eq!(assert_law(&d, &at), 5 + 3, "{at}");
            assert_eq!(d.masters.len(), 5, "{at}");
            if what == "a file with masters" {
                let numbers = |d: &Document| d.masters.iter().map(|master| master.id).collect::<Vec<u32>>();
                assert_eq!(numbers(&d), numbers(&new), "{at}");
            }
            assert_single(doc(&s), &at);
        }
    }
}

#[test]
fn a_file_of_another_kind_holds_no_such_member() {
    let dir = Dir::new();
    let (mut s, parts) = flowchart("us", "horizontal");
    let path = dir.path("lanes.vsdx");
    save_as(&mut s, &path);
    for ext in ["diacraft", "odg", "drawio"] {
        let other = dir.path(&format!("lanes.{ext}"));
        let mut back = reopened(&path);
        run(&mut back, "file.save_as", json!({ "path": other }));
        assert_single(doc(&back), ext);
        let bytes = std::fs::read(&other).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains("msvSDContainerHeadingEdge"), "{ext}");
        let read = reopened(&other);
        let members = doc(&read).page(doc(&read).pages.get(0).unwrap().id).unwrap().shapes.walk().filter(|(_, depth)| *depth > 0).count();
        assert!(ext == "drawio" || members == 0, "{ext}: {members} members");
    }
    assert_eq!(shape(doc(&s), parts.frame).children.len(), 0);
}
