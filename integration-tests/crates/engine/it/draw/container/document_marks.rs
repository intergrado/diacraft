//! The marks a save gives the document of a drawing that holds a flowchart with lanes (vectors):
//! its rows. The entries of its event list are in `document_marks/events.rs`, the marks of the flowchart's parts in `parts.rs`, `styles.rs`, `older.rs` and `order.rs`, its masters in `masters.rs` (and
//! what a lane with cells written as inherited keeps of them in `inherited.rs`), what its parts name of styles in the file in `style_links.rs`, and the members that say where its titles are in
//! `headings.rs`.

pub(crate) mod events;
pub(crate) mod headings;
pub(crate) mod inherited;
pub(crate) mod masters;
pub(crate) mod older;
pub(crate) mod order;
pub(crate) mod parts;
mod strips;
pub(crate) mod style_links;
pub(crate) mod styles;
mod thin;

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Lookup, RowKey, Shape, ShapeType, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::container::container::boxed;
use crate::draw::container::lanes::swimlane::{ids, structure};
use crate::draw::container::lanes::swimlane_cells::{model, opened, sample, shape_at, typed};
use crate::draw::shapes::edit::doc;
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// A new drawing in `units` with a flowchart of two lanes and two phases, its lanes `orientation`. → the session, and the `ID`s of the seven parts.
pub(crate) fn flowchart(units: &str, orientation: &str) -> (Session, Vec<u32>) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": units}));
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 7.0, "length": 5.0, "lanes": 2, "phases": 2, "orientation": orientation}));
    let mut parts = ids(&json!([made["frame"], made["lane_list"], made["phase_list"]]));
    parts.extend(ids(&made["lanes"]));
    parts.extend(ids(&made["phases"]));
    (s, parts)
}

fn row(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// The text of the document's `User` row `name`: `None` for a row it lacks.
fn document_row(d: &Document, name: &str) -> Option<String> {
    match d.sheet.lookup(&row(name)) {
        Lookup::Found(cell) => cell.value.as_ref().map(|v| v.text().to_owned()),
        _ => None,
    }
}

pub(crate) fn assert_marked(d: &Document, at: &str) {
    assert_eq!(document_row(d, "visFlowchartType").as_deref(), Some("CrossFunctional"), "{at}");
    assert_eq!(document_row(d, "visV14CFF").as_deref(), Some("1"), "{at}");
}

pub(crate) fn assert_unmarked(d: &Document, at: &str) {
    assert_eq!((document_row(d, "visFlowchartType"), document_row(d, "visV14CFF")), (None, None), "{at}");
}

pub(crate) fn reopened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// Saves as `path` and asks that the check after the save finds nothing lost.
pub(crate) fn save_as(s: &mut Session, path: &str) -> Json {
    let saved = run(s, "file.save_as", json!({ "path": path }));
    assert_eq!(saved["checked"]["done"], json!(true), "{path}: {saved}");
    assert_eq!(saved["checked"]["classes"], json!([]), "{path}: {saved}");
    saved
}

/// The parts of a package that hold the document and its pages, by their names.
pub(crate) fn drawing_parts(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let held = |name: &&str| name.ends_with("/document.xml") || name.contains("/pages/");
    package.parts().filter(held).map(|name| (name.to_owned(), package.part(name).unwrap().to_vec())).collect()
}

/// The picture of the page, as `file.export` writes it.
pub(crate) fn picture(s: &mut Session, dir: &Dir) -> Vec<u8> {
    let path = dir.path("page.png");
    run(s, "file.export", json!({ "path": path }));
    std::fs::read(&path).unwrap()
}

#[test]
fn a_flowchart_with_lanes_saved_in_each_of_the_four_formats_marks_the_document_and_comes_back_whole() {
    let dir = Dir::new();
    for (units, orientation) in [("us", "horizontal"), ("us", "vertical"), ("metric", "horizontal"), ("metric", "vertical")] {
        for ext in ["vsdx", "vsdm", "vstx", "vstm"] {
            let at = format!("{units}, {orientation}, {ext}");
            let (mut s, parts) = flowchart(units, orientation);
            assert_unmarked(doc(&s), &at);
            let want = structure(&mut s);
            let path = dir.path(&format!("{units}-{orientation}.{ext}"));
            save_as(&mut s, &path);
            assert_marked(doc(&s), &at);
            assert!(!s.is_dirty(), "{at}: the drawing is saved");
            let mut back = reopened(&path);
            assert_marked(doc(&back), &at);
            assert_eq!(structure(&mut back)["orientation"], want["orientation"], "{at}");
            for id in parts {
                assert_eq!(boxed(doc(&back), id), boxed(doc(&s), id), "{at}: shape {id}");
            }
            check_session(&s).unwrap();
        }
    }
}

#[test]
fn a_drawing_with_no_flowchart_is_given_nothing() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    run(&mut s, "container.add", json!({"x": 6.0, "y": 4.0}));
    let path = dir.path("plain.vsdx");
    save_as(&mut s, &path);
    assert_unmarked(doc(&s), "the drawing");
    assert_unmarked(doc(&reopened(&path)), "the file");
}

