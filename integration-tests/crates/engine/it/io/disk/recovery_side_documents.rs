//! The recovery copies of the documents beside the drawing: a stencil open for editing has a copy of its own, and the changes of a master window are in the copy of what its master belongs to.
//!
//! Each test names the wrong result it catches. A copy is written, read back and opened as the next start opens it.

use std::path::Path;

use diacraft_doc::{Document, Master, Owner};
use diacraft_engine::recovery::{self, Capture, Recovered, Subject};
use diacraft_engine::test_support::{active_id, side_document};
use diacraft_engine::{EditableStencil, Session};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use crate::sheetview::sheet_cross_pages::session_of;
use crate::stencil::store::stencil_open::{Dir, num as page_num};
use crate::{blank_session, run};

/// A saved drawing with the master "Box" (ID 1, fill 2) and one instance of it, 10, at (3, 5).
fn saved_drawing(dir: &Dir) -> Session {
    let master = MasterBuilder::new()
        .name("Box")
        .shape(ShapeBuilder::new(1).cell("Width", "2").cell("Height", "1").cell("PinX", "1").cell("PinY", "0.5").cell("FillForegnd", "2"));
    let instance = ShapeBuilder::new(10).master(1).cell("PinX", "3").cell("PinY", "5").inh("Width", Some("2")).inh("Height", Some("1"));
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build());
    run(&mut s, "file.save_as", json!({ "path": dir.path("saved.diacraft") }));
    assert!(!s.drawing_is_dirty(), "a drawing just saved is clean");
    s
}

/// Adds a new stencil that holds the master "Crate", made of the shape 10 of the drawing. → its id.
fn changed_stencil(s: &mut Session) -> String {
    let made = run(s, "stencil.new", json!({"units": "us"}));
    let id = made["id"].as_str().unwrap().to_owned();
    run(s, "master.from_shapes", json!({"stencil": id, "page": 1, "shapes": [10], "name": "Crate"}));
    id
}

/// Opens the master `master` of `stencil` in a window and gives its first shape the fill 4.
fn change_in_a_window(s: &mut Session, stencil: &str, master: &str) {
    run(s, "master.edit", json!({"stencil": stencil, "master": master}));
    assert!(active_id(s).starts_with("master:"), "the master window is the active document");
    let shape = s.document().unwrap().page(1).unwrap().shapes.iter().next().unwrap().id;
    run(s, "sheet.set_cell", json!({"id": shape, "page": 1, "cell": "FillForegnd", "formula": "4"}));
}

/// The copy `capture` makes, as the next start reads it.
fn read_back(capture: &Capture, dir: &Dir, name: &str) -> Recovered {
    let path = dir.path(name);
    capture.write(Path::new(&path)).unwrap();
    recovery::read(Path::new(&path)).unwrap()
}

/// The drawing a copy holds.
fn drawing_in(copy: Recovered) -> Document {
    let mut s = blank_session();
    s.accept_recovery(copy).unwrap();
    s.document().expect("the copy holds a drawing").clone()
}

/// The stencil a copy holds.
fn stencil_in(copy: Recovered) -> Document {
    let mut s = blank_session();
    let id = s.accept_recovered_stencil(copy).unwrap();
    side_document(&s, &format!("stencil:{id}")).expect("the stencil is open for editing")
}

/// The fill of the first shape of the master called `name`.
fn fill(doc: &Document, name: &str) -> String {
    let shape = named(doc, name).shapes.iter().next().expect("the master has a shape");
    shape.sheet.cell("FillForegnd").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default()
}

fn named<'a>(doc: &'a Document, name: &str) -> &'a Master {
    let found = doc.masters.iter().find(|master| master.name.as_deref() == Some(name));
    found.unwrap_or_else(|| panic!("no master {name} in {:?}", names(doc)))
}

fn names(doc: &Document) -> Vec<&str> {
    doc.masters.iter().filter_map(|master| master.name.as_deref()).collect()
}

