//! A drawing with settings that is saved in a format of its own and opened from it gives the BPMN file that it gave before.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RawElement, RawNode, RowKey, Value};
use diacraft_engine::Session;
use serde_json::json;

use super::{SCOPES, TEXTS, drawing_of, whole};
use crate::draw::shapes::edit::doc;
use crate::io::formats::bpmnfile::settings::opening::{FILE, shapes};
use crate::io::formats::bpmnfile::settings::{NAMES, ROW, element, key, keys};
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{Drawing, id_of, rect};

/// The files, each with a setting that its saved file has.
const VECTORS: [(&str, &str, &str); 3] = [
    ("V1", FILE, r#"<acme:input name="token">s3cret</acme:input>"#),
    ("V8", SCOPES, r#" ns1:creator="Ann" a:mode="x">"#),
    ("V9", TEXTS, "<acme:t a=\"1&#10;2&#9;3\">x&#13;y]]&gt;<?go now?><!--c-->&lt;b&gt; </acme:t>"),
];

/// What makes a box a task that repeats, without a master: its rows of Shape Data.
const TASK: [(&str, &str); 5] = [
    ("BpmnElementType", "Sub-Process"),
    ("BpmnActivityType", "Task"),
    ("BpmnTaskType", "Service"),
    ("BpmnLoopType", "Parallel MultiInstance"),
    ("BpmnId", "T"),
];

/// Saves the drawing of `s` as `name` in `dir`. → the drawing of that file.
fn through(s: &mut Session, dir: &Dir, name: &str) -> Session {
    run(s, "file.save_as", json!({"path": dir.path(name), "force": true}));
    opened(&dir.path(name))
}

#[test]
fn bpmnkeep_v3_every_format_gives_the_bytes_of_the_direct_save() {
    for (vector, file, setting) in VECTORS {
        let mut s = drawing_of(file);
        let direct = whole(&mut s);
        assert!(direct.contains(setting), "{vector}: {direct}");
        let dir = Dir::new();
        for name in NAMES {
            let mut again = through(&mut s, &dir, name);
            assert_eq!(whole(&mut again), direct, "{vector} through {name}");
            assert_eq!(whole(&mut s), direct, "{vector}, the drawing that was saved as {name}");
        }
    }
}

/// One drawing that goes from each format into the next.
#[test]
fn bpmnkeep_v3_so_does_a_way_through_all_of_them() {
    for (vector, file, _) in VECTORS {
        let mut s = drawing_of(file);
        let direct = whole(&mut s);
        let dir = Dir::new();
        for name in NAMES {
            s = through(&mut s, &dir, name);
        }
        assert_eq!(whole(&mut s), direct, "{vector}");
    }
}

/// The entry of the task of the BPMN file `file`, as the drawing of that file has it.
fn entry_of_task(file: &str) -> RawElement {
    let s = drawing_of(file);
    let doc = doc(&s);
    let [task, ..] = shapes(doc, ["T"; 3]);
    let key = key(doc, 1, task).unwrap();
    let mut entries = element(doc).unwrap().children.iter();
    let found = entries.find_map(|node| match node {
        RawNode::Element(entry) if entry.attrs.get("key") == Some(key.as_str()) => Some(entry.clone()),
        _ => None,
    });
    found.unwrap()
}

/// The flat drawing `a.fodg` of `dir`, opened: one box that its own rows make a task, and that has the settings `entry`. → the page and the box.
fn flat(dir: &Dir, entry: &RawElement) -> (Session, [u32; 2]) {
    let mut s = opened(&dir.write("a.fodg", &Drawing::new().page(&rect("A", (1.0, 1.0, 4.0, 2.0), "")).flat_bytes()));
    let (page, id) = (doc(&s).pages.get(0).unwrap().id, id_of(doc(&s), 0, "A"));
    let key = entry.attrs.get("key").unwrap().to_owned();
    s.edit("test: a task", |doc| {
        assert!(doc.set_diacraft_child_as_given(ROW, Some(vec![RawNode::Element(entry.clone())])));
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet);
        let user = [("User", ROW, key.as_str()), ("User", "msvShapeCategories", "Task")];
        for (section, row, value) in user.into_iter().chain(TASK.map(|(row, value)| ("Property", row, value))) {
            sheet
                .set_cell(&CellAddr::in_row(section, None, RowKey::name(row), "Value"), Cell::constant(Value::from_text(value)).with_unit("STR"))
                .unwrap();
        }
        Ok(())
    })
    .unwrap();
    (s, [page, id])
}

/// A flat drawing is only ever saved in its place, and has no room for a master or for a row of the page or the document. So the settings of the three tasks stand on a box of such a drawing.
#[test]
fn bpmnkeep_v3_a_flat_drawing_gives_the_bytes_of_the_direct_save_too() {
    for (vector, file, setting) in VECTORS {
        let (dir, entry) = (Dir::new(), entry_of_task(file));
        let (mut s, [page, id]) = flat(&dir, &entry);
        let there = key(doc(&s), page, id);
        let direct = whole(&mut s);
        assert!(direct.contains(setting), "{vector}: {direct}");
        run(&mut s, "file.save", json!({}));
        let mut again = opened(&dir.path("a.fodg"));
        assert_eq!(whole(&mut again), direct, "{vector}");

        run(&mut again, "shape.move", json!({"page": page, "ids": [id], "dx": 1, "dy": 0}));
        let moved = whole(&mut again);
        assert_ne!(moved, direct, "{vector}: the box is at another place");
        run(&mut again, "file.save", json!({}));
        let mut last = opened(&dir.path("a.fodg"));
        assert_eq!((key(doc(&last), page, id), keys(doc(&last))), (there.clone(), there.into_iter().collect()), "{vector}");
        assert_eq!(whole(&mut last), moved, "{vector}, moved");
    }
}
