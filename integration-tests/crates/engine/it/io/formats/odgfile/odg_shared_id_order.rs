//! **A drawing in which two shapes of a page hold one id**, as another program can write it: a connector's end names the first of them. A person who changes the order of the shapes, groups the first,
//! deletes it or takes a step back keeps every connector on the shape it is glued to, in the drawing and in the file (the row of `draw:start-shape`).

use diacraft_doc::Document;
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, save_loose};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, glued, id_of, open_drawing, rect};

/// The glue of the file as it was read.
const AS_READ: [(&str, &str, u32); 2] = [("BeginX", "A", 103), ("EndX", "B", 101)];

/// The shapes A (the id `s`), B (`b`), C (`s` again) and D, and the connector `c` from the right side of A to the left side of B: numbers 1 to 5.
fn repeated() -> Drawing {
    let named = |name: &str, id: &str, frame| {
        rect(name, frame, "").replacen("<draw:custom-shape ", &format!(r#"<draw:custom-shape xml:id="{id}" draw:id="{id}" "#), 1)
    };
    Drawing::new().page(&format!(
        "{}{}{}{}{}",
        named("A", "s", (2.0, 3.0, 4.0, 2.0)),
        named("B", "b", (12.0, 3.0, 4.0, 2.0)),
        named("C", "s", (2.0, 10.0, 4.0, 2.0)),
        rect("D", (12.0, 10.0, 4.0, 2.0), ""),
        glued("c", "s", "b", (6.0, 4.0, 12.0, 4.0))
    ))
}

/// The connections of the first page by the names of their shapes, members of groups included: the end's cell, the shape and the part.
pub(crate) fn connections(doc: &Document) -> Vec<(String, String, u32)> {
    let page = doc.pages.get(0).unwrap();
    let mut names = std::collections::HashMap::new();
    let mut rest: Vec<_> = page.shapes.iter().collect();
    while let Some(shape) = rest.pop() {
        names.insert(shape.id, shape.name_u.as_deref().unwrap_or("none").to_owned());
        rest.extend(shape.children.iter());
    }
    let name = |id: u32| names.get(&id).cloned().unwrap_or_else(|| "none".to_owned());
    let mut rows: Vec<_> =
        page.connects.iter().map(|c| (c.from_cell.as_deref().unwrap_or("").to_owned(), name(c.to_sheet), c.to_part.unwrap_or(0))).collect();
    rows.sort();
    rows
}

fn order(s: &mut Session, name: &str, to: &str) {
    let id = id_of(s.document().unwrap(), 0, name);
    run(s, "shape.order", json!({ "ids": [id], "to": to }));
}

/// Saves the drawing and opens the file again: its glue is the drawing's and `want`, the save says nothing, and a second save is no edit.
#[track_caller]
fn saved_with(dir: &Dir, s: &mut Session, want: &[(&str, &str, u32)]) {
    let saved = save_loose(s);
    let back = opened(&dir.path("a.odg"));
    let want: Vec<_> = want.iter().map(|(cell, to, part)| ((*cell).to_owned(), (*to).to_owned(), *part)).collect();
    assert_eq!(connections(back.document().unwrap()), want, "{saved}");
    assert_eq!(connections(s.document().unwrap()), want, "in the drawing");
    assert_eq!(saved["warning_count"], 0, "{saved}");
    assert_saves_again_as_no_edit(dir, s, "a.odg");
}

/// The shape that the connector is glued to is brought to the front, or the other holder of its id is sent to the back.
#[test]
fn a_change_of_the_order_leaves_the_connector_on_its_shape() {
    for (name, to) in [("A", "front"), ("C", "back"), ("B", "front"), ("D", "back")] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &repeated());
        order(&mut s, name, to);
        saved_with(&dir, &mut s, &AS_READ);
    }
}

/// The connector is glued to another point of the shape and the shape is brought to the front, in one save and in two.
#[test]
fn a_connector_glued_anew_stays_on_the_shape_that_is_brought_to_the_front() {
    for saves in [1, 2] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &repeated());
        let (c, a) = (id_of(s.document().unwrap(), 0, "c"), id_of(s.document().unwrap(), 0, "A"));
        run(&mut s, "connector.reconnect", json!({ "id": c, "end": "begin", "target": { "id": a, "point": 0 } }));
        let want = connections(s.document().unwrap());
        assert_ne!(want, connections(opened(&dir.path("a.odg")).document().unwrap()), "the glue is another");
        if saves == 2 {
            save_loose(&mut s);
        }
        order(&mut s, "A", "front");
        let want: Vec<_> = want.iter().map(|(cell, to, part)| (cell.as_str(), to.as_str(), *part)).collect();
        saved_with(&dir, &mut s, &want);
    }
}

/// The shape is grouped with one before the other holder of its id, whose group then stands behind that one.
#[test]
fn a_shape_that_is_grouped_keeps_its_connector() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &repeated());
    let [a, d] = ["A", "D"].map(|name| id_of(s.document().unwrap(), 0, name));
    run(&mut s, "shape.group", json!({ "ids": [a, d] }));
    saved_with(&dir, &mut s, &AS_READ);
}

/// The first holder is deleted, and the connector is glued to the other, whose id no shape holds before it then.
#[test]
fn a_connector_is_glued_to_the_other_holder_when_the_first_is_deleted() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &repeated());
    let [a, c, connector] = ["A", "C", "c"].map(|name| id_of(s.document().unwrap(), 0, name));
    run(&mut s, "shape.delete", json!({ "ids": [a], "connectors": false }));
    saved_with(&dir, &mut s, &[("EndX", "B", 101)]);
    run(&mut s, "connector.reconnect", json!({ "id": connector, "end": "begin", "target": { "id": c, "point": 1 } }));
    let want = connections(s.document().unwrap());
    assert!(want.iter().any(|(_, to, _)| to == "C"), "{want:?}");
    let want: Vec<_> = want.iter().map(|(cell, to, part)| (cell.as_str(), to.as_str(), *part)).collect();
    saved_with(&dir, &mut s, &want);
}

/// Undo after the save, and a save again: the order is the first one, and the connector is on its shape. A redo and a save do the same.
#[test]
fn an_undo_after_the_save_leaves_the_connector_on_its_shape() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &repeated());
    order(&mut s, "A", "front");
    save_loose(&mut s);
    for step in ["edit.undo", "edit.redo"] {
        run(&mut s, step, json!({}));
        saved_with(&dir, &mut s, &AS_READ);
    }
    let content = content_of(&dir.read("a.odg"));
    assert_eq!(content.matches(r#"xml:id="s""#).count(), 1, "one shape holds the id in the end: {content}");
}

/// The first holder is deleted, the drawing is saved, and an undo brings the shape back: the connector is on it again.
#[test]
fn a_shape_that_an_undo_brings_back_has_its_connector() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &repeated());
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.delete", json!({ "ids": [a], "connectors": false }));
    save_loose(&mut s);
    run(&mut s, "edit.undo", json!({}));
    saved_with(&dir, &mut s, &AS_READ);
}