fn stencils(s: &Session) -> Vec<EditableStencil<'_>> {
    s.editable_stencils().collect()
}

/// A stencil with changes gives a copy beside a clean drawing, which gives none. Catches the loss of the stencil without a word, and a copy that names a file the stencil never had.
#[test]
fn a_changed_stencil_has_a_copy_of_its_own_beside_a_clean_drawing() {
    let dir = Dir::new();
    let mut s = saved_drawing(&dir);
    let id = changed_stencil(&mut s);
    let captures = s.recovery_captures();
    assert_eq!(captures.len(), 1, "the drawing has no changes and no copy");
    assert_eq!(captures[0].subject(), &Subject::Stencil { id, title: "Stencil1".to_owned(), file: None });
    let copy = read_back(&captures[0], &dir, "copy.diacraft");
    assert!(copy.is_stencil(), "the copy says that it is a stencil");
    assert_eq!(names(&stencil_in(copy)), ["Crate"]);
}

/// The drawing comes first, then each stencil with changes; one that was only opened, or is saved, has no copy. A stencil that stands on a file says so.
#[test]
fn the_drawing_is_first_and_a_stencil_with_nothing_to_keep_is_left_out() {
    let dir = Dir::new();
    let mut s = saved_drawing(&dir);
    let changed = changed_stencil(&mut s);
    run(&mut s, "stencil.new", json!({"units": "us"}));
    let filed = changed_stencil(&mut s);
    let path = dir.path("Parts.diacraft-stencil");
    run(&mut s, "stencil.save_as", json!({"stencil": filed, "path": path}));
    assert_eq!(s.recovery_captures().len(), 1, "one stencil is empty and one is saved");
    run(&mut s, "master.new", json!({"stencil": filed, "name": "More"}));
    run(&mut s, "sheet.set_cell", json!({"id": 10, "page": 1, "cell": "PinX", "formula": "7"}));
    let subjects: Vec<Subject> = s.recovery_captures().iter().map(|capture| capture.subject().clone()).collect();
    let of = |subject: &Subject| match subject {
        Subject::Drawing => "drawing".to_owned(),
        Subject::Stencil { id, .. } => id.clone(),
    };
    assert_eq!(subjects.iter().map(of).collect::<Vec<_>>(), ["drawing".to_owned(), changed, filed]);
    let Subject::Stencil { title, file, .. } = &subjects[2] else { panic!("a stencil") };
    assert_eq!(title, "Parts");
    assert_eq!(file.as_deref().and_then(Path::file_name).and_then(|name| name.to_str()), Some("Parts.diacraft-stencil"));
}

/// The drawing is clean and its master window has changes: the copy holds the drawing as it was, the master and its instance with it, and the changes in a master of their own at the end. Catches
/// the loss of the window's work, an Update that nobody asked for, and two masters of one identity.
#[test]
fn a_changed_master_window_is_in_the_drawings_copy() {
    let dir = Dir::new();
    let mut s = saved_drawing(&dir);
    change_in_a_window(&mut s, "document", "Box");
    assert!(!s.drawing_is_dirty(), "the drawing itself has no changes");
    let captures = s.recovery_captures();
    assert_eq!(captures.len(), 1);
    assert_eq!(captures[0].subject(), &Subject::Drawing);
    let copy = drawing_in(read_back(&captures[0], &dir, "copy.diacraft"));
    assert_eq!(names(&copy), ["Box", "Box (recovered)"]);
    assert_eq!((fill(&copy, "Box"), fill(&copy, "Box (recovered)")), ("2".to_owned(), "4".to_owned()));
    let (was, new) = (named(&copy, "Box"), named(&copy, "Box (recovered)"));
    assert_eq!(was.id, 1, "the master keeps its ID");
    assert_ne!(new.id, was.id, "and the new one has its own");
    assert!(new.unique_id.is_some() && new.unique_id != was.unique_id, "so has its UniqueID");
    let instance = copy.shape(&copy.find_shape(Owner::Page(1), 10).unwrap()).unwrap();
    assert_eq!(instance.master, Some(1), "the instance stands for the master it stood for");
    assert_eq!(page_num(&copy, 1, 10, "FillForegnd"), 2.0, "and looks as it did");
    assert_eq!(names(s.drawing_document().unwrap()), ["Box"], "the open drawing got no master");
}

