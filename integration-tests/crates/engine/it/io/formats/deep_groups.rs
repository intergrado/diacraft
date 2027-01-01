//! Groups nested deeper than the XML of a `.vsdx` or `.odg` file can hold are refused in words of their own, and one level
//! shallower they are saved and open again whole.

use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Shape, ShapeList, ShapeType, Sheet, Value};
use serde_json::json;

use crate::run;
use crate::support::native_common::{Dir, opened, pinned};

/// The words of a refused `.vsdx` save of groups nested too deep.
const VSDX_WORDS: &str =
    "groups lie inside each other too many times for a VSDX file. Ungroup some of them, or use Save As to save the drawing as a .diacraft file";

/// The words of a refused `.odg` save of groups nested too deep.
const ODG_WORDS: &str = "groups lie inside each other too many times for an ODG file. Ungroup some of them";

/// A shape of `kind` with a 1-inch square frame pinned at `pin` in its parent, holding `children`.
fn framed(id: u32, kind: ShapeType, children: ShapeList, pin: &str) -> Shape {
    let mut sheet = Sheet::default();
    for (name, value) in [("PinX", pin), ("PinY", pin), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)).with_unit("IN"));
    }
    Shape { id, kind, sheet: Arc::new(sheet), children, ..Shape::new(id) }
}

/// A `.diacraft` file of `groups` groups inside each other around one leaf shape, saved and reopened.
fn nested_drawing(dir: &Dir, name: &str, groups: usize) -> String {
    let mut making = pinned();
    making
        .edit("test: nested groups", |doc| {
            let page = Arc::make_mut(doc.pages.get_mut(0).expect("a page"));
            let mut inner = Arc::new(framed(1, ShapeType::Shape, ShapeList::default(), "0.5"));
            for level in 0..groups {
                let pin = if level + 1 == groups { "4" } else { "0.5" };
                let id = 2 + u32::try_from(level).expect("the level fits an id");
                inner = Arc::new(framed(id, ShapeType::Group, ShapeList::from_vec(vec![inner]), pin));
            }
            page.shapes = ShapeList::from_vec(vec![inner]);
            Ok(())
        })
        .expect("the nested drawing is made");
    let path = dir.path(name);
    run(&mut making, "file.save_as", json!({ "path": path }));
    path
}

/// How many shapes and how many groups the shape list `list` holds, at every depth.
fn tally(list: &ShapeList) -> (usize, usize) {
    let mut shapes = 0;
    let mut groups = 0;
    for shape in list.iter() {
        shapes += 1;
        if shape.kind == ShapeType::Group {
            groups += 1;
        }
        let (inside, inside_groups) = tally(&shape.children);
        shapes += inside;
        groups += inside_groups;
    }
    (shapes, groups)
}

/// The shapes and groups of the first page of `doc`.
fn counted(doc: &Document) -> (usize, usize) {
    tally(&doc.pages.get(0).expect("a page").shapes)
}

#[test]
fn deeply_nested_groups_are_refused_for_vsdx_and_odg_with_the_words_of_their_own_and_nothing_is_written() {
    let dir = Dir::new();
    let path = nested_drawing(&dir, "deep.diacraft", 199);
    for (format, words) in [("vsdx", VSDX_WORDS), ("odg", ODG_WORDS)] {
        let mut s = opened(&path);
        assert_eq!(counted(s.document().expect("a drawing")).1, 199, "the groups of the drawing opened");
        let name = format!("deep.{format}");
        let out = dir.path(&name);
        let refused = s.execute("file.save_as", &json!({ "path": out })).unwrap_err().to_string();
        assert!(refused.contains(words), "{format}: {refused}");
        assert!(!refused.contains("could not match the drawing with its file"), "{format}: {refused}");
        assert!(!Path::new(&out).exists(), "{format}: a file was written");
        assert!(dir.files().iter().all(|file| file != &name), "{format}: a file was written beside the drawing");
    }
}

#[test]
fn groups_one_level_below_the_deepest_that_saves_are_saved_and_open_again_with_all_of_them() {
    let dir = Dir::new();
    for (format, groups) in [("vsdx", 97), ("odg", 189)] {
        let path = nested_drawing(&dir, &format!("near-{format}.diacraft"), groups);
        let mut s = opened(&path);
        let before = counted(s.document().expect("a drawing"));
        assert_eq!(before.1, groups, "{format}: the groups of the drawing opened");
        let out = dir.path(&format!("near.{format}"));
        s.execute("file.save_as", &json!({ "path": out })).unwrap_or_else(|e| panic!("{format}: {e}"));
        let again = opened(&out);
        assert_eq!(counted(again.document().expect("the file opened")), before, "{format}: all the groups reopened");
    }
}