#[test]
fn a_save_in_a_format_of_another_kind_gives_nothing() {
    let dir = Dir::new();
    for ext in ["diacraft", "odg", "vssx"] {
        let (mut s, _parts) = flowchart("us", "horizontal");
        let path = dir.path(&format!("lanes.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        assert_unmarked(doc(&s), ext);
        assert_unmarked(doc(&reopened(&path)), ext);
    }
}

/// A drawing of an earlier build, whose document holds no mark, is as it was until it is saved, edited or not; the save marks the document and changes nothing a person sees; the next save
/// changes nothing.
#[test]
fn an_older_drawing_is_unchanged_when_it_opens_and_is_marked_once_by_the_next_save() {
    let dir = Dir::new();
    for (units, orientation) in [("us", "horizontal"), ("metric", "vertical")] {
        let at = format!("{units}, {orientation}");
        let (s, parts) = flowchart(units, orientation);
        let (mut s, _dir, path) = opened(doc(&s));
        assert!(!s.is_dirty() && snapshot(&s).undo_steps == 0, "{at}: an opened drawing is unchanged");
        assert_unmarked(doc(&s), &at);
        let (was, boxes) = (picture(&mut s, &dir), parts.iter().map(|id| boxed(doc(&s), *id)).collect::<Vec<_>>());
        let saved = dir.path(&format!("{units}-{orientation}.vsdx"));
        save_as(&mut s, &saved);
        assert_eq!(snapshot(&s).undo_steps, 0, "{at}: the marks are no undo step");
        assert!(!s.is_dirty(), "{at}");
        assert_marked(doc(&s), &at);
        let mut back = reopened(&saved);
        assert_marked(doc(&back), &at);
        assert_eq!(parts.iter().map(|id| boxed(doc(&back), *id)).collect::<Vec<_>>(), boxes, "{at}: no shape moved");
        assert!(picture(&mut back, &dir) == was, "{at}: the picture is as it was");
        // Saved once more, by the session that saved it and by one that opened it.
        let once = drawing_parts(&std::fs::read(&saved).unwrap());
        assert!(once.len() >= 2, "{at}: {:?}", once.iter().map(|(name, _)| name).collect::<Vec<_>>());
        for session in [&mut s, &mut back] {
            run(session, "file.save", json!({"force": true}));
            assert!(drawing_parts(&std::fs::read(&saved).unwrap()) == once, "{at}: a second save changed the drawing's parts");
        }
        // The older file itself, saved in its place with no edit.
        run(&mut reopened(&path), "file.save", json!({}));
        assert_marked(doc(&reopened(&path)), &at);
    }
}

#[test]
fn a_document_that_has_a_row_of_the_marks_keeps_what_it_says() {
    let (s, _parts) = flowchart("us", "horizontal");
    let mut d = doc(&s).clone();
    Arc::make_mut(&mut d.sheet).set_cell(&row("visV14CFF"), Cell::constant(Value::from_text("0"))).unwrap();
    let (mut s, dir, _path) = opened(&d);
    save_as(&mut s, &dir.path("kept.vsdx"));
    assert_eq!(document_row(doc(&s), "visV14CFF").as_deref(), Some("0"));
    assert_eq!(document_row(doc(&s), "visFlowchartType").as_deref(), Some("CrossFunctional"));
}

#[test]
fn a_flowchart_pasted_and_a_pool_mark_the_drawing_they_are_in() {
    let dir = Dir::new();
    let (mut s, parts) = flowchart("us", "horizontal");
    run(&mut s, "edit.copy", json!({"ids": [parts[0]], "page": 1}));
    run(&mut s, "shape.delete", json!({"ids": parts, "page": 1}));
    save_as(&mut s, &dir.path("without.vsdx"));
    assert_unmarked(doc(&s), "the flowchart went before the first save");
    run(&mut s, "edit.paste", json!({"page": 1}));
    save_as(&mut s, &dir.path("pasted.vsdx"));
    assert_marked(doc(&reopened(&dir.path("pasted.vsdx"))), "pasted");
    let mut pool = blank_session();
    run(&mut pool, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0}));
    save_as(&mut pool, &dir.path("pool.vsdx"));
    assert_marked(doc(&reopened(&dir.path("pool.vsdx"))), "a pool");
}