/// The window of a stencil's master is in the stencil's copy, and the drawing has none. Catches the changes put into the drawing, or lost because the stencil itself is saved.
#[test]
fn a_stencils_master_window_is_in_the_stencils_copy() {
    let dir = Dir::new();
    let mut s = saved_drawing(&dir);
    let id = changed_stencil(&mut s);
    run(&mut s, "stencil.save_as", json!({"stencil": id, "path": dir.path("Parts.diacraft-stencil")}));
    assert!(s.recovery_captures().is_empty(), "nothing has changes");
    change_in_a_window(&mut s, &id, "Crate");
    assert!(!stencils(&s)[0].unsaved, "the stencil itself has no changes");
    let captures = s.recovery_captures();
    assert_eq!(captures.len(), 1, "the drawing has no copy");
    assert!(matches!(captures[0].subject(), Subject::Stencil { id: of, .. } if *of == id));
    let copy = stencil_in(read_back(&captures[0], &dir, "copy.diacraft"));
    assert_eq!(names(&copy), ["Crate", "Crate (recovered)"]);
    assert_eq!((fill(&copy, "Crate"), fill(&copy, "Crate (recovered)")), ("2".to_owned(), "4".to_owned()));
}

/// The names the worker is given are those of the masters it added, and a second window of a master of that name gets a name of its own. Catches a card that names no master, and two masters called alike.
#[test]
fn the_masters_a_copy_adds_are_named_and_kept_apart() {
    let dir = Dir::new();
    let mut s = saved_drawing(&dir);
    run(&mut s, "master.new", json!({"name": "box (Recovered)"}));
    change_in_a_window(&mut s, "document", "Box");
    let mut capture = s.recovery_capture().unwrap();
    assert_eq!(capture.take_in_windows(), ["Box (recovered).1"]);
    assert!(capture.take_in_windows().is_empty(), "each window is taken in once");
    let copy = drawing_in(read_back(&capture, &dir, "copy.diacraft"));
    assert_eq!(names(&copy), ["Box", "box (Recovered)", "Box (recovered).1"]);
}

/// A window with no shape in it makes no master: it is left out, and the drawing's own changes are in the copy all the same. Catches a copy that fails whole.
#[test]
fn a_window_with_no_shape_is_left_out_of_the_copy() {
    let dir = Dir::new();
    let mut s = saved_drawing(&dir);
    run(&mut s, "sheet.set_cell", json!({"id": 10, "page": 1, "cell": "PinX", "formula": "7"}));
    run(&mut s, "master.edit", json!({"master": "Box"}));
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [1]}));
    let mut capture = s.recovery_capture().unwrap();
    assert!(capture.take_in_windows().is_empty());
    let copy = drawing_in(read_back(&capture, &dir, "copy.diacraft"));
    assert_eq!(names(&copy), ["Box"]);
    assert_eq!(page_num(&copy, 1, 10, "PinX"), 7.0);
}

