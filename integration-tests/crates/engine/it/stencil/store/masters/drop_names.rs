//! **A master that a command brings into a drawing takes a free name**: `shape.drop`, Change Shape, a paste from another drawing and the masters a built-in connector brings.
//!
//! Every stencil and drawing is built in code. Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::{Document, Master};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape};
use serde_json::json;

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::stencil::store::stencil_open::{CT_STENCIL, Dir, LOOK, box_cells, ids, open};
use crate::{blank_session, check_session, run};

// ---------------------------------------------------------------------------------------------------------------------------------- helpers

/// A master called `name` of a box `w` by `h` with its own two GUIDs.
fn boxed(name: &str, unique: u32, base: u32, w: f64, h: f64) -> MasterSpec {
    MasterSpec::new(1, name).attrs(&ids(unique, base)).shapes(&shape(5, &format!("{LOOK}{}", box_cells(w, h))))
}

/// A stencil file holding one master.
fn stencil(master: MasterSpec) -> Vec<u8> {
    VsdxBuilder::new().document_type(CT_STENCIL).master(master).build()
}

/// Opens each of `stencils` as `file-1`, `file-2` and so on in a session with a blank drawing.
fn with_stencils(dir: &Dir, stencils: &[Vec<u8>]) -> Session {
    let mut s = blank_session();
    for (k, bytes) in stencils.iter().enumerate() {
        let path = dir.write(&format!("s{k}.vssx"), bytes);
        assert_eq!(open(&mut s, &path)["id"], format!("file-{}", k + 1));
    }
    s
}