/// The frame of a file is told by its first category, its own or its master's, in a group too. A shape that names the category later is no frame.
#[test]
fn the_frame_of_a_file_is_told_by_its_first_category_and_its_masters() {
    let dir = Dir::new();
    let says = |mut shape: Shape, words: &str| {
        let cell = Cell::with_formula(&format!("\"{words}\""), Some(Value::from_text(words))).with_unit("STR");
        Arc::make_mut(&mut shape.sheet).set_cell(&row("msvShapeCategories"), cell).unwrap();
        shape
    };
    let square = |id: u32| typed(shape_at(id, (1.0, 1.0, 2.0, 2.0)), "Container");
    let on_page = |shape: Shape| model(vec![shape], Vec::new());
    let mut group = shape_at(1, (1.0, 1.0, 3.0, 3.0));
    group.kind = ShapeType::Group;
    group.children.push(Arc::new(says(square(2), "CFF Container;DoNotContain")));
    // The sample's frame inherits its categories from its master.
    let mut inherited = sample(true);
    let at = inherited.masters.iter().position(|m| m.id == 1).unwrap();
    let master = Arc::make_mut(inherited.masters.get_mut(at).unwrap());
    let frame = says(Shape::clone(master.shapes.get(0).unwrap()), "CFF Container;DoNotContain");
    *master.shapes.get_mut(0).unwrap() = Arc::new(frame);
    let cases = [
        ("a frame", on_page(says(square(1), "CFF Container;DoNotContain")), true),
        ("a frame in a group", on_page(group), true),
        ("a frame by its master", inherited, true),
        ("a later category", on_page(says(square(1), "Other;CFF Container")), false),
    ];
    for (what, d, marked) in cases {
        let (mut s, _dir, _path) = opened(&d);
        run(&mut s, "file.save_as", json!({"path": dir.path("told.vsdx")}));
        assert_eq!(document_row(doc(&s), "visV14CFF").is_some(), marked, "{what}");
    }
}

#[test]
fn a_drawing_whose_last_flowchart_was_deleted_keeps_the_marks_it_got() {
    let dir = Dir::new();
    let (mut s, parts) = flowchart("us", "horizontal");
    save_as(&mut s, &dir.path("lanes.vsdx"));
    run(&mut s, "shape.delete", json!({"ids": parts}));
    assert!(doc(&s).page(1).unwrap().shapes.is_empty(), "nothing is left");
    save_as(&mut s, &dir.path("empty.vsdx"));
    assert_marked(doc(&reopened(&dir.path("empty.vsdx"))), "deleted");
}