/// The version moves with the owner and with each window that has changes, and with nothing else. Catches a copy that is written again though it holds everything, and one that is not though it lacks a
/// window's change.
#[test]
fn a_version_is_of_the_owner_and_its_changed_windows() {
    let dir = Dir::new();
    let mut s = saved_drawing(&dir);
    let saved = s.drawing_recovery_version();
    run(&mut s, "master.edit", json!({"master": "Box"}));
    assert!(s.drawing_recovery_version().is(&saved), "a window with no changes is not in the version");
    assert!(!s.drawing_needs_recovery());
    run(&mut s, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": "FillForegnd", "formula": "4"}));
    let changed = s.drawing_recovery_version();
    assert!(!changed.is(&saved) && s.drawing_needs_recovery());
    changed_stencil_version_is_apart(&mut s);
    assert!(s.drawing_recovery_version().is(&changed), "a stencil does not move the drawing's version");
    assert!(s.recovery_captures()[0].version().is(&changed), "the capture names the version it holds");
    run(&mut s, "edit.undo", json!({}));
    assert!(s.drawing_recovery_version().is(&saved) && !s.drawing_needs_recovery(), "an undo to the start leaves nothing to keep");
}

/// A change to a stencil from its own master window moves the version of the stencil.
fn changed_stencil_version_is_apart(s: &mut Session) {
    let made = run(s, "stencil.new", json!({"units": "us"}));
    let id = made["id"].as_str().unwrap().to_owned();
    run(s, "master.new", json!({"stencil": id, "name": "One"}));
    let version = |s: &Session| s.unsaved_for_recovery().last().unwrap().version.clone();
    let first = version(s);
    assert!(version(s).is(&first), "asked twice, the same");
    run(s, "master.new", json!({"stencil": id, "name": "Two"}));
    assert!(!version(s).is(&first));
}

/// The state is asked and not the command: Update, a close that drops the changes, a save and a discard each leave nothing to keep of their own thing, and the others keep theirs. Catches a copy that
/// is offered after its changes were saved, and one that goes with another's.
#[test]
fn what_was_saved_updated_or_discarded_has_nothing_to_keep_and_the_rest_has() {
    let dir = Dir::new();
    let mut s = saved_drawing(&dir);
    let saved = changed_stencil(&mut s);
    let discarded = changed_stencil(&mut s);
    change_in_a_window(&mut s, "document", "Box");
    let kept = |s: &Session| -> Vec<String> {
        let of = |subject: &Subject| match subject {
            Subject::Drawing => "drawing".to_owned(),
            Subject::Stencil { id, .. } => id.clone(),
        };
        s.unsaved_for_recovery().iter().map(|unsaved| of(&unsaved.subject)).collect()
    };
    assert_eq!(kept(&s), ["drawing".to_owned(), saved.clone(), discarded.clone()]);
    run(&mut s, "stencil.save_as", json!({"stencil": saved, "path": dir.path("Parts.diacraft-stencil")}));
    assert_eq!(kept(&s), ["drawing".to_owned(), discarded.clone()]);
    run(&mut s, "stencil.close", json!({"id": discarded, "discard": true}));
    assert_eq!(kept(&s), ["drawing"]);
    run(&mut s, "master.close", json!({"update": true}));
    assert_eq!(kept(&s), ["drawing"], "Update changed the drawing, which is not saved");
    run(&mut s, "file.save", json!({}));
    assert!(kept(&s).is_empty());
    change_in_a_window(&mut s, "document", "Box");
    run(&mut s, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": "FillForegnd", "formula": "5"}));
    assert_eq!(kept(&s), ["drawing"]);
    run(&mut s, "master.close", json!({"update": false}));
    assert!(kept(&s).is_empty(), "the changes were dropped by an answer");
    run(&mut s, "master.new", json!({"stencil": saved, "name": "More"}));
    run(&mut s, "stencil.edit", json!({"stencil": saved, "on": false, "discard": true}));
    assert!(kept(&s).is_empty(), "so were the stencil's");
}

/// The stencil of a copy opens beside the drawing and its changes and beside the stencils that are open: listed, open for editing, unsaved, with no file, and with nothing to undo. Catches a
/// recovered stencil that takes the drawing's place, that a close lets go without a question, or that a save would write over a file nobody named.
#[test]
fn opening_a_stencils_copy_leaves_the_drawing_and_its_changes() {
    let dir = Dir::new();
    let mut lost = saved_drawing(&dir);
    changed_stencil(&mut lost);
    let copy = read_back(&lost.recovery_captures()[0], &dir, "copy.diacraft").titled("Parts");
    let mut s = saved_drawing(&dir);
    let beside = changed_stencil(&mut s);
    run(&mut s, "sheet.set_cell", json!({"id": 10, "page": 1, "cell": "PinX", "formula": "7"}));
    let drawing = s.drawing_version();
    let id = s.accept_recovered_stencil(copy).unwrap();
    assert!(s.drawing_version().ptr_eq(&drawing) && s.drawing_is_dirty(), "the drawing is as it was");
    assert_eq!(active_id(&s), "drawing");
    let open = stencils(&s);
    assert_eq!(open.iter().map(|stencil| stencil.id).collect::<Vec<_>>(), [beside.as_str(), id.as_str()]);
    assert_eq!((open[1].title, open[1].unsaved, open[1].file), ("Parts", true, None));
    let refused = s.execute("stencil.close", &json!({"id": id})).unwrap_err().to_string();
    assert!(refused.contains("unsaved changes"), "it is not closed without a word: {refused}");
    assert!(s.execute("document.run", &json!({"document": format!("stencil:{id}"), "command": "edit.undo"})).is_err(), "nothing to undo");
    run(&mut s, "shape.drop", json!({"page": 1, "stencil": id, "master": "Crate", "x": 5, "y": 5}));
    run(&mut s, "stencil.save_as", json!({"stencil": id, "path": dir.path("Kept.diacraft-stencil")}));
    assert!(!stencils(&s)[1].unsaved, "Save As gives it a file");
}

/// Every stencil is beside a drawing, so a session with none gets a blank one first.
#[test]
fn a_stencils_copy_opens_with_no_drawing_open() {
    let dir = Dir::new();
    let mut lost = saved_drawing(&dir);
    changed_stencil(&mut lost);
    let copy = read_back(&lost.recovery_captures()[0], &dir, "copy.diacraft");
    let mut s = Session::isolated();
    let id = s.accept_recovered_stencil(copy).unwrap();
    assert!(s.drawing_document().is_some() && !s.drawing_is_dirty(), "a blank drawing with no changes");
    assert_eq!(stencils(&s).iter().map(|stencil| (stencil.id, stencil.unsaved)).collect::<Vec<_>>(), [(id.as_str(), true)]);
}

/// A copy of the other kind is refused in words, and so is one stencil more than may be open: nothing changes. Catches a stencil that is opened as a drawing of one empty page.
#[test]
fn a_copy_of_the_other_kind_or_one_stencil_too_many_is_refused_in_words() {
    let dir = Dir::new();
    let mut lost = saved_drawing(&dir);
    changed_stencil(&mut lost);
    run(&mut lost, "sheet.set_cell", json!({"id": 10, "page": 1, "cell": "PinX", "formula": "7"}));
    let captures = lost.recovery_captures();
    let mut s = blank_session();
    let before = s.drawing_version();
    let words = s.accept_recovery(read_back(&captures[1], &dir, "stencil")).unwrap_err().to_string();
    assert!(words.contains("holds a stencil, not a drawing"), "{words}");
    let words = s.accept_recovered_stencil(read_back(&captures[0], &dir, "drawing")).unwrap_err().to_string();
    assert!(words.contains("holds a drawing, not a stencil"), "{words}");
    assert!(stencils(&s).is_empty() && s.drawing_version().ptr_eq(&before));
    for _ in 0..16 {
        run(&mut s, "stencil.new", json!({"units": "us"}));
    }
    let words = s.accept_recovered_stencil(recovery::read(Path::new(&dir.path("stencil"))).unwrap()).unwrap_err().to_string();
    assert!(words.contains("16 stencils are open"), "{words}");
    assert_eq!(stencils(&s).len(), 16);
}