/// Drops `master` of the stencil `stencil` on the first page → the id of the shape.
fn drop_from(s: &mut Session, stencil: &str, master: &str, x: f64) -> u32 {
    let page = doc(s).pages.iter().next().unwrap().id;
    let answer = run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": page, "x": x, "y": 4.0}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The `Name` and `NameU` of every master of the drawing.
fn names(d: &Document) -> Vec<(String, String)> {
    let text = |name: &Option<Arc<str>>| name.as_deref().unwrap_or_default().to_owned();
    d.masters.iter().map(|m| (text(&m.name), text(&m.name_u))).collect()
}

fn pair(name: &str) -> (String, String) {
    (name.to_owned(), name.to_owned())
}

/// The master the shape `id` of the first page is an instance of.
fn master_of(d: &Document, id: u32) -> &Master {
    let page = d.pages.iter().next().unwrap();
    let held = page.shapes.iter().find(|shape| shape.id == id).unwrap_or_else(|| panic!("no shape {id}"));
    d.master(held.master.unwrap()).unwrap()
}

fn name_of(d: &Document, id: u32) -> &str {
    master_of(d, id).name.as_deref().unwrap()
}

/// Saves the drawing as `name` and opens the file in a new session.
fn reopened(s: &mut Session, dir: &Dir, name: &str) -> Session {
    let path = dir.path(name);
    run(s, "file.save_as", json!({"path": path}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": path}));
    again
}

fn two_mines() -> Vec<Vec<u8>> {
    vec![stencil(boxed("Mine", 11, 21, 2.0, 1.0)), stencil(boxed("Mine", 12, 22, 3.0, 1.0))]
}

// ---------------------------------------------------------------------------------------------------------------------------------- shape.drop

/// Catches a drop that leaves two masters of one `Name` and `NameU`, a shape that changes its master on saving, a second drop that adds a master again and an undo that leaves the name taken.
#[test]
fn a_dropped_master_whose_name_the_drawing_has_takes_the_next_number_in_both_names() {
    let dir = Dir::new();
    let mut s = with_stencils(&dir, &two_mines());
    let first = drop_from(&mut s, "file-1", "Mine", 2.0);
    let second = drop_from(&mut s, "file-2", "Mine", 6.0);
    assert_eq!(names(doc(&s)), [pair("Mine"), pair("Mine.2")]);
    assert_eq!((name_of(doc(&s), first), name_of(doc(&s), second)), ("Mine", "Mine.2"));

    let third = drop_from(&mut s, "file-2", "Mine", 9.0);
    assert_eq!(names(doc(&s)), [pair("Mine"), pair("Mine.2")], "a second drop adds no master");
    assert_eq!(master_of(doc(&s), third).id, master_of(doc(&s), second).id);
    assert_eq!(check_session(&s), Ok(()));

    let again = reopened(&mut s, &dir, "two.vsdx");
    assert_eq!(names(doc(&again)), [pair("Mine"), pair("Mine.2")]);
    assert_eq!((name_of(doc(&again), first), name_of(doc(&again), second), name_of(doc(&again), third)), ("Mine", "Mine.2", "Mine.2"));

    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(names(doc(&s)), [pair("Mine")], "one undo step takes the master and its name back");
}

/// Catches a number that stops at 1 and a second drop that does not find the renamed copy.
#[test]
fn a_third_master_of_a_name_takes_the_third_number_and_each_is_dropped_once() {
    let dir = Dir::new();
    let mut stencils = two_mines();
    stencils.push(stencil(boxed("Mine", 13, 23, 4.0, 1.0)));
    let mut s = with_stencils(&dir, &stencils);
    for (k, file) in ["file-1", "file-2", "file-3", "file-1", "file-2", "file-3"].iter().enumerate() {
        drop_from(&mut s, file, "Mine", 1.0 + f64::from(u8::try_from(k).unwrap()));
    }
    assert_eq!(names(doc(&s)), [pair("Mine"), pair("Mine.2"), pair("Mine.3")]);
}

/// Catches a second master of a name dropped under the first free number instead of the `ID` it takes.
#[test]
fn a_dropped_second_master_of_a_name_is_named_by_its_id() {
    let dir = Dir::new();
    let mut s = with_stencils(&dir, &two_mines());
    let first = drop_from(&mut s, "file-1", "Mine", 2.0);
    let second = drop_from(&mut s, "file-2", "Mine", 6.0);
    let d = doc(&s);
    assert_eq!((master_of(d, first).id, master_of(d, second).id), (1, 2));
    assert_eq!(names(d), [pair("Mine"), pair("Mine.2")]);
}

/// Catches a second master of a name pasted under the first free number instead of the `ID` it takes.
#[test]
fn a_pasted_second_master_of_a_name_is_named_by_its_id() {
    let (theirs, ours) = (Dir::new(), Dir::new());
    let mut source = with_stencils(&theirs, &two_mines()[..1]);
    let page = doc(&source).pages.iter().next().unwrap().id;
    let copied = drop_from(&mut source, "file-1", "Mine", 2.0);
    run(&mut source, "edit.copy", json!({"ids": [copied], "page": page}));
    let bytes = fragment_of(&source);
    let mut s = with_stencils(&ours, &two_mines()[1..]);
    let own = drop_from(&mut s, "file-1", "Mine", 6.0);
    let pasted = u32::try_from(paste_from(&mut s, &bytes)["ids"][0].as_u64().unwrap()).unwrap();
    let d = doc(&s);
    assert_eq!((master_of(d, own).id, master_of(d, pasted).id), (1, 2));
    assert_eq!(names(d), [pair("Mine"), pair("Mine.2")]);
}

/// Catches a third master of a name dropped under a number other than its own `ID`.
#[test]
fn a_dropped_third_master_of_a_name_is_named_by_its_id() {
    let dir = Dir::new();
    let mut stencils = two_mines();
    stencils.push(stencil(boxed("Mine", 13, 23, 4.0, 1.0)));
    let mut s = with_stencils(&dir, &stencils);
    for (k, file) in ["file-1", "file-2", "file-3"].iter().enumerate() {
        drop_from(&mut s, file, "Mine", 1.0 + f64::from(u8::try_from(k).unwrap()));
    }
    assert_eq!(doc(&s).masters.iter().map(|m| m.id).collect::<Vec<_>>(), [1, 2, 3]);
    assert_eq!(names(doc(&s)), [pair("Mine"), pair("Mine.2"), pair("Mine.3")]);
}

/// Catches a master named by a number another master already holds.
#[test]
fn a_dropped_master_takes_the_number_after_one_another_master_holds() {
    let dir = Dir::new();
    let stencils = [
        stencil(boxed("Mine", 11, 21, 2.0, 1.0)),
        stencil(boxed("Mine.3", 12, 22, 3.0, 1.0)),
        stencil(boxed("Mine.4", 13, 23, 4.0, 1.0)),
        stencil(boxed("Mine", 14, 24, 5.0, 1.0)),
    ];
    let mut s = with_stencils(&dir, &stencils);
    drop_from(&mut s, "file-1", "Mine", 2.0);
    drop_from(&mut s, "file-2", "Mine.3", 5.0);
    drop_from(&mut s, "file-3", "Mine.4", 8.0);
    let last = drop_from(&mut s, "file-4", "Mine", 11.0);
    let d = doc(&s);
    assert_eq!(master_of(d, last).id, 4);
    assert_eq!(names(d), [pair("Mine"), pair("Mine.3"), pair("Mine.4"), pair("Mine.5")]);
}

/// Catches a master given a number though no master holds its name.
#[test]
fn a_dropped_master_of_a_free_name_keeps_it() {
    let dir = Dir::new();
    let mut s = with_stencils(&dir, &[stencil(boxed("Mine", 11, 21, 2.0, 1.0)), stencil(boxed("Other", 12, 22, 3.0, 1.0))]);
    let first = drop_from(&mut s, "file-1", "Mine", 2.0);
    let second = drop_from(&mut s, "file-2", "Other", 6.0);
    let d = doc(&s);
    assert_eq!((master_of(d, first).id, master_of(d, second).id), (1, 2));
    assert_eq!(names(d), [pair("Mine"), pair("Other")]);
}

/// A master with no GUIDs is matched by what it holds. Catches a copy that is not found again once it holds another name, which adds a third master.
#[test]
fn a_master_with_no_identity_is_found_again_under_the_name_it_took() {
    let dir = Dir::new();
    let bare = |w: f64| stencil(MasterSpec::new(1, "Mine").shapes(&shape(5, &format!("{LOOK}{}", box_cells(w, 1.0)))));
    let mut s = with_stencils(&dir, &[bare(2.0), bare(3.0)]);
    drop_from(&mut s, "file-1", "Mine", 2.0);
    drop_from(&mut s, "file-2", "Mine", 5.0);
    drop_from(&mut s, "file-2", "Mine", 8.0);
    assert_eq!(names(doc(&s)), [pair("Mine"), pair("Mine.2")]);
}

/// Catches names compared letter for letter: a file name lookup ignores the case.
#[test]
fn a_name_that_differs_only_in_case_is_taken() {
    let dir = Dir::new();
    let mut s = with_stencils(&dir, &[stencil(boxed("mine", 11, 21, 2.0, 1.0)), stencil(boxed("Mine", 12, 22, 3.0, 1.0))]);
    drop_from(&mut s, "file-1", "mine", 2.0);
    drop_from(&mut s, "file-2", "Mine", 5.0);
    assert_eq!(names(doc(&s)), [pair("mine"), pair("Mine.2")]);
}

// ---------------------------------------------------------------------------------------------------------------------------------- Change Shape

/// Catches Change Shape bringing its master under the name another master holds.
#[test]
fn change_shape_to_a_master_whose_name_is_taken_takes_the_next_number() {
    let dir = Dir::new();
    let mut s = with_stencils(&dir, &two_mines());
    let kept = drop_from(&mut s, "file-1", "Mine", 2.0);
    let changed = drop_from(&mut s, "file-1", "Mine", 6.0);
    let page = doc(&s).pages.iter().next().unwrap().id;
    run(&mut s, "shape.change", json!({"page": page, "ids": [changed], "master": "Mine", "stencil": "file-2"}));
    assert_eq!(names(doc(&s)), [pair("Mine"), pair("Mine.2")]);
    let held: Vec<&str> = doc(&s)
        .pages
        .iter()
        .next()
        .unwrap()
        .shapes
        .iter()
        .map(|shape| doc(&s).master(shape.master.unwrap()).unwrap().name.as_deref().unwrap())
        .collect();
    assert!(held.contains(&"Mine") && held.contains(&"Mine.2"), "{held:?}");
    assert_eq!(name_of(doc(&s), kept), "Mine");
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(names(doc(&s)), [pair("Mine")]);
}

// ---------------------------------------------------------------------------------------------------------------------------------- built-in masters

/// A built-in master with a US size and a metric one is two masters in a drawing that uses both. Catches two masters of one name, a second drop that adds a third, and an Inventory that counts
/// the two sizes of one shape in two rows.
#[test]
fn the_two_sizes_of_a_built_in_master_are_named_apart_and_counted_as_one_kind() {
    let mut s = blank_session();
    let page = doc(&s).pages.iter().next().unwrap().id;
    drop_shape(&mut s, "rectangle", 1.0, 1.0);
    drop_shape(&mut s, "rectangle", 3.0, 1.0);
    run(&mut s, "page.units", json!({"units": "MM", "page": page}));
    drop_shape(&mut s, "rectangle", 5.0, 1.0);
    drop_shape(&mut s, "rectangle", 7.0, 1.0);
    let held = names(doc(&s));
    assert_eq!(held, [pair("Rectangle"), pair("Rectangle.1")]);
    let answer = run(&mut s, "report.run", json!({"report": "inventory"}));
    let rows: Vec<(&str, &str)> = answer["rows"].as_array().unwrap().iter().map(|r| (r[0].as_str().unwrap(), r[1].as_str().unwrap())).collect();
    assert_eq!(rows, [("Rectangle", "4")]);
}

/// The master a user's stencil calls `PID Signal` is in the drawing when a built-in signal line brings its line pattern. Catches a pattern added under the same name, a line that names the
/// user's master and not the pattern, and a second line that adds the pattern again or names the user's master.
#[test]
fn a_built_in_line_names_the_pattern_it_brings_under_its_free_name() {
    let dir = Dir::new();
    let mut s = with_stencils(&dir, &[stencil(boxed("PID Signal", 11, 21, 2.0, 1.0))]);
    drop_from(&mut s, "file-1", "PID Signal", 2.0);
    let users = doc(&s).masters.iter().next().unwrap().id;
    let pattern_names = |s: &Session| names(doc(s)).into_iter().filter(|(name, _)| name.starts_with("PID Signal")).collect::<Vec<_>>();
    let patterned = |s: &mut Session, x: f64| {
        let id = drop_shape(s, "pe-instruments.signal", x, 6.0);
        let d = doc(s);
        let line = master_of(d, id);
        let formula =
            line.shapes.get(0).and_then(|shape| shape.sheet.cell("LinePattern")).and_then(|cell| cell.formula.text().map(str::to_owned)).unwrap();
        let named =
            formula.strip_prefix("USE(").and_then(|rest| rest.strip_suffix(')')).unwrap_or_else(|| panic!("{formula}")).trim_matches('"').to_owned();
        let found = d.master_by_use(&named).unwrap_or_else(|| panic!("{named} names no master"));
        (found.id, named)
    };
    let (first, named) = patterned(&mut s, 3.0);
    assert_eq!(pattern_names(&s), [pair("PID Signal"), pair("PID Signal.1")]);
    assert_ne!(first, users, "the line names its pattern and not the user's master");
    assert_eq!(named, "PID Signal.1");
    let (second, again) = patterned(&mut s, 8.0);
    assert_eq!((second, again.as_str()), (first, "PID Signal.1"));
    assert_eq!(pattern_names(&s), [pair("PID Signal"), pair("PID Signal.1")], "a second line adds no pattern");
    assert_eq!(check_session(&s), Ok(()));
}

// ---------------------------------------------------------------------------------------------------------------------------------- instance names

/// The only shape of page `page`, with its master's name.
fn only_shape_of(d: &Document, page: u32) -> (u32, Option<&str>, Option<&str>) {
    let held = d.pages.iter().find(|p| p.id == page).unwrap().shapes.iter().next().unwrap();
    (held.id, held.name.as_deref(), d.master(held.master.unwrap()).unwrap().name.as_deref())
}

/// Change Shape names a shape as a drop does: by a built-in master's own name, whatever number that master took. Catches a rectangle called `Rectangle.1` because its master is.
#[test]
fn change_shape_names_a_shape_by_the_built_in_name_of_a_master_that_took_a_number() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 1.0, 1.0);
    let metric = u32::try_from(run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "page.units", json!({"units": "MM", "page": metric}));
    let circle = run(&mut s, "shape.drop", json!({"master": "circle", "page": metric, "x": 3.0, "y": 3.0}))["id"].clone();
    run(&mut s, "shape.change", json!({"page": metric, "ids": [circle], "master": "rectangle"}));
    let (_, name, master) = only_shape_of(doc(&s), metric);
    assert_eq!((master, name), (Some("Rectangle.1"), Some("Rectangle")));
}

/// A drop from a stencil that holds a built-in master names the shape the same way. Catches a shape called `Rectangle.1` where `Rectangle` of the page takes its `ID`.
#[test]
fn a_drop_from_a_stencil_names_a_shape_by_the_built_in_name_of_a_master_that_took_a_number() {
    let mut s = blank_session();
    let stencil = run(&mut s, "stencil.new", json!({"units": "us"}))["id"].clone();
    run(&mut s, "master.copy_to", json!({"from": "basic", "masters": ["rectangle"], "stencil": stencil}));
    let page = doc(&s).pages.iter().next().unwrap().id;
    run(&mut s, "page.units", json!({"units": "MM", "page": page}));
    drop_shape(&mut s, "rectangle", 1.0, 1.0);
    let dropped = run(&mut s, "shape.drop", json!({"master": "Rectangle", "stencil": stencil, "page": page, "x": 5.0, "y": 3.0}));
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let d = doc(&s);
    assert_eq!(name_of(d, id), "Rectangle.2");
    let shape = d.pages.iter().next().unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
    assert_eq!(shape.name.as_deref(), Some(format!("Rectangle.{id}").as_str()));
}

// ---------------------------------------------------------------------------------------------------------------------------------- paste

/// Catches a paste from another drawing that brings a master under a name the drawing has.
#[test]
fn a_paste_from_another_drawing_brings_a_master_under_a_free_name() {
    let (theirs, ours) = (Dir::new(), Dir::new());
    let mut source = with_stencils(&theirs, &two_mines()[..1]);
    let page = doc(&source).pages.iter().next().unwrap().id;
    let copied = drop_from(&mut source, "file-1", "Mine", 2.0);
    run(&mut source, "edit.copy", json!({"ids": [copied], "page": page}));
    let bytes = fragment_of(&source);
    let mut s = with_stencils(&ours, &two_mines()[1..]);
    let own = drop_from(&mut s, "file-1", "Mine", 6.0);
    let pasted = u32::try_from(paste_from(&mut s, &bytes)["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!(names(doc(&s)), [pair("Mine"), pair("Mine.2")]);
    assert_eq!((name_of(doc(&s), own), name_of(doc(&s), pasted)), ("Mine", "Mine.2"));
    assert_eq!(check_session(&s), Ok(()));
}

// ---------------------------------------------------------------------------------------------------------------------------------- opened files

/// Catches a drawing whose file has two masters of one name renamed on opening.
#[test]
fn a_drawing_opened_with_two_masters_of_one_name_keeps_them() {
    let dir = Dir::new();
    let page = PageSpec::new(1, "Page-1").sheet(r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#);
    let first = boxed("Mine", 11, 21, 2.0, 1.0);
    let mut second = boxed("Mine", 12, 22, 3.0, 1.0);
    second.id = "2".to_owned();
    let bytes = VsdxBuilder::new().master(first).master(second).page(page).build();
    let path = dir.write("two.vsdx", &bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    assert_eq!(names(doc(&s)), [pair("Mine"), pair("Mine")]);
}
