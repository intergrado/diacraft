//! **A flat drawing gives a group that a connector is glued to the mark a route goes round** (`ObjType` 1). A flat `.fodg` has no place for the mark, so the reader
//! takes it from the glue, and the check after a save names no difference for it.

use std::sync::Arc;

use diacraft_doc::{CellName, Document};
use diacraft_engine::{Session, check};
use serde_json::json;

use crate::io::formats::odgfile::odg_connector_glue::end_at;
use crate::io::formats::odgfile::odg_file::save;
use crate::io::formats::odgfile::odg_table_words::{drawing, frame, id_anywhere, plain_table};
use crate::io::formats::odgfile::odg_unnamed_group_layers::{group_of, member, one_group};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, glued, id_of, open_bytes_in, rect};

/// The `ObjType` of the shape `id` of the first page, a member of a group as well, 0 where it holds none.
fn obj_type(s: &Session, id: u64) -> f64 {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let (shape, _) = page.shapes.walk().find(|(shape, _)| u64::from(shape.id) == id).unwrap();
    shape.sheet.cell("ObjType").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0)
}

/// Where the connector of the first page begins and ends.
fn ends(s: &Session) -> [(f64, f64); 2] {
    let doc = s.document().unwrap();
    let line = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.sheet.cell("BeginX").is_some()).unwrap().id;
    [end_at(doc, line, "Begin"), end_at(doc, line, "End")]
}

#[track_caller]
fn assert_same_ends(a: &Session, b: &Session) {
    for (was, now) in ends(a).into_iter().zip(ends(b)) {
        assert!((was.0 - now.0).hypot(was.1 - now.1) < 0.001, "{was:?} came back as {now:?}");
    }
}

/// A flat drawing of a group of two rectangles and a third one, opened, with a connector glued from the third to the group.
fn glued_by_the_person(dir: &Dir) -> (Session, u64) {
    let mut s = open_bytes_in(dir, "a.fodg", &one_group().flat_bytes());
    let group = group_of(&mut s, "a");
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let c = id_of(s.document().unwrap(), 0, "c");
    run(&mut s, "connector.add", json!({ "page": page, "from": { "id": c }, "to": { "id": group } }));
    assert_eq!(obj_type(&s, group), 1.0, "gluing marks the group");
    (s, group)
}

#[test]
fn a_connector_glued_to_a_group_of_a_flat_drawing_is_saved_with_no_difference_and_the_group_keeps_its_mark() {
    let dir = Dir::new();
    let (mut s, group) = glued_by_the_person(&dir);
    save(&mut s);
    let back = opened(&dir.path("a.fodg"));
    assert_eq!(obj_type(&back, group), 1.0);
    assert_same_ends(&s, &back);
    let bytes = dir.read("a.fodg");
    assert_eq!(save(&mut s)["edited"], false);
    assert_eq!(dir.read("a.fodg"), bytes);
}

#[test]
fn the_check_in_parts_of_a_flat_drawing_marks_the_glued_group_as_the_whole_read_does() {
    let dir = Dir::new();
    let (mut s, _) = glued_by_the_person(&dir);
    // The seam checks the saved file both ways and fails when they do not say the same.
    check::seams::with_parts_of(1, || save(&mut s));
}

/// `doc` without the `ObjType` of the shape `id` of its first page, as glue that came from a drawing of another format holds none.
fn without_mark(doc: &Document, id: u64) -> Document {
    let mut doc = doc.clone();
    let page = doc.pages.get_mut(0).unwrap();
    let page = Arc::make_mut(page);
    let at = page.shapes.iter().position(|shape| u64::from(shape.id) == id).unwrap();
    let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
    assert!(Arc::make_mut(&mut shape.sheet).cells.remove(&CellName::new("ObjType")).is_some());
    doc
}

#[test]
fn a_glued_group_that_holds_no_mark_is_no_difference_in_the_check() {
    let dir = Dir::new();
    let (mut s, group) = glued_by_the_person(&dir);
    save(&mut s);
    let file = dir.read("a.fodg");
    let doc = s.document().unwrap().clone();
    let bare = without_mark(&doc, group);
    // The file's mark says no more than its glue does.
    assert_eq!(check::seams::check_file(&bare, &file), check::seams::check_file(&doc, &file));
}

/// A rectangle with a name that a connector can be glued to.
fn ided(text: &str, id: &str) -> String {
    text.replacen("<draw:custom-shape ", &format!("<draw:custom-shape xml:id=\"{id}\" draw:id=\"{id}\" "), 1)
}

/// A file from another program: a group inside a group, and a connector glued to the inner group and to a rectangle.
fn glued_in_the_file() -> Drawing {
    let inner = format!("<draw:g xml:id=\"inner\" draw:id=\"inner\">{}{}</draw:g>", member("b", 5.0, 3.0), member("d", 7.0, 3.0));
    let outer = format!("<draw:g>{}{inner}</draw:g>", member("a", 2.0, 3.0));
    let other = ided(&rect("c", (13.0, 3.0, 2.0, 2.0), ""), "other");
    Drawing::new().page(&format!("{outer}{other}{}", glued("K", "inner", "other", (9.0, 4.0, 13.0, 4.0))))
}

#[test]
fn a_flat_file_with_a_connector_glued_to_a_group_opens_with_the_group_marked_and_is_saved_as_it_was() {
    let dir = Dir::new();
    let bytes = glued_in_the_file().flat_bytes();
    let mut flat = open_bytes_in(&dir, "a.fodg", &bytes);
    let inner = group_of(&mut flat, "b");
    let outer = group_of(&mut flat, "a");
    assert_eq!(
        (obj_type(&flat, inner), obj_type(&flat, outer)),
        (1.0, 8.0),
        "the glued group takes the 1, and the group round it the 8 of its members"
    );
    assert_eq!(save(&mut flat)["edited"], false);
    assert_eq!(dir.read("a.fodg"), bytes);
    // A package holds the mark in DiaCraft's data, or not: the reader takes none from its glue.
    let mut package = open_bytes_in(&dir, "a.odg", &glued_in_the_file().bytes());
    let inner = group_of(&mut package, "b");
    assert_eq!(obj_type(&package, inner), 0.0);
}

/// A drawing with a table and a rectangle.
fn table_and_rectangle() -> Drawing {
    let shapes = format!("{}{}", frame("T", 9.0, "2cm", &plain_table()), rect("c", (13.0, 3.0, 2.0, 2.0), ""));
    drawing(&shapes)
}

#[test]
fn a_connector_glued_to_a_table_is_saved_with_no_difference_in_a_flat_drawing_and_in_a_package() {
    for (name, bytes) in [("a.odg", table_and_rectangle().bytes()), ("a.fodg", table_and_rectangle().flat_bytes())] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, name, &bytes);
        let doc = s.document().unwrap();
        let (table, page) = (id_anywhere(doc, "T"), doc.pages.get(0).unwrap().id);
        let c = id_of(doc, 0, "c");
        run(&mut s, "connector.add", json!({ "page": page, "from": { "id": c }, "to": { "id": table } }));
        save(&mut s);
        assert_eq!(save(&mut s)["edited"], false, "{name}");
    }
}
